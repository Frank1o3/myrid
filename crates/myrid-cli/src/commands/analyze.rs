use std::{
    env,
    ffi::OsString,
    fmt::Write as _,
    path::{Path, PathBuf},
};

use myrid_compiler::{
    ProjectAnalysis, ProjectModuleAnalysis,
    analysis::{AnalysisDiagnostic, DiagnosticSeverity},
    analyze_project,
};

const USAGE: &str =
    "usage: myrid analyze [PROJECT_DIR] [--project PATH] [--format text|json] [--verbose]";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum OutputFormat {
    Text,
    Json,
}

#[derive(Debug)]
struct AnalyzeOptions {
    project_dir: PathBuf,
    format: OutputFormat,
    verbose: bool,
}

pub(crate) fn analyze(args: impl IntoIterator<Item = OsString>) -> Result<(), String> {
    let options = parse_options(args)?;
    let analysis = analyze_project(&options.project_dir).map_err(|error| error.to_string())?;
    match options.format {
        OutputFormat::Text => print!("{}", render_text_report(&analysis, options.verbose)),
        OutputFormat::Json => {
            let json = serde_json::to_string_pretty(&analysis)
                .map_err(|error| format!("could not serialize project analysis: {error}"))?;
            println!("{json}");
        }
    }
    if analysis.has_errors() {
        return Err(format!(
            "project analysis reported {} error diagnostic(s) across {} failed module(s)",
            analysis.summary.diagnostics.errors, analysis.summary.modules_failed
        ));
    }
    Ok(())
}

fn parse_options(args: impl IntoIterator<Item = OsString>) -> Result<AnalyzeOptions, String> {
    let mut arguments = args.into_iter();
    let mut project_dir = None;
    let mut format = OutputFormat::Text;
    let mut verbose = false;
    while let Some(argument) = arguments.next() {
        match argument.to_str() {
            Some("--verbose") => verbose = true,
            Some("--project") => {
                let value = arguments
                    .next()
                    .ok_or_else(|| format!("missing value for `--project`\n{USAGE}"))?;
                set_project_path(&mut project_dir, PathBuf::from(value))?;
            }
            Some("--format") => {
                let value = arguments
                    .next()
                    .ok_or_else(|| format!("missing value for `--format`\n{USAGE}"))?
                    .into_string()
                    .map_err(|_| "analysis format must be valid UTF-8".to_owned())?;
                format = parse_format(&value)?;
            }
            Some(value) if value.starts_with("--project=") => {
                let path = &value["--project=".len()..];
                if path.is_empty() {
                    return Err(format!("missing value for `--project`\n{USAGE}"));
                }
                set_project_path(&mut project_dir, PathBuf::from(path))?;
            }
            Some(value) if value.starts_with("--format=") => {
                format = parse_format(&value["--format=".len()..])?;
            }
            Some(value) if value.starts_with('-') => {
                return Err(format!(
                    "unknown analyze option `{value}`; expected `--project PATH`, `--format text|json`, or `--verbose`"
                ));
            }
            _ => set_project_path(&mut project_dir, PathBuf::from(argument))?,
        }
    }
    let project_dir = match project_dir {
        Some(path) => path,
        None => env::current_dir()
            .map_err(|error| format!("could not read the current directory: {error}"))?,
    };
    Ok(AnalyzeOptions {
        project_dir,
        format,
        verbose,
    })
}

fn set_project_path(slot: &mut Option<PathBuf>, path: PathBuf) -> Result<(), String> {
    if slot.is_some() {
        return Err(format!(
            "project path was specified more than once; use either `--project PATH` or a positional PROJECT_DIR\n{USAGE}"
        ));
    }
    *slot = Some(path);
    Ok(())
}

fn parse_format(value: &str) -> Result<OutputFormat, String> {
    match value {
        "text" => Ok(OutputFormat::Text),
        "json" => Ok(OutputFormat::Json),
        _ => Err(format!(
            "invalid analyze format `{value}`; expected `text` or `json`"
        )),
    }
}

fn render_text_report(analysis: &ProjectAnalysis, verbose: bool) -> String {
    let summary = &analysis.summary;
    let mut output = String::new();
    writeln!(output, "MYRID PROJECT ANALYSIS").expect("write report");
    writeln!(output, "======================").expect("write report");
    writeln!(output).expect("write report");
    writeln!(output, "PROJECT").expect("write report");
    writeln!(output, "  Root: {}", analysis.root.display()).expect("write report");
    writeln!(output, "  Entry points: {}", analysis.entrypoints.len()).expect("write report");
    for (name, entrypoint) in &analysis.entrypoints {
        writeln!(
            output,
            "    {name}: {}",
            display_relative(&analysis.root, &entrypoint.path).display()
        )
        .expect("write report");
    }
    writeln!(output, "  Modules analyzed: {}", summary.modules_analyzed).expect("write report");
    writeln!(
        output,
        "  Declaration nodes: {}",
        analysis.declaration_graph.nodes.len()
    )
    .expect("write report");
    writeln!(
        output,
        "  Declaration dependencies: {}",
        analysis.declaration_graph.edges.len()
    )
    .expect("write report");
    writeln!(
        output,
        "  Resolved exports: {}",
        analysis.declaration_graph.exports.len()
    )
    .expect("write report");
    if analysis.failures.is_empty() {
        writeln!(output, "  Analysis failures: 0").expect("write report");
    } else {
        writeln!(output, "  Analysis failures: {}", analysis.failures.len()).expect("write report");
    }
    writeln!(output).expect("write report");

    writeln!(output, "MODULE ANALYSIS").expect("write report");
    writeln!(output, "  Imports: {}", summary.imports).expect("write report");
    writeln!(output, "  Exports: {}", summary.exports).expect("write report");
    writeln!(output).expect("write report");

    writeln!(output, "SYMBOL ANALYSIS").expect("write report");
    writeln!(output, "  Declarations: {}", summary.declarations).expect("write report");
    writeln!(output, "  Local symbols: {}", summary.local_symbols).expect("write report");
    writeln!(output, "  References: {}", summary.references).expect("write report");
    writeln!(
        output,
        "  Resolved references: {}",
        summary.resolved_references
    )
    .expect("write report");
    writeln!(
        output,
        "  Unresolved references: {}",
        summary.unresolved_references
    )
    .expect("write report");
    writeln!(
        output,
        "  Unused local candidates: {}",
        summary.unused_local_declarations
    )
    .expect("write report");
    writeln!(output).expect("write report");

    writeln!(output, "ANALYSIS CAPABILITIES").expect("write report");
    writeln!(output, "  Module analysis:          Complete (per module)").expect("write report");
    writeln!(output, "  Declaration analysis:     Complete").expect("write report");
    writeln!(output, "  Symbol analysis:          Complete").expect("write report");
    writeln!(
        output,
        "  Reference analysis:       Complete (module-local)"
    )
    .expect("write report");
    writeln!(
        output,
        "  Import/export analysis:   Complete (cross-module)"
    )
    .expect("write report");
    writeln!(
        output,
        "  Unused local analysis:    Complete (conservative)"
    )
    .expect("write report");
    writeln!(output, "  Function analysis:        Not implemented").expect("write report");
    writeln!(output, "  Property analysis:        Not implemented").expect("write report");
    writeln!(output, "  Call graph:               Not implemented").expect("write report");
    writeln!(output, "  Escape analysis:          Not implemented").expect("write report");
    writeln!(
        output,
        "  Side-effect analysis:     Complete (conservative)"
    )
    .expect("write report");
    writeln!(
        output,
        "  Emitted-code analysis:    Complete (when buildable)"
    )
    .expect("write report");
    writeln!(output).expect("write report");

    writeln!(output, "MODULES").expect("write report");
    if analysis.modules.is_empty() {
        writeln!(output, "  No modules were analyzed successfully.").expect("write report");
    }
    for module in &analysis.modules {
        write_module(&mut output, module, verbose);
    }
    if !analysis.declaration_graph.effectful_modules.is_empty() {
        writeln!(output).expect("write report");
        writeln!(output, "EFFECTFUL OR UNKNOWN MODULES").expect("write report");
        for module in &analysis.declaration_graph.effectful_modules {
            writeln!(output, "  {module}").expect("write report");
        }
    }

    if !analysis.failures.is_empty() {
        writeln!(output).expect("write report");
        writeln!(output, "FAILURES").expect("write report");
        for failure in &analysis.failures {
            let phase = failure
                .phase
                .map(|phase| format!(" ({phase})"))
                .unwrap_or_default();
            writeln!(output, "  {}{}", failure.module, phase).expect("write report");
            writeln!(output, "    Path: {}", failure.path.display()).expect("write report");
            writeln!(output, "    Message: {}", failure.message).expect("write report");
            if failure.diagnostics.is_empty() {
                continue;
            }
            for diagnostic in &failure.diagnostics {
                write_diagnostic(&mut output, diagnostic, "    ");
            }
        }
    }

    if verbose {
        write_verbose_details(&mut output, analysis);
    }

    writeln!(output).expect("write report");
    writeln!(output, "DIAGNOSTICS").expect("write report");
    writeln!(output, "  Errors: {}", summary.diagnostics.errors).expect("write report");
    writeln!(output, "  Warnings: {}", summary.diagnostics.warnings).expect("write report");
    writeln!(output, "  Advice: {}", summary.diagnostics.advice).expect("write report");
    writeln!(output).expect("write report");
    if analysis.has_errors() {
        writeln!(
            output,
            "Analysis completed with {} failure(s) and {} error diagnostic(s).",
            analysis.failures.len(),
            summary.diagnostics.errors
        )
        .expect("write report");
    } else {
        writeln!(output, "Analysis completed.").expect("write report");
    }
    output
}

fn write_module(output: &mut String, module: &ProjectModuleAnalysis, verbose: bool) {
    let analysis = &module.analysis;
    writeln!(output, "  {}", module.module).expect("write report");
    writeln!(
        output,
        "    Declarations: {}, references: {}, imports: {}, exports: {}, unused candidates: {}",
        analysis.declarations.len(),
        analysis.references.len(),
        analysis.imports.len(),
        analysis.exports.len(),
        analysis.unused_local_declarations.len()
    )
    .expect("write report");
    if verbose {
        writeln!(output, "    Source kind: {}", module.source_kind).expect("write report");
        writeln!(output, "    Path: {}", module.path.display()).expect("write report");
        writeln!(
            output,
            "    First-party package: {}",
            if module.is_first_party { "yes" } else { "no" }
        )
        .expect("write report");
        if !module.entrypoints.is_empty() {
            writeln!(
                output,
                "    Reachable from entries: {}",
                module.entrypoints.join(", ")
            )
            .expect("write report");
        }
        for diagnostic in &analysis.diagnostics {
            write_diagnostic(output, diagnostic, "    ");
        }
    } else if !analysis.diagnostics.is_empty() {
        writeln!(
            output,
            "    Diagnostics: {} (use --verbose for details)",
            analysis.diagnostics.len()
        )
        .expect("write report");
    }
}

fn write_verbose_details(output: &mut String, analysis: &ProjectAnalysis) {
    writeln!(output).expect("write report");
    writeln!(output, "UNUSED LOCAL CANDIDATES").expect("write report");
    let mut found = false;
    for module in &analysis.modules {
        for unused in &module.analysis.unused_local_declarations {
            found = true;
            let location = unused.span.start_location;
            writeln!(
                output,
                "  {}:{}:{}: {} ({:?})",
                module.module, location.line, location.column, unused.name, unused.kind
            )
            .expect("write report");
        }
    }
    if !found {
        writeln!(output, "  None").expect("write report");
    }

    writeln!(output).expect("write report");
    writeln!(output, "DIAGNOSTIC DETAILS").expect("write report");
    let mut found = false;
    for module in &analysis.modules {
        for diagnostic in &module.analysis.diagnostics {
            found = true;
            writeln!(output, "  {}", module.module).expect("write report");
            write_diagnostic(output, diagnostic, "    ");
        }
    }
    if !found {
        writeln!(output, "  No non-fatal module diagnostics.").expect("write report");
    }
}

fn write_diagnostic(output: &mut String, diagnostic: &AnalysisDiagnostic, indent: &str) {
    let severity = match diagnostic.severity {
        DiagnosticSeverity::Error => "error",
        DiagnosticSeverity::Warning => "warning",
        DiagnosticSeverity::Advice => "advice",
    };
    let location = diagnostic
        .primary_label()
        .map(|label| {
            format!(
                "{}:{}",
                label.span.start_location.line, label.span.start_location.column
            )
        })
        .unwrap_or_else(|| "?".to_owned());
    writeln!(
        output,
        "{indent}- [{severity}] {location}: {}",
        diagnostic.message
    )
    .expect("write report");
    if let Some(label) = diagnostic.primary_label()
        && let Some(message) = &label.message
    {
        writeln!(output, "{indent}  {message}").expect("write report");
    }
    if let Some(help) = &diagnostic.help {
        writeln!(output, "{indent}  help: {help}").expect("write report");
    }
}

fn display_relative<'a>(root: &Path, path: &'a Path) -> &'a Path {
    path.strip_prefix(root).unwrap_or(path)
}

#[cfg(test)]
mod tests {
    use std::{ffi::OsString, path::PathBuf};

    use super::{OutputFormat, parse_options};

    fn args(values: &[&str]) -> Vec<OsString> {
        values.iter().map(OsString::from).collect()
    }

    #[test]
    fn parses_project_format_and_verbose_options() {
        let options = parse_options(args(&[
            "--project",
            "examples/hello",
            "--format",
            "json",
            "--verbose",
        ]))
        .expect("parse analyze options");
        assert_eq!(options.project_dir, PathBuf::from("examples/hello"));
        assert_eq!(options.format, OutputFormat::Json);
        assert!(options.verbose);

        let positional =
            parse_options(args(&["examples/framework"])).expect("parse positional project path");
        assert_eq!(positional.project_dir, PathBuf::from("examples/framework"));
        assert_eq!(positional.format, OutputFormat::Text);
        assert!(!positional.verbose);
    }

    #[test]
    fn rejects_invalid_and_duplicate_options() {
        assert!(
            parse_options(args(&["--project"]))
                .expect_err("missing project value should fail")
                .contains("missing value for `--project`")
        );
        assert!(
            parse_options(args(&["--format", "yaml"]))
                .expect_err("invalid format should fail")
                .contains("invalid analyze format")
        );
        assert!(
            parse_options(args(&["--project", "a", "b"]))
                .expect_err("duplicate project paths should fail")
                .contains("specified more than once")
        );
        assert!(
            parse_options(args(&["--unknown"]))
                .expect_err("unknown option should fail")
                .contains("unknown analyze option")
        );
    }
}
