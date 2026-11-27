use std::path::PathBuf;

use crate::range::Range;

#[derive(Clone, Debug)]
pub struct Site {
    pub path: PathBuf,
    pub range: Range,
}
