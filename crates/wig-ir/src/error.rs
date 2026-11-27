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
    Format {
        name: String,
        found: u32,
    },
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoHome => write!(f, "neither XDG_DATA_HOME nor HOME is set"),
            Self::Missing { name } => write!(f, "no widget named {name} has been built"),
            Self::Io { path, err } => write!(f, "{}: {err}", path.display()),
            Self::Malformed { path, err } => write!(f, "{}: {err}", path.display()),
            Self::Format { name, found } => write!(
                f,
                "{name} was built as format {found}, this wig reads {}; rebuild it",
                crate::ir::FORMAT
            ),
        }
    }
}

impl std::error::Error for Error {}
