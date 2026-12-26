use std::{
    fs,
    path::{Component, Path, PathBuf},
};

use oxc_span::Span;
use serde::{
    Deserialize, Deserializer,
    de::{MapAccess, SeqAccess, Visitor},
};

use crate::{MyridError, error::source_location};

#[derive(Debug, Deserialize)]
struct PackageManifest {
    #[serde(rename = "type")]
    package_type: Option<String>,
    exports: Option<OrderedValue>,
    browser: Option<OrderedValue>,
    module: Option<String>,
    main: Option<String>,
    types: Option<String>,
    typings: Option<String>,
}

#[derive(Debug)]
enum OrderedValue {
    String(String),
    Object(Vec<(String, OrderedValue)>),
    Array,
    Other,
}

impl<'de> Deserialize<'de> for OrderedValue {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct OrderedValueVisitor;

        impl<'de> Visitor<'de> for OrderedValueVisitor {
            type Value = OrderedValue;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("a package export value")
            }

            fn visit_str<E>(self, value: &str) -> Result<Self::Value, E> {
                Ok(OrderedValue::String(value.to_owned()))
            }

            fn visit_string<E>(self, value: String) -> Result<Self::Value, E> {
                Ok(OrderedValue::String(value))
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: MapAccess<'de>,
            {
                let mut values = Vec::new();
                while let Some(entry) = map.next_entry()? {
                    values.push(entry);
                }
                Ok(OrderedValue::Object(values))
            }

            fn visit_seq<A>(self, mut sequence: A) -> Result<Self::Value, A::Error>
            where
                A: SeqAccess<'de>,
            {
                while sequence.next_element::<serde::de::IgnoredAny>()?.is_some() {}
                Ok(OrderedValue::Array)
            }

            fn visit_bool<E>(self, _value: bool) -> Result<Self::Value, E> {
                Ok(OrderedValue::Other)
            }

            fn visit_i64<E>(self, _value: i64) -> Result<Self::Value, E> {
                Ok(OrderedValue::Other)
            }

            fn visit_u64<E>(self, _value: u64) -> Result<Self::Value, E> {
                Ok(OrderedValue::Other)
            }

            fn visit_f64<E>(self, _value: f64) -> Result<Self::Value, E> {
                Ok(OrderedValue::Other)
            }

            fn visit_unit<E>(self) -> Result<Self::Value, E> {
                Ok(OrderedValue::Other)
            }
        }

        deserializer.deserialize_any(OrderedValueVisitor)
    }
}

#[derive(Clone, Copy)]
enum TargetKind {
    Types,
    Browser,
    Import,
    Default,
    BrowserField,
    ModuleField,
    MainField,
    PackageSubpath,
}

/// Resolve an installed bare package specifier using the project's existing node_modules tree.
/// The returned path is canonical and remains inside the Myrid project root.
pub(crate) fn resolve_package_import(
    root: &Path,
    importer: &Path,
    specifier: &str,
    span: &Span,
    source: &str,
    type_only: bool,
) -> Result<PathBuf, MyridError> {
    if specifier.starts_with("node:") || is_node_builtin(specifier) {
        return Err(source_error(
            importer,
            source,
            span.start as usize,
            format!(
                "Node.js built-in `{specifier}` is unavailable in browser output; use a browser API or a browser-compatible package"
            ),
        ));
    }

    let (package_name, subpath) = parse_specifier(specifier)
        .map_err(|message| source_error(importer, source, span.start as usize, message))?;
    let canonical_root = root
        .canonicalize()
        .map_err(|error| MyridError::io(root, error))?;
    let mut directory = importer.parent().ok_or_else(|| {
        source_error(
            importer,
            source,
            span.start as usize,
            "cannot determine the importing module directory",
        )
    })?;

    let package_path = loop {
        if !directory.starts_with(&canonical_root) {
            return Err(source_error(
                importer,
                source,
                span.start as usize,
                "package resolution left the configured project root",
            ));
        }
        let candidate = directory.join("node_modules").join(&package_name);
        if candidate.exists() {
            let canonical = candidate.canonicalize().map_err(|error| {
                source_error(
                    importer,
                    source,
                    span.start as usize,
                    format!("cannot resolve installed package `{package_name}`: {error}"),
                )
            })?;
            if !canonical.starts_with(&canonical_root) {
                return Err(source_error(
                    importer,
                    source,
                    span.start as usize,
                    format!(
                        "installed package `{package_name}` resolves outside the configured project root through a symlink"
                    ),
                ));
            }
            break canonical;
        }
        if directory == canonical_root {
            return Err(source_error(
                importer,
                source,
                span.start as usize,
                format!(
                    "cannot resolve installed npm package `{package_name}`; install it in this project with your package manager"
                ),
            ));
        }
        directory = directory.parent().ok_or_else(|| {
            source_error(
                importer,
                source,
                span.start as usize,
                format!("cannot resolve installed npm package `{package_name}`"),
            )
        })?;
    };

    let manifest_path = package_path.join("package.json");
    let manifest_text = fs::read_to_string(&manifest_path).map_err(|error| {
        source_error(
            importer,
            source,
            span.start as usize,
            format!("package `{package_name}` must contain a readable package.json: {error}"),
        )
    })?;
    let manifest: PackageManifest = serde_json::from_str(&manifest_text).map_err(|error| {
        source_error(
            importer,
            source,
            span.start as usize,
            format!("package `{package_name}` has malformed package.json: {error}"),
        )
    })?;

    let (target, kind) = if let Some(exports) = &manifest.exports {
        select_export(exports, &subpath, type_only).map_err(|message| {
            source_error(
                importer,
                source,
                span.start as usize,
                format!("package `{package_name}`: {message}"),
            )
        })?
    } else if subpath != "." {
        (subpath.clone(), TargetKind::PackageSubpath)
    } else if type_only {
        if let Some(types) = manifest.types.as_ref().or(manifest.typings.as_ref()) {
            (package_relative_target(types), TargetKind::Types)
        } else {
            legacy_entry(&manifest, &package_name, importer, source, span)?
        }
    } else {
        legacy_entry(&manifest, &package_name, importer, source, span)?
    };

    if manifest.package_type.as_deref() == Some("commonjs") && target.ends_with(".js") {
        return Err(source_error(
            importer,
            source,
            span.start as usize,
            format!(
                "package `{package_name}` resolves to CommonJS `.js`; Myrid currently accepts browser ESM only"
            ),
        ));
    }

    resolve_target_path(
        &package_path,
        &target,
        kind,
        type_only,
        manifest.package_type.as_deref(),
        &package_name,
        importer,
        source,
        span,
    )
}

fn parse_specifier(specifier: &str) -> Result<(String, String), String> {
    if specifier.starts_with('#') {
        return Err(format!(
            "package self-reference `{specifier}` is not supported yet"
        ));
    }
    if specifier.contains(['\\', '?', '#']) || specifier.starts_with('/') {
        return Err(format!("invalid bare package specifier `{specifier}`"));
    }
    let parts = specifier.split('/').collect::<Vec<_>>();
    let (package_part_count, package_name) = if specifier.starts_with('@') {
        if parts.len() < 2 || parts[0].len() < 2 || parts[1].is_empty() {
            return Err(format!("invalid scoped package specifier `{specifier}`"));
        }
        (2, format!("{}/{}", parts[0], parts[1]))
    } else {
        if parts[0].is_empty() {
            return Err(format!("invalid bare package specifier `{specifier}`"));
        }
        (1, parts[0].to_owned())
    };
    let tail = &parts[package_part_count..];
    if tail
        .iter()
        .any(|part| part.is_empty() || *part == "." || *part == "..")
    {
        return Err(format!("invalid package subpath in `{specifier}`"));
    }
    let subpath = if tail.is_empty() {
        ".".to_owned()
    } else {
        format!("./{}", tail.join("/"))
    };
    Ok((package_name, subpath))
}

fn select_export(
    exports: &OrderedValue,
    subpath: &str,
    type_only: bool,
) -> Result<(String, TargetKind), String> {
    match exports {
        OrderedValue::String(target) if subpath == "." => Ok((target.clone(), TargetKind::Default)),
        OrderedValue::String(_) => Err(format!(
            "subpath `{subpath}` is blocked by this package's exports map"
        )),
        OrderedValue::Object(entries) => {
            let has_subpath_keys = entries.iter().any(|(key, _)| key.starts_with('.'));
            if has_subpath_keys {
                let Some((_, value)) = entries.iter().find(|(key, _)| key == subpath) else {
                    if entries.iter().any(|(key, _)| key.contains('*')) {
                        return Err(format!(
                            "exports patterns are not supported; no exact export for `{subpath}`"
                        ));
                    }
                    return Err(format!(
                        "subpath `{subpath}` is blocked by this package's exports map"
                    ));
                };
                select_condition(value, type_only)
            } else if subpath == "." {
                select_condition(exports, type_only)
            } else {
                Err(format!(
                    "subpath `{subpath}` is blocked by this package's exports map"
                ))
            }
        }
        OrderedValue::Array => Err("exports arrays are not supported yet".to_owned()),
        OrderedValue::Other => Err("package exports must be a string or object".to_owned()),
    }
}

fn select_condition(value: &OrderedValue, type_only: bool) -> Result<(String, TargetKind), String> {
    match value {
        OrderedValue::String(target) => Ok((target.clone(), TargetKind::Default)),
        OrderedValue::Object(entries) => {
            for (condition, nested) in entries {
                let kind = match condition.as_str() {
                    "types" if type_only => TargetKind::Types,
                    "browser" => TargetKind::Browser,
                    "import" => TargetKind::Import,
                    "default" => TargetKind::Default,
                    _ => continue,
                };
                match select_condition(nested, type_only) {
                    Ok((target, _)) => return Ok((target, kind)),
                    Err(message) if message.starts_with("exports has no matching") => continue,
                    Err(message) => return Err(message),
                }
            }
            Err("exports has no matching `browser`, `import`, or `default` condition".to_owned())
        }
        OrderedValue::Array => Err("exports condition arrays are not supported yet".to_owned()),
        OrderedValue::Other => Err("exports condition must select a string target".to_owned()),
    }
}

fn legacy_entry(
    manifest: &PackageManifest,
    package_name: &str,
    importer: &Path,
    source: &str,
    span: &Span,
) -> Result<(String, TargetKind), MyridError> {
    if let Some(OrderedValue::String(browser)) = &manifest.browser {
        return Ok((package_relative_target(browser), TargetKind::BrowserField));
    }
    if manifest.browser.is_some() {
        return Err(source_error(
            importer,
            source,
            span.start as usize,
            format!(
                "package `{package_name}` uses an unsupported `browser` object; only a browser entry string is supported"
            ),
        ));
    }
    if let Some(module) = &manifest.module {
        return Ok((package_relative_target(module), TargetKind::ModuleField));
    }
    if let Some(main) = &manifest.main {
        return Ok((package_relative_target(main), TargetKind::MainField));
    }
    Ok(("./index.mjs".to_owned(), TargetKind::Default))
}

fn package_relative_target(target: &str) -> String {
    if target.starts_with("./") {
        target.to_owned()
    } else {
        format!("./{target}")
    }
}

#[allow(clippy::too_many_arguments)]
fn resolve_target_path(
    package_root: &Path,
    target: &str,
    kind: TargetKind,
    type_only: bool,
    package_type: Option<&str>,
    package_name: &str,
    importer: &Path,
    source: &str,
    span: &Span,
) -> Result<PathBuf, MyridError> {
    let relative = target.strip_prefix("./").ok_or_else(|| {
        source_error(
            importer,
            source,
            span.start as usize,
            format!("package `{package_name}` has an invalid target `{target}`; targets must start with `./`"),
        )
    })?;
    if relative.is_empty() || target.contains(['\\', '?', '#']) {
        return Err(source_error(
            importer,
            source,
            span.start as usize,
            format!("package `{package_name}` has an invalid target `{target}`"),
        ));
    }
    let relative_path = Path::new(relative);
    if relative_path
        .components()
        .any(|component| !matches!(component, Component::Normal(_)))
    {
        return Err(source_error(
            importer,
            source,
            span.start as usize,
            format!("package `{package_name}` target `{target}` escapes its package boundary"),
        ));
    }
    let extension = relative_path.extension().and_then(|value| value.to_str());
    if type_only && extension.is_some() && !target.ends_with(".d.ts") {
        return Err(source_error(
            importer,
            source,
            span.start as usize,
            format!("package `{package_name}` type target `{target}` must end in `.d.ts`"),
        ));
    }
    if !type_only && !matches!(extension, None | Some("js" | "mjs")) {
        return Err(source_error(
            importer,
            source,
            span.start as usize,
            format!(
                "package `{package_name}` target `{target}` uses an unsupported browser module format; Myrid currently accepts `.js` and `.mjs` ESM JavaScript"
            ),
        ));
    }

    let mut candidates = vec![package_root.join(relative_path)];
    if extension.is_none() {
        candidates.clear();
        if type_only {
            candidates.push(package_root.join(relative_path.with_extension("d.ts")));
        } else {
            candidates.push(package_root.join(relative_path.with_extension("mjs")));
            candidates.push(package_root.join(relative_path.with_extension("js")));
        }
    }
    let mut last_error = None;
    for candidate in candidates {
        if !candidate.is_file() {
            continue;
        }
        let canonical = candidate.canonicalize().map_err(|error| {
            source_error(
                importer,
                source,
                span.start as usize,
                format!("cannot resolve `{target}` in package `{package_name}`: {error}"),
            )
        })?;
        if !canonical.starts_with(package_root) {
            return Err(source_error(
                importer,
                source,
                span.start as usize,
                format!(
                    "package `{package_name}` target `{target}` escapes its package through a symlink"
                ),
            ));
        }
        if !type_only
            && extension == Some("js")
            && package_type != Some("module")
            && matches!(kind, TargetKind::MainField | TargetKind::Default)
        {
            return Err(source_error(
                importer,
                source,
                span.start as usize,
                format!(
                    "package `{package_name}` selects `{target}` without explicit ESM metadata; it may be CommonJS. Use `.mjs`, `type: module`, `module`, or an `import`/`browser` export condition"
                ),
            ));
        }
        return Ok(canonical);
    }
    if type_only && extension == Some("d.ts") {
        last_error = Some("declaration target does not exist".to_owned());
    }
    Err(source_error(
        importer,
        source,
        span.start as usize,
        format!(
            "package `{package_name}` target `{target}` was not found{}",
            last_error
                .map(|error| format!(": {error}"))
                .unwrap_or_default()
        ),
    ))
}

fn is_node_builtin(specifier: &str) -> bool {
    matches!(
        specifier.split('/').next().unwrap_or_default(),
        "_http_agent"
            | "_http_client"
            | "_http_common"
            | "_http_incoming"
            | "_http_outgoing"
            | "_http_server"
            | "_tls_common"
            | "_tls_wrap"
            | "assert"
            | "buffer"
            | "child_process"
            | "cluster"
            | "console"
            | "constants"
            | "crypto"
            | "dgram"
            | "diagnostics_channel"
            | "dns"
            | "domain"
            | "events"
            | "fs"
            | "http"
            | "http2"
            | "https"
            | "inspector"
            | "module"
            | "net"
            | "os"
            | "path"
            | "perf_hooks"
            | "process"
            | "punycode"
            | "querystring"
            | "readline"
            | "repl"
            | "stream"
            | "string_decoder"
            | "sys"
            | "timers"
            | "tls"
            | "trace_events"
            | "tty"
            | "url"
            | "util"
            | "v8"
            | "vm"
            | "wasi"
            | "worker_threads"
            | "zlib"
    )
}

fn source_error(
    path: &Path,
    source: &str,
    offset: usize,
    message: impl Into<String>,
) -> MyridError {
    MyridError::source(path, Some(source_location(source, offset)), message)
}
