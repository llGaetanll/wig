use std::path::Path;
use std::path::PathBuf;

use tracing::error;
use tracing::info;
use wig_daemon::Daemon;
use wig_daemon::Request;
use wig_daemon::Response;
use wig_ir::Ir;
use wig_ir::Store;

use crate::source::source;

const ENTRY: &str = "main";
const MANIFEST: &str = "wig.toml";

const SETTINGS: &str = "indent = 4\ntabs = false\nwidth = 79\n";

const MAIN: &str = r#"let main :: Node
let main =
    box {
        id = "root",
        width = 200,
        height = 80,
        radius = 12,
        background = #ececf0
    } [text { id = "title", content = "hello", at = { x = 16, y = 32 } }]
"#;

pub fn new(name: &str) {
    let root = Path::new(name);

    if root.exists() {
        error!(path = %root.display(), "already exists");
        return;
    }

    let written = std::fs::create_dir_all(root)
        .and_then(|()| std::fs::write(root.join(MANIFEST), SETTINGS))
        .and_then(|()| std::fs::write(root.join("main.wig"), MAIN));

    match written {
        Ok(()) => info!(path = %root.display(), "created"),
        Err(err) => error!(%err, path = %root.display(), "not created"),
    }
}

pub fn build(path: &Path) {
    let Some(root) = project(path) else {
        error!(path = %path.display(), "no {MANIFEST} here or above");
        return;
    };

    let Some(name) = root.file_name().and_then(|name| name.to_str()) else {
        error!(path = %root.display(), "the project directory has no usable name");
        return;
    };

    let source = match source(&root) {
        Ok(source) => source,
        Err(err) => {
            error!(%err, path = %root.display(), "no wig source read");
            return;
        }
    };

    if source.trim().is_empty() {
        error!(path = %root.display(), "the project has no .wig files");
        return;
    }

    let program = match wig_compile::compile(&source) {
        Ok(program) => program,
        Err(err) => {
            error!(%err, "the source is not valid wig");
            return;
        }
    };

    if let Err(err) = program.node(ENTRY) {
        error!(%err, entry = ENTRY, "no tree built");
        return;
    }

    let mut definitions: Vec<_> = program.definitions().values().cloned().collect();
    definitions.sort_by(|left, right| left.name.cmp(&right.name));

    let ir = Ir::new(name.to_owned(), ENTRY.to_owned(), definitions);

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

fn project(path: &Path) -> Option<PathBuf> {
    let start = std::fs::canonicalize(path).ok()?;
    let mut at = Some(start.as_path());

    while let Some(directory) = at {
        if directory.join(MANIFEST).is_file() {
            return Some(directory.to_owned());
        }

        at = directory.parent();
    }

    None
}
