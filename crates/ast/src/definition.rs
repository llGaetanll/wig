use crate::expr::Expr;
use crate::parameter::Parameter;
use crate::r#type::Type;
use wig_lex::Span;

#[derive(Clone, Debug, PartialEq)]
pub struct Definition {
    pub name: String,
    pub signature: Type,
    pub parameters: Vec<Parameter>,
    pub body: Expr,
    pub span: Span,
}
