use std::collections::HashMap;

use crate::ty::Ty;

#[derive(Debug, Default)]
pub struct Lowering {
    pub types: HashMap<String, Ty>,
    pub rows: HashMap<String, usize>,
    pub rigid: bool,
}

impl Lowering {
    pub fn rigid() -> Self {
        Self {
            rigid: true,
            ..Self::default()
        }
    }
}
