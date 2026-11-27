use std::path::PathBuf;

#[derive(Clone, Debug)]
pub enum ActionProject {
    Load { path: PathBuf },
}
