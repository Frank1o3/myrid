use oxc_allocator::Allocator;
use oxc_ast::ast::{
    Declaration, Expression, Function, JSXAttributeItem, JSXAttributeName, JSXAttributeValue,
    JSXChild, JSXElement, JSXElementName, Statement,
};
use oxc_codegen::Codegen;
use oxc_parser::Parser;
use oxc_span::{GetSpan, SourceType};
use oxc_syntax::xml_entities::decode_entities;

use crate::{MyridError, error::source_location};

/// Parse and lower the supported TSX component shape to ordinary browser JavaScript.
pub(crate) fn compile_tsx(
    source_path: &std::path::Path,
    source: &str,
) -> Result<String, MyridError> {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, SourceType::tsx()).parse();
    if let Some(diagnostic) = parsed.diagnostics.first() {
        let location = diagnostic
            .labels
            .first()
            .map(|label| source_location(source, label.offset() as usize));
        return Err(MyridError::source(
            source_path,
            location,
            diagnostic.message.to_string(),
        ));
    }
    if parsed.fatal_error {
        return Err(MyridError::source(
            source_path,
            None,
            "the TSX parser could not recover from this input",
        ));
    }

    let function = match parsed.program.body.as_slice() {
        [Statement::FunctionDeclaration(function)] => function.as_ref(),
        [Statement::ExportDeclaration(export)] => match &export.declaration {
            Declaration::FunctionDeclaration(function) => function.as_ref(),
            _ => {
                return Err(source_error(
                    source_path,
                    source,
                    export.span.start as usize,
                    "the only top-level statement must be a function component",
                ));
            }
        },
        [Statement::ExportDefaultDeclaration(export)] => {
            let oxc_ast::ast::ExportDefaultDeclarationKind::FunctionDeclaration(function) =
                &export.declaration
            else {
                return Err(source_error(
                    source_path,
                    source,
                    export.span.start as usize,
                    "the default export must be a function component",
                ));
            };
            function.as_ref()
        }
        [] => {
            return Err(source_error(
                source_path,
                source,
                0,
                "expected one function component",
            ));
        }
        [statement, ..] => {
            return Err(source_error(
                source_path,
                source,
                statement.span().start as usize,
                "the source must contain exactly one function component",
            ));
        }
    };

    validate_component(source_path, source, function)?;
    let body = function.body.as_ref().ok_or_else(|| {
        source_error(
            source_path,
            source,
            function.span.start as usize,
            "the component must have a function body",
        )
    })?;
    let [Statement::ReturnStatement(return_statement)] = body.statements.as_slice() else {
        return Err(source_error(
            source_path,
            source,
            body.span.start as usize,
            "the component body must contain exactly one return statement",
        ));
    };
    let Some(root_element) = return_statement
        .argument
        .as_ref()
        .and_then(root_jsx_element)
    else {
        return Err(source_error(
            source_path,
            source,
            return_statement.span.start as usize,
            "the component must return one intrinsic JSX element",
        ));
    };

    let mut emitter = Emitter {
        source_path,
        source,
        output: String::new(),
        next_id: 0,
    };
    emitter.output.push_str(
        "const target = document.querySelector(\"#app\");\n\
         if (target === null) {\n\
           throw new Error(\"Myrid could not find the #app mount element.\");\n\
         }\n",
    );
    let root = emitter.emit_element(root_element)?;
    emitter
        .output
        .push_str(&format!("target.replaceChildren({root});\n"));
    Ok(emitter.output)
}

fn root_jsx_element<'expression, 'arena>(
    expression: &'expression Expression<'arena>,
) -> Option<&'expression JSXElement<'arena>> {
    match expression {
        Expression::JSXElement(element) => Some(element),
        Expression::ParenthesizedExpression(parenthesized) => {
            root_jsx_element(&parenthesized.expression)
        }
        _ => None,
    }
}

fn validate_component(
    source_path: &std::path::Path,
    source: &str,
    function: &Function<'_>,
) -> Result<(), MyridError> {
    if function.r#async
        || function.generator
        || function.this_param.is_some()
        || !function.params.items.is_empty()
        || function.params.rest.is_some()
        || function.type_parameters.is_some()
        || function.return_type.is_some()
    {
        return Err(source_error(
            source_path,
            source,
            function.span.start as usize,
            "the initial component must be synchronous, have no parameters, and use no type annotations",
        ));
    }
    if function.id.as_ref().is_some_and(|name| name.name != "App") {
        return Err(source_error(
            source_path,
            source,
            function
                .id
                .as_ref()
                .map_or(function.span.start as usize, |name| {
                    name.span.start as usize
                }),
            "the initial component must be named `App`",
        ));
    }
    Ok(())
}

struct Emitter<'a> {
    source_path: &'a std::path::Path,
    source: &'a str,
    output: String,
    next_id: usize,
}

impl Emitter<'_> {
    fn emit_element(&mut self, element: &JSXElement<'_>) -> Result<String, MyridError> {
        let tag = match &element.opening_element.name {
            JSXElementName::Identifier(identifier) => identifier.name.as_str(),
            _ => {
                return Err(self.error(
                    element.opening_element.span.start as usize,
                    "only intrinsic HTML element names are supported",
                ));
            }
        };
        if tag.is_empty() || tag.chars().next().is_some_and(char::is_uppercase) {
            return Err(self.error(
                element.opening_element.span.start as usize,
                "component references are not supported; use an intrinsic HTML element",
            ));
        }

        let element_name = self.next_name("element");
        self.output.push_str(&format!(
            "const {element_name} = document.createElement({});\n",
            js_string(tag)
        ));

        for attribute_item in &element.opening_element.attributes {
            let JSXAttributeItem::Attribute(attribute) = attribute_item else {
                return Err(self.error(
                    element.opening_element.span.start as usize,
                    "spread attributes are not supported",
                ));
            };
            let JSXAttributeName::Identifier(attribute_name) = &attribute.name else {
                return Err(self.error(
                    attribute.span.start as usize,
                    "namespaced attributes are not supported",
                ));
            };
            let name = attribute_name.name.as_str();
            if matches!(name, "onClick" | "onInput") {
                let Some(JSXAttributeValue::ExpressionContainer(container)) = &attribute.value
                else {
                    return Err(self.error(
                        attribute.span.start as usize,
                        format!("`{name}` must have a JavaScript expression value"),
                    ));
                };
                let Some(expression) = container.expression.as_expression() else {
                    return Err(self.error(
                        attribute.span.start as usize,
                        format!("`{name}` must have a JavaScript expression value"),
                    ));
                };
                self.ensure_javascript_expression(expression)?;
                let event = if name == "onClick" { "click" } else { "input" };
                self.output.push_str(&format!(
                    "{element_name}.addEventListener({}, ",
                    js_string(event)
                ));
                self.push_expression(expression);
                self.output.push_str(");\n");
                continue;
            }
            if name.starts_with("on") {
                return Err(self.error(
                    attribute.span.start as usize,
                    format!("event `{name}` is not supported; use `onClick` or `onInput`"),
                ));
            }

            let Some(JSXAttributeValue::StringLiteral(value)) = &attribute.value else {
                return Err(self.error(
                    attribute.span.start as usize,
                    "HTML attributes must use quoted string values in this milestone",
                ));
            };
            let html_name = if name == "className" { "class" } else { name };
            let value = decode_jsx_entities(&value.value.display().to_string()).map_err(|()| {
                self.error(
                    attribute.span.start as usize,
                    "isolated surrogate character references are not supported",
                )
            })?;
            self.output.push_str(&format!(
                "{element_name}.setAttribute({}, {});\n",
                js_string(html_name),
                js_string(&value)
            ));
        }

        for child in &element.children {
            match child {
                JSXChild::Text(text) if !text.value.trim().is_empty() => {
                    let text_name = self.next_name("text");
                    let decoded = decode_jsx_entities(text.value.as_str()).map_err(|()| {
                        self.error(
                            text.span.start as usize,
                            "isolated surrogate character references are not supported",
                        )
                    })?;
                    self.output.push_str(&format!(
                        "const {text_name} = document.createTextNode({});\n",
                        js_string(&decoded)
                    ));
                    self.output
                        .push_str(&format!("{element_name}.appendChild({text_name});\n"));
                }
                JSXChild::Text(_) => {}
                JSXChild::Element(child_element) => {
                    let child_name = self.emit_element(child_element)?;
                    self.output
                        .push_str(&format!("{element_name}.appendChild({child_name});\n"));
                }
                JSXChild::ExpressionContainer(container) => {
                    if let Some(expression) = container.expression.as_expression() {
                        self.ensure_javascript_expression(expression)?;
                        let text_name = self.next_name("text");
                        self.output.push_str(&format!(
                            "const {text_name} = document.createTextNode(String("
                        ));
                        self.push_expression(expression);
                        self.output.push_str("));\n");
                        self.output
                            .push_str(&format!("{element_name}.appendChild({text_name});\n"));
                    }
                }
                JSXChild::Fragment(fragment) => {
                    return Err(self.error(
                        fragment.span.start as usize,
                        "JSX fragments are not supported in this milestone",
                    ));
                }
                JSXChild::Spread(spread) => {
                    return Err(self.error(
                        spread.span.start as usize,
                        "spread children are not supported in this milestone",
                    ));
                }
            }
        }

        Ok(element_name)
    }

    fn ensure_javascript_expression(&self, expression: &Expression<'_>) -> Result<(), MyridError> {
        let span = expression.span();
        let expression_text = self
            .source
            .get(span.start as usize..span.end as usize)
            .ok_or_else(|| {
                self.error(
                    span.start as usize,
                    "could not read the JavaScript expression from the source",
                )
            })?;
        let wrapped = format!("({expression_text})");
        let allocator = Allocator::default();
        let parsed = Parser::new(&allocator, &wrapped, SourceType::mjs()).parse();
        if !parsed.diagnostics.is_empty() || parsed.fatal_error {
            return Err(self.error(
                span.start as usize,
                "expression must use JavaScript syntax; TypeScript-only expressions are not lowered yet",
            ));
        }
        Ok(())
    }

    fn push_expression(&mut self, expression: &Expression<'_>) {
        let mut codegen = Codegen::new();
        codegen.print_expression(expression);
        self.output.push_str(&codegen.into_source_text());
    }

    fn next_name(&mut self, prefix: &str) -> String {
        let name = format!("{prefix}{}", self.next_id);
        self.next_id += 1;
        name
    }

    fn error(&self, offset: usize, message: impl Into<String>) -> MyridError {
        source_error(self.source_path, self.source, offset, message)
    }
}

fn js_string(value: &str) -> String {
    let mut codegen = Codegen::new();
    codegen.print_string(value);
    codegen.into_source_text()
}

fn decode_jsx_entities(value: &str) -> Result<String, ()> {
    let allocator = Allocator::default();
    let mut decoded = None;
    decode_entities(value, &mut decoded, value.len(), &allocator);
    match decoded {
        Some(builder) => builder.into_js_str().as_str().map(str::to_owned).ok_or(()),
        None => Ok(value.to_owned()),
    }
}

fn source_error(
    source_path: &std::path::Path,
    source: &str,
    offset: usize,
    message: impl Into<String>,
) -> MyridError {
    MyridError::source(source_path, Some(source_location(source, offset)), message)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::compile_tsx;

    #[test]
    fn lowers_intrinsic_elements_expressions_and_click_events() {
        let source = "function App() { return <main><h1>Hello</h1><button onClick={() => alert(\"hi\")}>{1 + 2}</button></main>; }";
        let output = compile_tsx(Path::new("src/main.tsx"), source).expect("compile supported TSX");

        assert!(output.contains("document.createElement(\"main\")"));
        assert!(output.contains("document.createTextNode(String(1 + 2))"));
        assert!(output.contains("addEventListener(\"click\", () => alert(\"hi\"))"));
        for forbidden in ["React", "require(", "process.", "Buffer", "node:"] {
            assert!(
                !output.contains(forbidden),
                "unexpected `{forbidden}` in generated code"
            );
        }
    }

    #[test]
    fn decodes_xml_entities_in_text_and_attributes() {
        let source = "function App() { return <p title=\"Tom &amp; Jerry\">Rock &amp; roll</p>; }";
        let output = compile_tsx(Path::new("src/main.tsx"), source).expect("compile entity input");

        assert!(output.contains("setAttribute(\"title\", \"Tom & Jerry\")"));
        assert!(output.contains("createTextNode(\"Rock & roll\")"));
    }

    #[test]
    fn rejects_isolated_surrogate_references_with_a_source_location() {
        let source = "function App() { return <p>&#xD800;</p>; }";
        let error = compile_tsx(Path::new("src/main.tsx"), source).expect_err("surrogate fails");
        assert!(error.to_string().contains("src/main.tsx:1:"));
        assert!(error.to_string().contains("isolated surrogate"));
    }

    #[test]
    fn parser_errors_include_source_line_and_column() {
        let source = "function App() {\n return <main>";
        let error = compile_tsx(Path::new("src/main.tsx"), source).expect_err("invalid TSX fails");
        let message = error.to_string();
        assert!(message.starts_with("src/main.tsx:2:"));
        assert!(message.contains("expected"));
    }

    #[test]
    fn rejects_typescript_only_handler_expressions_with_a_location() {
        let source = "function App() { return <button onClick={(event: MouseEvent) => alert(event.type)} />; }";
        let error =
            compile_tsx(Path::new("src/main.tsx"), source).expect_err("TS expression fails");
        assert!(error.to_string().contains("src/main.tsx:1:"));
        assert!(error.to_string().contains("TypeScript-only expressions"));
    }

    #[test]
    fn rejects_typescript_component_parameters() {
        let source = "function App(this: Window) { return <main />; }";
        let error = compile_tsx(Path::new("src/main.tsx"), source).expect_err("typed this fails");
        assert!(error.to_string().contains("no parameters"));
    }
}
