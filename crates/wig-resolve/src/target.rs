use wig_lex::Span;

#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    Definition(String),
    Local(Span),
    Element(String),
}
