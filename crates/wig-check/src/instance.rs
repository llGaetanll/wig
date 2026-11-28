use crate::ty::Ty;

#[derive(Clone, Debug, PartialEq)]
pub struct Instance {
    pub name: String,
    pub class: Option<String>,
    pub args: Vec<Ty>,
}
