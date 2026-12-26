use std::{
    collections::BTreeMap,
    path::{Component, Path, PathBuf},
};

use serde::Deserialize;

use crate::{MyridError, error::source_location};

const CONFIG_FILE: &str = "myrid.toml";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ProjectConfig {
    pub(crate) entry: PathBuf,
    #[serde(default)]
    pub(crate) entries: BTreeMap<String, PathBuf>,
    #[serde(default = "default_output")]
    pub(crate) output: PathBuf,
    #[serde(default)]
    pub(crate) mode: BuildMode,
    #[serde(default)]
    pub(crate) build: BuildConfig,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct BuildConfig {
    #[serde(default = "default_base")]
    pub(crate) base: String,
    #[serde(default)]
    pub(crate) delivery: DeliveryMode,
}

impl Default for BuildConfig {
    fn default() -> Self {
        Self {
            base: default_base(),
            delivery: DeliveryMode::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub(crate) enum DeliveryMode {
    Eager,
    Progressive,
    #[default]
    Adaptive,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub(crate) enum BuildMode {
    Development,
    #[default]
    Production,
}

fn default_output() -> PathBuf {
    PathBuf::from("dist")
}

#[derive(Debug)]
pub(crate) struct DiscoveredProject {
    pub(crate) root_path: PathBuf,
    pub(crate) entry_path: PathBuf,
    pub(crate) entrypoints: BTreeMap<String, PathBuf>,
    pub(crate) output_path: PathBuf,
    pub(crate) mode: BuildMode,
    pub(crate) base: String,
    pub(crate) delivery: DeliveryMode,
}

pub(crate) struct OutputLocation {
    pub(crate) root_path: PathBuf,
    pub(crate) output_path: PathBuf,
}

fn default_base() -> String {
    "/".to_owned()
}

pub(crate) fn discover_project(project_dir: &Path) -> Result<DiscoveredProject, MyridError> {
    let root = project_dir
        .canonicalize()
        .map_err(|error| MyridError::io(project_dir, error))?;
    if !root.is_dir() {
        return Err(MyridError::config(
            project_dir,
            None,
            "project path must be a directory",
        ));
    }

    let config_path = root.join(CONFIG_FILE);
    let config_text = std::fs::read_to_string(&config_path)
        .map_err(|error| MyridError::io(&config_path, error))?;
    let config: ProjectConfig = toml::from_str(&config_text).map_err(|error| {
        let location = error
            .span()
            .map(|span| source_location(&config_text, span.start));
        MyridError::config(&config_path, location, error.to_string())
    })?;

    let entry_path = resolve_entry_path(&root, &config_path, &config.entry, true)?;
    let mut entrypoints = BTreeMap::from([("app".to_owned(), entry_path.clone())]);
    for (name, entry) in config.entries {
        if name == "app"
            || name.is_empty()
            || !name.chars().all(|character| {
                character.is_ascii_alphanumeric() || character == '_' || character == '-'
            })
        {
            return Err(MyridError::config(
                &config_path,
                None,
                format!(
                    "entry name `{name}` must contain only ASCII letters, digits, `_`, or `-`, and cannot be `app`"
                ),
            ));
        }
        let entry_path = resolve_entry_path(&root, &config_path, &entry, false)?;
        entrypoints.insert(name, entry_path);
    }

    let output_relative = validate_relative_path(&config_path, &config.output, "output directory")?;
    let output_path = resolve_output_path(&root, &config_path, &output_relative)?;
    let base = normalize_asset_base(&config_path, &config.build.base)?;

    Ok(DiscoveredProject {
        root_path: root,
        entry_path,
        entrypoints,
        output_path,
        mode: config.mode,
        base,
        delivery: config.build.delivery,
    })
}

/// Read the configured project/output locations without requiring the source entry to exist.
pub(crate) fn discover_output_location(project_dir: &Path) -> Result<OutputLocation, MyridError> {
    let root = project_dir
        .canonicalize()
        .map_err(|error| MyridError::io(project_dir, error))?;
    if !root.is_dir() {
        return Err(MyridError::config(
            project_dir,
            None,
            "project path must be a directory",
        ));
    }
    let config_path = root.join(CONFIG_FILE);
    let config_text = std::fs::read_to_string(&config_path)
        .map_err(|error| MyridError::io(&config_path, error))?;
    let config: ProjectConfig = toml::from_str(&config_text).map_err(|error| {
        let location = error
            .span()
            .map(|span| source_location(&config_text, span.start));
        MyridError::config(&config_path, location, error.to_string())
    })?;
    let output_relative = validate_relative_path(&config_path, &config.output, "output directory")?;
    let output_path = resolve_output_path(&root, &config_path, &output_relative)?;
    Ok(OutputLocation {
        root_path: root,
        output_path,
    })
}

fn normalize_asset_base(config_path: &Path, value: &str) -> Result<String, MyridError> {
    let trimmed = value.trim();
    if !trimmed.starts_with('/')
        || trimmed.starts_with("//")
        || trimmed.contains(['\\', '?', '#'])
        || trimmed.contains('%')
        || trimmed.split('/').any(|part| part == "." || part == "..")
        || trimmed.chars().any(char::is_control)
    {
        return Err(MyridError::config(
            config_path,
            None,
            "build.base must be an origin-relative path without query, fragment, or traversal",
        ));
    }
    let normalized = trimmed
        .split('/')
        .filter(|part| !part.is_empty())
        .map(encode_asset_base_segment)
        .collect::<Vec<_>>()
        .join("/");
    if normalized.is_empty() {
        Ok("/".to_owned())
    } else {
        Ok(format!("/{normalized}/"))
    }
}

fn encode_asset_base_segment(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.as_bytes() {
        if byte.is_ascii_alphanumeric() || matches!(*byte, b'-' | b'_' | b'.' | b'~') {
            encoded.push(char::from(*byte));
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

fn resolve_entry_path(
    root: &Path,
    config_path: &Path,
    value: &Path,
    require_tsx: bool,
) -> Result<PathBuf, MyridError> {
    let relative = validate_relative_path(config_path, value, "entry point")?;
    let path = root.join(relative);
    let canonical = path
        .canonicalize()
        .map_err(|error| MyridError::io(&path, error))?;
    if !canonical.starts_with(root) {
        return Err(MyridError::config(
            config_path,
            None,
            "entry point must resolve inside the project directory",
        ));
    }
    if !canonical.is_file() {
        return Err(MyridError::config(
            config_path,
            None,
            "entry point must be a file",
        ));
    }
    let extension = canonical.extension().and_then(|value| value.to_str());
    let supported = if require_tsx {
        extension == Some("tsx")
    } else {
        matches!(extension, Some("ts" | "tsx"))
    };
    if !supported {
        let message = if require_tsx {
            "the primary `entry` must point to a .tsx file"
        } else {
            "additional entries must point to .ts or .tsx files"
        };
        return Err(MyridError::config(config_path, None, message));
    }
    Ok(canonical)
}

fn validate_relative_path(
    config_path: &Path,
    value: &Path,
    description: &str,
) -> Result<PathBuf, MyridError> {
    if value.as_os_str().is_empty()
        || value.is_absolute()
        || value
            .components()
            .any(|part| matches!(part, Component::ParentDir | Component::Prefix(_)))
    {
        return Err(MyridError::config(
            config_path,
            None,
            format!("{description} must be a non-empty relative path without `..`"),
        ));
    }
    Ok(value.to_path_buf())
}

fn resolve_output_path(
    root: &Path,
    config_path: &Path,
    output_relative: &Path,
) -> Result<PathBuf, MyridError> {
    if output_relative == Path::new(".") {
        return Err(MyridError::config(
            config_path,
            None,
            "output directory must be a project-local subdirectory, not the project root",
        ));
    }
    let requested = root.join(output_relative);
    if requested.exists() {
        let canonical = requested
            .canonicalize()
            .map_err(|error| MyridError::io(&requested, error))?;
        if canonical == root {
            return Err(MyridError::config(
                config_path,
                None,
                "output directory must be a project-local subdirectory, not the project root",
            ));
        }
        if canonical.starts_with(root) && canonical.is_dir() {
            return Ok(canonical);
        }
        return Err(MyridError::config(
            config_path,
            None,
            "output directory must be a directory inside the project directory",
        ));
    }

    let mut existing_parent = requested.as_path();
    while !existing_parent.exists() {
        existing_parent = existing_parent.parent().ok_or_else(|| {
            MyridError::config(
                config_path,
                None,
                "output directory has no project-local parent",
            )
        })?;
    }
    let canonical_parent = existing_parent
        .canonicalize()
        .map_err(|error| MyridError::io(existing_parent, error))?;
    if !canonical_parent.starts_with(root) {
        return Err(MyridError::config(
            config_path,
            None,
            "output directory must resolve inside the project directory",
        ));
    }
    let remaining = requested.strip_prefix(existing_parent).map_err(|_| {
        MyridError::config(config_path, None, "could not resolve the output directory")
    })?;
    Ok(canonical_parent.join(remaining))
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        path::PathBuf,
        sync::atomic::{AtomicU64, Ordering},
    };

    use super::discover_project;

    static NEXT_TEST_DIR: AtomicU64 = AtomicU64::new(0);

    struct TestDirectory(PathBuf);

    impl TestDirectory {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "myrid-config-test-{}-{}",
                std::process::id(),
                NEXT_TEST_DIR.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(path.join("src")).expect("create temporary project");
            Self(path)
        }
    }

    impl Drop for TestDirectory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn discovers_entry_and_default_output() {
        let project = TestDirectory::new();
        fs::write(project.0.join("myrid.toml"), "entry = \"src/main.tsx\"\n")
            .expect("write configuration");
        fs::write(
            project.0.join("src/main.tsx"),
            "function App() { return <main />; }",
        )
        .expect("write entry");

        let discovered = discover_project(&project.0).expect("discover project");
        assert_eq!(
            discovered.output_path,
            project
                .0
                .canonicalize()
                .expect("canonical root")
                .join("dist")
        );
        assert!(discovered.entry_path.ends_with("src/main.tsx"));
        assert_eq!(
            discovered.entrypoints.get("app"),
            Some(&discovered.entry_path)
        );
    }

    #[test]
    fn discovers_named_additional_entrypoints() {
        let project = TestDirectory::new();
        fs::write(
            project.0.join("myrid.toml"),
            "entry = \"src/main.tsx\"\n[entries]\nadmin = \"src/admin.ts\"\n",
        )
        .expect("write configuration");
        fs::write(
            project.0.join("src/main.tsx"),
            "function App() { return <main />; }",
        )
        .expect("write app entry");
        fs::write(project.0.join("src/admin.ts"), "export const admin = true;")
            .expect("write admin entry");

        let discovered = discover_project(&project.0).expect("discover project entries");
        assert!(discovered.entrypoints["admin"].ends_with("src/admin.ts"));
        assert!(discovered.entrypoints["app"].ends_with("src/main.tsx"));
    }

    #[test]
    fn rejects_paths_that_escape_the_project() {
        let project = TestDirectory::new();
        fs::write(
            project.0.join("myrid.toml"),
            "entry = \"../outside.tsx\"\noutput = \"dist\"\n",
        )
        .expect("write configuration");

        let error = discover_project(&project.0).expect_err("parent traversal should fail");
        assert!(
            error
                .to_string()
                .contains("entry point must be a non-empty relative path")
        );
    }

    #[test]
    fn rejects_the_project_root_as_the_output_directory() {
        let project = TestDirectory::new();
        fs::write(
            project.0.join("myrid.toml"),
            "entry = \"src/main.tsx\"\noutput = \".\"\n",
        )
        .expect("write configuration");
        fs::write(
            project.0.join("src/main.tsx"),
            "function App() { return <main />; }",
        )
        .expect("write entry");

        let error = discover_project(&project.0).expect_err("project root is not an output dir");
        assert!(error.to_string().contains("project-local subdirectory"));
    }

    #[test]
    fn reports_configuration_syntax_location() {
        let project = TestDirectory::new();
        fs::write(project.0.join("myrid.toml"), "entry =\n").expect("write configuration");

        let error = discover_project(&project.0).expect_err("invalid TOML should fail");
        assert!(
            error
                .to_string()
                .starts_with(&format!("{}:1:", project.0.join("myrid.toml").display()))
        );
    }

    #[test]
    fn rejects_asset_bases_that_escape_the_public_root() {
        let project = TestDirectory::new();
        fs::write(
            project.0.join("myrid.toml"),
            "entry = \"src/main.tsx\"\n[build]\nbase = \"/../outside/\"\n",
        )
        .expect("write configuration");
        fs::write(
            project.0.join("src/main.tsx"),
            "function App() { return <main />; }",
        )
        .expect("write entry");
        let error = discover_project(&project.0).expect_err("reject traversal base");
        assert!(
            format!("{error:?}").contains("must be an origin-relative path"),
            "{error:?}"
        );
    }

    #[test]
    fn normalizes_and_encodes_asset_base_segments() {
        let project = TestDirectory::new();
        fs::write(
            project.0.join("myrid.toml"),
            "entry = \"src/main.tsx\"\n[build]\nbase = \"/my app/caf\u{00e9}//\"\n",
        )
        .expect("write project config");
        fs::write(
            project.0.join("src/main.tsx"),
            "function App() { return <main />; }",
        )
        .expect("write entry");

        let project = discover_project(&project.0).expect("discover normalized base");
        assert_eq!(project.base, "/my%20app/caf%C3%A9/");
    }

    #[test]
    fn rejects_ambiguous_and_unsafe_asset_base_paths() {
        for base in [
            "relative",
            "//cdn.example/app",
            "/app/%2e%2e",
            "/app?x=1",
            "/app#x",
            "/app\\x",
            "/../outside",
        ] {
            let project = TestDirectory::new();
            fs::write(
                project.0.join("myrid.toml"),
                format!(
                    "entry = \"src/main.tsx\"\n[build]\nbase = {}\n",
                    toml::Value::String(base.to_owned())
                ),
            )
            .expect("write project config");
            fs::write(
                project.0.join("src/main.tsx"),
                "function App() { return <main />; }",
            )
            .expect("write entry");

            let error = discover_project(&project.0).expect_err("reject unsafe base");
            assert!(
                error.to_string().contains("origin-relative path"),
                "{base}: {error}"
            );
        }
    }
}
