use crate::expr::Expr;
use crate::r#type::Type;

#[derive(Clone, Debug, PartialEq)]
pub struct TypeField {
    pub name: String,
    pub of: Type,
    pub default: Option<Expr>,
}
