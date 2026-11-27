use wig_lex::Span;

use crate::target::Target;

#[derive(Clone, Debug, PartialEq)]
pub struct Reference {
    pub span: Span,
    pub target: Target,
}
