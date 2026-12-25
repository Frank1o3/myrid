use std::path::{Component, Path, PathBuf};

use serde::Deserialize;

use crate::{MyridError, error::source_location};

const CONFIG_FILE: &str = "myrid.toml";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ProjectConfig {
    pub(crate) entry: PathBuf,
    #[serde(default = "default_output")]
    pub(crate) output: PathBuf,
}

fn default_output() -> PathBuf {
    PathBuf::from("dist")
}

#[derive(Debug)]
pub(crate) struct DiscoveredProject {
    pub(crate) entry_path: PathBuf,
    pub(crate) output_path: PathBuf,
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

    let entry_relative = validate_relative_path(&config_path, &config.entry, "entry point")?;
    let entry_path = root.join(entry_relative);
    let canonical_entry = entry_path
        .canonicalize()
        .map_err(|error| MyridError::io(&entry_path, error))?;
    if !canonical_entry.starts_with(&root) {
        return Err(MyridError::config(
            &config_path,
            None,
            "entry point must resolve inside the project directory",
        ));
    }
    if !canonical_entry.is_file() {
        return Err(MyridError::config(
            &config_path,
            None,
            "entry point must be a file",
        ));
    }
    if canonical_entry
        .extension()
        .is_none_or(|extension| extension != "tsx")
    {
        return Err(MyridError::config(
            &config_path,
            None,
            "the initial compiler accepts a .tsx entry point",
        ));
    }

    let output_relative = validate_relative_path(&config_path, &config.output, "output directory")?;
    let output_path = resolve_output_path(&root, &config_path, &output_relative)?;

    Ok(DiscoveredProject {
        entry_path: canonical_entry,
        output_path,
    })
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
    let requested = root.join(output_relative);
    if requested.exists() {
        let canonical = requested
            .canonicalize()
            .map_err(|error| MyridError::io(&requested, error))?;
        if canonical.starts_with(root) {
            return Ok(canonical);
        }
        return Err(MyridError::config(
            config_path,
            None,
            "output directory must resolve inside the project directory",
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
}
