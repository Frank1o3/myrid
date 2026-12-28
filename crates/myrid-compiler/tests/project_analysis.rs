use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

use myrid_compiler::{
    ProjectAnalysis, ProjectAnalysisFailure,
    analysis::{AnalysisPhase, DiagnosticSeverity, SourceKind},
    analyze_project,
};

static NEXT_TEST_DIR: AtomicU64 = AtomicU64::new(0);

struct TestProject(PathBuf);

impl TestProject {
    fn new(config: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "myrid-project-analysis-{}-{}",
            std::process::id(),
            NEXT_TEST_DIR.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(path.join("src")).expect("create temporary project");
        fs::write(path.join("myrid.toml"), config).expect("write project configuration");
        Self(path)
    }

    fn write(&self, relative: &str, source: &str) {
        let path = self.0.join(relative);
        fs::create_dir_all(path.parent().expect("test source has a parent"))
            .expect("create source directory");
        fs::write(path, source).expect("write source module");
    }

    fn analyze(&self) -> ProjectAnalysis {
        analyze_project(&self.0).expect("analyze project")
    }

    fn canonical_root(&self) -> PathBuf {
        self.0.canonicalize().expect("canonical project root")
    }
}

impl Drop for TestProject {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn module<'a>(
    analysis: &'a ProjectAnalysis,
    id: &str,
) -> &'a myrid_compiler::ProjectModuleAnalysis {
    analysis
        .module(id)
        .unwrap_or_else(|| panic!("missing analyzed module `{id}`"))
}

fn failure<'a>(analysis: &'a ProjectAnalysis, id: &str) -> &'a ProjectAnalysisFailure {
    analysis
        .failures
        .iter()
        .find(|failure| failure.module == id)
        .unwrap_or_else(|| panic!("missing analysis failure for `{id}`"))
}

fn project_modules(analysis: &ProjectAnalysis) -> Vec<&myrid_compiler::ProjectModuleAnalysis> {
    analysis
        .modules
        .iter()
        .filter(|module| !module.is_first_party)
        .collect()
}

fn assert_summary_matches_modules(analysis: &ProjectAnalysis) {
    let summary = &analysis.summary;
    assert_eq!(summary.modules_analyzed, analysis.modules.len());
    assert_eq!(
        summary.declarations,
        analysis
            .modules
            .iter()
            .map(|module| module.analysis.declarations.len())
            .sum::<usize>()
    );
    assert_eq!(
        summary.local_symbols,
        analysis
            .modules
            .iter()
            .map(|module| module.analysis.symbols.len())
            .sum::<usize>()
    );
    assert_eq!(
        summary.imports,
        analysis
            .modules
            .iter()
            .map(|module| module.analysis.imports.len())
            .sum::<usize>()
    );
    assert_eq!(
        summary.exports,
        analysis
            .modules
            .iter()
            .map(|module| module.analysis.exports.len())
            .sum::<usize>()
    );
    assert_eq!(
        summary.references,
        analysis
            .modules
            .iter()
            .map(|module| module.analysis.references.len())
            .sum::<usize>()
    );
    assert_eq!(
        summary.resolved_references,
        analysis
            .modules
            .iter()
            .map(|module| {
                module
                    .analysis
                    .references
                    .iter()
                    .filter(|reference| reference.is_resolved())
                    .count()
            })
            .sum::<usize>()
    );
    assert_eq!(
        summary.unresolved_references,
        analysis
            .modules
            .iter()
            .map(|module| module.analysis.unresolved_references.len())
            .sum::<usize>()
    );
    assert_eq!(
        summary.unused_local_declarations,
        analysis
            .modules
            .iter()
            .map(|module| module.analysis.unused_local_declarations.len())
            .sum::<usize>()
    );
}

#[test]
fn analyzes_a_one_module_project_without_writing_output() {
    let project = TestProject::new("entry = \"src/main.tsx\"\n");
    project.write(
        "src/main.tsx",
        "const answer: number = 42;\nexport const globalValue = globalThis;\nexport function App() { return <main>{answer}{globalValue}</main>; }\n",
    );

    let analysis = project.analyze();
    let module = module(&analysis, "src/main.tsx");

    assert_eq!(analysis.root, project.canonical_root());
    assert_eq!(analysis.entrypoints.len(), 1);
    assert_eq!(analysis.entrypoints["app"].module, "src/main.tsx");
    assert_eq!(
        analysis.entrypoints["app"].path,
        project.canonical_root().join("src/main.tsx")
    );
    let local = project_modules(&analysis)
        .into_iter()
        .map(|module| module.module.as_str())
        .collect::<Vec<_>>();
    assert_eq!(local, ["src/main.tsx"]);
    assert_eq!(module.path, project.canonical_root().join("src/main.tsx"));
    assert_eq!(module.source_kind, SourceKind::Tsx);
    assert_eq!(module.entrypoints, ["app"]);
    assert!(!module.is_first_party);
    assert_eq!(module.analysis.declarations.len(), 3);
    assert_eq!(module.analysis.exports.len(), 2);
    assert!(
        module
            .analysis
            .unresolved_references
            .iter()
            .any(|reference| reference.name == "globalThis")
    );
    assert!(analysis.module("@myrid/runtime").is_some());
    assert!(
        analysis
            .module("@myrid/runtime")
            .expect("runtime module")
            .is_first_party
    );
    assert!(analysis.failures.is_empty());
    assert_eq!(analysis.summary.diagnostics.errors, 0);
    assert!(!analysis.has_errors());
    assert_summary_matches_modules(&analysis);
    assert!(!project.0.join("dist").exists());
}

#[test]
fn analyzes_multiple_modules_with_imports_exports_and_source_kinds() {
    let project = TestProject::new("entry = \"src/main.tsx\"\n");
    project.write(
        "src/main.tsx",
        "import { typed } from './typed';\nimport { view } from './view';\nimport { legacy } from './legacy.js';\nimport { modern } from './modern.mjs';\nimport type { Shape } from './types';\nexport const shape: Shape = { value: typed };\nexport function App() { return <main>{view}{legacy}{modern}{shape.value}</main>; }\n",
    );
    project.write(
        "src/typed.ts",
        "export const typed: number = 1;\nexport function add(left: number, right: number) { return left + right; }\n",
    );
    project.write("src/view.tsx", "export const view = <span>view</span>;\n");
    project.write("src/legacy.js", "export const legacy = 'legacy';\n");
    project.write("src/modern.mjs", "export const modern = 'modern';\n");
    project.write(
        "src/types.d.ts",
        "export interface Shape { value: number; }\n",
    );

    let analysis = project.analyze();
    assert_eq!(analysis.failures, []);
    assert_summary_matches_modules(&analysis);

    let main = module(&analysis, "src/main.tsx");
    assert_eq!(main.source_kind, SourceKind::Tsx);
    assert_eq!(main.analysis.imports.len(), 5);
    assert_eq!(main.analysis.exports.len(), 2);

    let typed = module(&analysis, "src/typed.ts");
    assert_eq!(typed.source_kind, SourceKind::TypeScript);
    assert_eq!(typed.path, project.canonical_root().join("src/typed.ts"));
    assert_eq!(typed.analysis.exports.len(), 2);
    assert_eq!(
        typed
            .analysis
            .declarations
            .iter()
            .map(|declaration| declaration.name.as_str())
            .collect::<Vec<_>>(),
        ["typed", "add"]
    );

    let view = module(&analysis, "src/view.tsx");
    assert_eq!(view.source_kind, SourceKind::Tsx);
    assert_eq!(view.entrypoints, ["app"]);

    let legacy = module(&analysis, "src/legacy.js");
    assert_eq!(legacy.source_kind, SourceKind::JavaScript);
    let modern = module(&analysis, "src/modern.mjs");
    assert_eq!(modern.source_kind, SourceKind::JavaScript);
    let types = module(&analysis, "src/types.d.ts");
    assert_eq!(types.source_kind, SourceKind::TypeScript);

    let local = project_modules(&analysis)
        .into_iter()
        .map(|module| module.module.as_str())
        .collect::<Vec<_>>();
    assert_eq!(
        local,
        [
            "src/legacy.js",
            "src/main.tsx",
            "src/modern.mjs",
            "src/typed.ts",
            "src/types.d.ts",
            "src/view.tsx",
        ]
    );
    assert!(analysis.summary.imports >= main.analysis.imports.len());
    assert!(analysis.summary.exports >= 7);
    assert!(analysis.summary.unresolved_references > 0);
    assert!(!analysis.has_errors());
}

#[test]
fn handles_multiple_entrypoints_and_shared_dependencies() {
    let project =
        TestProject::new("entry = \"src/main.tsx\"\n[entries]\nadmin = \"src/admin.ts\"\n");
    project.write(
        "src/main.tsx",
        "import { shared } from './shared';\nexport const appValue = shared;\nexport function App() { return <main>{appValue}</main>; }\n",
    );
    project.write(
        "src/admin.ts",
        "import { shared } from './shared';\nexport const adminValue = shared + 1;\n",
    );
    project.write(
        "src/shared.ts",
        "export const shared = 10;\nexport function helper() { return shared; }\n",
    );

    let analysis = project.analyze();
    assert_eq!(analysis.entrypoints.len(), 2);
    assert_eq!(analysis.entrypoints["app"].module, "src/main.tsx");
    assert_eq!(analysis.entrypoints["admin"].module, "src/admin.ts");
    assert_eq!(analysis.failures, []);

    let shared_modules = analysis
        .modules
        .iter()
        .filter(|module| module.module == "src/shared.ts")
        .collect::<Vec<_>>();
    assert_eq!(shared_modules.len(), 1);
    let shared = shared_modules[0];
    assert_eq!(shared.entrypoints, ["admin", "app"]);
    assert_eq!(shared.analysis.imports.len(), 0);
    assert_eq!(shared.analysis.exports.len(), 2);

    assert_eq!(module(&analysis, "src/main.tsx").entrypoints, ["app"]);
    assert_eq!(module(&analysis, "src/admin.ts").entrypoints, ["admin"]);
    assert_eq!(
        module(&analysis, "src/main.tsx").analysis.imports[0].source,
        "./shared"
    );
    assert_eq!(
        module(&analysis, "src/admin.ts").analysis.exports[0]
            .name
            .as_deref(),
        Some("adminValue")
    );
    assert_summary_matches_modules(&analysis);
}

#[test]
fn keeps_module_local_symbols_and_unused_candidates_scoped_to_their_module() {
    let project = TestProject::new("entry = \"src/main.tsx\"\n");
    project.write(
        "src/main.tsx",
        "import './a';\nimport './b';\nexport function App() { return <main />; }\n",
    );
    project.write(
        "src/a.ts",
        "const localSymbol = 1;\nconst unusedLocal = 2;\nexport const a = localSymbol;\n",
    );
    project.write(
        "src/b.ts",
        "const localSymbol = 10;\nexport const b = localSymbol;\n",
    );

    let analysis = project.analyze();
    let a = module(&analysis, "src/a.ts");
    let b = module(&analysis, "src/b.ts");
    assert_eq!(a.analysis.symbols.len(), 3);
    assert_eq!(b.analysis.symbols.len(), 2);
    let a_symbol = a
        .analysis
        .symbols
        .iter()
        .find(|symbol| symbol.name == "localSymbol")
        .expect("a local symbol");
    let b_symbol = b
        .analysis
        .symbols
        .iter()
        .find(|symbol| symbol.name == "localSymbol")
        .expect("b local symbol");
    assert_eq!(
        a.analysis.symbol(a_symbol.id).map(|symbol| &symbol.name),
        Some(&"localSymbol".to_owned())
    );
    assert_eq!(
        b.analysis.symbol(b_symbol.id).map(|symbol| &symbol.name),
        Some(&"localSymbol".to_owned())
    );
    assert_eq!(a_symbol.references.len(), 1);
    assert_eq!(b_symbol.references.len(), 1);
    assert_ne!(a.path, b.path);
    assert_eq!(a.analysis.unused_local_declarations.len(), 1);
    assert_eq!(a.analysis.unused_local_declarations[0].name, "unusedLocal");
    assert_eq!(
        a.analysis.unused_local_declarations[0]
            .span
            .start_location
            .line,
        2
    );
    assert!(a.analysis.unused_local_declarations[0].symbol.index() < a.analysis.symbols.len());
    assert!(b.analysis.unused_local_declarations.is_empty());
    assert!(analysis.summary.unused_local_declarations >= 1);
    assert_summary_matches_modules(&analysis);
}

#[test]
fn records_parse_failures_and_continues_analyzing_other_modules() {
    let project = TestProject::new("entry = \"src/main.tsx\"\n");
    project.write(
        "src/main.tsx",
        "import './z-broken';\nimport './a-broken';\nimport { healthy } from './healthy';\nexport const value = healthy;\nexport function App() { return <main>{value}</main>; }\n",
    );
    project.write("src/z-broken.ts", "export const broken = ;\n");
    project.write("src/a-broken.ts", "export const alsoBroken = (\n");
    project.write("src/healthy.ts", "export const healthy = 1;\n");

    let analysis = project.analyze();
    assert!(analysis.has_errors());
    assert_eq!(analysis.summary.modules_failed, 2);
    assert_eq!(analysis.failures.len(), 2);
    assert_eq!(
        analysis
            .failures
            .iter()
            .map(|failure| failure.module.as_str())
            .collect::<Vec<_>>(),
        ["src/a-broken.ts", "src/z-broken.ts"]
    );
    for id in ["src/a-broken.ts", "src/z-broken.ts"] {
        let failure = failure(&analysis, id);
        assert_eq!(failure.phase, Some(AnalysisPhase::Parse));
        assert_eq!(failure.source_kind, Some(SourceKind::TypeScript));
        assert!(!failure.diagnostics.is_empty());
        assert!(
            failure
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.severity == DiagnosticSeverity::Error)
        );
        assert!(analysis.module(id).is_none());
    }
    assert!(analysis.module("src/main.tsx").is_some());
    assert!(analysis.module("src/healthy.ts").is_some());
    assert!(analysis.summary.diagnostics.errors >= 2);
    assert_summary_matches_modules(&analysis);
}

#[test]
fn records_semantic_failures_without_losing_other_module_results() {
    let project = TestProject::new("entry = \"src/main.tsx\"\n");
    project.write(
        "src/main.tsx",
        "import './duplicate';\nimport { valid } from './valid';\nexport const result = valid;\nexport function App() { return <main>{result}</main>; }\n",
    );
    project.write(
        "src/duplicate.ts",
        "let duplicate = 1;\nlet duplicate = 2;\n",
    );
    project.write("src/valid.ts", "export const valid = 7;\n");

    let analysis = project.analyze();
    let failed = failure(&analysis, "src/duplicate.ts");
    assert_eq!(failed.phase, Some(AnalysisPhase::Semantic));
    assert_eq!(failed.source_kind, Some(SourceKind::TypeScript));
    assert_eq!(
        failed.path,
        project.canonical_root().join("src/duplicate.ts")
    );
    assert!(!failed.diagnostics.is_empty());
    assert!(analysis.module("src/duplicate.ts").is_none());
    assert_eq!(
        module(&analysis, "src/valid.ts").analysis.exports[0]
            .name
            .as_deref(),
        Some("valid")
    );
    assert!(
        module(&analysis, "src/main.tsx")
            .analysis
            .declarations
            .len()
            >= 2
    );
    assert!(analysis.has_errors());
    assert_summary_matches_modules(&analysis);
}

#[test]
fn records_graph_resolution_failures_without_losing_other_modules() {
    let project = TestProject::new("entry = \"src/main.tsx\"\n");
    project.write(
        "src/main.tsx",
        "import { missing } from './missing';\nimport { valid } from './valid';\nexport const value = missing + valid;\nexport function App() { return <main>{value}</main>; }\n",
    );
    project.write("src/valid.ts", "export const valid = 1;\n");

    let analysis = project.analyze();
    let failed = failure(&analysis, "src/main.tsx");
    assert!(
        failed.message.contains("cannot resolve module `./missing`"),
        "{}",
        failed.message
    );
    assert_eq!(failed.phase, None);
    assert!(failed.diagnostics.is_empty());
    assert!(analysis.module("src/main.tsx").is_some());
    assert!(analysis.module("src/valid.ts").is_some());
    assert!(analysis.has_errors());
    assert!(analysis.summary.diagnostics.errors >= 1);
}

#[test]
fn returns_deterministic_report_data() {
    let project = TestProject::new("entry = \"src/main.tsx\"\n");
    project.write(
        "src/main.tsx",
        "import { value } from './shared';\nimport { unusedImport } from './unused';\nexport const result = value + missingGlobal;\nconst unusedLocal = 1;\nexport function App() { return <main>{result}</main>; }\n",
    );
    project.write(
        "src/shared.ts",
        "export const value = 2;\nconst local = value;\nexport { local };\n",
    );
    project.write("src/unused.ts", "export const unusedImport = 3;\n");

    let first = project.analyze();
    let second = project.analyze();
    assert_eq!(first, second);
    assert_eq!(first.failures, second.failures);

    let ids = first
        .modules
        .iter()
        .map(|module| module.module.as_str())
        .collect::<Vec<_>>();
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    assert_eq!(ids, sorted);

    let result_info = module(&first, "src/main.tsx");
    let unresolved = result_info
        .analysis
        .unresolved_references
        .iter()
        .find(|reference| reference.name == "missingGlobal")
        .expect("missingGlobal is unresolved");
    assert_eq!(
        result_info
            .analysis
            .reference(unresolved.id)
            .map(|r| &r.name),
        Some(&"missingGlobal".to_owned())
    );
    assert_eq!(
        result_info
            .analysis
            .unused_local_declarations
            .iter()
            .map(|declaration| declaration.name.as_str())
            .collect::<Vec<_>>(),
        ["unusedLocal"]
    );
    assert!(!first.has_errors());
    assert_summary_matches_modules(&first);
}

#[test]
fn reports_configuration_errors_before_module_analysis() {
    let project = TestProject::new("entry = \"src/missing.tsx\"\n");
    let error = analyze_project(&project.0).expect_err("missing entry must fail discovery");
    assert!(error.to_string().contains("missing.tsx"));
    assert!(!project.0.join("dist").exists());

    let invalid = TestProject::new("entry =\n");
    let error = analyze_project(&invalid.0).expect_err("invalid TOML must fail discovery");
    assert!(error.to_string().contains("myrid.toml"));
}

#[test]
fn runs_against_the_existing_hello_example() {
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/hello");
    let analysis = analyze_project(&example).expect("analyze hello example");
    assert_eq!(
        analysis.root,
        example.canonicalize().expect("canonical hello")
    );
    assert!(analysis.failures.is_empty());
    assert!(!analysis.has_errors());
    let main = module(&analysis, "src/main.tsx");
    assert_eq!(main.source_kind, SourceKind::Tsx);
    assert_eq!(main.entrypoints, ["app"]);
    assert!(main.analysis.imports.len() >= 5);
    assert!(analysis.module("src/components/Button.tsx").is_some());
    assert!(analysis.module("src/pages/Dashboard.tsx").is_some());
    assert!(analysis.summary.declarations > 0);
    assert!(analysis.summary.references > 0);
}

#[test]
fn analyzes_final_compiled_modules_and_injected_runtime_imports() {
    let project = TestProject::new("entry = \"src/main.tsx\"\n");
    project.write(
        "src/main.tsx",
        "const load = () => import('./lazy');\nexport function App() { return <button className=\"button\" onClick={() => {}}>{load}</button>; }\n",
    );
    project.write(
        "src/lazy.ts",
        "import './lazy.css'; export const loaded = true;\n",
    );
    project.write("src/lazy.css", ".lazy { color: red; }\n");

    let analysis = project.analyze();
    assert!(analysis.failures.is_empty(), "{:#?}", analysis.failures);
    let main = module(&analysis, "src/main.tsx");
    let emitted = main
        .emitted_analysis
        .as_ref()
        .expect("final emitted analysis");
    let runtime_imports = emitted
        .imports
        .iter()
        .filter(|import| {
            import.specifiers.iter().any(|specifier| {
                matches!(
                    specifier.imported.as_str(),
                    "setProp" | "insert" | "loadModuleWithStyles" | "scheduleModulePreloads"
                )
            })
        })
        .flat_map(|import| {
            import
                .specifiers
                .iter()
                .map(|specifier| specifier.imported.as_str())
        })
        .collect::<std::collections::BTreeSet<_>>();
    for expected in [
        "insert",
        "listen",
        "loadModuleWithStyles",
        "scheduleModulePreloads",
    ] {
        assert!(
            runtime_imports.contains(expected),
            "missing injected import {expected}: {:#?}",
            emitted.imports
        );
    }
    let runtime_declarations = analysis
        .declaration_graph
        .edges
        .iter()
        .filter(|edge| edge.from.module == "src/main.tsx" && edge.to.module == "@myrid/runtime")
        .map(|edge| edge.to.declaration)
        .collect::<std::collections::BTreeSet<_>>();
    assert!(
        !runtime_declarations.is_empty(),
        "injected runtime bindings must enter the declaration graph"
    );
    assert!(analysis.declaration_graph.entry_roots.contains_key("app"));
    assert!(
        analysis
            .declaration_graph
            .nodes
            .iter()
            .any(|node| node.key.module == "src/main.tsx" && node.name == "App")
    );
}

#[test]
fn resolves_reexports_star_exports_and_transitive_side_effects_conservatively() {
    let project = TestProject::new("entry = \"src/main.tsx\"\n");
    project.write("src/main.tsx", "import { selected, other, originNamespace } from './barrel'; import './ambiguous'; import { valueB } from './cycle-a'; import DefaultValue from './default'; import './effects'; export const result = selected + other + originNamespace.retained + valueB + DefaultValue(); export function App() { return <main>{result}</main>; }\n");
    project.write(
        "src/barrel.ts",
        "export { selected } from './origin'; export * from './other'; export * as originNamespace from './origin';\n",
    );
    project.write(
        "src/origin.ts",
        "export const selected = 1; export const retained = 2;\n",
    );
    project.write(
        "src/other.ts",
        "export const selected = 3; export const other = 4;\n",
    );
    project.write(
        "src/ambiguous.ts",
        "export * from './origin'; export * from './other';\n",
    );
    project.write(
        "src/cycle-a.ts",
        "export const valueA = 1; export { valueB } from './cycle-b';\n",
    );
    project.write(
        "src/cycle-b.ts",
        "export const valueB = 2; export { valueA } from './cycle-a';\n",
    );
    project.write("src/default.ts", "export default () => 3;\n");
    project.write("src/effects.ts", "globalThis.__myrid_test_effect = true;\n");

    let analysis = project.analyze();
    assert!(analysis.failures.is_empty(), "{:#?}", analysis.failures);
    let selected = analysis
        .declaration_graph
        .exports
        .iter()
        .find(|export| export.module == "src/barrel.ts" && export.name == "selected")
        .expect("selected re-export");
    assert!(
        !selected.ambiguous,
        "an explicit re-export takes precedence over export *"
    );
    assert_eq!(selected.targets.len(), 1);
    assert_eq!(selected.targets[0].module, "src/origin.ts");
    let other = analysis
        .declaration_graph
        .exports
        .iter()
        .find(|export| export.module == "src/barrel.ts" && export.name == "other")
        .expect("star re-export");
    assert_eq!(other.targets.len(), 1);
    assert_eq!(other.targets[0].module, "src/other.ts");
    let ambiguous = analysis
        .declaration_graph
        .exports
        .iter()
        .find(|export| export.module == "src/ambiguous.ts" && export.name == "selected")
        .expect("ambiguous star re-export");
    assert!(ambiguous.ambiguous);
    assert_eq!(ambiguous.targets.len(), 2);
    let namespace = analysis
        .declaration_graph
        .exports
        .iter()
        .find(|export| export.module == "src/barrel.ts" && export.name == "originNamespace")
        .expect("namespace re-export");
    assert!(namespace.namespace);
    assert!(
        namespace
            .targets
            .iter()
            .any(|target| { target.module == "src/origin.ts" && target.declaration.is_none() })
    );
    let default = analysis
        .declaration_graph
        .exports
        .iter()
        .find(|export| export.module == "src/default.ts" && export.name == "default")
        .expect("default expression export");
    assert!(
        default
            .targets
            .iter()
            .any(|target| target.declaration.is_none())
    );
    let cycle_export = analysis
        .declaration_graph
        .exports
        .iter()
        .find(|export| export.module == "src/cycle-a.ts" && export.name == "valueB")
        .expect("cyclic re-export");
    assert_eq!(cycle_export.targets[0].module, "src/cycle-b.ts");
    assert!(
        analysis
            .declaration_graph
            .effectful_modules
            .contains(&"src/effects.ts".to_owned())
    );
    assert!(
        analysis
            .declaration_graph
            .effectful_modules
            .contains(&"src/main.tsx".to_owned())
    );
    assert!(analysis.declaration_graph.edges.iter().any(|edge| {
        edge.from.module == "src/main.tsx"
            && edge.to.module == "src/origin.ts"
            && edge.to.declaration.is_some()
    }));
}
