//! Conservative classification of work performed while evaluating a module.

use oxc_ast::ast::{
    Argument, ArrayExpressionElement, Declaration, ExportDefaultDeclarationKind, Expression,
    ModuleDeclaration, Program, Statement, VariableDeclarationKind,
};
use oxc_semantic::Semantic;
use oxc_span::GetSpan;
use serde::Serialize;

use crate::{DeclarationId, TopLevelDeclaration, source_span};

/// Whether an initializer or statement is known to be safe to remove.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub enum EffectClassification {
    /// Evaluation is known to have no observable effects.
    Pure,
    /// Evaluation performs an observable action or can trigger user code.
    Effectful,
    /// The analyzer cannot prove whether evaluation is safe to remove.
    Unknown,
}

impl EffectClassification {
    fn combine(self, other: Self) -> Self {
        match (self, other) {
            (Self::Effectful, _) | (_, Self::Effectful) => Self::Effectful,
            (Self::Unknown, _) | (_, Self::Unknown) => Self::Unknown,
            _ => Self::Pure,
        }
    }
}

/// Top-level statement effect data used by the project declaration graph.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct EffectRecord {
    /// Source range of the statement.
    pub span: crate::SourceSpan,
    /// Classification of its module-evaluation behavior.
    pub classification: EffectClassification,
    /// Declaration IDs introduced by this statement, if any.
    pub declarations: Vec<DeclarationId>,
    /// Short explanation of the classification.
    pub reason: String,
}

/// Whole-module effect summary and per-statement classifications.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ModuleSideEffects {
    /// Combined classification of top-level statements. Static import targets are summarized at
    /// project level and do not change this module-local value.
    pub classification: EffectClassification,
    /// One entry per top-level statement, in source order.
    pub statements: Vec<EffectRecord>,
}

pub(crate) fn analyze_side_effects(
    source: &str,
    program: &Program<'_>,
    semantic: &Semantic<'_>,
    declarations: &[TopLevelDeclaration],
) -> ModuleSideEffects {
    let scoping = semantic.scoping();
    let mut statements = Vec::with_capacity(program.body.len());
    let mut classification = EffectClassification::Pure;
    for statement in &program.body {
        let (effect, reason) = classify_statement(statement, scoping);
        classification = classification.combine(effect);
        let declarations = declarations
            .iter()
            .filter(|declaration| {
                statement.span().start as usize <= declaration.declaration_span.start
                    && declaration.declaration_span.end <= statement.span().end as usize
            })
            .map(|declaration| declaration.id)
            .collect();
        statements.push(EffectRecord {
            span: source_span(
                source,
                statement.span().start as usize,
                statement.span().end as usize,
            ),
            classification: effect,
            declarations,
            reason,
        });
    }
    ModuleSideEffects {
        classification,
        statements,
    }
}

fn classify_statement(
    statement: &Statement<'_>,
    scoping: &oxc_semantic::Scoping,
) -> (EffectClassification, String) {
    if let Some(declaration) = statement.as_declaration() {
        return classify_declaration(declaration, scoping);
    }
    if let Some(module) = statement.as_module_declaration() {
        return match module {
            ModuleDeclaration::ImportDeclaration(_)
            | ModuleDeclaration::ExportNamedDeclaration(_)
            | ModuleDeclaration::ExportFromDeclaration(_)
            | ModuleDeclaration::ExportAllDeclaration(_)
            | ModuleDeclaration::TSNamespaceExportDeclaration(_) => (
                EffectClassification::Pure,
                "module linkage is analyzed separately".into(),
            ),
            ModuleDeclaration::ExportDeclaration(export) => {
                classify_declaration(&export.declaration, scoping)
            }
            ModuleDeclaration::ExportDefaultDeclaration(export) => match &export.declaration {
                ExportDefaultDeclarationKind::FunctionDeclaration(_) => (
                    EffectClassification::Pure,
                    "function creation is pure".into(),
                ),
                ExportDefaultDeclarationKind::TSInterfaceDeclaration(_) => {
                    (EffectClassification::Pure, "type-only declaration".into())
                }
                ExportDefaultDeclarationKind::ClassDeclaration(_) => (
                    EffectClassification::Unknown,
                    "class evaluation may run extends or computed property expressions".into(),
                ),
                expression => expression
                    .as_expression()
                    .map(|expression| classify_expression(expression, scoping))
                    .unwrap_or((EffectClassification::Unknown, "unsupported export".into())),
            },
            ModuleDeclaration::TSExportAssignment(export) => {
                classify_expression(&export.expression, scoping)
            }
        };
    }
    match statement {
        Statement::EmptyStatement(_) => (EffectClassification::Pure, "empty statement".into()),
        Statement::ExpressionStatement(statement) => {
            classify_expression(&statement.expression, scoping)
        }
        _ => (
            EffectClassification::Unknown,
            "control flow or statement form is not proven effect-free".into(),
        ),
    }
}

fn classify_declaration(
    declaration: &Declaration<'_>,
    scoping: &oxc_semantic::Scoping,
) -> (EffectClassification, String) {
    match declaration {
        Declaration::FunctionDeclaration(_) => (
            EffectClassification::Pure,
            "function creation is pure".into(),
        ),
        Declaration::VariableDeclaration(declaration) => {
            if matches!(
                declaration.kind,
                VariableDeclarationKind::Using | VariableDeclarationKind::AwaitUsing
            ) {
                return (
                    EffectClassification::Effectful,
                    "resource binding registers disposal behavior".into(),
                );
            }
            let mut classification = EffectClassification::Pure;
            for declarator in &declaration.declarations {
                if !matches!(
                    declarator.id,
                    oxc_ast::ast::BindingPattern::BindingIdentifier(_)
                ) {
                    classification = classification.combine(EffectClassification::Unknown);
                }
                if let Some(initializer) = &declarator.init {
                    classification =
                        classification.combine(classify_expression(initializer, scoping).0);
                }
            }
            let reason = match classification {
                EffectClassification::Pure => "initializers use only proven-pure expressions",
                EffectClassification::Effectful => "initializer performs an observable operation",
                EffectClassification::Unknown => {
                    "initializer or binding pattern is not proven pure"
                }
            };
            (classification, reason.into())
        }
        Declaration::TSTypeAliasDeclaration(_)
        | Declaration::TSInterfaceDeclaration(_)
        | Declaration::TSExternalModuleDeclaration(_)
        | Declaration::TSGlobalDeclaration(_) => {
            (EffectClassification::Pure, "type-only declaration".into())
        }
        Declaration::ClassDeclaration(_) => (
            EffectClassification::Unknown,
            "class evaluation may run extends or computed property expressions".into(),
        ),
        Declaration::TSEnumDeclaration(_) | Declaration::TSNamespaceDeclaration(_) => (
            EffectClassification::Unknown,
            "runtime TypeScript declaration is not proven pure".into(),
        ),
        Declaration::TSImportEqualsDeclaration(_) => (
            EffectClassification::Unknown,
            "TypeScript import assignment is not proven pure".into(),
        ),
    }
}

fn classify_expression(
    expression: &Expression<'_>,
    scoping: &oxc_semantic::Scoping,
) -> (EffectClassification, String) {
    let pure_reason = "literal or function creation is pure";
    match expression {
        Expression::BooleanLiteral(_)
        | Expression::NullLiteral(_)
        | Expression::NumericLiteral(_)
        | Expression::BigIntLiteral(_)
        | Expression::RegExpLiteral(_)
        | Expression::StringLiteral(_)
        | Expression::FunctionExpression(_)
        | Expression::ArrowFunctionExpression(_) => {
            (EffectClassification::Pure, pure_reason.into())
        }
        Expression::ArrayExpression(array) => {
            let mut result = EffectClassification::Pure;
            for element in &array.elements {
                match element {
                    ArrayExpressionElement::Elision(_) => {}
                    ArrayExpressionElement::SpreadElement(_) => {
                        result = result.combine(EffectClassification::Unknown);
                    }
                    other => {
                        result =
                            result.combine(classify_expression(other.to_expression(), scoping).0)
                    }
                }
            }
            let reason = if result == EffectClassification::Pure {
                "array contains only proven-pure elements"
            } else {
                "array element evaluation is not proven pure"
            };
            (result, reason.into())
        }
        Expression::ParenthesizedExpression(parenthesized) => {
            classify_expression(&parenthesized.expression, scoping)
        }
        Expression::TSAsExpression(value) => classify_expression(&value.expression, scoping),
        Expression::TSSatisfiesExpression(value) => classify_expression(&value.expression, scoping),
        Expression::TSNonNullExpression(value) => classify_expression(&value.expression, scoping),
        Expression::NewExpression(new)
            if is_known_pure_constructor(&new.callee, new.arguments.is_empty(), scoping) =>
        {
            (
                EffectClassification::Pure,
                "known-pure initializer: zero-argument Set, Map, or WeakMap".into(),
            )
        }
        Expression::CallExpression(call) if is_known_pure_symbol_call(call, scoping) => (
            EffectClassification::Pure,
            "known-pure initializer: Symbol with one string literal".into(),
        ),
        Expression::CallExpression(_)
        | Expression::NewExpression(_)
        | Expression::AssignmentExpression(_)
        | Expression::UpdateExpression(_)
        | Expression::AwaitExpression(_)
        | Expression::YieldExpression(_)
        | Expression::ImportExpression(_)
        | Expression::TaggedTemplateExpression(_) => (
            EffectClassification::Effectful,
            "call, construction, mutation, or asynchronous evaluation may have effects".into(),
        ),
        _ => (
            EffectClassification::Unknown,
            "expression form is not proven effect-free".into(),
        ),
    }
}

fn is_known_pure_constructor(
    callee: &Expression<'_>,
    no_arguments: bool,
    scoping: &oxc_semantic::Scoping,
) -> bool {
    no_arguments
        && matches!(callee, Expression::Identifier(identifier)
            if matches!(identifier.name.as_str(), "Set" | "Map" | "WeakMap")
                && identifier.reference_id.get().is_some_and(|id| scoping.get_reference(id).symbol_id().is_none()))
}

fn is_known_pure_symbol_call(
    call: &oxc_ast::ast::CallExpression<'_>,
    scoping: &oxc_semantic::Scoping,
) -> bool {
    matches!(&call.callee, Expression::Identifier(identifier)
        if identifier.name == "Symbol"
            && identifier.reference_id.get().is_some_and(|id| scoping.get_reference(id).symbol_id().is_none()))
        && matches!(call.arguments.as_slice(), [Argument::StringLiteral(_)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxc_allocator::Allocator;
    use oxc_parser::Parser;
    use oxc_semantic::SemanticBuilder;
    use oxc_span::SourceType;

    fn classify(source: &str) -> ModuleSideEffects {
        let allocator = Allocator::default();
        let program = Parser::new(&allocator, source, SourceType::mjs())
            .parse()
            .program;
        let semantic = SemanticBuilder::new().build(&program).semantic;
        analyze_side_effects(source, &program, &semantic, &[])
    }

    #[test]
    fn recognizes_only_documented_pure_initializers_and_respects_shadowing() {
        assert_eq!(
            classify("const a = new Set(); const b = new Map(); const c = new WeakMap(); const d = Symbol('tag');").classification,
            EffectClassification::Pure
        );
        assert_eq!(
            classify("const Set = () => 1; const value = new Set();").classification,
            EffectClassification::Effectful
        );
        assert_eq!(
            classify("const Symbol = (name) => name; const value = Symbol('tag');").classification,
            EffectClassification::Effectful
        );
    }

    #[test]
    fn calls_and_unknown_top_level_forms_are_not_removed_as_pure() {
        assert_eq!(
            classify("start();").classification,
            EffectClassification::Effectful
        );
        assert_eq!(
            classify("class C extends base {} ").classification,
            EffectClassification::Unknown
        );
        assert_eq!(
            classify("const data = [1, 'x', new Set()];").classification,
            EffectClassification::Pure
        );
    }

    #[test]
    fn export_wrappers_keep_their_declaration_effects_attached() {
        let analysis = crate::analyze_module(
            "export const collection = new Set();",
            crate::SourceKind::JavaScript,
        )
        .expect("valid source");
        assert_eq!(analysis.side_effects.statements[0].declarations.len(), 1);
        assert_eq!(
            analysis.side_effects.statements[0].classification,
            EffectClassification::Pure
        );
    }
}
