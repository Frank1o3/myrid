//! Owned module analysis model.

use std::fmt;

use serde::Serialize;

use crate::ModuleSideEffects;
use crate::{AnalysisDiagnostic, SourceKind, SourceSpan};

macro_rules! define_id {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
        pub struct $name(u32);

        impl $name {
            pub(crate) fn from_index(index: usize) -> Self {
                Self(index as u32)
            }

            /// Returns the zero-based index of this ID in its owning analysis collection.
            pub const fn index(self) -> usize {
                self.0 as usize
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(formatter, "{}", self.0)
            }
        }
    };
}

define_id!(
    /// Index of a [`LocalSymbol`] in [`ModuleAnalysis::symbols`].
    SymbolId
);
define_id!(
    /// Index of a [`TopLevelDeclaration`] in [`ModuleAnalysis::declarations`].
    DeclarationId
);
define_id!(
    /// Index of a [`Reference`] in [`ModuleAnalysis::references`].
    ReferenceId
);

/// The kind of a variable declaration.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize)]
pub enum VariableKind {
    /// `var`
    Var,
    /// `let`
    Let,
    /// `const`
    Const,
    /// `using`
    Using,
    /// `await using`
    AwaitUsing,
}

impl VariableKind {
    /// Returns the keyword used to introduce this variable kind.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Var => "var",
            Self::Let => "let",
            Self::Const => "const",
            Self::Using => "using",
            Self::AwaitUsing => "await using",
        }
    }
}

/// The declaration category of a local symbol or top-level declaration.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize)]
pub enum DeclarationKind {
    /// A variable binding, including destructured bindings.
    Variable(VariableKind),
    /// A function declaration or expression binding.
    Function,
    /// A class declaration or expression binding.
    Class,
    /// A TypeScript type alias.
    TypeAlias,
    /// A TypeScript interface.
    Interface,
    /// A TypeScript enum.
    Enum {
        /// Whether the enum was declared with `const`.
        const_enum: bool,
    },
    /// A TypeScript namespace or module declaration.
    Namespace,
    /// A standard ESM import binding.
    Import,
    /// A TypeScript `import x = ...` binding.
    ImportEquals,
    /// A function or method parameter binding.
    Parameter,
    /// A catch-clause parameter binding.
    CatchParameter,
    /// A type parameter or mapped-type key binding.
    TypeParameter,
    /// A member of a TypeScript enum.
    EnumMember,
    /// A binding that is not otherwise classified.
    Other,
}

impl DeclarationKind {
    /// Returns whether declarations of this kind exist purely in the type namespace.
    pub const fn is_type_only(self) -> bool {
        matches!(
            self,
            Self::TypeAlias | Self::Interface | Self::TypeParameter
        )
    }
}

/// The syntax category of an import specifier.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize)]
pub enum ImportSpecifierKind {
    /// `import name from "source"`
    Default,
    /// `import * as name from "source"`
    Namespace,
    /// `import { imported as local } from "source"`
    Named,
}

/// An owned import specifier binding.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ImportSpecifier {
    /// Default, namespace, or named specifier syntax.
    pub kind: ImportSpecifierKind,
    /// Imported export name. Default and namespace specifiers use `"default"` and `"*"`.
    pub imported: String,
    /// Local binding name.
    pub local: String,
    /// Source range of the specifier.
    pub span: SourceSpan,
    /// Whether the import binding exists only in the type namespace.
    pub is_type_only: bool,
    /// Local symbol bound by this specifier.
    pub symbol: Option<SymbolId>,
}

/// An owned ESM import declaration.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ImportDeclaration {
    /// Source range of the entire import declaration.
    pub span: SourceSpan,
    /// Module specifier text.
    pub source: String,
    /// Whether the declaration is `import type`.
    pub is_type_only: bool,
    /// Imported bindings. Empty for side-effect-only imports.
    pub specifiers: Vec<ImportSpecifier>,
}

/// The syntax category of an export entry.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize)]
pub enum ExportKind {
    /// `export const foo = ...` and other declarations exported inline.
    Declaration,
    /// `export { local as exported }`.
    Named,
    /// `export { imported as exported } from "source"`.
    Reexport,
    /// `export * from "source"` or `export * as name from "source"`.
    ExportAll,
    /// `export default ...`.
    Default,
    /// TypeScript `export = ...`.
    TsExportAssignment,
    /// TypeScript `export as namespace ...`.
    TsNamespaceExport,
}

/// An owned exported name or re-export entry.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Export {
    /// Source range of the exporting declaration or specifier.
    pub span: SourceSpan,
    /// Export syntax category.
    pub kind: ExportKind,
    /// Exported name, such as `"foo"`, `"default"`, or a namespace alias.
    ///
    /// This is `None` for wildcard exports and TypeScript export assignments.
    pub name: Option<String>,
    /// Local or imported name supplying the export, when applicable.
    pub local_name: Option<String>,
    /// Re-export source text, when applicable.
    pub source: Option<String>,
    /// Whether the export is type-only syntax.
    pub is_type_only: bool,
    /// Resolved local symbol supplied by this export, when applicable.
    pub symbol: Option<SymbolId>,
    /// Top-level declaration exported inline, when applicable.
    pub declaration: Option<DeclarationId>,
}

/// An owned top-level declaration binding in the module body.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct TopLevelDeclaration {
    /// Stable ID of this declaration in [`ModuleAnalysis::declarations`].
    pub id: DeclarationId,
    /// Bound identifier name.
    pub name: String,
    /// Declaration category.
    pub kind: DeclarationKind,
    /// Source range of the bound identifier.
    pub span: SourceSpan,
    /// Source range of the containing declaration statement.
    pub declaration_span: SourceSpan,
    /// Local symbol introduced by the declaration.
    pub symbol: Option<SymbolId>,
    /// Whether the declaration is exported, directly or by local name.
    pub is_exported: bool,
    /// Whether the declaration is ambient TypeScript syntax.
    pub is_ambient: bool,
}

/// An owned local symbol discovered by semantic analysis.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct LocalSymbol {
    /// Stable ID of this symbol in [`ModuleAnalysis::symbols`].
    pub id: SymbolId,
    /// Bound identifier name.
    pub name: String,
    /// Symbol declaration category.
    pub kind: DeclarationKind,
    /// Source range of the declaring identifier.
    pub span: SourceSpan,
    /// Source range of the AST node that declared the symbol.
    pub declaration_span: SourceSpan,
    /// Whether the symbol is bound in the module's root scope.
    pub is_top_level: bool,
    /// Whether the symbol is exported from the module.
    pub is_exported: bool,
    /// Whether the symbol is ambient TypeScript syntax.
    pub is_ambient: bool,
    /// Whether the symbol only exists in the type namespace.
    pub is_type_only: bool,
    /// Resolved references to this symbol in source order.
    pub references: Vec<ReferenceId>,
    /// Whether this symbol is a conservatively identified unused local declaration.
    pub is_unused: bool,
}

impl LocalSymbol {
    /// Returns the number of resolved references to this symbol.
    pub fn reference_count(&self) -> usize {
        self.references.len()
    }
}

/// Owned flags describing how an identifier reference is used.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq, Serialize)]
pub struct ReferenceFlags {
    /// The referenced value is read.
    pub read: bool,
    /// The referenced value is written.
    pub write: bool,
    /// The reference is used in a type definition or signature.
    pub is_type: bool,
    /// The reference carries Oxc's value-as-type flag, such as an unresolved `typeof` reference.
    ///
    /// Resolved references to value symbols are normalized by semantic analysis to type-only flags.
    pub value_as_type: bool,
    /// The reference must resolve to a namespace, module, or enum.
    pub namespace: bool,
    /// The reference is read as the object of a property modification target.
    pub member_write_target: bool,
}

impl ReferenceFlags {
    /// Returns whether the reference reads a value.
    pub const fn is_read(self) -> bool {
        self.read
    }

    /// Returns whether the reference writes a value.
    pub const fn is_write(self) -> bool {
        self.write
    }

    /// Returns whether the reference reads or writes a value.
    pub const fn is_value(self) -> bool {
        self.read || self.write
    }

    /// Returns whether the reference occurs in a type context.
    pub const fn is_type(self) -> bool {
        self.is_type
    }

    /// Returns whether this is a pure type reference.
    pub const fn is_type_only(self) -> bool {
        self.is_type
            && !self.read
            && !self.write
            && !self.value_as_type
            && !self.namespace
            && !self.member_write_target
    }
}

/// An owned identifier reference in the module.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Reference {
    /// Stable ID of this reference in [`ModuleAnalysis::references`].
    pub id: ReferenceId,
    /// Referenced identifier name.
    pub name: String,
    /// Source range of the identifier reference.
    pub span: SourceSpan,
    /// Resolved local symbol, or `None` for an unresolved/global reference.
    pub symbol: Option<SymbolId>,
    /// Read, write, and type usage flags.
    pub flags: ReferenceFlags,
}

impl Reference {
    /// Returns whether the reference resolved to a local symbol.
    pub const fn is_resolved(&self) -> bool {
        self.symbol.is_some()
    }

    /// Returns whether the reference did not resolve to a local symbol.
    pub const fn is_unresolved(&self) -> bool {
        self.symbol.is_none()
    }
}

/// An owned identifier reference that did not resolve to a module-local symbol.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct UnresolvedReference {
    /// ID of the corresponding entry in [`ModuleAnalysis::references`].
    pub id: ReferenceId,
    /// Referenced identifier name.
    pub name: String,
    /// Source range of the identifier reference.
    pub span: SourceSpan,
    /// Read, write, and type usage flags.
    pub flags: ReferenceFlags,
}

/// A conservatively identified unused local declaration.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct UnusedDeclaration {
    /// Symbol declared but not referenced.
    pub symbol: SymbolId,
    /// Declared identifier name.
    pub name: String,
    /// Declaration category.
    pub kind: DeclarationKind,
    /// Source range of the declaring identifier.
    pub span: SourceSpan,
    /// Source range of the containing declaration node.
    pub declaration_span: SourceSpan,
}

/// Owned result of analyzing a single module.
///
/// The model contains no borrowed Oxc AST nodes, parser references, or source lifetimes.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ModuleAnalysis {
    /// Source kind used to parse the module.
    pub source_kind: SourceKind,
    /// Source range of the complete module text.
    pub span: SourceSpan,
    /// Import declarations in source order.
    pub imports: Vec<ImportDeclaration>,
    /// Export entries in source order.
    pub exports: Vec<Export>,
    /// Top-level declaration bindings in source order.
    pub declarations: Vec<TopLevelDeclaration>,
    /// All local symbols in semantic creation order.
    pub symbols: Vec<LocalSymbol>,
    /// All identifier references in source order.
    pub references: Vec<Reference>,
    /// References that did not resolve to a module-local symbol.
    pub unresolved_references: Vec<UnresolvedReference>,
    /// Conservatively identified unused local declarations.
    pub unused_local_declarations: Vec<UnusedDeclaration>,
    /// Conservative effects observed while evaluating top-level module statements.
    pub side_effects: ModuleSideEffects,
    /// Non-fatal diagnostics produced while analyzing the module.
    pub diagnostics: Vec<AnalysisDiagnostic>,
}

impl ModuleAnalysis {
    /// Looks up a local symbol by ID.
    pub fn symbol(&self, id: SymbolId) -> Option<&LocalSymbol> {
        self.symbols.get(id.index())
    }

    /// Looks up a top-level declaration by ID.
    pub fn declaration(&self, id: DeclarationId) -> Option<&TopLevelDeclaration> {
        self.declarations.get(id.index())
    }

    /// Looks up a reference by ID.
    pub fn reference(&self, id: ReferenceId) -> Option<&Reference> {
        self.references.get(id.index())
    }

    /// Iterates over resolved references to a local symbol.
    pub fn references_to(&self, symbol: SymbolId) -> impl Iterator<Item = &Reference> + '_ {
        self.references
            .iter()
            .filter(move |reference| reference.symbol == Some(symbol))
    }

    /// Returns whether a local symbol is exported from this module.
    pub fn is_exported(&self, symbol: SymbolId) -> bool {
        self.symbol(symbol).is_some_and(|symbol| symbol.is_exported)
    }
}
