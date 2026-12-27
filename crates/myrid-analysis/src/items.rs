//! Extraction of owned top-level declarations and exports in source order.

use oxc_ast::ast::{
    Declaration, ExportDefaultDeclarationKind, Expression, IdentifierReference, ModuleDeclaration,
    ModuleExportName, Program,
};
use oxc_semantic::{Scoping, Semantic};

use crate::declarations::{append_declaration, push_binding};
use crate::helpers::{
    binding_symbol, module_export_name_string, owned_symbol_id, string_literal_value,
    to_source_span,
};
use crate::{DeclarationKind, Export, ExportKind, SymbolId, TopLevelDeclaration};

pub(crate) struct ExtractedItems {
    pub(crate) declarations: Vec<TopLevelDeclaration>,
    pub(crate) exports: Vec<Export>,
}

pub(crate) fn extract_items(
    source: &str,
    program: &Program<'_>,
    semantic: &Semantic<'_>,
) -> ExtractedItems {
    let scoping = semantic.scoping();
    let mut declarations = Vec::new();
    let mut exports = Vec::new();

    for statement in &program.body {
        if let Some(declaration) = statement.as_declaration() {
            append_declaration(declaration, false, source, &mut declarations);
            continue;
        }

        let Some(module_declaration) = statement.as_module_declaration() else {
            continue;
        };

        match module_declaration {
            ModuleDeclaration::ImportDeclaration(_) => {}
            ModuleDeclaration::ExportDeclaration(declaration) => {
                let export_span = to_source_span(source, declaration.span);
                let declaration_ids =
                    append_declaration(&declaration.declaration, true, source, &mut declarations);
                let is_type_only = declaration_is_type_only(&declaration.declaration);

                for declaration_id in declaration_ids {
                    let Some(record) = declarations.get(declaration_id.index()) else {
                        continue;
                    };
                    exports.push(Export {
                        span: export_span,
                        kind: ExportKind::Declaration,
                        name: Some(record.name.clone()),
                        local_name: Some(record.name.clone()),
                        source: None,
                        is_type_only,
                        symbol: record.symbol,
                        declaration: Some(declaration_id),
                    });
                }
            }
            ModuleDeclaration::ExportNamedDeclaration(declaration) => {
                let declaration_is_type_only = declaration.export_kind.is_type();
                for specifier in &declaration.specifiers {
                    exports.push(Export {
                        span: to_source_span(source, specifier.span),
                        kind: ExportKind::Named,
                        name: Some(module_export_name_string(&specifier.exported)),
                        local_name: Some(module_export_name_string(&specifier.local)),
                        source: None,
                        is_type_only: declaration_is_type_only || specifier.export_kind.is_type(),
                        symbol: module_export_name_symbol(&specifier.local, scoping),
                        declaration: None,
                    });
                }
            }
            ModuleDeclaration::ExportFromDeclaration(declaration) => {
                let declaration_is_type_only = declaration.export_kind.is_type();
                let source_text = string_literal_value(&declaration.source);
                for specifier in &declaration.specifiers {
                    exports.push(Export {
                        span: to_source_span(source, specifier.span),
                        kind: ExportKind::Reexport,
                        name: Some(module_export_name_string(&specifier.exported)),
                        local_name: Some(module_export_name_string(&specifier.local)),
                        source: Some(source_text.clone()),
                        is_type_only: declaration_is_type_only || specifier.export_kind.is_type(),
                        symbol: None,
                        declaration: None,
                    });
                }
            }
            ModuleDeclaration::ExportAllDeclaration(declaration) => {
                exports.push(Export {
                    span: to_source_span(source, declaration.span),
                    kind: ExportKind::ExportAll,
                    name: declaration.exported.as_ref().map(module_export_name_string),
                    local_name: None,
                    source: Some(string_literal_value(&declaration.source)),
                    is_type_only: declaration.export_kind.is_type(),
                    symbol: None,
                    declaration: None,
                });
            }
            ModuleDeclaration::ExportDefaultDeclaration(declaration) => {
                let (local_name, symbol, declaration_id, is_type_only) = extract_default_export(
                    &declaration.declaration,
                    source,
                    scoping,
                    &mut declarations,
                );
                exports.push(Export {
                    span: to_source_span(source, declaration.span),
                    kind: ExportKind::Default,
                    name: Some("default".to_owned()),
                    local_name,
                    source: None,
                    is_type_only,
                    symbol,
                    declaration: declaration_id,
                });
            }
            ModuleDeclaration::TSExportAssignment(declaration) => {
                let (local_name, symbol) = match &declaration.expression {
                    Expression::Identifier(identifier) => (
                        Some(identifier.name.as_str().to_owned()),
                        identifier_symbol(identifier, scoping),
                    ),
                    _ => (None, None),
                };
                exports.push(Export {
                    span: to_source_span(source, declaration.span),
                    kind: ExportKind::TsExportAssignment,
                    name: None,
                    local_name,
                    source: None,
                    is_type_only: false,
                    symbol,
                    declaration: None,
                });
            }
            ModuleDeclaration::TSNamespaceExportDeclaration(declaration) => {
                exports.push(Export {
                    span: to_source_span(source, declaration.span),
                    kind: ExportKind::TsNamespaceExport,
                    name: Some(declaration.id.name.as_str().to_owned()),
                    local_name: None,
                    source: None,
                    is_type_only: false,
                    symbol: None,
                    declaration: None,
                });
            }
        }
    }

    ExtractedItems {
        declarations,
        exports,
    }
}

fn extract_default_export(
    declaration: &ExportDefaultDeclarationKind<'_>,
    source: &str,
    scoping: &Scoping,
    declarations: &mut Vec<TopLevelDeclaration>,
) -> (
    Option<String>,
    Option<SymbolId>,
    Option<crate::DeclarationId>,
    bool,
) {
    match declaration {
        ExportDefaultDeclarationKind::FunctionDeclaration(function) => {
            if let Some(identifier) = &function.id {
                let declaration_id = push_binding(
                    declarations,
                    source,
                    identifier,
                    DeclarationKind::Function,
                    function.span,
                    true,
                    function.declare,
                );
                (
                    Some(identifier.name.as_str().to_owned()),
                    binding_symbol(identifier),
                    Some(declaration_id),
                    false,
                )
            } else {
                (None, None, None, false)
            }
        }
        ExportDefaultDeclarationKind::ClassDeclaration(class) => {
            if let Some(identifier) = &class.id {
                let declaration_id = push_binding(
                    declarations,
                    source,
                    identifier,
                    DeclarationKind::Class,
                    class.span,
                    true,
                    class.declare,
                );
                (
                    Some(identifier.name.as_str().to_owned()),
                    binding_symbol(identifier),
                    Some(declaration_id),
                    false,
                )
            } else {
                (None, None, None, false)
            }
        }
        ExportDefaultDeclarationKind::TSInterfaceDeclaration(interface) => {
            let declaration_id = push_binding(
                declarations,
                source,
                &interface.id,
                DeclarationKind::Interface,
                interface.span,
                true,
                interface.declare,
            );
            (
                Some(interface.id.name.as_str().to_owned()),
                binding_symbol(&interface.id),
                Some(declaration_id),
                true,
            )
        }
        other => {
            if let Some(Expression::Identifier(identifier)) = other.as_expression() {
                (
                    Some(identifier.name.as_str().to_owned()),
                    identifier_symbol(identifier, scoping),
                    None,
                    false,
                )
            } else {
                (None, None, None, false)
            }
        }
    }
}

fn declaration_is_type_only(declaration: &Declaration<'_>) -> bool {
    declaration.is_type()
        || matches!(
            declaration,
            Declaration::TSImportEqualsDeclaration(declaration)
                if declaration.import_kind.is_type()
        )
}

fn module_export_name_symbol(name: &ModuleExportName<'_>, scoping: &Scoping) -> Option<SymbolId> {
    match name {
        ModuleExportName::IdentifierReference(identifier) => identifier_symbol(identifier, scoping),
        ModuleExportName::IdentifierName(_) | ModuleExportName::StringLiteral(_) => None,
    }
}

fn identifier_symbol(identifier: &IdentifierReference<'_>, scoping: &Scoping) -> Option<SymbolId> {
    identifier
        .reference_id
        .get()
        .and_then(|reference_id| scoping.get_reference(reference_id).symbol_id())
        .map(owned_symbol_id)
}
