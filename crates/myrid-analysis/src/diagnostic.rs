//! Owned parser, semantic, and analysis diagnostics.

use std::{error::Error, fmt};

use serde::Serialize;

use crate::SourceSpan;

/// The phase that produced a diagnostic or failed analysis.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize)]
pub enum AnalysisPhase {
    /// Parsing source text into an AST.
    Parse,
    /// Building semantic scopes, symbols, and references.
    Semantic,
}

impl fmt::Display for AnalysisPhase {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parse => formatter.write_str("parse"),
            Self::Semantic => formatter.write_str("semantic"),
        }
    }
}

/// The severity of an owned analysis diagnostic.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize)]
pub enum DiagnosticSeverity {
    /// Advice for improving the reported source.
    Advice,
    /// A non-fatal warning.
    Warning,
    /// An error that prevents further analysis of the module.
    Error,
}

/// An owned label attached to a diagnostic.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct DiagnosticLabel {
    /// Optional explanation for the labeled range.
    pub message: Option<String>,
    /// The labeled source range.
    pub span: SourceSpan,
    /// Whether this is the primary label for the diagnostic.
    pub primary: bool,
}

/// An owned diagnostic converted from parser or semantic analysis.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct AnalysisDiagnostic {
    /// Diagnostic severity.
    pub severity: DiagnosticSeverity,
    /// Human-readable explanation.
    pub message: String,
    /// Source ranges associated with the diagnostic.
    pub labels: Vec<DiagnosticLabel>,
    /// Optional suggested help text.
    pub help: Option<String>,
    /// Optional supplemental note.
    pub note: Option<String>,
}

impl AnalysisDiagnostic {
    /// Returns whether this diagnostic has error severity.
    pub const fn is_error(&self) -> bool {
        matches!(self.severity, DiagnosticSeverity::Error)
    }

    /// Returns the primary label, falling back to the first label when none is marked primary.
    pub fn primary_label(&self) -> Option<&DiagnosticLabel> {
        self.labels
            .iter()
            .find(|label| label.primary)
            .or_else(|| self.labels.first())
    }
}

/// An error that prevented a module from being analyzed.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct AnalysisError {
    /// Phase in which analysis failed.
    pub phase: AnalysisPhase,
    /// Owned diagnostics describing the failure.
    pub diagnostics: Vec<AnalysisDiagnostic>,
}

impl AnalysisError {
    /// Creates an analysis error from a phase and its owned diagnostics.
    pub fn new(phase: AnalysisPhase, diagnostics: Vec<AnalysisDiagnostic>) -> Self {
        Self { phase, diagnostics }
    }

    /// Returns the first error diagnostic, when present.
    pub fn primary_diagnostic(&self) -> Option<&AnalysisDiagnostic> {
        self.diagnostics
            .iter()
            .find(|diagnostic| diagnostic.is_error())
            .or_else(|| self.diagnostics.first())
    }
}

impl fmt::Display for AnalysisError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Some(diagnostic) = self.primary_diagnostic() else {
            return write!(formatter, "{} analysis failed", self.phase);
        };
        if let Some(label) = diagnostic.primary_label() {
            let location = label.span.start_location;
            write!(
                formatter,
                "{} analysis failed at {}:{}: {}",
                self.phase, location.line, location.column, diagnostic.message
            )
        } else {
            write!(
                formatter,
                "{} analysis failed: {}",
                self.phase, diagnostic.message
            )
        }
    }
}

impl Error for AnalysisError {}

/// Converts a slice of Oxc diagnostics into owned [`AnalysisDiagnostic`] values.
///
/// The macro works with Oxc's diagnostic types without naming them, because
/// `oxc-diagnostics` is not a direct dependency of this crate.
macro_rules! convert_oxc_diagnostics {
    ($source:expr, $diagnostics:expr) => {{
        $diagnostics
            .iter()
            .map(|diagnostic| {
                let severity = match format!("{:?}", diagnostic.severity).as_str() {
                    "Advice" => $crate::DiagnosticSeverity::Advice,
                    "Warning" => $crate::DiagnosticSeverity::Warning,
                    _ => $crate::DiagnosticSeverity::Error,
                };
                let labels = diagnostic
                    .labels
                    .iter()
                    .map(|label| {
                        let span = label.span();
                        $crate::DiagnosticLabel {
                            message: label.label().map(str::to_owned),
                            span: $crate::source_span(
                                $source,
                                span.start as usize,
                                span.end as usize,
                            ),
                            primary: label.primary(),
                        }
                    })
                    .collect();
                $crate::AnalysisDiagnostic {
                    severity,
                    message: diagnostic.message.to_string(),
                    labels,
                    help: diagnostic.help.as_ref().map(ToString::to_string),
                    note: diagnostic.note.as_ref().map(ToString::to_string),
                }
            })
            .collect::<Vec<$crate::AnalysisDiagnostic>>()
    }};
}

pub(crate) use convert_oxc_diagnostics;
