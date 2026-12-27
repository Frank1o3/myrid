use std::{
    collections::{BTreeMap, HashSet},
    path::Path,
};

use oxc_allocator::Allocator;
use oxc_ast::ast::{
    BindingPattern, Declaration, Expression, ImportDeclaration, ImportDeclarationSpecifier,
    ImportOrExportKind, JSXAttributeItem, JSXAttributeName, JSXAttributeValue, JSXChild,
    JSXElement, JSXElementName, JSXFragment, JSXMemberExpression, JSXMemberExpressionObject,
    ModuleExportName, Statement,
};
use oxc_ast_visit::Visit;
use oxc_codegen::Codegen;
use oxc_parser::Parser;
use oxc_semantic::SemanticBuilder;
use oxc_span::{GetSpan, SourceType};
use oxc_syntax::xml_entities::decode_entities;
use oxc_transformer::{JsxOptions, TransformOptions, Transformer};

use crate::{MyridError, error::source_location, module::rewrite_import_specifiers};

const RUNTIME_SPECIFIER: &str = "@myrid/runtime";

/// JavaScript emitted for one compiled `.tsx` module.
#[derive(Debug)]
pub(crate) struct CompiledModule {
    pub(crate) javascript: String,
}

/// Compile a `.tsx` module using Myrid-owned JSX lowering and Oxc TypeScript type removal.
///
/// When `is_app_entry` is true, the module must define a top-level `App` binding and may not use
/// `export default` (which is reserved for the mounted application handle). Reusable component
/// modules preserve all exports and never mount automatically when imported.
pub(crate) fn compile_tsx_with_imports(
    source_path: &Path,
    source: &str,
    resolved_imports: &BTreeMap<String, String>,
    is_app_entry: bool,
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

    let mut has_app_binding = false;
    for statement in &parsed.program.body {
        match statement {
            Statement::ImportDeclaration(import) => {
                if import.source.value.display().to_string() == RUNTIME_SPECIFIER {
                    validate_runtime_import(source_path, source, import)?;
                }
            }
            Statement::FunctionDeclaration(function) => {
                if function.id.as_ref().is_some_and(|id| id.name == "App") {
                    has_app_binding = true;
                }
            }
            Statement::VariableDeclaration(declaration) => {
                if variable_declares_app(declaration) {
                    has_app_binding = true;
                }
            }
            Statement::ExportDeclaration(export) => match &export.declaration {
                Declaration::FunctionDeclaration(function)
                    if function.id.as_ref().is_some_and(|id| id.name == "App") =>
                {
                    has_app_binding = true;
                }
                Declaration::VariableDeclaration(declaration)
                    if variable_declares_app(declaration) =>
                {
                    has_app_binding = true;
                }
                _ => {}
            },
            Statement::ExportDefaultDeclaration(export) if is_app_entry => {
                return Err(source_error(
                    source_path,
                    source,
                    export.span.start as usize,
                    "the primary `app` entry cannot use `export default` because it is reserved for the mounted application handle; use `export function App()` instead",
                ));
            }
            _ => {}
        }
    }

    if is_app_entry && !has_app_binding {
        return Err(source_error(
            source_path,
            source,
            0,
            "the primary `app` entry must define a top-level `App` component",
        ));
    }

    let mut names = IdentifierCollector::default();
    names.visit_program(&parsed.program);
    let mut used_names = names.used;

    let helpers = RuntimeHelpers {
        document: unique_name("__myridDocument", &mut used_names),
        effect: unique_name("__myridEffect", &mut used_names),
        insert: unique_name("__myridInsert", &mut used_names),
        listen: unique_name("__myridListen", &mut used_names),
        set_prop: unique_name("__myridSetProp", &mut used_names),
        apply_props: unique_name("__myridApplyProps", &mut used_names),
        create_children: unique_name("__myridCreateChildren", &mut used_names),
        render_component: unique_name("__myridRenderComponent", &mut used_names),
        mount: unique_name("__myridMount", &mut used_names),
        mount_app: unique_name("__myridMountApp", &mut used_names),
        target: unique_name("__myridTarget", &mut used_names),
    };

    let mut lowerer = Lowerer {
        source_path,
        source,
        used_names,
        helpers,
        next_id: 0,
        needs_document: false,
        needs_effect: false,
        needs_insert: false,
        needs_listen: false,
        needs_set_prop: false,
        needs_apply_props: false,
        needs_create_children: false,
        needs_render_component: false,
    };

    let mut collector = OutermostJsxLowerer {
        lowerer: &mut lowerer,
        replacements: Vec::new(),
        error: None,
    };
    collector.visit_program(&parsed.program);
    if let Some(error) = collector.error {
        return Err(error);
    }

    let mut replacements = collector.replacements;
    replacements.sort_by_key(|(start, _, _)| std::cmp::Reverse(*start));
    let mut lowered_ts = source.to_owned();
    for (start, end, code) in replacements {
        lowered_ts.replace_range(start..end, &code);
    }

    // Re-parse lowered TypeScript (with no JSX remaining) and strip types with Oxc.
    let ts_allocator = Allocator::default();
    let ts_parsed = Parser::new(&ts_allocator, &lowered_ts, SourceType::ts()).parse();
    if let Some(diagnostic) = ts_parsed.diagnostics.first() {
        let location = diagnostic
            .labels
            .first()
            .map(|label| source_location(&lowered_ts, label.offset() as usize));
        return Err(MyridError::source(
            source_path,
            location,
            format!(
                "internal error while lowering TSX to TypeScript: {}",
                diagnostic.message
            ),
        ));
    }
    if ts_parsed.fatal_error {
        return Err(MyridError::source(
            source_path,
            None,
            "the TypeScript parser could not recover after TSX lowering",
        ));
    }

    let mut program = ts_parsed.program;
    let semantic = SemanticBuilder::new()
        .with_excess_capacity(2.0)
        .with_enum_eval(true)
        .build(&program);
    if let Some(diagnostic) = semantic.diagnostics.first() {
        let location = diagnostic
            .labels
            .first()
            .map(|label| source_location(&lowered_ts, label.offset() as usize));
        return Err(MyridError::source(
            source_path,
            location,
            diagnostic.message.to_string(),
        ));
    }

    let options = TransformOptions {
        jsx: JsxOptions::disable(),
        ..TransformOptions::default()
    };
    let transformed = Transformer::new(&ts_allocator, source_path, &options)
        .build_with_scoping(semantic.semantic.into_scoping(), &mut program);
    if let Some(diagnostic) = transformed.diagnostics.first() {
        let location = diagnostic
            .labels
            .first()
            .map(|label| source_location(&lowered_ts, label.offset() as usize));
        return Err(MyridError::source(
            source_path,
            location,
            diagnostic.message.to_string(),
        ));
    }

    let body_code = Codegen::new().build(&program).code;

    let mut helper_imports = Vec::new();
    if lowerer.needs_create_children {
        helper_imports.push(("createChildren", lowerer.helpers.create_children.as_str()));
    }
    if lowerer.needs_effect {
        helper_imports.push(("effect", lowerer.helpers.effect.as_str()));
    }
    if lowerer.needs_insert {
        helper_imports.push(("insert", lowerer.helpers.insert.as_str()));
    }
    if lowerer.needs_listen {
        helper_imports.push(("listen", lowerer.helpers.listen.as_str()));
    }
    if is_app_entry {
        helper_imports.push(("mount", lowerer.helpers.mount.as_str()));
    }
    if lowerer.needs_render_component {
        helper_imports.push(("renderComponent", lowerer.helpers.render_component.as_str()));
    }
    if lowerer.needs_set_prop {
        helper_imports.push(("setProp", lowerer.helpers.set_prop.as_str()));
    }
    if lowerer.needs_apply_props {
        helper_imports.push(("applyProps", lowerer.helpers.apply_props.as_str()));
    }

    let mut assembled = String::new();
    if !helper_imports.is_empty() {
        if !resolved_imports.contains_key(RUNTIME_SPECIFIER) {
            return Err(source_error(
                source_path,
                source,
                0,
                "module `@myrid/runtime` was not present in the project graph",
            ));
        }
        assembled.push_str("import { ");
        for (index, (imported, local)) in helper_imports.iter().enumerate() {
            if index > 0 {
                assembled.push_str(", ");
            }
            assembled.push_str(imported);
            assembled.push_str(" as ");
            assembled.push_str(local);
        }
        assembled.push_str(" } from \"@myrid/runtime\";\n");
    }
    assembled.push_str(&body_code);
    if lowerer.needs_document {
        assembled = insert_after_imports(
            &assembled,
            &format!("const {} = document;\n", lowerer.helpers.document),
        );
    }
    if is_app_entry {
        if !assembled.ends_with('\n') {
            assembled.push('\n');
        }
        assembled.push_str(&format!(
            "function {}({}) {{\nreturn {}(App, {});\n}}\nexport {{ {} as mountApp }};\nexport default {}();\n",
            lowerer.helpers.mount_app,
            lowerer.helpers.target,
            lowerer.helpers.mount,
            lowerer.helpers.target,
            lowerer.helpers.mount_app,
            lowerer.helpers.mount_app,
        ));
    }

    let javascript = rewrite_import_specifiers(source_path, &assembled, resolved_imports)?;
    Ok(CompiledModule { javascript })
}

struct RuntimeHelpers {
    document: String,
    effect: String,
    insert: String,
    listen: String,
    set_prop: String,
    apply_props: String,
    create_children: String,
    render_component: String,
    mount: String,
    mount_app: String,
    target: String,
}

struct Lowerer<'a> {
    source_path: &'a Path,
    source: &'a str,
    used_names: HashSet<String>,
    helpers: RuntimeHelpers,
    next_id: usize,
    needs_document: bool,
    needs_effect: bool,
    needs_insert: bool,
    needs_listen: bool,
    needs_set_prop: bool,
    needs_apply_props: bool,
    needs_create_children: bool,
    needs_render_component: bool,
}

enum ElementKind<'a> {
    Intrinsic(&'a str),
    Component(String),
}

impl<'a> Lowerer<'a> {
    fn emit_standalone_element(&mut self, element: &JSXElement<'a>) -> Result<String, MyridError> {
        self.emit_element_in_context(element, false)
    }

    fn emit_element_in_context(
        &mut self,
        element: &JSXElement<'a>,
        svg_context: bool,
    ) -> Result<String, MyridError> {
        match self.classify_element_name(&element.opening_element.name)? {
            ElementKind::Intrinsic(tag) => {
                let mut body = String::new();
                let root = self.emit_intrinsic_into(&mut body, tag, element, svg_context)?;
                Ok(format!("(() => {{\n{body}return {root};\n}})()"))
            }
            ElementKind::Component(callee) => self.emit_component(&callee, element, svg_context),
        }
    }

    fn emit_standalone_fragment(
        &mut self,
        fragment: &JSXFragment<'a>,
    ) -> Result<String, MyridError> {
        self.emit_fragment_in_context(fragment, false)
    }

    fn emit_fragment_in_context(
        &mut self,
        fragment: &JSXFragment<'a>,
        svg_context: bool,
    ) -> Result<String, MyridError> {
        self.needs_document = true;
        let fragment_var = self.next_name("fragment");
        let mut body = format!(
            "const {fragment_var} = {}.createDocumentFragment();\n",
            self.helpers.document
        );
        self.emit_children_into(&mut body, &fragment_var, &fragment.children, svg_context)?;
        Ok(format!("(() => {{\n{body}return {fragment_var};\n}})()"))
    }

    fn emit_intrinsic_into(
        &mut self,
        output: &mut String,
        tag: &str,
        element: &JSXElement<'a>,
        svg_context: bool,
    ) -> Result<String, MyridError> {
        self.needs_document = true;
        let element_var = self.next_name("element");
        let is_svg = svg_context || tag == "svg";
        output.push_str(&format!(
            "const {element_var} = {}.{}({});\n",
            self.helpers.document,
            if is_svg {
                "createElementNS"
            } else {
                "createElement"
            },
            if is_svg {
                format!(
                    "{}, {}",
                    js_string("http://www.w3.org/2000/svg"),
                    js_string(tag)
                )
            } else {
                js_string(tag)
            }
        ));
        let child_svg_context = is_svg && tag != "foreignObject";

        if element
            .opening_element
            .attributes
            .iter()
            .any(|item| matches!(item, JSXAttributeItem::SpreadAttribute(_)))
        {
            self.emit_spread_attributes(output, &element_var, &element.opening_element.attributes)?;
            self.emit_children_into(output, &element_var, &element.children, child_svg_context)?;
            return Ok(element_var);
        }

        let mut seen_attrs = HashSet::new();
        for item in &element.opening_element.attributes {
            let JSXAttributeItem::Attribute(attribute) = item else {
                return Err(self.error(
                    item.span().start as usize,
                    "spread attributes are not supported",
                ));
            };
            let JSXAttributeName::Identifier(attr_name) = &attribute.name else {
                return Err(self.error(
                    attribute.span.start as usize,
                    "namespaced attributes are not supported",
                ));
            };
            let raw_name = attr_name.name.as_str();
            let normalized = if raw_name == "className" {
                "class"
            } else {
                raw_name
            };
            if !seen_attrs.insert(normalized.to_owned()) {
                return Err(self.error(
                    attribute.span.start as usize,
                    format!("duplicate attribute `{raw_name}` is not supported"),
                ));
            }
            if raw_name == "children" {
                return Err(self.error(
                    attribute.span.start as usize,
                    "intrinsic elements accept JSX children directly instead of a `children` attribute",
                ));
            }

            if let Some(event_name) = supported_event_name(raw_name) {
                let Some(JSXAttributeValue::ExpressionContainer(container)) = &attribute.value
                else {
                    return Err(self.error(
                        attribute.span.start as usize,
                        format!("`{raw_name}` must have a JavaScript expression value"),
                    ));
                };
                let Some(expression) = container.expression.as_expression() else {
                    return Err(self.error(
                        attribute.span.start as usize,
                        format!("`{raw_name}` must have a JavaScript expression value"),
                    ));
                };
                if is_literal_non_listener(expression) {
                    return Err(self.error(
                        expression.span().start as usize,
                        format!("`{raw_name}` must receive a function or EventListenerObject"),
                    ));
                }
                let expr_code = self.lower_expression(expression)?;
                self.needs_listen = true;
                output.push_str(&format!(
                    "{}({element_var}, {}, {expr_code});\n",
                    self.helpers.listen,
                    js_string(event_name)
                ));
                continue;
            }
            if is_event_prop_name(raw_name) {
                return Err(self.error(
                    attribute.span.start as usize,
                    format!(
                        "event `{raw_name}` is not supported; supported events are onClick, onInput, onChange, onSubmit, onFocus, onBlur, onKeyDown, and onKeyUp"
                    ),
                ));
            }

            match &attribute.value {
                None => {
                    if is_boolean_dom_prop(normalized) {
                        self.needs_set_prop = true;
                        output.push_str(&format!(
                            "{}({element_var}, {}, true);\n",
                            self.helpers.set_prop,
                            js_string(normalized)
                        ));
                    } else {
                        output.push_str(&format!(
                            "{element_var}.setAttribute({}, \"\");\n",
                            js_string(normalized)
                        ));
                    }
                }
                Some(JSXAttributeValue::StringLiteral(literal)) => {
                    let value = decode_jsx_entities(&literal.value.display().to_string()).map_err(
                        |()| {
                            self.error(
                                attribute.span.start as usize,
                                "isolated surrogate character references are not supported",
                            )
                        },
                    )?;
                    output.push_str(&format!(
                        "{element_var}.setAttribute({}, {});\n",
                        js_string(normalized),
                        js_string(&value)
                    ));
                }
                Some(JSXAttributeValue::ExpressionContainer(container)) => {
                    let Some(expression) = container.expression.as_expression() else {
                        return Err(self.error(
                            attribute.span.start as usize,
                            format!("attribute `{raw_name}` cannot have an empty expression"),
                        ));
                    };
                    let expr_code = self.lower_expression(expression)?;
                    self.needs_effect = true;
                    self.needs_set_prop = true;
                    output.push_str(&format!(
                        "{}(() => {{ {}({element_var}, {}, ({expr_code})); }});\n",
                        self.helpers.effect,
                        self.helpers.set_prop,
                        js_string(normalized)
                    ));
                }
                Some(JSXAttributeValue::Element(_) | JSXAttributeValue::Fragment(_)) => {
                    return Err(self.error(
                        attribute.span.start as usize,
                        "wrap JSX attribute values in `{...}`",
                    ));
                }
            }
        }

        self.emit_children_into(output, &element_var, &element.children, child_svg_context)?;
        Ok(element_var)
    }

    fn emit_component(
        &mut self,
        callee: &str,
        element: &JSXElement<'a>,
        svg_context: bool,
    ) -> Result<String, MyridError> {
        let mut props = Vec::new();
        let mut seen_props = HashSet::new();
        let mut has_children_attr = false;

        for item in &element.opening_element.attributes {
            let attribute = match item {
                JSXAttributeItem::Attribute(attribute) => attribute,
                JSXAttributeItem::SpreadAttribute(spread) => {
                    let spread_code = self.lower_expression(&spread.argument)?;
                    props.push(format!("...({spread_code})"));
                    continue;
                }
            };
            let JSXAttributeName::Identifier(attr_name) = &attribute.name else {
                return Err(self.error(
                    attribute.span.start as usize,
                    "namespaced attributes are not supported",
                ));
            };
            let name = attr_name.name.as_str();
            if !seen_props.insert(name.to_owned()) {
                return Err(self.error(
                    attribute.span.start as usize,
                    format!("duplicate component property `{name}` is not supported"),
                ));
            }
            if name == "children" {
                has_children_attr = true;
            }
            let value_code = match &attribute.value {
                None => "true".to_owned(),
                Some(JSXAttributeValue::StringLiteral(literal)) => {
                    let decoded = decode_jsx_entities(&literal.value.display().to_string())
                        .map_err(|()| {
                            self.error(
                                attribute.span.start as usize,
                                "isolated surrogate character references are not supported",
                            )
                        })?;
                    js_string(&decoded)
                }
                Some(JSXAttributeValue::ExpressionContainer(container)) => {
                    let Some(expression) = container.expression.as_expression() else {
                        return Err(self.error(
                            attribute.span.start as usize,
                            format!("property `{name}` cannot have an empty expression"),
                        ));
                    };
                    format!("({})", self.lower_expression(expression)?)
                }
                Some(JSXAttributeValue::Element(nested)) => self.emit_standalone_element(nested)?,
                Some(JSXAttributeValue::Fragment(fragment)) => {
                    self.emit_standalone_fragment(fragment)?
                }
            };
            props.push(format!("{}: {value_code}", render_prop_key(name)));
        }

        let has_jsx_children = has_meaningful_children(&element.children);
        if has_children_attr && has_jsx_children {
            return Err(self.error(
                element.opening_element.span.start as usize,
                "cannot specify both a `children` attribute and JSX children on the same component",
            ));
        }

        if has_jsx_children {
            let parent_var = self.next_name("parent");
            let mut body = String::new();
            self.emit_children_into(&mut body, &parent_var, &element.children, svg_context)?;
            self.needs_create_children = true;
            props.push(format!(
                "children: {}(({parent_var}) => {{\n{body}}})",
                self.helpers.create_children
            ));
        }

        self.needs_render_component = true;
        if props.is_empty() {
            Ok(format!("{}({callee}, {{}})", self.helpers.render_component))
        } else {
            Ok(format!(
                "{}({callee}, {{ {} }})",
                self.helpers.render_component,
                props.join(", ")
            ))
        }
    }

    fn emit_spread_attributes(
        &mut self,
        output: &mut String,
        element_var: &str,
        attributes: &[JSXAttributeItem<'a>],
    ) -> Result<(), MyridError> {
        let mut props = Vec::with_capacity(attributes.len());
        let mut seen_attrs = HashSet::new();
        for item in attributes {
            match item {
                JSXAttributeItem::SpreadAttribute(spread) => {
                    let code = self.lower_expression(&spread.argument)?;
                    props.push(format!("...({code})"));
                }
                JSXAttributeItem::Attribute(attribute) => {
                    let JSXAttributeName::Identifier(name) = &attribute.name else {
                        return Err(self.error(
                            attribute.span.start as usize,
                            "namespaced attributes are not supported",
                        ));
                    };
                    let raw_name = name.name.as_str();
                    let normalized = if raw_name == "className" {
                        "class"
                    } else {
                        raw_name
                    };
                    if !seen_attrs.insert(normalized.to_owned()) {
                        return Err(self.error(
                            attribute.span.start as usize,
                            format!("duplicate attribute `{raw_name}` is not supported"),
                        ));
                    }
                    if raw_name == "children" {
                        return Err(self.error(
                            attribute.span.start as usize,
                            "intrinsic elements accept JSX children directly instead of a `children` attribute",
                        ));
                    }
                    if is_event_prop_name(raw_name) {
                        if supported_event_name(raw_name).is_none() {
                            return Err(self.error(
                                attribute.span.start as usize,
                                format!("event `{raw_name}` is not supported"),
                            ));
                        }
                        let Some(JSXAttributeValue::ExpressionContainer(container)) =
                            &attribute.value
                        else {
                            return Err(self.error(
                                attribute.span.start as usize,
                                format!("`{raw_name}` must have a JavaScript expression value"),
                            ));
                        };
                        if container
                            .expression
                            .as_expression()
                            .is_some_and(is_literal_non_listener)
                        {
                            return Err(self.error(
                                container.expression.span().start as usize,
                                format!(
                                    "`{raw_name}` must receive a function or EventListenerObject"
                                ),
                            ));
                        }
                    }
                    let value_code = match &attribute.value {
                        None => "true".to_owned(),
                        Some(JSXAttributeValue::StringLiteral(literal)) => {
                            let decoded = decode_jsx_entities(&literal.value.display().to_string())
                                .map_err(|()| {
                                    self.error(
                                        attribute.span.start as usize,
                                        "isolated surrogate character references are not supported",
                                    )
                                })?;
                            js_string(&decoded)
                        }
                        Some(JSXAttributeValue::ExpressionContainer(container)) => {
                            let Some(expression) = container.expression.as_expression() else {
                                return Err(self.error(
                                    attribute.span.start as usize,
                                    format!(
                                        "attribute `{raw_name}` cannot have an empty expression"
                                    ),
                                ));
                            };
                            format!("({})", self.lower_expression(expression)?)
                        }
                        Some(JSXAttributeValue::Element(nested)) => {
                            self.emit_standalone_element(nested)?
                        }
                        Some(JSXAttributeValue::Fragment(fragment)) => {
                            self.emit_standalone_fragment(fragment)?
                        }
                    };
                    props.push(format!("{}: {value_code}", render_prop_key(normalized)));
                }
            }
        }
        self.needs_apply_props = true;
        output.push_str(&format!(
            "{}({element_var}, () => ({{ {} }}));\n",
            self.helpers.apply_props,
            props.join(", ")
        ));
        Ok(())
    }

    fn emit_children_into(
        &mut self,
        output: &mut String,
        parent_var: &str,
        children: &[JSXChild<'a>],
        svg_context: bool,
    ) -> Result<(), MyridError> {
        for child in children {
            match child {
                JSXChild::Text(text) if !text.value.trim().is_empty() => {
                    self.needs_document = true;
                    let text_var = self.next_name("text");
                    let decoded = decode_jsx_entities(text.value.as_str()).map_err(|()| {
                        self.error(
                            text.span.start as usize,
                            "isolated surrogate character references are not supported",
                        )
                    })?;
                    output.push_str(&format!(
                        "const {text_var} = {}.createTextNode({});\n{parent_var}.appendChild({text_var});\n",
                        self.helpers.document,
                        js_string(&decoded)
                    ));
                }
                JSXChild::Text(_) => {}
                JSXChild::Element(child_element) => {
                    match self.classify_element_name(&child_element.opening_element.name)? {
                        ElementKind::Intrinsic(tag) => {
                            let child_var =
                                self.emit_intrinsic_into(output, tag, child_element, svg_context)?;
                            output.push_str(&format!("{parent_var}.appendChild({child_var});\n"));
                        }
                        ElementKind::Component(callee) => {
                            let child_var = self.next_name("component");
                            let code = self.emit_component(&callee, child_element, svg_context)?;
                            output.push_str(&format!(
                                "const {child_var} = {code};\n{parent_var}.appendChild({child_var});\n"
                            ));
                        }
                    }
                }
                JSXChild::ExpressionContainer(container) => {
                    if let Some(expression) = container.expression.as_expression() {
                        let expr_code = self.lower_expression(expression)?;
                        self.needs_insert = true;
                        output.push_str(&format!(
                            "{}({parent_var}, () => ({expr_code}));\n",
                            self.helpers.insert
                        ));
                    }
                }
                JSXChild::Fragment(fragment) => {
                    let fragment_var = self.next_name("fragment");
                    let rendered = self.emit_fragment_in_context(fragment, svg_context)?;
                    output.push_str(&format!(
                        "const {fragment_var} = {rendered};\n{parent_var}.appendChild({fragment_var});\n"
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
        Ok(())
    }

    fn lower_expression(&mut self, expression: &Expression<'a>) -> Result<String, MyridError> {
        let span = expression.span();
        let start_offset = span.start as usize;
        let end_offset = span.end as usize;
        let slice = self.source.get(start_offset..end_offset).ok_or_else(|| {
            self.error(
                start_offset,
                "could not read expression text from source file",
            )
        })?;

        let mut collector = OutermostJsxLowerer {
            lowerer: self,
            replacements: Vec::new(),
            error: None,
        };
        collector.visit_expression(expression);
        if let Some(error) = collector.error {
            return Err(error);
        }

        let mut replacements = collector.replacements;
        replacements.sort_by_key(|(start, _, _)| std::cmp::Reverse(*start));
        let mut lowered = slice.to_owned();
        for (start, end, code) in replacements {
            lowered.replace_range(start - start_offset..end - start_offset, &code);
        }
        Ok(lowered)
    }

    fn classify_element_name(
        &self,
        name: &JSXElementName<'a>,
    ) -> Result<ElementKind<'a>, MyridError> {
        match name {
            JSXElementName::Identifier(identifier) => {
                let raw = identifier.name.as_str();
                if raw.is_empty() {
                    return Err(self.error(
                        identifier.span.start as usize,
                        "element name must not be empty",
                    ));
                }
                if raw.as_bytes()[0].is_ascii_uppercase() {
                    Ok(ElementKind::Component(raw.to_owned()))
                } else {
                    Ok(ElementKind::Intrinsic(raw))
                }
            }
            JSXElementName::MemberExpression(member) => {
                Ok(ElementKind::Component(self.render_member_name(member)?))
            }
            JSXElementName::NamespacedName(_) => Err(self.error(
                name.span().start as usize,
                "namespaced JSX element names are not supported",
            )),
            JSXElementName::ThisExpression(_) => Err(self.error(
                name.span().start as usize,
                "this-based component references are not supported",
            )),
            JSXElementName::IdentifierReference(identifier) => {
                Ok(ElementKind::Component(identifier.name.to_string()))
            }
        }
    }

    fn render_member_name(&self, member: &JSXMemberExpression<'a>) -> Result<String, MyridError> {
        let object = match &member.object {
            JSXMemberExpressionObject::IdentifierReference(identifier) => {
                identifier.name.to_string()
            }
            JSXMemberExpressionObject::MemberExpression(nested) => {
                self.render_member_name(nested)?
            }
            JSXMemberExpressionObject::ThisExpression(expr) => {
                return Err(self.error(
                    expr.span.start as usize,
                    "this-based component references are not supported",
                ));
            }
        };
        Ok(format!("{object}.{}", member.property.name))
    }

    fn next_name(&mut self, prefix: &str) -> String {
        loop {
            let candidate = format!("__myrid_{prefix}{}", self.next_id);
            self.next_id += 1;
            if self.used_names.insert(candidate.clone()) {
                return candidate;
            }
        }
    }

    fn error(&self, offset: usize, message: impl Into<String>) -> MyridError {
        source_error(self.source_path, self.source, offset, message)
    }
}

struct OutermostJsxLowerer<'a, 'b> {
    lowerer: &'b mut Lowerer<'a>,
    replacements: Vec<(usize, usize, String)>,
    error: Option<MyridError>,
}

impl<'a> Visit<'a> for OutermostJsxLowerer<'a, '_> {
    fn visit_jsx_element(&mut self, element: &JSXElement<'a>) {
        if self.error.is_some() {
            return;
        }
        match self.lowerer.emit_standalone_element(element) {
            Ok(code) => {
                self.replacements.push((
                    element.span.start as usize,
                    element.span.end as usize,
                    code,
                ));
            }
            Err(error) => {
                self.error = Some(error);
            }
        }
    }

    fn visit_jsx_fragment(&mut self, fragment: &oxc_ast::ast::JSXFragment<'a>) {
        if self.error.is_some() {
            return;
        }
        match self.lowerer.emit_standalone_fragment(fragment) {
            Ok(code) => self.replacements.push((
                fragment.span.start as usize,
                fragment.span.end as usize,
                code,
            )),
            Err(error) => self.error = Some(error),
        }
    }
}

#[derive(Default)]
struct IdentifierCollector {
    used: HashSet<String>,
}

impl<'a> Visit<'a> for IdentifierCollector {
    fn visit_binding_identifier(&mut self, identifier: &oxc_ast::ast::BindingIdentifier<'a>) {
        self.used.insert(identifier.name.to_string());
    }

    fn visit_identifier_reference(&mut self, identifier: &oxc_ast::ast::IdentifierReference<'a>) {
        self.used.insert(identifier.name.to_string());
    }
}

fn validate_runtime_import(
    source_path: &Path,
    source: &str,
    import: &ImportDeclaration<'_>,
) -> Result<(), MyridError> {
    if import.import_kind == ImportOrExportKind::Type {
        return Ok(());
    }
    if import.phase.is_some() || import.with_clause.is_some() {
        return Err(source_error(
            source_path,
            source,
            import.span.start as usize,
            "phased and attributed runtime imports are not supported",
        ));
    }
    let Some(specifiers) = &import.specifiers else {
        return Err(source_error(
            source_path,
            source,
            import.span.start as usize,
            "side-effect imports from `@myrid/runtime` are not supported; import a named export",
        ));
    };
    if specifiers.is_empty() {
        return Err(source_error(
            source_path,
            source,
            import.span.start as usize,
            "empty imports from `@myrid/runtime` are not supported; import a named export",
        ));
    }
    for specifier in specifiers {
        let ImportDeclarationSpecifier::ImportSpecifier(specifier) = specifier else {
            return Err(source_error(
                source_path,
                source,
                specifier.span().start as usize,
                "only named imports from `@myrid/runtime` are supported",
            ));
        };
        if specifier.import_kind == ImportOrExportKind::Type {
            continue;
        }
        let ModuleExportName::IdentifierName(imported) = &specifier.imported else {
            return Err(source_error(
                source_path,
                source,
                specifier.imported.span().start as usize,
                "runtime exports must use identifier names",
            ));
        };
        let imported_name = imported.name.as_str();
        if !matches!(
            imported_name,
            "signal"
                | "computed"
                | "batch"
                | "untrack"
                | "createReducer"
                | "effect"
                | "onCleanup"
                | "createOwner"
                | "createContext"
                | "onMount"
                | "useContext"
                | "withContext"
                | "createChildren"
                | "Fragment"
                | "Portal"
                | "keyed"
                | "mount"
                | "renderComponent"
                | "listen"
                | "setProp"
                | "applyProps"
                | "insert"
                | "resource"
                | "ResourceTimeoutError"
                | "ResourceBoundary"
                | "ErrorBoundary"
                | "scheduleModulePreloads"
                | "shouldPreloadModules"
                | "loadModuleWithStyles"
        ) {
            return Err(source_error(
                source_path,
                source,
                specifier.imported.span().start as usize,
                format!("`{imported_name}` is not an exported Myrid runtime API"),
            ));
        }
    }
    Ok(())
}

fn variable_declares_app(declaration: &oxc_ast::ast::VariableDeclaration<'_>) -> bool {
    declaration.declarations.iter().any(|declarator| {
        matches!(
            &declarator.id,
            BindingPattern::BindingIdentifier(identifier) if identifier.name == "App"
        )
    })
}

fn has_meaningful_children(children: &[JSXChild<'_>]) -> bool {
    children.iter().any(|child| match child {
        JSXChild::Text(text) => !text.value.trim().is_empty(),
        JSXChild::ExpressionContainer(container) => container.expression.as_expression().is_some(),
        JSXChild::Element(_) | JSXChild::Fragment(_) | JSXChild::Spread(_) => true,
    })
}

fn supported_event_name(name: &str) -> Option<&'static str> {
    match name {
        "onClick" => Some("click"),
        "onInput" => Some("input"),
        "onChange" => Some("change"),
        "onSubmit" => Some("submit"),
        "onFocus" => Some("focus"),
        "onBlur" => Some("blur"),
        "onKeyDown" => Some("keydown"),
        "onKeyUp" => Some("keyup"),
        _ => None,
    }
}

fn is_event_prop_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    bytes.len() >= 3 && bytes[0] == b'o' && bytes[1] == b'n' && bytes[2].is_ascii_uppercase()
}

fn is_boolean_dom_prop(name: &str) -> bool {
    matches!(
        name,
        "disabled" | "hidden" | "required" | "checked" | "readOnly" | "multiple" | "selected"
    )
}

fn is_literal_non_listener(expression: &Expression<'_>) -> bool {
    matches!(
        expression,
        Expression::NumericLiteral(_)
            | Expression::StringLiteral(_)
            | Expression::BooleanLiteral(_)
            | Expression::NullLiteral(_)
            | Expression::BigIntLiteral(_)
            | Expression::RegExpLiteral(_)
            | Expression::TemplateLiteral(_)
            | Expression::ObjectExpression(_)
            | Expression::ArrayExpression(_)
    )
}

fn render_prop_key(name: &str) -> String {
    let mut chars = name.chars();
    let valid_ident = chars
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic() || first == '_' || first == '$')
        && chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '$');
    if valid_ident {
        name.to_owned()
    } else {
        js_string(name)
    }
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

fn insert_after_imports(source: &str, statement: &str) -> String {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, SourceType::mjs()).parse();
    let insert_at = parsed
        .program
        .body
        .iter()
        .take_while(|item| matches!(item, Statement::ImportDeclaration(_)))
        .last()
        .map_or(0, |item| {
            let end = item.span().end as usize;
            if source.as_bytes().get(end) == Some(&b'\n') {
                end + 1
            } else {
                end
            }
        });
    let mut updated = String::with_capacity(source.len() + statement.len() + 1);
    updated.push_str(&source[..insert_at]);
    if insert_at > 0 && !updated.ends_with('\n') {
        updated.push('\n');
    }
    updated.push_str(statement);
    updated.push_str(&source[insert_at..]);
    updated
}

fn source_error(
    source_path: &Path,
    source: &str,
    offset: usize,
    message: impl Into<String>,
) -> MyridError {
    MyridError::source(source_path, Some(source_location(source, offset)), message)
}

#[cfg(test)]
mod tests {
    use std::{collections::BTreeMap, path::Path};

    use super::compile_tsx_with_imports;

    fn compile(source: &str, is_app_entry: bool) -> Result<String, crate::MyridError> {
        let imports = BTreeMap::from([
            ("@myrid/runtime".to_owned(), "./runtime.js".to_owned()),
            ("./Card".to_owned(), "./Card.tsx.js".to_owned()),
            ("./Button".to_owned(), "./Button.tsx.js".to_owned()),
        ]);
        compile_tsx_with_imports(Path::new("src/main.tsx"), source, &imports, is_app_entry)
            .map(|compiled| compiled.javascript)
    }

    #[test]
    fn lowers_component_composition_props_and_lazy_children() {
        let source = "\
import { Card } from './Card';
import { Button } from './Button';
export function App() {
  return (
    <main class=\"application\">
      <Card title=\"Welcome\" count={2} active>
        <p>Hello from Myrid.</p>
        <Button label=\"Continue\" onClick={(event: MouseEvent) => console.log(event.type)} />
      </Card>
    </main>
  );
}
";
        let output = compile(source, true).expect("compile composed app");
        assert!(output.contains("import { Card } from \"./Card.tsx.js\";"));
        assert!(output.contains("import { Button } from \"./Button.tsx.js\";"));
        assert!(output.contains("renderComponent as __myridRenderComponent"));
        assert!(output.contains("createChildren as __myridCreateChildren"));
        assert!(output.contains("mount as __myridMount"));
        assert!(
            output.contains("__myridRenderComponent(Card, {\n\t\t\ttitle: \"Welcome\",\n\t\t\tcount: 2,\n\t\t\tactive: true,\n\t\t\tchildren: __myridCreateChildren("),
            "unexpected output:\n{output}"
        );
        assert!(
            output.contains("__myridRenderComponent(Button, {\n\t\t\t\t\tlabel: \"Continue\",\n\t\t\t\t\tonClick: ((event) => console.log(event.type))\n\t\t\t\t})"),
            "unexpected output:\n{output}"
        );
        assert!(output.contains("export { __myridMountApp as mountApp };"));
        assert!(output.contains("export default __myridMountApp();"));
        assert!(!output.contains(": MouseEvent"));
        for forbidden in ["React", "require(", "process.", "Buffer", "node:"] {
            assert!(!output.contains(forbidden), "unexpected `{forbidden}`");
        }
    }

    #[test]
    fn compiles_reusable_component_module_without_auto_mounting() {
        let source = "\
import type { ChildContent } from '@myrid/runtime';
export interface ButtonProps {
  label: string;
  disabled?: boolean;
  onClick?: (event: MouseEvent) => void;
  children?: ChildContent;
}
export default function Button(props: ButtonProps) {
  return (
    <button class=\"button\" disabled={props.disabled} onClick={props.onClick}>
      {props.label}
      {props.children}
    </button>
  );
}
";
        let output = compile(source, false).expect("compile reusable component");
        assert!(output.contains("export default function Button(props)"));
        assert!(output.contains("__myridSetProp("));
        assert!(output.contains("__myridListen("));
        assert!(output.contains("__myridInsert("));
        assert!(!output.contains("mountApp"));
        assert!(!output.contains("interface ButtonProps"));
        assert!(!output.contains(": ButtonProps"));
        assert!(!output.contains("ChildContent"));
    }

    #[test]
    fn decodes_xml_entities_and_rejects_isolated_surrogates() {
        let ok = compile(
            "export function Label() { return <p title=\"Tom &amp; Jerry\">Rock &amp; roll</p>; }",
            false,
        )
        .expect("compile entities");
        assert!(ok.contains("setAttribute(\"title\", \"Tom & Jerry\")"));
        assert!(ok.contains("createTextNode(\"Rock & roll\")"));

        let err = compile("export function Bad() { return <p>&#xD800;</p>; }", false)
            .expect_err("surrogate fails");
        assert!(err.to_string().starts_with("src/main.tsx:1:"));
        assert!(err.to_string().contains("isolated surrogate"));
    }

    #[test]
    fn rejects_invalid_jsx_and_event_constructs_with_locations() {
        let fragment = compile(
            "export function App() { return <><h1>Title</h1><p>Detail</p></>; }",
            true,
        )
        .expect("fragments lower to document fragments");
        assert!(fragment.contains("createDocumentFragment()"));
        assert!(fragment.contains("appendChild("));

        let spread = compile(
            "export function Card(props: any) { return <div {...props} title=\"fixed\" />; }",
            false,
        )
        .expect("spread attributes lower through reactive applyProps");
        assert!(spread.contains("applyProps"));
        assert!(spread.contains("...props"));
        assert!(spread.contains("title: \"fixed\""));

        let component_spread = compile(
            "import { Card } from './Card'; export function App(props: any) { return <Card {...props} id=\"main\" />; }",
            true,
        )
        .expect("component spreads preserve property order");
        assert!(component_spread.contains("...props"));
        assert!(component_spread.contains("id: \"main\""));

        let bad_event = compile(
            "export function Btn() { return <button onClick={123} />; }",
            false,
        )
        .expect_err("literal event rejected");
        assert!(
            bad_event
                .to_string()
                .contains("function or EventListenerObject")
        );

        let unknown_event = compile(
            "export function Btn() { return <button onHover={() => {}} />; }",
            false,
        )
        .expect_err("unsupported event rejected");
        assert!(unknown_event.to_string().contains("not supported"));

        let dup_children = compile(
            "import { Card } from './Card'; export function App() { return <Card children={null}><p /></Card>; }",
            true,
        )
        .expect_err("duplicate children rejected");
        assert!(
            dup_children
                .to_string()
                .contains("both a `children` attribute and JSX children")
        );

        let dup_prop = compile(
            "import { Card } from './Card'; export function App() { return <Card title=\"a\" title=\"b\" />; }",
            true,
        )
        .expect_err("duplicate prop rejected");
        assert!(
            dup_prop
                .to_string()
                .contains("duplicate component property")
        );

        let default_app = compile("export default function App() { return <main />; }", true)
            .expect_err("default export on primary app entry rejected");
        assert!(default_app.to_string().contains("export default"));

        let bad_runtime = compile(
            "import { useState } from '@myrid/runtime'; export function App() { return <main />; }",
            true,
        )
        .expect_err("invalid runtime import rejected");
        assert!(
            bad_runtime
                .to_string()
                .contains("not an exported Myrid runtime API")
        );
    }

    #[test]
    fn creates_svg_descendants_in_the_svg_namespace_and_exits_at_foreign_object() {
        let output = compile(
            "export function Icon() { return <svg viewBox=\"0 0 16 16\"><g><path d=\"M0 0\" /></g><foreignObject><div className=\"html\" /></foreignObject></svg>; }",
            false,
        )
        .expect("compile SVG and foreignObject descendants");
        assert!(output.contains("createElementNS(\"http://www.w3.org/2000/svg\", \"svg\")"));
        assert!(output.contains("createElementNS(\"http://www.w3.org/2000/svg\", \"path\")"));
        assert!(output.contains("createElement(\"div\")"));
    }

    #[test]
    fn accepts_the_public_runtime_async_and_reactive_exports() {
        let output = compile(
            "import { ResourceBoundary, resource, computed, batch, keyed } from '@myrid/runtime'; export function App() { const value = resource(() => 1, async () => 2); const derived = computed(() => value.data()); batch(() => {}); keyed(document.body, () => [], (item) => item, () => document.createElement('p')); return <ResourceBoundary resource={value} render={() => String(derived.get())} />; }",
            false,
        )
        .expect("public runtime APIs are accepted by TSX compilation");
        assert!(output.contains("ResourceBoundary"));
        assert!(output.contains("from \"./runtime.js\""));
    }

    #[test]
    fn avoids_helper_name_collisions_with_user_bindings() {
        let source = "\
const __myridDocument = 'user';
const __myridRenderComponent = 'user';
import { Card } from './Card';
export function App() {
  return <main>{__myridDocument}{__myridRenderComponent}<Card /></main>;
}
";
        let output = compile(source, true).expect("compile with colliding identifiers");
        assert!(output.contains("__myridDocument1"));
        assert!(output.contains("__myridRenderComponent1"));
    }

    #[test]
    fn lowers_member_expression_components_and_jsx_props() {
        let source = "\
import { Card } from './Card';
const UI = { Card };
export function App() {
  return <UI.Card header={<Card title=\"inner\" />} />;
}
";
        let output = compile(source, true).expect("compile member expression component");
        assert!(output.contains("__myridRenderComponent(UI.Card, { header: __myridRenderComponent(Card, { title: \"inner\" }) })"));
    }

    #[test]
    fn parser_errors_include_source_line_and_column() {
        let error = compile("export function App() {\n  return <main>;", true)
            .expect_err("invalid TSX must fail");
        let message = error.to_string();
        assert!(message.starts_with("src/main.tsx:2:"), "{message}");
        assert!(message.contains("expected"), "{message}");
    }

    #[test]
    fn lowers_aliased_runtime_import_and_reactive_signal_child() {
        let source = "\
import { signal as state } from '@myrid/runtime';
export function App() {
  const count = state(0);
  const suffix = '!';
  return <p>{count.get()}{suffix}</p>;
}
";
        let output = compile(source, true).expect("compile aliased runtime import");
        assert!(output.contains("import { signal as state } from \"./runtime.js\";"));
        assert!(output.contains("const count = state(0);"));
        assert!(output.contains("__myridInsert(__myrid_element0, () => count.get());"));
        assert!(output.contains("__myridInsert(__myrid_element0, () => suffix);"));
    }

    #[test]
    fn rejects_unresolved_package_import_with_source_location() {
        let source = "import { useState } from 'react';\nexport function App() { return <main>{useState}</main>; }";
        let error = compile(source, true).expect_err("unmapped package import must fail");
        assert!(error.to_string().starts_with("src/main.tsx:"));
        assert!(error.to_string().contains("module `react` was not present"));
    }
}
