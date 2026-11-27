use std::ffi::OsStr;
use std::path::Path;
use std::path::PathBuf;

use wig_lex::Lexer;
use wig_parse::Parser;

use crate::error::Error;
use crate::manifest::Manifest;

pub const MANIFEST: &str = "wig.toml";
pub const SOURCES: &str = "src";
pub const MAIN: &str = "main.wig";
pub const ENTRY: &str = "main";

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
        let directory = self.root.join(SOURCES);
        let entries = std::fs::read_dir(&directory).map_err(|err| Error::Io {
            path: directory.clone(),
            err,
        })?;

        let mut paths: Vec<PathBuf> = entries
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| path.extension() == Some(OsStr::new("wig")))
            .collect();
        paths.sort();

        Ok(paths)
    }

    pub fn source(&self) -> Result<String, Error> {
        let main = self.main();

        if !main.is_file() {
            return Err(Error::NoEntry { path: main });
        }

        let mut source = String::new();

        for path in self.files()? {
            source.push_str(&read(&path)?);
            source.push('\n');
        }

        Ok(source)
    }

    pub fn check_entry(&self) -> Result<(), Error> {
        let path = self.main();
        let invalid = |reason: String| Error::Invalid {
            path: path.clone(),
            reason,
        };

        let tokens = Lexer::new(&read(&path)?)
            .tokens()
            .map_err(|err| invalid(err.to_string()))?;
        let definitions = Parser::new(tokens)
            .definitions()
            .map_err(|err| invalid(err.to_string()))?;

        match definitions
            .iter()
            .any(|definition| definition.name == ENTRY)
        {
            true => Ok(()),
            false => Err(Error::NoMain { path }),
        }
    }
}

pub fn read(path: &Path) -> Result<String, Error> {
    std::fs::read_to_string(path).map_err(|err| Error::Io {
        path: path.to_owned(),
        err,
    })
}
