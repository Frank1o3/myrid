mod common;

use std::error::Error;

use common::{analyze_error, analyze_ts};
use myrid_analysis::{AnalysisPhase, DiagnosticSeverity, SourceKind, analyze_module};

#[test]
fn valid_modules_have_no_diagnostics() {
    let analysis = analyze_ts("export const answer: number = 42;\n");
    assert!(analysis.diagnostics.is_empty());
}

#[test]
fn reports_parse_errors_as_owned_diagnostics() {
    let error = analyze_error("const = ;\n", SourceKind::TypeScript);
    assert_eq!(error.phase, AnalysisPhase::Parse);
    assert!(!error.diagnostics.is_empty());
    let diagnostic = error.primary_diagnostic().expect("primary diagnostic");
    assert_eq!(diagnostic.severity, DiagnosticSeverity::Error);
    assert!(!diagnostic.message.is_empty());
    let label = diagnostic.primary_label().expect("source label");
    assert_eq!(label.span.start_location.line, 1);
    assert!(label.span.end >= label.span.start);

    let rendered = error.to_string();
    assert!(rendered.starts_with("parse analysis failed at 1:"));
    let as_std_error: &dyn Error = &error;
    assert!(!as_std_error.to_string().is_empty());
}

#[test]
fn enforces_source_kind_syntax_boundaries() {
    let tsx_in_ts = analyze_error("const view = <div />;\n", SourceKind::TypeScript);
    assert_eq!(tsx_in_ts.phase, AnalysisPhase::Parse);
    assert!(tsx_in_ts.primary_diagnostic().is_some());

    let ts_annotation_in_js = analyze_error("const value: number = 1;\n", SourceKind::JavaScript);
    assert_eq!(ts_annotation_in_js.phase, AnalysisPhase::Parse);

    let jsx_in_tsx = analyze_module("const view = <div />;\n", SourceKind::Tsx);
    assert!(jsx_in_tsx.is_ok());

    let typescript_in_jsx = analyze_module("const value: number = 1;\n", SourceKind::Jsx);
    assert!(typescript_in_jsx.is_err());
}

#[test]
fn reports_semantic_errors_with_phase_and_locations() {
    let error = analyze_error(
        "let duplicate = 1;\nlet duplicate = 2;\n",
        SourceKind::TypeScript,
    );
    assert_eq!(error.phase, AnalysisPhase::Semantic);
    assert!(!error.diagnostics.is_empty());
    let diagnostic = error.primary_diagnostic().expect("primary diagnostic");
    assert_eq!(diagnostic.severity, DiagnosticSeverity::Error);
    assert!(!diagnostic.message.is_empty());
    let label = diagnostic.primary_label().expect("error label");
    assert!(label.span.end_location.line >= 1);
    assert!(label.span.end >= label.span.start);

    let rendered = error.to_string();
    assert!(rendered.starts_with("semantic analysis failed at "));
}

#[test]
fn reports_unterminated_syntax_as_parse_error() {
    let error = analyze_error("const broken = \"unterminated\n", SourceKind::TypeScript);
    assert_eq!(error.phase, AnalysisPhase::Parse);
    assert!(
        error
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.severity == DiagnosticSeverity::Error)
    );
}
