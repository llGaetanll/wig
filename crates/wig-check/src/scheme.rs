use crate::ty::Ty;

#[derive(Clone, Debug, PartialEq)]
pub struct Scheme {
    pub types: Vec<usize>,
    pub rows: Vec<usize>,
    pub ty: Ty,
}

impl Scheme {
    pub fn mono(ty: Ty) -> Self {
        Self {
            types: Vec::new(),
            rows: Vec::new(),
            ty,
        }
    }
}
