use wig_ast::Class;
use wig_ast::Definition;
use wig_ast::Impl;
use wig_ast::Item;
use wig_ast::Method;
use wig_lex::Span;

pub enum Entry<'a> {
    Definition(&'a Definition),
    Class(&'a Class),
    Impl(&'a Impl),
    Method(&'a Method),
}

impl<'a> Entry<'a> {
    pub fn of(item: &'a Item) -> Self {
        match item {
            Item::Definition(definition) => Self::Definition(definition),
            Item::Class(class) => Self::Class(class),
            Item::Impl(implementation) => Self::Impl(implementation),
        }
    }

    pub fn span(&self) -> Span {
        match self {
            Self::Definition(definition) => definition.span,
            Self::Class(class) => class.span,
            Self::Impl(implementation) => implementation.span,
            Self::Method(method) => method.span,
        }
    }
}
