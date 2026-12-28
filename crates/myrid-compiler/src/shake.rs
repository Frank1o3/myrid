//! Conservative export and declaration tree shaking for final lowered modules.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use myrid_analysis::{EffectClassification, ModuleAnalysis, SourceKind, SymbolId, analyze_module};
use oxc_allocator::Allocator;
use oxc_ast::ast::{Declaration, ImportDeclarationSpecifier, ModuleDeclaration, ModuleExportName};
use oxc_codegen::Codegen;
use oxc_parser::Parser;
use oxc_span::{GetSpan, SourceType};

use crate::{
    MyridError,
    css::CssBuild,
    graph::{DependencyKind, ProjectGraph},
    output::import_placeholder,
    project_analysis::{
        DeclarationDependencyGraph, DeclarationDependencyKind, DeclarationKey,
        build_declaration_graph,
    },
};

pub(crate) fn shake_project_graph(
    graph: &mut ProjectGraph,
    templates: &mut BTreeMap<String, String>,
    css_build: &mut CssBuild,
) -> Result<(), MyridError> {
    let analyses = templates
        .iter()
        .map(|(module, source)| {
            analyze_module(source, SourceKind::JavaScript)
                .map(|analysis| (module.clone(), analysis))
                .map_err(|error| {
                    MyridError::config(
                        graph
                            .modules
                            .get(module)
                            .map(|module| module.path.as_path())
                            .unwrap_or_else(|| std::path::Path::new(module)),
                        None,
                        format!("could not analyze lowered module for tree shaking: {error}"),
                    )
                })
        })
        .collect::<Result<BTreeMap<_, _>, _>>()?;
    let import_targets = import_targets(graph);
    let dependencies = build_declaration_graph(&analyses, &import_targets, &graph.entrypoints);
    let (reachable, dynamic_roots) = reachable_declarations(graph, &dependencies);
    let live_exports = live_exports(
        &analyses,
        &import_targets,
        &dependencies,
        &reachable,
        &graph.entrypoints,
        &dynamic_roots,
    );
    let mut retained_modules = reachable
        .iter()
        .map(|key| key.module.clone())
        .chain(graph.entrypoints.values().cloned())
        .chain(dynamic_roots)
        .collect::<BTreeSet<_>>();
    retained_modules.extend(live_exports.iter().map(|(module, _)| module.clone()));

    let mut shaken = BTreeMap::new();
    for (module, source) in templates.iter() {
        if !retained_modules.contains(module) {
            continue;
        }
        let analysis = analyses.get(module).expect("all templates were analyzed");
        let rewritten = shake_module(
            source,
            analysis,
            module,
            &import_targets,
            &dependencies,
            &reachable,
            &live_exports,
        )?;
        shaken.insert(module.clone(), rewritten);
    }

    let dropped = templates
        .keys()
        .filter(|module| !retained_modules.contains(*module))
        .cloned()
        .collect::<Vec<_>>();
    templates.clear();
    templates.extend(shaken);
    graph
        .modules
        .retain(|module, _| retained_modules.contains(module));
    for (module_id, module) in &mut graph.modules {
        let Some(javascript) = templates.get(module_id) else {
            continue;
        };
        module
            .dependencies
            .retain(|dependency| match dependency.kind {
                DependencyKind::GlobalStylesheet => true,
                DependencyKind::CssModule | DependencyKind::Module => {
                    javascript.contains(&import_placeholder(&dependency.target))
                }
            });
    }
    graph.unused_modules.extend(
        dropped
            .into_iter()
            .filter(|module| !module.starts_with("@myrid/")),
    );
    graph.unused_modules.sort();
    graph.unused_modules.dedup();
    trim_stylesheets(graph, css_build);
    Ok(())
}

fn import_targets(graph: &ProjectGraph) -> BTreeMap<String, BTreeMap<String, String>> {
    graph
        .modules
        .iter()
        .map(|(module_id, module)| {
            let targets = module
                .dependencies
                .iter()
                .filter(|dependency| dependency.kind != DependencyKind::GlobalStylesheet)
                .map(|dependency| {
                    (
                        import_placeholder(&dependency.target),
                        dependency.target.clone(),
                    )
                })
                .collect();
            (module_id.clone(), targets)
        })
        .collect()
}

fn reachable_declarations(
    graph: &ProjectGraph,
    dependencies: &DeclarationDependencyGraph,
) -> (BTreeSet<DeclarationKey>, BTreeSet<String>) {
    let effectful = dependencies
        .effectful_modules
        .iter()
        .map(String::as_str)
        .collect::<BTreeSet<_>>();
    let mut roots = dependencies
        .entry_roots
        .values()
        .cloned()
        .collect::<Vec<_>>();
    let mut dynamic_roots = BTreeSet::new();
    for module in graph.modules.values() {
        for edge in module
            .dependencies
            .iter()
            .filter(|edge| edge.dynamic && edge.kind == DependencyKind::Module)
        {
            let root = DeclarationKey {
                module: edge.target.clone(),
                declaration: None,
            };
            roots.push(root);
            dynamic_roots.insert(edge.target.clone());
        }
    }
    let entry_modules = graph.entrypoints.values().collect::<BTreeSet<_>>();
    for export in &dependencies.exports {
        if entry_modules.contains(&&export.module) || dynamic_roots.contains(&export.module) {
            roots.extend(export.targets.iter().cloned());
        }
    }

    let mut visited = BTreeSet::new();
    let mut pending = VecDeque::from(roots);
    while let Some(key) = pending.pop_front() {
        if !visited.insert(key.clone()) {
            continue;
        }
        if key.declaration.is_some() {
            pending.push_back(DeclarationKey {
                module: key.module.clone(),
                declaration: None,
            });
        }
        for edge in dependencies.edges.iter().filter(|edge| edge.from == key) {
            if edge.kind == DeclarationDependencyKind::ModuleEvaluation
                && !effectful.contains(edge.to.module.as_str())
            {
                continue;
            }
            pending.push_back(edge.to.clone());
        }
    }
    (visited, dynamic_roots)
}

fn live_exports(
    analyses: &BTreeMap<String, ModuleAnalysis>,
    import_targets: &BTreeMap<String, BTreeMap<String, String>>,
    dependencies: &DeclarationDependencyGraph,
    reachable: &BTreeSet<DeclarationKey>,
    entries: &BTreeMap<String, String>,
    dynamic_roots: &BTreeSet<String>,
) -> BTreeSet<(String, String)> {
    let mut live = BTreeSet::new();
    let mut pending = VecDeque::new();
    for module in entries.values().chain(dynamic_roots.iter()) {
        request_all_exports(module, dependencies, &mut pending);
    }
    for (module, analysis) in analyses {
        let Some(targets) = import_targets.get(module) else {
            continue;
        };
        for import in &analysis.imports {
            let Some(target) = targets.get(&import.source) else {
                continue;
            };
            for specifier in &import.specifiers {
                let Some(symbol) = specifier.symbol else {
                    continue;
                };
                if !symbol_used_in_reachable_context(analysis, symbol, reachable, module) {
                    continue;
                }
                if specifier.kind == myrid_analysis::ImportSpecifierKind::Namespace {
                    request_all_exports(target, dependencies, &mut pending);
                } else {
                    pending.push_back((target.clone(), specifier.imported.clone()));
                }
            }
        }
    }

    while let Some((module, name)) = pending.pop_front() {
        if !live.insert((module.clone(), name.clone())) {
            continue;
        }
        let Some(analysis) = analyses.get(&module) else {
            continue;
        };
        let explicit = analysis
            .exports
            .iter()
            .filter(|export| {
                export.name.as_deref() == Some(name.as_str())
                    && export.kind != myrid_analysis::ExportKind::ExportAll
                    && !export.is_type_only
            })
            .collect::<Vec<_>>();
        if !explicit.is_empty() {
            for export in explicit {
                match export.kind {
                    myrid_analysis::ExportKind::Reexport => {
                        if let (Some(source), Some(imported_name)) =
                            (export.source.as_ref(), export.local_name.as_ref())
                            && let Some(target) = import_targets
                                .get(&module)
                                .and_then(|targets| targets.get(source))
                        {
                            pending.push_back((target.clone(), imported_name.clone()));
                        }
                    }
                    myrid_analysis::ExportKind::Named => {
                        let Some(symbol) = export.symbol else {
                            continue;
                        };
                        let Some((import, specifier)) =
                            analysis.imports.iter().find_map(|import| {
                                import
                                    .specifiers
                                    .iter()
                                    .find(|specifier| specifier.symbol == Some(symbol))
                                    .map(|specifier| (import, specifier))
                            })
                        else {
                            continue;
                        };
                        let Some(target) = import_targets
                            .get(&module)
                            .and_then(|targets| targets.get(&import.source))
                        else {
                            continue;
                        };
                        if specifier.kind == myrid_analysis::ImportSpecifierKind::Namespace {
                            request_all_exports(target, dependencies, &mut pending);
                        } else {
                            pending.push_back((target.clone(), specifier.imported.clone()));
                        }
                    }
                    _ => {}
                }
            }
            continue;
        }
        for export in analysis.exports.iter().filter(|export| {
            export.kind == myrid_analysis::ExportKind::ExportAll && !export.is_type_only
        }) {
            let Some(source) = export.source.as_ref() else {
                continue;
            };
            let Some(target) = import_targets
                .get(&module)
                .and_then(|targets| targets.get(source))
            else {
                continue;
            };
            if let Some(namespace) = export.name.as_ref() {
                if namespace == &name {
                    request_all_exports(target, dependencies, &mut pending);
                }
            } else if dependencies
                .exports
                .iter()
                .any(|candidate| candidate.module == *target && candidate.name == name)
            {
                pending.push_back((target.clone(), name.clone()));
            }
        }
    }
    live
}

fn request_all_exports(
    module: &str,
    dependencies: &DeclarationDependencyGraph,
    pending: &mut VecDeque<(String, String)>,
) {
    pending.extend(
        dependencies
            .exports
            .iter()
            .filter(|export| export.module == module)
            .map(|export| (module.to_owned(), export.name.clone())),
    );
}

fn shake_module(
    source: &str,
    analysis: &ModuleAnalysis,
    module: &str,
    import_targets: &BTreeMap<String, BTreeMap<String, String>>,
    dependencies: &DeclarationDependencyGraph,
    reachable: &BTreeSet<DeclarationKey>,
    live_exports: &BTreeSet<(String, String)>,
) -> Result<String, MyridError> {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, SourceType::mjs()).parse();
    if parsed.fatal_error || !parsed.diagnostics.is_empty() {
        return Err(MyridError::config(
            std::path::Path::new(module),
            None,
            "could not parse lowered module during tree shaking",
        ));
    }
    let mut program = parsed.program;
    let is_entry = dependencies
        .entry_roots
        .values()
        .any(|root| root.module == module);
    let effectful_modules = dependencies
        .effectful_modules
        .iter()
        .map(String::as_str)
        .collect::<BTreeSet<_>>();
    let targets = import_targets.get(module);
    let mut changed = false;

    program.body.retain_mut(|statement| {
        if let Some(module_declaration) = statement.as_module_declaration_mut() {
            match module_declaration {
                ModuleDeclaration::ImportDeclaration(import) => {
                    let source = import.source.value.as_str().unwrap_or_default();
                    let Some(target) = targets.and_then(|targets| targets.get(source)) else {
                        return true;
                    };
                    let target_has_effects = effectful_modules.contains(target.as_str());
                    let model = analysis
                        .imports
                        .iter()
                        .find(|model| model.span.start == import.span.start as usize);
                    let Some(model) = model else {
                        return true;
                    };
                    let used = model
                        .specifiers
                        .iter()
                        .filter(|specifier| {
                            specifier.symbol.is_none_or(|symbol| {
                                symbol_used_in_reachable_context(
                                    analysis, symbol, reachable, module,
                                )
                            })
                        })
                        .map(|specifier| specifier.local.clone())
                        .collect::<BTreeSet<_>>();
                    let original_count = import.specifiers.as_ref().map_or(0, |specs| specs.len());
                    if let Some(specifiers) = &mut import.specifiers {
                        specifiers.retain(|specifier| used.contains(&import_local_name(specifier)));
                    }
                    let used_count = import.specifiers.as_ref().map_or(0, |specs| specs.len());
                    if used_count == 0 {
                        if target_has_effects {
                            if original_count > 0 {
                                import.specifiers = None;
                                changed = true;
                            }
                            true
                        } else {
                            changed = true;
                            false
                        }
                    } else {
                        changed |= original_count != used_count;
                        true
                    }
                }
                ModuleDeclaration::ExportNamedDeclaration(export) => {
                    let original = export.specifiers.len();
                    export.specifiers.retain(|specifier| {
                        live_exports
                            .contains(&(module.to_owned(), module_export_name(&specifier.exported)))
                    });
                    changed |= original != export.specifiers.len();
                    if export.specifiers.is_empty() {
                        changed = true;
                        false
                    } else {
                        true
                    }
                }
                ModuleDeclaration::ExportFromDeclaration(export) => {
                    let source = export.source.value.as_str().unwrap_or_default();
                    let target = targets.and_then(|targets| targets.get(source));
                    let target_has_effects =
                        target.is_some_and(|target| effectful_modules.contains(target.as_str()));
                    let original = export.specifiers.len();
                    export.specifiers.retain(|specifier| {
                        live_exports
                            .contains(&(module.to_owned(), module_export_name(&specifier.exported)))
                    });
                    changed |= original != export.specifiers.len();
                    if export.specifiers.is_empty() && !target_has_effects {
                        changed = true;
                        false
                    } else {
                        true
                    }
                }
                ModuleDeclaration::ExportAllDeclaration(export) => {
                    let source = export.source.value.as_str().unwrap_or_default();
                    let target = targets.and_then(|targets| targets.get(source));
                    let target_has_effects =
                        target.is_some_and(|target| effectful_modules.contains(target.as_str()));
                    let live = if let (Some(_), Some(exported)) = (target, export.exported.as_ref())
                    {
                        live_exports.contains(&(module.to_owned(), module_export_name(exported)))
                            || target_has_effects
                    } else if let Some(target) = target {
                        star_export_is_live(module, target, dependencies, live_exports)
                            || target_has_effects
                    } else {
                        true
                    };
                    if !live {
                        changed = true;
                    }
                    live
                }
                ModuleDeclaration::ExportDeclaration(export) => {
                    let keep = keep_declaration_statement(
                        analysis,
                        export.span,
                        module,
                        reachable,
                        is_entry,
                    );
                    changed |= !keep;
                    keep
                }
                ModuleDeclaration::ExportDefaultDeclaration(export) => {
                    let exported = analysis.exports.iter().find(|item| {
                        item.kind == myrid_analysis::ExportKind::Default
                            && item.span.start == export.span.start as usize
                    });
                    let declaration_live =
                        exported
                            .and_then(|item| item.declaration)
                            .is_some_and(|id| {
                                reachable.contains(&DeclarationKey {
                                    module: module.to_owned(),
                                    declaration: Some(id),
                                })
                            });
                    let live = is_entry
                        || declaration_live
                        || live_exports.contains(&(module.to_owned(), "default".to_owned()))
                        || statement_effects(analysis, export.span) != EffectClassification::Pure;
                    changed |= !live;
                    live
                }
                ModuleDeclaration::TSExportAssignment(_) => true,
                ModuleDeclaration::TSNamespaceExportDeclaration(_) => true,
            }
        } else if let Some(declaration) = statement.as_declaration() {
            if matches!(
                declaration,
                Declaration::FunctionDeclaration(_)
                    | Declaration::VariableDeclaration(_)
                    | Declaration::ClassDeclaration(_)
            ) {
                let keep = keep_declaration_statement(
                    analysis,
                    statement.span(),
                    module,
                    reachable,
                    is_entry,
                );
                changed |= !keep;
                keep
            } else {
                true
            }
        } else {
            true
        }
    });

    if changed {
        Ok(Codegen::new().build(&program).code)
    } else {
        Ok(source.to_owned())
    }
}

fn keep_declaration_statement(
    analysis: &ModuleAnalysis,
    span: oxc_span::Span,
    module: &str,
    reachable: &BTreeSet<DeclarationKey>,
    is_entry: bool,
) -> bool {
    if statement_effects(analysis, span) != EffectClassification::Pure {
        return true;
    }
    let declarations = analysis.declarations.iter().filter(|declaration| {
        span.start as usize <= declaration.declaration_span.start
            && declaration.declaration_span.end <= span.end as usize
    });
    declarations.into_iter().any(|declaration| {
        (is_entry && declaration.is_exported)
            || reachable.contains(&DeclarationKey {
                module: module.to_owned(),
                declaration: Some(declaration.id),
            })
    })
}

fn statement_effects(analysis: &ModuleAnalysis, span: oxc_span::Span) -> EffectClassification {
    analysis
        .side_effects
        .statements
        .iter()
        .find(|statement| {
            statement.span.start <= span.start as usize && span.end as usize <= statement.span.end
        })
        .map(|statement| statement.classification)
        .unwrap_or(EffectClassification::Unknown)
}

fn symbol_used_in_reachable_context(
    analysis: &ModuleAnalysis,
    symbol: SymbolId,
    reachable: &BTreeSet<DeclarationKey>,
    module: &str,
) -> bool {
    analysis.references.iter().any(|reference| {
        if reference.symbol != Some(symbol) {
            return false;
        }
        let owner = analysis
            .declarations
            .iter()
            .find(|declaration| {
                declaration.declaration_span.start <= reference.span.start
                    && reference.span.end <= declaration.declaration_span.end
            })
            .map(|declaration| Some(declaration.id));
        reachable.contains(&DeclarationKey {
            module: module.to_owned(),
            declaration: owner.flatten(),
        })
    })
}

fn import_local_name(specifier: &ImportDeclarationSpecifier<'_>) -> String {
    match specifier {
        ImportDeclarationSpecifier::ImportSpecifier(specifier) => {
            specifier.local.name.as_str().to_owned()
        }
        ImportDeclarationSpecifier::ImportDefaultSpecifier(specifier) => {
            specifier.local.name.as_str().to_owned()
        }
        ImportDeclarationSpecifier::ImportNamespaceSpecifier(specifier) => {
            specifier.local.name.as_str().to_owned()
        }
    }
}

fn module_export_name(name: &ModuleExportName<'_>) -> String {
    name.name().as_str().to_owned()
}

fn star_export_is_live(
    module: &str,
    target_module: &str,
    dependencies: &DeclarationDependencyGraph,
    live_exports: &BTreeSet<(String, String)>,
) -> bool {
    dependencies.exports.iter().any(|export| {
        export.module == module
            && live_exports.contains(&(module.to_owned(), export.name.clone()))
            && dependencies.exports.iter().any(|target_export| {
                target_export.module == target_module
                    && target_export.name == export.name
                    && target_export
                        .targets
                        .iter()
                        .any(|target| export.targets.contains(target))
            })
    })
}

fn trim_stylesheets(graph: &mut ProjectGraph, css_build: &mut CssBuild) {
    let mut retained = graph
        .modules
        .values()
        .flat_map(|module| &module.dependencies)
        .filter(|edge| {
            matches!(
                edge.kind,
                DependencyKind::GlobalStylesheet | DependencyKind::CssModule
            )
        })
        .map(|edge| edge.target.clone())
        .collect::<BTreeSet<_>>();
    let mut pending = retained.iter().cloned().collect::<Vec<_>>();
    while let Some(id) = pending.pop() {
        if let Some(stylesheet) = css_build.stylesheets.get(&id) {
            for imported in &stylesheet.imports {
                if retained.insert(imported.clone()) {
                    pending.push(imported.clone());
                }
            }
        }
    }
    graph.stylesheets.retain(|id, _| retained.contains(id));
    css_build.stylesheets.retain(|id, _| retained.contains(id));
    let mut kept_files = BTreeSet::new();
    for stylesheet in css_build.stylesheets.values() {
        kept_files.insert(stylesheet.file.clone());
        kept_files.extend(stylesheet.assets.iter().map(|asset| asset.file.clone()));
    }
    css_build.files.retain(|path, _| kept_files.contains(path));
}
