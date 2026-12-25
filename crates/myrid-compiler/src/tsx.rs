use oxc_allocator::Allocator;
use oxc_ast::ast::{
    BindingPattern, Declaration, Expression, Function, ImportDeclaration,
    ImportDeclarationSpecifier, ImportOrExportKind, JSXAttributeItem, JSXAttributeName,
    JSXAttributeValue, JSXChild, JSXElement, JSXElementName, ModuleExportName, Statement,
    VariableDeclarationKind,
};
use oxc_codegen::Codegen;
use oxc_parser::Parser;
use oxc_span::{GetSpan, SourceType};
use oxc_syntax::xml_entities::decode_entities;
use std::{collections::HashSet, path::Path};

use crate::{MyridError, error::source_location};

/// JavaScript emitted for one entry module.
#[derive(Debug)]
pub(crate) struct CompiledModule {
    pub(crate) javascript: String,
}

/// Parse and lower the supported TSX component shape to ordinary browser JavaScript.
#[cfg(test)]
fn compile_tsx(source_path: &std::path::Path, source: &str) -> Result<CompiledModule, MyridError> {
    let imports = std::collections::BTreeMap::from([(
        "@myrid/runtime".to_owned(),
        "./runtime.js".to_owned(),
    )]);
    compile_tsx_with_imports(source_path, source, &imports)
}

pub(crate) fn compile_tsx_with_imports(
    source_path: &Path,
    source: &str,
    resolved_imports: &std::collections::BTreeMap<String, String>,
) -> Result<CompiledModule, MyridError> {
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

    let mut function = None;
    let mut runtime_imports = Vec::new();
    let mut source_imports = Vec::new();
    let mut used_names = HashSet::new();
    for statement in &parsed.program.body {
        match statement {
            Statement::ImportDeclaration(import) => {
                let specifier = import.source.value.display().to_string();
                if specifier == "@myrid/runtime" {
                    let names = validate_runtime_import(source_path, source, import)?;
                    for (_, local) in &names {
                        validate_import_binding(
                            source_path,
                            source,
                            import.span.start as usize,
                            local,
                            &mut used_names,
                            true,
                        )?;
                    }
                    runtime_imports.push((import.span.start as usize, names));
                } else {
                    if import.import_kind != ImportOrExportKind::Value
                        || import.phase.is_some()
                        || import.with_clause.is_some()
                    {
                        return Err(source_error(
                            source_path,
                            source,
                            import.span.start as usize,
                            "type-only, phased, and attributed imports are not supported in the TSX entry",
                        ));
                    }
                    let replacement = resolved_imports.get(&specifier).ok_or_else(|| {
                        source_error(
                            source_path,
                            source,
                            import.source.span.start as usize,
                            format!("module `{specifier}` was not present in the project graph"),
                        )
                    })?;
                    if let Some(specifiers) = &import.specifiers {
                        for specifier in specifiers {
                            let local = match specifier {
                                ImportDeclarationSpecifier::ImportSpecifier(specifier) => {
                                    if specifier.import_kind != ImportOrExportKind::Value {
                                        return Err(source_error(
                                            source_path,
                                            source,
                                            specifier.span.start as usize,
                                            "type-only named imports are stripped only in ordinary TypeScript modules",
                                        ));
                                    }
                                    specifier.local.name.to_string()
                                }
                                ImportDeclarationSpecifier::ImportDefaultSpecifier(specifier) => {
                                    specifier.local.name.to_string()
                                }
                                ImportDeclarationSpecifier::ImportNamespaceSpecifier(specifier) => {
                                    specifier.local.name.to_string()
                                }
                            };
                            validate_import_binding(
                                source_path,
                                source,
                                import.span.start as usize,
                                &local,
                                &mut used_names,
                                false,
                            )?;
                        }
                    }
                    source_imports.push((
                        import.span.start as usize,
                        render_import_with_source(
                            source,
                            import.span,
                            import.source.span,
                            replacement,
                        ),
                    ));
                }
            }
            Statement::FunctionDeclaration(candidate) => {
                set_component(&mut function, candidate.as_ref(), source_path, source)?;
            }
            Statement::ExportDeclaration(export) => {
                let Declaration::FunctionDeclaration(candidate) = &export.declaration else {
                    return Err(source_error(
                        source_path,
                        source,
                        export.span.start as usize,
                        "the only non-import top-level statement must be the App function",
                    ));
                };
                set_component(&mut function, candidate.as_ref(), source_path, source)?;
            }
            Statement::ExportDefaultDeclaration(export) => {
                let oxc_ast::ast::ExportDefaultDeclarationKind::FunctionDeclaration(candidate) =
                    &export.declaration
                else {
                    return Err(source_error(
                        source_path,
                        source,
                        export.span.start as usize,
                        "the default export must be a function component",
                    ));
                };
                set_component(&mut function, candidate.as_ref(), source_path, source)?;
            }
            _ => {
                return Err(source_error(
                    source_path,
                    source,
                    statement.span().start as usize,
                    "only named `@myrid/runtime` imports and one App function are supported at the top level",
                ));
            }
        }
    }
    let function = function.ok_or_else(|| {
        source_error(
            source_path,
            source,
            0,
            "expected one function component named `App`",
        )
    })?;

    validate_component(source_path, source, function)?;
    let body = function.body.as_ref().ok_or_else(|| {
        source_error(
            source_path,
            source,
            function.span.start as usize,
            "the component must have a function body",
        )
    })?;
    if !body.directives.is_empty() {
        return Err(source_error(
            source_path,
            source,
            body.directives[0].span.start as usize,
            "function directives are not supported in this milestone",
        ));
    }
    let Some((last_statement, declarations)) = body.statements.split_last() else {
        return Err(source_error(
            source_path,
            source,
            body.span.start as usize,
            "the component body must end with one return statement",
        ));
    };
    let Statement::ReturnStatement(return_statement) = last_statement else {
        return Err(source_error(
            source_path,
            source,
            last_statement.span().start as usize,
            "the component body must end with one return statement",
        ));
    };
    let mut declaration_names = HashSet::new();
    for statement in declarations {
        let Statement::VariableDeclaration(declaration) = statement else {
            return Err(source_error(
                source_path,
                source,
                statement.span().start as usize,
                "only local `const` declarations may precede the return statement",
            ));
        };
        if declaration.kind != VariableDeclarationKind::Const || declaration.declarations.len() != 1
        {
            return Err(source_error(
                source_path,
                source,
                declaration.span.start as usize,
                "use one initialized local `const` declaration per statement",
            ));
        }
        let declarator = &declaration.declarations[0];
        let BindingPattern::BindingIdentifier(identifier) = &declarator.id else {
            return Err(source_error(
                source_path,
                source,
                declarator.id.span().start as usize,
                "destructured local declarations are not supported",
            ));
        };
        if declarator.type_annotation.is_some() || declarator.definite {
            return Err(source_error(
                source_path,
                source,
                declarator.span.start as usize,
                "local TypeScript annotations are not lowered; use JavaScript syntax",
            ));
        }
        if !declaration_names.insert(identifier.name.to_string())
            || used_names.contains(identifier.name.as_str())
        {
            return Err(source_error(
                source_path,
                source,
                identifier.span.start as usize,
                format!(
                    "duplicate local binding `{}` is not supported",
                    identifier.name
                ),
            ));
        }
        used_names.insert(identifier.name.to_string());
        let Some(initializer) = declarator.init.as_ref() else {
            return Err(source_error(
                source_path,
                source,
                declarator.span.start as usize,
                "local `const` declarations require an initializer",
            ));
        };
        ensure_javascript_expression(source_path, source, initializer)?;
    }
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

    let imported_effect = runtime_imports
        .iter()
        .flat_map(|(_, names)| names)
        .find(|(imported, _)| imported == "effect")
        .map(|(_, local)| local.clone());
    let imported_create_owner = runtime_imports
        .iter()
        .flat_map(|(_, names)| names)
        .find(|(imported, _)| imported == "createOwner")
        .map(|(_, local)| local.clone());
    let has_imported_effect = imported_effect.is_some();
    let has_imported_create_owner = imported_create_owner.is_some();
    let effect_name = imported_effect
        .clone()
        .unwrap_or_else(|| unique_name("__myridEffect", &mut used_names));
    let owner_name = imported_create_owner
        .clone()
        .unwrap_or_else(|| unique_name("__myridCreateOwner", &mut used_names));
    let component_name = unique_name("__myridMountApp", &mut used_names);
    let document_name = unique_name("__myridDocument", &mut used_names);
    let error_name = unique_name("__myridError", &mut used_names);
    let string_name = unique_name("__myridString", &mut used_names);
    let registry_name = unique_name("__myridMountedTargets", &mut used_names);
    let target_name = unique_name("__myridTarget", &mut used_names);
    let previous_name = unique_name("__myridPrevious", &mut used_names);
    let root_name = unique_name("__myridRoot", &mut used_names);
    let scope_name = unique_name("__myridScope", &mut used_names);
    let owner_handle_name = unique_name("__myridOwner", &mut used_names);
    let disposed_name = unique_name("__myridDisposed", &mut used_names);
    let application_name = unique_name("__myridApplication", &mut used_names);
    let mut emitter = Emitter {
        source_path,
        source,
        output: String::new(),
        next_id: 0,
        used_names,
        effect_name: effect_name.clone(),
        scope_name: scope_name.clone(),
        document_name: document_name.clone(),
        string_name: string_name.clone(),
        needs_effect: false,
    };
    emitter.output.push_str(&format!(
        "function {component_name}({target_name} = {document_name}.querySelector(\"#app\")) {{\n\
             if ({target_name} === null) {{\n\
               throw new {error_name}(\"Myrid could not find the #app mount element.\");\n\
             }}\n\
             const {previous_name} = {registry_name}.get({target_name});\n\
             if ({previous_name} !== undefined) {previous_name}.dispose();\n\
             let {root_name};\n\
             const {owner_handle_name} = {owner_name}(({scope_name}) => {{\n"
    ));
    for statement in declarations {
        let Statement::VariableDeclaration(declaration) = statement else {
            unreachable!("declarations were validated above");
        };
        let declarator = &declaration.declarations[0];
        let BindingPattern::BindingIdentifier(identifier) = &declarator.id else {
            unreachable!("binding was validated above");
        };
        emitter.output.push_str("const ");
        emitter.output.push_str(identifier.name.as_str());
        emitter.output.push_str(" = ");
        emitter.push_expression(declarator.init.as_ref().expect("initializer was validated"));
        emitter.output.push_str(";\n");
    }
    let root = emitter.emit_element(root_element)?;
    emitter.output.push_str(&format!(
        "{root_name} = {root};\n\
         {target_name}.replaceChildren({root_name});\n\
         {scope_name}.onCleanup(() => {root_name}.remove());\n\
         }});\n\
         let {disposed_name} = false;\n\
         const {application_name} = Object.freeze({{\n\
           dispose() {{\n\
             if ({disposed_name}) return;\n\
             {disposed_name} = true;\n\
             try {{ {owner_handle_name}.dispose(); }} finally {{\n\
               if ({registry_name}.get({target_name}) === {application_name}) {{\n\
                 {registry_name}.delete({target_name});\n\
               }}\n\
             }}\n\
           }}\n\
         }});\n\
         {registry_name}.set({target_name}, {application_name});\n\
         return {application_name};\n\
       }}\n\
       export {{ {component_name} as mountApp }};\n\
       export default {component_name}();\n"
    ));

    let mut javascript = String::new();
    let runtime_path = resolved_imports
        .get("@myrid/runtime")
        .map(String::as_str)
        .unwrap_or("./runtime.js");
    let mut explicit_imports = source_imports;
    for (offset, names) in &runtime_imports {
        let mut rendered = String::from("import { ");
        for (index, (imported, local)) in names.iter().enumerate() {
            if index > 0 {
                rendered.push_str(", ");
            }
            rendered.push_str(imported);
            if imported != local {
                rendered.push_str(" as ");
                rendered.push_str(local);
            }
        }
        rendered.push_str(" } from ");
        rendered.push_str(&js_string(runtime_path));
        rendered.push_str(";\n");
        explicit_imports.push((*offset, rendered));
    }
    explicit_imports.sort_by_key(|(offset, _)| *offset);
    for (_, import) in explicit_imports {
        javascript.push_str(&import);
    }
    if !has_imported_create_owner {
        javascript.push_str(&format!(
            "import {{ createOwner as {owner_name} }} from {};\n",
            js_string(runtime_path)
        ));
    }
    if emitter.needs_effect && !has_imported_effect {
        javascript.push_str(&format!(
            "import {{ effect as {effect_name} }} from {};\n",
            js_string(runtime_path)
        ));
    }
    javascript.push_str(&format!(
        "const {document_name} = document;\nconst {error_name} = Error;\nconst {registry_name} = new WeakMap();\n"
    ));
    if emitter.needs_effect {
        javascript.push_str(&format!("const {string_name} = String;\n"));
    }
    javascript.push_str(&emitter.output);
    Ok(CompiledModule { javascript })
}

fn validate_import_binding(
    source_path: &Path,
    source: &str,
    offset: usize,
    local: &str,
    used_names: &mut HashSet<String>,
    is_runtime_import: bool,
) -> Result<(), MyridError> {
    if is_runtime_import
        && matches!(
            local,
            "App" | "document" | "Error" | "String" | "WeakMap" | "Object"
        )
    {
        return Err(source_error(
            source_path,
            source,
            offset,
            format!(
                "runtime import alias `{local}` conflicts with a component or generated browser global"
            ),
        ));
    }
    if !used_names.insert(local.to_owned()) {
        return Err(source_error(
            source_path,
            source,
            offset,
            format!("duplicate local binding `{local}` is not supported"),
        ));
    }
    Ok(())
}

fn render_import_with_source(
    source: &str,
    import_span: oxc_span::Span,
    source_span: oxc_span::Span,
    replacement: &str,
) -> String {
    let start = import_span.start as usize;
    let end = import_span.end as usize;
    let source_start = source_span.start as usize;
    let source_end = source_span.end as usize;
    let mut rendered = source[start..end].to_owned();
    rendered.replace_range(
        source_start - start..source_end - start,
        &js_string(replacement),
    );
    if !rendered.trim_end().ends_with(';') {
        rendered.push(';');
    }
    rendered.push('\n');
    rendered
}

fn set_component<'a>(
    current: &mut Option<&'a Function<'a>>,
    candidate: &'a Function<'a>,
    source_path: &std::path::Path,
    source: &str,
) -> Result<(), MyridError> {
    if current.is_some() {
        return Err(source_error(
            source_path,
            source,
            candidate.span.start as usize,
            "the source must contain exactly one function component",
        ));
    }
    *current = Some(candidate);
    Ok(())
}

fn validate_runtime_import(
    source_path: &std::path::Path,
    source: &str,
    import: &ImportDeclaration<'_>,
) -> Result<Vec<(String, String)>, MyridError> {
    if import.source.value.display().to_string() != "@myrid/runtime" {
        return Err(source_error(
            source_path,
            source,
            import.source.span.start as usize,
            "only imports from `@myrid/runtime` are supported in this milestone",
        ));
    }
    if import.import_kind != ImportOrExportKind::Value
        || import.phase.is_some()
        || import.with_clause.is_some()
    {
        return Err(source_error(
            source_path,
            source,
            import.span.start as usize,
            "type-only, phased, and attributed imports are not supported",
        ));
    }
    let Some(specifiers) = &import.specifiers else {
        return Err(source_error(
            source_path,
            source,
            import.span.start as usize,
            "side-effect imports are not supported; import a named runtime export",
        ));
    };
    if specifiers.is_empty() {
        return Err(source_error(
            source_path,
            source,
            import.span.start as usize,
            "empty imports are not supported; import a named runtime export",
        ));
    }
    let mut names = Vec::with_capacity(specifiers.len());
    for specifier in specifiers {
        let ImportDeclarationSpecifier::ImportSpecifier(specifier) = specifier else {
            return Err(source_error(
                source_path,
                source,
                specifier.span().start as usize,
                "only named imports from `@myrid/runtime` are supported",
            ));
        };
        if specifier.import_kind != ImportOrExportKind::Value {
            return Err(source_error(
                source_path,
                source,
                specifier.span.start as usize,
                "type-only runtime imports are not supported",
            ));
        }
        let ModuleExportName::IdentifierName(imported) = &specifier.imported else {
            return Err(source_error(
                source_path,
                source,
                specifier.imported.span().start as usize,
                "runtime exports must use identifier names",
            ));
        };
        let imported_name = imported.name.to_string();
        if !matches!(
            imported_name.as_str(),
            "signal" | "effect" | "onCleanup" | "createOwner"
        ) {
            return Err(source_error(
                source_path,
                source,
                specifier.imported.span().start as usize,
                format!("`{imported_name}` is not an exported Myrid runtime API"),
            ));
        }
        names.push((imported_name, specifier.local.name.to_string()));
    }
    Ok(names)
}

fn unique_name(prefix: &str, used_names: &mut HashSet<String>) -> String {
    let mut candidate = prefix.to_owned();
    let mut suffix = 0usize;
    while !used_names.insert(candidate.clone()) {
        suffix += 1;
        candidate = format!("{prefix}{suffix}");
    }
    candidate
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
    used_names: HashSet<String>,
    effect_name: String,
    scope_name: String,
    document_name: String,
    string_name: String,
    needs_effect: bool,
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
            "const {element_name} = {}.createElement({});\n",
            self.document_name,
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
                    "{}.listen({element_name}, {}, ",
                    self.scope_name,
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
                        "const {text_name} = {}.createTextNode({});\n",
                        self.document_name,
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
                            "const {text_name} = {}.createTextNode(\"\");\n",
                            self.document_name
                        ));
                        self.output
                            .push_str(&format!("{element_name}.appendChild({text_name});\n"));
                        self.output.push_str(&format!(
                            "{}(() => {{ {text_name}.data = {}((",
                            self.effect_name, self.string_name
                        ));
                        self.push_expression(expression);
                        self.output.push_str(")); });\n");
                        self.needs_effect = true;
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
        ensure_javascript_expression(self.source_path, self.source, expression)
    }

    fn push_expression(&mut self, expression: &Expression<'_>) {
        let mut codegen = Codegen::new();
        codegen.print_expression(expression);
        self.output.push_str(&codegen.into_source_text());
    }

    fn next_name(&mut self, prefix: &str) -> String {
        loop {
            let name = format!("{prefix}{}", self.next_id);
            self.next_id += 1;
            if self.used_names.insert(name.clone()) {
                return name;
            }
        }
    }

    fn error(&self, offset: usize, message: impl Into<String>) -> MyridError {
        source_error(self.source_path, self.source, offset, message)
    }
}

fn ensure_javascript_expression(
    source_path: &std::path::Path,
    source: &str,
    expression: &Expression<'_>,
) -> Result<(), MyridError> {
    let span = expression.span();
    let expression_text = source
        .get(span.start as usize..span.end as usize)
        .ok_or_else(|| {
            source_error(
                source_path,
                source,
                span.start as usize,
                "could not read the JavaScript expression from the source",
            )
        })?;
    let wrapped = format!("({expression_text})");
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, &wrapped, SourceType::mjs()).parse();
    if !parsed.diagnostics.is_empty() || parsed.fatal_error {
        return Err(source_error(
            source_path,
            source,
            span.start as usize,
            "expression must use JavaScript syntax; TypeScript-only expressions are not lowered yet",
        ));
    }
    Ok(())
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
        let output = compile_tsx(Path::new("src/main.tsx"), source)
            .expect("compile supported TSX")
            .javascript;

        assert!(output.contains("__myridDocument.createElement(\"main\")"));
        assert!(output.contains(".data = __myridString((1 + 2))"));
        assert!(output.contains("__myridScope.listen("));
        assert!(output.contains("\"click\", () => alert(\"hi\")"));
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
        let output = compile_tsx(Path::new("src/main.tsx"), source)
            .expect("compile entity input")
            .javascript;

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

    #[test]
    fn lowers_named_runtime_imports_local_constants_and_reactive_children() {
        let source = "import { signal as state } from '@myrid/runtime';\nfunction App() { const count = state(0); const suffix = '!'; return <p>{count.get()}{suffix}</p>; }";
        let compiled = compile_tsx(Path::new("src/main.tsx"), source)
            .expect("compile the supported reactive component");

        assert!(
            compiled
                .javascript
                .contains("import { signal as state } from \"./runtime.js\";")
        );
        assert!(compiled.javascript.contains("const count = state(0);"));
        assert!(compiled.javascript.contains("const suffix ="));
        assert!(
            compiled
                .javascript
                .contains("import { createOwner as __myridCreateOwner } from \"./runtime.js\";")
        );
        assert!(
            compiled
                .javascript
                .contains("import { effect as __myridEffect } from \"./runtime.js\";")
        );
        assert!(
            compiled
                .javascript
                .contains("__myridEffect(() => { text1.data = __myridString((count.get())); });"),
            "generated JavaScript:\n{}",
            compiled.javascript
        );
        assert!(compiled.javascript.contains("element0.appendChild(text1);"));
        assert!(
            compiled
                .javascript
                .contains("export { __myridMountApp as mountApp };")
        );
        assert!(
            compiled
                .javascript
                .contains("export default __myridMountApp();")
        );
        assert!(
            compiled
                .javascript
                .contains("__myridScope.onCleanup(() => __myridRoot.remove());")
        );
    }

    #[test]
    fn rejects_unresolved_package_imports_with_a_source_location() {
        let source = "import { useState } from 'react';\nfunction App() { return <main />; }";
        let error = compile_tsx(Path::new("src/main.tsx"), source)
            .expect_err("third-party imports are outside this milestone");
        assert!(error.to_string().starts_with("src/main.tsx:1:"));
        assert!(error.to_string().contains("module `react` was not present"));
    }

    #[test]
    fn rejects_runtime_import_aliases_that_collide_with_browser_globals() {
        let source = "import { signal as document } from '@myrid/runtime';\nfunction App() { return <main />; }";
        let error = compile_tsx(Path::new("src/main.tsx"), source)
            .expect_err("runtime aliases must not shadow generated DOM access");
        assert!(error.to_string().starts_with("src/main.tsx:1:"));
        assert!(error.to_string().contains("conflicts with a component"));
    }

    #[test]
    fn uses_an_explicit_runtime_owner_import_without_adding_a_duplicate() {
        let source = "import { createOwner as own } from '@myrid/runtime';\nfunction App() { return <main />; }";
        let compiled =
            compile_tsx(Path::new("src/main.tsx"), source).expect("compile explicit owner import");

        assert!(
            compiled
                .javascript
                .contains("import { createOwner as own } from \"./runtime.js\";")
        );
        assert!(
            !compiled
                .javascript
                .contains("createOwner as __myridCreateOwner")
        );
        assert!(
            compiled
                .javascript
                .contains("const __myridOwner = own((__myridScope) => {")
        );
    }

    #[test]
    fn rejects_destructured_local_constants_with_a_source_location() {
        let source = "function App() { const { count } = { count: 0 }; return <p>{count}</p>; }";
        let error = compile_tsx(Path::new("src/main.tsx"), source)
            .expect_err("destructuring is not part of the supported subset");
        assert!(error.to_string().starts_with("src/main.tsx:1:"));
        assert!(
            error
                .to_string()
                .contains("destructured local declarations")
        );
    }

    #[test]
    fn rejects_typed_local_constants_with_a_source_location() {
        let source = "function App() { const count: number = 0; return <p>{count}</p>; }";
        let error = compile_tsx(Path::new("src/main.tsx"), source)
            .expect_err("local type annotations are not lowered");
        assert!(error.to_string().starts_with("src/main.tsx:1:"));
        assert!(error.to_string().contains("local TypeScript annotations"));
    }
}
