use std::{error::Error, fmt, io, path::PathBuf};

/// A one-based location in a source file.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SourceLocation {
    /// One-based line number.
    pub line: usize,
    /// One-based Unicode scalar column number.
    pub column: usize,
}

/// An error encountered while reading a Myrid project or compiling its entry point.
#[derive(Debug)]
pub enum MyridError {
    /// A filesystem operation failed.
    Io {
        /// File or directory involved in the operation.
        path: PathBuf,
        /// Underlying filesystem error.
        source: io::Error,
    },
    /// The project configuration is invalid.
    Config {
        /// Configuration file path.
        path: PathBuf,
        /// Location in the configuration, when the parser provides one.
        location: Option<SourceLocation>,
        /// Actionable explanation.
        message: String,
    },
    /// The TSX source is invalid or outside the supported subset.
    Source {
        /// Source file path.
        path: PathBuf,
        /// Location in the source, when available.
        location: Option<SourceLocation>,
        /// Actionable explanation.
        message: String,
    },
}

impl MyridError {
    pub(crate) fn io(path: impl Into<PathBuf>, source: io::Error) -> Self {
        Self::Io {
            path: path.into(),
            source,
        }
    }

    pub(crate) fn config(
        path: impl Into<PathBuf>,
        location: Option<SourceLocation>,
        message: impl Into<String>,
    ) -> Self {
        Self::Config {
            path: path.into(),
            location,
            message: message.into(),
        }
    }

    pub(crate) fn source(
        path: impl Into<PathBuf>,
        location: Option<SourceLocation>,
        message: impl Into<String>,
    ) -> Self {
        Self::Source {
            path: path.into(),
            location,
            message: message.into(),
        }
    }
}

impl fmt::Display for MyridError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => write!(formatter, "{}: {source}", path.display()),
            Self::Config {
                path,
                location,
                message,
            }
            | Self::Source {
                path,
                location,
                message,
            } => {
                if let Some(location) = location {
                    write!(
                        formatter,
                        "{}:{}:{}: {message}",
                        path.display(),
                        location.line,
                        location.column
                    )
                } else {
                    write!(formatter, "{}: {message}", path.display())
                }
            }
        }
    }
}

impl Error for MyridError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::Config { .. } | Self::Source { .. } => None,
        }
    }
}

pub(crate) fn source_location(source: &str, offset: usize) -> SourceLocation {
    let mut bounded_offset = offset.min(source.len());
    while !source.is_char_boundary(bounded_offset) {
        bounded_offset -= 1;
    }
    let prefix = &source[..bounded_offset];
    let line = prefix.bytes().filter(|byte| *byte == b'\n').count() + 1;
    let line_start = prefix.rfind('\n').map_or(0, |index| index + 1);
    let column = source[line_start..bounded_offset].chars().count() + 1;
    SourceLocation { line, column }
}
