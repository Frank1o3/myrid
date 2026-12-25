use lightningcss::{
    css_modules::{Config as CssModuleConfig, Pattern},
    dependencies::{Dependency, DependencyOptions},
    printer::PrinterOptions,
    stylesheet::{MinifyOptions, ParserFlags, ParserOptions, StyleSheet},
};

use crate::{MyridError, config::BuildMode, error::SourceLocation};

use super::{StylesheetSource, modules};

pub(super) struct ParsedStylesheet {
    pub(super) code: String,
    pub(super) dependencies: Vec<Dependency>,
    pub(super) mapping_module: Option<String>,
}

pub(super) fn parse_stylesheet(
    source: &StylesheetSource,
    mode: BuildMode,
) -> Result<ParsedStylesheet, MyridError> {
    let filename = if source.is_module {
        format!(
            "myrid_{}.css",
            crate::hash::hex_encode(source.id.as_bytes())
        )
    } else {
        source.id.clone()
    };
    let mut options = ParserOptions {
        filename,
        flags: ParserFlags::NESTING,
        ..ParserOptions::default()
    };
    if source.is_module {
        options.css_modules = Some(CssModuleConfig {
            pattern: Pattern::parse("[name]__[local]")
                .expect("the built-in CSS module class pattern is valid"),
            ..CssModuleConfig::default()
        });
    }

    let mut stylesheet = StyleSheet::parse(&source.source, options).map_err(|error| {
        css_error(
            &source.path,
            error.loc.map(|location| SourceLocation {
                line: location.line as usize + 1,
                column: location.column as usize,
            }),
            error.kind.to_string(),
        )
    })?;

    let minify = mode == BuildMode::Production;
    if minify {
        stylesheet
            .minify(MinifyOptions::default())
            .map_err(|error| {
                css_error(
                    &source.path,
                    error.loc.map(|location| SourceLocation {
                        line: location.line as usize + 1,
                        column: location.column as usize,
                    }),
                    error.kind.to_string(),
                )
            })?;
    }

    let result = stylesheet
        .to_css(PrinterOptions {
            minify,
            analyze_dependencies: Some(DependencyOptions {
                remove_imports: false,
            }),
            ..PrinterOptions::default()
        })
        .map_err(|error| {
            css_error(
                &source.path,
                error.loc.map(|location| SourceLocation {
                    line: location.line as usize + 1,
                    column: location.column as usize,
                }),
                error.kind.to_string(),
            )
        })?;

    let mapping_module = if source.is_module {
        let exports = result.exports.unwrap_or_default();
        if exports.values().any(|export| !export.composes.is_empty()) {
            return Err(css_error(
                &source.path,
                None,
                "CSS Modules `composes` is not supported; use local class selectors",
            ));
        }
        Some(modules::mapping_module(exports).map_err(|error| {
            css_error(
                &source.path,
                None,
                format!("could not serialize CSS Module mapping: {error}"),
            )
        })?)
    } else {
        None
    };

    Ok(ParsedStylesheet {
        code: result.code,
        dependencies: result.dependencies.unwrap_or_default(),
        mapping_module,
    })
}

fn css_error(
    path: &std::path::Path,
    location: Option<SourceLocation>,
    message: impl Into<String>,
) -> MyridError {
    MyridError::source(path, location, message)
}
