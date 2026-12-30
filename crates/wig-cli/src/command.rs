use std::path::PathBuf;

use clap::Subcommand;

#[derive(Subcommand)]
pub enum Command {
    /// Start a widget project in a new directory
    New { path: PathBuf },
    /// Compile a project and add it to the widgets available to load
    Build {
        #[arg(default_value = ".")]
        path: PathBuf,
    },
    /// Run the runtime that loaded widgets are drawn by
    Daemon,
    /// List the built widgets and which of them are loaded
    List,
    /// Show a built widget, or redraw it if already shown
    Load { name: String },
    /// Close a loaded widget
    Unload { name: String },
    /// Serve the language server protocol on stdin and stdout
    Lsp,
    /// Format the project the current directory is in
    Fmt {
        /// Report unformatted files without writing them, failing if any
        #[arg(long)]
        check: bool,
    },
    /// Compile and draw a project, or a single file, once without the daemon
    Render {
        #[arg(default_value = ".")]
        path: PathBuf,
        #[arg(long, default_value = "main")]
        entry: String,
        #[arg(long)]
        svg: Option<PathBuf>,
    },
    /// Write the demo tree as SVG
    Svg {
        #[arg(default_value = "wig.svg")]
        path: PathBuf,
    },
    /// Draw the demo tree, or a project, through both backends and diff them
    Compare {
        #[arg(default_value = "compare")]
        dir: PathBuf,
        /// A project, or a single file, to draw instead of the demo
        #[arg(long)]
        path: Option<PathBuf>,
        #[arg(long, default_value = "main")]
        entry: String,
    },
    /// Write the demo animation as SVG frames
    Animate {
        #[arg(default_value = "animate")]
        dir: PathBuf,
    },
}
