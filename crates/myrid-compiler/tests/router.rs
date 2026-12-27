use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

use myrid_compiler::build_project;
use serde_json::Value;
use sha2::{Digest, Sha256};

static NEXT_TEST_DIR: AtomicU64 = AtomicU64::new(0);

struct TestProject(PathBuf);

impl TestProject {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "myrid-router-test-{}-{}",
            std::process::id(),
            NEXT_TEST_DIR.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(path.join("src")).expect("create temporary project");
        fs::write(path.join("myrid.toml"), "entry = \"src/main.tsx\"\n")
            .expect("write project configuration");
        fs::write(
            path.join("src/main.tsx"),
            "import { createRouter, Link, RouterView } from '@myrid/router';\n\
             function Home() { return <p>Home</p>; }\n\
             const router = createRouter([{ path: '/', component: Home }]);\n\
             export function App() { return <main><Link router={router} to=\"/\">Home</Link><RouterView router={router} /></main>; }\n",
        )
        .expect("write app entry");
        Self(path)
    }

    fn manifest(&self) -> Value {
        serde_json::from_slice(&fs::read(self.0.join("dist/manifest.json")).expect("read manifest"))
            .expect("parse manifest JSON")
    }
}

impl Drop for TestProject {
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
fn emits_one_hashed_router_module_with_native_runtime_dependency() {
    let project = TestProject::new();
    build_project(&project.0).expect("build project importing the first-party router");
    let manifest = project.manifest();
    assert_eq!(
        manifest["schema_version"], 4,
        "router must emit the current manifest schema"
    );

    let modules = manifest["modules"].as_array().expect("module records");
    let router_modules = modules
        .iter()
        .filter(|module| module["id"] == "@myrid/router")
        .collect::<Vec<_>>();
    assert_eq!(
        router_modules.len(),
        1,
        "router should be emitted once per project"
    );
    let router = router_modules[0];
    let package_modules = modules
        .iter()
        .filter(|module| {
            module["id"]
                .as_str()
                .is_some_and(|id| id.starts_with("@myrid/router/"))
        })
        .collect::<Vec<_>>();
    assert!(
        !package_modules.is_empty(),
        "router internals should be emitted as native modules"
    );
    assert!(
        package_modules.iter().any(|module| {
            module["dependencies"]
                .as_array()
                .is_some_and(|dependencies| {
                    dependencies
                        .iter()
                        .any(|dependency| dependency == "@myrid/runtime")
                })
        }),
        "a router implementation module should depend on the runtime asset"
    );

    let router_file = router["file"].as_str().expect("router asset path");
    assert!(router_file.starts_with("assets/router."));
    assert!(router_file.ends_with(".js"));
    let router_bytes =
        fs::read(project.0.join("dist").join(router_file)).expect("read generated router module");
    let router_hash = sha256(&router_bytes);
    assert_eq!(router["sha256"], router_hash);
    assert!(
        router_file
            .strip_prefix("assets/router.")
            .is_some_and(|suffix| suffix.len() == 67
                && suffix.ends_with(".js")
                && suffix[..64].bytes().all(|byte| byte.is_ascii_hexdigit()))
    );
    let router_source = String::from_utf8(router_bytes).expect("router source is UTF-8");
    assert!(
        !router_source.contains("from \"@myrid/runtime\""),
        "runtime import should be rewritten"
    );
    let runtime_file = manifest["runtime"]["file"]
        .as_str()
        .expect("runtime asset path");
    assert!(
        router_source.contains("./router/"),
        "router entry should reference emitted internal modules"
    );
    assert!(runtime_file.starts_with("assets/runtime."));

    let app = modules
        .iter()
        .find(|module| module["id"] == "src/main.tsx")
        .expect("app module record");
    assert!(
        app["dependencies"]
            .as_array()
            .expect("app dependency records")
            .iter()
            .any(|dependency| dependency == "@myrid/router")
    );
    let app_source = fs::read_to_string(
        project
            .0
            .join("dist")
            .join(app["file"].as_str().expect("app asset path")),
    )
    .expect("read generated app module");
    assert!(app_source.contains(&format!("./{}", router_file.trim_start_matches("assets/"))));
}
