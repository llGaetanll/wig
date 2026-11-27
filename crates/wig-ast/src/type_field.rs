use crate::expr::Expr;
use crate::r#type::Type;
use serde::Deserialize;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TypeField {
    pub name: String,
    pub of: Type,
    pub default: Option<Expr>,
}
