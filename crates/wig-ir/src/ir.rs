use serde::Deserialize;
use serde::Serialize;
use wig_ast::Definition;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ir {
    pub name: String,
    pub entry: String,
    pub definitions: Vec<Definition>,
}

impl Ir {
    pub fn new(name: String, entry: String, definitions: Vec<Definition>) -> Self {
        Self {
            name,
            entry,
            definitions,
        }
    }
}
