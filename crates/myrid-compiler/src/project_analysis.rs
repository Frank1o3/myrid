//! Project-level analysis built on the compiler module graph and `myrid-analysis`.

use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

use myrid_analysis::{
    AnalysisDiagnostic, AnalysisError, AnalysisPhase, DeclarationId, DiagnosticSeverity,
    EffectClassification, ExportKind, ImportSpecifierKind, ModuleAnalysis, SourceKind, SymbolId,
    analyze_module,
};
use serde::Serialize;

use crate::{
    MyridError,
    config::discover_project,
    graph::{AnalysisGraph, DependencyKind, GraphFailure, ProjectGraph, build_analysis_graph},
    output::compile_emitted_modules,
};

/// Result of analyzing the reachable JavaScript and TypeScript modules of a configured project.
///
/// Every module result keeps its module identity (`module`) and source path so module-local
/// `SymbolId`, `DeclarationId`, and `ReferenceId` values remain scoped to their owning module.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ProjectAnalysis {
    /// Absolute path to the configured project root.
    pub root: PathBuf,
    /// Configured entry points keyed by entry name.
    pub entrypoints: BTreeMap<String, ProjectEntrypoint>,
    /// Successfully analyzed JavaScript and TypeScript modules in deterministic module-ID order.
    pub modules: Vec<ProjectModuleAnalysis>,
    /// Declaration-level graph resolved from final compiler output, including injected imports.
    pub declaration_graph: DeclarationDependencyGraph,
    /// Module loading, graph resolution, or analysis failures in deterministic order.
    pub failures: Vec<ProjectAnalysisFailure>,
    /// Aggregated counts derived from all analyzed modules and failures.
    pub summary: ProjectAnalysisSummary,
}

impl ProjectAnalysis {
    /// Looks up an analyzed module by its project module identity.
    pub fn module(&self, module: &str) -> Option<&ProjectModuleAnalysis> {
        self.modules.iter().find(|entry| entry.module == module)
    }

    /// Returns whether the project produced any module failures or error diagnostics.
    pub fn has_errors(&self) -> bool {
        !self.failures.is_empty() || self.summary.diagnostics.errors > 0
    }
}

/// A configured project entry point.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ProjectEntrypoint {
    /// Module identity of the entry point in the project graph.
    pub module: String,
    /// Absolute source path of the entry point.
    pub path: PathBuf,
}

/// Analysis result for one reachable JavaScript or TypeScript module.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ProjectModuleAnalysis {
    /// Stable project module identity, such as `src/main.tsx` or `@myrid/runtime`.
    pub module: String,
    /// Source path associated with the module.
    pub path: PathBuf,
    /// Source language used to analyze the module.
    pub source_kind: SourceKind,
    /// Whether the module comes from an embedded first-party `@myrid/*` package graph.
    pub is_first_party: bool,
    /// Names of configured entry points whose module graph reaches this module.
    pub entrypoints: Vec<String>,
    /// Owned single-module analysis result. Its IDs are local to this module only.
    pub analysis: ModuleAnalysis,
    /// Analysis of lowered JavaScript after compiler-injected imports and preload/style rewrites.
    /// It is absent only when the project has graph or source-analysis failures.
    pub emitted_analysis: Option<ModuleAnalysis>,
}

/// Stable identity of a declaration-level graph node. `None` denotes module initialization.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
pub struct DeclarationKey {
    /// Project module identity.
    pub module: String,
    /// Module-local declaration ID, or `None` for module initialization.
    pub declaration: Option<DeclarationId>,
}

/// One declaration or module initialization node in the project dependency graph.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct DeclarationNode {
    /// Stable graph identity.
    pub key: DeclarationKey,
    /// Declaration name, or `"<module-init>"` for module initialization.
    pub name: String,
    /// Direct top-level evaluation classification.
    pub effects: EffectClassification,
    /// Whether this node supplies an exported binding.
    pub is_exported: bool,
}

/// Why one declaration depends on another.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub enum DeclarationDependencyKind {
    /// A module-local identifier reference.
    LocalReference,
    /// A reference through an imported binding.
    ImportedBinding,
    /// Static import requires target module evaluation.
    ModuleEvaluation,
}

/// Directed declaration-level dependency.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct DeclarationDependency {
    /// Declaration that requires the dependency.
    pub from: DeclarationKey,
    /// Required declaration or module initialization node.
    pub to: DeclarationKey,
    /// Dependency reason.
    pub kind: DeclarationDependencyKind,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct ResolvedBinding {
    targets: BTreeSet<DeclarationKey>,
    namespace: bool,
}

#[derive(Clone, Debug)]
struct ImportedBinding {
    module: String,
    imported: String,
    namespace: bool,
}

pub(crate) fn build_declaration_graph(
    analyses: &BTreeMap<String, ModuleAnalysis>,
    import_targets: &BTreeMap<String, BTreeMap<String, String>>,
    entrypoints: &BTreeMap<String, String>,
) -> DeclarationDependencyGraph {
    let mut nodes = Vec::new();
    let mut symbol_declarations = BTreeMap::<(String, SymbolId), DeclarationKey>::new();
    let mut imports = BTreeMap::<(String, SymbolId), ImportedBinding>::new();

    for (module, analysis) in analyses {
        let init_key = DeclarationKey {
            module: module.clone(),
            declaration: None,
        };
        nodes.push(DeclarationNode {
            key: init_key,
            name: "<module-init>".into(),
            effects: module_init_effects(analysis),
            is_exported: false,
        });
        for declaration in &analysis.declarations {
            let key = DeclarationKey {
                module: module.clone(),
                declaration: Some(declaration.id),
            };
            if let Some(symbol) = declaration.symbol {
                symbol_declarations.insert((module.clone(), symbol), key.clone());
            }
            nodes.push(DeclarationNode {
                key,
                name: declaration.name.clone(),
                effects: declaration_effect(analysis, declaration.id),
                is_exported: declaration.is_exported,
            });
        }
        for import in &analysis.imports {
            let Some(target) = import_targets
                .get(module)
                .and_then(|targets| targets.get(&import.source))
            else {
                continue;
            };
            for specifier in &import.specifiers {
                if let Some(symbol) = specifier.symbol {
                    imports.insert(
                        (module.clone(), symbol),
                        ImportedBinding {
                            module: target.clone(),
                            imported: specifier.imported.clone(),
                            namespace: specifier.kind == ImportSpecifierKind::Namespace,
                        },
                    );
                }
            }
        }
    }

    let mut resolved = BTreeMap::<(String, String), ResolvedBinding>::new();
    let iteration_limit = analyses.len().saturating_mul(analyses.len().max(1) + 2) + 8;
    for _ in 0..iteration_limit {
        let mut changed = false;
        for (module, analysis) in analyses {
            for export in analysis
                .exports
                .iter()
                .filter(|export| !export.is_type_only)
            {
                if export.kind == ExportKind::ExportAll && export.name.is_none() {
                    let Some(source) = export.source.as_ref() else {
                        continue;
                    };
                    let Some(target_module) = import_targets
                        .get(module)
                        .and_then(|targets| targets.get(source))
                    else {
                        continue;
                    };
                    let inherited = resolved
                        .iter()
                        .filter(|((export_module, export_name), _)| {
                            export_module == target_module && export_name != "default"
                        })
                        .map(|((_, export_name), binding)| (export_name.clone(), binding.clone()))
                        .collect::<Vec<_>>();
                    for (export_name, candidate) in inherited {
                        if analysis.exports.iter().any(|other| {
                            other.kind != ExportKind::ExportAll
                                && other.name.as_deref() == Some(export_name.as_str())
                                && !other.is_type_only
                        }) {
                            continue;
                        }
                        let binding = resolved.entry((module.clone(), export_name)).or_default();
                        let old_len = binding.targets.len();
                        binding.targets.extend(candidate.targets);
                        let was_namespace = binding.namespace;
                        binding.namespace |= candidate.namespace;
                        changed |=
                            old_len != binding.targets.len() || was_namespace != binding.namespace;
                    }
                    continue;
                }
                let Some(name) = export.name.as_ref() else {
                    continue;
                };
                let mut candidates = ResolvedBinding::default();
                match export.kind {
                    ExportKind::Declaration | ExportKind::Default | ExportKind::Named => {
                        if let Some(symbol) = export.symbol
                            && let Some(target) = symbol_declarations.get(&(module.clone(), symbol))
                        {
                            candidates.targets.insert(target.clone());
                        } else if let Some(local) = export.local_name.as_deref() {
                            if let Some(declaration) = analysis
                                .declarations
                                .iter()
                                .find(|declaration| declaration.name == local)
                            {
                                candidates.targets.insert(DeclarationKey {
                                    module: module.clone(),
                                    declaration: Some(declaration.id),
                                });
                            } else if let Some(imported) = analysis
                                .imports
                                .iter()
                                .flat_map(|i| &i.specifiers)
                                .find(|specifier| specifier.local == local)
                                .and_then(|specifier| specifier.symbol)
                                .and_then(|symbol| imports.get(&(module.clone(), symbol)))
                            {
                                add_imported_binding_targets(
                                    &mut candidates,
                                    imported,
                                    &resolved,
                                    analyses,
                                    &symbol_declarations,
                                );
                            }
                        }
                        if candidates.targets.is_empty() && export.kind == ExportKind::Default {
                            candidates.targets.insert(DeclarationKey {
                                module: module.clone(),
                                declaration: None,
                            });
                        }
                    }
                    ExportKind::Reexport => {
                        if let (Some(source), Some(imported_name)) =
                            (export.source.as_ref(), export.local_name.as_ref())
                            && let Some(target_module) = import_targets
                                .get(module)
                                .and_then(|targets| targets.get(source))
                            && let Some(binding) =
                                resolved.get(&(target_module.clone(), imported_name.clone()))
                        {
                            candidates = binding.clone();
                        }
                    }
                    ExportKind::ExportAll => {
                        if analysis.exports.iter().any(|other| {
                            other.kind != ExportKind::ExportAll
                                && other.name.as_deref() == Some(name.as_str())
                                && !other.is_type_only
                        }) {
                            continue;
                        }
                        if let Some(source) = export.source.as_ref()
                            && let Some(target_module) = import_targets
                                .get(module)
                                .and_then(|targets| targets.get(source))
                            && export.name.is_some()
                        {
                            candidates.namespace = true;
                            candidates.targets.insert(DeclarationKey {
                                module: target_module.clone(),
                                declaration: None,
                            });
                        }
                    }
                    ExportKind::TsExportAssignment | ExportKind::TsNamespaceExport => {}
                }
                if candidates.targets.is_empty() && !candidates.namespace {
                    continue;
                }
                let binding = resolved.entry((module.clone(), name.clone())).or_default();
                let old_len = binding.targets.len();
                binding.targets.extend(candidates.targets);
                let was_namespace = binding.namespace;
                binding.namespace |= candidates.namespace;
                changed |= old_len != binding.targets.len() || was_namespace != binding.namespace;
            }
        }
        if !changed {
            break;
        }
    }

    let mut edges = BTreeSet::new();
    let mut direct_effectful_modules = BTreeSet::new();
    for (module, analysis) in analyses {
        let init = DeclarationKey {
            module: module.clone(),
            declaration: None,
        };
        for declaration in &analysis.declarations {
            let effect = declaration_effect(analysis, declaration.id);
            if effect != EffectClassification::Pure {
                direct_effectful_modules.insert(module.clone());
                edges.insert(DeclarationDependency {
                    from: init.clone(),
                    to: DeclarationKey {
                        module: module.clone(),
                        declaration: Some(declaration.id),
                    },
                    kind: DeclarationDependencyKind::LocalReference,
                });
            }
        }
        for effect in &analysis.side_effects.statements {
            if effect.declarations.is_empty() && effect.classification != EffectClassification::Pure
            {
                direct_effectful_modules.insert(module.clone());
            }
        }
        for import in &analysis.imports {
            if let Some(target) = import_targets
                .get(module)
                .and_then(|targets| targets.get(&import.source))
            {
                edges.insert(DeclarationDependency {
                    from: init.clone(),
                    to: DeclarationKey {
                        module: target.clone(),
                        declaration: None,
                    },
                    kind: DeclarationDependencyKind::ModuleEvaluation,
                });
            }
        }
        for export in analysis
            .exports
            .iter()
            .filter(|export| matches!(export.kind, ExportKind::Reexport | ExportKind::ExportAll))
        {
            let Some(source) = export.source.as_ref() else {
                continue;
            };
            if let Some(target) = import_targets
                .get(module)
                .and_then(|targets| targets.get(source))
            {
                edges.insert(DeclarationDependency {
                    from: init.clone(),
                    to: DeclarationKey {
                        module: target.clone(),
                        declaration: None,
                    },
                    kind: DeclarationDependencyKind::ModuleEvaluation,
                });
            }
        }
        for reference in &analysis.references {
            let from = analysis
                .declarations
                .iter()
                .find(|declaration| {
                    declaration.declaration_span.start <= reference.span.start
                        && reference.span.end <= declaration.declaration_span.end
                })
                .map(|declaration| DeclarationKey {
                    module: module.clone(),
                    declaration: Some(declaration.id),
                })
                .unwrap_or_else(|| init.clone());
            let Some(symbol) = reference.symbol else {
                continue;
            };
            if let Some(target) = symbol_declarations.get(&(module.clone(), symbol)) {
                if target != &from {
                    edges.insert(DeclarationDependency {
                        from,
                        to: target.clone(),
                        kind: DeclarationDependencyKind::LocalReference,
                    });
                }
                continue;
            }
            if let Some(imported) = imports.get(&(module.clone(), symbol)) {
                let mut binding = ResolvedBinding::default();
                add_imported_binding_targets(
                    &mut binding,
                    imported,
                    &resolved,
                    analyses,
                    &symbol_declarations,
                );
                for target in binding.targets {
                    if target != from {
                        edges.insert(DeclarationDependency {
                            from: from.clone(),
                            to: target,
                            kind: DeclarationDependencyKind::ImportedBinding,
                        });
                    }
                }
            }
        }
    }

    let mut effectful = direct_effectful_modules.clone();
    loop {
        let mut changed = false;
        for edge in &edges {
            if edge.kind == DeclarationDependencyKind::ModuleEvaluation
                && effectful.contains(&edge.to.module)
                && effectful.insert(edge.from.module.clone())
            {
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    let exports = resolved
        .into_iter()
        .map(|((module, name), binding)| ResolvedExport {
            module,
            name,
            ambiguous: binding.targets.len() > 1,
            targets: binding.targets.into_iter().collect(),
            namespace: binding.namespace,
        })
        .collect();
    let entry_roots = entrypoints
        .iter()
        .map(|(name, module)| {
            (
                name.clone(),
                DeclarationKey {
                    module: module.clone(),
                    declaration: None,
                },
            )
        })
        .collect();
    DeclarationDependencyGraph {
        nodes,
        edges: edges.into_iter().collect(),
        entry_roots,
        effectful_modules: effectful.into_iter().collect(),
        exports,
    }
}

fn add_imported_binding_targets(
    output: &mut ResolvedBinding,
    imported: &ImportedBinding,
    resolved: &BTreeMap<(String, String), ResolvedBinding>,
    analyses: &BTreeMap<String, ModuleAnalysis>,
    symbol_declarations: &BTreeMap<(String, SymbolId), DeclarationKey>,
) {
    if imported.namespace || imported.imported == "*" {
        output.namespace = true;
        output.targets.insert(DeclarationKey {
            module: imported.module.clone(),
            declaration: None,
        });
        if let Some(analysis) = analyses.get(&imported.module) {
            output.targets.extend(
                analysis
                    .declarations
                    .iter()
                    .map(|declaration| DeclarationKey {
                        module: imported.module.clone(),
                        declaration: Some(declaration.id),
                    }),
            );
            for ((module, _), binding) in resolved {
                if module == &imported.module {
                    output.targets.extend(binding.targets.iter().cloned());
                }
            }
        }
    } else if let Some(binding) =
        resolved.get(&(imported.module.clone(), imported.imported.clone()))
    {
        output.targets.extend(binding.targets.iter().cloned());
        output.namespace |= binding.namespace;
        if binding.namespace {
            for target in &binding.targets {
                if target.declaration.is_none()
                    && let Some(analysis) = analyses.get(&target.module)
                {
                    output
                        .targets
                        .extend(
                            analysis
                                .declarations
                                .iter()
                                .map(|declaration| DeclarationKey {
                                    module: target.module.clone(),
                                    declaration: Some(declaration.id),
                                }),
                        );
                }
            }
        }
    } else if let Some(analysis) = analyses.get(&imported.module) {
        // An unresolved named export is kept as a module dependency so later optimization cannot
        // delete the code that might supply it.
        output.targets.insert(DeclarationKey {
            module: imported.module.clone(),
            declaration: None,
        });
        output
            .targets
            .extend(analysis.declarations.iter().filter_map(|declaration| {
                declaration.symbol.and_then(|symbol| {
                    symbol_declarations
                        .get(&(imported.module.clone(), symbol))
                        .cloned()
                })
            }));
    }
}

fn declaration_effect(analysis: &ModuleAnalysis, id: DeclarationId) -> EffectClassification {
    analysis
        .side_effects
        .statements
        .iter()
        .find(|statement| statement.declarations.contains(&id))
        .map(|statement| statement.classification)
        .unwrap_or(EffectClassification::Unknown)
}

fn module_init_effects(analysis: &ModuleAnalysis) -> EffectClassification {
    analysis
        .side_effects
        .statements
        .iter()
        .filter(|statement| statement.declarations.is_empty())
        .fold(EffectClassification::Pure, |current, statement| {
            match (current, statement.classification) {
                (EffectClassification::Effectful, _) | (_, EffectClassification::Effectful) => {
                    EffectClassification::Effectful
                }
                (EffectClassification::Unknown, _) | (_, EffectClassification::Unknown) => {
                    EffectClassification::Unknown
                }
                _ => EffectClassification::Pure,
            }
        })
}

/// A resolved export binding, including ambiguous star-export results.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ResolvedExport {
    /// Module that exposes this name.
    pub module: String,
    /// Exported ESM name.
    pub name: String,
    /// Origin declaration keys. Multiple origins mean ambiguous `export *` resolution.
    pub targets: Vec<DeclarationKey>,
    /// True for `export * as namespace` bindings.
    pub namespace: bool,
    /// True when multiple distinct declarations provide this name.
    pub ambiguous: bool,
}

/// Project-wide declaration graph and static module effect roots.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
pub struct DeclarationDependencyGraph {
    /// All declaration and module initialization nodes in deterministic order.
    pub nodes: Vec<DeclarationNode>,
    /// All known dependencies in deterministic order.
    pub edges: Vec<DeclarationDependency>,
    /// Module initialization nodes for configured entries.
    pub entry_roots: BTreeMap<String, DeclarationKey>,
    /// Modules whose direct evaluation is effectful or unknown.
    pub effectful_modules: Vec<String>,
    /// Resolved named exports, including re-export and star-export results.
    pub exports: Vec<ResolvedExport>,
}

/// A module failure discovered while building the project graph or analyzing a module.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ProjectAnalysisFailure {
    /// Module identity associated with the failure.
    pub module: String,
    /// Source path associated with the module, when available.
    pub path: PathBuf,
    /// Source language inferred from the path, when recognized.
    pub source_kind: Option<SourceKind>,
    /// Analysis phase when the failure came from [`analyze_module`].
    pub phase: Option<AnalysisPhase>,
    /// Human-readable failure summary.
    pub message: String,
    /// Structured diagnostics returned by the module analyzer, when available.
    pub diagnostics: Vec<AnalysisDiagnostic>,
}

/// Aggregated project-level analysis statistics.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize)]
pub struct ProjectAnalysisSummary {
    /// Number of modules analyzed successfully.
    pub modules_analyzed: usize,
    /// Number of unique modules with at least one recorded failure.
    pub modules_failed: usize,
    /// Total top-level declarations across analyzed modules.
    pub declarations: usize,
    /// Total local symbols across analyzed modules, including parameters and nested bindings.
    pub local_symbols: usize,
    /// Total import declarations across analyzed modules.
    pub imports: usize,
    /// Total export entries across analyzed modules.
    pub exports: usize,
    /// Total identifier references across analyzed modules.
    pub references: usize,
    /// References that resolved to a module-local symbol.
    pub resolved_references: usize,
    /// References that did not resolve to a module-local symbol.
    pub unresolved_references: usize,
    /// Conservatively identified unused local declarations across analyzed modules.
    pub unused_local_declarations: usize,
    /// Aggregated diagnostic counts by severity.
    pub diagnostics: ProjectDiagnosticSummary,
}

/// Aggregated diagnostic counts by severity.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize)]
pub struct ProjectDiagnosticSummary {
    /// Error-severity diagnostics.
    pub errors: usize,
    /// Warning-severity diagnostics.
    pub warnings: usize,
    /// Advice diagnostics.
    pub advice: usize,
}

/// Analyze every reachable JavaScript and TypeScript module in a Myrid project.
///
/// Project discovery, module resolution, first-party package handling, and dependency traversal
/// reuse the compiler graph. CSS and media assets are not analyzed as JavaScript modules. A module
/// failure is recorded and does not prevent other reachable modules from being analyzed.
pub fn analyze_project(project_dir: impl AsRef<Path>) -> Result<ProjectAnalysis, MyridError> {
    let project = discover_project(project_dir.as_ref())?;
    let analysis_graph = build_analysis_graph(&project)?;
    let AnalysisGraph {
        graph,
        failures: graph_failures,
    } = analysis_graph;

    let entrypoints = graph
        .entrypoints
        .iter()
        .map(|(name, module)| {
            let path = graph
                .modules
                .get(module)
                .map(|source| source.path.clone())
                .or_else(|| project.entrypoints.get(name).cloned())
                .unwrap_or_else(|| PathBuf::from(module));
            (
                name.clone(),
                ProjectEntrypoint {
                    module: module.clone(),
                    path,
                },
            )
        })
        .collect();
    let module_entrypoints = module_entrypoints(&graph);
    let mut summary = ProjectAnalysisSummary::default();
    let mut modules = Vec::new();
    let mut failures = Vec::new();
    let mut failed_analysis_modules = BTreeSet::new();

    for (module_id, source_module) in &graph.modules {
        if source_module.is_css_module {
            continue;
        }
        let Some(source_kind) = SourceKind::from_path(&source_module.path) else {
            let message = format!(
                "unsupported source kind for module `{}`",
                source_module.path.display()
            );
            failures.push(ProjectAnalysisFailure {
                module: module_id.clone(),
                path: source_module.path.clone(),
                source_kind: None,
                phase: None,
                message,
                diagnostics: Vec::new(),
            });
            continue;
        };
        match analyze_module(&source_module.source, source_kind) {
            Ok(analysis) => {
                aggregate_module(&mut summary, &analysis);
                modules.push(ProjectModuleAnalysis {
                    module: module_id.clone(),
                    path: source_module.path.clone(),
                    source_kind,
                    is_first_party: source_module.is_first_party_module,
                    entrypoints: module_entrypoints
                        .get(module_id)
                        .cloned()
                        .unwrap_or_default(),
                    analysis,
                    emitted_analysis: None,
                });
            }
            Err(error) => {
                failed_analysis_modules.insert(module_id.clone());
                failures.push(failure_from_analysis(
                    module_id,
                    &source_module.path,
                    source_kind,
                    error,
                ));
            }
        }
    }

    for graph_failure in graph_failures {
        if failed_analysis_modules.contains(&graph_failure.module) {
            continue;
        }
        failures.push(failure_from_graph(&graph_failure));
    }

    let can_analyze_emitted = failures.is_empty();
    if can_analyze_emitted {
        match compile_emitted_modules(&project.root_path) {
            Ok(emitted) => {
                for (module_id, javascript) in &emitted.javascript {
                    let path = graph
                        .modules
                        .get(module_id)
                        .map(|source| source.path.clone())
                        .unwrap_or_else(|| PathBuf::from(module_id));
                    match analyze_module(javascript, SourceKind::JavaScript) {
                        Ok(final_analysis) => {
                            if let Some(module) =
                                modules.iter_mut().find(|item| item.module == *module_id)
                            {
                                module.emitted_analysis = Some(final_analysis);
                            } else {
                                modules.push(ProjectModuleAnalysis {
                                    module: module_id.clone(),
                                    path,
                                    source_kind: SourceKind::JavaScript,
                                    is_first_party: module_id.starts_with("@myrid/"),
                                    entrypoints: module_entrypoints
                                        .get(module_id)
                                        .cloned()
                                        .unwrap_or_default(),
                                    analysis: final_analysis.clone(),
                                    emitted_analysis: Some(final_analysis),
                                });
                            }
                        }
                        Err(error) => failures.push(failure_from_analysis(
                            module_id,
                            &path,
                            SourceKind::JavaScript,
                            error,
                        )),
                    }
                }
                modules.sort_by(|left, right| left.module.cmp(&right.module));
                let final_analyses = modules
                    .iter()
                    .filter_map(|module| {
                        module
                            .emitted_analysis
                            .as_ref()
                            .map(|a| (module.module.clone(), a.clone()))
                    })
                    .collect::<BTreeMap<_, _>>();
                let declaration_graph = build_declaration_graph(
                    &final_analyses,
                    &emitted.import_targets,
                    &graph.entrypoints,
                );
                return finish_analysis(
                    graph.root,
                    entrypoints,
                    modules,
                    failures,
                    summary,
                    declaration_graph,
                );
            }
            Err(error) => failures.push(ProjectAnalysisFailure {
                module: "<emitted-output>".to_owned(),
                path: graph.root.clone(),
                source_kind: None,
                phase: None,
                message: error.to_string(),
                diagnostics: Vec::new(),
            }),
        }
    }

    let final_analyses = modules
        .iter()
        .filter_map(|module| {
            module
                .emitted_analysis
                .as_ref()
                .map(|a| (module.module.clone(), a.clone()))
        })
        .collect::<BTreeMap<_, _>>();
    let declaration_graph =
        build_declaration_graph(&final_analyses, &BTreeMap::new(), &graph.entrypoints);
    finish_analysis(
        graph.root,
        entrypoints,
        modules,
        failures,
        summary,
        declaration_graph,
    )
}

fn finish_analysis(
    root: PathBuf,
    entrypoints: BTreeMap<String, ProjectEntrypoint>,
    modules: Vec<ProjectModuleAnalysis>,
    mut failures: Vec<ProjectAnalysisFailure>,
    mut summary: ProjectAnalysisSummary,
    declaration_graph: DeclarationDependencyGraph,
) -> Result<ProjectAnalysis, MyridError> {
    failures.sort_by(|left, right| {
        (&left.module, &left.path, &left.message).cmp(&(&right.module, &right.path, &right.message))
    });
    for failure in &failures {
        if failure.diagnostics.is_empty() {
            summary.diagnostics.errors += 1;
        } else {
            for diagnostic in &failure.diagnostics {
                count_diagnostic(&mut summary.diagnostics, diagnostic.severity);
            }
        }
    }
    summary.modules_analyzed = modules.len();
    summary.modules_failed = failures
        .iter()
        .map(|failure| failure.module.as_str())
        .collect::<BTreeSet<_>>()
        .len();
    Ok(ProjectAnalysis {
        root,
        entrypoints,
        modules,
        declaration_graph,
        failures,
        summary,
    })
}

fn failure_from_analysis(
    module: &str,
    path: &Path,
    source_kind: SourceKind,
    error: AnalysisError,
) -> ProjectAnalysisFailure {
    let message = error.to_string();
    let AnalysisError { phase, diagnostics } = error;
    ProjectAnalysisFailure {
        module: module.to_owned(),
        path: path.to_path_buf(),
        source_kind: Some(source_kind),
        phase: Some(phase),
        message,
        diagnostics,
    }
}

fn failure_from_graph(failure: &GraphFailure) -> ProjectAnalysisFailure {
    ProjectAnalysisFailure {
        module: failure.module.clone(),
        path: failure.path.clone(),
        source_kind: SourceKind::from_path(&failure.path),
        phase: None,
        message: failure.message.clone(),
        diagnostics: Vec::new(),
    }
}

fn aggregate_module(summary: &mut ProjectAnalysisSummary, analysis: &ModuleAnalysis) {
    summary.declarations += analysis.declarations.len();
    summary.local_symbols += analysis.symbols.len();
    summary.imports += analysis.imports.len();
    summary.exports += analysis.exports.len();
    summary.references += analysis.references.len();
    summary.resolved_references += analysis
        .references
        .iter()
        .filter(|reference| reference.is_resolved())
        .count();
    summary.unresolved_references += analysis.unresolved_references.len();
    summary.unused_local_declarations += analysis.unused_local_declarations.len();
    for diagnostic in &analysis.diagnostics {
        count_diagnostic(&mut summary.diagnostics, diagnostic.severity);
    }
}

fn count_diagnostic(summary: &mut ProjectDiagnosticSummary, severity: DiagnosticSeverity) {
    match severity {
        DiagnosticSeverity::Error => summary.errors += 1,
        DiagnosticSeverity::Warning => summary.warnings += 1,
        DiagnosticSeverity::Advice => summary.advice += 1,
    }
}

fn module_entrypoints(graph: &ProjectGraph) -> BTreeMap<String, Vec<String>> {
    let mut entrypoints = BTreeMap::<String, Vec<String>>::new();
    for (entry_name, entry_id) in &graph.entrypoints {
        let mut visited = BTreeSet::new();
        let mut pending = vec![entry_id.clone()];
        while let Some(module_id) = pending.pop() {
            if !visited.insert(module_id.clone()) {
                continue;
            }
            let Some(module) = graph.modules.get(&module_id) else {
                continue;
            };
            if !module.is_css_module {
                entrypoints
                    .entry(module_id.clone())
                    .or_default()
                    .push(entry_name.clone());
            }
            pending.extend(
                module
                    .dependencies
                    .iter()
                    .filter(|edge| edge.kind == DependencyKind::Module)
                    .map(|edge| edge.target.clone()),
            );
            pending.extend(
                graph
                    .analysis_dependencies
                    .get(&module_id)
                    .into_iter()
                    .flatten()
                    .cloned(),
            );
        }
    }
    entrypoints
}
