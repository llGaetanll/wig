use std::ffi::OsStr;
use std::path::Path;
use std::path::PathBuf;

pub fn source(path: &Path) -> std::io::Result<String> {
    if path.is_file() {
        return std::fs::read_to_string(path);
    }

    let mut paths: Vec<PathBuf> = std::fs::read_dir(path)?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension() == Some(OsStr::new("wig")))
        .collect();
    paths.sort();

    let mut source = String::new();

    for path in paths {
        source.push_str(&std::fs::read_to_string(path)?);
        source.push('\n');
    }

    Ok(source)
}
