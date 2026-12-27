use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

use myrid_compiler::build_project;
use serde_json::Value;

static NEXT_TEST_DIR: AtomicU64 = AtomicU64::new(0);

struct TestProject(PathBuf);

impl TestProject {
    fn new(package: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "myrid-first-party-{package}-{}-{}",
            std::process::id(),
            NEXT_TEST_DIR.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(path.join("src")).expect("create temporary project");
        fs::write(path.join("myrid.toml"), "entry = \"src/main.tsx\"\n")
            .expect("write project configuration");
        let export = match package {
            "runtime" => "signal",
            "router" => "createRouter",
            "client" => "createClient",
            "realtime" => "createWebSocket",
            "ui" => "Button",
            _ => unreachable!(),
        };
        let stylesheet_import = if package == "ui" {
            "import '@myrid/ui/styles.css';"
        } else {
            ""
        };
        fs::write(
            path.join("src/main.tsx"),
            format!("{stylesheet_import} import {{ {export} as frameworkApi }} from '@myrid/{package}'; export {{ frameworkApi }}; export function App() {{ return <main />; }}"),
        )
        .expect("write app entry");
        Self(path)
    }

    fn manifest(&self) -> Value {
        serde_json::from_slice(&fs::read(self.0.join("dist/manifest.json")).expect("read manifest"))
            .expect("parse manifest")
    }
}

impl Drop for TestProject {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn emits_all_first_party_packages_as_hashed_native_module_graphs() {
    for package in ["runtime", "router", "client", "realtime", "ui"] {
        let project = TestProject::new(package);
        build_project(&project.0).expect("compile the first-party package graph");
        let manifest = project.manifest();
        let modules = manifest["modules"].as_array().expect("module list");
        let package_id = format!("@myrid/{package}");
        let root = modules
            .iter()
            .find(|module| module["id"] == package_id)
            .unwrap_or_else(|| panic!("{package_id} root module was not emitted"));
        assert!(
            root["file"]
                .as_str()
                .is_some_and(|file| file.starts_with(&format!("assets/{package}"))),
            "{package_id} should have a package-specific hashed entry asset"
        );
        if package == "ui" {
            assert!(
                manifest["stylesheets"]
                    .as_array()
                    .expect("stylesheet records")
                    .iter()
                    .any(|stylesheet| { stylesheet["id"] == "@myrid/ui/styles.css" }),
                "the explicit UI theme stylesheet should be compiled as a package asset"
            );
        }
        let internals = modules
            .iter()
            .filter(|module| {
                module["id"]
                    .as_str()
                    .is_some_and(|id| id.starts_with(&format!("{package_id}/")))
            })
            .collect::<Vec<_>>();
        assert!(
            !internals.is_empty(),
            "{package_id} internal modules were omitted"
        );
        for module in std::iter::once(root).chain(internals) {
            let relative = module["file"].as_str().expect("module output path");
            let source = fs::read_to_string(project.0.join("dist").join(relative))
                .expect("first-party module asset exists");
            assert!(
                !source.contains("myrid-internal:"),
                "internal import placeholder remained in {relative}"
            );
            assert!(
                !source.contains("from \"@myrid/"),
                "package specifier was not rewritten in {relative}"
            );
        }
        let app = modules
            .iter()
            .find(|module| module["id"] == "src/main.tsx")
            .expect("app module record");
        if package == "ui" {
            assert!(
                !fs::read_to_string(
                    project
                        .0
                        .join("dist")
                        .join(app["file"].as_str().expect("app path")),
                )
                .expect("read app output")
                .contains("@myrid/ui/styles.css"),
                "global UI CSS import should not remain in emitted JavaScript"
            );
        }
        assert!(
            app["dependencies"]
                .as_array()
                .expect("app dependencies")
                .contains(&Value::String(package_id.clone())),
            "app dependency edge to {package_id} was not recorded"
        );
        assert!(
            manifest["runtime"]["file"].is_string(),
            "package dependency should emit its runtime graph"
        );
    }
}
