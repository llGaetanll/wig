use crate::constraint::Constraint;
use crate::expr::Expr;
use crate::parameter::Parameter;
use crate::r#type::Type;
use serde::Deserialize;
use serde::Serialize;
use wig_lex::Span;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Definition {
    pub name: String,
    pub site: Span,
    pub public: bool,
    pub constraints: Vec<Constraint>,
    pub signature: Option<Type>,
    pub parameters: Vec<Parameter>,
    pub body: Expr,
    pub span: Span,
}
