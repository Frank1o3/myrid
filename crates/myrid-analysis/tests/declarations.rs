mod common;

use common::{analyze_js, analyze_jsx, analyze_ts, analyze_tsx, declaration, symbol};
use myrid_analysis::{
    DeclarationKind, ReferenceFlags, SourceKind, SourceLocation, VariableKind, analyze_module,
};

#[test]
fn extracts_top_level_declarations_and_symbol_metadata() {
    let source = "\
const answer = 42;
let { alpha, beta: renamed } = { alpha: 1, beta: 2 };
var legacy = answer;
function greet(name: string): string { return name; }
class Widget { field = 1; }
type Pair = [number, string];
interface Named { name: string; }
enum Color { Red, Blue }
namespace Space { export const inner = 1; }
const used = answer + legacy;
";
    let analysis = analyze_ts(source);

    let expected = [
        (
            "answer",
            DeclarationKind::Variable(VariableKind::Const),
            false,
        ),
        ("alpha", DeclarationKind::Variable(VariableKind::Let), false),
        (
            "renamed",
            DeclarationKind::Variable(VariableKind::Let),
            false,
        ),
        (
            "legacy",
            DeclarationKind::Variable(VariableKind::Var),
            false,
        ),
        ("greet", DeclarationKind::Function, false),
        ("Widget", DeclarationKind::Class, false),
        ("Pair", DeclarationKind::TypeAlias, false),
        ("Named", DeclarationKind::Interface, false),
        ("Color", DeclarationKind::Enum { const_enum: false }, false),
        ("Space", DeclarationKind::Namespace, false),
        (
            "used",
            DeclarationKind::Variable(VariableKind::Const),
            false,
        ),
    ];

    assert_eq!(analysis.declarations.len(), expected.len());
    for (index, (name, kind, is_ambient)) in expected.into_iter().enumerate() {
        let declaration = &analysis.declarations[index];
        assert_eq!(declaration.id.index(), index);
        assert_eq!(declaration.name, name);
        assert_eq!(declaration.kind, kind);
        assert!(!declaration.is_exported);
        assert_eq!(declaration.is_ambient, is_ambient);
        assert_eq!(analysis.declaration(declaration.id), Some(declaration));

        let bound_symbol = declaration
            .symbol
            .expect("declaration should bind a symbol");
        let symbol = analysis.symbol(bound_symbol).expect("symbol should exist");
        assert_eq!(symbol.name, name);
        assert_eq!(symbol.kind, kind);
        assert_eq!(symbol.span, declaration.span);
        assert!(symbol.is_top_level);
        assert!(!symbol.is_exported);
        assert_eq!(symbol.is_ambient, is_ambient);
        assert_eq!(
            symbol.is_type_only,
            matches!(
                kind,
                DeclarationKind::TypeAlias
                    | DeclarationKind::Interface
                    | DeclarationKind::TypeParameter
            )
        );
    }

    let answer = declaration(&analysis, "answer");
    assert_eq!(answer.span.start, source.find("answer").unwrap());
    assert_eq!(answer.span.end, answer.span.start + "answer".len());
    assert_eq!(
        answer.span.start_location,
        SourceLocation { line: 1, column: 7 }
    );
    assert_eq!(
        answer.declaration_span.start_location,
        SourceLocation { line: 1, column: 1 }
    );
    assert!(answer.declaration_span.end >= answer.span.end);

    let greet = declaration(&analysis, "greet");
    assert_eq!(
        greet.span.start_location,
        SourceLocation {
            line: 4,
            column: 10
        }
    );

    // TypeScript symbols inside a namespace are local, not top-level declarations.
    let inner = symbol(&analysis, "inner");
    assert!(!inner.is_top_level);
    assert_eq!(inner.kind, DeclarationKind::Variable(VariableKind::Const));
}

#[test]
fn extracts_interfaces_type_aliases_enums_and_import_equals_symbols() {
    let source = "\
import fs = require(\"fs\");
type LocalAlias<T> = { value: T };
interface LocalInterface { value: number }
enum LocalEnum { One }
const enum LocalConstEnum { Two }
";
    let analysis = analyze_ts(source);

    assert_eq!(
        declaration(&analysis, "fs").kind,
        DeclarationKind::ImportEquals
    );
    assert_eq!(
        declaration(&analysis, "LocalAlias").kind,
        DeclarationKind::TypeAlias
    );
    assert_eq!(
        declaration(&analysis, "LocalInterface").kind,
        DeclarationKind::Interface
    );
    assert_eq!(
        declaration(&analysis, "LocalEnum").kind,
        DeclarationKind::Enum { const_enum: false }
    );
    assert_eq!(
        declaration(&analysis, "LocalConstEnum").kind,
        DeclarationKind::Enum { const_enum: true }
    );

    assert!(!symbol(&analysis, "T").is_top_level);
    assert_eq!(symbol(&analysis, "T").kind, DeclarationKind::TypeParameter);
    assert_eq!(symbol(&analysis, "One").kind, DeclarationKind::EnumMember);
    assert_eq!(symbol(&analysis, "Two").kind, DeclarationKind::EnumMember);
}

#[test]
fn extracts_local_references_and_unresolved_globals() {
    let source = "\
const count = 0;
let total = 1;
total += count;
const doubled = count * 2;
function read(value: number) { return value + total; }
class Box {}
type Alias = Box;
type CountType = typeof count;
const instance = new Box();
const obj = { count };
obj.count = 3;
console.log(Math.max(1, 2));
const values: Array<number> = [];
";
    let analysis = analyze_ts(source);

    assert_eq!(analysis.source_kind, SourceKind::TypeScript);
    assert_eq!(
        analysis.symbol(symbol(&analysis, "count").id),
        Some(symbol(&analysis, "count"))
    );
    assert!(!analysis.is_exported(symbol(&analysis, "count").id));

    let count = symbol(&analysis, "count");
    assert_eq!(count.reference_count(), 4);
    let count_references = analysis.references_to(count.id).collect::<Vec<_>>();
    assert_eq!(count_references.len(), 4);
    assert!(
        count_references
            .iter()
            .all(|reference| reference.symbol == Some(count.id))
    );
    assert_eq!(
        count_references
            .iter()
            .filter(|reference| reference.flags.is_read())
            .count(),
        3
    );
    assert!(
        count_references
            .iter()
            .all(|reference| !reference.flags.is_write())
    );
    assert!(
        count_references
            .windows(2)
            .all(|pair| pair[0].span.start < pair[1].span.start)
    );

    // `total += count` is a read/write reference.
    let total = symbol(&analysis, "total");
    let total_references = analysis.references_to(total.id).collect::<Vec<_>>();
    assert_eq!(total_references.len(), 2);
    let write_reference = total_references
        .iter()
        .find(|reference| reference.span.start == source.find("total +=").unwrap())
        .expect("compound assignment reference");
    assert!(write_reference.flags.is_read());
    assert!(write_reference.flags.is_write());

    // Parameter references resolve to parameter symbols and are not unused locals.
    let value = symbol(&analysis, "value");
    assert_eq!(value.kind, DeclarationKind::Parameter);
    assert_eq!(value.reference_count(), 1);
    assert!(!value.is_unused);

    // Type-position references to classes are type-only, while `new Box()` is a value read.
    let box_symbol = symbol(&analysis, "Box");
    let box_references = analysis.references_to(box_symbol.id).collect::<Vec<_>>();
    assert_eq!(box_references.len(), 2);
    let type_reference = box_references
        .iter()
        .find(|reference| reference.flags.is_type())
        .expect("type reference to Box");
    assert!(type_reference.flags.is_type_only());
    assert!(!type_reference.flags.is_value());
    let value_reference = box_references
        .iter()
        .find(|reference| !reference.flags.is_type())
        .expect("value reference to Box");
    assert!(value_reference.flags.is_read());

    // `typeof count` resolves to a type-only reference to the value symbol.
    let count_type_reference = analysis
        .references_to(count.id)
        .find(|reference| reference.span.start == source.find("typeof count").unwrap() + 7)
        .expect("typeof reference to count");
    assert_eq!(count_type_reference.name, "count");
    assert!(count_type_reference.flags.is_type());
    assert!(count_type_reference.flags.is_type_only());
    assert!(!count_type_reference.flags.is_value());

    // Member assignment target flags are exposed for the object reference.
    let obj = symbol(&analysis, "obj");
    let obj_references = analysis.references_to(obj.id).collect::<Vec<_>>();
    assert_eq!(obj_references.len(), 1);
    assert!(obj_references[0].flags.member_write_target);

    // References are sorted in source order and include unresolved/global names.
    assert!(
        analysis
            .references
            .windows(2)
            .all(|pair| pair[0].span.start <= pair[1].span.start)
    );
    let unresolved_names = analysis
        .unresolved_references
        .iter()
        .map(|reference| reference.name.as_str())
        .collect::<Vec<_>>();
    assert_eq!(unresolved_names, ["console", "Math", "Array"]);
    for unresolved in &analysis.unresolved_references {
        let reference = analysis.reference(unresolved.id).expect("reference entry");
        assert_eq!(reference.symbol, None);
        assert!(reference.is_unresolved());
        assert_eq!(reference.name, unresolved.name);
        assert_eq!(reference.span, unresolved.span);
    }
    let array_reference = analysis
        .unresolved_references
        .iter()
        .find(|reference| reference.name == "Array")
        .unwrap();
    assert!(array_reference.flags.is_type());
    assert!(array_reference.flags.is_type_only());
}

#[test]
fn identifies_conservatively_unused_local_declarations() {
    let source = "\
import { imported } from \"./dep\";
export const exportedValue = 1;
export { namedExport };
const namedExport = 2;
const used = exportedValue + 1;
function helper() { return used; }
const unusedLocal = 1;
function unusedFunction() {}
type UnusedType = string;
interface UnusedInterface {}
const fn = function innerName() { return 1; };
const cls = class InnerClass {};
function withParams<T>(param: number, unusedParam: number) {
  const localUnused = param;
  try {
    return unusedParam;
  } catch (error) {
    return error;
  }
}
declare const ambientValue: number;
var duplicated = 1;
var duplicated = 2;
export default function defaultExported() {}
";
    let analysis = analyze_ts(source);

    let unused_names = analysis
        .unused_local_declarations
        .iter()
        .map(|declaration| declaration.name.as_str())
        .collect::<Vec<_>>();
    assert_eq!(
        unused_names,
        [
            "helper",
            "unusedLocal",
            "unusedFunction",
            "UnusedType",
            "UnusedInterface",
            "fn",
            "cls",
            "withParams",
            "localUnused",
        ]
    );

    let unused_local = symbol(&analysis, "unusedLocal");
    assert!(unused_local.is_unused);
    assert_eq!(unused_local.reference_count(), 0);
    let unused_entry = analysis
        .unused_local_declarations
        .iter()
        .find(|declaration| declaration.symbol == unused_local.id)
        .unwrap();
    assert_eq!(unused_entry.name, "unusedLocal");
    assert_eq!(unused_entry.kind, unused_local.kind);
    assert_eq!(unused_entry.span, unused_local.span);
    assert_eq!(unused_entry.declaration_span, unused_local.declaration_span);

    // Exported bindings are never reported as unused.
    assert!(symbol(&analysis, "exportedValue").is_exported);
    assert!(!symbol(&analysis, "exportedValue").is_unused);
    assert!(symbol(&analysis, "namedExport").is_exported);
    assert!(!symbol(&analysis, "namedExport").is_unused);
    assert!(symbol(&analysis, "defaultExported").is_exported);
    assert!(!symbol(&analysis, "defaultExported").is_unused);
    assert!(declaration(&analysis, "exportedValue").is_exported);
    assert!(declaration(&analysis, "namedExport").is_exported);
    assert!(declaration(&analysis, "defaultExported").is_exported);

    // Exclusions keep the unused-local analysis conservative.
    for excluded in [
        "imported",
        "innerName",
        "InnerClass",
        "T",
        "param",
        "unusedParam",
        "error",
        "ambientValue",
        "duplicated",
        "exportedValue",
        "namedExport",
        "defaultExported",
    ] {
        let symbol = symbol(&analysis, excluded);
        assert!(
            !symbol.is_unused,
            "`{excluded}` should not be reported as an unused local declaration"
        );
    }
    assert_eq!(
        symbol(&analysis, "innerName").kind,
        DeclarationKind::Function
    );
    assert_eq!(symbol(&analysis, "InnerClass").kind, DeclarationKind::Class);
    assert_eq!(
        symbol(&analysis, "ambientValue").kind,
        DeclarationKind::Variable(VariableKind::Const)
    );
    assert!(symbol(&analysis, "ambientValue").is_ambient);
    assert_eq!(symbol(&analysis, "imported").kind, DeclarationKind::Import);
    assert_eq!(symbol(&analysis, "helper").kind, DeclarationKind::Function);
    assert!(symbol(&analysis, "helper").is_unused);
}

#[test]
fn analyzes_javascript_and_tsx_modules_with_jsx_references() {
    let js = analyze_js("const value = 1;\nexport { value };\n");
    assert_eq!(js.source_kind, SourceKind::JavaScript);
    assert!(symbol(&js, "value").is_exported);

    let tsx = analyze_tsx(
        "import { Button } from \"./button\";\nconst element = <Button label=\"ok\" />;\n",
    );
    let button = symbol(&tsx, "Button");
    assert_eq!(button.kind, DeclarationKind::Import);
    assert_eq!(button.reference_count(), 1);
    let jsx_reference = tsx.references_to(button.id).next().unwrap();
    assert_eq!(jsx_reference.name, "Button");
    assert!(jsx_reference.flags.is_read());
    assert!(!jsx_reference.flags.is_type());

    let jsx = analyze_jsx("export const view = <div />;\n");
    assert_eq!(jsx.source_kind, SourceKind::Jsx);
    assert!(symbol(&jsx, "view").is_exported);

    let target = analyze_module("const a = 1; export { a };", SourceKind::TypeScript).unwrap();
    let good = target
        .references
        .iter()
        .find(|reference| reference.name == "a")
        .unwrap();
    let _: ReferenceFlags = good.flags;
}
