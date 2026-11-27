use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct File {
    pub path: PathBuf,
    pub module: String,
    pub text: String,
}
