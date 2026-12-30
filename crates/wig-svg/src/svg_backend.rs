use std::fs;
use std::path::PathBuf;

use tracing::error;
use tracing::info;

use crate::svg::to_svg;
use wig_backend::Backend;
use wig_tree::Placed;

pub struct SvgBackend {
    path: PathBuf,
}

impl SvgBackend {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }
}

impl Backend for SvgBackend {
    fn render(&mut self, root: &Placed) {
        match fs::write(&self.path, to_svg(root)) {
            Ok(()) => info!(path = %self.path.display(), "frame written"),
            Err(err) => error!(%err, path = %self.path.display(), "frame not written"),
        }
    }
}
