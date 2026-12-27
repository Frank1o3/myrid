//! Extraction of owned ESM import declarations.

use oxc_ast::ast::ImportDeclarationSpecifier;
use oxc_ast::ast::{ModuleDeclaration, Program};

use crate::helpers::{
    binding_symbol, module_export_name_string, string_literal_value, to_source_span,
};
use crate::{ImportDeclaration, ImportSpecifier, ImportSpecifierKind};

pub(crate) fn extract_imports(source: &str, program: &Program<'_>) -> Vec<ImportDeclaration> {
    let mut imports = Vec::new();

    for statement in &program.body {
        let Some(ModuleDeclaration::ImportDeclaration(declaration)) =
            statement.as_module_declaration()
        else {
            continue;
        };

        let declaration_is_type_only = declaration.import_kind.is_type();
        let mut specifiers = Vec::new();
        if let Some(oxc_specifiers) = &declaration.specifiers {
            for specifier in oxc_specifiers {
                let local = specifier.local();
                let (kind, imported, specifier_is_type_only) = match specifier {
                    ImportDeclarationSpecifier::ImportSpecifier(specifier) => (
                        ImportSpecifierKind::Named,
                        module_export_name_string(&specifier.imported),
                        specifier.import_kind.is_type(),
                    ),
                    ImportDeclarationSpecifier::ImportDefaultSpecifier(_) => {
                        (ImportSpecifierKind::Default, "default".to_owned(), false)
                    }
                    ImportDeclarationSpecifier::ImportNamespaceSpecifier(_) => {
                        (ImportSpecifierKind::Namespace, "*".to_owned(), false)
                    }
                };
                specifiers.push(ImportSpecifier {
                    kind,
                    imported,
                    local: local.name.as_str().to_owned(),
                    span: to_source_span(source, specifier_span(specifier)),
                    is_type_only: declaration_is_type_only || specifier_is_type_only,
                    symbol: binding_symbol(local),
                });
            }
        }

        imports.push(ImportDeclaration {
            span: to_source_span(source, declaration.span),
            source: string_literal_value(&declaration.source),
            is_type_only: declaration_is_type_only,
            specifiers,
        });
    }

    imports
}

fn specifier_span(specifier: &ImportDeclarationSpecifier<'_>) -> oxc_span::Span {
    match specifier {
        ImportDeclarationSpecifier::ImportSpecifier(specifier) => specifier.span,
        ImportDeclarationSpecifier::ImportDefaultSpecifier(specifier) => specifier.span,
        ImportDeclarationSpecifier::ImportNamespaceSpecifier(specifier) => specifier.span,
    }
}
