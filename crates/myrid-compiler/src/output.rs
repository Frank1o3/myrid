use std::{fs, path::Path};

use crate::{MyridError, config::discover_project, tsx::compile_tsx};

const RUNTIME_SOURCE: &str = include_str!("../../../packages/myrid-runtime/src/index.js");

/// Details about files written by [`build_project`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BuildReport {
    /// Absolute path to the project entry point.
    pub entry: std::path::PathBuf,
    /// Absolute path to the output directory.
    pub output_dir: std::path::PathBuf,
    /// Absolute path to the generated JavaScript module.
    pub javascript: std::path::PathBuf,
    /// Absolute path to the generated HTML document.
    pub html: std::path::PathBuf,
    /// Absolute path to the copied browser runtime used by the generated mount.
    pub runtime: Option<std::path::PathBuf>,
}

/// Compile a project containing a `myrid.toml` file into static browser output.
///
/// The output consists of `index.html`, `assets/app.js`, and `assets/runtime.js`.
/// Existing output files with those exact names are replaced; other files are left alone.
pub fn build_project(project_dir: impl AsRef<Path>) -> Result<BuildReport, MyridError> {
    let project = discover_project(project_dir.as_ref())?;
    let source = fs::read_to_string(&project.entry_path)
        .map_err(|error| MyridError::io(&project.entry_path, error))?;
    let compiled = compile_tsx(&project.entry_path, &source)?;

    let assets_dir = project.output_path.join("assets");
    fs::create_dir_all(&assets_dir).map_err(|error| MyridError::io(&assets_dir, error))?;

    let javascript = assets_dir.join("app.js");
    fs::write(&javascript, compiled.javascript)
        .map_err(|error| MyridError::io(&javascript, error))?;

    let runtime = if compiled.needs_runtime {
        let path = assets_dir.join("runtime.js");
        fs::write(&path, RUNTIME_SOURCE).map_err(|error| MyridError::io(&path, error))?;
        Some(path)
    } else {
        None
    };

    let html = project.output_path.join("index.html");
    fs::write(&html, index_html()).map_err(|error| MyridError::io(&html, error))?;

    Ok(BuildReport {
        entry: project.entry_path,
        output_dir: project.output_path,
        javascript,
        html,
        runtime,
    })
}

fn index_html() -> &'static str {
    "<!doctype html>\n\
     <html lang=\"en\">\n\
     <head>\n\
     \u{20}<meta charset=\"utf-8\">\n\
     \u{20}<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
     \u{20}<title>Myrid</title>\n\
     </head>\n\
     <body>\n\
     \u{20}<div id=\"app\"></div>\n\
     \u{20}<script type=\"module\" src=\"./assets/app.js\"></script>\n\
     </body>\n\
     </html>\n"
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        path::PathBuf,
        sync::atomic::{AtomicU64, Ordering},
    };

    use super::build_project;

    static NEXT_TEST_DIR: AtomicU64 = AtomicU64::new(0);

    struct TestDirectory(PathBuf);

    impl TestDirectory {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "myrid-output-test-{}-{}",
                std::process::id(),
                NEXT_TEST_DIR.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(path.join("src")).expect("create temporary project");
            fs::write(path.join("myrid.toml"), "entry = \"src/main.tsx\"\n")
                .expect("write project config");
            fs::write(
                path.join("src/main.tsx"),
                "function App() { return <main><h1>Hello</h1><button onClick={() => alert(\"Hi\")}>Go</button></main>; }",
            )
            .expect("write entry point");
            Self(path)
        }
    }

    impl Drop for TestDirectory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn writes_html_and_a_browser_module() {
        let project = TestDirectory::new();
        let report = build_project(&project.0).expect("build sample project");

        assert_eq!(report.html, project.0.join("dist/index.html"));
        assert_eq!(report.javascript, project.0.join("dist/assets/app.js"));
        let html = fs::read_to_string(report.html).expect("read generated HTML");
        let javascript = fs::read_to_string(report.javascript).expect("read generated JS");
        assert!(html.contains("./assets/app.js"));
        assert!(javascript.contains("__myridDocument.createElement(\"main\")"));
        assert!(report.runtime.is_some());
        for forbidden in ["React", "require(", "process.", "Buffer", "node:"] {
            assert!(
                !javascript.contains(forbidden),
                "unexpected `{forbidden}` in generated code"
            );
        }
    }

    #[test]
    fn resolves_runtime_imports_to_a_separate_output_asset() {
        let project = TestDirectory::new();
        fs::write(
            project.0.join("src/main.tsx"),
            "import { signal } from '@myrid/runtime'; function App() { const value = signal(1); return <p>{value.get()}</p>; }",
        )
        .expect("write reactive project entry");

        let report = build_project(&project.0).expect("build reactive project");
        let runtime = report.runtime.expect("runtime should be emitted");
        assert_eq!(runtime, project.0.join("dist/assets/runtime.js"));
        let javascript = fs::read_to_string(report.javascript).expect("read generated JS");
        assert!(javascript.contains("from \"./runtime.js\""));
        assert!(javascript.contains("export { __myridMountApp as mountApp };"));
        assert!(javascript.contains("export default __myridMountApp();"));
        let runtime_source = fs::read_to_string(runtime).expect("read copied runtime");
        assert!(runtime_source.contains("export function signal"));
        assert!(runtime_source.contains("export function effect"));
        assert!(runtime_source.contains("export function createOwner"));
    }
}
