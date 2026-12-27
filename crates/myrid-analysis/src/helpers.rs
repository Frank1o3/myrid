//! Small conversions shared by the extraction modules.

use oxc_ast::ast::{BindingIdentifier, ModuleExportName, StringLiteral};
use oxc_semantic::SymbolId as OxcSymbolId;
use oxc_span::Span;

use crate::{SourceSpan, SymbolId, source_span};

pub(crate) fn to_source_span(source: &str, span: Span) -> SourceSpan {
    source_span(source, span.start as usize, span.end as usize)
}

pub(crate) fn owned_symbol_id(id: OxcSymbolId) -> SymbolId {
    SymbolId::from_index(id.index())
}

pub(crate) fn binding_symbol(identifier: &BindingIdentifier<'_>) -> Option<SymbolId> {
    identifier.symbol_id.get().map(owned_symbol_id)
}

pub(crate) fn string_literal_value(literal: &StringLiteral<'_>) -> String {
    match literal.value.as_str() {
        Some(value) => value.to_owned(),
        None => String::from_utf8_lossy(literal.value.as_bytes()).into_owned(),
    }
}

pub(crate) fn module_export_name_string(name: &ModuleExportName<'_>) -> String {
    name.name().as_str().to_owned()
}
