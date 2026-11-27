use crate::ty::Ty;

#[derive(Clone, Debug, PartialEq)]
pub enum Clash {
    Mismatch(Ty, Ty),
    Missing(String),
    Extra(String),
    Recursive,
}
