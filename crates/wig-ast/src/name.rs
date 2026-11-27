use serde::Deserialize;
use serde::Serialize;
use wig_lex::Span;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Name {
    pub text: String,
    pub span: Span,
}

impl Name {
    pub fn new(text: &str, span: Span) -> Self {
        Self {
            text: text.to_owned(),
            span,
        }
    }
}
