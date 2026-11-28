use wig_lex::Span;

use crate::ty::Ty;

#[derive(Clone, Debug, PartialEq)]
pub struct Wanted {
    pub class: String,
    pub ty: Ty,
    pub span: Span,
}
