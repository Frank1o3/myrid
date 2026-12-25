use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

use myrid_compiler::build_project;

static NEXT_TEST_DIR: AtomicU64 = AtomicU64::new(0);

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "myrid-golden-test-{}-{}",
            std::process::id(),
            NEXT_TEST_DIR.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(path.join("src")).expect("create temporary project");
        fs::write(
            path.join("myrid.toml"),
            "entry = \"src/main.tsx\"\noutput = \"dist\"\n",
        )
        .expect("write project config");
        let source_root =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/hello/src");
        copy_dir(&source_root, &path.join("src"));
        Self(path)
    }
}

fn copy_dir(from: &std::path::Path, to: &std::path::Path) {
    fs::create_dir_all(to).expect("create golden target directory");
    for entry in fs::read_dir(from).expect("read golden source directory") {
        let entry = entry.expect("read golden entry");
        let source = entry.path();
        let target = to.join(entry.file_name());
        if entry.file_type().expect("read entry type").is_dir() {
            copy_dir(&source, &target);
        } else {
            fs::copy(source, target).expect("copy golden source file");
        }
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn generated_javascript_matches_the_golden_file() {
    let project = TestDirectory::new();
    let report = build_project(&project.0).expect("build golden project");
    let generated = fs::read_to_string(report.javascript).expect("read generated module");
    let expected = include_str!("golden/app.js");

    assert_eq!(generated, expected);
    for forbidden in ["React", "require(", "process.", "Buffer", "node:"] {
        assert!(
            !generated.contains(forbidden),
            "unexpected `{forbidden}` in generated code"
        );
    }
}
