use crate::row::Row;

#[derive(Clone, Debug, PartialEq)]
pub enum Ty {
    Name(String),
    Var(usize),
    Function(Box<Ty>, Box<Ty>),
    List(Box<Ty>),
    Record(Row),
}

impl Ty {
    pub fn named(name: &str) -> Self {
        Self::Name(name.to_owned())
    }
}
