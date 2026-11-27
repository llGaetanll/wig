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
use wig_resolve::ROOT;
use wig_svg::SvgBackend;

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
        Command::Svg { path } => SvgBackend::new(path).render(&opening().sample(0.0)),
        Command::Compare { dir } => compare(&dir),
        Command::Animate { dir } => animate(&dir),
    }
}

fn compare(dir: &Path) {
    if let Err(err) = gtk::init() {
        error!(%err, "gtk failed to initialise");
        return;
    }

    match wig_compare::compare(&opening().sample(0.5), dir) {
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
        SvgBackend::new(dir.join(format!("{frame:02}.svg"))).render(&animation.sample(p));
    }

    info!(frames = FRAMES, dir = %dir.display(), "animated");
}

fn render(path: &Path, entry: &str, svg: Option<&Path>) {
    let sources = match sources(path) {
        Ok(sources) => sources,
        Err(err) => {
            error!(%err, "no wig source read");
            return;
        }
    };

    let program = match wig_compile::compile(&sources) {
        Ok(program) => program,
        Err(err) => {
            error!(%err, "the source is not valid wig");
            return;
        }
    };

    let tree = match program.node(entry) {
        Ok(tree) => tree,
        Err(err) => {
            error!(%err, entry, known = ?program.names(), "no tree built");
            return;
        }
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

fn sources(path: &Path) -> Result<Vec<Source>, Error> {
    if path.is_file() {
        let text = read(path)?;

        return Ok(vec![Source::new(ROOT, &path.display().to_string(), &text)]);
    }

    Project::find(path)?.sources()
}
