use std::path::Path;

use serde::Deserialize;
use wig_fmt::Settings;

use crate::error::Error;
use crate::metadata::Metadata;

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub project: Metadata,
    #[serde(default)]
    pub format: Settings,
}

impl Manifest {
    pub fn read(path: &Path) -> Result<Self, Error> {
        let text = std::fs::read_to_string(path).map_err(|err| Error::Io {
            path: path.to_owned(),
            err,
        })?;

        let manifest: Self = toml::from_str(&text).map_err(|err| Error::Manifest {
            path: path.to_owned(),
            reason: err.message().to_owned(),
        })?;

        if !Metadata::valid(&manifest.project.name) {
            return Err(Error::BadName {
                name: manifest.project.name,
            });
        }

        Ok(manifest)
    }

    pub fn text(name: &str, format: Settings) -> String {
        let Settings {
            indent,
            tabs,
            width,
        } = format;

        format!(
            "[project]\nname = \"{name}\"\n\n[format]\nindent = {indent}\ntabs = {tabs}\nwidth = {width}\n"
        )
    }
}
