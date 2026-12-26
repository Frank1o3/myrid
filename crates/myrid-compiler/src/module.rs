use std::{collections::BTreeMap, path::Path};

use oxc_allocator::Allocator;
use oxc_ast::ast::Statement;
use oxc_ast_visit::{Visit, walk};
use oxc_codegen::Codegen;
use oxc_parser::Parser;
use oxc_semantic::SemanticBuilder;
use oxc_span::{SourceType, Span};
use oxc_transformer::{JsxOptions, TransformOptions, Transformer};

use crate::{MyridError, error::source_location};

const RUNTIME_PLACEHOLDER: &str = "myrid-internal:runtime";

pub(crate) fn rewrite_dynamic_imports_with_styles(
    source_path: &Path,
    source: &str,
    stylesheet_urls: &BTreeMap<String, Vec<String>>,
) -> Result<String, MyridError> {
    if stylesheet_urls.is_empty() {
        return Ok(source.to_owned());
    }
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, SourceType::mjs()).parse();
    if let Some(diagnostic) = parsed.diagnostics.first() {
        return Err(MyridError::source(
            source_path,
            None,
            diagnostic.message.to_string(),
        ));
    }
    let mut imports = DynamicStyleImports::default();
    imports.visit_program(&parsed.program);
    let mut alias_index = 0;
    let alias = loop {
        let alias = format!("__myridLoadModuleWithStyles{alias_index}");
        if !source.contains(&alias) {
            break alias;
        }
        alias_index += 1;
    };
    let mut rewritten = source.to_owned();
    for (span, specifier) in imports.imports.into_iter().rev() {
        let Some(urls) = stylesheet_urls.get(&specifier) else {
            continue;
        };
        let expression = &source[span.start as usize..span.end as usize];
        let urls = serde_json::to_string(urls).expect("serialize stylesheet URLs");
        rewritten.replace_range(
            span.start as usize..span.end as usize,
            &format!("{alias}({urls}, () => {expression})"),
        );
    }
    if rewritten != source {
        rewritten.insert_str(
            0,
            &format!(
                "import {{ loadModuleWithStyles as {alias} }} from \"{RUNTIME_PLACEHOLDER}\";\n"
            ),
        );
    }
    Ok(rewritten)
}

#[derive(Default)]
struct ModuleRestrictions {
    jsx: Option<Span>,
}

impl<'a> Visit<'a> for ModuleRestrictions {
    fn visit_jsx_element(&mut self, element: &oxc_ast::ast::JSXElement<'a>) {
        self.jsx.get_or_insert(element.span);
        walk::walk_jsx_element(self, element);
    }

    fn visit_jsx_fragment(&mut self, fragment: &oxc_ast::ast::JSXFragment<'a>) {
        self.jsx.get_or_insert(fragment.span);
        walk::walk_jsx_fragment(self, fragment);
    }
}

/// Strip TypeScript syntax from a project module and rewrite its static imports.
pub(crate) fn compile_typescript_module(
    source_path: &Path,
    source: &str,
    resolved_imports: &BTreeMap<String, String>,
) -> Result<String, MyridError> {
    let allocator = Allocator::default();
    let source_type = source_type(source_path).ok_or_else(|| {
        MyridError::config(
            source_path,
            None,
            "only project-local .ts, .tsx, .js, and .mjs modules are supported",
        )
    })?;
    let parsed = Parser::new(&allocator, source, source_type).parse();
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
            "the TypeScript parser could not recover from this input",
        ));
    }

    let mut restrictions = ModuleRestrictions::default();
    restrictions.visit_program(&parsed.program);
    if let Some(span) = restrictions.jsx {
        return Err(source_error(
            source_path,
            source,
            span.start as usize,
            "JSX is only supported in .tsx modules lowered by Myrid",
        ));
    }

    let mut program = parsed.program;
    let semantic = SemanticBuilder::new()
        .with_excess_capacity(2.0)
        .with_enum_eval(true)
        .build(&program);
    if let Some(diagnostic) = semantic.diagnostics.first() {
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

    let options = TransformOptions {
        jsx: JsxOptions::disable(),
        ..TransformOptions::default()
    };
    let transformed = Transformer::new(&allocator, source_path, &options)
        .build_with_scoping(semantic.semantic.into_scoping(), &mut program);
    if let Some(diagnostic) = transformed.diagnostics.first() {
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

    let code = Codegen::new().build(&program).code;
    rewrite_import_specifiers(source_path, &code, resolved_imports)
}

pub(crate) fn rewrite_import_specifiers(
    source_path: &Path,
    source: &str,
    replacements: &BTreeMap<String, String>,
) -> Result<String, MyridError> {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, SourceType::mjs()).parse();
    if let Some(diagnostic) = parsed.diagnostics.first() {
        return Err(MyridError::source(
            source_path,
            None,
            format!(
                "generated module could not be parsed while rewriting imports: {}",
                diagnostic.message
            ),
        ));
    }

    let mut ranges = Vec::new();
    let mut dynamic_imports = DynamicImportSpans::default();
    dynamic_imports.visit_program(&parsed.program);
    for (span, specifier) in dynamic_imports.imports {
        let Some(replacement) = replacements.get(&specifier) else {
            return Err(MyridError::source(
                source_path,
                Some(source_location(source, span.start as usize)),
                format!("module `{specifier}` was not present in the project graph"),
            ));
        };
        ranges.push((
            span.start as usize,
            span.end as usize,
            js_string(replacement),
        ));
    }
    for statement in &parsed.program.body {
        if let Statement::ImportDeclaration(import) = statement {
            let specifier = import.source.value.display().to_string();
            let side_effect_only = import
                .specifiers
                .as_ref()
                .is_none_or(|specifiers| specifiers.is_empty());
            if side_effect_only
                && specifier.ends_with(".css")
                && !specifier.ends_with(".module.css")
            {
                ranges.push((
                    import.span.start as usize,
                    import.span.end as usize,
                    String::new(),
                ));
                continue;
            }
        }
        let import_source = match statement {
            Statement::ImportDeclaration(import) => Some(&import.source),
            Statement::ExportFromDeclaration(export) => Some(&export.source),
            Statement::ExportAllDeclaration(export) => Some(&export.source),
            _ => None,
        };
        let Some(import_source) = import_source else {
            continue;
        };
        let specifier = import_source.value.display().to_string();
        let Some(replacement) = replacements.get(&specifier) else {
            return Err(MyridError::source(
                source_path,
                Some(source_location(source, import_source.span.start as usize)),
                format!("module `{specifier}` was not present in the project graph"),
            ));
        };
        ranges.push((
            import_source.span.start as usize,
            import_source.span.end as usize,
            js_string(replacement),
        ));
    }
    ranges.sort_by_key(|(start, _, _)| std::cmp::Reverse(*start));
    let mut rewritten = source.to_owned();
    for (start, end, value) in ranges {
        rewritten.replace_range(start..end, &value);
    }
    Ok(rewritten)
}

#[derive(Default)]
struct DynamicImportSpans {
    imports: Vec<(Span, String)>,
}

impl<'a> Visit<'a> for DynamicImportSpans {
    fn visit_import_expression(&mut self, expression: &oxc_ast::ast::ImportExpression<'a>) {
        if let oxc_ast::ast::Expression::StringLiteral(literal) = &expression.source {
            self.imports
                .push((literal.span, literal.value.display().to_string()));
        }
        walk::walk_import_expression(self, expression);
    }
}

#[derive(Default)]
struct DynamicStyleImports {
    imports: Vec<(Span, String)>,
}

impl<'a> Visit<'a> for DynamicStyleImports {
    fn visit_import_expression(&mut self, expression: &oxc_ast::ast::ImportExpression<'a>) {
        if let oxc_ast::ast::Expression::StringLiteral(literal) = &expression.source {
            self.imports
                .push((expression.span, literal.value.display().to_string()));
        }
        walk::walk_import_expression(self, expression);
    }
}

fn source_type(path: &Path) -> Option<SourceType> {
    match path.extension().and_then(|extension| extension.to_str()) {
        Some("ts") => Some(SourceType::ts()),
        Some("tsx") => Some(SourceType::tsx()),
        Some("js" | "mjs") => Some(SourceType::mjs()),
        _ => None,
    }
}

fn js_string(value: &str) -> String {
    let mut output = String::from("\"");
    for character in value.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            character if character.is_control() => {
                output.push_str(&format!("\\u{:04x}", character as u32));
            }
            character => output.push(character),
        }
    }
    output.push('"');
    output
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

    use super::compile_typescript_module;

    #[test]
    fn strips_types_and_rewrites_import_and_reexport_specifiers() {
        let source = "import { add } from './math'; export const answer: number = add(20, 22); export { add as sum } from './math';";
        let replacements = BTreeMap::from([("./math".to_owned(), "./math.ts.123.js".to_owned())]);

        let output = compile_typescript_module(Path::new("src/value.ts"), source, &replacements)
            .expect("compile TypeScript module");
        assert!(output.contains("from \"./math.ts.123.js\""));
        assert!(!output.contains(": number"));
    }

    #[test]
    fn preserves_dynamic_imports_and_rejects_unlowered_jsx() {
        let dynamic = compile_typescript_module(
            Path::new("src/lazy.ts"),
            "export const load = () => import('./other');",
            &BTreeMap::from([("./other".to_owned(), "./other.hash.js".to_owned())]),
        )
        .expect("dynamic import is compiled as native ESM");
        assert!(dynamic.contains("import(\"./other.hash.js\")"));

        let jsx = compile_typescript_module(
            Path::new("src/view.tsx"),
            "export const view = <main />;",
            &BTreeMap::new(),
        )
        .expect_err("raw TypeScript module compilation must not emit JSX");
        assert!(jsx.to_string().contains("only supported in .tsx modules"));
    }

    #[test]
    fn removes_type_only_imports_without_emitting_runtime_dependencies() {
        let source =
            "import type { Shape } from './types'; export const size: Shape = { width: 1 };";
        let output = compile_typescript_module(Path::new("src/value.ts"), source, &BTreeMap::new())
            .expect("remove a type-only import");
        assert!(!output.contains("from \"./types\""));
        assert!(output.contains("export const size"));
        assert!(!output.contains(": Shape"));
    }

    #[test]
    fn transforms_typescript_syntax_into_parseable_esm_javascript() {
        let source = "\
import { base, type Label } from './shared';
interface Box { value: number; label: Label }
type MaybeBox = Box | null;
export enum Mode { Off = 0, On = 1 }
export const box = { value: base as number, label: 'ok' } satisfies Box;
export const empty: MaybeBox = null;
";
        let replacements =
            BTreeMap::from([("./shared".to_owned(), "./shared.ts.abc.js".to_owned())]);
        let output =
            compile_typescript_module(Path::new("src/types_demo.ts"), source, &replacements)
                .expect("transform TypeScript module");

        assert!(output.contains("from \"./shared.ts.abc.js\""));
        for forbidden in [
            "interface ",
            "type MaybeBox",
            "satisfies ",
            " as number",
            "Label",
        ] {
            assert!(
                !output.contains(forbidden),
                "unexpected TypeScript syntax `{forbidden}` in:\n{output}"
            );
        }
        assert!(output.contains("export let Mode") || output.contains("export var Mode"));

        let allocator = oxc_allocator::Allocator::default();
        let parsed =
            oxc_parser::Parser::new(&allocator, &output, oxc_span::SourceType::mjs()).parse();
        assert!(
            parsed.diagnostics.is_empty() && !parsed.fatal_error,
            "generated JS failed to parse as ESM:\n{output}\n{:?}",
            parsed.diagnostics
        );
    }
}
