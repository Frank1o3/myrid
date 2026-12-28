//! Project-level analysis built on the compiler module graph and `myrid-analysis`.

use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

use myrid_analysis::{
    AnalysisDiagnostic, AnalysisError, AnalysisPhase, DiagnosticSeverity, ModuleAnalysis,
    SourceKind, analyze_module,
};
use serde::Serialize;

use crate::{
    MyridError,
    config::discover_project,
    graph::{AnalysisGraph, DependencyKind, GraphFailure, ProjectGraph, build_analysis_graph},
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
            summary.diagnostics.errors += 1;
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
    let failed_modules = failures
        .iter()
        .map(|failure| failure.module.as_str())
        .collect::<BTreeSet<_>>();
    summary.modules_failed = failed_modules.len();

    Ok(ProjectAnalysis {
        root: graph.root,
        entrypoints,
        modules,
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
