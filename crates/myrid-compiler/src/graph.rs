use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Component, Path, PathBuf},
};

use oxc_allocator::Allocator;
use oxc_ast::ast::{ImportOrExportKind, Statement};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use oxc_span::{SourceType, Span};

use crate::{MyridError, config::DiscoveredProject, error::source_location};

pub(crate) const RUNTIME_MODULE_ID: &str = "@myrid/runtime";
pub(crate) const ROUTER_MODULE_ID: &str = "@myrid/router";
pub(crate) const CLIENT_MODULE_ID: &str = "@myrid/client";
pub(crate) const REALTIME_MODULE_ID: &str = "@myrid/realtime";
pub(crate) const UI_MODULE_ID: &str = "@myrid/ui";
const UI_STYLESHEET_ID: &str = "@myrid/ui/styles.css";

#[derive(Clone, Debug)]
pub(crate) struct ProjectGraph {
    pub(crate) root: PathBuf,
    pub(crate) entrypoints: BTreeMap<String, String>,
    pub(crate) modules: BTreeMap<String, SourceModule>,
    pub(crate) analysis_dependencies: BTreeMap<String, Vec<String>>,
    pub(crate) stylesheets: BTreeMap<String, crate::css::StylesheetSource>,
    pub(crate) unused_modules: Vec<String>,
}

pub(crate) struct AnalysisGraph {
    pub(crate) graph: ProjectGraph,
    pub(crate) failures: Vec<GraphFailure>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct GraphFailure {
    pub(crate) module: String,
    pub(crate) path: PathBuf,
    pub(crate) message: String,
}

struct GraphIssues {
    strict: bool,
    failures: Vec<GraphFailure>,
}

impl GraphIssues {
    fn record(&mut self, module: &str, path: &Path, error: MyridError) -> Result<(), MyridError> {
        if self.strict {
            return Err(error);
        }
        self.failures.push(GraphFailure {
            module: module.to_owned(),
            path: path.to_path_buf(),
            message: error.to_string(),
        });
        Ok(())
    }
}

#[derive(Clone, Debug)]
pub(crate) struct SourceModule {
    pub(crate) path: PathBuf,
    pub(crate) source: String,
    pub(crate) dependencies: Vec<DependencyEdge>,
    pub(crate) has_jsx: bool,
    pub(crate) is_css_module: bool,
    pub(crate) is_first_party_module: bool,
}

#[derive(Clone, Debug)]
pub(crate) struct DependencyEdge {
    pub(crate) specifier: String,
    pub(crate) target: String,
    pub(crate) is_reexport: bool,
    pub(crate) is_compiler_generated: bool,
    pub(crate) kind: DependencyKind,
    pub(crate) dynamic: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum DependencyKind {
    Module,
    GlobalStylesheet,
    CssModule,
}

#[derive(Clone, Debug)]
struct ImportReference {
    specifier: String,
    span: Span,
    is_reexport: bool,
    type_only: bool,
    kind: DependencyKind,
    dynamic: bool,
}

/// Build the reachable module graph for a discovered project.
pub(crate) fn build_graph(project: &DiscoveredProject) -> Result<ProjectGraph, MyridError> {
    let (mut graph, issues) = build_graph_inner(project, true)?;
    debug_assert!(issues.failures.is_empty());
    let all_sources = scan_project_sources(&project.root_path, &project.output_path)?;
    graph.unused_modules = all_sources
        .difference(&graph.modules.keys().cloned().collect())
        .cloned()
        .collect();
    Ok(graph)
}

/// Build the reachable module graph for project analysis, collecting module-local failures.
pub(crate) fn build_analysis_graph(
    project: &DiscoveredProject,
) -> Result<AnalysisGraph, MyridError> {
    let (graph, issues) = build_graph_inner(project, false)?;
    Ok(AnalysisGraph {
        graph,
        failures: issues.failures,
    })
}

fn build_graph_inner(
    project: &DiscoveredProject,
    strict: bool,
) -> Result<(ProjectGraph, GraphIssues), MyridError> {
    let entrypoints = project
        .entrypoints
        .iter()
        .map(|(name, path)| Ok((name.clone(), module_id(&project.root_path, path)?)))
        .collect::<Result<BTreeMap<_, _>, MyridError>>()?;
    let mut graph = ProjectGraph {
        root: project.root_path.clone(),
        entrypoints,
        modules: BTreeMap::new(),
        analysis_dependencies: BTreeMap::new(),
        stylesheets: BTreeMap::new(),
        unused_modules: Vec::new(),
    };
    let mut issues = GraphIssues {
        strict,
        failures: Vec::new(),
    };

    for path in project.entrypoints.values() {
        visit_module(&mut graph, path, &mut issues)?;
    }
    let packages = [
        RUNTIME_MODULE_ID,
        ROUTER_MODULE_ID,
        CLIENT_MODULE_ID,
        REALTIME_MODULE_ID,
        UI_MODULE_ID,
    ];
    for package in packages {
        if graph.modules.values().any(|module| {
            module
                .dependencies
                .iter()
                .any(|dependency| dependency.target == package)
        }) && !graph.modules.contains_key(package)
            && let Err(error) = visit_first_party_package(&mut graph, package)
        {
            issues.record(package, Path::new(package), error)?;
        }
    }
    Ok((graph, issues))
}

fn visit_module(
    graph: &mut ProjectGraph,
    path: &Path,
    issues: &mut GraphIssues,
) -> Result<String, MyridError> {
    let id = module_id(&graph.root, path)?;
    if graph.modules.contains_key(&id) {
        return Ok(id);
    }

    let source = match fs::read_to_string(path) {
        Ok(source) => source,
        Err(error) => {
            issues.record(&id, path, MyridError::io(path, error))?;
            return Ok(id);
        }
    };
    let parsed = match parse_import_references_detailed(path, &source) {
        Ok(parsed) => parsed,
        Err(error) => {
            issues.record(&id, path, error)?;
            return Ok(id);
        }
    };
    if let Some(error) = parsed.error {
        issues.record(&id, path, error)?;
    }
    let references = parsed.references;
    let has_jsx = parsed.has_jsx;
    graph.modules.insert(
        id.clone(),
        SourceModule {
            path: path.to_path_buf(),
            source,
            dependencies: Vec::new(),
            has_jsx,
            is_css_module: false,
            is_first_party_module: false,
        },
    );

    let mut dependencies = Vec::with_capacity(references.len() + 1);
    let mut analysis_dependencies = Vec::new();
    for reference in references {
        if reference.type_only {
            if reference.specifier.ends_with(".css") {
                if reference.specifier != UI_STYLESHEET_ID
                    && let Err(error) = resolve_stylesheet_import(
                        &graph.root,
                        path,
                        &reference.specifier,
                        &reference.span,
                        graph.modules[&id].source.as_str(),
                    )
                {
                    issues.record(&id, path, error)?;
                }
            } else if !is_first_party_specifier(&reference.specifier) {
                match resolve_module_import(
                    &graph.root,
                    path,
                    &reference.specifier,
                    &reference.span,
                    graph.modules[&id].source.as_str(),
                    true,
                ) {
                    Ok(resolved) if !issues.strict => {
                        match visit_module(graph, &resolved, issues) {
                            Ok(target) => analysis_dependencies.push(target),
                            Err(error) => issues.record(&id, path, error)?,
                        }
                    }
                    Ok(_) => {}
                    Err(error) => issues.record(&id, path, error)?,
                }
            }
            continue;
        }
        let (target, kind) = match reference.kind {
            DependencyKind::Module if is_first_party_specifier(&reference.specifier) => {
                if let Err(error) = visit_first_party_package(graph, &reference.specifier) {
                    issues.record(&id, path, error)?;
                    continue;
                }
                (reference.specifier.clone(), DependencyKind::Module)
            }
            DependencyKind::Module => {
                let resolved = match resolve_module_import(
                    &graph.root,
                    path,
                    &reference.specifier,
                    &reference.span,
                    graph.modules[&id].source.as_str(),
                    reference.type_only,
                ) {
                    Ok(resolved) => resolved,
                    Err(error) => {
                        issues.record(&id, path, error)?;
                        continue;
                    }
                };
                let target = match visit_module(graph, &resolved, issues) {
                    Ok(target) => target,
                    Err(error) => {
                        issues.record(&id, path, error)?;
                        continue;
                    }
                };
                (target, DependencyKind::Module)
            }
            DependencyKind::GlobalStylesheet | DependencyKind::CssModule => {
                let source = graph.modules[&id].source.clone();
                let target = if reference.specifier == UI_STYLESHEET_ID
                    && reference.kind == DependencyKind::GlobalStylesheet
                {
                    visit_ui_stylesheet(graph)
                } else {
                    let resolved = match resolve_stylesheet_import(
                        &graph.root,
                        path,
                        &reference.specifier,
                        &reference.span,
                        &source,
                    ) {
                        Ok(resolved) => resolved,
                        Err(error) => {
                            issues.record(&id, path, error)?;
                            continue;
                        }
                    };
                    match visit_stylesheet(
                        graph,
                        &resolved,
                        reference.kind == DependencyKind::CssModule,
                    ) {
                        Ok(target) => target,
                        Err(error) => {
                            issues.record(&id, path, error)?;
                            continue;
                        }
                    }
                };
                let resolved = graph
                    .stylesheets
                    .get(&target)
                    .expect("visited stylesheet source exists")
                    .path
                    .clone();
                if reference.kind == DependencyKind::CssModule {
                    graph
                        .modules
                        .entry(target.clone())
                        .or_insert_with(|| SourceModule {
                            path: resolved,
                            source: String::new(),
                            dependencies: Vec::new(),
                            has_jsx: false,
                            is_css_module: true,
                            is_first_party_module: false,
                        });
                }
                (target, reference.kind)
            }
        };
        dependencies.push(DependencyEdge {
            specifier: reference.specifier,
            target,
            is_reexport: reference.is_reexport,
            is_compiler_generated: false,
            kind,
            dynamic: reference.dynamic,
        });
    }

    let is_app_tsx = graph.entrypoints.get("app") == Some(&id)
        && path.extension().is_some_and(|extension| extension == "tsx");
    let has_dynamic_import = dependencies.iter().any(|edge| edge.dynamic);
    if is_app_tsx || has_jsx || has_dynamic_import {
        dependencies.push(DependencyEdge {
            specifier: RUNTIME_MODULE_ID.to_owned(),
            target: RUNTIME_MODULE_ID.to_owned(),
            is_reexport: false,
            is_compiler_generated: true,
            kind: DependencyKind::Module,
            dynamic: false,
        });
    }

    graph
        .modules
        .get_mut(&id)
        .expect("the source module was inserted before following its imports")
        .dependencies = dependencies;
    if !analysis_dependencies.is_empty() {
        graph
            .analysis_dependencies
            .insert(id.clone(), analysis_dependencies);
    }
    Ok(id)
}

fn is_first_party_specifier(specifier: &str) -> bool {
    matches!(
        specifier,
        RUNTIME_MODULE_ID | ROUTER_MODULE_ID | CLIENT_MODULE_ID | REALTIME_MODULE_ID | UI_MODULE_ID
    )
}

fn visit_first_party_package(graph: &mut ProjectGraph, package_id: &str) -> Result<(), MyridError> {
    if graph.modules.contains_key(package_id) {
        return Ok(());
    }
    let package = package_id.strip_prefix("@myrid/").ok_or_else(|| {
        MyridError::config(
            Path::new(package_id),
            None,
            "invalid first-party package identifier",
        )
    })?;
    let sources = crate::first_party::first_party_sources(package).ok_or_else(|| {
        MyridError::config(
            Path::new(package_id),
            None,
            format!("the first-party package `{package_id}` is not available in this compiler"),
        )
    })?;
    let ids = sources
        .iter()
        .map(|(file, _)| (file.to_string(), package_file_id(package, file)))
        .collect::<BTreeMap<_, _>>();

    for (file, source) in &sources {
        let id = package_file_id(package, file);
        graph.modules.insert(
            id,
            SourceModule {
                path: PathBuf::from(format!("packages/myrid-{package}/src/{file}")),
                source: (*source).to_owned(),
                dependencies: Vec::new(),
                has_jsx: false,
                is_css_module: false,
                is_first_party_module: true,
            },
        );
    }

    for (file, source) in &sources {
        let id = package_file_id(package, file);
        let path = PathBuf::from(format!("packages/myrid-{package}/src/{file}"));
        let (references, _) = parse_import_references(&path, source)?;
        let mut dependencies = Vec::new();
        for reference in references {
            if reference.type_only {
                continue;
            }
            let target = if is_first_party_specifier(&reference.specifier) {
                visit_first_party_package(graph, &reference.specifier)?;
                reference.specifier.clone()
            } else if reference.specifier.starts_with("./")
                || reference.specifier.starts_with("../")
            {
                let target_file = resolve_package_file(file, &reference.specifier).ok_or_else(|| {
                    MyridError::config(
                        &path,
                        Some(source_location(source, reference.span.start as usize)),
                        format!("first-party package import `{}` leaves its package or cannot be resolved", reference.specifier),
                    )
                })?;
                ids.get(&target_file).cloned().ok_or_else(|| {
                    MyridError::config(
                        &path,
                        Some(source_location(source, reference.span.start as usize)),
                        format!("first-party package module `{target_file}` is missing"),
                    )
                })?
            } else {
                return Err(MyridError::config(
                    &path,
                    Some(source_location(source, reference.span.start as usize)),
                    format!(
                        "first-party package import `{}` is not an internal Myrid package module",
                        reference.specifier
                    ),
                ));
            };
            dependencies.push(DependencyEdge {
                specifier: reference.specifier,
                target,
                is_reexport: reference.is_reexport,
                is_compiler_generated: false,
                kind: DependencyKind::Module,
                dynamic: reference.dynamic,
            });
        }
        graph
            .modules
            .get_mut(&id)
            .expect("first-party source was inserted")
            .dependencies = dependencies;
    }
    Ok(())
}

fn package_file_id(package: &str, file: &str) -> String {
    if file == "index.js" {
        format!("@myrid/{package}")
    } else {
        format!("@myrid/{package}/{file}")
    }
}

fn resolve_package_file(importer: &str, specifier: &str) -> Option<String> {
    let mut path = PathBuf::from(importer).parent()?.join(specifier);
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::Normal(value) => normalized.push(value),
            Component::ParentDir => {
                if !normalized.pop() {
                    return None;
                }
            }
            Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    path = normalized;
    let file = path.to_string_lossy().replace('\\', "/");
    if file.ends_with(".js") {
        Some(file)
    } else {
        Some(format!("{file}.js"))
    }
}

struct ParsedImportReferences {
    references: Vec<ImportReference>,
    has_jsx: bool,
    error: Option<MyridError>,
}

fn parse_import_references(
    path: &Path,
    source: &str,
) -> Result<(Vec<ImportReference>, bool), MyridError> {
    let parsed = parse_import_references_detailed(path, source)?;
    if let Some(error) = parsed.error {
        return Err(error);
    }
    Ok((parsed.references, parsed.has_jsx))
}

fn parse_import_references_detailed(
    path: &Path,
    source: &str,
) -> Result<ParsedImportReferences, MyridError> {
    let source_type = source_type(path).ok_or_else(|| {
        MyridError::config(
            path,
            None,
            "only project-local .ts, .tsx, .js, and .mjs modules are supported",
        )
    })?;
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, source_type).parse();
    let mut error = None;
    if let Some(diagnostic) = parsed.diagnostics.first() {
        let location = diagnostic
            .labels
            .first()
            .map(|label| source_location(source, label.offset() as usize));
        set_parse_error(
            &mut error,
            MyridError::source(path, location, diagnostic.message.to_string()),
        );
    } else if parsed.fatal_error {
        set_parse_error(
            &mut error,
            MyridError::source(
                path,
                None,
                "the TypeScript parser could not recover from this input",
            ),
        );
    }

    let mut restrictions = ModuleRestrictions::default();
    restrictions.visit_program(&parsed.program);
    if let Some(span) = restrictions.unsupported_dynamic {
        set_parse_error(
            &mut error,
            source_error(
                path,
                source,
                span.start as usize,
                "dynamic imports require a literal string path and no import options",
            ),
        );
    }
    if let Some(span) = restrictions.commonjs {
        set_parse_error(
            &mut error,
            source_error(
                path,
                source,
                span.start as usize,
                "CommonJS `require` and `exports` are not supported; use browser ESM imports and exports",
            ),
        );
    }

    let mut references = Vec::new();
    for statement in &parsed.program.body {
        match statement {
            Statement::ImportDeclaration(import) => {
                if import.phase.is_some() || import.with_clause.is_some() {
                    set_parse_error(
                        &mut error,
                        source_error(
                            path,
                            source,
                            import.span.start as usize,
                            "phased and attributed imports are not supported in the static module graph",
                        ),
                    );
                    continue;
                }
                if import.import_kind == ImportOrExportKind::Value {
                    let specifier = import.source.value.display().to_string();
                    let type_only = import.specifiers.as_ref().is_some_and(|specifiers| {
                        !specifiers.is_empty() && specifiers.iter().all(|specifier| {
                            matches!(
                                specifier,
                                oxc_ast::ast::ImportDeclarationSpecifier::ImportSpecifier(specifier)
                                    if specifier.import_kind == ImportOrExportKind::Type
                            )
                        })
                    });
                    let kind = if type_only {
                        DependencyKind::Module
                    } else {
                        match classify_import(path, source, import, &specifier) {
                            Ok(kind) => kind,
                            Err(import_error) => {
                                set_parse_error(&mut error, import_error);
                                continue;
                            }
                        }
                    };
                    references.push(ImportReference {
                        specifier,
                        span: import.source.span,
                        is_reexport: false,
                        type_only,
                        kind,
                        dynamic: false,
                    });
                } else {
                    references.push(ImportReference {
                        specifier: import.source.value.display().to_string(),
                        span: import.source.span,
                        is_reexport: false,
                        type_only: true,
                        kind: DependencyKind::Module,
                        dynamic: false,
                    });
                }
            }
            Statement::ExportFromDeclaration(export)
                if export.export_kind == ImportOrExportKind::Value =>
            {
                if export.with_clause.is_some() {
                    set_parse_error(
                        &mut error,
                        source_error(
                            path,
                            source,
                            export.span.start as usize,
                            "attributed re-exports are not supported in the static module graph",
                        ),
                    );
                    continue;
                }
                references.push(ImportReference {
                    specifier: export.source.value.display().to_string(),
                    span: export.source.span,
                    is_reexport: true,
                    type_only: !export.specifiers.is_empty()
                        && export
                            .specifiers
                            .iter()
                            .all(|specifier| specifier.export_kind == ImportOrExportKind::Type),
                    kind: DependencyKind::Module,
                    dynamic: false,
                });
            }
            Statement::ExportAllDeclaration(export)
                if export.export_kind == ImportOrExportKind::Value =>
            {
                if export.with_clause.is_some() {
                    set_parse_error(
                        &mut error,
                        source_error(
                            path,
                            source,
                            export.span.start as usize,
                            "attributed re-exports are not supported in the static module graph",
                        ),
                    );
                    continue;
                }
                references.push(ImportReference {
                    specifier: export.source.value.display().to_string(),
                    span: export.source.span,
                    is_reexport: true,
                    type_only: false,
                    kind: DependencyKind::Module,
                    dynamic: false,
                });
            }
            Statement::ExportFromDeclaration(export) => {
                references.push(ImportReference {
                    specifier: export.source.value.display().to_string(),
                    span: export.source.span,
                    is_reexport: true,
                    type_only: true,
                    kind: DependencyKind::Module,
                    dynamic: false,
                });
            }
            Statement::ExportAllDeclaration(export) => {
                references.push(ImportReference {
                    specifier: export.source.value.display().to_string(),
                    span: export.source.span,
                    is_reexport: true,
                    type_only: true,
                    kind: DependencyKind::Module,
                    dynamic: false,
                });
            }
            Statement::TSImportEqualsDeclaration(declaration) => {
                set_parse_error(
                    &mut error,
                    source_error(
                        path,
                        source,
                        declaration.span.start as usize,
                        "TypeScript import-equals and CommonJS imports are not supported; use an ES module import",
                    ),
                );
            }
            Statement::TSExportAssignment(declaration) => {
                set_parse_error(
                    &mut error,
                    source_error(
                        path,
                        source,
                        declaration.span.start as usize,
                        "TypeScript CommonJS export syntax is not supported; use an ES module export",
                    ),
                );
            }
            Statement::TSNamespaceExportDeclaration(declaration) => {
                set_parse_error(
                    &mut error,
                    source_error(
                        path,
                        source,
                        declaration.span.start as usize,
                        "TypeScript CommonJS export syntax is not supported; use an ES module export",
                    ),
                );
            }
            _ => {}
        }
    }
    references.extend(restrictions.dynamic_imports);
    Ok(ParsedImportReferences {
        references,
        has_jsx: restrictions.has_jsx,
        error,
    })
}

fn set_parse_error(target: &mut Option<MyridError>, error: MyridError) {
    if target.is_none() {
        *target = Some(error);
    }
}

fn classify_import(
    path: &Path,
    source: &str,
    import: &oxc_ast::ast::ImportDeclaration<'_>,
    specifier: &str,
) -> Result<DependencyKind, MyridError> {
    if !specifier.ends_with(".css") {
        return Ok(DependencyKind::Module);
    }

    let module = specifier.ends_with(".module.css");
    let has_runtime_specifier = import.specifiers.as_ref().is_some_and(|specifiers| {
        specifiers.iter().any(|specifier| {
            !matches!(
                specifier,
                oxc_ast::ast::ImportDeclarationSpecifier::ImportSpecifier(specifier)
                    if specifier.import_kind == ImportOrExportKind::Type
            )
        })
    });

    if module {
        if !has_runtime_specifier {
            return Err(source_error(
                path,
                source,
                import.span.start as usize,
                "CSS Modules must be imported with a default import, for example `import styles from './Card.module.css'`",
            ));
        }
        let is_one_default = import.specifiers.as_ref().is_some_and(|specifiers| {
            specifiers.len() == 1
                && matches!(
                    &specifiers[0],
                    oxc_ast::ast::ImportDeclarationSpecifier::ImportDefaultSpecifier(_)
                )
        });
        if !is_one_default {
            return Err(source_error(
                path,
                source,
                import.span.start as usize,
                "CSS Modules currently support a single default import",
            ));
        }
        return Ok(DependencyKind::CssModule);
    }

    if has_runtime_specifier {
        return Err(source_error(
            path,
            source,
            import.span.start as usize,
            "global CSS files must use a side-effect import without bindings",
        ));
    }
    Ok(DependencyKind::GlobalStylesheet)
}

fn resolve_stylesheet_import(
    root: &Path,
    importer: &Path,
    specifier: &str,
    span: &Span,
    source: &str,
) -> Result<PathBuf, MyridError> {
    if !specifier.starts_with("./") && !specifier.starts_with("../") {
        return Err(source_error(
            importer,
            source,
            span.start as usize,
            format!("unsupported stylesheet specifier `{specifier}`; use a relative `.css` path"),
        ));
    }
    if !specifier.ends_with(".css") || specifier.contains(['\\', '?', '#']) {
        return Err(source_error(
            importer,
            source,
            span.start as usize,
            format!(
                "stylesheet import `{specifier}` must be a relative `.css` path without a query or fragment"
            ),
        ));
    }

    let importer_relative = importer.strip_prefix(root).map_err(|_| {
        source_error(
            importer,
            source,
            span.start as usize,
            "stylesheet importer is outside the project root",
        )
    })?;
    let mut relative = importer_relative
        .parent()
        .unwrap_or_else(|| Path::new(""))
        .to_path_buf();
    for component in Path::new(specifier).components() {
        match component {
            Component::CurDir => {}
            Component::Normal(part) => relative.push(part),
            Component::ParentDir => {
                if !relative.pop() {
                    return Err(source_error(
                        importer,
                        source,
                        span.start as usize,
                        format!("stylesheet import `{specifier}` escapes the project root"),
                    ));
                }
            }
            Component::RootDir | Component::Prefix(_) => {
                return Err(source_error(
                    importer,
                    source,
                    span.start as usize,
                    format!("stylesheet import `{specifier}` must stay inside the project root"),
                ));
            }
        }
    }

    let requested = root.join(relative);
    let canonical = requested.canonicalize().map_err(|error| {
        source_error(
            importer,
            source,
            span.start as usize,
            format!("cannot resolve stylesheet `{specifier}`: {error}"),
        )
    })?;
    if !canonical.starts_with(root) {
        return Err(source_error(
            importer,
            source,
            span.start as usize,
            format!("stylesheet import `{specifier}` resolves outside the project root"),
        ));
    }
    if !canonical.is_file() {
        return Err(source_error(
            importer,
            source,
            span.start as usize,
            format!("stylesheet `{specifier}` is not a file"),
        ));
    }
    Ok(canonical)
}

fn visit_stylesheet(
    graph: &mut ProjectGraph,
    path: &Path,
    is_module: bool,
) -> Result<String, MyridError> {
    let id = module_id(&graph.root, path)?;
    if path.extension().is_none_or(|extension| extension != "css") {
        return Err(MyridError::config(
            path,
            None,
            "stylesheet imports must resolve to .css files",
        ));
    }
    let source = fs::read_to_string(path).map_err(|error| MyridError::io(path, error))?;
    graph
        .stylesheets
        .entry(id.clone())
        .or_insert_with(|| crate::css::StylesheetSource {
            id: id.clone(),
            path: path.to_path_buf(),
            source,
            is_module,
        });
    Ok(id)
}

fn visit_ui_stylesheet(graph: &mut ProjectGraph) -> String {
    graph
        .stylesheets
        .entry(UI_STYLESHEET_ID.to_owned())
        .or_insert_with(|| crate::css::StylesheetSource {
            id: UI_STYLESHEET_ID.to_owned(),
            path: PathBuf::from("packages/myrid-ui/styles.css"),
            source: include_str!("../../../packages/myrid-ui/styles.css").to_owned(),
            is_module: false,
        });
    UI_STYLESHEET_ID.to_owned()
}

#[derive(Default)]
struct ModuleRestrictions {
    dynamic_imports: Vec<ImportReference>,
    unsupported_dynamic: Option<Span>,
    commonjs: Option<Span>,
    has_jsx: bool,
}

impl<'a> Visit<'a> for ModuleRestrictions {
    fn visit_call_expression(&mut self, expression: &oxc_ast::ast::CallExpression<'a>) {
        if is_require_expression(&expression.callee) || is_commonjs_export_mutation_call(expression)
        {
            self.commonjs.get_or_insert(expression.span);
        }
        walk::walk_call_expression(self, expression);
    }

    fn visit_assignment_expression(&mut self, expression: &oxc_ast::ast::AssignmentExpression<'a>) {
        if is_commonjs_assignment_target(&expression.left) {
            self.commonjs.get_or_insert(expression.span);
        }
        walk::walk_assignment_expression(self, expression);
    }

    fn visit_import_expression(&mut self, expression: &oxc_ast::ast::ImportExpression<'a>) {
        if expression.options.is_some() || expression.phase.is_some() {
            self.unsupported_dynamic.get_or_insert(expression.span);
        } else if let oxc_ast::ast::Expression::StringLiteral(literal) = &expression.source {
            self.dynamic_imports.push(ImportReference {
                specifier: literal.value.display().to_string(),
                span: literal.span,
                is_reexport: false,
                type_only: false,
                kind: DependencyKind::Module,
                dynamic: true,
            });
        } else {
            self.unsupported_dynamic.get_or_insert(expression.span);
        }
        walk::walk_import_expression(self, expression);
    }

    fn visit_jsx_element(&mut self, element: &oxc_ast::ast::JSXElement<'a>) {
        self.has_jsx = true;
        walk::walk_jsx_element(self, element);
    }

    fn visit_jsx_fragment(&mut self, fragment: &oxc_ast::ast::JSXFragment<'a>) {
        self.has_jsx = true;
        walk::walk_jsx_fragment(self, fragment);
    }
}

fn is_require_expression(expression: &oxc_ast::ast::Expression<'_>) -> bool {
    match expression {
        oxc_ast::ast::Expression::Identifier(identifier) => identifier.name == "require",
        oxc_ast::ast::Expression::StaticMemberExpression(member) => {
            (member.property.name == "require"
                && matches!(&member.object, oxc_ast::ast::Expression::Identifier(identifier) if identifier.name == "module"))
                || is_require_expression(&member.object)
        }
        oxc_ast::ast::Expression::ComputedMemberExpression(member) => {
            (matches!(
                (&member.object, &member.expression),
                (oxc_ast::ast::Expression::Identifier(identifier), oxc_ast::ast::Expression::StringLiteral(property))
                    if identifier.name == "module" && property.value == "require"
            )) || is_require_expression(&member.object)
        }
        _ => false,
    }
}

fn is_commonjs_export_mutation_call(expression: &oxc_ast::ast::CallExpression<'_>) -> bool {
    use oxc_ast::ast::{Argument, Expression};

    let is_export_mutator = matches!(
        &expression.callee,
        Expression::StaticMemberExpression(member)
            if matches!(&member.object, Expression::Identifier(object) if object.name == "Object")
                && (member.property.name == "assign"
                    || member.property.name == "defineProperty"
                    || member.property.name == "defineProperties")
    );
    is_export_mutator
        && matches!(
            expression.arguments.first(),
            Some(Argument::Identifier(identifier)) if identifier.name == "exports"
        )
}

fn is_commonjs_assignment_target(target: &oxc_ast::ast::AssignmentTarget<'_>) -> bool {
    use oxc_ast::ast::SimpleAssignmentTarget;

    match target.as_simple_assignment_target() {
        Some(SimpleAssignmentTarget::AssignmentTargetIdentifier(identifier)) => {
            identifier.name == "exports"
        }
        Some(SimpleAssignmentTarget::StaticMemberExpression(member)) => {
            is_commonjs_static_member(member)
        }
        Some(SimpleAssignmentTarget::ComputedMemberExpression(member)) => {
            is_commonjs_computed_member(member)
        }
        _ => false,
    }
}

fn is_commonjs_exports_base(expression: &oxc_ast::ast::Expression<'_>) -> bool {
    use oxc_ast::ast::Expression;

    match expression {
        Expression::Identifier(identifier) => identifier.name == "exports",
        Expression::StaticMemberExpression(member) => is_commonjs_static_member(member),
        Expression::ComputedMemberExpression(member) => is_commonjs_computed_member(member),
        _ => false,
    }
}

fn is_commonjs_static_member(member: &oxc_ast::ast::StaticMemberExpression<'_>) -> bool {
    let module_exports = member.property.name == "exports"
        && matches!(&member.object, oxc_ast::ast::Expression::Identifier(identifier) if identifier.name == "module");
    module_exports || is_commonjs_exports_base(&member.object)
}

fn is_commonjs_computed_member(member: &oxc_ast::ast::ComputedMemberExpression<'_>) -> bool {
    let module_exports = matches!(
        (&member.object, &member.expression),
        (oxc_ast::ast::Expression::Identifier(identifier), oxc_ast::ast::Expression::StringLiteral(literal))
            if identifier.name == "module" && literal.value == "exports"
    );
    module_exports || is_commonjs_exports_base(&member.object)
}

fn resolve_local_import(
    root: &Path,
    importer: &Path,
    specifier: &str,
    span: &Span,
    source: &str,
    type_only: bool,
) -> Result<PathBuf, MyridError> {
    if !specifier.starts_with("./") && !specifier.starts_with("../") {
        return Err(source_error(
            importer,
            source,
            span.start as usize,
            format!(
                "unsupported module specifier `{specifier}`; use a relative import, `{RUNTIME_MODULE_ID}`, `{ROUTER_MODULE_ID}`, `{CLIENT_MODULE_ID}`, `{REALTIME_MODULE_ID}`, or `{UI_MODULE_ID}`"
            ),
        ));
    }
    if specifier.contains(['\\', '?', '#']) {
        return Err(source_error(
            importer,
            source,
            span.start as usize,
            format!("module specifier `{specifier}` contains unsupported URL characters"),
        ));
    }

    let importer_relative = importer.strip_prefix(root).map_err(|_| {
        source_error(
            importer,
            source,
            span.start as usize,
            "the importing module is outside the project root",
        )
    })?;
    let mut relative_base = importer_relative
        .parent()
        .unwrap_or_else(|| Path::new(""))
        .to_path_buf();
    for component in Path::new(specifier).components() {
        match component {
            Component::CurDir => {}
            Component::Normal(part) => relative_base.push(part),
            Component::ParentDir => {
                if !relative_base.pop() {
                    return Err(source_error(
                        importer,
                        source,
                        span.start as usize,
                        format!("module import `{specifier}` escapes the project root"),
                    ));
                }
            }
            Component::RootDir | Component::Prefix(_) => {
                return Err(source_error(
                    importer,
                    source,
                    span.start as usize,
                    format!("module import `{specifier}` must stay inside the project root"),
                ));
            }
        }
    }

    let directory_only = specifier.ends_with('/');
    let candidates = import_candidates(root, &relative_base, type_only, directory_only)
        .map_err(|message| source_error(importer, source, span.start as usize, message))?;
    for candidate in candidates {
        if !candidate.is_file() {
            continue;
        }
        let canonical = candidate
            .canonicalize()
            .map_err(|error| MyridError::io(&candidate, error))?;
        if !canonical.starts_with(root) {
            return Err(source_error(
                importer,
                source,
                span.start as usize,
                format!("module import `{specifier}` resolves outside the project root"),
            ));
        }
        return Ok(canonical);
    }

    Err(source_error(
        importer,
        source,
        span.start as usize,
        format!(
            "cannot resolve module `{specifier}`; supported candidates are .ts, .tsx, index.ts, and index.tsx"
        ),
    ))
}

fn resolve_module_import(
    root: &Path,
    importer: &Path,
    specifier: &str,
    span: &Span,
    source: &str,
    type_only: bool,
) -> Result<PathBuf, MyridError> {
    if specifier.starts_with("./") || specifier.starts_with("../") {
        resolve_local_import(root, importer, specifier, span, source, type_only)
    } else {
        super::npm::resolve_package_import(root, importer, specifier, span, source, type_only)
    }
}

fn import_candidates(
    root: &Path,
    base: &Path,
    type_only: bool,
    directory_only: bool,
) -> Result<Vec<PathBuf>, String> {
    if directory_only {
        let mut candidates = vec![
            root.join(base.join("index.ts")),
            root.join(base.join("index.tsx")),
        ];
        if type_only {
            candidates.push(root.join(base.join("index.d.ts")));
        }
        return Ok(candidates);
    }
    if base.to_string_lossy().ends_with(".d.ts") && !type_only {
        return Err("declaration files may only be referenced by type-only imports".to_owned());
    }
    let extension = base.extension().and_then(|extension| extension.to_str());
    let candidates = match extension {
        Some("ts" | "tsx") => vec![root.join(base)],
        Some("js") => vec![
            root.join(base.with_extension("ts")),
            root.join(base.with_extension("tsx")),
            root.join(base),
        ],
        Some("mjs") => vec![root.join(base)],
        Some("jsx") => vec![root.join(base.with_extension("tsx"))],
        Some(extension) => {
            return Err(format!(
                "unsupported module extension `.{extension}`; only TypeScript source modules are supported"
            ));
        }
        None => {
            let mut candidates = vec![
                root.join(base.with_extension("ts")),
                root.join(base.with_extension("tsx")),
                root.join(base.with_extension("mjs")),
                root.join(base.with_extension("js")),
                root.join(base.join("index.ts")),
                root.join(base.join("index.tsx")),
                root.join(base.join("index.mjs")),
                root.join(base.join("index.js")),
            ];
            if type_only {
                candidates.insert(2, root.join(base.with_extension("d.ts")));
                candidates.push(root.join(base.join("index.d.ts")));
            }
            candidates
        }
    };
    Ok(candidates)
}

fn source_type(path: &Path) -> Option<SourceType> {
    match path.extension().and_then(|extension| extension.to_str()) {
        Some("ts") => Some(SourceType::ts()),
        Some("tsx") => Some(SourceType::tsx()),
        Some("js" | "mjs") => Some(SourceType::mjs()),
        _ => None,
    }
}

fn module_id(root: &Path, path: &Path) -> Result<String, MyridError> {
    let relative = path.strip_prefix(root).map_err(|_| {
        MyridError::config(
            path,
            None,
            "source module must resolve inside the configured project root",
        )
    })?;
    Ok(relative
        .components()
        .filter_map(|component| match component {
            Component::Normal(part) => Some(part.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("/"))
}

fn scan_project_sources(root: &Path, output: &Path) -> Result<BTreeSet<String>, MyridError> {
    let output_relative = output.strip_prefix(root).ok();
    let mut directories = vec![root.to_path_buf()];
    let mut sources = BTreeSet::new();
    while let Some(directory) = directories.pop() {
        let mut entries = fs::read_dir(&directory)
            .map_err(|error| MyridError::io(&directory, error))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| MyridError::io(&directory, error))?;
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            let path = entry.path();
            let relative = path.strip_prefix(root).map_err(|_| {
                MyridError::config(&path, None, "source scan left the project root")
            })?;
            if output_relative.is_some_and(|output_relative| relative.starts_with(output_relative))
            {
                continue;
            }
            let file_type = entry
                .file_type()
                .map_err(|error| MyridError::io(&path, error))?;
            if file_type.is_symlink() {
                continue;
            }
            if file_type.is_dir() {
                if matches!(entry.file_name().to_str(), Some(".git" | "node_modules")) {
                    continue;
                }
                directories.push(path);
                continue;
            }
            if !file_type.is_file() {
                continue;
            }
            if path
                .extension()
                .is_some_and(|extension| extension == "ts" || extension == "tsx")
                && !path
                    .file_name()
                    .is_some_and(|name| name.to_string_lossy().ends_with(".d.ts"))
            {
                sources.insert(module_id(root, &path)?);
            }
        }
    }
    Ok(sources)
}

fn source_error(
    path: &Path,
    source: &str,
    offset: usize,
    message: impl Into<String>,
) -> MyridError {
    MyridError::source(path, Some(source_location(source, offset)), message)
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        path::PathBuf,
        sync::atomic::{AtomicU64, Ordering},
    };

    use crate::config::discover_project;

    use super::{ProjectGraph, build_graph};

    static NEXT_TEST_DIR: AtomicU64 = AtomicU64::new(0);

    struct TestDirectory(PathBuf);

    impl TestDirectory {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "myrid-graph-test-{}-{}",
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
            .expect("write app entry");
            Self(path)
        }

        fn graph(&self) -> Result<ProjectGraph, crate::MyridError> {
            build_graph(&discover_project(&self.0)?)
        }
    }

    impl Drop for TestDirectory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn resolves_extensionless_ts_tsx_and_index_imports() {
        let project = TestDirectory::new();
        fs::write(
            project.0.join("src/main.tsx"),
            "import { value } from './value'; import { view } from './views'; function App() { return <main />; }",
        )
        .expect("write entry");
        fs::write(project.0.join("src/value.ts"), "export const value = 1;")
            .expect("write TypeScript dependency");
        fs::create_dir_all(project.0.join("src/views")).expect("create index directory");
        fs::write(
            project.0.join("src/views/index.tsx"),
            "export const view = 'tsx module';",
        )
        .expect("write TSX dependency");

        let graph = project.graph().expect("build module graph");
        assert!(graph.modules.contains_key("src/value.ts"));
        assert!(graph.modules.contains_key("src/views/index.tsx"));
    }

    #[test]
    fn maps_explicit_javascript_specifiers_to_typescript_sources() {
        let project = TestDirectory::new();
        fs::write(
            project.0.join("src/main.tsx"),
            "import { value } from './value.js'; function App() { return <main>{value}</main>; }",
        )
        .expect("write entry");
        fs::write(project.0.join("src/value.ts"), "export const value = 1;")
            .expect("write TypeScript dependency");

        let graph = project
            .graph()
            .expect("resolve a standard .js source specifier");
        assert!(graph.modules.contains_key("src/value.ts"));
    }

    #[test]
    fn records_cycles_and_duplicate_module_references_without_rejecting_them() {
        let project = TestDirectory::new();
        fs::write(
            project.0.join("src/main.tsx"),
            "import { left } from './left'; import './left.ts'; function App() { return <main>{left}</main>; }",
        )
        .expect("write entry");
        fs::write(
            project.0.join("src/left.ts"),
            "import { right } from './right'; export const left = right;",
        )
        .expect("write left module");
        fs::write(
            project.0.join("src/right.ts"),
            "import { left } from './left'; export const right = left;",
        )
        .expect("write right module");

        let graph = project
            .graph()
            .expect("cycles are valid ECMAScript modules");
        assert_eq!(graph.modules["src/main.tsx"].dependencies.len(), 3);
        assert!(graph.modules["src/left.ts"].dependencies[0].target == "src/right.ts");
        assert!(graph.modules["src/right.ts"].dependencies[0].target == "src/left.ts");
    }

    #[test]
    fn reports_missing_imports_at_the_import_site() {
        let project = TestDirectory::new();
        fs::write(
            project.0.join("src/main.tsx"),
            "import { missing } from './missing';\nfunction App() { return <main />; }",
        )
        .expect("write entry");

        let error = project.graph().expect_err("missing import should fail");
        assert!(
            error
                .to_string()
                .starts_with(&format!("{}:1:", project.0.join("src/main.tsx").display()))
        );
        assert!(
            error
                .to_string()
                .contains("cannot resolve module `./missing`")
        );
    }

    #[test]
    fn rejects_imports_that_escape_the_project_root() {
        let project = TestDirectory::new();
        fs::write(
            project.0.join("src/main.tsx"),
            "import '../../outside'; function App() { return <main />; }",
        )
        .expect("write entry");

        let error = project.graph().expect_err("escaping import should fail");
        assert!(error.to_string().contains("escapes the project root"));
    }

    #[test]
    fn checks_type_only_import_paths_against_the_project_root() {
        let project = TestDirectory::new();
        fs::write(
            project.0.join("src/main.tsx"),
            "import type { Outside } from '../../outside'; function App() { return <main />; }",
        )
        .expect("write entry");

        let error = project
            .graph()
            .expect_err("type-only imports still obey the root boundary");
        assert!(error.to_string().contains("escapes the project root"));
    }

    #[test]
    fn output_directory_sources_are_not_reported_as_unused() {
        let project = TestDirectory::new();
        fs::create_dir_all(project.0.join("dist")).expect("create output directory");
        fs::write(
            project.0.join("dist/generated.ts"),
            "export const stale = true;",
        )
        .expect("write output module");
        fs::write(
            project.0.join("src/unused.ts"),
            "export const unused = true;",
        )
        .expect("write unused module");

        let graph = project.graph().expect("build graph");
        assert_eq!(graph.unused_modules, ["src/unused.ts"]);
    }

    #[test]
    fn resolves_trailing_slash_specifiers_only_to_index_modules() {
        let project = TestDirectory::new();
        fs::write(
            project.0.join("src/main.tsx"),
            "import { here } from './'; import { item } from './dir/'; function App() { return <main>{here}{item}</main>; }",
        )
        .expect("write entry");
        fs::write(project.0.join("src/index.ts"), "export const here = 'h';")
            .expect("write src index");
        fs::create_dir_all(project.0.join("src/dir")).expect("create dir");
        fs::write(
            project.0.join("src/dir/index.ts"),
            "export const item = 'i';",
        )
        .expect("write dir index");

        let graph = project.graph().expect("resolve trailing-slash indexes");
        assert!(graph.modules.contains_key("src/index.ts"));
        assert!(graph.modules.contains_key("src/dir/index.ts"));

        fs::remove_file(project.0.join("src/dir/index.ts")).expect("remove dir index");
        fs::write(
            project.0.join("src/dir.ts"),
            "export const item = 'sibling';",
        )
        .expect("write sibling file with matching stem");
        let error = project
            .graph()
            .expect_err("trailing slash must not resolve a sibling file");
        assert!(error.to_string().contains("cannot resolve module `./dir/`"));
    }

    #[test]
    fn resolves_jsx_specifiers_and_rejects_unsupported_extensions() {
        let project = TestDirectory::new();
        fs::write(
            project.0.join("src/main.tsx"),
            "import { label } from './view.jsx'; function App() { return <main>{label}</main>; }",
        )
        .expect("write entry");
        fs::write(
            project.0.join("src/view.tsx"),
            "export const label: string = 'ok';",
        )
        .expect("write TSX target");

        let graph = project.graph().expect("map .jsx specifier to .tsx");
        assert!(graph.modules.contains_key("src/view.tsx"));

        fs::write(
            project.0.join("src/main.tsx"),
            "import './styles.png'; function App() { return <main />; }",
        )
        .expect("write unsupported import");
        let error = project
            .graph()
            .expect_err("unsupported extension should fail");
        assert!(
            error
                .to_string()
                .contains("unsupported module extension `.png`")
        );
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlinks_that_escape_the_project_root() {
        use std::os::unix::fs::symlink;

        let project = TestDirectory::new();
        let outside_dir = std::env::temp_dir().join(format!(
            "myrid-graph-outside-{}-{}",
            std::process::id(),
            NEXT_TEST_DIR.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&outside_dir).expect("create outside directory");
        let outside_file = outside_dir.join("escape.ts");
        fs::write(&outside_file, "export const leaked = true;").expect("write outside file");
        symlink(&outside_file, project.0.join("src/escape.ts")).expect("create escaping symlink");
        fs::write(
            project.0.join("src/main.tsx"),
            "import { leaked } from './escape'; function App() { return <main>{leaked}</main>; }",
        )
        .expect("write entry");

        let result = project.graph();
        let _ = fs::remove_dir_all(&outside_dir);
        let error = result.expect_err("escaping symlink must fail");
        assert!(
            error
                .to_string()
                .contains("resolves outside the project root")
        );
    }
}
