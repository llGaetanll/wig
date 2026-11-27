use wig_ast::Definition;

pub const ROOT: &str = "";

#[derive(Clone, Debug, PartialEq)]
pub struct Module {
    pub name: String,
    pub definitions: Vec<Definition>,
}

impl Module {
    pub fn new(name: String, definitions: Vec<Definition>) -> Self {
        Self { name, definitions }
    }

    pub fn is_root(&self) -> bool {
        self.name == ROOT
    }
}

pub fn qualify(module: &str, name: &str) -> String {
    match module {
        ROOT => name.to_owned(),
        _ => format!("{module}::{name}"),
    }
}
