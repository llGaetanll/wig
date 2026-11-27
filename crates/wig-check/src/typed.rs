use wig_lex::Span;

#[derive(Clone, Debug, PartialEq)]
pub struct Typed {
    pub owner: String,
    pub span: Span,
    pub ty: String,
}
