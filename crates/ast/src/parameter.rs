use serde::Deserialize;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Parameter {
    Name(String),
    Fields(Vec<String>),
}
