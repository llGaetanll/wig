use std::path::Path;

use tracing::error;
use tracing::info;
use wig_daemon::Daemon;
use wig_daemon::Request;
use wig_daemon::Response;
use wig_ir::Ir;
use wig_ir::Store;
use wig_layout::layout;

use wig_project::ENTRY;
use wig_project::Error;
use wig_project::MAIN;
use wig_project::MANIFEST;
use wig_project::Manifest;
use wig_project::Metadata;
use wig_project::Project;
use wig_project::SOURCES;

const HELLO: &str = r#"main : Node
let main =
    box {
        id = "root",
        padding = { x = 16, y = 12 },
        radius = 12,
        background = #ececf0
    } [
        text { id = "title", content = "hello" }
    ]
"#;

pub fn new(path: &Path) {
    if path.exists() {
        error!(path = %path.display(), "already exists");
        return;
    }

    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
        error!(path = %path.display(), "the path does not end in a usable name");
        return;
    };

    if !Metadata::valid(name) {
        error!(name, "not a project name: use letters, digits, - and _");
        return;
    }

    let sources = path.join(SOURCES);
    let manifest = Manifest::text(name, wig_fmt::Settings::default());
    let written = std::fs::create_dir_all(&sources)
        .and_then(|()| std::fs::write(path.join(MANIFEST), manifest))
        .and_then(|()| std::fs::write(sources.join(MAIN), HELLO));

    match written {
        Ok(()) => info!(name, path = %path.display(), "created"),
        Err(err) => error!(%err, path = %path.display(), "not created"),
    }
}

pub fn build(path: &Path) {
    let project = match Project::find(path) {
        Ok(project) => project,
        Err(err) => {
            error!(%err, "no project");
            return;
        }
    };

    let sources = match project.sources() {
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

    if !program.definitions().contains_key(ENTRY) {
        error!(err = %Error::NoMain { path: project.main() }, "no entry point");
        return;
    }

    let tree = match program.node(ENTRY) {
        Ok(tree) => tree,
        Err(err) => {
            error!(%err, entry = ENTRY, "no tree built");
            return;
        }
    };

    if let Err(err) = layout(&tree) {
        error!(%err, entry = ENTRY, "no layout");
        return;
    }

    let mut definitions: Vec<_> = program.definitions().values().cloned().collect();
    definitions.sort_by(|left, right| left.name.cmp(&right.name));

    let name = project.name().to_owned();
    let ir = Ir::new(name.clone(), ENTRY.to_owned(), definitions);

    match Store::user().and_then(|store| store.put(&ir)) {
        Ok(path) => info!(name, path = %path.display(), "built"),
        Err(err) => error!(%err, "not stored"),
    }
}

pub fn daemon() {
    let store = match Store::user() {
        Ok(store) => store,
        Err(err) => {
            error!(%err, "no widget store");
            return;
        }
    };

    if let Err(err) = Daemon::new(store).run() {
        error!(%err, "the daemon stopped");
    }
}

pub fn list() {
    let names = match Store::user().and_then(|store| store.names()) {
        Ok(names) => names,
        Err(err) => {
            error!(%err, "the widget store does not read");
            return;
        }
    };

    let loaded = match wig_daemon::send(&Request::Loaded) {
        Ok(Response::Loaded(loaded)) => loaded,
        _ => Vec::new(),
    };

    if names.is_empty() {
        info!("no widgets are built");
    }

    for name in names {
        info!(name, loaded = loaded.contains(&name));
    }
}

pub fn load(name: &str) {
    ask(&Request::Load {
        name: name.to_owned(),
    });
}

pub fn unload(name: &str) {
    ask(&Request::Unload {
        name: name.to_owned(),
    });
}

fn ask(request: &Request) {
    match wig_daemon::send(request) {
        Ok(Response::Failed(reason)) => error!(reason, "refused"),
        Ok(_) => info!(?request, "done"),
        Err(err) => error!(%err, "not sent"),
    }
}
