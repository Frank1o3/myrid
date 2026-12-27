//! Extraction of owned identifier references in source order.

use oxc_ast::AstKind;
use oxc_semantic::{ReferenceFlags as OxcReferenceFlags, Semantic};

use crate::helpers::owned_symbol_id;
use crate::helpers::to_source_span;
use crate::{
    LocalSymbol, Reference, ReferenceFlags, ReferenceId, SourceSpan, SymbolId, UnresolvedReference,
};

pub(crate) fn extract_references(
    source: &str,
    semantic: &Semantic<'_>,
    symbols: &mut [LocalSymbol],
) -> (Vec<Reference>, Vec<UnresolvedReference>) {
    struct Candidate {
        name: String,
        span: SourceSpan,
        symbol: Option<SymbolId>,
        flags: ReferenceFlags,
    }

    let mut candidates = Vec::new();
    let scoping = semantic.scoping();

    for node in semantic.nodes().iter() {
        let AstKind::IdentifierReference(identifier) = node.kind() else {
            continue;
        };
        let Some(oxc_reference_id) = identifier.reference_id.get() else {
            continue;
        };
        let reference = scoping.get_reference(oxc_reference_id);
        let symbol = reference.symbol_id().map(owned_symbol_id);
        candidates.push(Candidate {
            name: identifier.name.as_str().to_owned(),
            span: to_source_span(source, identifier.span),
            symbol,
            flags: convert_reference_flags(reference.flags()),
        });
    }

    candidates.sort_by_key(|candidate| (candidate.span.start, candidate.span.end));

    let mut references = Vec::with_capacity(candidates.len());
    let mut unresolved_references = Vec::new();

    for (index, candidate) in candidates.into_iter().enumerate() {
        let id = ReferenceId::from_index(index);
        let reference = Reference {
            id,
            name: candidate.name,
            span: candidate.span,
            symbol: candidate.symbol,
            flags: candidate.flags,
        };

        if let Some(symbol_id) = reference.symbol {
            if let Some(symbol) = symbols.get_mut(symbol_id.index()) {
                symbol.references.push(id);
            }
        } else {
            unresolved_references.push(UnresolvedReference {
                id,
                name: reference.name.clone(),
                span: reference.span,
                flags: reference.flags,
            });
        }

        references.push(reference);
    }

    (references, unresolved_references)
}

fn convert_reference_flags(flags: OxcReferenceFlags) -> ReferenceFlags {
    ReferenceFlags {
        read: flags.is_read(),
        write: flags.is_write(),
        is_type: flags.is_type(),
        value_as_type: flags.is_value_as_type(),
        namespace: flags.is_namespace(),
        member_write_target: flags.is_member_write_target(),
    }
}
