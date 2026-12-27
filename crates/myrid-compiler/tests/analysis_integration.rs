use myrid_compiler::analysis::{SourceKind, analyze_module};

#[test]
fn compiler_can_invoke_module_analysis() {
    let analysis = analyze_module(
        "import { value } from \"./dep\";\nexport const result = value + 1;\n",
        SourceKind::TypeScript,
    )
    .expect("analysis should succeed");

    assert_eq!(analysis.imports.len(), 1);
    assert_eq!(analysis.exports.len(), 1);
    assert_eq!(analysis.exports[0].name.as_deref(), Some("result"));
    assert_eq!(analysis.references.len(), 1);
    assert_eq!(analysis.references[0].name, "value");
}
