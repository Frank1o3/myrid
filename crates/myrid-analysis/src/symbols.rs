//! Extraction of owned local symbol metadata from Oxc semantic data.

use oxc_ast::AstKind;
use oxc_semantic::{AstNodes, NodeId, Semantic, SymbolFlags, SymbolId as OxcSymbolId};
use oxc_span::GetSpan;

use crate::helpers::to_source_span;
use crate::{DeclarationKind, LocalSymbol, SymbolId, VariableKind};

pub(crate) struct SymbolMetadata {
    pub(crate) is_unused_candidate: bool,
}

pub(crate) fn extract_symbols(
    source: &str,
    semantic: &Semantic<'_>,
) -> (Vec<LocalSymbol>, Vec<SymbolMetadata>) {
    let scoping = semantic.scoping();
    let nodes = semantic.nodes();
    let root_scope_id = scoping.root_scope_id();
    let mut symbols = Vec::with_capacity(scoping.symbols_len());
    let mut metadata = Vec::with_capacity(scoping.symbols_len());

    for oxc_id in scoping.symbol_ids() {
        let id = SymbolId::from_index(oxc_id.index());
        let flags = scoping.symbol_flags(oxc_id);
        let declaration_node_id = scoping.symbol_declaration(oxc_id);
        let declaration_ast_kind = nodes.get_node(declaration_node_id).kind();
        let kind = classify_symbol_kind(declaration_node_id, declaration_ast_kind, flags, nodes);
        let is_ambient = flags.is_ambient();
        let is_type_only = flags.is_type() && !flags.is_value();
        let is_unused_candidate = is_unused_candidate(
            oxc_id,
            flags,
            kind,
            declaration_ast_kind,
            scoping,
            is_ambient,
        );

        symbols.push(LocalSymbol {
            id,
            name: scoping.symbol_name(oxc_id).to_owned(),
            kind,
            span: to_source_span(source, scoping.symbol_span(oxc_id)),
            declaration_span: to_source_span(source, declaration_ast_kind.span()),
            is_top_level: scoping.symbol_scope_id(oxc_id) == root_scope_id,
            is_exported: false,
            is_ambient,
            is_type_only,
            references: Vec::new(),
            is_unused: false,
        });
        metadata.push(SymbolMetadata {
            is_unused_candidate,
        });
    }

    (symbols, metadata)
}

fn classify_symbol_kind(
    declaration_node_id: NodeId,
    ast_kind: AstKind<'_>,
    flags: SymbolFlags,
    nodes: &AstNodes<'_>,
) -> DeclarationKind {
    match ast_kind {
        AstKind::FormalParameter(_) | AstKind::FormalParameterRest(_) => DeclarationKind::Parameter,
        AstKind::CatchParameter(_) => DeclarationKind::CatchParameter,
        AstKind::TSTypeParameter(_) | AstKind::TSMappedType(_) => DeclarationKind::TypeParameter,
        AstKind::TSEnumMember(_) => DeclarationKind::EnumMember,
        AstKind::ImportSpecifier(_)
        | AstKind::ImportDefaultSpecifier(_)
        | AstKind::ImportNamespaceSpecifier(_) => DeclarationKind::Import,
        AstKind::TSImportEqualsDeclaration(_) => DeclarationKind::ImportEquals,
        AstKind::TSTypeAliasDeclaration(_) => DeclarationKind::TypeAlias,
        AstKind::TSInterfaceDeclaration(_) => DeclarationKind::Interface,
        AstKind::TSEnumDeclaration(declaration) => DeclarationKind::Enum {
            const_enum: declaration.r#const,
        },
        AstKind::TSNamespaceDeclaration(_) => DeclarationKind::Namespace,
        AstKind::Function(_) => DeclarationKind::Function,
        AstKind::Class(_) => DeclarationKind::Class,
        AstKind::VariableDeclarator(_) | AstKind::VariableDeclaration(_) => {
            if let AstKind::VariableDeclaration(declaration) = ast_kind {
                DeclarationKind::Variable(map_variable_declaration_kind(declaration.kind))
            } else if let AstKind::VariableDeclaration(declaration) =
                nodes.parent_kind(declaration_node_id)
            {
                DeclarationKind::Variable(map_variable_declaration_kind(declaration.kind))
            } else {
                DeclarationKind::Variable(variable_kind_from_flags(flags))
            }
        }
        _ => classify_from_flags(flags),
    }
}

fn classify_from_flags(flags: SymbolFlags) -> DeclarationKind {
    if flags.is_type_parameter() {
        DeclarationKind::TypeParameter
    } else if flags.is_catch_variable() {
        DeclarationKind::CatchParameter
    } else if flags.is_enum_member() {
        DeclarationKind::EnumMember
    } else if flags.is_import() {
        DeclarationKind::Import
    } else if flags.is_type_alias() {
        DeclarationKind::TypeAlias
    } else if flags.is_interface() {
        DeclarationKind::Interface
    } else if flags.is_enum() {
        DeclarationKind::Enum {
            const_enum: flags.is_const_enum(),
        }
    } else if flags.is_namespace_module() || flags.is_value_module() {
        DeclarationKind::Namespace
    } else if flags.is_function() {
        DeclarationKind::Function
    } else if flags.is_class() {
        DeclarationKind::Class
    } else if flags.is_variable() {
        DeclarationKind::Variable(variable_kind_from_flags(flags))
    } else {
        DeclarationKind::Other
    }
}

pub(crate) fn map_variable_declaration_kind(
    kind: oxc_ast::ast::VariableDeclarationKind,
) -> VariableKind {
    match kind {
        oxc_ast::ast::VariableDeclarationKind::Var => VariableKind::Var,
        oxc_ast::ast::VariableDeclarationKind::Let => VariableKind::Let,
        oxc_ast::ast::VariableDeclarationKind::Const => VariableKind::Const,
        oxc_ast::ast::VariableDeclarationKind::Using => VariableKind::Using,
        oxc_ast::ast::VariableDeclarationKind::AwaitUsing => VariableKind::AwaitUsing,
    }
}

fn variable_kind_from_flags(flags: SymbolFlags) -> VariableKind {
    if flags.is_const_variable() {
        VariableKind::Const
    } else if flags.is_function_scoped_declaration() {
        VariableKind::Var
    } else if flags.contains(SymbolFlags::BlockScopedVariable) {
        VariableKind::Let
    } else {
        VariableKind::Var
    }
}

fn is_unused_candidate(
    oxc_id: OxcSymbolId,
    flags: SymbolFlags,
    kind: DeclarationKind,
    ast_kind: AstKind<'_>,
    scoping: &oxc_semantic::Scoping,
    is_ambient: bool,
) -> bool {
    let unsupported_kind = matches!(
        kind,
        DeclarationKind::Parameter
            | DeclarationKind::CatchParameter
            | DeclarationKind::TypeParameter
            | DeclarationKind::EnumMember
            | DeclarationKind::Import
            | DeclarationKind::ImportEquals
            | DeclarationKind::Other
    );
    let is_class_expression = matches!(ast_kind, AstKind::Class(class) if class.is_expression());
    let is_unique = scoping.symbol_redeclarations(oxc_id).is_empty()
        && scoping.symbol_declarations(oxc_id).take(2).count() == 1;

    !unsupported_kind
        && !flags.is_import()
        && !flags.is_type_parameter()
        && !flags.is_catch_variable()
        && !flags.contains(SymbolFlags::FunctionExpression)
        && !is_ambient
        && !is_class_expression
        && is_unique
        && scoping.get_resolved_reference_ids(oxc_id).is_empty()
}
