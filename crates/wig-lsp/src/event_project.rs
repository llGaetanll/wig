use std::path::PathBuf;

use wig_fmt::Settings;

use crate::file::File;

#[derive(Clone, Debug)]
pub enum EventProject {
    Loaded {
        root: PathBuf,
        format: Settings,
        files: Vec<File>,
    },
    Failed {
        reason: String,
    },
}
