use wig_ast::Expr;

use crate::ty::Ty;

#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    pub of: Ty,
    pub default: Option<Expr>,
}

impl Field {
    pub fn of(of: Ty) -> Self {
        Self { of, default: None }
    }
}
