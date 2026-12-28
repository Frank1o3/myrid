use std::{
    env,
    ffi::OsStr,
    fs::{self, OpenOptions},
    io::Write,
    path::{Component, Path, PathBuf},
};

const RUNTIME_SOURCE: &str = include_str!("../../../../packages/myrid-runtime/src/index.js");
const RUNTIME_TYPES: &str = include_str!("../../../../packages/myrid-runtime/types/index.d.ts");
const RUNTIME_JSX_TYPES: &str = include_str!("../../../../packages/myrid-runtime/types/jsx.d.ts");
const RUNTIME_ASSET_TYPES: &str =
    include_str!("../../../../packages/myrid-runtime/types/assets.d.ts");
const LICENSE: &str = include_str!("../../../../LICENSE");
const RUNTIME_MODULES: &[(&str, &str)] = &[
    (
        "async-view.js",
        include_str!("../../../../packages/myrid-runtime/src/async-view.js"),
    ),
    (
        "boundary.js",
        include_str!("../../../../packages/myrid-runtime/src/boundary.js"),
    ),
    (
        "children.js",
        include_str!("../../../../packages/myrid-runtime/src/children.js"),
    ),
    (
        "component.js",
        include_str!("../../../../packages/myrid-runtime/src/component.js"),
    ),
    (
        "computed.js",
        include_str!("../../../../packages/myrid-runtime/src/computed.js"),
    ),
    (
        "context.js",
        include_str!("../../../../packages/myrid-runtime/src/context.js"),
    ),
    (
        "disposal.js",
        include_str!("../../../../packages/myrid-runtime/src/disposal.js"),
    ),
    (
        "dom.js",
        include_str!("../../../../packages/myrid-runtime/src/dom.js"),
    ),
    (
        "effect.js",
        include_str!("../../../../packages/myrid-runtime/src/effect.js"),
    ),
    (
        "errors.js",
        include_str!("../../../../packages/myrid-runtime/src/errors.js"),
    ),
    (
        "events.js",
        include_str!("../../../../packages/myrid-runtime/src/events.js"),
    ),
    (
        "insert.js",
        include_str!("../../../../packages/myrid-runtime/src/insert.js"),
    ),
    (
        "owner.js",
        include_str!("../../../../packages/myrid-runtime/src/owner.js"),
    ),
    (
        "preload.js",
        include_str!("../../../../packages/myrid-runtime/src/preload.js"),
    ),
    (
        "props.js",
        include_str!("../../../../packages/myrid-runtime/src/props.js"),
    ),
    (
        "provider.js",
        include_str!("../../../../packages/myrid-runtime/src/provider.js"),
    ),
    (
        "reactivity.js",
        include_str!("../../../../packages/myrid-runtime/src/reactivity.js"),
    ),
    (
        "render.js",
        include_str!("../../../../packages/myrid-runtime/src/render.js"),
    ),
    (
        "resource.js",
        include_str!("../../../../packages/myrid-runtime/src/resource.js"),
    ),
    (
        "scheduler.js",
        include_str!("../../../../packages/myrid-runtime/src/scheduler.js"),
    ),
    (
        "signal.js",
        include_str!("../../../../packages/myrid-runtime/src/signal.js"),
    ),
    (
        "stylesheets.js",
        include_str!("../../../../packages/myrid-runtime/src/stylesheets.js"),
    ),
];

pub(crate) fn init(project_name: Option<&OsStr>) -> Result<PathBuf, String> {
    let current = env::current_dir()
        .map_err(|error| format!("could not read the current directory: {error}"))?;
    initialize_at(&current, project_name)
}

fn initialize_at(parent: &Path, project_name: Option<&OsStr>) -> Result<PathBuf, String> {
    let parent = parent.canonicalize().map_err(|error| {
        format!(
            "could not open parent directory `{}`: {error}",
            parent.display()
        )
    })?;
    let root = match project_name {
        Some(name) => {
            validate_project_name(name)?;
            let target = parent.join(name);
            match fs::symlink_metadata(&target) {
                Ok(metadata) if metadata.file_type().is_symlink() => {
                    return Err(format!(
                        "refusing to initialize through project symlink `{}`",
                        target.display()
                    ));
                }
                Ok(metadata) if !metadata.is_dir() => {
                    return Err(format!(
                        "project path `{}` exists and is not a directory",
                        target.display()
                    ));
                }
                Ok(_) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    fs::create_dir(&target).map_err(|error| {
                        format!(
                            "could not create project directory `{}`: {error}",
                            target.display()
                        )
                    })?;
                }
                Err(error) => {
                    return Err(format!("could not inspect `{}`: {error}", target.display()));
                }
            }
            target
        }
        None => parent.clone(),
    };
    let root = root.canonicalize().map_err(|error| {
        format!(
            "could not resolve project directory `{}`: {error}",
            root.display()
        )
    })?;
    let directory_name = project_name
        .map(OsStr::to_string_lossy)
        .map(|name| name.into_owned())
        .or_else(|| {
            root.file_name()
                .map(|name| name.to_string_lossy().into_owned())
        })
        .unwrap_or_else(|| "myrid-app".to_owned());
    let package_name = npm_package_name(&directory_name);
    let files = scaffold_files(&package_name);

    preflight_files(&root, &files)?;
    write_files(&root, &files)?;
    Ok(root)
}

fn validate_project_name(name: &OsStr) -> Result<(), String> {
    let path = Path::new(name);
    let mut components = path.components();
    if !matches!(components.next(), Some(Component::Normal(_))) || components.next().is_some() {
        return Err("project name must be a single directory name".to_owned());
    }
    Ok(())
}

fn npm_package_name(value: &str) -> String {
    let mut name = String::new();
    for character in value.chars() {
        if character.is_ascii_alphanumeric() {
            name.push(character.to_ascii_lowercase());
        } else if !name.is_empty() && !name.ends_with('-') {
            name.push('-');
        }
        if name.len() >= 100 {
            break;
        }
    }
    let name = name.trim_matches('-');
    if name.is_empty() {
        "myrid-app".to_owned()
    } else {
        name.to_owned()
    }
}

fn scaffold_files(package_name: &str) -> Vec<(PathBuf, String)> {
    let mut files = vec![
        (
            PathBuf::from("myrid.toml"),
            "entry = \"frontend/main.tsx\"\noutput = \"dist\"\n".to_owned(),
        ),
        (
            PathBuf::from("package.json"),
            format!(
                r#"{{
  "name": "{package_name}",
  "private": true,
  "type": "module",
  "scripts": {{
    "build": "myrid build",
    "check": "myrid check"
  }},
  "dependencies": {{
    "@myrid/runtime": "file:vendor/myrid-runtime"
  }},
  "devDependencies": {{
    "typescript": "7.1.2"
  }}
}}
"#
            ),
        ),
        (
            PathBuf::from("tsconfig.json"),
            r#"{
  "compilerOptions": {
    "target": "ES2022",
    "module": "ESNext",
    "moduleResolution": "bundler",
    "jsx": "preserve",
    "strict": true,
    "noEmit": true
  },
  "include": ["frontend/**/*.ts", "frontend/**/*.tsx"]
}
"#
            .to_owned(),
        ),
        (
            PathBuf::from("frontend/index.html"),
            r#"<!doctype html>
<html lang="en">
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <title>Myrid application</title>
  </head>
  <body>
    <div id="app"></div>
  </body>
</html>
"#
            .to_owned(),
        ),
        (
            PathBuf::from("frontend/main.tsx"),
            r#"import { signal } from "@myrid/runtime";

const count = signal(0);

export function App() {
  return (
    <main>
      <h1>Myrid application</h1>
      <p>Count: {count.get()}</p>
      <button id="increment" onClick={() => count.update((value) => value + 1)}>
        Increment
      </button>
    </main>
  );
}
"#
            .to_owned(),
        ),
        (
            PathBuf::from("frontend/myrid-jsx.d.ts"),
            r#"import type { MyridChildren } from "@myrid/runtime";

declare global {
  namespace JSX {
    type Element = Node;
    interface ElementChildrenAttribute { children: {}; }
    interface IntrinsicElements {
      [elementName: string]: {
        children?: MyridChildren;
        id?: string;
        className?: string;
        onClick?: (event: MouseEvent) => void;
        [attribute: string]: unknown;
      };
    }
  }
}

export {};
"#
            .to_owned(),
        ),
        (
            PathBuf::from("vendor/myrid-runtime/package.json"),
            r#"{
  "name": "@myrid/runtime",
  "version": "0.1.0",
  "private": true,
  "type": "module",
  "license": "BSD-3-Clause",
  "exports": {
    ".": {
      "types": "./types/index.d.ts",
      "import": "./src/index.js"
    }
  }
}
"#
            .to_owned(),
        ),
        (
            PathBuf::from("vendor/myrid-runtime/src/index.js"),
            RUNTIME_SOURCE.to_owned(),
        ),
        (
            PathBuf::from("vendor/myrid-runtime/types/index.d.ts"),
            RUNTIME_TYPES.to_owned(),
        ),
        (
            PathBuf::from("vendor/myrid-runtime/types/jsx.d.ts"),
            RUNTIME_JSX_TYPES.to_owned(),
        ),
        (
            PathBuf::from("vendor/myrid-runtime/types/assets.d.ts"),
            RUNTIME_ASSET_TYPES.to_owned(),
        ),
        (
            PathBuf::from("vendor/myrid-runtime/LICENSE"),
            LICENSE.to_owned(),
        ),
    ];
    files.extend(RUNTIME_MODULES.iter().map(|(name, source)| {
        (
            PathBuf::from(format!("vendor/myrid-runtime/src/{name}")),
            (*source).to_owned(),
        )
    }));
    files
}

fn preflight_files(root: &Path, files: &[(PathBuf, String)]) -> Result<(), String> {
    for (relative, _) in files {
        let parent = relative.parent().unwrap_or_else(|| Path::new("."));
        let mut directory = root.to_path_buf();
        for component in parent.components() {
            let Component::Normal(component) = component else {
                continue;
            };
            directory.push(component);
            match fs::symlink_metadata(&directory) {
                Ok(metadata) if metadata.file_type().is_symlink() => {
                    return Err(format!(
                        "refusing to write through directory symlink `{}`",
                        directory.display()
                    ));
                }
                Ok(metadata) if !metadata.is_dir() => {
                    return Err(format!(
                        "scaffold directory `{}` is not a directory",
                        directory.display()
                    ));
                }
                Ok(_) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    return Err(format!(
                        "could not inspect `{}`: {error}",
                        directory.display()
                    ));
                }
            }
        }

        let target = root.join(relative);
        match fs::symlink_metadata(&target) {
            Ok(_) => {
                return Err(format!(
                    "refusing to overwrite existing file `{}`",
                    target.display()
                ));
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("could not inspect `{}`: {error}", target.display())),
        }
    }
    Ok(())
}

fn write_files(root: &Path, files: &[(PathBuf, String)]) -> Result<(), String> {
    let mut created = Vec::new();
    for (relative, contents) in files {
        let target = root.join(relative);
        let parent = target
            .parent()
            .expect("scaffold files have parent directories");
        if let Err(error) = fs::create_dir_all(parent) {
            remove_created_files(&created);
            return Err(format!("could not create `{}`: {error}", parent.display()));
        }
        let mut file = match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&target)
        {
            Ok(file) => file,
            Err(error) => {
                remove_created_files(&created);
                return Err(format!(
                    "could not create `{}` without overwriting it: {error}",
                    target.display()
                ));
            }
        };
        created.push(target.clone());
        if let Err(error) = file.write_all(contents.as_bytes()) {
            remove_created_files(&created);
            return Err(format!("could not write `{}`: {error}", target.display()));
        }
    }
    Ok(())
}

fn remove_created_files(paths: &[PathBuf]) {
    for path in paths.iter().rev() {
        let _ = fs::remove_file(path);
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use std::{
        ffi::OsStr,
        fs,
        path::PathBuf,
        sync::atomic::{AtomicU64, Ordering},
    };

    use myrid_compiler::analysis::{SourceKind, analyze_module};

    use super::initialize_at;

    static NEXT_TEST_DIR: AtomicU64 = AtomicU64::new(0);

    struct TestDirectory(PathBuf);

    impl TestDirectory {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "myrid-init-test-{}-{}",
                std::process::id(),
                NEXT_TEST_DIR.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&path).expect("create test parent");
            Self(path)
        }
    }

    impl Drop for TestDirectory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn initializes_a_named_project_with_local_runtime_and_optional_router() {
        let parent = TestDirectory::new();
        let project =
            initialize_at(&parent.0, Some(OsStr::new("my-app"))).expect("initialize named project");

        for path in [
            "myrid.toml",
            "package.json",
            "tsconfig.json",
            "frontend/index.html",
            "frontend/main.tsx",
            "vendor/myrid-runtime/package.json",
            "vendor/myrid-runtime/src/index.js",
            "vendor/myrid-runtime/types/index.d.ts",
            "vendor/myrid-runtime/LICENSE",
        ] {
            assert!(
                project.join(path).is_file(),
                "missing scaffold file `{path}`"
            );
        }
        let package = fs::read_to_string(project.join("package.json")).expect("read package.json");
        assert!(package.contains("\"@myrid/runtime\": \"file:vendor/myrid-runtime\""));
        assert!(!package.contains("@myrid/router"));
        assert!(!project.join("package-lock.json").exists());

        let mut pending = vec![PathBuf::from("vendor/myrid-runtime/src/index.js")];
        let mut visited = BTreeSet::new();
        while let Some(module_path) = pending.pop() {
            if !visited.insert(module_path.clone()) {
                continue;
            }
            let source = fs::read_to_string(project.join(&module_path)).unwrap_or_else(|error| {
                panic!("read vendored module `{}`: {error}", module_path.display())
            });
            let analysis =
                analyze_module(&source, SourceKind::JavaScript).unwrap_or_else(|error| {
                    panic!(
                        "analyze vendored module `{}`: {error}",
                        module_path.display()
                    )
                });
            let dependencies = analysis
                .imports
                .iter()
                .map(|import| import.source.as_str())
                .chain(
                    analysis
                        .exports
                        .iter()
                        .filter_map(|export| export.source.as_deref()),
                );
            for specifier in dependencies.filter(|specifier| specifier.starts_with('.')) {
                let dependency = module_path
                    .parent()
                    .expect("runtime source module has a parent")
                    .join(specifier);
                assert!(
                    project.join(&dependency).is_file(),
                    "vendored runtime module `{}` imports missing `{}`",
                    module_path.display(),
                    dependency.display()
                );
                pending.push(dependency);
            }
        }
    }

    #[test]
    fn initializes_the_current_directory_without_overwriting_existing_files() {
        let project = TestDirectory::new();
        let root = initialize_at(&project.0, None).expect("initialize current directory");
        assert_eq!(root, project.0.canonicalize().expect("canonical test dir"));

        let original = TestDirectory::new();
        fs::write(original.0.join("myrid.toml"), "user configuration\n")
            .expect("write existing user config");
        let error = initialize_at(&original.0, None).expect_err("must preserve user files");
        assert!(error.contains("refusing to overwrite"));
        assert_eq!(
            fs::read_to_string(original.0.join("myrid.toml")).expect("read existing config"),
            "user configuration\n"
        );
        assert!(!original.0.join("package.json").exists());
    }

    #[test]
    fn rejects_project_names_that_escape_the_current_directory() {
        let parent = TestDirectory::new();
        let error = initialize_at(&parent.0, Some(OsStr::new("../outside")))
            .expect_err("reject parent path in project name");
        assert!(error.contains("single directory name"));
        assert_eq!(fs::read_dir(&parent.0).expect("read parent").count(), 0);
    }

    #[cfg(unix)]
    #[test]
    fn refuses_project_and_scaffold_directory_symlinks() {
        use std::os::unix::fs::symlink;

        let parent = TestDirectory::new();
        let outside = TestDirectory::new();
        symlink(&outside.0, parent.0.join("linked-project")).expect("create named project symlink");
        let named_error = initialize_at(&parent.0, Some(OsStr::new("linked-project")))
            .expect_err("reject named project symlink");
        assert!(named_error.contains("project symlink"));

        let project = TestDirectory::new();
        symlink(&outside.0, project.0.join("frontend")).expect("create scaffold directory symlink");
        let nested_error =
            initialize_at(&project.0, None).expect_err("reject scaffold directory symlink");
        assert!(nested_error.contains("directory symlink"));
        assert!(!project.0.join("myrid.toml").exists());
        assert_eq!(
            fs::read_dir(&outside.0)
                .expect("read outside directory")
                .count(),
            0
        );
    }
}
