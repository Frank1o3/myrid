mod assets;
mod modules;
mod parser;

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

use lightningcss::dependencies::Dependency;

use crate::{MyridError, config::BuildMode, error::SourceLocation, hash::sha256};

#[derive(Clone, Debug)]
pub(crate) struct StylesheetSource {
    pub(crate) id: String,
    pub(crate) path: PathBuf,
    pub(crate) source: String,
    pub(crate) is_module: bool,
}

#[derive(Clone, Debug)]
pub(crate) struct ReferencedAsset {
    pub(crate) source: String,
    pub(crate) file: PathBuf,
    pub(crate) sha256: String,
}

#[derive(Clone, Debug)]
pub(crate) struct CompiledStylesheet {
    pub(crate) file: PathBuf,
    pub(crate) sha256: String,
    pub(crate) is_module: bool,
    pub(crate) imports: Vec<String>,
    pub(crate) assets: Vec<ReferencedAsset>,
    pub(crate) mapping_module: Option<String>,
}

#[derive(Clone, Debug)]
pub(crate) struct CssBuild {
    pub(crate) stylesheets: BTreeMap<String, CompiledStylesheet>,
    pub(crate) files: BTreeMap<PathBuf, Vec<u8>>,
}

pub(crate) fn compile_project(
    root: &Path,
    sources: &BTreeMap<String, StylesheetSource>,
    mode: BuildMode,
) -> Result<CssBuild, MyridError> {
    let mut compiler = Compiler {
        root,
        mode,
        sources: sources.clone(),
        active: BTreeSet::new(),
        output: CssBuild {
            stylesheets: BTreeMap::new(),
            files: BTreeMap::new(),
        },
    };

    for id in sources.keys() {
        compiler.compile(id)?;
    }
    Ok(compiler.output)
}

struct Compiler<'a> {
    root: &'a Path,
    mode: BuildMode,
    sources: BTreeMap<String, StylesheetSource>,
    active: BTreeSet<String>,
    output: CssBuild,
}

impl Compiler<'_> {
    fn compile(&mut self, id: &str) -> Result<CompiledStylesheet, MyridError> {
        if let Some(compiled) = self.output.stylesheets.get(id) {
            return Ok(compiled.clone());
        }
        if !self.active.insert(id.to_owned()) {
            let path = self.root.join(id);
            return Err(MyridError::source(
                path,
                None,
                "cyclic CSS @import dependencies are not supported",
            ));
        }

        let source = self.load_source(id)?;
        let parsed = parser::parse_stylesheet(&source, self.mode)?;
        let mut replacements = BTreeMap::new();
        let mut imports = BTreeSet::new();
        let mut referenced_assets = Vec::new();

        for dependency in parsed.dependencies {
            match dependency {
                Dependency::Import(import) => {
                    let target = assets::resolve_stylesheet_import(
                        self.root,
                        &source.path,
                        &import.url,
                        import_location(&import.loc.start),
                    )?;
                    if target.is_external {
                        replacements.insert(import.placeholder, assets::css_string(&target.url));
                        continue;
                    }
                    if target.path.extension().is_some_and(|ext| ext == "css")
                        && target
                            .path
                            .file_name()
                            .is_some_and(|name| name.to_string_lossy().ends_with(".module.css"))
                    {
                        return Err(css_source_error(
                            &source.path,
                            import_location(&import.loc.start),
                            "CSS @import cannot load a CSS Module; import it from TSX with a default import",
                        ));
                    }
                    let target_id = stylesheet_id(self.root, &target.path)?;
                    if self.active.contains(&target_id) {
                        return Err(css_source_error(
                            &source.path,
                            import_location(&import.loc.start),
                            format!("cyclic CSS @import of `{}` is not supported", import.url),
                        ));
                    }
                    let compiled = self.compile(&target_id)?;
                    let url = format!(
                        "./{}{}",
                        compiled.file.file_name().unwrap().to_string_lossy(),
                        target.suffix
                    );
                    replacements.insert(import.placeholder, assets::css_string(&url));
                    imports.insert(target_id);
                }
                Dependency::Url(url) => {
                    let resolved = assets::resolve_url(
                        self.root,
                        &source.path,
                        &url.url,
                        import_location(&url.loc.start),
                    )?;
                    if resolved.is_external {
                        replacements.insert(url.placeholder, assets::css_string(&resolved.url));
                        continue;
                    }
                    let bytes = fs::read(&resolved.path)
                        .map_err(|error| MyridError::io(&resolved.path, error))?;
                    let digest = sha256(&bytes);
                    let file = assets::media_asset_path(&resolved.path, &digest);
                    self.output.files.insert(file.clone(), bytes);
                    let emitted_url = format!(
                        "../media/{}{}",
                        file.file_name().unwrap().to_string_lossy(),
                        resolved.suffix
                    );
                    replacements.insert(url.placeholder, assets::css_string(&emitted_url));
                    referenced_assets.push(ReferencedAsset {
                        source: url.url,
                        file,
                        sha256: digest,
                    });
                }
            }
        }

        let mut code = parsed.code;
        for (placeholder, value) in replacements {
            code = code.replace(&placeholder, &value);
        }
        let digest = sha256(code.as_bytes());
        let file = PathBuf::from(format!("assets/styles/{digest}.css"));
        self.output
            .files
            .insert(file.clone(), code.as_bytes().to_vec());
        let compiled = CompiledStylesheet {
            file,
            sha256: digest,
            is_module: source.is_module,
            imports: imports.into_iter().collect(),
            assets: referenced_assets,
            mapping_module: parsed.mapping_module,
        };
        self.output
            .stylesheets
            .insert(id.to_owned(), compiled.clone());
        self.active.remove(id);
        Ok(compiled)
    }

    fn load_source(&mut self, id: &str) -> Result<StylesheetSource, MyridError> {
        if let Some(source) = self.sources.get(id) {
            return Ok(source.clone());
        }
        let path = self.root.join(id);
        let canonical = path
            .canonicalize()
            .map_err(|error| MyridError::io(&path, error))?;
        if !canonical.starts_with(self.root) {
            return Err(MyridError::source(
                path,
                None,
                "CSS dependency resolves outside the project root",
            ));
        }
        let source_text =
            fs::read_to_string(&canonical).map_err(|error| MyridError::io(&canonical, error))?;
        let source = StylesheetSource {
            id: id.to_owned(),
            path: canonical,
            source: source_text,
            is_module: id.ends_with(".module.css"),
        };
        self.sources.insert(id.to_owned(), source.clone());
        Ok(source)
    }
}

fn stylesheet_id(root: &Path, path: &Path) -> Result<String, MyridError> {
    let relative = path.strip_prefix(root).map_err(|_| {
        MyridError::source(
            path,
            None,
            "CSS dependency resolves outside the project root",
        )
    })?;
    Ok(relative.to_string_lossy().replace('\\', "/"))
}

fn import_location(location: &lightningcss::dependencies::Location) -> SourceLocation {
    SourceLocation {
        line: location.line as usize,
        column: location.column as usize,
    }
}

fn css_source_error(
    path: &Path,
    location: SourceLocation,
    message: impl Into<String>,
) -> MyridError {
    MyridError::source(path, Some(location), message)
}
