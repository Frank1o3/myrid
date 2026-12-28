//! Owned module analysis for Myrid source files.
//!
//! This crate parses TypeScript, TSX, JavaScript, and JSX modules with Oxc,
//! builds semantic scopes and references, and converts the analysis into
//! self-contained owned data. Public types never borrow parser or AST data.

mod declarations;
mod diagnostic;
mod helpers;
mod imports;
mod items;
mod model;
mod references;
mod side_effects;
mod source;
mod symbols;

use oxc_allocator::Allocator;
use oxc_parser::Parser;
use oxc_semantic::SemanticBuilder;

use declarations::mark_declarations_exported;
use diagnostic::convert_oxc_diagnostics;
use imports::extract_imports;
use items::extract_items;
use references::extract_references;
use symbols::extract_symbols;

pub use diagnostic::{
    AnalysisDiagnostic, AnalysisError, AnalysisPhase, DiagnosticLabel, DiagnosticSeverity,
};
pub use model::{
    DeclarationId, DeclarationKind, Export, ExportKind, ImportDeclaration, ImportSpecifier,
    ImportSpecifierKind, LocalSymbol, ModuleAnalysis, Reference, ReferenceFlags, ReferenceId,
    SymbolId, TopLevelDeclaration, UnresolvedReference, UnusedDeclaration, VariableKind,
};
pub use side_effects::{EffectClassification, EffectRecord, ModuleSideEffects};
pub use source::{SourceKind, SourceLocation, SourceSpan, source_location, source_span};

/// Analyzes a single source module and returns an owned semantic model.
///
/// Fatal parser errors and error-severity parser or semantic diagnostics are
/// returned as [`AnalysisError`]. Non-fatal warnings and advice diagnostics are
/// preserved in [`ModuleAnalysis::diagnostics`].
pub fn analyze_module(
    source: &str,
    source_kind: SourceKind,
) -> Result<ModuleAnalysis, AnalysisError> {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, source_kind.oxc_source_type()).parse();

    let mut parse_diagnostics = convert_oxc_diagnostics!(source, parsed.diagnostics);
    if parsed.fatal_error && !parse_diagnostics.iter().any(AnalysisDiagnostic::is_error) {
        parse_diagnostics.push(synthetic_parse_error(source));
    }
    if parsed.fatal_error || parse_diagnostics.iter().any(AnalysisDiagnostic::is_error) {
        return Err(AnalysisError::new(AnalysisPhase::Parse, parse_diagnostics));
    }

    let semantic_return = SemanticBuilder::new()
        .with_build_nodes(true)
        .with_check_syntax_error(true)
        .with_enum_eval(true)
        .with_excess_capacity(2.0)
        .build(&parsed.program);
    let semantic_diagnostics = convert_oxc_diagnostics!(source, semantic_return.diagnostics);
    if semantic_diagnostics
        .iter()
        .any(AnalysisDiagnostic::is_error)
    {
        return Err(AnalysisError::new(
            AnalysisPhase::Semantic,
            semantic_diagnostics,
        ));
    }

    let semantic = semantic_return.semantic;
    let (mut symbols, metadata) = extract_symbols(source, &semantic);
    let (references, unresolved_references) = extract_references(source, &semantic, &mut symbols);
    let imports = extract_imports(source, &parsed.program);
    let items = extract_items(source, &parsed.program, &semantic);
    let mut declarations = items.declarations;
    let exports = items.exports;
    let side_effects =
        side_effects::analyze_side_effects(source, &parsed.program, &semantic, &declarations);

    for export in &exports {
        if let Some(symbol_id) = export.symbol
            && let Some(symbol) = symbols.get_mut(symbol_id.index())
        {
            symbol.is_exported = true;
        }
    }
    mark_declarations_exported(&mut declarations, |symbol_id| {
        symbols
            .get(symbol_id.index())
            .is_some_and(|symbol| symbol.is_exported)
    });

    let mut unused_local_declarations = Vec::new();
    for (index, metadata) in metadata.into_iter().enumerate() {
        if !metadata.is_unused_candidate {
            continue;
        }
        let Some(symbol) = symbols.get_mut(index) else {
            continue;
        };
        if symbol.is_exported || !symbol.references.is_empty() {
            continue;
        }
        symbol.is_unused = true;
        unused_local_declarations.push(UnusedDeclaration {
            symbol: symbol.id,
            name: symbol.name.clone(),
            kind: symbol.kind,
            span: symbol.span,
            declaration_span: symbol.declaration_span,
        });
    }

    let mut diagnostics = parse_diagnostics;
    diagnostics.extend(semantic_diagnostics);

    Ok(ModuleAnalysis {
        source_kind,
        span: source_span(
            source,
            parsed.program.span.start as usize,
            parsed.program.span.end as usize,
        ),
        imports,
        exports,
        declarations,
        symbols,
        references,
        unresolved_references,
        unused_local_declarations,
        side_effects,
        diagnostics,
    })
}

fn synthetic_parse_error(source: &str) -> AnalysisDiagnostic {
    AnalysisDiagnostic {
        severity: DiagnosticSeverity::Error,
        message: "Failed to parse module".to_owned(),
        labels: vec![DiagnosticLabel {
            message: None,
            span: source_span(source, 0, source.len()),
            primary: true,
        }],
        help: None,
        note: None,
    }
}
