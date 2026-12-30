use crate::r#type::Type;
use serde::Deserialize;
use serde::Serialize;
use wig_lex::Span;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Alias {
    pub name: String,
    pub site: Span,
    pub public: bool,
    pub of: Type,
    pub span: Span,
}
