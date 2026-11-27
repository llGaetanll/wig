use std::path::PathBuf;

use crate::position::Position;

#[derive(Clone, Debug)]
pub enum Query {
    Hover {
        path: PathBuf,
        position: Position,
    },
    Definition {
        path: PathBuf,
        position: Position,
    },
    References {
        path: PathBuf,
        position: Position,
        declaration: bool,
    },
    Format {
        path: PathBuf,
    },
}
