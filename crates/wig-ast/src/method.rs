use crate::r#type::Type;
use serde::Deserialize;
use serde::Serialize;
use wig_lex::Span;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Method {
    pub name: String,
    pub site: Span,
    pub signature: Type,
    pub span: Span,
}
