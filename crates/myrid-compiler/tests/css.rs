use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

use myrid_compiler::build_project;
use serde_json::Value;
use sha2::{Digest, Sha256};

static NEXT_TEST_DIR: AtomicU64 = AtomicU64::new(0);

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new(config: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "myrid-css-test-{}-{}",
            std::process::id(),
            NEXT_TEST_DIR.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(path.join("src")).expect("create temporary project");
        fs::write(path.join("myrid.toml"), config).expect("write project configuration");
        fs::write(
            path.join("src/main.tsx"),
            "export function App() { return <main />; }\n",
        )
        .expect("write app entry");
        Self(path)
    }

    fn write(&self, relative: &str, contents: &str) {
        let path = self.0.join(relative);
        fs::create_dir_all(path.parent().expect("test file has parent"))
            .expect("create test file parent");
        fs::write(path, contents).expect("write test source");
    }

    fn manifest(&self) -> Value {
        let path = self.0.join("dist/manifest.json");
        serde_json::from_slice(&fs::read(path).expect("read manifest"))
            .expect("parse manifest JSON")
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[test]
fn compiles_global_css_modules_imports_and_hashed_media_assets() {
    let project = TestDirectory::new("entry = \"src/main.tsx\"\n");
    project.write(
        "src/main.tsx",
        "import './global.css';\nimport styles from './Card.module.css';\nexport function App() { return <main className={styles.card} />; }\n",
    );
    project.write(
        "src/global.css",
        "@import './base.css';\n:root { --accent: rgb(20 40 60); }\n.page { color: var(--accent); }\n@media (min-width: 40rem) { .page { padding: 1rem; } }\n",
    );
    project.write("src/base.css", "body { margin: 0; }\n");
    project.write(
        "src/Card.module.css",
        ".card { background: url('./texture.svg'); & > span { color: red; } }\n@keyframes card-pulse { from { opacity: .5; } to { opacity: 1; } }\n",
    );
    project.write(
        "src/texture.svg",
        "<svg xmlns=\"http://www.w3.org/2000/svg\"/>\n",
    );

    let report = build_project(&project.0).expect("build project with CSS");
    let manifest = project.manifest();
    build_project(&project.0).expect("repeat CSS build deterministically");
    assert_eq!(manifest, project.manifest());
    assert_eq!(manifest["schema_version"], 3);
    assert_eq!(
        manifest["entrypoints"]["app"]["stylesheets"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(manifest["stylesheets"].as_array().unwrap().len(), 3);

    let global = manifest["stylesheets"]
        .as_array()
        .unwrap()
        .iter()
        .find(|sheet| sheet["id"] == "src/global.css")
        .expect("global stylesheet record");
    assert_eq!(global["imports"], serde_json::json!(["src/base.css"]));
    assert_eq!(global["entrypoints"], serde_json::json!(["app"]));
    let imported_base = manifest["stylesheets"]
        .as_array()
        .unwrap()
        .iter()
        .find(|sheet| sheet["id"] == "src/base.css")
        .expect("imported CSS record");
    assert_eq!(imported_base["entrypoints"], serde_json::json!(["app"]));

    let module = manifest["stylesheets"]
        .as_array()
        .unwrap()
        .iter()
        .find(|sheet| sheet["id"] == "src/Card.module.css")
        .expect("CSS Module record");
    assert_eq!(module["is_module"], true);
    assert_eq!(module["module"], "src/Card.module.css");
    assert_eq!(module["assets"].as_array().unwrap().len(), 1);

    for stylesheet in manifest["stylesheets"].as_array().unwrap() {
        let file = stylesheet["file"].as_str().expect("stylesheet output path");
        let bytes = fs::read(project.0.join("dist").join(file)).expect("read emitted CSS");
        assert_eq!(stylesheet["sha256"], sha256(&bytes));
        assert!(file.ends_with(&format!("{}.css", sha256(&bytes))));
        let output = String::from_utf8(bytes).expect("CSS output is UTF-8");
        if stylesheet["id"] == "src/global.css" {
            assert!(output.contains("--accent") && output.contains("var(--accent)"));
            assert!(output.contains("@media"));
        }
        if stylesheet["id"] == "src/Card.module.css" {
            let asset = &stylesheet["assets"][0];
            let asset_file = asset["file"].as_str().expect("media output path");
            let asset_bytes =
                fs::read(project.0.join("dist").join(asset_file)).expect("read copied media asset");
            assert_eq!(asset["sha256"], sha256(&asset_bytes));
            assert!(output.contains(&format!(
                "../media/{}",
                Path::new(asset_file).file_name().unwrap().to_string_lossy()
            )));
            assert!(output.contains("@keyframes"));
            assert!(output.contains("span"), "CSS nesting output was lost");
        }
    }

    let mapping = manifest["modules"]
        .as_array()
        .unwrap()
        .iter()
        .find(|module| module["id"] == "src/Card.module.css")
        .expect("CSS mapping module record");
    let mapping_js = fs::read_to_string(
        project
            .0
            .join("dist")
            .join(mapping["file"].as_str().expect("mapping JS path")),
    )
    .expect("read mapping module");
    assert!(mapping_js.contains("styles[\"card\"]"));
    assert!(mapping_js.contains("__card\""));

    let app_js = fs::read_to_string(report.javascript).expect("read generated app module");
    assert!(!app_js.contains("./global.css"));
    let html = fs::read_to_string(report.html).expect("read generated HTML");
    assert!(html.find("rel=\"stylesheet\"").unwrap() < html.find("type=\"module\"").unwrap());
    assert!(html.contains("href=\"/assets/styles/"));
}

#[test]
fn duplicate_stylesheet_imports_are_deduplicated_and_reported() {
    let project = TestDirectory::new("entry = \"src/main.tsx\"\n");
    project.write(
        "src/main.tsx",
        "import './global.css'; import './global.css'; export function App() { return <main />; }\n",
    );
    project.write("src/global.css", ".page { color: red; }\n");

    build_project(&project.0).expect("build duplicate CSS imports");
    let manifest = project.manifest();
    assert_eq!(
        manifest["entrypoints"]["app"]["stylesheets"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(manifest["stylesheets"].as_array().unwrap().len(), 1);
    assert_eq!(
        manifest["analysis"]["duplicate_dependencies"][0]["dependency"],
        "src/global.css"
    );
}

#[test]
fn development_css_keeps_readable_formatting_and_production_css_is_minified() {
    let source = ".card { color: red; padding: 1rem; }\n";
    let production = TestDirectory::new("entry = \"src/main.tsx\"\n");
    production.write(
        "src/main.tsx",
        "import './global.css'; export function App() { return <main />; }\n",
    );
    production.write("src/global.css", source);
    build_project(&production.0).expect("build production CSS");

    let development = TestDirectory::new("entry = \"src/main.tsx\"\nmode = \"development\"\n");
    development.write("src/global.css", source);
    development.write(
        "src/main.tsx",
        "import './global.css'; export function App() { return <main />; }\n",
    );
    build_project(&development.0).expect("build development CSS");

    let css_text = |project: &TestDirectory| {
        let manifest = project.manifest();
        let file = manifest["stylesheets"][0]["file"].as_str().unwrap();
        fs::read_to_string(project.0.join("dist").join(file)).expect("read CSS output")
    };
    let production_css = css_text(&production);
    let development_css = css_text(&development);
    assert!(production_css.len() < development_css.len());
    assert!(development_css.contains('\n'));
}

#[test]
fn reports_missing_stylesheets_invalid_css_and_root_escapes() {
    let missing = TestDirectory::new("entry = \"src/main.tsx\"\n");
    missing.write(
        "src/main.tsx",
        "import './missing.css'; export function App() { return <main />; }",
    );
    let error = build_project(&missing.0).expect_err("missing stylesheet should fail");
    assert!(
        error
            .to_string()
            .contains("cannot resolve stylesheet `./missing.css`")
    );

    let escape = TestDirectory::new("entry = \"src/main.tsx\"\n");
    escape.write(
        "src/main.tsx",
        "import '../../outside.css'; export function App() { return <main />; }",
    );
    let error = build_project(&escape.0).expect_err("stylesheet escape should fail");
    assert!(error.to_string().contains("escapes the project root"));

    let invalid = TestDirectory::new("entry = \"src/main.tsx\"\n");
    invalid.write(
        "src/main.tsx",
        "import './bad.css'; export function App() { return <main />; }",
    );
    invalid.write("src/bad.css", ".broken { color: red; } }\n");
    let error = build_project(&invalid.0).expect_err("invalid CSS should fail");
    assert!(error.to_string().contains("bad.css"));
    assert!(error.to_string().contains(":1:"));
}

#[test]
fn removes_side_effect_css_imports_and_rejects_invalid_import_forms() {
    let project = TestDirectory::new("entry = \"src/main.tsx\"\n");
    project.write(
        "src/main.tsx",
        "import { styles } from './global.css'; export function App() { return <main />; }",
    );
    project.write("src/global.css", ".page { color: red; }\n");
    let error = build_project(&project.0).expect_err("global CSS bindings should fail");
    assert!(
        error
            .to_string()
            .contains("side-effect import without bindings")
    );

    project.write(
        "src/main.tsx",
        "import './Card.module.css'; export function App() { return <main />; }",
    );
    project.write("src/Card.module.css", ".card { color: red; }\n");
    let error = build_project(&project.0).expect_err("CSS Modules need a default binding");
    assert!(
        error
            .to_string()
            .contains("CSS Modules must be imported with a default import")
    );
}

#[test]
fn preserves_data_and_http_urls_and_rejects_unsupported_or_missing_assets() {
    let project = TestDirectory::new("entry = \"src/main.tsx\"\n");
    project.write(
        "src/main.tsx",
        "import './global.css'; export function App() { return <main />; }",
    );
    project.write(
        "src/global.css",
        ".icon { background-image: url(data:image/svg+xml,%3Csvg%3E); mask-image: url(https://example.com/mask.svg); }\n",
    );
    build_project(&project.0).expect("data and HTTP URLs are supported");
    let manifest = project.manifest();
    let css_file = manifest["stylesheets"][0]["file"].as_str().unwrap();
    let css = fs::read_to_string(project.0.join("dist").join(css_file)).unwrap();
    assert!(css.contains("data:image/svg+xml"));
    assert!(css.contains("https://example.com/mask.svg"));

    project.write(
        "src/global.css",
        ".icon { background-image: url(\"javascript:alert(1)\"); }\n",
    );
    let error = build_project(&project.0).expect_err("unsupported protocols must fail");
    assert!(
        error.to_string().contains("unsupported CSS URL protocol"),
        "unexpected URL diagnostic: {error}"
    );

    project.write(
        "src/global.css",
        ".icon { background-image: url(./missing.svg); }\n",
    );
    let error = build_project(&project.0).expect_err("missing local assets must fail");
    assert!(
        error
            .to_string()
            .contains("cannot resolve CSS dependency `./missing.svg`")
    );
}

#[test]
fn rejects_css_import_cycles_and_unsupported_module_composition() {
    let project = TestDirectory::new("entry = \"src/main.tsx\"\n");
    project.write(
        "src/main.tsx",
        "import './first.css'; export function App() { return <main />; }",
    );
    project.write(
        "src/first.css",
        "@import './second.css';\n.first { color: red; }\n",
    );
    project.write(
        "src/second.css",
        "@import './first.css';\n.second { color: blue; }\n",
    );
    let error = build_project(&project.0).expect_err("CSS import cycles should fail");
    assert!(error.to_string().contains("cyclic CSS @import"));

    project.write(
        "src/main.tsx",
        "import styles from './Card.module.css'; export function App() { return <main className={styles.card} />; }",
    );
    project.write(
        "src/Card.module.css",
        ".base { color: red; }\n.card { composes: base; padding: 1rem; }\n",
    );
    let error = build_project(&project.0).expect_err("CSS Module composition is deferred");
    assert!(
        error
            .to_string()
            .contains("CSS Modules `composes` is not supported")
    );
}
