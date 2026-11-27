use std::path::PathBuf;

pub fn path() -> PathBuf {
    let directory = match std::env::var_os("XDG_RUNTIME_DIR") {
        Some(directory) => PathBuf::from(directory),
        None => std::env::temp_dir(),
    };

    directory.join("wig.sock")
}
