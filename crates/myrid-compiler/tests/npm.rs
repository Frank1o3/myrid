use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

use myrid_compiler::build_project;
use serde_json::Value;

static NEXT_TEST_DIR: AtomicU64 = AtomicU64::new(0);

struct TestProject(PathBuf);

impl TestProject {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "myrid-npm-test-{}-{}",
            std::process::id(),
            NEXT_TEST_DIR.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(path.join("src")).expect("create temporary project");
        fs::write(path.join("myrid.toml"), "entry = \"src/main.tsx\"\n")
            .expect("write project configuration");
        fs::write(
            path.join("src/main.tsx"),
            "function App() { return <main />; }",
        )
        .expect("write entry point");
        Self(path)
    }

    fn write(&self, relative: &str, source: &str) {
        let path = self.0.join(relative);
        fs::create_dir_all(path.parent().expect("file has a parent"))
            .expect("create parent directory");
        fs::write(path, source).expect("write project file");
    }

    fn manifest(&self) -> Value {
        serde_json::from_slice(&fs::read(self.0.join("dist/manifest.json")).expect("read manifest"))
            .expect("parse manifest")
    }

    fn module<'a>(manifest: &'a Value, id: &str) -> &'a Value {
        manifest["modules"]
            .as_array()
            .expect("manifest module records")
            .iter()
            .find(|module| module["id"] == id)
            .unwrap_or_else(|| panic!("missing module `{id}`"))
    }
}

impl Drop for TestProject {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn copy_fixture_tree(source: &Path, destination: &Path) {
    fs::create_dir_all(destination).expect("create fixture destination");
    for entry in fs::read_dir(source).expect("read fixture directory") {
        let entry = entry.expect("read fixture entry");
        let target = destination.join(entry.file_name());
        if entry.file_type().expect("inspect fixture entry").is_dir() {
            copy_fixture_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).expect("copy fixture file");
        }
    }
}

fn install_browser_package_fixture(project_root: &Path) {
    let package_fixtures = project_root.join("packages");
    let node_modules = project_root.join("node_modules");
    copy_fixture_tree(
        &package_fixtures.join("core"),
        &node_modules.join("@scope/core"),
    );
    copy_fixture_tree(
        &package_fixtures.join("nested-child"),
        &node_modules.join("@scope/core/node_modules/child"),
    );
    copy_fixture_tree(
        &package_fixtures.join("unused-package"),
        &node_modules.join("unused-package"),
    );
    fs::remove_dir_all(package_fixtures).expect("remove fixture source copies");
}

#[test]
fn resolves_scoped_exports_browser_conditions_nested_dependencies_and_lazy_imports() {
    let project = TestProject::new();
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/npm/browser-esm");
    copy_fixture_tree(&fixture, &project.0);
    install_browser_package_fixture(&project.0);

    let report = build_project(&project.0).expect("build installed browser ESM packages");
    let manifest = project.manifest();
    let browser = TestProject::module(&manifest, "node_modules/@scope/core/browser.mjs");
    let browser_file = browser["file"]
        .as_str()
        .expect("browser module file")
        .replace("%40", "@");
    let browser_output = project.0.join("dist").join(browser_file);
    assert!(
        browser_output.is_file(),
        "emitted browser module missing at {browser_output:?}"
    );
    let browser_js = fs::read_to_string(browser_output).expect("read emitted browser entry");
    assert!(browser_js.contains("from \"./"));
    assert!(!browser_js.contains("from \"child\""));
    let nested_child = TestProject::module(
        &manifest,
        "node_modules/@scope/core/node_modules/child/index.js",
    );
    let nested_child_output = project.0.join("dist").join(
        nested_child["file"]
            .as_str()
            .expect("nested child output")
            .replace("%40", "@"),
    );
    assert!(
        fs::read_to_string(nested_child_output)
            .expect("read emitted nested child")
            .contains("nested")
    );
    assert!(
        manifest["analysis"]["circular_dependencies"]
            .as_array()
            .unwrap()
            .iter()
            .any(|group| group
                == &serde_json::json!([
                    "node_modules/@scope/core/node_modules/child/index.js",
                    "node_modules/@scope/core/node_modules/child/next.js"
                ])),
        "package ESM cycles should remain graph cycles"
    );
    assert!(
        manifest["modules"]
            .as_array()
            .unwrap()
            .iter()
            .all(|module| module["id"] != "node_modules/@scope/core/index.mjs")
    );
    assert!(
        manifest["modules"]
            .as_array()
            .unwrap()
            .iter()
            .any(|module| module["id"] == "node_modules/@scope/core/format-browser.mjs")
    );
    assert!(
        manifest["modules"]
            .as_array()
            .unwrap()
            .iter()
            .any(|module| module["id"] == "node_modules/@scope/core/import.mjs")
    );
    assert!(
        manifest["modules"]
            .as_array()
            .unwrap()
            .iter()
            .all(|module| module["id"] != "node_modules/@scope/core/default.mjs")
    );
    assert!(
        manifest["modules"]
            .as_array()
            .unwrap()
            .iter()
            .all(|module| !module["id"]
                .as_str()
                .unwrap()
                .starts_with("node_modules/unused-package/"))
    );
    for module in manifest["modules"].as_array().unwrap() {
        let url = module["file"].as_str().expect("module output URL");
        let file = project
            .0
            .join("dist")
            .join(url.trim_start_matches('/').replace("%40", "@"));
        assert!(
            file.is_file(),
            "manifest module URL has no output file: {url}"
        );
    }
    for stylesheet in manifest["stylesheets"].as_array().unwrap() {
        let url = stylesheet["file"].as_str().expect("stylesheet output URL");
        assert!(
            project
                .0
                .join("dist")
                .join(url.trim_start_matches('/').replace("%40", "@"))
                .is_file(),
            "manifest stylesheet URL has no output file: {url}"
        );
        for asset in stylesheet["assets"].as_array().unwrap() {
            let url = asset["file"].as_str().expect("stylesheet asset URL");
            assert!(
                project
                    .0
                    .join("dist")
                    .join(url.trim_start_matches('/').replace("%40", "@"))
                    .is_file(),
                "manifest media URL has no output file: {url}"
            );
        }
    }
    let entry = TestProject::module(&manifest, "src/main.tsx");
    assert_eq!(
        entry["dynamic_dependencies"],
        serde_json::json!(["node_modules/@scope/core/lazy.mjs"])
    );
    let entry_js = fs::read_to_string(report.javascript).expect("read generated app module");
    assert!(entry_js.contains("import(\"./modules/node_modules/%40scope/core/lazy.mjs."));
    assert!(entry_js.contains("loadModuleWithStyles"));
    let lazy = TestProject::module(&manifest, "node_modules/@scope/core/lazy.mjs");
    assert_eq!(
        lazy["stylesheets"],
        serde_json::json!(["node_modules/@scope/core/lazy.css"])
    );
    let core_css = manifest["stylesheets"]
        .as_array()
        .unwrap()
        .iter()
        .find(|sheet| sheet["id"] == "node_modules/@scope/core/core.css")
        .expect("package stylesheet record");
    assert_eq!(core_css["assets"].as_array().unwrap().len(), 1);
    let media_file = core_css["assets"][0]["file"]
        .as_str()
        .expect("package media output URL");
    assert!(
        project
            .0
            .join("dist")
            .join(media_file.trim_start_matches('/'))
            .is_file()
    );
    assert!(!project.0.join("dist/node_modules").exists());
}

#[test]
fn resolves_legacy_module_entries_and_type_module_javascript() {
    let project = TestProject::new();
    project.write(
        "src/main.tsx",
        "import { legacy } from 'legacy'; import { mod } from 'module-only'; import { typed } from 'typed'; import type { Shape } from 'typed-export'; const shape: Shape = 'checked'; function App() { return <main>{legacy}{mod}{typed}{shape}</main>; }",
    );
    project.write(
        "node_modules/legacy/package.json",
        r#"{"name":"legacy","browser":"./browser.mjs","module":"./module.mjs","main":"./main.mjs"}"#,
    );
    project.write(
        "node_modules/legacy/browser.mjs",
        "export const legacy = 'browser';",
    );
    project.write(
        "node_modules/legacy/module.mjs",
        "export const legacy = 'module';",
    );
    project.write(
        "node_modules/legacy/main.mjs",
        "export const legacy = 'main';",
    );
    project.write(
        "node_modules/module-only/package.json",
        r#"{"name":"module-only","module":"module.mjs","main":"main.mjs"}"#,
    );
    project.write(
        "node_modules/module-only/module.mjs",
        "export const mod = 'module field';",
    );
    project.write(
        "node_modules/module-only/main.mjs",
        "export const mod = 'main field';",
    );
    project.write(
        "node_modules/typed/package.json",
        r#"{"name":"typed","type":"module","main":"index.js","types":"index.d.ts"}"#,
    );
    project.write(
        "node_modules/typed/index.js",
        "export const typed = 'type-module-main';",
    );
    project.write(
        "node_modules/typed/index.d.ts",
        "export declare const typed: string;",
    );
    project.write(
        "node_modules/typed-export/package.json",
        r#"{"name":"typed-export","exports":{".":{"types":"./types/index.d.ts","import":"./index.mjs"}}}"#,
    );
    project.write(
        "node_modules/typed-export/types/index.d.ts",
        "export type Shape = string;",
    );
    project.write(
        "node_modules/typed-export/index.mjs",
        "export const unusedAtRuntime = true;",
    );

    build_project(&project.0).expect("build legacy and type: module packages");
    let manifest = project.manifest();
    assert!(
        manifest["modules"]
            .as_array()
            .unwrap()
            .iter()
            .any(|module| module["id"] == "node_modules/legacy/browser.mjs")
    );
    assert!(
        manifest["modules"]
            .as_array()
            .unwrap()
            .iter()
            .any(|module| module["id"] == "node_modules/module-only/module.mjs")
    );
    assert!(
        manifest["modules"]
            .as_array()
            .unwrap()
            .iter()
            .all(|module| module["id"] != "node_modules/module-only/main.mjs")
    );
    assert!(
        manifest["modules"]
            .as_array()
            .unwrap()
            .iter()
            .any(|module| module["id"] == "node_modules/typed/index.js")
    );
    assert!(
        manifest["modules"]
            .as_array()
            .unwrap()
            .iter()
            .all(|module| !module["id"].as_str().unwrap_or_default().ends_with(".d.ts"))
    );
    assert!(
        manifest["modules"]
            .as_array()
            .unwrap()
            .iter()
            .all(|module| !module["id"]
                .as_str()
                .unwrap()
                .starts_with("node_modules/typed-export/")),
        "type-only package resolution must not create browser graph edges"
    );

    project.write(
        "src/main.tsx",
        "import type { Shape } from 'bad-types'; const shape: Shape = 'not a declaration target'; function App() { return <main>{shape}</main>; }",
    );
    project.write(
        "node_modules/bad-types/package.json",
        r#"{"name":"bad-types","types":"index.js"}"#,
    );
    project.write(
        "node_modules/bad-types/index.js",
        "export const value = true;",
    );
    let invalid_type_target =
        build_project(&project.0).expect_err("reject package types field pointing to JavaScript");
    assert!(
        invalid_type_target
            .to_string()
            .contains("type target `./index.js` must end in `.d.ts`")
    );
}

#[test]
fn rejects_node_builtins_commonjs_and_blocked_or_escaping_exports_with_locations() {
    let project = TestProject::new();
    project.write(
        "src/main.tsx",
        "import { read } from 'fs/promises'; function App() { return <main>{read}</main>; }",
    );
    let builtin = build_project(&project.0).expect_err("reject Node builtin subpath");
    assert!(builtin.to_string().contains("Node.js built-in"));
    assert!(builtin.to_string().contains("src/main.tsx:1:"));

    project.write(
        "src/main.tsx",
        "import value from 'commonjs'; function App() { return <main>{value}</main>; }",
    );
    project.write(
        "node_modules/commonjs/package.json",
        r#"{"name":"commonjs","type":"module","exports":"./index.mjs"}"#,
    );
    project.write(
        "node_modules/commonjs/index.mjs",
        "module.exports = { value: 'not ESM' };",
    );
    let commonjs = build_project(&project.0).expect_err("reject CommonJS module syntax");
    assert!(commonjs.to_string().contains("CommonJS"));
    assert!(
        commonjs
            .to_string()
            .contains("node_modules/commonjs/index.mjs:1:")
    );

    project.write(
        "node_modules/commonjs/index.mjs",
        "module['exports'] = { value: 'computed CommonJS' };",
    );
    let computed_commonjs =
        build_project(&project.0).expect_err("reject computed CommonJS module.exports assignment");
    assert!(computed_commonjs.to_string().contains("CommonJS"));

    project.write(
        "node_modules/commonjs/package.json",
        r#"{"name":"commonjs","type":"commonjs","main":"./index.js"}"#,
    );
    project.write("node_modules/commonjs/index.js", "module.exports = 1;");
    let commonjs_package = build_project(&project.0).expect_err("reject commonjs package type");
    assert!(commonjs_package.to_string().contains("CommonJS `.js`"));
    assert!(commonjs_package.to_string().contains("src/main.tsx:1:"));

    project.write(
        "src/main.tsx",
        "import { value } from 'node-only'; function App() { return <main>{value}</main>; }",
    );
    project.write(
        "node_modules/node-only/package.json",
        r#"{"name":"node-only","type":"module","exports":"./index.mjs"}"#,
    );
    project.write(
        "node_modules/node-only/index.mjs",
        "import fs from 'node:fs'; export const value = fs;",
    );
    let node_only = build_project(&project.0).expect_err("reject transitive Node builtin");
    assert!(node_only.to_string().contains("Node.js built-in"));
    assert!(
        node_only
            .to_string()
            .contains("node_modules/node-only/index.mjs:1:")
    );

    project.write(
        "node_modules/commonjs/package.json",
        r#"{"name":"commonjs","exports":{"./public":"./../outside.mjs"}}"#,
    );
    project.write(
        "src/main.tsx",
        "import value from 'commonjs/private'; function App() { return <main>{value}</main>; }",
    );
    let blocked = build_project(&project.0).expect_err("reject unexported package subpath");
    assert!(
        blocked
            .to_string()
            .contains("blocked by this package's exports map")
    );
    assert!(blocked.to_string().contains("src/main.tsx:1:"));

    project.write(
        "src/main.tsx",
        "import value from 'commonjs/public'; function App() { return <main>{value}</main>; }",
    );
    let escaped = build_project(&project.0).expect_err("reject package target escape");
    assert!(escaped.to_string().contains("escapes its package boundary"));
    assert!(escaped.to_string().contains("src/main.tsx:1:"));

    project.write(
        "node_modules/commonjs/package.json",
        r#"{"name":"commonjs","exports":{"./feature/*":"./features/*.mjs"}}"#,
    );
    project.write(
        "src/main.tsx",
        "import value from 'commonjs/feature/one'; function App() { return <main>{value}</main>; }",
    );
    let pattern = build_project(&project.0).expect_err("reject exports pattern");
    assert!(
        pattern
            .to_string()
            .contains("exports patterns are not supported")
    );
    assert!(pattern.to_string().contains("src/main.tsx:1:"));

    project.write(
        "node_modules/commonjs/package.json",
        r#"{"name":"commonjs","exports":["./index.mjs"]}"#,
    );
    project.write(
        "src/main.tsx",
        "import value from 'commonjs'; function App() { return <main>{value}</main>; }",
    );
    let exports_array = build_project(&project.0).expect_err("reject exports array");
    assert!(
        exports_array
            .to_string()
            .contains("exports arrays are not supported"),
        "unexpected array diagnostic: {exports_array}"
    );
    assert!(exports_array.to_string().contains("src/main.tsx:1:"));

    project.write(
        "node_modules/commonjs/package.json",
        r#"{"name":"commonjs","exports":{"browser":null,"default":"./default.mjs"}}"#,
    );
    project.write(
        "node_modules/commonjs/default.mjs",
        "export default 'must not bypass browser condition';",
    );
    project.write(
        "src/main.tsx",
        "import value from 'commonjs'; function App() { return <main>{value}</main>; }",
    );
    let blocked_condition = build_project(&project.0)
        .expect_err("reject blocked browser condition instead of falling through to default");
    assert!(
        blocked_condition
            .to_string()
            .contains("exports condition must select a string target")
    );
}

#[test]
fn rejects_representative_commonjs_module_patterns_with_source_locations() {
    let patterns = [
        (
            "direct require",
            "const value = require('dep'); export default value;",
        ),
        (
            "module.require",
            "const value = module.require('dep'); export default value;",
        ),
        (
            "computed module.require",
            "const value = module['require']('dep'); export default value;",
        ),
        ("module.exports", "module.exports = { value: 1 };"),
        ("exports assignment", "exports.value = 1;"),
        (
            "transpiled export marker",
            "Object.defineProperty(exports, '__esModule', { value: true });",
        ),
        (
            "transpiled export assignment",
            "Object.defineProperty(exports, 'value', { enumerable: true, get() { return 1; } });",
        ),
        (
            "transpiled export merge",
            "Object.assign(exports, { value: 1 });",
        ),
    ];

    for (label, source) in patterns {
        let project = TestProject::new();
        project.write(
            "src/main.tsx",
            "import value from 'legacy-cjs'; function App() { return <main>{value}</main>; }",
        );
        project.write(
            "node_modules/legacy-cjs/package.json",
            r#"{"name":"legacy-cjs","type":"module","exports":"./index.mjs"}"#,
        );
        project.write("node_modules/legacy-cjs/index.mjs", source);

        let error = match build_project(&project.0) {
            Ok(_) => panic!("{label} CommonJS pattern should be rejected"),
            Err(error) => error,
        };
        assert!(
            error
                .to_string()
                .contains("CommonJS `require` and `exports`"),
            "unexpected {label} diagnostic: {error}"
        );
        assert!(
            error
                .to_string()
                .contains("node_modules/legacy-cjs/index.mjs:1:"),
            "{label} should point at the package source: {error}"
        );
    }
}

#[test]
fn diagnoses_legacy_javascript_entry_without_esm_metadata_as_probable_commonjs() {
    let project = TestProject::new();
    project.write(
        "src/main.tsx",
        "import value from 'legacy-main'; function App() { return <main>{value}</main>; }",
    );
    project.write(
        "node_modules/legacy-main/package.json",
        r#"{"name":"legacy-main","main":"index.js"}"#,
    );
    project.write(
        "node_modules/legacy-main/index.js",
        "module.exports = 'legacy';",
    );

    let error = build_project(&project.0).expect_err("reject ambiguous legacy JavaScript entry");
    assert!(error.to_string().contains("may be CommonJS"));
    assert!(error.to_string().contains("src/main.tsx:1:"));
}

#[test]
fn reports_malformed_and_missing_package_metadata_at_the_import() {
    let project = TestProject::new();
    project.write(
        "src/main.tsx",
        "import { value } from 'malformed'; function App() { return <main>{value}</main>; }",
    );
    project.write("node_modules/malformed/package.json", "{ invalid json");
    let malformed = build_project(&project.0).expect_err("reject malformed package manifest");
    assert!(malformed.to_string().contains("malformed package.json"));
    assert!(malformed.to_string().contains("src/main.tsx:1:"));

    project.write(
        "src/main.tsx",
        "import { value } from 'missing-file'; function App() { return <main>{value}</main>; }",
    );
    project.write(
        "node_modules/missing-file/package.json",
        r#"{"name":"missing-file","exports":"./not-here.mjs"}"#,
    );
    let missing_target = build_project(&project.0).expect_err("report missing package target");
    assert!(
        missing_target
            .to_string()
            .contains("target `./not-here.mjs` was not found")
    );
    assert!(missing_target.to_string().contains("src/main.tsx:1:"));

    project.write(
        "src/main.tsx",
        "import { value } from 'missing'; function App() { return <main>{value}</main>; }",
    );
    let missing = build_project(&project.0).expect_err("report missing installed package");
    assert!(missing.to_string().contains("install it in this project"));
}

#[test]
fn distinguishes_nested_package_instances_and_rehashes_changed_package_sources() {
    let project = TestProject::new();
    project.write(
        "src/main.tsx",
        "import { version as rootVersion } from 'shared'; import { version as nestedVersion } from 'parent'; function App() { return <main>{rootVersion}{nestedVersion}</main>; }",
    );
    project.write(
        "node_modules/shared/package.json",
        r#"{"name":"shared","type":"module","exports":"./index.js"}"#,
    );
    project.write(
        "node_modules/shared/index.js",
        "export const version = 'root';",
    );
    project.write(
        "node_modules/parent/package.json",
        r#"{"name":"parent","type":"module","exports":"./index.mjs"}"#,
    );
    project.write(
        "node_modules/parent/index.mjs",
        "import { version } from 'shared'; export const nestedVersion = version;",
    );
    project.write(
        "node_modules/parent/node_modules/shared/package.json",
        r#"{"name":"shared","type":"module","exports":"./index.js"}"#,
    );
    project.write(
        "node_modules/parent/node_modules/shared/index.js",
        "export const version = 'nested';",
    );

    build_project(&project.0).expect("build nested package versions");
    let first = project.manifest();
    let root = TestProject::module(&first, "node_modules/shared/index.js");
    let nested = TestProject::module(&first, "node_modules/parent/node_modules/shared/index.js");
    assert_ne!(root["file"], nested["file"]);
    let original_hash = root["sha256"]
        .as_str()
        .expect("root package hash")
        .to_owned();

    project.write(
        "node_modules/shared/index.js",
        "export const version = 'changed';",
    );
    build_project(&project.0).expect("rebuild changed package");
    let second = project.manifest();
    let changed = TestProject::module(&second, "node_modules/shared/index.js");
    assert_ne!(changed["sha256"].as_str().unwrap(), original_hash);
    assert_ne!(changed["file"], root["file"]);

    project.write(
        "node_modules/shared/package.json",
        r#"{"name":"shared","type":"module","exports":"./alternate.js"}"#,
    );
    project.write(
        "node_modules/shared/alternate.js",
        "export const version = 'alternate';",
    );
    build_project(&project.0).expect("rebuild after package metadata resolution changes");
    let third = project.manifest();
    assert!(
        third["modules"]
            .as_array()
            .unwrap()
            .iter()
            .any(|module| module["id"] == "node_modules/shared/alternate.js")
    );
    assert_ne!(
        TestProject::module(&third, "src/main.tsx")["file"],
        TestProject::module(&second, "src/main.tsx")["file"],
        "a changed package resolution edge should invalidate importer hashes"
    );
}

#[cfg(unix)]
#[test]
fn follows_workspace_package_links_only_when_the_target_stays_inside_the_project() {
    use std::os::unix::fs::symlink;

    let project = TestProject::new();
    project.write(
        "src/main.tsx",
        "import { value } from 'workspace-lib'; import { value as aliasValue } from 'workspace-alias'; function App() { return <main>{value}{aliasValue}</main>; }",
    );
    project.write(
        "packages/workspace-lib/package.json",
        r#"{"name":"workspace-lib","type":"module","exports":"./index.mjs"}"#,
    );
    project.write(
        "packages/workspace-lib/index.mjs",
        "export const value = 'linked';",
    );
    fs::create_dir_all(project.0.join("node_modules")).expect("create node_modules");
    symlink(
        project.0.join("packages/workspace-lib"),
        project.0.join("node_modules/workspace-lib"),
    )
    .expect("create workspace symlink");
    symlink(
        project.0.join("packages/workspace-lib"),
        project.0.join("node_modules/workspace-alias"),
    )
    .expect("create second workspace symlink");

    build_project(&project.0).expect("build workspace package link");
    let manifest = project.manifest();
    assert_eq!(
        manifest["modules"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|module| module["id"] == "packages/workspace-lib/index.mjs")
            .count(),
        1,
        "two symlink names for one package path should produce one graph module"
    );

    let outside = std::env::temp_dir().join(format!(
        "myrid-npm-outside-{}-{}",
        std::process::id(),
        NEXT_TEST_DIR.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&outside).expect("create external linked package");
    fs::write(
        outside.join("package.json"),
        r#"{"name":"external","type":"module","exports":"./index.mjs"}"#,
    )
    .expect("write external package metadata");
    fs::write(outside.join("index.mjs"), "export const value = 'outside';")
        .expect("write external package source");
    symlink(&outside, project.0.join("node_modules/external"))
        .expect("create external package symlink");
    project.write(
        "src/main.tsx",
        "import { value } from 'external'; function App() { return <main>{value}</main>; }",
    );
    let error = build_project(&project.0).expect_err("reject symlink outside project root");
    assert!(
        error
            .to_string()
            .contains("outside the configured project root")
    );
    let _ = fs::remove_dir_all(outside);
}

#[cfg(unix)]
#[test]
fn resolves_packages_in_a_pnpm_style_virtual_store_inside_the_project() {
    use std::os::unix::fs::symlink;

    let project = TestProject::new();
    project.write(
        "src/main.tsx",
        "import { value } from 'pnpm-root'; function App() { return <main>{value}</main>; }",
    );
    project.write(
        "node_modules/.pnpm/pnpm-root@1.0.0/node_modules/pnpm-root/package.json",
        r#"{"name":"pnpm-root","type":"module","exports":"./index.mjs"}"#,
    );
    project.write(
        "node_modules/.pnpm/pnpm-root@1.0.0/node_modules/pnpm-root/index.mjs",
        "import { nested } from 'nested-dep'; export const value = nested;",
    );
    project.write(
        "node_modules/.pnpm/pnpm-root@1.0.0/node_modules/nested-dep/package.json",
        r#"{"name":"nested-dep","type":"module","exports":"./index.mjs"}"#,
    );
    project.write(
        "node_modules/.pnpm/pnpm-root@1.0.0/node_modules/nested-dep/index.mjs",
        "export const nested = 'pnpm-linked';",
    );
    fs::create_dir_all(project.0.join("node_modules")).expect("create root node_modules");
    symlink(
        project
            .0
            .join("node_modules/.pnpm/pnpm-root@1.0.0/node_modules/pnpm-root"),
        project.0.join("node_modules/pnpm-root"),
    )
    .expect("create pnpm package link");

    build_project(&project.0).expect("build from pnpm-style virtual store");
    let manifest = project.manifest();
    assert!(
        manifest["modules"]
            .as_array()
            .unwrap()
            .iter()
            .any(|module| module["id"]
                == "node_modules/.pnpm/pnpm-root@1.0.0/node_modules/pnpm-root/index.mjs")
    );
    assert!(
        manifest["modules"]
            .as_array()
            .unwrap()
            .iter()
            .any(|module| module["id"]
                == "node_modules/.pnpm/pnpm-root@1.0.0/node_modules/nested-dep/index.mjs")
    );
}
