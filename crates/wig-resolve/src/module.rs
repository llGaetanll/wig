use wig_ast::Item;

pub const ROOT: &str = "";

#[derive(Clone, Debug, PartialEq)]
pub struct Module {
    pub name: String,
    pub items: Vec<Item>,
}

impl Module {
    pub fn new(name: String, items: Vec<Item>) -> Self {
        Self { name, items }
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
