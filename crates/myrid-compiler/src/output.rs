use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Component, Path, PathBuf},
};

use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::{
    MyridError,
    config::discover_project,
    graph::{DependencyEdge, ProjectGraph, RUNTIME_MODULE_ID, SourceModule, build_graph},
    module::{compile_typescript_module, rewrite_import_specifiers},
    tsx::compile_tsx_with_imports,
};

const RUNTIME_SOURCE: &str = include_str!("../../../packages/myrid-runtime/src/index.js");
const RUNTIME_PLACEHOLDER: &str = "myrid-internal:runtime";

/// Details about files written by [`build_project`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BuildReport {
    /// Absolute path to the primary TSX entry point.
    pub entry: PathBuf,
    /// Absolute path to the output directory.
    pub output_dir: PathBuf,
    /// Absolute path to the generated primary JavaScript entry module.
    pub javascript: PathBuf,
    /// Absolute path to the generated HTML document.
    pub html: PathBuf,
    /// Absolute path to the generated manifest.
    pub manifest: PathBuf,
    /// Absolute path to the copied browser runtime, when used by the application graph.
    pub runtime: Option<PathBuf>,
    /// Absolute generated entry modules keyed by their configured names.
    pub entrypoints: BTreeMap<String, PathBuf>,
}

#[derive(Serialize)]
struct Manifest {
    schema_version: u32,
    entrypoints: BTreeMap<String, ManifestEntry>,
    modules: Vec<ManifestModule>,
    runtime: Option<ManifestAsset>,
    analysis: ManifestAnalysis,
}

#[derive(Serialize)]
struct ManifestEntry {
    module: String,
    file: String,
}

#[derive(Serialize)]
struct ManifestModule {
    id: String,
    file: String,
    sha256: String,
    dependencies: Vec<String>,
    reexports: Vec<String>,
    entrypoints: Vec<String>,
    shared: bool,
}

#[derive(Serialize)]
struct ManifestAsset {
    file: String,
    sha256: String,
}

#[derive(Serialize)]
struct ManifestAnalysis {
    unused_modules: Vec<String>,
    duplicate_dependencies: Vec<ManifestDuplicate>,
    circular_dependencies: Vec<Vec<String>>,
}

#[derive(Serialize)]
struct ManifestDuplicate {
    module: String,
    dependency: String,
    references: usize,
}

/// Compile a configured project into independent browser ES modules and a versioned manifest.
///
/// Project source boundaries are preserved. The build writes hashed JavaScript assets, an HTML
/// shell, and `manifest.json`; it leaves unrelated files in the output directory alone.
pub fn build_project(project_dir: impl AsRef<Path>) -> Result<BuildReport, MyridError> {
    let project = discover_project(project_dir.as_ref())?;
    let graph = build_graph(&project)?;
    let mut templates = BTreeMap::new();
    for (id, module) in &graph.modules {
        let resolved = placeholder_imports(&module.dependencies);
        let javascript = if graph.entrypoints.get("app") == Some(id)
            && module
                .path
                .extension()
                .is_some_and(|extension| extension == "tsx")
        {
            compile_tsx_with_imports(&module.path, &module.source, &resolved)?.javascript
        } else {
            compile_typescript_module(&module.path, &module.source, &resolved)?
        };
        templates.insert(id.clone(), javascript);
    }

    let has_runtime = graph
        .modules
        .values()
        .flat_map(|module| &module.dependencies)
        .any(|dependency| dependency.target == RUNTIME_MODULE_ID);
    if has_runtime {
        templates.insert(RUNTIME_MODULE_ID.to_owned(), RUNTIME_SOURCE.to_owned());
    }

    let hashes = content_hashes(&graph, &templates);
    let mut asset_paths = BTreeMap::new();
    for id in templates.keys() {
        let hash = hashes.get(id).expect("every module has a content hash");
        asset_paths.insert(id.clone(), module_asset_path(id, hash, &graph));
    }

    let mut generated = BTreeMap::new();
    for (id, template) in &templates {
        let mut replacements = BTreeMap::new();
        for dependency in module_dependencies(&graph, id) {
            let target_path = asset_paths
                .get(dependency)
                .expect("module dependency has a generated asset path");
            let importer_path = asset_paths
                .get(id)
                .expect("compiled module has a generated asset path");
            let specifier = relative_asset_url(importer_path, target_path);
            replacements.insert(import_placeholder(dependency), specifier);
        }
        let source_path = graph
            .modules
            .get(id)
            .map(|module| module.path.as_path())
            .unwrap_or_else(|| Path::new("@myrid/runtime"));
        let javascript = rewrite_import_specifiers(source_path, template, &replacements)?;
        generated.insert(id.clone(), javascript);
    }

    let mut entry_assets = BTreeMap::new();
    for (name, id) in &graph.entrypoints {
        entry_assets.insert(
            name.clone(),
            asset_paths
                .get(id)
                .expect("entry point has a generated asset")
                .clone(),
        );
    }
    let primary_asset = entry_assets
        .get("app")
        .expect("project discovery always provides the app entry")
        .clone();

    let assets_dir = project.output_path.join("assets");
    fs::create_dir_all(&assets_dir).map_err(|error| MyridError::io(&assets_dir, error))?;
    for (id, javascript) in &generated {
        let path = project.output_path.join(
            asset_paths
                .get(id)
                .expect("generated module has an asset path"),
        );
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|error| MyridError::io(parent, error))?;
        }
        fs::write(&path, javascript).map_err(|error| MyridError::io(&path, error))?;
    }

    let module_entrypoints = module_entrypoints(&graph);
    let mut manifest_entrypoints = BTreeMap::new();
    for (name, id) in &graph.entrypoints {
        manifest_entrypoints.insert(
            name.clone(),
            ManifestEntry {
                module: id.clone(),
                file: asset_url(asset_paths.get(id).expect("entry point has an asset path")),
            },
        );
    }

    let mut manifest_modules = Vec::new();
    let mut duplicate_dependencies = Vec::new();
    for (id, module) in &graph.modules {
        let file = asset_paths
            .get(id)
            .expect("source module has an asset path");
        let javascript = generated.get(id).expect("source module was generated");
        let entrypoints = module_entrypoints.get(id).cloned().unwrap_or_default();
        let dependencies = module
            .dependencies
            .iter()
            .map(|edge| edge.target.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let reexports = module
            .dependencies
            .iter()
            .filter(|edge| edge.is_reexport)
            .map(|edge| edge.target.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        manifest_modules.push(ManifestModule {
            id: id.clone(),
            file: asset_url(file),
            sha256: sha256(javascript.as_bytes()),
            dependencies,
            reexports,
            shared: entrypoints.len() > 1,
            entrypoints,
        });
        duplicate_dependencies.extend(find_duplicate_dependencies(id, module));
    }
    let runtime = if has_runtime {
        let javascript = generated
            .get(RUNTIME_MODULE_ID)
            .expect("runtime source was generated");
        Some(ManifestAsset {
            file: asset_url(
                asset_paths
                    .get(RUNTIME_MODULE_ID)
                    .expect("runtime has an asset path"),
            ),
            sha256: sha256(javascript.as_bytes()),
        })
    } else {
        None
    };
    let manifest = Manifest {
        schema_version: 1,
        entrypoints: manifest_entrypoints,
        modules: manifest_modules,
        runtime,
        analysis: ManifestAnalysis {
            unused_modules: graph.unused_modules.clone(),
            duplicate_dependencies,
            circular_dependencies: circular_dependencies(&graph),
        },
    };
    let mut manifest_text = serde_json::to_string_pretty(&manifest)
        .map_err(|error| MyridError::config(&project.output_path, None, error.to_string()))?;
    manifest_text.push('\n');
    let manifest_path = project.output_path.join("manifest.json");
    fs::write(&manifest_path, manifest_text)
        .map_err(|error| MyridError::io(&manifest_path, error))?;

    let html_path = project.output_path.join("index.html");
    fs::write(&html_path, index_html(&asset_url(&primary_asset)))
        .map_err(|error| MyridError::io(&html_path, error))?;

    let entrypoints = entry_assets
        .into_iter()
        .map(|(name, path)| (name, project.output_path.join(path)))
        .collect();
    let runtime = asset_paths
        .get(RUNTIME_MODULE_ID)
        .filter(|_| has_runtime)
        .map(|path| project.output_path.join(path));
    let javascript_path = project.output_path.join(primary_asset);

    Ok(BuildReport {
        entry: project.entry_path,
        output_dir: project.output_path,
        javascript: javascript_path,
        html: html_path,
        manifest: manifest_path,
        runtime,
        entrypoints,
    })
}

fn placeholder_imports(dependencies: &[DependencyEdge]) -> BTreeMap<String, String> {
    dependencies
        .iter()
        .map(|dependency| {
            (
                dependency.specifier.clone(),
                import_placeholder(&dependency.target),
            )
        })
        .collect()
}

fn import_placeholder(target: &str) -> String {
    if target == RUNTIME_MODULE_ID {
        RUNTIME_PLACEHOLDER.to_owned()
    } else {
        format!("myrid-internal:module/{target}")
    }
}

fn module_dependencies<'a>(graph: &'a ProjectGraph, id: &str) -> Vec<&'a String> {
    graph
        .modules
        .get(id)
        .into_iter()
        .flat_map(|module| &module.dependencies)
        .map(|dependency| &dependency.target)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

fn module_asset_path(id: &str, hash: &str, graph: &ProjectGraph) -> PathBuf {
    if id == RUNTIME_MODULE_ID {
        return PathBuf::from(format!("assets/runtime.{hash}.js"));
    }
    if graph
        .entrypoints
        .get("app")
        .is_some_and(|entry| entry == id)
    {
        return PathBuf::from(format!("assets/app.{hash}.js"));
    }
    if let Some((name, _)) = graph
        .entrypoints
        .iter()
        .find(|(name, entry)| name.as_str() != "app" && entry.as_str() == id)
    {
        return PathBuf::from(format!("assets/entries/{name}.{hash}.js"));
    }
    let source = graph
        .modules
        .get(id)
        .expect("non-runtime module exists in the project graph");
    let relative = source
        .path
        .strip_prefix(&graph.root)
        .unwrap_or(&source.path);
    let mut path = PathBuf::from("assets/modules");
    path.push(relative);
    let file_name = relative.file_name().unwrap_or_default().to_string_lossy();
    path.set_file_name(format!("{file_name}.{hash}.js"));
    path
}

fn content_hashes(
    graph: &ProjectGraph,
    templates: &BTreeMap<String, String>,
) -> BTreeMap<String, String> {
    let mut ids = templates.keys().cloned().collect::<Vec<_>>();
    ids.sort();
    let mut tarjan = Tarjan::new(graph, &ids);
    for id in &ids {
        if !tarjan.indices.contains_key(id) {
            tarjan.visit(id);
        }
    }
    let components = tarjan.components;
    let mut component_of = BTreeMap::new();
    for (index, component) in components.iter().enumerate() {
        for id in component {
            component_of.insert(id.clone(), index);
        }
    }
    let component_dependencies = components
        .iter()
        .enumerate()
        .map(|(index, component)| {
            let mut dependencies = BTreeSet::new();
            for id in component {
                for dependency in module_dependencies(graph, id) {
                    if let Some(dependency_component) = component_of.get(dependency)
                        && *dependency_component != index
                    {
                        dependencies.insert(*dependency_component);
                    }
                }
            }
            dependencies.into_iter().collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let component_names = components
        .iter()
        .map(|component| component.first().cloned().unwrap_or_default())
        .collect::<Vec<_>>();
    let mut component_hashes = vec![None; components.len()];
    for index in 0..components.len() {
        let _ = component_hash(
            index,
            &components,
            &component_dependencies,
            &component_names,
            templates,
            &mut component_hashes,
        );
    }

    let mut hashes = BTreeMap::new();
    for (id, component_index) in component_of {
        let mut digest = Sha256::new();
        digest.update(
            component_hashes[component_index]
                .as_deref()
                .unwrap_or_default(),
        );
        digest.update([0]);
        digest.update(id.as_bytes());
        digest.update([0]);
        digest.update(templates.get(&id).map(String::as_bytes).unwrap_or_default());
        hashes.insert(id, format!("{:x}", digest.finalize()));
    }
    hashes
}

fn component_hash(
    index: usize,
    components: &[Vec<String>],
    dependencies: &[Vec<usize>],
    names: &[String],
    templates: &BTreeMap<String, String>,
    computed: &mut [Option<String>],
) -> String {
    if let Some(hash) = &computed[index] {
        return hash.clone();
    }
    let mut digest = Sha256::new();
    for id in &components[index] {
        digest.update((id.len() as u64).to_le_bytes());
        digest.update(id.as_bytes());
        if let Some(template) = templates.get(id) {
            digest.update((template.len() as u64).to_le_bytes());
            digest.update(template.as_bytes());
        }
    }
    for dependency in &dependencies[index] {
        let dependency_hash = component_hash(
            *dependency,
            components,
            dependencies,
            names,
            templates,
            computed,
        );
        digest.update(names[*dependency].as_bytes());
        digest.update(dependency_hash.as_bytes());
    }
    let hash = format!("{:x}", digest.finalize());
    computed[index] = Some(hash.clone());
    hash
}

struct Tarjan<'a> {
    graph: &'a ProjectGraph,
    ids: BTreeSet<String>,
    next_index: usize,
    indices: BTreeMap<String, usize>,
    lowlinks: BTreeMap<String, usize>,
    stack: Vec<String>,
    on_stack: BTreeSet<String>,
    components: Vec<Vec<String>>,
}

impl<'a> Tarjan<'a> {
    fn new(graph: &'a ProjectGraph, ids: &[String]) -> Self {
        Self {
            graph,
            ids: ids.iter().cloned().collect(),
            next_index: 0,
            indices: BTreeMap::new(),
            lowlinks: BTreeMap::new(),
            stack: Vec::new(),
            on_stack: BTreeSet::new(),
            components: Vec::new(),
        }
    }

    fn visit(&mut self, id: &str) {
        let index = self.next_index;
        self.next_index += 1;
        self.indices.insert(id.to_owned(), index);
        self.lowlinks.insert(id.to_owned(), index);
        self.stack.push(id.to_owned());
        self.on_stack.insert(id.to_owned());

        let dependencies = module_dependencies(self.graph, id)
            .into_iter()
            .filter(|dependency| self.ids.contains(*dependency))
            .cloned()
            .collect::<Vec<_>>();
        for dependency in dependencies {
            if !self.indices.contains_key(&dependency) {
                self.visit(&dependency);
                let dependency_low = self.lowlinks[&dependency];
                let current_low = self.lowlinks[id];
                self.lowlinks
                    .insert(id.to_owned(), current_low.min(dependency_low));
            } else if self.on_stack.contains(&dependency) {
                let dependency_index = self.indices[&dependency];
                let current_low = self.lowlinks[id];
                self.lowlinks
                    .insert(id.to_owned(), current_low.min(dependency_index));
            }
        }

        if self.lowlinks[id] == self.indices[id] {
            let mut component = Vec::new();
            while let Some(member) = self.stack.pop() {
                self.on_stack.remove(&member);
                component.push(member.clone());
                if member == id {
                    break;
                }
            }
            component.sort();
            self.components.push(component);
        }
    }
}

fn module_entrypoints(graph: &ProjectGraph) -> BTreeMap<String, Vec<String>> {
    let mut result = BTreeMap::new();
    for (entry_name, entry_id) in &graph.entrypoints {
        let mut pending = vec![entry_id.clone()];
        let mut visited = BTreeSet::new();
        while let Some(id) = pending.pop() {
            if !visited.insert(id.clone()) {
                continue;
            }
            if id != RUNTIME_MODULE_ID {
                result
                    .entry(id.clone())
                    .or_insert_with(Vec::new)
                    .push(entry_name.clone());
            }
            pending.extend(module_dependencies(graph, &id).into_iter().cloned());
        }
    }
    for entries in result.values_mut() {
        entries.sort();
        entries.dedup();
    }
    result
}

fn find_duplicate_dependencies(id: &str, module: &SourceModule) -> Vec<ManifestDuplicate> {
    let mut counts = BTreeMap::<String, usize>::new();
    for edge in &module.dependencies {
        if !edge.is_compiler_generated {
            *counts.entry(edge.target.clone()).or_default() += 1;
        }
    }
    counts
        .into_iter()
        .filter(|(_, references)| *references > 1)
        .map(|(dependency, references)| ManifestDuplicate {
            module: id.to_owned(),
            dependency,
            references,
        })
        .collect()
}

fn circular_dependencies(graph: &ProjectGraph) -> Vec<Vec<String>> {
    let mut ids = graph.modules.keys().cloned().collect::<Vec<_>>();
    if graph
        .modules
        .values()
        .flat_map(|module| &module.dependencies)
        .any(|dependency| dependency.target == RUNTIME_MODULE_ID)
    {
        ids.push(RUNTIME_MODULE_ID.to_owned());
    }
    let mut tarjan = Tarjan::new(graph, &ids);
    for id in &ids {
        if !tarjan.indices.contains_key(id) {
            tarjan.visit(id);
        }
    }
    let mut cycles = tarjan
        .components
        .into_iter()
        .filter(|component| {
            component.len() > 1
                || component
                    .first()
                    .is_some_and(|id| module_dependencies(graph, id).contains(&id))
        })
        .collect::<Vec<_>>();
    cycles.sort_by(|left, right| left.first().cmp(&right.first()));
    cycles
}

fn relative_asset_url(from: &Path, to: &Path) -> String {
    let from = from
        .parent()
        .into_iter()
        .flat_map(Path::components)
        .filter_map(component_to_string)
        .collect::<Vec<_>>();
    let to = to
        .components()
        .filter_map(component_to_string)
        .collect::<Vec<_>>();
    let common = from
        .iter()
        .zip(&to)
        .take_while(|(left, right)| left == right)
        .count();
    let mut parts = vec!["..".to_owned(); from.len() - common];
    parts.extend(to[common..].iter().map(|part| encode_url_component(part)));
    let result = parts.join("/");
    if result.starts_with("../") {
        result
    } else {
        format!("./{result}")
    }
}

fn asset_url(path: &Path) -> String {
    path.components()
        .filter_map(component_to_string)
        .map(|part| encode_url_component(&part))
        .collect::<Vec<_>>()
        .join("/")
}

fn component_to_string(component: Component<'_>) -> Option<String> {
    match component {
        Component::Normal(part) => Some(part.to_string_lossy().into_owned()),
        Component::CurDir => Some(".".to_owned()),
        Component::ParentDir => Some("..".to_owned()),
        Component::RootDir | Component::Prefix(_) => None,
    }
}

fn encode_url_component(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.as_bytes() {
        if byte.is_ascii_alphanumeric() || matches!(*byte, b'-' | b'_' | b'.' | b'~') {
            encoded.push(char::from(*byte));
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn index_html(entry_asset: &str) -> String {
    format!(
        "<!doctype html>\n\
         <html lang=\"en\">\n\
         <head>\n\
         \u{20}<meta charset=\"utf-8\">\n\
         \u{20}<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         \u{20}<title>Myrid</title>\n\
         </head>\n\
         <body>\n\
         \u{20}<div id=\"app\"></div>\n\
         \u{20}<script type=\"module\" src=\"./{entry_asset}\"></script>\n\
         </body>\n\
         </html>\n"
    )
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        path::PathBuf,
        sync::atomic::{AtomicU64, Ordering},
    };

    use serde_json::Value;

    use super::build_project;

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
        assert_eq!(manifest["schema_version"], 1);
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
        let shared = manifest["modules"]
            .as_array()
            .expect("modules array")
            .iter()
            .find(|module| module["id"] == "src/shared.ts")
            .expect("shared module exists");
        assert_eq!(shared["shared"], true);
        assert_eq!(shared["entrypoints"], serde_json::json!(["admin", "app"]));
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
            "src/main.tsx",
            "import { value } from './value'; function App() { return <main>{value}</main>; }",
        );
        project.write("src/value.ts", "export const value = 'stable';");

        let first = build_project(&project.0).expect("first build");
        let first_manifest = fs::read_to_string(&first.manifest).expect("first manifest");
        let first_javascript = fs::read_to_string(&first.javascript).expect("first app module");
        let second = build_project(&project.0).expect("second build");
        assert_eq!(first.javascript, second.javascript);
        assert_eq!(
            first_manifest,
            fs::read_to_string(second.manifest).expect("second manifest")
        );
        assert_eq!(
            first_javascript,
            fs::read_to_string(second.javascript).expect("second app module")
        );
    }

    #[test]
    fn browser_modules_have_no_node_runtime_references() {
        let project = TestDirectory::new();
        project.write(
            "src/main.tsx",
            "import { signal } from '@myrid/runtime'; import { value } from './value'; function App() { const count = signal(value); return <main>{count.get()}</main>; }",
        );
        project.write("src/value.ts", "export const value = 1;");
        let report = build_project(&project.0).expect("build browser modules");
        for path in report.entrypoints.values() {
            let javascript = fs::read_to_string(path).expect("read entry module");
            for forbidden in ["require(", "process.", "Buffer", "node:"] {
                assert!(!javascript.contains(forbidden));
            }
        }
        let runtime = fs::read_to_string(report.runtime.expect("runtime emitted"))
            .expect("read runtime module");
        for forbidden in ["require(", "process.", "Buffer", "node:"] {
            assert!(!runtime.contains(forbidden));
        }
    }
}
