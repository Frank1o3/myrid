mod common;

use common::{analyze_ts, declaration, symbol};
use myrid_analysis::{
    DeclarationKind, ExportKind, ImportSpecifierKind, SourceLocation, VariableKind,
};

#[test]
fn extracts_default_namespace_named_type_and_side_effect_imports() {
    let source = "\
import defaultExport from \"./default\";
import * as namespace from \"./namespace\";
import { alpha, beta as renamed, \"string-name\" as stringNamed, type TypeOnly } from \"./named\";
import type { WholeType, OtherType as AliasType } from \"./types\";
import \"./side-effect\";
import equals = require(\"legacy\");
";
    let analysis = analyze_ts(source);

    assert_eq!(analysis.imports.len(), 5);
    assert_eq!(analysis.declarations.len(), 1);
    assert_eq!(
        declaration(&analysis, "equals").kind,
        DeclarationKind::ImportEquals
    );

    let default_import = &analysis.imports[0];
    assert_eq!(default_import.source, "./default");
    assert!(!default_import.is_type_only);
    assert_eq!(
        default_import.span.start_location,
        SourceLocation { line: 1, column: 1 }
    );
    assert_eq!(default_import.specifiers.len(), 1);
    let specifier = &default_import.specifiers[0];
    assert_eq!(specifier.kind, ImportSpecifierKind::Default);
    assert_eq!(specifier.imported, "default");
    assert_eq!(specifier.local, "defaultExport");
    assert!(!specifier.is_type_only);
    assert_eq!(specifier.span.start, source.find("defaultExport").unwrap());
    assert_eq!(
        specifier.symbol,
        Some(symbol(&analysis, "defaultExport").id)
    );

    let namespace_import = &analysis.imports[1];
    assert_eq!(namespace_import.source, "./namespace");
    let specifier = &namespace_import.specifiers[0];
    assert_eq!(specifier.kind, ImportSpecifierKind::Namespace);
    assert_eq!(specifier.imported, "*");
    assert_eq!(specifier.local, "namespace");
    assert_eq!(specifier.symbol, Some(symbol(&analysis, "namespace").id));

    let named_import = &analysis.imports[2];
    assert_eq!(named_import.source, "./named");
    assert!(!named_import.is_type_only);
    assert_eq!(named_import.specifiers.len(), 4);
    assert_eq!(named_import.specifiers[0].kind, ImportSpecifierKind::Named);
    assert_eq!(named_import.specifiers[0].imported, "alpha");
    assert_eq!(named_import.specifiers[0].local, "alpha");
    assert!(!named_import.specifiers[0].is_type_only);
    assert_eq!(named_import.specifiers[1].imported, "beta");
    assert_eq!(named_import.specifiers[1].local, "renamed");
    assert_eq!(named_import.specifiers[2].imported, "string-name");
    assert_eq!(named_import.specifiers[2].local, "stringNamed");
    assert_eq!(named_import.specifiers[3].imported, "TypeOnly");
    assert_eq!(named_import.specifiers[3].local, "TypeOnly");
    assert!(named_import.specifiers[3].is_type_only);

    let type_import = &analysis.imports[3];
    assert_eq!(type_import.source, "./types");
    assert!(type_import.is_type_only);
    assert_eq!(type_import.specifiers.len(), 2);
    assert_eq!(type_import.specifiers[0].imported, "WholeType");
    assert!(type_import.specifiers[0].is_type_only);
    assert_eq!(type_import.specifiers[1].imported, "OtherType");
    assert_eq!(type_import.specifiers[1].local, "AliasType");
    assert!(type_import.specifiers[1].is_type_only);

    for name in [
        "alpha",
        "renamed",
        "stringNamed",
        "TypeOnly",
        "WholeType",
        "AliasType",
    ] {
        let imported_symbol = symbol(&analysis, name);
        assert_eq!(imported_symbol.kind, DeclarationKind::Import);
        assert!(imported_symbol.is_top_level);
        assert!(!imported_symbol.is_unused);
    }
    assert!(symbol(&analysis, "WholeType").is_type_only);
    assert!(symbol(&analysis, "TypeOnly").is_type_only);

    let side_effect_import = &analysis.imports[4];
    assert_eq!(side_effect_import.source, "./side-effect");
    assert!(side_effect_import.specifiers.is_empty());
    assert_eq!(
        side_effect_import.span.start_location,
        SourceLocation { line: 5, column: 1 }
    );
}

#[test]
fn extracts_inline_local_and_default_exports() {
    let source = "\
const alpha = 1;
const beta = 2;
function gamma() { return alpha + beta; }
type Shape = { x: number };
export { alpha, beta as renamedBeta, type Shape };
export const delta = 4;
export function epsilon() {}
export class Zeta {}
export interface Eta {}
export enum Theta { One }
export type Iota = string;
export default gamma;
";
    let analysis = analyze_ts(source);

    assert_eq!(analysis.exports.len(), 10);
    let exports = &analysis.exports;

    let alpha_export = &exports[0];
    assert_eq!(alpha_export.kind, ExportKind::Named);
    assert_eq!(alpha_export.name.as_deref(), Some("alpha"));
    assert_eq!(alpha_export.local_name.as_deref(), Some("alpha"));
    assert_eq!(alpha_export.source, None);
    assert!(!alpha_export.is_type_only);
    assert_eq!(alpha_export.symbol, Some(symbol(&analysis, "alpha").id));
    assert_eq!(alpha_export.declaration, None);
    assert_eq!(alpha_export.span.start, source.find("alpha,").unwrap());
    assert!(symbol(&analysis, "alpha").is_exported);
    assert!(declaration(&analysis, "alpha").is_exported);

    let beta_export = &exports[1];
    assert_eq!(beta_export.kind, ExportKind::Named);
    assert_eq!(beta_export.name.as_deref(), Some("renamedBeta"));
    assert_eq!(beta_export.local_name.as_deref(), Some("beta"));
    assert_eq!(beta_export.symbol, Some(symbol(&analysis, "beta").id));
    assert!(symbol(&analysis, "beta").is_exported);
    assert!(declaration(&analysis, "beta").is_exported);

    let shape_export = &exports[2];
    assert_eq!(shape_export.kind, ExportKind::Named);
    assert_eq!(shape_export.name.as_deref(), Some("Shape"));
    assert_eq!(shape_export.local_name.as_deref(), Some("Shape"));
    assert!(shape_export.is_type_only);
    assert_eq!(shape_export.symbol, Some(symbol(&analysis, "Shape").id));
    assert!(declaration(&analysis, "Shape").is_exported);

    let expected_inline = [
        (
            "delta",
            DeclarationKind::Variable(VariableKind::Const),
            false,
        ),
        ("epsilon", DeclarationKind::Function, false),
        ("Zeta", DeclarationKind::Class, false),
        ("Eta", DeclarationKind::Interface, true),
        ("Theta", DeclarationKind::Enum { const_enum: false }, false),
        ("Iota", DeclarationKind::TypeAlias, true),
    ];
    for (offset, (name, expected_kind, is_type_only)) in expected_inline.into_iter().enumerate() {
        let export = &exports[3 + offset];
        assert_eq!(export.kind, ExportKind::Declaration);
        assert_eq!(export.name.as_deref(), Some(name));
        assert_eq!(export.local_name.as_deref(), Some(name));
        assert_eq!(export.is_type_only, is_type_only);
        let declared = declaration(&analysis, name);
        assert_eq!(export.symbol, Some(symbol(&analysis, name).id));
        assert_eq!(export.declaration, Some(declared.id));
        assert!(declared.is_exported);
        assert!(symbol(&analysis, name).is_exported);
        assert!(!symbol(&analysis, name).is_unused);
        assert_eq!(declared.kind, expected_kind);
    }

    let default_export = &exports[9];
    assert_eq!(default_export.kind, ExportKind::Default);
    assert_eq!(default_export.name.as_deref(), Some("default"));
    assert_eq!(default_export.local_name.as_deref(), Some("gamma"));
    assert_eq!(default_export.source, None);
    assert!(!default_export.is_type_only);
    assert_eq!(default_export.symbol, Some(symbol(&analysis, "gamma").id));
    assert_eq!(default_export.declaration, None);
    assert!(symbol(&analysis, "gamma").is_exported);
    assert!(declaration(&analysis, "gamma").is_exported);
    assert_eq!(
        default_export.span.start_location,
        SourceLocation {
            line: 12,
            column: 1
        }
    );
}

#[test]
fn extracts_default_declarations_and_anonymous_default_exports() {
    let named = analyze_ts("export default function namedDefault() {}\n");
    assert_eq!(named.exports.len(), 1);
    let export = &named.exports[0];
    assert_eq!(export.kind, ExportKind::Default);
    assert_eq!(export.name.as_deref(), Some("default"));
    assert_eq!(export.local_name.as_deref(), Some("namedDefault"));
    assert_eq!(export.symbol, Some(symbol(&named, "namedDefault").id));
    assert_eq!(
        export.declaration,
        Some(declaration(&named, "namedDefault").id)
    );
    assert!(declaration(&named, "namedDefault").is_exported);

    let class = analyze_ts("export default class NamedClass {}\n");
    assert_eq!(class.exports[0].kind, ExportKind::Default);
    assert_eq!(class.exports[0].local_name.as_deref(), Some("NamedClass"));
    assert_eq!(
        class.exports[0].declaration,
        Some(declaration(&class, "NamedClass").id)
    );
    assert_eq!(
        declaration(&class, "NamedClass").kind,
        DeclarationKind::Class
    );
    assert!(declaration(&class, "NamedClass").is_exported);

    let interface = analyze_ts("export default interface NamedInterface {}\n");
    assert_eq!(interface.exports[0].kind, ExportKind::Default);
    assert_eq!(interface.exports[0].name.as_deref(), Some("default"));
    assert_eq!(
        interface.exports[0].local_name.as_deref(),
        Some("NamedInterface")
    );
    assert!(interface.exports[0].is_type_only);
    assert_eq!(
        interface.exports[0].declaration,
        Some(declaration(&interface, "NamedInterface").id)
    );

    let expression = analyze_ts("export default function () {}\n");
    assert_eq!(expression.exports.len(), 1);
    assert_eq!(expression.exports[0].kind, ExportKind::Default);
    assert_eq!(expression.exports[0].name.as_deref(), Some("default"));
    assert_eq!(expression.exports[0].local_name, None);
    assert_eq!(expression.exports[0].symbol, None);
    assert_eq!(expression.exports[0].declaration, None);

    let value = analyze_ts("export default 42;\n");
    assert_eq!(value.exports[0].name.as_deref(), Some("default"));
    assert_eq!(value.exports[0].local_name, None);
    assert_eq!(value.exports[0].symbol, None);
}

#[test]
fn extracts_reexports_export_all_and_type_only_exports() {
    let source = "\
export { reexported, original as renamed } from \"./other\";
export type { RemoteType, OtherType as AliasType } from \"./types\";
export * from \"./wildcard\";
export * as namespaceReexport from \"./namespace\";
export type * as typeNamespace from \"./type-namespace\";
";
    let analysis = analyze_ts(source);

    assert_eq!(analysis.exports.len(), 7);
    let exports = &analysis.exports;

    assert_eq!(exports[0].kind, ExportKind::Reexport);
    assert_eq!(exports[0].name.as_deref(), Some("reexported"));
    assert_eq!(exports[0].local_name.as_deref(), Some("reexported"));
    assert_eq!(exports[0].source.as_deref(), Some("./other"));
    assert!(!exports[0].is_type_only);
    assert_eq!(exports[0].symbol, None);
    assert_eq!(exports[0].declaration, None);
    assert_eq!(exports[0].span.start, source.find("reexported").unwrap());

    assert_eq!(exports[1].kind, ExportKind::Reexport);
    assert_eq!(exports[1].name.as_deref(), Some("renamed"));
    assert_eq!(exports[1].local_name.as_deref(), Some("original"));
    assert_eq!(exports[1].source.as_deref(), Some("./other"));

    assert_eq!(exports[2].kind, ExportKind::Reexport);
    assert_eq!(exports[2].name.as_deref(), Some("RemoteType"));
    assert_eq!(exports[2].source.as_deref(), Some("./types"));
    assert!(exports[2].is_type_only);
    assert_eq!(exports[3].name.as_deref(), Some("AliasType"));
    assert_eq!(exports[3].local_name.as_deref(), Some("OtherType"));
    assert!(exports[3].is_type_only);

    assert_eq!(exports[4].kind, ExportKind::ExportAll);
    assert_eq!(exports[4].name, None);
    assert_eq!(exports[4].local_name, None);
    assert_eq!(exports[4].source.as_deref(), Some("./wildcard"));
    assert!(!exports[4].is_type_only);

    assert_eq!(exports[5].kind, ExportKind::ExportAll);
    assert_eq!(exports[5].name.as_deref(), Some("namespaceReexport"));
    assert_eq!(exports[5].source.as_deref(), Some("./namespace"));
    assert!(!exports[5].is_type_only);

    assert_eq!(exports[6].kind, ExportKind::ExportAll);
    assert_eq!(exports[6].name.as_deref(), Some("typeNamespace"));
    assert_eq!(exports[6].source.as_deref(), Some("./type-namespace"));
    assert!(exports[6].is_type_only);

    // Remote names do not create local symbols or local references.
    assert_eq!(analysis.symbols.len(), 0);
    assert!(analysis.references.is_empty());
    assert!(analysis.unresolved_references.is_empty());
}

#[test]
fn marks_symbols_exported_by_local_export_and_export_assignment() {
    let source = "\
const value = 1;
export { value as default };
";
    let analysis = analyze_ts(source);
    assert_eq!(analysis.exports.len(), 1);
    let export = &analysis.exports[0];
    assert_eq!(export.kind, ExportKind::Named);
    assert_eq!(export.name.as_deref(), Some("default"));
    assert_eq!(export.local_name.as_deref(), Some("value"));
    assert_eq!(export.symbol, Some(symbol(&analysis, "value").id));
    assert!(symbol(&analysis, "value").is_exported);

    let assignment = analyze_ts("const exported = 1;\nexport = exported;\n");
    assert_eq!(assignment.exports.len(), 1);
    let export = &assignment.exports[0];
    assert_eq!(export.kind, ExportKind::TsExportAssignment);
    assert_eq!(export.name, None);
    assert_eq!(export.local_name.as_deref(), Some("exported"));
    assert_eq!(export.symbol, Some(symbol(&assignment, "exported").id));
    assert!(symbol(&assignment, "exported").is_exported);

    let namespace = analyze_ts("export as namespace MyNamespace;\n");
    assert_eq!(namespace.exports.len(), 1);
    let export = &namespace.exports[0];
    assert_eq!(export.kind, ExportKind::TsNamespaceExport);
    assert_eq!(export.name.as_deref(), Some("MyNamespace"));
    assert_eq!(export.local_name, None);
    assert_eq!(export.source, None);
    assert_eq!(export.symbol, None);
}

#[test]
fn locates_unicode_declarations_and_references_in_owned_spans() {
    let source = "\
const café = \"αβ\";
const used = café + \"😀\";
";
    let analysis = analyze_ts(source);

    let declaration = declaration(&analysis, "café");
    assert_eq!(declaration.span.start, source.find("café").unwrap());
    assert_eq!(declaration.span.end, declaration.span.start + "café".len());
    assert_eq!(
        declaration.span.start_location,
        SourceLocation { line: 1, column: 7 }
    );
    assert_eq!(
        declaration.span.end_location,
        SourceLocation {
            line: 1,
            column: 11
        }
    );

    let reference = analysis
        .references_to(declaration.symbol.unwrap())
        .next()
        .expect("reference to café");
    assert_eq!(
        reference.span.start_location,
        SourceLocation {
            line: 2,
            column: 14
        }
    );
    assert_eq!(
        reference.span.end_location,
        SourceLocation {
            line: 2,
            column: 18
        }
    );
    assert_eq!(reference.span.end - reference.span.start, "café".len());
}
