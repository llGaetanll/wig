use crate::definition::Definition;
use crate::method::Method;
use serde::Deserialize;
use serde::Serialize;
use wig_lex::Span;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Class {
    pub name: String,
    pub site: Span,
    pub public: bool,
    pub var: String,
    pub methods: Vec<Method>,
    pub defaults: Vec<Definition>,
    pub span: Span,
}
