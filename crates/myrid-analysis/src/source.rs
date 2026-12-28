//! Owned source kinds, spans, and one-based source locations.

use std::{fmt, path::Path};

use serde::Serialize;

use oxc_span::SourceType;

/// A supported source language for module analysis.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize)]
pub enum SourceKind {
    /// Standard TypeScript (`.ts`).
    TypeScript,
    /// TypeScript with JSX (`.tsx`).
    Tsx,
    /// JavaScript ES module source (`.js` or `.mjs`).
    JavaScript,
    /// JavaScript with JSX (`.jsx`).
    Jsx,
}

impl SourceKind {
    /// Infers a source kind from a file path extension.
    ///
    /// Supported extensions are `.ts`, `.tsx`, `.js`, `.mjs`, and `.jsx`.
    pub fn from_path(path: impl AsRef<Path>) -> Option<Self> {
        let extension = path.as_ref().extension()?.to_str()?;
        Self::from_extension(extension)
    }

    /// Infers a source kind from an extension with or without a leading dot.
    pub fn from_extension(extension: &str) -> Option<Self> {
        let extension = extension.strip_prefix('.').unwrap_or(extension);
        if extension.eq_ignore_ascii_case("ts") {
            Some(Self::TypeScript)
        } else if extension.eq_ignore_ascii_case("tsx") {
            Some(Self::Tsx)
        } else if extension.eq_ignore_ascii_case("js") || extension.eq_ignore_ascii_case("mjs") {
            Some(Self::JavaScript)
        } else if extension.eq_ignore_ascii_case("jsx") {
            Some(Self::Jsx)
        } else {
            None
        }
    }

    /// Returns the conventional file extension for this source kind.
    pub const fn extension(self) -> &'static str {
        match self {
            Self::TypeScript => "ts",
            Self::Tsx => "tsx",
            Self::JavaScript => "js",
            Self::Jsx => "jsx",
        }
    }

    /// Returns whether this source kind uses TypeScript syntax.
    pub const fn is_typescript(self) -> bool {
        matches!(self, Self::TypeScript | Self::Tsx)
    }

    /// Returns whether this source kind supports JSX syntax.
    pub const fn is_jsx(self) -> bool {
        matches!(self, Self::Tsx | Self::Jsx)
    }

    pub(crate) const fn oxc_source_type(self) -> SourceType {
        match self {
            Self::TypeScript => SourceType::ts(),
            Self::Tsx => SourceType::tsx(),
            Self::JavaScript => SourceType::mjs(),
            Self::Jsx => SourceType::jsx(),
        }
    }
}

impl fmt::Display for SourceKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.extension())
    }
}

/// A one-based location in source text.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize)]
pub struct SourceLocation {
    /// One-based line number.
    pub line: usize,
    /// One-based Unicode scalar column number.
    pub column: usize,
}

/// A byte span together with its owned start and end source locations.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize)]
pub struct SourceSpan {
    /// Inclusive byte offset where the span starts.
    pub start: usize,
    /// Exclusive byte offset where the span ends.
    pub end: usize,
    /// One-based location of [`SourceSpan::start`].
    pub start_location: SourceLocation,
    /// One-based location of [`SourceSpan::end`].
    pub end_location: SourceLocation,
}

impl SourceSpan {
    /// Returns the number of bytes covered by the span.
    pub const fn len(self) -> usize {
        self.end.saturating_sub(self.start)
    }

    /// Returns whether the span covers no bytes.
    pub const fn is_empty(self) -> bool {
        self.start >= self.end
    }

    /// Returns the location where the span starts.
    pub const fn location(self) -> SourceLocation {
        self.start_location
    }
}

/// Computes a one-based source location for a byte offset.
///
/// Offsets past the end of `source` are clamped to its length, and offsets inside a multi-byte
/// character are moved back to that character's boundary. CR, LF, CRLF, U+2028, and U+2029 are
/// recognized as line terminators.
pub fn source_location(source: &str, offset: usize) -> SourceLocation {
    let mut bounded_offset = offset.min(source.len());
    while !source.is_char_boundary(bounded_offset) {
        bounded_offset -= 1;
    }
    let prefix = &source[..bounded_offset];
    let mut line = 1;
    let mut line_start = 0;
    let mut characters = prefix.char_indices().peekable();
    while let Some((offset, character)) = characters.next() {
        let terminator_end = match character {
            '\r' => match characters.peek() {
                Some((next_offset, '\n')) => {
                    let end = next_offset + '\n'.len_utf8();
                    characters.next();
                    end
                }
                _ => offset + character.len_utf8(),
            },
            '\n' | '\u{2028}' | '\u{2029}' => offset + character.len_utf8(),
            _ => continue,
        };
        line += 1;
        line_start = terminator_end;
    }
    let column = source[line_start..bounded_offset].chars().count() + 1;
    SourceLocation { line, column }
}

/// Creates an owned span for a byte range in `source`.
///
/// Offsets past the end of `source` are clamped to its length. Each location is computed from
/// `source` using [`source_location`].
pub fn source_span(source: &str, start: usize, end: usize) -> SourceSpan {
    let start = start.min(source.len());
    let end = end.min(source.len());
    SourceSpan {
        start,
        end,
        start_location: source_location(source, start),
        end_location: source_location(source, end),
    }
}

#[cfg(test)]
mod tests {
    use super::{SourceKind, SourceLocation, source_location, source_span};

    #[test]
    fn infers_supported_source_kinds_from_paths_and_extensions() {
        assert_eq!(
            SourceKind::from_path("src/app.ts"),
            Some(SourceKind::TypeScript)
        );
        assert_eq!(SourceKind::from_path("src/app.tsx"), Some(SourceKind::Tsx));
        assert_eq!(
            SourceKind::from_path("src/app.mjs"),
            Some(SourceKind::JavaScript)
        );
        assert_eq!(
            SourceKind::from_extension("JS"),
            Some(SourceKind::JavaScript)
        );
        assert_eq!(SourceKind::from_extension(".jsx"), Some(SourceKind::Jsx));
        assert_eq!(SourceKind::from_extension("css"), None);
    }

    #[test]
    fn computes_one_based_locations_using_unicode_columns() {
        let source = "first\nsecond\nαβc";
        assert_eq!(
            source_location(source, 0),
            SourceLocation { line: 1, column: 1 }
        );
        assert_eq!(
            source_location(source, 6),
            SourceLocation { line: 2, column: 1 }
        );
        assert_eq!(
            source_location(source, source.len()),
            SourceLocation { line: 3, column: 4 }
        );

        let span = source_span(source, 13, source.len());
        assert_eq!(span.start_location, SourceLocation { line: 3, column: 1 });
        assert_eq!(span.end_location, SourceLocation { line: 3, column: 4 });
        assert_eq!(span.len(), 5);
    }

    #[test]
    fn treats_classic_carriage_returns_as_line_breaks() {
        for source in ["first\rsecond", "first\r\nsecond", "first\u{2028}second"] {
            assert_eq!(
                source_location(source, source.find("second").expect("find second line")),
                SourceLocation { line: 2, column: 1 },
                "source: {source:?}"
            );
        }
    }

    #[test]
    fn clamps_offsets_to_source_boundaries() {
        let source = "αb";
        let span = source_span(source, 1, 999);
        assert_eq!(span.start_location, SourceLocation { line: 1, column: 1 });
        assert_eq!(span.end, source.len());
    }
}
