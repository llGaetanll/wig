use serde::Deserialize;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Request {
    Load { name: String },
    Unload { name: String },
    Loaded,
}
