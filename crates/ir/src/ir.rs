use serde::Deserialize;
use serde::Serialize;
use wig_ast::Definition;

pub const FORMAT: u32 = 1;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ir {
    pub format: u32,
    pub name: String,
    pub entry: String,
    pub definitions: Vec<Definition>,
}

impl Ir {
    pub fn new(name: String, entry: String, definitions: Vec<Definition>) -> Self {
        Self {
            format: FORMAT,
            name,
            entry,
            definitions,
        }
    }
}
