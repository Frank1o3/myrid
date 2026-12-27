//! Extraction of owned top-level declaration bindings.

use oxc_ast::ast::{BindingIdentifier, Declaration};
use oxc_span::Span;

use crate::helpers::{binding_symbol, to_source_span};
use crate::symbols::map_variable_declaration_kind;
use crate::{DeclarationId, DeclarationKind, SymbolId, TopLevelDeclaration};

pub(crate) fn append_declaration(
    declaration: &Declaration<'_>,
    is_exported: bool,
    source: &str,
    declarations: &mut Vec<TopLevelDeclaration>,
) -> Vec<DeclarationId> {
    match declaration {
        Declaration::VariableDeclaration(declaration) => {
            let kind = DeclarationKind::Variable(map_variable_declaration_kind(declaration.kind));
            let mut ids = Vec::new();
            for declarator in &declaration.declarations {
                for identifier in declarator.id.get_binding_identifiers() {
                    ids.push(push_binding(
                        declarations,
                        source,
                        identifier,
                        kind,
                        declaration.span,
                        is_exported,
                        declaration.declare,
                    ));
                }
            }
            ids
        }
        Declaration::FunctionDeclaration(function) => function
            .id
            .as_ref()
            .map(|identifier| {
                vec![push_binding(
                    declarations,
                    source,
                    identifier,
                    DeclarationKind::Function,
                    function.span,
                    is_exported,
                    function.declare,
                )]
            })
            .unwrap_or_default(),
        Declaration::ClassDeclaration(class) => class
            .id
            .as_ref()
            .map(|identifier| {
                vec![push_binding(
                    declarations,
                    source,
                    identifier,
                    DeclarationKind::Class,
                    class.span,
                    is_exported,
                    class.declare,
                )]
            })
            .unwrap_or_default(),
        Declaration::TSTypeAliasDeclaration(declaration) => {
            vec![push_binding(
                declarations,
                source,
                &declaration.id,
                DeclarationKind::TypeAlias,
                declaration.span,
                is_exported,
                declaration.declare,
            )]
        }
        Declaration::TSInterfaceDeclaration(declaration) => {
            vec![push_binding(
                declarations,
                source,
                &declaration.id,
                DeclarationKind::Interface,
                declaration.span,
                is_exported,
                declaration.declare,
            )]
        }
        Declaration::TSEnumDeclaration(declaration) => {
            vec![push_binding(
                declarations,
                source,
                &declaration.id,
                DeclarationKind::Enum {
                    const_enum: declaration.r#const,
                },
                declaration.span,
                is_exported,
                declaration.declare,
            )]
        }
        Declaration::TSNamespaceDeclaration(declaration) => {
            vec![push_binding(
                declarations,
                source,
                &declaration.id,
                DeclarationKind::Namespace,
                declaration.span,
                is_exported,
                declaration.declare,
            )]
        }
        Declaration::TSImportEqualsDeclaration(declaration) => {
            vec![push_binding(
                declarations,
                source,
                &declaration.id,
                DeclarationKind::ImportEquals,
                declaration.span,
                is_exported,
                false,
            )]
        }
        Declaration::TSExternalModuleDeclaration(_) | Declaration::TSGlobalDeclaration(_) => {
            Vec::new()
        }
    }
}

pub(crate) fn push_binding(
    declarations: &mut Vec<TopLevelDeclaration>,
    source: &str,
    identifier: &BindingIdentifier<'_>,
    kind: DeclarationKind,
    declaration_span: Span,
    is_exported: bool,
    is_ambient: bool,
) -> DeclarationId {
    let id = DeclarationId::from_index(declarations.len());
    declarations.push(TopLevelDeclaration {
        id,
        name: identifier.name.as_str().to_owned(),
        kind,
        span: to_source_span(source, identifier.span),
        declaration_span: to_source_span(source, declaration_span),
        symbol: binding_symbol(identifier),
        is_exported,
        is_ambient,
    });
    id
}

pub(crate) fn mark_declarations_exported(
    declarations: &mut [TopLevelDeclaration],
    symbol_is_exported: impl Fn(SymbolId) -> bool,
) {
    for declaration in declarations {
        if let Some(symbol) = declaration.symbol {
            declaration.is_exported = symbol_is_exported(symbol);
        }
    }
}
