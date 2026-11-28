use crate::constraint::Constraint;
use crate::definition::Definition;
use crate::r#type::Type;
use serde::Deserialize;
use serde::Serialize;
use wig_lex::Span;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Impl {
    pub context: Vec<Constraint>,
    pub class: String,
    pub site: Span,
    pub head: Type,
    pub methods: Vec<Definition>,
    pub span: Span,
}
