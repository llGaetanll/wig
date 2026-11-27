use std::collections::HashMap;
use std::ffi::OsStr;
use std::path::Path;
use std::path::PathBuf;

use wig_compile::Source;
use wig_resolve::ROOT;

use crate::error::Error;
use crate::manifest::Manifest;

pub const MANIFEST: &str = "wig.toml";
pub const SOURCES: &str = "src";
pub const MAIN: &str = "main.wig";
pub const ENTRY: &str = "main";

const KEYWORDS: [&str; 2] = ["let", "pub"];

pub struct Project {
    pub root: PathBuf,
    pub manifest: Manifest,
}

impl Project {
    pub fn find(path: &Path) -> Result<Self, Error> {
        let io = |err| Error::Io {
            path: path.to_owned(),
            err,
        };
        let start = std::fs::canonicalize(path).map_err(io)?;
        let mut at = Some(start.as_path());

        while let Some(directory) = at {
            let manifest = directory.join(MANIFEST);

            if manifest.is_file() {
                return Ok(Self {
                    root: directory.to_owned(),
                    manifest: Manifest::read(&manifest)?,
                });
            }

            at = directory.parent();
        }

        Err(Error::NoProject { path: start })
    }

    pub fn name(&self) -> &str {
        &self.manifest.project.name
    }

    pub fn main(&self) -> PathBuf {
        self.root.join(SOURCES).join(MAIN)
    }

    pub fn files(&self) -> Result<Vec<PathBuf>, Error> {
        let mut paths = Vec::new();
        walk(&self.root.join(SOURCES), &mut paths)?;
        paths.sort();

        Ok(paths)
    }

    pub fn sources(&self) -> Result<Vec<Source>, Error> {
        self.sources_with(&HashMap::new())
    }

    pub fn sources_with(&self, open: &HashMap<PathBuf, String>) -> Result<Vec<Source>, Error> {
        let main = self.main();
        let sources = self.root.join(SOURCES);

        if !main.is_file() && !open.contains_key(&main) {
            return Err(Error::NoEntry { path: main });
        }

        let mut paths = self.files()?;
        paths.extend(
            open.keys()
                .filter(|path| {
                    path.starts_with(&sources) && path.extension() == Some(OsStr::new("wig"))
                })
                .cloned(),
        );
        paths.sort();
        paths.dedup();

        let mut out = Vec::with_capacity(paths.len());

        for path in paths {
            let relative = path.strip_prefix(&self.root).unwrap_or(&path);
            let module = module(path.strip_prefix(&sources).unwrap_or(&path)).ok_or_else(|| {
                Error::BadModule {
                    path: relative.to_owned(),
                }
            })?;
            let text = match open.get(&path) {
                Some(text) => text.clone(),
                None => read(&path)?,
            };

            out.push(Source::new(&module, &relative.display().to_string(), &text));
        }

        Ok(out)
    }
}

pub fn read(path: &Path) -> Result<String, Error> {
    std::fs::read_to_string(path).map_err(|err| Error::Io {
        path: path.to_owned(),
        err,
    })
}

fn walk(directory: &Path, out: &mut Vec<PathBuf>) -> Result<(), Error> {
    let entries = std::fs::read_dir(directory).map_err(|err| Error::Io {
        path: directory.to_owned(),
        err,
    })?;

    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();

        if path.is_dir() {
            walk(&path, out)?;
        } else if path.extension() == Some(OsStr::new("wig")) {
            out.push(path);
        }
    }

    Ok(())
}

fn module(relative: &Path) -> Option<String> {
    if relative == Path::new(MAIN) {
        return Some(ROOT.to_owned());
    }

    let stem = relative.with_extension("");
    let segments: Vec<&str> = stem.iter().map(OsStr::to_str).collect::<Option<_>>()?;

    segments
        .iter()
        .all(|segment| segment_valid(segment))
        .then(|| segments.join("::"))
}

fn segment_valid(segment: &str) -> bool {
    let mut characters = segment.chars();
    let starts = characters
        .next()
        .is_some_and(|first| (first.is_alphabetic() && !first.is_uppercase()) || first == '_');

    starts
        && characters.all(|found| found.is_alphanumeric() || found == '_')
        && !KEYWORDS.contains(&segment)
}
