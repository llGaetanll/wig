use std::path::Path;

use tracing::error;
use tracing::info;
use tracing::warn;

use crate::project::Project;

pub fn format(check: bool) {
    let project = match Project::find(Path::new(".")) {
        Ok(project) => project,
        Err(err) => {
            error!(%err, "run wig fmt inside a project");
            return;
        }
    };

    let paths = match project.files() {
        Ok(paths) => paths,
        Err(err) => {
            error!(%err, "the project does not read");
            return;
        }
    };

    let formatter = wig_fmt::Formatter::new(project.manifest.format);
    let mut changed = 0;

    for path in paths {
        let Ok(source) = std::fs::read_to_string(&path) else {
            error!(path = %path.display(), "no wig source read");
            continue;
        };

        let formatted = match formatter.format(&source) {
            Ok(formatted) => formatted,
            Err(err) => {
                error!(%err, path = %path.display(), "the source is not valid wig");
                continue;
            }
        };

        if formatted == source {
            continue;
        }

        changed += 1;

        if check {
            warn!(path = %path.display(), "would be formatted");
            continue;
        }

        match std::fs::write(&path, formatted) {
            Ok(()) => info!(path = %path.display(), "formatted"),
            Err(err) => error!(%err, path = %path.display(), "not written"),
        }
    }

    if changed == 0 {
        info!("every file is formatted");
    }

    if check && changed > 0 {
        std::process::exit(1);
    }
}
