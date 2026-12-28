use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Component, Path, PathBuf},
};

use crate::{
    MyridError,
    config::{discover_output_location, discover_project},
    css,
    graph::{
        DependencyEdge, DependencyKind, ProjectGraph, ROUTER_MODULE_ID, RUNTIME_MODULE_ID,
        SourceModule, build_graph,
    },
    hash::{hex_encode, sha256},
    module::{
        compile_typescript_module, rewrite_dynamic_imports_with_styles, rewrite_import_specifiers,
    },
    shake::shake_project_graph,
    tsx::compile_tsx_with_imports,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub(crate) const RUNTIME_PLACEHOLDER: &str = "myrid-internal:runtime";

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

/// Summary of compiler validations performed without writing build output.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckReport {
    /// Absolute path to the primary TSX entry point.
    pub entry: PathBuf,
    /// Reachable source modules validated by the compiler.
    pub modules: usize,
    /// Reachable stylesheet sources validated by the CSS pipeline.
    pub stylesheets: usize,
}

/// Existing static output metadata for the non-rebuilding preview server.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OutputInfo {
    /// Absolute path to the configured project root.
    pub project_root: PathBuf,
    /// Absolute path to the configured output directory.
    pub directory: PathBuf,
    /// Normalized public asset base recorded in the output manifest.
    pub base: String,
}

#[derive(Deserialize)]
struct ManifestHeader {
    schema_version: u32,
    base: String,
}

#[derive(Serialize)]
struct Manifest {
    schema_version: u32,
    base: String,
    delivery: String,
    entrypoints: BTreeMap<String, ManifestEntry>,
    modules: Vec<ManifestModule>,
    stylesheets: Vec<ManifestStylesheet>,
    runtime: Option<ManifestAsset>,
    analysis: ManifestAnalysis,
}

#[derive(Serialize)]
struct ManifestEntry {
    module: String,
    file: String,
    stylesheets: Vec<String>,
}

#[derive(Serialize)]
struct ManifestModule {
    id: String,
    file: String,
    sha256: String,
    dependencies: Vec<String>,
    dynamic_dependencies: Vec<String>,
    stylesheets: Vec<String>,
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
struct ManifestStylesheet {
    id: String,
    file: String,
    sha256: String,
    is_module: bool,
    imports: Vec<String>,
    assets: Vec<ManifestCssAsset>,
    module: Option<String>,
    entrypoints: Vec<String>,
}

#[derive(Serialize)]
struct ManifestCssAsset {
    source: String,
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
    compile_project(project_dir.as_ref(), true, true).map(|compiled| compiled.report)
}

/// Validate the configured compiler graph and CSS without creating or changing output files.
pub fn check_project(project_dir: impl AsRef<Path>) -> Result<CheckReport, MyridError> {
    let compiled = compile_project(project_dir.as_ref(), false, false)?;
    Ok(CheckReport {
        entry: compiled.report.entry,
        modules: compiled.modules,
        stylesheets: compiled.stylesheets,
    })
}

/// Compile modules through the same lowering, lazy-style and preload passes as `build`, without
/// writing files. Project analysis consumes this view so compiler-generated imports are visible.
pub(crate) fn compile_emitted_modules(project_dir: &Path) -> Result<EmittedModules, MyridError> {
    Ok(compile_project(project_dir, false, false)?.emitted)
}

#[derive(Clone, Debug, Default)]
pub(crate) struct EmittedModules {
    pub(crate) javascript: BTreeMap<String, String>,
    /// Final import specifier to project module ID, including compiler-injected imports.
    pub(crate) import_targets: BTreeMap<String, BTreeMap<String, String>>,
}

struct CompiledProject {
    report: BuildReport,
    modules: usize,
    stylesheets: usize,
    emitted: EmittedModules,
}

/// Locate a built project output and read its public base without compiling source files.
pub fn output_info(project_dir: impl AsRef<Path>) -> Result<OutputInfo, MyridError> {
    let location = discover_output_location(project_dir.as_ref())?;
    let manifest_path = location.output_path.join("manifest.json");
    let manifest_text = fs::read_to_string(&manifest_path)
        .map_err(|error| MyridError::io(&manifest_path, error))?;
    let manifest: ManifestHeader = serde_json::from_str(&manifest_text).map_err(|error| {
        MyridError::config(
            &manifest_path,
            None,
            format!("cannot read built manifest: {error}"),
        )
    })?;
    if manifest.schema_version != 4 {
        return Err(MyridError::config(
            &manifest_path,
            None,
            format!(
                "preview requires manifest schema version 4; found {}",
                manifest.schema_version
            ),
        ));
    }
    if !valid_manifest_base(&manifest.base) {
        return Err(MyridError::config(
            &manifest_path,
            None,
            "built manifest contains an invalid public asset base",
        ));
    }
    Ok(OutputInfo {
        project_root: location.root_path,
        directory: location.output_path,
        base: manifest.base,
    })
}

fn valid_manifest_base(base: &str) -> bool {
    base == "/"
        || (base.starts_with('/')
            && base.ends_with('/')
            && !base.starts_with("//")
            && !base.contains(['\\', '?', '#', '"', '<', '>'])
            && valid_percent_escapes(base)
            && !base.chars().any(char::is_control)
            && !base
                .split('/')
                .any(|segment| segment == "." || segment == ".."))
}

fn valid_percent_escapes(value: &str) -> bool {
    let bytes = value.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            if index + 2 >= bytes.len()
                || !bytes[index + 1].is_ascii_hexdigit()
                || !bytes[index + 2].is_ascii_hexdigit()
            {
                return false;
            }
            index += 3;
        } else {
            index += 1;
        }
    }
    true
}

fn compile_project(
    project_dir: &Path,
    emit_files: bool,
    shake: bool,
) -> Result<CompiledProject, MyridError> {
    let project = discover_project(project_dir)?;
    let mut graph = build_graph(&project)?;
    let mut css_build = css::compile_project(&graph.root, &graph.stylesheets, project.mode)?;
    let mut templates = BTreeMap::new();
    for (id, module) in &graph.modules {
        let javascript = if module.is_css_module {
            css_build
                .stylesheets
                .get(id)
                .and_then(|stylesheet| stylesheet.mapping_module.clone())
                .expect("CSS Module source produces a mapping module")
        } else if module.is_first_party_module {
            let resolved = placeholder_imports(&module.dependencies);
            rewrite_import_specifiers(&module.path, &module.source, &resolved)?
        } else {
            let resolved = placeholder_imports(&module.dependencies);
            let is_app_tsx = graph.entrypoints.get("app") == Some(id)
                && module
                    .path
                    .extension()
                    .is_some_and(|extension| extension == "tsx");
            if is_app_tsx || module.has_jsx {
                compile_tsx_with_imports(&module.path, &module.source, &resolved, is_app_tsx)?
                    .javascript
            } else {
                compile_typescript_module(&module.path, &module.source, &resolved)?
            }
        };
        templates.insert(id.clone(), javascript);
    }
    rewrite_lazy_styles(&graph, &css_build, &project.base, &mut templates)?;
    let placeholder_asset_paths = templates
        .keys()
        .map(|id| (id.clone(), module_asset_path(id, "preload", &graph)))
        .collect::<BTreeMap<_, _>>();
    let mut preload_template = None;
    if let Some(app_id) = graph.entrypoints.get("app") {
        let (lazy_modules, lazy_stylesheets) = lazy_preload_assets(
            &graph,
            app_id,
            &css_build,
            &placeholder_asset_paths,
            &project.base,
        );
        if !lazy_modules.is_empty() || !lazy_stylesheets.is_empty() {
            let mode = delivery_mode_name(project.delivery);
            let placeholder_call = render_preload_call(&lazy_modules, &lazy_stylesheets, mode);
            templates
                .get_mut(app_id)
                .expect("app module template exists")
                .push_str(&placeholder_call);
            preload_template = Some((app_id.clone(), mode.to_owned()));
        }
    }

    if shake {
        shake_project_graph(&mut graph, &mut templates, &mut css_build)?;
        if let Some((app_id, mode)) = &preload_template {
            let placeholder_asset_paths = templates
                .keys()
                .map(|id| (id.clone(), module_asset_path(id, "preload", &graph)))
                .collect::<BTreeMap<_, _>>();
            let (lazy_modules, lazy_stylesheets) = lazy_preload_assets(
                &graph,
                app_id,
                &css_build,
                &placeholder_asset_paths,
                &project.base,
            );
            let statement = render_preload_statement(&lazy_modules, &lazy_stylesheets, mode);
            let app_template = templates
                .get_mut(app_id)
                .expect("app module template exists after shaking");
            if !replace_preload_invocation(app_template, &statement) {
                return Err(MyridError::config(
                    graph
                        .modules
                        .get(app_id)
                        .map(|module| module.path.as_path())
                        .unwrap_or_else(|| Path::new(app_id)),
                    None,
                    "could not update compiler-injected lazy preload call after tree shaking",
                ));
            }
        }
    }

    let hashes = content_hashes(&graph, &templates);
    let mut asset_paths = BTreeMap::new();
    for id in templates.keys() {
        let hash = hashes.get(id).expect("every module has a content hash");
        asset_paths.insert(id.clone(), module_asset_path(id, hash, &graph));
    }

    if let Some((app_id, mode)) = preload_template {
        let (lazy_modules, lazy_stylesheets) =
            lazy_preload_assets(&graph, &app_id, &css_build, &asset_paths, &project.base);
        let preload_statement = render_preload_statement(&lazy_modules, &lazy_stylesheets, &mode);
        let app_template = templates
            .get_mut(&app_id)
            .expect("app module template exists");
        if !replace_preload_invocation(app_template, &preload_statement) {
            return Err(MyridError::config(
                graph
                    .modules
                    .get(&app_id)
                    .map(|module| module.path.as_path())
                    .unwrap_or_else(|| Path::new(&app_id)),
                None,
                "could not update compiler-injected lazy preload call with hashed asset paths",
            ));
        }
    }

    let has_runtime = templates.contains_key(RUNTIME_MODULE_ID);

    let mut generated = BTreeMap::new();
    let mut import_targets = BTreeMap::new();
    for (id, template) in &templates {
        let mut replacements = BTreeMap::new();
        let mut targets = BTreeMap::new();
        for dependency in module_dependencies(&graph, id) {
            let target_path = asset_paths
                .get(dependency)
                .expect("module dependency has a generated asset path");
            let importer_path = asset_paths
                .get(id)
                .expect("compiled module has a generated asset path");
            let specifier = relative_asset_url(importer_path, target_path);
            replacements.insert(import_placeholder(dependency), specifier);
            targets.insert(
                relative_asset_url(importer_path, target_path),
                dependency.clone(),
            );
        }
        let source_path = graph
            .modules
            .get(id)
            .map(|module| module.path.as_path())
            .unwrap_or_else(|| Path::new("@myrid/runtime"));
        let javascript = rewrite_import_specifiers(source_path, template, &replacements)?;
        generated.insert(id.clone(), javascript);
        import_targets.insert(id.clone(), targets);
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

    if emit_files {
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
        for (relative, bytes) in &css_build.files {
            let path = project.output_path.join(relative);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).map_err(|error| MyridError::io(parent, error))?;
            }
            fs::write(&path, bytes).map_err(|error| MyridError::io(&path, error))?;
        }
    }

    let module_entrypoints = module_entrypoints(&graph);
    let entrypoint_stylesheets = graph
        .entrypoints
        .iter()
        .map(|(name, id)| (name.clone(), collect_entrypoint_stylesheets(&graph, id)))
        .collect::<BTreeMap<_, _>>();
    let mut manifest_entrypoints = BTreeMap::new();
    for (name, id) in &graph.entrypoints {
        manifest_entrypoints.insert(
            name.clone(),
            ManifestEntry {
                module: id.clone(),
                file: asset_url(
                    asset_paths.get(id).expect("entry point has an asset path"),
                    &project.base,
                ),
                stylesheets: entrypoint_stylesheets[name]
                    .iter()
                    .map(|style_id| asset_url(&css_build.stylesheets[style_id].file, &project.base))
                    .collect(),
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
            .filter(|edge| edge.kind != DependencyKind::GlobalStylesheet && !edge.dynamic)
            .map(|edge| edge.target.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let dynamic_dependencies = module
            .dependencies
            .iter()
            .filter(|edge| edge.dynamic)
            .map(|edge| edge.target.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let stylesheets = module_stylesheets(module);
        let reexports = module
            .dependencies
            .iter()
            .filter(|edge| edge.kind == DependencyKind::Module && edge.is_reexport)
            .map(|edge| edge.target.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        manifest_modules.push(ManifestModule {
            id: id.clone(),
            file: asset_url(file, &project.base),
            sha256: sha256(javascript.as_bytes()),
            dependencies,
            dynamic_dependencies,
            stylesheets,
            reexports,
            shared: entrypoints.len() > 1,
            entrypoints,
        });
        duplicate_dependencies.extend(find_duplicate_dependencies(id, module));
    }
    let mut stylesheet_entrypoints = BTreeMap::<String, Vec<String>>::new();
    for (entry_name, roots) in &entrypoint_stylesheets {
        let mut pending = roots.clone();
        let mut visited = BTreeSet::new();
        while let Some(id) = pending.pop() {
            if !visited.insert(id.clone()) {
                continue;
            }
            stylesheet_entrypoints
                .entry(id.clone())
                .or_default()
                .push(entry_name.clone());
            if let Some(stylesheet) = css_build.stylesheets.get(&id) {
                pending.extend(stylesheet.imports.iter().cloned());
            }
        }
    }
    let manifest_stylesheets = css_build
        .stylesheets
        .iter()
        .map(|(id, stylesheet)| ManifestStylesheet {
            id: id.clone(),
            file: asset_url(&stylesheet.file, &project.base),
            sha256: stylesheet.sha256.clone(),
            is_module: stylesheet.is_module,
            imports: stylesheet.imports.clone(),
            assets: stylesheet
                .assets
                .iter()
                .map(|asset| ManifestCssAsset {
                    source: asset.source.clone(),
                    file: asset_url(&asset.file, &project.base),
                    sha256: asset.sha256.clone(),
                })
                .collect(),
            module: stylesheet.is_module.then(|| id.clone()),
            entrypoints: stylesheet_entrypoints.remove(id).unwrap_or_default(),
        })
        .collect();
    let runtime = if has_runtime {
        let javascript = generated
            .get(RUNTIME_MODULE_ID)
            .expect("runtime source was generated");
        Some(ManifestAsset {
            file: asset_url(
                asset_paths
                    .get(RUNTIME_MODULE_ID)
                    .expect("runtime has an asset path"),
                &project.base,
            ),
            sha256: sha256(javascript.as_bytes()),
        })
    } else {
        None
    };
    let manifest = Manifest {
        schema_version: 4,
        base: project.base.clone(),
        delivery: match project.delivery {
            crate::config::DeliveryMode::Adaptive => "adaptive",
            crate::config::DeliveryMode::Eager => "eager",
            crate::config::DeliveryMode::Progressive => "progressive",
        }
        .to_owned(),
        entrypoints: manifest_entrypoints,
        modules: manifest_modules,
        stylesheets: manifest_stylesheets,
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
    let html_path = project.output_path.join("index.html");
    let primary_stylesheets = entrypoint_stylesheets
        .get("app")
        .into_iter()
        .flatten()
        .map(|id| asset_url(&css_build.stylesheets[id].file, &project.base))
        .collect::<Vec<_>>();
    if emit_files {
        fs::write(&manifest_path, manifest_text)
            .map_err(|error| MyridError::io(&manifest_path, error))?;
        fs::write(
            &html_path,
            index_html(
                &asset_url(&primary_asset, &project.base),
                &primary_stylesheets,
            ),
        )
        .map_err(|error| MyridError::io(&html_path, error))?;
    }

    let entrypoints = entry_assets
        .into_iter()
        .map(|(name, path)| (name, project.output_path.join(path)))
        .collect();
    let runtime = asset_paths
        .get(RUNTIME_MODULE_ID)
        .filter(|_| has_runtime)
        .map(|path| project.output_path.join(path));
    let javascript_path = project.output_path.join(primary_asset);

    Ok(CompiledProject {
        report: BuildReport {
            entry: project.entry_path,
            output_dir: project.output_path,
            javascript: javascript_path,
            html: html_path,
            manifest: manifest_path,
            runtime,
            entrypoints,
        },
        modules: graph.modules.len(),
        stylesheets: css_build.stylesheets.len(),
        emitted: EmittedModules {
            javascript: generated,
            import_targets,
        },
    })
}

fn delivery_mode_name(mode: crate::config::DeliveryMode) -> &'static str {
    match mode {
        crate::config::DeliveryMode::Adaptive => "adaptive",
        crate::config::DeliveryMode::Eager => "eager",
        crate::config::DeliveryMode::Progressive => "progressive",
    }
}

fn render_preload_call(lazy_modules: &[String], lazy_stylesheets: &[String], mode: &str) -> String {
    format!(
        "\nimport {{ scheduleModulePreloads as __myridScheduleModulePreloads }} from \"{RUNTIME_PLACEHOLDER}\";\n{}\n",
        render_preload_statement(lazy_modules, lazy_stylesheets, mode),
    )
}

fn render_preload_statement(
    lazy_modules: &[String],
    lazy_stylesheets: &[String],
    mode: &str,
) -> String {
    format!(
        "__myridScheduleModulePreloads({},{},\"{mode}\");",
        serde_json::to_string(lazy_modules).expect("serialize lazy module URLs"),
        serde_json::to_string(lazy_stylesheets).expect("serialize lazy stylesheet URLs"),
    )
}

fn replace_preload_invocation(source: &mut String, statement: &str) -> bool {
    const INVOCATION: &str = "__myridScheduleModulePreloads(";
    let Some(start) = source.rfind(INVOCATION) else {
        return false;
    };
    let open = start + INVOCATION.len() - 1;
    let mut depth = 0_usize;
    let mut quoted = false;
    let mut escaped = false;
    let mut end = None;
    for (offset, character) in source[open..].char_indices() {
        let index = open + offset;
        if quoted {
            if escaped {
                escaped = false;
            } else if character == '\\' {
                escaped = true;
            } else if character == '"' {
                quoted = false;
            }
            continue;
        }
        if character == '"' {
            quoted = true;
        } else if character == '(' {
            depth += 1;
        } else if character == ')' {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                end = Some(index + character.len_utf8());
                break;
            }
        }
    }
    let Some(mut end) = end else {
        return false;
    };
    if source[end..].starts_with(';') {
        end += 1;
    }
    source.replace_range(start..end, statement);
    true
}

fn placeholder_imports(dependencies: &[DependencyEdge]) -> BTreeMap<String, String> {
    dependencies
        .iter()
        .filter(|dependency| dependency.kind != DependencyKind::GlobalStylesheet)
        .map(|dependency| {
            (
                dependency.specifier.clone(),
                import_placeholder(&dependency.target),
            )
        })
        .collect()
}

pub(crate) fn import_placeholder(target: &str) -> String {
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
        .filter(|dependency| dependency.kind != DependencyKind::GlobalStylesheet)
        .map(|dependency| &dependency.target)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

fn static_module_dependencies<'a>(graph: &'a ProjectGraph, id: &str) -> Vec<&'a String> {
    graph
        .modules
        .get(id)
        .into_iter()
        .flat_map(|module| &module.dependencies)
        .filter(|dependency| dependency.kind == DependencyKind::Module && !dependency.dynamic)
        .map(|dependency| &dependency.target)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

fn module_stylesheets(module: &SourceModule) -> Vec<String> {
    let mut seen = BTreeSet::new();
    module
        .dependencies
        .iter()
        .filter(|edge| {
            !edge.dynamic
                && matches!(
                    edge.kind,
                    DependencyKind::GlobalStylesheet | DependencyKind::CssModule
                )
        })
        .filter(|edge| seen.insert(edge.target.clone()))
        .map(|edge| edge.target.clone())
        .collect()
}

fn rewrite_lazy_styles(
    graph: &ProjectGraph,
    css_build: &css::CssBuild,
    base: &str,
    templates: &mut BTreeMap<String, String>,
) -> Result<(), MyridError> {
    for (id, module) in &graph.modules {
        let mut styles_by_import = BTreeMap::new();
        for edge in module.dependencies.iter().filter(|edge| edge.dynamic) {
            let styles = collect_entrypoint_stylesheets(graph, &edge.target)
                .into_iter()
                .filter_map(|style_id| css_build.stylesheets.get(&style_id))
                .map(|style| format!("/{}", asset_url(&style.file, base)))
                .collect::<Vec<_>>();
            if !styles.is_empty() {
                styles_by_import.insert(import_placeholder(&edge.target), styles);
            }
        }
        if styles_by_import.is_empty() {
            continue;
        }
        let source_path = graph.modules.get(id).expect("module exists").path.as_path();
        let template = templates.get(id).expect("module template exists");
        let rewritten =
            rewrite_dynamic_imports_with_styles(source_path, template, &styles_by_import)?;
        templates.insert(id.clone(), rewritten);
    }
    Ok(())
}

fn lazy_preload_assets(
    graph: &ProjectGraph,
    app_id: &str,
    css_build: &css::CssBuild,
    asset_paths: &BTreeMap<String, PathBuf>,
    base: &str,
) -> (Vec<String>, Vec<String>) {
    let mut lazy_roots = BTreeSet::new();
    let mut static_pending = vec![app_id.to_owned()];
    let mut visited = BTreeSet::new();
    while let Some(id) = static_pending.pop() {
        if !visited.insert(id.clone()) {
            continue;
        }
        if let Some(module) = graph.modules.get(&id) {
            for edge in &module.dependencies {
                if edge.dynamic && edge.kind == DependencyKind::Module {
                    lazy_roots.insert(edge.target.clone());
                } else if !edge.dynamic && edge.kind == DependencyKind::Module {
                    static_pending.push(edge.target.clone());
                }
            }
        }
    }
    let mut modules = BTreeSet::new();
    let mut styles = BTreeSet::new();
    let mut pending = lazy_roots.into_iter().collect::<Vec<_>>();
    while let Some(id) = pending.pop() {
        if !modules.insert(id.clone()) {
            continue;
        }
        if let Some(module) = graph.modules.get(&id) {
            for edge in module.dependencies.iter().filter(|edge| !edge.dynamic) {
                match edge.kind {
                    DependencyKind::Module => pending.push(edge.target.clone()),
                    DependencyKind::GlobalStylesheet | DependencyKind::CssModule => {
                        styles.insert(edge.target.clone());
                    }
                }
            }
        }
    }
    let module_urls = modules
        .iter()
        .filter(|id| id.as_str() != RUNTIME_MODULE_ID)
        .filter_map(|id| asset_paths.get(id))
        .map(|path| format!("/{}", asset_url(path, base)))
        .collect::<Vec<_>>();
    (
        module_urls,
        styles
            .into_iter()
            .filter_map(|id| css_build.stylesheets.get(&id))
            .map(|style| format!("/{}", asset_url(&style.file, base)))
            .collect(),
    )
}

fn collect_entrypoint_stylesheets(graph: &ProjectGraph, entry_id: &str) -> Vec<String> {
    let mut stylesheets = Vec::new();
    let mut seen_stylesheets = BTreeSet::new();
    let mut visited_modules = BTreeSet::new();
    let mut pending = vec![(DependencyKind::Module, entry_id.to_owned())];
    while let Some((kind, id)) = pending.pop() {
        match kind {
            DependencyKind::Module => {
                if !visited_modules.insert(id.clone()) {
                    continue;
                }
                if let Some(module) = graph.modules.get(&id) {
                    pending.extend(
                        module
                            .dependencies
                            .iter()
                            .filter(|edge| !edge.dynamic)
                            .rev()
                            .map(|edge| (edge.kind, edge.target.clone())),
                    );
                }
            }
            DependencyKind::GlobalStylesheet | DependencyKind::CssModule => {
                if seen_stylesheets.insert(id.clone()) {
                    stylesheets.push(id);
                }
            }
        }
    }
    stylesheets
}

fn module_asset_path(id: &str, hash: &str, graph: &ProjectGraph) -> PathBuf {
    if id == RUNTIME_MODULE_ID {
        return PathBuf::from(format!("assets/runtime.{hash}.js"));
    }
    if id == ROUTER_MODULE_ID {
        return PathBuf::from(format!("assets/router.{hash}.js"));
    }
    for (package_id, name) in [
        ("@myrid/client", "client"),
        ("@myrid/realtime", "realtime"),
        ("@myrid/ui", "ui"),
    ] {
        if id == package_id {
            return PathBuf::from(format!("assets/{name}.{hash}.js"));
        }
    }
    for (package, prefix) in [
        ("@myrid/runtime/", "runtime"),
        ("@myrid/router/", "router"),
        ("@myrid/client/", "client"),
        ("@myrid/realtime/", "realtime"),
        ("@myrid/ui/", "ui"),
    ] {
        if let Some(file) = id.strip_prefix(package) {
            let module = file.strip_suffix(".js").unwrap_or(file).replace('/', "-");
            return PathBuf::from(format!("assets/{prefix}/{module}.{hash}.js"));
        }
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
        hashes.insert(id, hex_encode(&digest.finalize()));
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
    let hash = hex_encode(&digest.finalize());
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
            pending.extend(static_module_dependencies(graph, &id).into_iter().cloned());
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

fn asset_url(path: &Path, base: &str) -> String {
    format!(
        "{}{}",
        base.trim_start_matches('/'),
        path.components()
            .filter_map(component_to_string)
            .map(|part| encode_url_component(&part))
            .collect::<Vec<_>>()
            .join("/")
    )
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

fn index_html(entry_asset: &str, stylesheets: &[String]) -> String {
    let stylesheet_links = stylesheets
        .iter()
        .map(|asset| {
            format!(
                " <link rel=\"stylesheet\" href=\"{}\">\n",
                escape_html_attribute(&format!("/{asset}"))
            )
        })
        .collect::<String>();
    let entry_asset = escape_html_attribute(&format!("/{entry_asset}"));
    format!(
        "<!doctype html>\n\
         <html lang=\"en\">\n\
         <head>\n\
         \u{20}<meta charset=\"utf-8\">\n\
         \u{20}<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         \u{20}<title>Myrid</title>\n\
         {stylesheet_links}\
         </head>\n\
         <body>\n\
         \u{20}<div id=\"app\"></div>\n\
         \u{20}<script type=\"module\" src=\"{entry_asset}\"></script>\n\
         </body>\n\
         </html>\n"
    )
}

fn escape_html_attribute(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('\'', "&#39;")
}
