use std::path::PathBuf;

#[derive(Debug)]
pub enum Error {
    NoHome,
    Missing {
        name: String,
    },
    Io {
        path: PathBuf,
        err: std::io::Error,
    },
    Malformed {
        path: PathBuf,
        err: serde_json::Error,
    },
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoHome => write!(f, "neither XDG_DATA_HOME nor HOME is set"),
            Self::Missing { name } => write!(f, "no widget named {name} has been built"),
            Self::Io { path, err } => write!(f, "{}: {err}", path.display()),
            Self::Malformed { path, err } => {
                write!(f, "{}: {err}; rebuild it", path.display())
            }
        }
    }
}

impl std::error::Error for Error {}
