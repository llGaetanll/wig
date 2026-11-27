use std::ffi::OsStr;
use std::path::PathBuf;

use crate::error::Error;
use crate::ir::FORMAT;
use crate::ir::Ir;

const EXTENSION: &str = "wigc";

pub struct Store {
    root: PathBuf,
}

impl Store {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn user() -> Result<Self, Error> {
        let data = match std::env::var_os("XDG_DATA_HOME") {
            Some(data) => PathBuf::from(data),
            None => match std::env::var_os("HOME") {
                Some(home) => PathBuf::from(home).join(".local/share"),
                None => return Err(Error::NoHome),
            },
        };

        Ok(Self::new(data.join("wig/widgets")))
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.root.join(name).with_extension(EXTENSION)
    }

    pub fn put(&self, ir: &Ir) -> Result<PathBuf, Error> {
        let path = self.path(&ir.name);
        let io = |err| Error::Io {
            path: path.clone(),
            err,
        };

        std::fs::create_dir_all(&self.root).map_err(io)?;
        let text = serde_json::to_string(ir).map_err(|err| Error::Malformed {
            path: path.clone(),
            err,
        })?;
        std::fs::write(&path, text).map_err(io)?;

        Ok(path)
    }

    pub fn get(&self, name: &str) -> Result<Ir, Error> {
        let path = self.path(name);

        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                return Err(Error::Missing {
                    name: name.to_owned(),
                });
            }
            Err(err) => return Err(Error::Io { path, err }),
        };

        let ir: Ir = serde_json::from_str(&text).map_err(|err| Error::Malformed { path, err })?;

        if ir.format != FORMAT {
            return Err(Error::Format {
                name: name.to_owned(),
                found: ir.format,
            });
        }

        Ok(ir)
    }

    pub fn names(&self) -> Result<Vec<String>, Error> {
        let entries = match std::fs::read_dir(&self.root) {
            Ok(entries) => entries,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(err) => {
                return Err(Error::Io {
                    path: self.root.clone(),
                    err,
                });
            }
        };

        let mut names: Vec<String> = entries
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| path.extension() == Some(OsStr::new(EXTENSION)))
            .filter_map(|path| path.file_stem()?.to_str().map(str::to_owned))
            .collect();
        names.sort();

        Ok(names)
    }
}
