use std::{
    collections::BTreeMap,
    fs,
    path::{Component, Path, PathBuf},
    sync::{Arc, RwLock},
    thread,
    time::{Duration, SystemTime},
};

use myrid_compiler::{OutputInfo, build_project, output_info};

use super::{ServerOptions, bind_listener, http};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum WatchKind {
    Contents,
    Metadata,
}

#[derive(Debug, Eq, PartialEq)]
enum Fingerprint {
    Contents {
        resolved: PathBuf,
        bytes: Vec<u8>,
    },
    Metadata {
        resolved: PathBuf,
        length: u64,
        modified: Option<SystemTime>,
    },
    Missing,
}

type WatchInputs = BTreeMap<PathBuf, WatchKind>;
type Snapshot = BTreeMap<PathBuf, Fingerprint>;

pub(super) fn run_dev(options: ServerOptions) -> Result<(), String> {
    let report = build_project(&options.project_dir).map_err(|error| error.to_string())?;
    let output = output_info(&options.project_dir).map_err(|error| error.to_string())?;
    let mut inputs = watch_inputs(&output)?;
    let mut snapshot = capture_snapshot(&output.project_root, &inputs)?;
    let config = Arc::new(RwLock::new(http::ServerConfig::from_output(
        output,
        Some(1),
    )));
    let (listener, address) = bind_listener(&options)?;
    let server_config = Arc::clone(&config);
    thread::Builder::new()
        .name("myrid-dev-http".to_owned())
        .spawn(move || {
            if let Err(error) = http::serve(listener, server_config) {
                eprintln!("myrid dev server stopped: {error}");
            }
        })
        .map_err(|error| format!("could not start development server: {error}"))?;

    println!(
        "development server at http://{address}; built {}",
        report.output_dir.display()
    );
    println!("watching reachable source, styles, assets, package metadata, and configuration");

    loop {
        thread::sleep(Duration::from_millis(500));
        let observed = match capture_snapshot(&output_root(&config)?, &inputs) {
            Ok(snapshot) => snapshot,
            Err(error) => {
                eprintln!("myrid dev watcher: {error}");
                continue;
            }
        };
        if observed == snapshot {
            continue;
        }
        thread::sleep(Duration::from_millis(200));
        let settled = match capture_snapshot(&output_root(&config)?, &inputs) {
            Ok(snapshot) => snapshot,
            Err(error) => {
                eprintln!("myrid dev watcher: {error}");
                continue;
            }
        };
        if settled != observed {
            continue;
        }

        println!("source changes detected; rebuilding the project");
        match build_project(&options.project_dir) {
            Ok(report) => match output_info(&options.project_dir) {
                Ok(output) => {
                    let version = next_version(&config);
                    match config.write() {
                        Ok(mut current) => {
                            *current =
                                http::ServerConfig::from_output(output.clone(), Some(version));
                        }
                        Err(_) => {
                            eprintln!("myrid dev watcher: server configuration lock is unavailable")
                        }
                    }
                    inputs = watch_inputs(&output)?;
                    snapshot = capture_snapshot(&output.project_root, &inputs)?;
                    println!("rebuilt {}", report.output_dir.display());
                }
                Err(error) => {
                    eprintln!(
                        "myrid dev build succeeded but output metadata could not be read: {error}"
                    );
                    snapshot = settled;
                }
            },
            Err(error) => {
                eprintln!("myrid dev build failed; serving the last successful output:\n{error}");
                snapshot = settled;
            }
        }
    }
}

fn output_root(config: &Arc<RwLock<http::ServerConfig>>) -> Result<PathBuf, String> {
    config
        .read()
        .map(|config| config.project_root().to_path_buf())
        .map_err(|_| "server configuration lock is unavailable".to_owned())
}

fn next_version(config: &Arc<RwLock<http::ServerConfig>>) -> u64 {
    config
        .read()
        .map(|config| config.dev_version().unwrap_or_default().saturating_add(1))
        .unwrap_or_default()
}

fn watch_inputs(output: &OutputInfo) -> Result<WatchInputs, String> {
    let root = &output.project_root;
    let manifest_path = output.directory.join("manifest.json");
    let manifest_text = fs::read_to_string(&manifest_path).map_err(|error| {
        format!(
            "could not read build manifest `{}`: {error}",
            manifest_path.display()
        )
    })?;
    let manifest: serde_json::Value = serde_json::from_str(&manifest_text)
        .map_err(|error| format!("could not parse build manifest: {error}"))?;
    let mut inputs = WatchInputs::new();
    for name in [
        "myrid.toml",
        "package.json",
        "package-lock.json",
        "npm-shrinkwrap.json",
        "pnpm-lock.yaml",
        "yarn.lock",
    ] {
        inputs.insert(root.join(name), WatchKind::Contents);
    }
    if let Some(modules) = manifest["modules"].as_array() {
        for module in modules {
            if let Some(id) = module["id"].as_str() {
                add_source_input(root, id, &mut inputs);
            }
        }
    }
    if let Some(stylesheets) = manifest["stylesheets"].as_array() {
        for stylesheet in stylesheets {
            let Some(id) = stylesheet["id"].as_str() else {
                continue;
            };
            add_source_input(root, id, &mut inputs);
            let Some(assets) = stylesheet["assets"].as_array() else {
                continue;
            };
            let Some(stylesheet_parent) = Path::new(id).parent() else {
                continue;
            };
            for asset in assets {
                let Some(source) = asset["source"].as_str() else {
                    continue;
                };
                if let Some(path) = normalized_project_path(root, &stylesheet_parent.join(source)) {
                    inputs.insert(path, WatchKind::Metadata);
                }
            }
        }
    }
    Ok(inputs)
}

fn add_source_input(root: &Path, id: &str, inputs: &mut WatchInputs) {
    if id.starts_with("@myrid/") {
        return;
    }
    let Some(path) = normalized_project_path(root, Path::new(id)) else {
        return;
    };
    inputs.insert(path.clone(), WatchKind::Contents);
    let mut directory = path.parent();
    while let Some(parent) = directory {
        if !parent.starts_with(root) {
            break;
        }
        inputs.insert(parent.join("package.json"), WatchKind::Contents);
        if parent == root {
            break;
        }
        directory = parent.parent();
    }
}

fn normalized_project_path(root: &Path, relative: &Path) -> Option<PathBuf> {
    let mut components = Vec::new();
    for component in relative.components() {
        match component {
            Component::Normal(value) => components.push(value.to_os_string()),
            Component::CurDir => {}
            Component::ParentDir => {
                components.pop()?;
            }
            Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    let mut path = root.to_path_buf();
    for component in components {
        path.push(component);
    }
    Some(path)
}

fn capture_snapshot(root: &Path, inputs: &WatchInputs) -> Result<Snapshot, String> {
    let canonical_root = root.canonicalize().map_err(|error| {
        format!(
            "could not resolve project root `{}`: {error}",
            root.display()
        )
    })?;
    let mut snapshot = Snapshot::new();
    for (path, kind) in inputs {
        let fingerprint = match path.canonicalize() {
            Ok(resolved) if resolved.starts_with(&canonical_root) => match kind {
                WatchKind::Contents => Fingerprint::Contents {
                    resolved: resolved.clone(),
                    bytes: fs::read(&resolved).map_err(|error| {
                        format!(
                            "could not read watched project file `{}`: {error}",
                            path.display()
                        )
                    })?,
                },
                WatchKind::Metadata => {
                    let metadata = fs::metadata(&resolved).map_err(|error| {
                        format!(
                            "could not inspect watched asset `{}`: {error}",
                            path.display()
                        )
                    })?;
                    Fingerprint::Metadata {
                        resolved,
                        length: metadata.len(),
                        modified: metadata.modified().ok(),
                    }
                }
            },
            Ok(_) => {
                return Err(format!(
                    "watched input `{}` resolves outside the project root",
                    path.display()
                ));
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Fingerprint::Missing,
            Err(error) => {
                return Err(format!(
                    "could not inspect watched file `{}`: {error}",
                    path.display()
                ));
            }
        };
        snapshot.insert(path.clone(), fingerprint);
    }
    Ok(snapshot)
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        path::{Path, PathBuf},
        sync::atomic::{AtomicU64, Ordering},
    };

    use myrid_compiler::OutputInfo;

    use super::{
        Fingerprint, WatchInputs, WatchKind, capture_snapshot, normalized_project_path,
        watch_inputs,
    };

    static NEXT_TEST_DIR: AtomicU64 = AtomicU64::new(0);

    struct TestProject(PathBuf);

    impl TestProject {
        fn new() -> Self {
            let root = std::env::temp_dir().join(format!(
                "myrid-watch-test-{}-{}",
                std::process::id(),
                NEXT_TEST_DIR.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(root.join("dist")).expect("create project directories");
            fs::create_dir_all(root.join("src")).expect("create source directory");
            fs::create_dir_all(root.join("node_modules/sample")).expect("create package directory");
            fs::write(root.join("myrid.toml"), "entry = \"src/main.tsx\"\n")
                .expect("write project config");
            fs::write(root.join("src/main.tsx"), "const value = 'before';")
                .expect("write app source");
            fs::write(root.join("src/lazy.tsx"), "export const lazy = true;")
                .expect("write lazy source");
            fs::write(root.join("src/main.css"), "main {}").expect("write stylesheet source");
            fs::write(root.join("src/image.svg"), "<svg/>").expect("write media asset");
            fs::write(
                root.join("node_modules/sample/package.json"),
                "{\"type\":\"module\"}",
            )
            .expect("write package metadata");
            fs::write(
                root.join("node_modules/sample/index.mjs"),
                "export const x = 1;",
            )
            .expect("write package source");
            let manifest = serde_json::json!({
                "modules": [
                    { "id": "src/main.tsx", "dynamic_dependencies": ["src/lazy.tsx"] },
                    { "id": "src/lazy.tsx" },
                    { "id": "node_modules/sample/index.mjs" }
                ],
                "stylesheets": [{
                    "id": "src/main.css",
                    "assets": [{ "source": "image.svg" }]
                }]
            });
            fs::write(
                root.join("dist/manifest.json"),
                serde_json::to_vec(&manifest).expect("serialize test manifest"),
            )
            .expect("write test manifest");
            Self(root)
        }

        fn output(&self) -> OutputInfo {
            let root = self.0.canonicalize().expect("canonical project root");
            OutputInfo {
                project_root: root.clone(),
                directory: root.join("dist"),
                base: "/".to_owned(),
            }
        }
    }

    impl Drop for TestProject {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn watches_lazy_modules_styles_media_and_package_metadata() {
        let project = TestProject::new();
        let inputs = watch_inputs(&project.output()).expect("read watch inputs");
        let root = project.0.canonicalize().expect("project root");
        for path in [
            "src/main.tsx",
            "src/lazy.tsx",
            "src/main.css",
            "src/image.svg",
            "node_modules/sample/index.mjs",
            "node_modules/sample/package.json",
            "package-lock.json",
        ] {
            assert!(
                inputs.contains_key(&root.join(path)),
                "missing watch input `{path}`"
            );
        }
        assert_eq!(inputs[&root.join("src/image.svg")], WatchKind::Metadata);
    }

    #[test]
    fn content_snapshots_detect_same_length_edits_and_new_files() {
        let project = TestProject::new();
        let root = project.0.canonicalize().expect("project root");
        let mut inputs = WatchInputs::new();
        inputs.insert(root.join("src/main.tsx"), WatchKind::Contents);
        inputs.insert(root.join("src/added.ts"), WatchKind::Contents);
        let initial = capture_snapshot(&root, &inputs).expect("initial snapshot");
        fs::write(root.join("src/main.tsx"), "const value = 'after!';")
            .expect("write same-length source change");
        let changed_source = capture_snapshot(&root, &inputs).expect("changed source snapshot");
        assert_ne!(initial, changed_source);
        assert_eq!(
            changed_source.get(&root.join("src/added.ts")),
            Some(&Fingerprint::Missing)
        );
        fs::write(root.join("src/added.ts"), "export {};").expect("create previously missing file");
        assert_ne!(
            changed_source,
            capture_snapshot(&root, &inputs).expect("new file snapshot")
        );
    }

    #[test]
    fn lexical_paths_reject_root_escape() {
        let project = TestProject::new();
        let root = project.0.canonicalize().expect("project root");
        assert!(normalized_project_path(&root, Path::new("../outside.js")).is_none());
        assert_eq!(
            normalized_project_path(&root, Path::new("src/../main.tsx")),
            Some(root.join("main.tsx"))
        );
    }
}
