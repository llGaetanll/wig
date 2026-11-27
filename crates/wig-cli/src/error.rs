use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use std::path::PathBuf;

use crate::project::ENTRY;
use crate::project::MANIFEST;

#[derive(Debug)]
pub enum Error {
    NoProject { path: PathBuf },
    Io { path: PathBuf, err: std::io::Error },
    Manifest { path: PathBuf, reason: String },
    BadName { name: String },
    NoEntry { path: PathBuf },
    BadModule { path: PathBuf },
    NoMain { path: PathBuf },
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::NoProject { path } => {
                write!(f, "no {MANIFEST} in {} or above", path.display())
            }
            Self::Io { path, err } => write!(f, "{}: {err}", path.display()),
            Self::Manifest { path, reason } => write!(f, "{}: {reason}", path.display()),
            Self::BadName { name } => write!(
                f,
                "{name:?} is not a project name: use letters, digits, - and _"
            ),
            Self::NoEntry { path } => write!(f, "{} does not exist", path.display()),
            Self::BadModule { path } => write!(
                f,
                "{}: a module is named by its path, so each part must be a lowercase name",
                path.display()
            ),
            Self::NoMain { path } => write!(f, "{} does not define {ENTRY}", path.display()),
        }
    }
}

impl std::error::Error for Error {}
