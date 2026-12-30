use crate::alias::Alias;
use crate::class::Class;
use crate::definition::Definition;
use crate::r#impl::Impl;
use serde::Deserialize;
use serde::Serialize;
use wig_lex::Span;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Item {
    Definition(Definition),
    Alias(Alias),
    Class(Class),
    Impl(Impl),
}

impl Item {
    pub fn span(&self) -> Span {
        match self {
            Self::Definition(definition) => definition.span,
            Self::Alias(alias) => alias.span,
            Self::Class(class) => class.span,
            Self::Impl(implementation) => implementation.span,
        }
    }
}
