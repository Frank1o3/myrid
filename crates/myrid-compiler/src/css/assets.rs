use std::path::{Component, Path, PathBuf};

use crate::{MyridError, error::SourceLocation};

pub(super) struct ResolvedReference {
    pub(super) is_external: bool,
    pub(super) url: String,
    pub(super) path: PathBuf,
    pub(super) suffix: String,
}

pub(super) fn resolve_stylesheet_import(
    root: &Path,
    importer: &Path,
    url: &str,
    location: SourceLocation,
) -> Result<ResolvedReference, MyridError> {
    resolve_reference(root, importer, url, location, false, true)
}

pub(super) fn resolve_url(
    root: &Path,
    importer: &Path,
    url: &str,
    location: SourceLocation,
) -> Result<ResolvedReference, MyridError> {
    resolve_reference(root, importer, url, location, true, false)
}

fn resolve_reference(
    root: &Path,
    importer: &Path,
    url: &str,
    location: SourceLocation,
    allow_data: bool,
    require_css: bool,
) -> Result<ResolvedReference, MyridError> {
    if url.starts_with("//") || has_http_scheme(url) || (allow_data && has_scheme(url, "data")) {
        return Ok(ResolvedReference {
            is_external: true,
            url: url.to_owned(),
            path: PathBuf::new(),
            suffix: String::new(),
        });
    }
    if allow_data && url.starts_with('#') {
        return Ok(ResolvedReference {
            is_external: true,
            url: url.to_owned(),
            path: PathBuf::new(),
            suffix: String::new(),
        });
    }
    if has_any_scheme(url) {
        return Err(source_error(
            importer,
            location,
            format!(
                "unsupported CSS URL protocol in `{url}`; use a relative path, data URL, or HTTP(S) URL"
            ),
        ));
    }
    if url.contains('\\') || url.starts_with('/') {
        return Err(source_error(
            importer,
            location,
            format!("CSS dependency `{url}` must be a relative project path"),
        ));
    }

    let (path_part, suffix) = split_suffix(url);
    if path_part.is_empty() {
        return Err(source_error(
            importer,
            location,
            "CSS dependency path is empty",
        ));
    }
    let decoded =
        percent_decode(path_part).map_err(|message| source_error(importer, location, message))?;
    if decoded.contains('\\') {
        return Err(source_error(
            importer,
            location,
            format!("CSS dependency `{url}` contains an unsupported path separator"),
        ));
    }

    let importer_relative = importer.strip_prefix(root).map_err(|_| {
        source_error(
            importer,
            location,
            "CSS dependency importer is outside the project root",
        )
    })?;
    let mut relative = importer_relative
        .parent()
        .unwrap_or_else(|| Path::new(""))
        .to_path_buf();
    for component in Path::new(&decoded).components() {
        match component {
            Component::CurDir => {}
            Component::Normal(part) => relative.push(part),
            Component::ParentDir => {
                if !relative.pop() {
                    return Err(source_error(
                        importer,
                        location,
                        format!("CSS dependency `{url}` escapes the project root"),
                    ));
                }
            }
            Component::RootDir | Component::Prefix(_) => {
                return Err(source_error(
                    importer,
                    location,
                    format!("CSS dependency `{url}` must stay inside the project root"),
                ));
            }
        }
    }

    let requested = root.join(relative);
    let canonical = requested.canonicalize().map_err(|error| {
        source_error(
            importer,
            location,
            format!("cannot resolve CSS dependency `{url}`: {error}"),
        )
    })?;
    if !canonical.starts_with(root) {
        return Err(source_error(
            importer,
            location,
            format!("CSS dependency `{url}` resolves outside the project root"),
        ));
    }
    if !canonical.is_file() {
        return Err(source_error(
            importer,
            location,
            format!("CSS dependency `{url}` is not a file"),
        ));
    }
    if require_css
        && canonical
            .extension()
            .is_none_or(|extension| extension != "css")
    {
        return Err(source_error(
            importer,
            location,
            format!("CSS @import `{url}` must refer to a .css file"),
        ));
    }

    Ok(ResolvedReference {
        is_external: false,
        url: url.to_owned(),
        path: canonical,
        suffix: suffix.to_owned(),
    })
}

pub(super) fn media_asset_path(path: &Path, digest: &str) -> PathBuf {
    let extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .filter(|extension| {
            !extension.is_empty() && extension.bytes().all(|byte| byte.is_ascii_alphanumeric())
        })
        .unwrap_or("asset")
        .to_ascii_lowercase();
    PathBuf::from(format!("assets/media/{digest}.{extension}"))
}

pub(super) fn css_string(value: &str) -> String {
    let mut output = String::new();
    for character in value.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\n' => output.push_str("\\a "),
            '\r' => output.push_str("\\d "),
            character if character.is_control() => {
                output.push_str(&format!("\\{:x} ", character as u32));
            }
            character => output.push(character),
        }
    }
    output
}

fn has_http_scheme(url: &str) -> bool {
    has_scheme(url, "http") || has_scheme(url, "https")
}

fn has_scheme(url: &str, expected: &str) -> bool {
    url.split_once(':')
        .is_some_and(|(scheme, _)| scheme.eq_ignore_ascii_case(expected))
}

fn has_any_scheme(url: &str) -> bool {
    let Some((scheme, _)) = url.split_once(':') else {
        return false;
    };
    !scheme.is_empty()
        && scheme.bytes().enumerate().all(|(index, byte)| {
            if index == 0 {
                byte.is_ascii_alphabetic()
            } else {
                byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'-' | b'.')
            }
        })
}

fn split_suffix(url: &str) -> (&str, &str) {
    let suffix_index = url.find(['?', '#']).unwrap_or(url.len());
    url.split_at(suffix_index)
}

fn percent_decode(value: &str) -> Result<String, String> {
    let bytes = value.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            if index + 2 >= bytes.len() {
                return Err("CSS dependency URL contains an incomplete percent escape".to_owned());
            }
            let high = hex_digit(bytes[index + 1]);
            let low = hex_digit(bytes[index + 2]);
            let (Some(high), Some(low)) = (high, low) else {
                return Err("CSS dependency URL contains an invalid percent escape".to_owned());
            };
            decoded.push(high * 16 + low);
            index += 3;
        } else {
            decoded.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(decoded).map_err(|_| "CSS dependency URL path is not valid UTF-8".to_owned())
}

fn hex_digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn source_error(path: &Path, location: SourceLocation, message: impl Into<String>) -> MyridError {
    MyridError::source(path, Some(location), message)
}
