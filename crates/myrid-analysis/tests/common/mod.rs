#![allow(dead_code)]

use myrid_analysis::{
    AnalysisError, LocalSymbol, ModuleAnalysis, SourceKind, TopLevelDeclaration, analyze_module,
};

pub fn analyze_ts(source: &str) -> ModuleAnalysis {
    analyze_module(source, SourceKind::TypeScript).expect("TypeScript analysis should succeed")
}

pub fn analyze_tsx(source: &str) -> ModuleAnalysis {
    analyze_module(source, SourceKind::Tsx).expect("TSX analysis should succeed")
}

pub fn analyze_js(source: &str) -> ModuleAnalysis {
    analyze_module(source, SourceKind::JavaScript).expect("JavaScript analysis should succeed")
}

pub fn analyze_jsx(source: &str) -> ModuleAnalysis {
    analyze_module(source, SourceKind::Jsx).expect("JSX analysis should succeed")
}

pub fn analyze_error(source: &str, source_kind: SourceKind) -> AnalysisError {
    analyze_module(source, source_kind).expect_err("analysis should fail")
}

pub fn symbol<'a>(analysis: &'a ModuleAnalysis, name: &str) -> &'a LocalSymbol {
    analysis
        .symbols
        .iter()
        .find(|symbol| symbol.name == name)
        .unwrap_or_else(|| panic!("missing symbol `{name}`"))
}

pub fn declaration<'a>(analysis: &'a ModuleAnalysis, name: &str) -> &'a TopLevelDeclaration {
    analysis
        .declarations
        .iter()
        .find(|declaration| declaration.name == name)
        .unwrap_or_else(|| panic!("missing declaration `{name}`"))
}
