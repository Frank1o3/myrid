use sha2::{Digest, Sha256};

use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

use serde_json::Value;

use myrid_compiler::{build_project, check_project, output_info};

static NEXT_TEST_DIR: AtomicU64 = AtomicU64::new(0);

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "myrid-output-test-{}-{}",
            std::process::id(),
            NEXT_TEST_DIR.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(path.join("src")).expect("create temporary project");
        fs::write(path.join("myrid.toml"), "entry = \"src/main.tsx\"\n")
            .expect("write project config");
        fs::write(
            path.join("src/main.tsx"),
            "function App() { return <main>Hello</main>; }",
        )
        .expect("write entry point");
        Self(path)
    }

    fn write(&self, relative: &str, source: &str) {
        let path = self.0.join(relative);
        fs::create_dir_all(path.parent().expect("test source has a parent"))
            .expect("create source directory");
        fs::write(path, source).expect("write source module");
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn writes_hashed_modules_html_and_versioned_manifest() {
    let project = TestDirectory::new();
    let report = build_project(&project.0).expect("build sample project");

    assert_eq!(report.html, project.0.join("dist/index.html"));
    assert!(
        report
            .javascript
            .file_name()
            .is_some_and(|name| name.to_string_lossy().starts_with("app."))
    );
    assert!(
        report
            .javascript
            .extension()
            .is_some_and(|extension| extension == "js")
    );
    let html = fs::read_to_string(&report.html).expect("read generated HTML");
    let javascript = fs::read_to_string(&report.javascript).expect("read generated JS");
    let manifest_text = fs::read_to_string(&report.manifest).expect("read generated manifest");
    let manifest: Value = serde_json::from_str(&manifest_text).expect("parse manifest JSON");
    assert_eq!(manifest["schema_version"], 4);
    assert!(
        html.contains(
            &report
                .javascript
                .file_name()
                .unwrap()
                .to_string_lossy()
                .to_string()
        )
    );
    assert!(html.contains("src=\"/assets/app."));
    assert!(!html.contains("src=\"./assets/app."));
    assert!(javascript.contains("__myridDocument.createElement(\"main\")"));
    assert!(report.runtime.is_some());
    assert!(manifest["runtime"]["file"].as_str().is_some());
    assert!(report.manifest.is_file());
    for forbidden in ["React", "require(", "process.", "Buffer", "node:"] {
        assert!(
            !javascript.contains(forbidden),
            "unexpected `{forbidden}` in generated code"
        );
    }
}

#[test]
fn checks_compiler_graph_without_creating_build_output() {
    let project = TestDirectory::new();
    let report = check_project(&project.0).expect("check sample project");

    assert_eq!(report.entry, project.0.join("src/main.tsx"));
    assert!(report.modules > 0);
    assert_eq!(report.stylesheets, 0);
    assert!(!project.0.join("dist").exists());
}

#[test]
fn checks_leave_existing_output_files_untouched() {
    let project = TestDirectory::new();
    let output = project.0.join("dist");
    fs::create_dir_all(&output).expect("create existing output directory");
    fs::write(output.join("keep.txt"), "user output").expect("write existing output marker");

    check_project(&project.0).expect("check project with existing output");

    assert_eq!(
        fs::read_to_string(output.join("keep.txt")).expect("read output marker"),
        "user output"
    );
    assert!(!output.join("index.html").exists());
    assert!(!output.join("manifest.json").exists());
}

#[test]
fn locates_built_output_without_requiring_or_compiling_source() {
    let project = TestDirectory::new();
    fs::write(
        project.0.join("myrid.toml"),
        "entry = \"src/main.tsx\"\n[build]\nbase = \"/console/\"\n",
    )
    .expect("configure subpath output");
    let report = build_project(&project.0).expect("build configured project");
    fs::remove_file(project.0.join("src/main.tsx")).expect("remove source after build");

    let output = output_info(&project.0).expect("inspect existing build output");

    assert_eq!(
        output.project_root,
        project.0.canonicalize().expect("project root")
    );
    assert_eq!(output.directory, report.output_dir);
    assert_eq!(output.base, "/console/");
}

#[test]
fn emits_local_typescript_and_tsx_dependencies_as_separate_modules() {
    let project = TestDirectory::new();
    project.write(
        "src/main.tsx",
        "import { message } from './copy'; function App() { return <main>{message}</main>; }",
    );
    project.write(
        "src/copy.tsx",
        "export const message: string = 'from a TSX module';",
    );

    let report = build_project(&project.0).expect("build project modules");
    let javascript = fs::read_to_string(&report.javascript).expect("read entry output");
    let manifest: Value =
        serde_json::from_str(&fs::read_to_string(&report.manifest).expect("read manifest"))
            .expect("parse manifest");
    let dependency = manifest["modules"]
        .as_array()
        .expect("manifest modules are an array")
        .iter()
        .find(|module| module["id"] == "src/copy.tsx")
        .expect("TSX dependency is emitted");
    let dependency_path = project.0.join("dist").join(
        dependency["file"]
            .as_str()
            .expect("dependency output path is a string"),
    );
    let dependency_js = fs::read_to_string(dependency_path).expect("read TSX dependency");
    assert!(javascript.contains("from \"./modules/src/copy.tsx."));
    assert!(dependency_js.contains("export const message = \"from a TSX module\";"));
    assert!(!dependency_js.contains(": string"));
}

#[test]
fn shakes_unused_exports_modules_and_import_bindings_but_keeps_side_effects() {
    let project = TestDirectory::new();
    project.write(
        "src/main.tsx",
        "import { chosen } from './barrel'; import { unused } from './unused'; import './effect'; function App() { return <main>{chosen}</main>; } const deadLocal = 99;",
    );
    project.write(
        "src/barrel.ts",
        "export { chosen } from './origin'; export * from './spare';",
    );
    project.write(
        "src/origin.ts",
        "const keptHelper = 1; export const chosen = keptHelper; export const deadExport = 2; const deadPrivate = 3;",
    );
    project.write("src/spare.ts", "export const unusedStar = 4;");
    project.write("src/unused.ts", "export const unused = 5;");
    project.write(
        "src/effect.ts",
        "globalThis.__myrid_tree_shake_effect = true; export const unusedValue = 6;",
    );

    let report = build_project(&project.0).expect("build shaken project");
    let manifest: Value =
        serde_json::from_str(&fs::read_to_string(&report.manifest).expect("read manifest"))
            .expect("parse manifest");
    let modules = manifest["modules"].as_array().expect("manifest modules");
    let ids = modules
        .iter()
        .filter_map(|module| module["id"].as_str())
        .collect::<Vec<_>>();
    assert!(ids.contains(&"src/barrel.ts"));
    assert!(ids.contains(&"src/origin.ts"));
    assert!(ids.contains(&"src/effect.ts"));
    assert!(!ids.contains(&"src/spare.ts"));
    assert!(!ids.contains(&"src/unused.ts"));

    let origin = modules
        .iter()
        .find(|module| module["id"] == "src/origin.ts")
        .expect("origin module");
    let origin_js = fs::read_to_string(
        project
            .0
            .join("dist")
            .join(origin["file"].as_str().expect("origin file")),
    )
    .expect("read origin module");
    assert!(origin_js.contains("chosen"));
    assert!(origin_js.contains("keptHelper"));
    assert!(!origin_js.contains("deadExport"));
    assert!(!origin_js.contains("deadPrivate"));

    let main = fs::read_to_string(&report.javascript).expect("read app module");
    assert!(!main.contains("./modules/src/unused.ts."));
    assert!(main.contains("./modules/src/effect.ts."));
    assert!(!main.contains("deadLocal"));
    assert!(
        modules
            .iter()
            .find(|module| module["id"] == "src/main.tsx")
            .expect("main module")["dependencies"]
            .as_array()
            .expect("dependency list")
            .iter()
            .all(|dependency| dependency != "src/unused.ts")
    );
}

#[test]
fn type_only_declaration_modules_are_analyzed_without_becoming_build_dependencies() {
    let project = TestDirectory::new();
    project.write(
        "src/main.tsx",
        "import type { Shape } from './types'; export const shape: Shape = { value: 1 }; export function App() { return <main>{shape.value}</main>; }",
    );
    project.write(
        "src/types.d.ts",
        "export interface Shape { value: number; }",
    );

    let report = build_project(&project.0).expect("build type-only import");
    let manifest: Value = serde_json::from_str(
        &fs::read_to_string(&report.manifest).expect("read generated manifest"),
    )
    .expect("parse generated manifest");
    let modules = manifest["modules"].as_array().expect("manifest modules");

    assert!(modules.iter().any(|module| module["id"] == "src/main.tsx"));
    assert!(
        !modules
            .iter()
            .any(|module| module["id"] == "src/types.d.ts")
    );
}

#[test]
fn emits_literal_dynamic_imports_as_separate_manifest_edges() {
    let project = TestDirectory::new();
    project.write(
        "src/main.tsx",
        "const load = () => import('./pages/Dashboard'); function App() { return <main onClick={() => {}}>{load}</main>; } export { load };",
    );
    project.write(
        "src/pages/Dashboard.tsx",
        "import './Dashboard.css'; export function Dashboard() { return <section>Dashboard</section>; }",
    );
    project.write("src/pages/Dashboard.css", ".dashboard { color: navy; }");
    let report = build_project(&project.0).expect("build lazy module");
    let app = fs::read_to_string(&report.javascript).expect("read app module");
    assert!(app.contains("import(\"./modules/src/pages/Dashboard."));
    assert!(app.contains("scheduleModulePreloads"));
    assert!(app.contains("loadModuleWithStyles"));
    assert!(app.contains("insert"));
    assert!(app.contains("listen"));
    assert!(app.contains("/assets/modules/src/pages/Dashboard."));
    assert!(app.contains("/assets/styles/"));
    let manifest: Value =
        serde_json::from_str(&fs::read_to_string(&report.manifest).expect("read manifest"))
            .expect("parse manifest");
    let preload_call = app
        .split_once("__myridScheduleModulePreloads(")
        .expect("compiler-injected preload call")
        .1
        .split_once(';')
        .expect("preload call terminator")
        .0;
    let preload_urls = preload_call
        .split('"')
        .filter(|value| value.starts_with("/assets/"))
        .collect::<Vec<_>>();
    for url in preload_urls.iter().filter(|url| url.ends_with(".js")) {
        assert!(
            manifest["modules"]
                .as_array()
                .unwrap()
                .iter()
                .any(|module| {
                    module["file"]
                        .as_str()
                        .is_some_and(|file| format!("/{file}") == **url)
                }),
            "preload references an un-emitted shaken module: {url}"
        );
    }
    for url in preload_urls.iter().filter(|url| url.ends_with(".css")) {
        assert!(
            manifest["stylesheets"]
                .as_array()
                .unwrap()
                .iter()
                .any(|sheet| {
                    sheet["file"]
                        .as_str()
                        .is_some_and(|file| format!("/{file}") == **url)
                }),
            "preload references an un-emitted stylesheet: {url}"
        );
    }
    let main = manifest["modules"]
        .as_array()
        .unwrap()
        .iter()
        .find(|module| module["id"] == "src/main.tsx")
        .unwrap();
    assert_eq!(main["dependencies"], serde_json::json!(["@myrid/runtime"]));
    assert_eq!(
        main["dynamic_dependencies"],
        serde_json::json!(["src/pages/Dashboard.tsx"])
    );
    assert_eq!(main["stylesheets"], serde_json::json!([]));
    let runtime_helpers = [
        "@myrid/runtime/insert.js",
        "@myrid/runtime/events.js",
        "@myrid/runtime/stylesheets.js",
        "@myrid/runtime/preload.js",
    ];
    for helper in runtime_helpers {
        let module = manifest["modules"]
            .as_array()
            .unwrap()
            .iter()
            .find(|module| module["id"] == helper)
            .unwrap_or_else(|| panic!("compiler-injected helper module {helper} was shaken"));
        let javascript = fs::read_to_string(
            project
                .0
                .join("dist")
                .join(module["file"].as_str().unwrap()),
        )
        .expect("read retained compiler helper");
        assert!(javascript.contains("export function"));
    }
    let dashboard = manifest["modules"]
        .as_array()
        .unwrap()
        .iter()
        .find(|module| module["id"] == "src/pages/Dashboard.tsx")
        .unwrap();
    assert_eq!(
        dashboard["stylesheets"],
        serde_json::json!(["src/pages/Dashboard.css"])
    );
    assert!(
        manifest["entrypoints"]["app"]["stylesheets"]
            .as_array()
            .unwrap()
            .iter()
            .all(|file| !file.as_str().unwrap().contains("Dashboard"))
    );
}

#[test]
fn lazy_preload_injection_keeps_the_app_fingerprint_sensitive_to_static_dependencies() {
    let project = TestDirectory::new();
    project.write(
        "src/main.tsx",
        "import { message } from './message'; const load = () => import('./lazy'); export function App() { return <main>{message}</main>; } export { load };",
    );
    project.write("src/message.ts", "export const message = 'first';");
    project.write("src/lazy.ts", "export const lazy = true;");

    let first = build_project(&project.0).expect("build initial project");
    let first_javascript = fs::read_to_string(&first.javascript).expect("read initial app");
    let first_manifest: Value =
        serde_json::from_str(&fs::read_to_string(&first.manifest).expect("read initial manifest"))
            .expect("parse initial manifest");
    let first_app_hash = first_manifest["modules"]
        .as_array()
        .unwrap()
        .iter()
        .find(|module| module["id"] == "src/main.tsx")
        .unwrap()["sha256"]
        .as_str()
        .unwrap()
        .to_owned();

    project.write("src/message.ts", "export const message = 'second';");
    let second = build_project(&project.0).expect("build changed static dependency");
    let second_javascript = fs::read_to_string(&second.javascript).expect("read changed app");
    let second_manifest: Value =
        serde_json::from_str(&fs::read_to_string(&second.manifest).expect("read changed manifest"))
            .expect("parse changed manifest");
    let second_app_hash = second_manifest["modules"]
        .as_array()
        .unwrap()
        .iter()
        .find(|module| module["id"] == "src/main.tsx")
        .unwrap()["sha256"]
        .as_str()
        .unwrap();

    assert_ne!(first_javascript, second_javascript);
    assert_ne!(first.javascript, second.javascript);
    assert_ne!(first_app_hash, second_app_hash);
}

#[test]
fn preload_changes_rehash_static_importers_in_an_app_cycle() {
    let project = TestDirectory::new();
    project.write(
        "src/main.tsx",
        "export const marker = 'app'; import { helper } from './cycle'; const load = () => import('./lazy'); export function App() { return <main>{helper}</main>; } export { load };",
    );
    project.write(
        "src/cycle.ts",
        "import { marker } from './main'; export const helper = marker;",
    );
    project.write("src/lazy.ts", "export const lazy = true;");

    let first = build_project(&project.0).expect("build adaptive project");
    let first_manifest: Value =
        serde_json::from_str(&fs::read_to_string(&first.manifest).expect("read adaptive manifest"))
            .expect("parse adaptive manifest");
    project.write(
        "myrid.toml",
        "entry = \"src/main.tsx\"\n[build]\ndelivery = \"progressive\"\n",
    );
    let second = build_project(&project.0).expect("build progressive project");
    let second_manifest: Value = serde_json::from_str(
        &fs::read_to_string(&second.manifest).expect("read progressive manifest"),
    )
    .expect("parse progressive manifest");
    let first_module = first_manifest["modules"]
        .as_array()
        .unwrap()
        .iter()
        .find(|module| module["id"] == "src/cycle.ts")
        .unwrap();
    let second_module = second_manifest["modules"]
        .as_array()
        .unwrap()
        .iter()
        .find(|module| module["id"] == "src/cycle.ts")
        .unwrap();

    assert_ne!(first_module["file"], second_module["file"]);
    assert_ne!(first_module["sha256"], second_module["sha256"]);
}

#[test]
fn manifest_records_direct_stylesheets_for_lazy_module_closure() {
    let project = TestDirectory::new();
    project.write(
        "src/main.tsx",
        "import './app.css'; const load = () => import('./pages/Lazy'); export function App() { return <main />; } export { load };",
    );
    project.write(
        "src/pages/Lazy.tsx",
        "import './Lazy.css'; import styles from './Lazy.module.css'; import { helper } from './parts/helper'; export function Lazy() { return <section className={styles.lazy}>{helper}</section>; }",
    );
    project.write(
        "src/pages/Lazy.css",
        "@import './theme.css'; .lazy { color: blue; }",
    );
    project.write("src/pages/theme.css", ".theme { color: navy; }");
    project.write("src/pages/Lazy.module.css", ".lazy { display: block; }");
    project.write(
        "src/pages/parts/helper.ts",
        "import './helper.css'; export const helper = 'ready';",
    );
    project.write("src/pages/parts/helper.css", ".helper { color: green; }");
    project.write("src/app.css", ".app { color: black; }");

    let report = build_project(&project.0).expect("build lazy stylesheet graph");
    let manifest: Value =
        serde_json::from_slice(&fs::read(&report.manifest).expect("read manifest"))
            .expect("parse manifest");
    assert_eq!(manifest["schema_version"], 4);

    let modules = manifest["modules"].as_array().expect("module records");
    let module = |id: &str| modules.iter().find(|module| module["id"] == id).unwrap();
    assert_eq!(
        module("src/main.tsx")["stylesheets"],
        serde_json::json!(["src/app.css"])
    );
    assert_eq!(
        module("src/pages/Lazy.tsx")["stylesheets"],
        serde_json::json!(["src/pages/Lazy.css", "src/pages/Lazy.module.css"])
    );
    assert_eq!(
        module("src/pages/parts/helper.ts")["stylesheets"],
        serde_json::json!(["src/pages/parts/helper.css"])
    );
    assert!(
        modules
            .iter()
            .all(|module| module["lazy_stylesheets"].is_null())
    );
    assert!(
        modules
            .iter()
            .all(|module| module["stylesheet_closure"].is_null())
    );
    assert_eq!(
        module("src/main.tsx")["dynamic_dependencies"],
        serde_json::json!(["src/pages/Lazy.tsx"])
    );

    let sheets = manifest["stylesheets"]
        .as_array()
        .expect("stylesheet records");
    let lazy_direct = module("src/pages/Lazy.tsx")["stylesheets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|id| id.as_str().unwrap().to_owned())
        .collect::<std::collections::BTreeSet<_>>();
    assert!(lazy_direct.contains("src/pages/Lazy.css"));
    assert!(lazy_direct.contains("src/pages/Lazy.module.css"));
    let lazy_css = sheets
        .iter()
        .find(|sheet| sheet["id"] == "src/pages/Lazy.css")
        .unwrap();
    assert_eq!(
        lazy_css["imports"],
        serde_json::json!(["src/pages/theme.css"])
    );
    let lazy_entry_styles = manifest["entrypoints"]["app"]["stylesheets"]
        .as_array()
        .unwrap();
    assert!(lazy_entry_styles.iter().all(|path| {
        !path.as_str().unwrap().contains("pages/Lazy")
            && !path.as_str().unwrap().contains("pages/parts/helper")
    }));
    assert_eq!(lazy_css["entrypoints"], serde_json::json!([]));

    let mut pending_modules = vec!["src/pages/Lazy.tsx".to_owned()];
    let mut visited_modules = std::collections::BTreeSet::new();
    let mut direct_stylesheets = std::collections::BTreeSet::new();
    while let Some(id) = pending_modules.pop() {
        if !visited_modules.insert(id.clone()) {
            continue;
        }
        let current = module(&id);
        direct_stylesheets.extend(
            current["stylesheets"]
                .as_array()
                .unwrap()
                .iter()
                .map(|stylesheet| stylesheet.as_str().unwrap().to_owned()),
        );
        pending_modules.extend(
            current["dependencies"]
                .as_array()
                .unwrap()
                .iter()
                .map(|dependency| dependency.as_str().unwrap().to_owned())
                .filter(|dependency| {
                    modules
                        .iter()
                        .any(|module| module["id"].as_str() == Some(dependency.as_str()))
                }),
        );
    }
    let mut pending_stylesheets = direct_stylesheets.into_iter().collect::<Vec<_>>();
    let mut stylesheet_closure = std::collections::BTreeSet::new();
    while let Some(id) = pending_stylesheets.pop() {
        if !stylesheet_closure.insert(id.clone()) {
            continue;
        }
        let stylesheet = sheets.iter().find(|sheet| sheet["id"] == id).unwrap();
        pending_stylesheets.extend(
            stylesheet["imports"]
                .as_array()
                .unwrap()
                .iter()
                .map(|import| import.as_str().unwrap().to_owned()),
        );
    }
    assert_eq!(
        stylesheet_closure,
        [
            "src/pages/Lazy.css".to_owned(),
            "src/pages/Lazy.module.css".to_owned(),
            "src/pages/parts/helper.css".to_owned(),
            "src/pages/theme.css".to_owned(),
        ]
        .into_iter()
        .collect()
    );
}

#[test]
fn applies_public_asset_base_to_html_and_manifest() {
    let project = TestDirectory::new();
    fs::write(
        project.0.join("myrid.toml"),
        "entry = \"src/main.tsx\"\n[build]\nbase = \"/my-app/\"\ndelivery = \"progressive\"\n",
    )
    .expect("write project config");
    let report = build_project(&project.0).expect("build subpath deployment");
    let html = fs::read_to_string(&report.html).expect("read generated HTML");
    let manifest: Value =
        serde_json::from_str(&fs::read_to_string(&report.manifest).expect("read manifest"))
            .expect("parse manifest");
    assert!(html.contains("/my-app/assets/app."));
    assert_eq!(manifest["base"], "/my-app/");
    assert_eq!(manifest["delivery"], "progressive");
    assert!(
        manifest["entrypoints"]["app"]["file"]
            .as_str()
            .unwrap()
            .starts_with("my-app/assets/app.")
    );
}

#[test]
fn applies_root_and_subpath_bases_to_lazy_modules_styles_media_and_preloads() {
    for (base, public_prefix, manifest_prefix) in [
        ("/", "/assets/", "assets/"),
        ("/my-app/", "/my-app/assets/", "my-app/assets/"),
    ] {
        let project = TestDirectory::new();
        fs::write(
            project.0.join("myrid.toml"),
            format!("entry = \"src/main.tsx\"\n[build]\nbase = {base:?}\ndelivery = \"eager\"\n"),
        )
        .expect("write project config");
        project.write(
            "src/main.tsx",
            "import './shell.css'; const load = () => import('./pages/Lazy'); function App() { return <main />; } export { load };",
        );
        project.write(
            "src/shell.css",
            ".shell { background-image: url('./media/shell.svg'); }",
        );
        project.write(
            "src/pages/Lazy.tsx",
            "import styles from './Lazy.module.css'; export function Lazy() { return <section className={styles.lazy}>Lazy</section>; }",
        );
        project.write(
            "src/pages/Lazy.module.css",
            ".lazy { background-image: url('../media/lazy.svg'); }",
        );
        project.write(
            "src/media/shell.svg",
            "<svg xmlns=\"http://www.w3.org/2000/svg\"/>",
        );
        project.write(
            "src/media/lazy.svg",
            "<svg xmlns=\"http://www.w3.org/2000/svg\"/>",
        );

        let report = build_project(&project.0).expect("build based application");
        let html = fs::read_to_string(&report.html).expect("read generated HTML");
        let app_javascript = fs::read_to_string(&report.javascript).expect("read app module");
        let manifest: Value =
            serde_json::from_slice(&fs::read(&report.manifest).expect("read generated manifest"))
                .expect("parse manifest");

        assert!(
            html.contains(&format!("src=\"{public_prefix}app.")),
            "base {base}"
        );
        assert!(
            html.contains(&format!("href=\"{public_prefix}styles/")),
            "base {base}"
        );
        assert!(
            app_javascript.contains(&format!("{public_prefix}modules/src/pages/Lazy.tsx.")),
            "lazy preload did not use base {base}"
        );
        assert!(
            app_javascript.contains(&format!("{public_prefix}styles/")),
            "lazy stylesheet URL did not use base {base}"
        );
        assert!(app_javascript.contains("import(\"./modules/src/pages/Lazy.tsx."));
        assert!(app_javascript.contains("from \"./runtime."));

        assert_eq!(manifest["base"], base);
        for file in manifest["entrypoints"]["app"]["stylesheets"]
            .as_array()
            .expect("app stylesheets")
        {
            assert!(file.as_str().unwrap().starts_with(manifest_prefix));
        }
        for module in manifest["modules"].as_array().expect("module records") {
            assert!(
                module["file"]
                    .as_str()
                    .unwrap()
                    .starts_with(manifest_prefix)
            );
        }
        let sheets = manifest["stylesheets"]
            .as_array()
            .expect("stylesheet records");
        assert!(sheets.iter().any(|sheet| {
            sheet["id"] == "src/pages/Lazy.module.css"
                && sheet["file"].as_str().unwrap().starts_with(manifest_prefix)
        }));
        for asset in sheets
            .iter()
            .flat_map(|sheet| sheet["assets"].as_array().into_iter().flatten())
        {
            assert!(asset["file"].as_str().unwrap().starts_with(manifest_prefix));
        }
        let lazy_css = sheets
            .iter()
            .find(|sheet| sheet["id"] == "src/pages/Lazy.module.css")
            .expect("lazy stylesheet");
        let lazy_css_path = lazy_css["file"].as_str().unwrap();
        let lazy_css_file = project.0.join("dist").join(
            lazy_css_path
                .strip_prefix(base.trim_start_matches('/'))
                .unwrap(),
        );
        let lazy_css_text = fs::read_to_string(lazy_css_file).expect("read lazy CSS");
        assert!(
            lazy_css_text.contains("../media/"),
            "media URL must stay relative to CSS"
        );
        assert!(
            lazy_css["assets"][0]["file"]
                .as_str()
                .unwrap()
                .starts_with(manifest_prefix)
        );
    }
}

#[test]
fn public_base_path_cannot_inject_html_attributes() {
    let project = TestDirectory::new();
    fs::write(
        project.0.join("myrid.toml"),
        "entry = \"src/main.tsx\"\n[build]\nbase = \"/my-app\\\" onload=\\\"alert(1)\"\n",
    )
    .expect("write injection-shaped config");

    let report = build_project(&project.0).expect("encode unsafe URL characters");
    let html = fs::read_to_string(report.html).expect("read generated HTML");
    assert!(
        !html.contains(" onload="),
        "base path injected an attribute: {html}"
    );
    assert!(html.contains("%22"), "quote was not URL-encoded: {html}");
}

#[test]
fn rejects_variable_and_missing_dynamic_imports_at_the_import_site() {
    let project = TestDirectory::new();
    project.write(
        "src/main.tsx",
        "const load = (path: string) => import(path); function App() { return <main />; }",
    );
    let error = build_project(&project.0).expect_err("reject variable dynamic import");
    assert!(error.to_string().contains("literal string path"));

    project.write(
        "src/main.tsx",
        "const load = () => import('./missing'); function App() { return <main />; }",
    );
    let error = build_project(&project.0).expect_err("reject unresolved dynamic import");
    assert!(
        error
            .to_string()
            .contains("cannot resolve module `./missing`")
    );
}

#[test]
fn rejects_dynamic_imports_that_escape_the_project_root() {
    let project = TestDirectory::new();
    project.write(
        "src/main.tsx",
        "const load = () => import('../../../outside'); function App() { return <main />; }",
    );

    let error = build_project(&project.0).expect_err("reject dynamic root escape");
    assert!(error.to_string().contains("escapes the project root"));
}

#[test]
fn dynamic_cycles_are_preserved_and_invalidate_hashes() {
    let project = TestDirectory::new();
    fs::write(
        project.0.join("myrid.toml"),
        "entry = \"src/main.tsx\"\n[build]\ndelivery = \"progressive\"\n",
    )
    .expect("write project config");
    project.write(
        "src/main.tsx",
        "export const loadLazy = () => import('./lazy'); function App() { return <main />; }",
    );
    project.write(
        "src/lazy.ts",
        "export const loadMain = () => import('./main'); export const label = 'before';",
    );

    let first_report = build_project(&project.0).expect("build dynamic cycle");
    let first_manifest: Value =
        serde_json::from_slice(&fs::read(&first_report.manifest).expect("read first manifest"))
            .expect("parse first manifest");
    let main = first_manifest["modules"]
        .as_array()
        .unwrap()
        .iter()
        .find(|module| module["id"] == "src/main.tsx")
        .unwrap();
    let lazy = first_manifest["modules"]
        .as_array()
        .unwrap()
        .iter()
        .find(|module| module["id"] == "src/lazy.ts")
        .unwrap();
    assert_eq!(main["dependencies"], serde_json::json!(["@myrid/runtime"]));
    assert_eq!(
        main["dynamic_dependencies"],
        serde_json::json!(["src/lazy.ts"])
    );
    assert_eq!(
        lazy["dynamic_dependencies"],
        serde_json::json!(["src/main.tsx"])
    );
    assert!(
        first_manifest["analysis"]["circular_dependencies"]
            .as_array()
            .unwrap()
            .iter()
            .any(|cycle| cycle == &serde_json::json!(["src/lazy.ts", "src/main.tsx"]))
    );
    let main_js = fs::read_to_string(project.0.join("dist").join(main["file"].as_str().unwrap()))
        .expect("read generated main module");
    assert!(main_js.contains("import(\"./modules/src/lazy.ts."));

    project.write(
        "src/lazy.ts",
        "export const loadMain = () => import('./main'); export const label = 'after';",
    );
    let second_report = build_project(&project.0).expect("rebuild changed dynamic cycle");
    let second_manifest: Value =
        serde_json::from_slice(&fs::read(second_report.manifest).expect("read second manifest"))
            .expect("parse second manifest");
    let second_main = second_manifest["modules"]
        .as_array()
        .unwrap()
        .iter()
        .find(|module| module["id"] == "src/main.tsx")
        .unwrap();
    let second_lazy = second_manifest["modules"]
        .as_array()
        .unwrap()
        .iter()
        .find(|module| module["id"] == "src/lazy.ts")
        .unwrap();
    assert_ne!(main["file"], second_main["file"]);
    assert_ne!(lazy["file"], second_lazy["file"]);
}

#[test]
fn identifies_shared_modules_and_emits_multiple_entrypoints() {
    let project = TestDirectory::new();
    project.write(
        "myrid.toml",
        "entry = \"src/main.tsx\"\n[entries]\nadmin = \"src/admin.ts\"\n",
    );
    project.write(
        "src/main.tsx",
        "import { value } from './shared'; function App() { return <main>{value}</main>; }",
    );
    project.write(
        "src/admin.ts",
        "import { value } from './shared'; export const admin = value;",
    );
    project.write("src/shared.ts", "export const value: string = 'shared';");

    let report = build_project(&project.0).expect("build multiple entries");
    assert_eq!(report.entrypoints.len(), 2);
    assert!(report.entrypoints["admin"].is_file());
    let manifest: Value =
        serde_json::from_str(&fs::read_to_string(&report.manifest).expect("read manifest"))
            .expect("parse manifest");
    let modules = manifest["modules"].as_array().expect("modules array");
    let shared_matches = modules
        .iter()
        .filter(|module| module["id"] == "src/shared.ts")
        .collect::<Vec<_>>();
    assert_eq!(shared_matches.len(), 1);
    let shared = shared_matches[0];
    assert_eq!(shared["shared"], true);
    assert_eq!(shared["entrypoints"], serde_json::json!(["admin", "app"]));
    let shared_file = shared["file"].as_str().expect("shared file path");
    let shared_name = shared_file
        .rsplit('/')
        .next()
        .expect("shared file has a basename");
    let app_js = fs::read_to_string(&report.javascript).expect("read app module");
    let admin_js = fs::read_to_string(&report.entrypoints["admin"]).expect("read admin module");
    assert!(app_js.contains(&format!("./modules/src/{shared_name}")));
    assert!(admin_js.contains(&format!("../modules/src/{shared_name}")));
    assert!(
        manifest["entrypoints"]["admin"]["file"]
            .as_str()
            .is_some_and(|file| file.starts_with("assets/entries/admin."))
    );
}

#[test]
fn preserves_valid_cycles_and_reports_duplicate_references() {
    let project = TestDirectory::new();
    project.write(
            "src/main.tsx",
            "import { first } from './first'; import './first.ts'; function App() { return <main>{first}</main>; }",
        );
    project.write(
        "src/first.ts",
        "import { second } from './second'; export const first = second;",
    );
    project.write(
        "src/second.ts",
        "import { first } from './first'; export const second = first;",
    );

    let report = build_project(&project.0).expect("cycles remain valid modules");
    let manifest: Value =
        serde_json::from_str(&fs::read_to_string(&report.manifest).expect("read manifest"))
            .expect("parse manifest");
    assert_eq!(
        manifest["analysis"]["duplicate_dependencies"][0]["references"],
        2
    );
    assert_eq!(
        manifest["analysis"]["circular_dependencies"][0],
        serde_json::json!(["src/first.ts", "src/second.ts"])
    );
    for module in manifest["modules"].as_array().expect("modules array") {
        if !module["id"]
            .as_str()
            .is_some_and(|id| id.starts_with("src/"))
        {
            continue;
        }
        let output = project
            .0
            .join("dist")
            .join(module["file"].as_str().unwrap());
        let code = fs::read_to_string(output).expect("read emitted module");
        assert!(code.starts_with("import ") || code.starts_with("export "));
    }
}

#[test]
fn generated_graph_and_asset_names_are_deterministic() {
    let project = TestDirectory::new();
    project.write(
        "myrid.toml",
        "entry = \"src/main.tsx\"\n[entries]\nother = \"src/other.ts\"\n",
    );
    project.write(
        "src/main.tsx",
        "import { value } from './value'; function App() { return <main>{value}</main>; }",
    );
    project.write("src/value.ts", "export const value = 'stable';");
    project.write("src/other.ts", "export const other = 'independent';");

    let first = build_project(&project.0).expect("first build");
    let first_manifest = fs::read_to_string(&first.manifest).expect("first manifest");
    let first_javascript = fs::read_to_string(&first.javascript).expect("first app module");
    let second = build_project(&project.0).expect("second build");
    assert_eq!(first.javascript, second.javascript);
    assert_eq!(first.entrypoints["other"], second.entrypoints["other"]);
    assert_eq!(
        first_manifest,
        fs::read_to_string(second.manifest).expect("second manifest")
    );
    assert_eq!(
        first_javascript,
        fs::read_to_string(second.javascript).expect("second app module")
    );

    let manifest: Value = serde_json::from_str(&first_manifest).expect("parse manifest");
    for module in manifest["modules"].as_array().expect("modules array") {
        let bytes = fs::read(
            project
                .0
                .join("dist")
                .join(module["file"].as_str().expect("module file")),
        )
        .expect("read emitted module bytes");
        assert_eq!(module["sha256"], sha256(&bytes));
    }
    let runtime_bytes = fs::read(
        project
            .0
            .join("dist")
            .join(manifest["runtime"]["file"].as_str().expect("runtime file")),
    )
    .expect("read emitted runtime bytes");
    assert_eq!(manifest["runtime"]["sha256"], sha256(&runtime_bytes));

    project.write("src/value.ts", "export const value = 'updated';");
    let third = build_project(&project.0).expect("third build");
    assert_ne!(first.javascript, third.javascript);
    assert_eq!(first.entrypoints["other"], third.entrypoints["other"]);
}

#[test]
fn browser_modules_have_no_node_runtime_references() {
    let project = TestDirectory::new();
    project.write(
            "src/main.tsx",
            "import { count } from './nested/state'; function App() { return <main>{count.get()}</main>; }",
        );
    project.write(
        "src/nested/state.ts",
        "import { signal } from '@myrid/runtime'; export const count = signal(1);",
    );
    let report = build_project(&project.0).expect("build browser modules");
    let manifest: Value =
        serde_json::from_str(&fs::read_to_string(&report.manifest).expect("read manifest"))
            .expect("parse manifest");
    let runtime_name = manifest["runtime"]["file"]
        .as_str()
        .expect("runtime file path")
        .rsplit('/')
        .next()
        .expect("runtime filename");
    let app_js = fs::read_to_string(&report.javascript).expect("read app module");
    assert!(app_js.contains(&format!("./{runtime_name}")));
    let state_file = manifest["modules"]
        .as_array()
        .expect("modules array")
        .iter()
        .find(|module| module["id"] == "src/nested/state.ts")
        .expect("state module exists")["file"]
        .as_str()
        .expect("state file path");
    let state_js =
        fs::read_to_string(project.0.join("dist").join(state_file)).expect("read state module");
    assert!(state_js.contains(&format!("../../../{runtime_name}")));
    for path in report.entrypoints.values() {
        let javascript = fs::read_to_string(path).expect("read entry module");
        for forbidden in ["require(", "process.", "Buffer", "node:"] {
            assert!(!javascript.contains(forbidden));
        }
    }
    let runtime =
        fs::read_to_string(report.runtime.expect("runtime emitted")).expect("read runtime module");
    for forbidden in ["require(", "process.", "Buffer", "node:"] {
        assert!(!runtime.contains(forbidden));
    }
}

#[test]
fn cycle_member_changes_invalidate_cycle_and_dependents_only() {
    let project = TestDirectory::new();
    project.write(
        "myrid.toml",
        "entry = \"src/main.tsx\"\n[entries]\nstandalone = \"src/standalone.ts\"\n",
    );
    project.write(
        "src/main.tsx",
        "import { first } from './first'; function App() { return <main>{first()}</main>; }",
    );
    project.write(
            "src/first.ts",
            "import { second } from './second'; export const first = () => second() + 1; export const seed = 1;",
        );
    project.write(
        "src/second.ts",
        "import { seed } from './first'; export const second = () => seed;",
    );
    project.write("src/standalone.ts", "export const standalone = 'isolated';");

    let before = build_project(&project.0).expect("initial cyclic build");
    let before_manifest: Value =
        serde_json::from_str(&fs::read_to_string(&before.manifest).expect("read manifest"))
            .expect("parse manifest");
    let before_files = |id: &str| {
        before_manifest["modules"]
            .as_array()
            .expect("modules array")
            .iter()
            .find(|module| module["id"] == id)
            .expect("module present")["file"]
            .as_str()
            .expect("file string")
            .to_owned()
    };

    project.write(
        "src/second.ts",
        "import { seed } from './first'; export const second = () => seed + 10;",
    );
    let after = build_project(&project.0).expect("rebuilt cyclic build");
    let after_manifest: Value =
        serde_json::from_str(&fs::read_to_string(&after.manifest).expect("read manifest"))
            .expect("parse manifest");
    let after_files = |id: &str| {
        after_manifest["modules"]
            .as_array()
            .expect("modules array")
            .iter()
            .find(|module| module["id"] == id)
            .expect("module present")["file"]
            .as_str()
            .expect("file string")
            .to_owned()
    };

    assert_ne!(before.javascript, after.javascript);
    assert_ne!(before_files("src/first.ts"), after_files("src/first.ts"));
    assert_ne!(before_files("src/second.ts"), after_files("src/second.ts"));
    assert_eq!(
        before_files("src/standalone.ts"),
        after_files("src/standalone.ts")
    );
    assert_eq!(
        before.entrypoints["standalone"],
        after.entrypoints["standalone"]
    );
    assert_eq!(
        after_manifest["analysis"]["circular_dependencies"],
        serde_json::json!([["src/first.ts", "src/second.ts"]])
    );
}

#[test]
fn manifest_records_reexports_and_all_emitted_imports_resolve() {
    let project = TestDirectory::new();
    project.write(
        "myrid.toml",
        "entry = \"src/main.tsx\"\n[entries]\nworker = \"src/worker.ts\"\n",
    );
    project.write(
        "src/main.tsx",
        "import { greet } from './barrel'; function App() { return <main>{greet}</main>; }",
    );
    project.write(
        "src/barrel.ts",
        "export { greet } from './leaf'; export * from './extra';",
    );
    project.write("src/leaf.ts", "export const greet = 'hello';");
    project.write(
        "src/extra.ts",
        "import { signal } from '@myrid/runtime'; export const count = signal(0);",
    );
    project.write(
        "src/worker.ts",
        "import { count } from './extra'; export const current = () => count.get();",
    );

    let report = build_project(&project.0).expect("build re-export graph");
    let manifest: Value =
        serde_json::from_str(&fs::read_to_string(&report.manifest).expect("read manifest"))
            .expect("parse manifest");
    let modules = manifest["modules"].as_array().expect("modules array");
    let ids = modules
        .iter()
        .map(|module| module["id"].as_str().expect("module id").to_owned())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(ids.len(), modules.len());

    let barrel = modules
        .iter()
        .find(|module| module["id"] == "src/barrel.ts")
        .expect("barrel module present");
    assert_eq!(
        barrel["reexports"],
        serde_json::json!(["src/extra.ts", "src/leaf.ts"])
    );
    assert_eq!(
        barrel["dependencies"],
        serde_json::json!(["src/extra.ts", "src/leaf.ts"])
    );

    let dist = project.0.join("dist");
    for (name, entry) in manifest["entrypoints"]
        .as_object()
        .expect("entrypoints object")
    {
        let entry_id = entry["module"].as_str().expect("entry module id");
        let entry_file = entry["file"].as_str().expect("entry file");
        let matched = modules
            .iter()
            .find(|module| module["id"] == entry_id)
            .unwrap_or_else(|| panic!("entrypoint `{name}` missing from modules"));
        assert_eq!(matched["file"], entry_file);
        assert!(dist.join(entry_file).is_file());
    }

    for module in modules {
        let file = module["file"].as_str().expect("module file");
        let full_path = dist.join(file);
        let bytes = fs::read(&full_path).expect("read emitted module");
        assert_eq!(module["sha256"], sha256(&bytes));
        for dependency in module["dependencies"]
            .as_array()
            .expect("dependencies array")
        {
            let target = dependency.as_str().expect("dependency id");
            assert!(target == "@myrid/runtime" || ids.contains(target));
        }

        let source = String::from_utf8(bytes).expect("valid UTF-8 JS");
        let allocator = oxc_allocator::Allocator::default();
        let parsed =
            oxc_parser::Parser::new(&allocator, &source, oxc_span::SourceType::mjs()).parse();
        assert!(parsed.diagnostics.is_empty() && !parsed.fatal_error);
        let base_dir = full_path.parent().expect("module has parent dir");
        for statement in &parsed.program.body {
            let spec = match statement {
                oxc_ast::ast::Statement::ImportDeclaration(node) => {
                    Some(node.source.value.display().to_string())
                }
                oxc_ast::ast::Statement::ExportFromDeclaration(node) => {
                    Some(node.source.value.display().to_string())
                }
                oxc_ast::ast::Statement::ExportAllDeclaration(node) => {
                    Some(node.source.value.display().to_string())
                }
                _ => None,
            };
            if let Some(spec) = spec {
                assert!(
                    spec.starts_with("./") || spec.starts_with("../"),
                    "expected relative browser import, got `{spec}`"
                );
                let resolved = base_dir
                    .join(spec)
                    .canonicalize()
                    .expect("rewritten import target must exist on disk");
                assert!(resolved.starts_with(dist.canonicalize().expect("canonical dist")));
            }
        }
    }
}

#[test]
fn compiles_multi_module_components_with_runtime_edge_and_no_auto_mount() {
    let project = TestDirectory::new();
    project.write(
        "src/components/Panel.tsx",
        "\
import type { MyridChildren } from '@myrid/runtime';
export interface PanelProps { title: string; children?: MyridChildren; }
export function Panel(props: PanelProps) {
  return <section><h2>{props.title}</h2><div>{props.children}</div></section>;
}
",
    );
    project.write(
        "src/components/Action.tsx",
        "\
export interface ActionProps { label: string; onClick?: () => void; }
export default function Action(props: ActionProps) {
  return <button onClick={props.onClick}>{props.label}</button>;
}
",
    );
    project.write(
        "src/main.tsx",
        "\
import { Panel } from './components/Panel';
import Action from './components/Action';
export function App() {
  return <Panel title=\"Demo\"><Action label=\"Run\" /></Panel>;
}
",
    );

    let report = build_project(&project.0).expect("build composed project");
    let manifest: Value =
        serde_json::from_str(&fs::read_to_string(&report.manifest).expect("read manifest"))
            .expect("parse manifest");
    let modules = manifest["modules"].as_array().expect("modules array");
    assert_eq!(
        modules
            .iter()
            .filter(|module| module["id"]
                .as_str()
                .is_some_and(|id| id.starts_with("src/")))
            .count(),
        3
    );
    let runtime_name = manifest["runtime"]["file"]
        .as_str()
        .expect("runtime file")
        .rsplit('/')
        .next()
        .expect("runtime basename");

    for id in ["src/components/Panel.tsx", "src/components/Action.tsx"] {
        let entry = modules
            .iter()
            .find(|module| module["id"] == id)
            .expect("component module present");
        assert_eq!(entry["dependencies"], serde_json::json!(["@myrid/runtime"]));
        let code = fs::read_to_string(
            project
                .0
                .join("dist")
                .join(entry["file"].as_str().expect("component file")),
        )
        .expect("read component JS");
        assert!(code.contains(runtime_name));
        assert!(!code.contains("mountApp"));
        assert!(!code.contains("export default __myridMountApp"));
    }

    let app_js = fs::read_to_string(&report.javascript).expect("read app JS");
    assert!(app_js.contains("export { __myridMountApp as mountApp };"));
    assert!(app_js.contains("export default __myridMountApp();"));
    assert!(!app_js.contains("const __myridDocument = document;"));
}

#[test]
fn rejects_missing_component_import_with_source_location() {
    let project = TestDirectory::new();
    project.write(
            "src/main.tsx",
            "import { Missing } from './components/Missing';\nexport function App() { return <Missing />; }\n",
        );
    let error = build_project(&project.0).expect_err("missing component import must fail");
    assert!(
        error
            .to_string()
            .starts_with(&format!("{}:1:", project.0.join("src/main.tsx").display()))
    );
    assert!(
        error
            .to_string()
            .contains("cannot resolve module `./components/Missing`")
    );
}

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
