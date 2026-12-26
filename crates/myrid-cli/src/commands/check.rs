use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

pub(crate) fn check(project_dir: PathBuf) -> Result<(), String> {
    let root = project_dir.canonicalize().map_err(|error| {
        format!(
            "could not open project `{}`: {error}",
            project_dir.display()
        )
    })?;
    let report = myrid_compiler::check_project(&root).map_err(|error| error.to_string())?;
    let tsconfig = root.join("tsconfig.json");
    if has_tsconfig(&tsconfig)? {
        run_typescript_check(&root, &tsconfig)?;
        println!(
            "compiler checks passed for {} ({} modules, {} stylesheets); TypeScript type check passed",
            report.entry.display(),
            report.modules,
            report.stylesheets
        );
    } else {
        println!(
            "compiler checks passed for {} ({} modules, {} stylesheets); TypeScript type checking skipped (no tsconfig.json)",
            report.entry.display(),
            report.modules,
            report.stylesheets
        );
    }
    Ok(())
}

fn has_tsconfig(tsconfig: &Path) -> Result<bool, String> {
    match fs::symlink_metadata(tsconfig) {
        Ok(metadata) if metadata.file_type().is_symlink() && tsconfig.is_file() => Ok(true),
        Ok(metadata) if metadata.is_file() => Ok(true),
        Ok(_) => Err(format!(
            "TypeScript configuration `{}` must resolve to a file",
            tsconfig.display()
        )),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(format!(
            "could not inspect TypeScript configuration `{}`: {error}",
            tsconfig.display()
        )),
    }
}

fn run_typescript_check(root: &Path, tsconfig: &Path) -> Result<(), String> {
    let local_tsc = root.join("node_modules/typescript/bin/tsc");
    let output = if local_tsc.is_file() {
        let mut local = Command::new("node");
        local
            .arg(&local_tsc)
            .args(["--noEmit", "--project"])
            .arg(tsconfig)
            .current_dir(root);
        match local.output() {
            Ok(output) => output,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                run_path_tsc(root, tsconfig)?
            }
            Err(error) => {
                return Err(format!(
                    "could not start the project TypeScript checker: {error}"
                ));
            }
        }
    } else {
        run_path_tsc(root, tsconfig)?
    };

    if output.status.success() {
        return Ok(());
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let diagnostics = [stdout.trim(), stderr.trim()]
        .into_iter()
        .filter(|text| !text.is_empty())
        .collect::<Vec<_>>()
        .join("\n");
    Err(format!(
        "TypeScript type check failed for `{}`{}",
        tsconfig.display(),
        if diagnostics.is_empty() {
            String::new()
        } else {
            format!("\n{diagnostics}")
        }
    ))
}

fn run_path_tsc(root: &Path, tsconfig: &Path) -> Result<Output, String> {
    Command::new("tsc")
        .args(["--noEmit", "--project"])
        .arg(tsconfig)
        .current_dir(root)
        .output()
        .map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                format!(
                    "found `{}` but no TypeScript checker is installed; install `typescript` as a project dev dependency or put `tsc` on PATH",
                    tsconfig.display()
                )
            } else {
                format!("could not start the TypeScript checker: {error}")
            }
        })
}
