use wig_ast::Expr;
use wig_ast::Type;

#[derive(Clone, Debug, PartialEq)]
pub struct Attribute {
    pub name: &'static str,
    pub of: Type,
    pub default: Option<Expr>,
}
