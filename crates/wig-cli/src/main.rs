mod args;
mod command;
mod demo;
mod format;
mod widget;

use std::path::Path;

use clap::Parser;
use tracing::error;
use tracing::info;
use wig_backend::Backend;
use wig_compile::Source;
use wig_gtk::GtkBackend;
use wig_layout::layout;
use wig_resolve::ROOT;
use wig_svg::SvgBackend;
use wig_tree::Node;
use wig_tree::Placed;

use crate::args::Args;
use crate::command::Command;
use crate::demo::opening;
use wig_project::Error;
use wig_project::Project;
use wig_project::read;

const FRAMES: usize = 11;

fn main() {
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .init();

    match Args::parse().command {
        Command::New { path } => widget::new(&path),
        Command::Build { path } => widget::build(&path),
        Command::Daemon => widget::daemon(),
        Command::List => widget::list(),
        Command::Load { name } => widget::load(&name),
        Command::Unload { name } => widget::unload(&name),
        Command::Lsp => std::process::exit(wig_lsp::RuntimeServer::run()),
        Command::Fmt { check } => format::format(check),
        Command::Render { path, entry, svg } => render(&path, &entry, svg.as_deref()),
        Command::Svg { path } => {
            if let Some(tree) = placed(&opening().sample(0.0)) {
                SvgBackend::new(path).render(&tree);
            }
        }
        Command::Compare { dir, path, entry } => compare(&dir, path.as_deref(), &entry),
        Command::Animate { dir } => animate(&dir),
    }
}

fn compare(dir: &Path, path: Option<&Path>, entry: &str) {
    if let Err(err) = gtk::init() {
        error!(%err, "gtk failed to initialise");
        return;
    }

    let tree = match path {
        Some(path) => drawn(path, entry),
        None => placed(&opening().sample(0.5)),
    };

    let Some(tree) = tree else {
        return;
    };

    match wig_compare::compare(&tree, dir) {
        Ok(report) => info!(
            differing = report.differing,
            total = report.total(),
            "compared"
        ),
        Err(err) => error!(%err, "comparison failed"),
    }
}

fn animate(dir: &Path) {
    let animation = opening();

    if let Err(err) = std::fs::create_dir_all(dir) {
        error!(%err, "frame directory not created");
        return;
    }

    for frame in 0..FRAMES {
        let p = frame as f64 / (FRAMES - 1) as f64;
        let Some(tree) = placed(&animation.sample(p)) else {
            return;
        };

        SvgBackend::new(dir.join(format!("{frame:02}.svg"))).render(&tree);
    }

    info!(frames = FRAMES, dir = %dir.display(), "animated");
}

fn render(path: &Path, entry: &str, svg: Option<&Path>) {
    let Some(tree) = drawn(path, entry) else {
        return;
    };

    match svg {
        Some(path) => SvgBackend::new(path).render(&tree),
        None => match GtkBackend::new() {
            Ok(mut backend) => {
                backend.render(&tree);
                backend.run();
            }
            Err(err) => error!(%err, "gtk backend failed to start"),
        },
    }
}

fn drawn(path: &Path, entry: &str) -> Option<Placed> {
    let sources = match sources(path) {
        Ok(sources) => sources,
        Err(err) => {
            error!(%err, "no wig source read");
            return None;
        }
    };

    let program = match wig_compile::compile(&sources) {
        Ok(program) => program,
        Err(err) => {
            error!(%err, "the source is not valid wig");
            return None;
        }
    };

    match program.node(entry) {
        Ok(tree) => placed(&tree),
        Err(err) => {
            error!(%err, entry, known = ?program.names(), "no tree built");
            None
        }
    }
}

fn placed(tree: &Node) -> Option<Placed> {
    match layout(tree) {
        Ok(placed) => Some(placed),
        Err(err) => {
            error!(%err, "no layout");
            None
        }
    }
}

fn sources(path: &Path) -> Result<Vec<Source>, Error> {
    if path.is_file() {
        let text = read(path)?;

        return Ok(vec![Source::new(ROOT, &path.display().to_string(), &text)]);
    }

    Project::find(path)?.sources()
}
