use std::{env, ffi::OsString, path::PathBuf, process::ExitCode};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("myrid: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    run_with_args(env::args_os().skip(1))
}

fn run_with_args(args: impl IntoIterator<Item = OsString>) -> Result<(), String> {
    let mut arguments = args.into_iter();
    let Some(command) = arguments.next() else {
        return Err("usage: myrid build [PROJECT_DIR]".to_owned());
    };
    if command != "build" {
        return Err(format!(
            "unknown command `{}`; expected `build`",
            command.to_string_lossy()
        ));
    }
    let project_dir = match arguments.next() {
        Some(path) => PathBuf::from(path),
        None => env::current_dir()
            .map_err(|error| format!("could not read the current directory: {error}"))?,
    };
    if arguments.next().is_some() {
        return Err("usage: myrid build [PROJECT_DIR]".to_owned());
    }

    let report = myrid_compiler::build_project(project_dir).map_err(|error| error.to_string())?;
    println!("built {}", report.output_dir.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::{
        ffi::OsString,
        fs,
        path::PathBuf,
        sync::atomic::{AtomicU64, Ordering},
    };

    use super::run_with_args;

    static NEXT_TEST_DIR: AtomicU64 = AtomicU64::new(0);

    struct TestDirectory(PathBuf);

    impl TestDirectory {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "myrid-cli-test-{}-{}",
                std::process::id(),
                NEXT_TEST_DIR.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(path.join("src")).expect("create temporary project");
            fs::write(path.join("myrid.toml"), "entry = \"src/main.tsx\"\n")
                .expect("write project configuration");
            fs::write(
                path.join("src/main.tsx"),
                "function App() { return <main>Hello</main>; }",
            )
            .expect("write project entry");
            Self(path)
        }
    }

    impl Drop for TestDirectory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn args(values: &[&str]) -> Vec<OsString> {
        values.iter().map(OsString::from).collect()
    }

    #[test]
    fn missing_command_reports_usage() {
        assert_eq!(
            run_with_args(args(&[])).expect_err("missing command should fail"),
            "usage: myrid build [PROJECT_DIR]"
        );
    }

    #[test]
    fn unknown_command_is_reported() {
        assert!(
            run_with_args(args(&["serve"]))
                .expect_err("unknown command should fail")
                .contains("unknown command `serve`")
        );
    }

    #[test]
    fn build_command_writes_the_project_output() {
        let project = TestDirectory::new();
        run_with_args([OsString::from("build"), project.0.clone().into_os_string()])
            .expect("build command succeeds");
        assert!(project.0.join("dist/index.html").is_file());
        assert!(project.0.join("dist/manifest.json").is_file());
        let assets = fs::read_dir(project.0.join("dist/assets"))
            .expect("read generated assets")
            .map(|entry| entry.expect("read asset entry").path())
            .collect::<Vec<_>>();
        assert!(assets.iter().any(|path| {
            path.file_name()
                .is_some_and(|name| name.to_string_lossy().starts_with("app."))
        }));
    }
}
