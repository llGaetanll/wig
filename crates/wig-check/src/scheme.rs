use crate::ty::Ty;

#[derive(Clone, Debug, PartialEq)]
pub struct Scheme {
    pub types: Vec<usize>,
    pub rows: Vec<usize>,
    pub constraints: Vec<(String, usize)>,
    pub ty: Ty,
}

impl Scheme {
    pub fn mono(ty: Ty) -> Self {
        Self {
            types: Vec::new(),
            rows: Vec::new(),
            constraints: Vec::new(),
            ty,
        }
    }

    pub fn bound(&self) -> Vec<usize> {
        let mut out = Vec::new();

        for (_, var) in &self.constraints {
            if !out.contains(var) {
                out.push(*var);
            }
        }

        out
    }
}
