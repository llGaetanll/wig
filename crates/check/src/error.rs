use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

use wig_lex::Span;

#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    Mismatch {
        span: Span,
        wanted: String,
        found: String,
    },
    UnknownType {
        span: Span,
        name: String,
    },
    Unknown {
        span: Span,
        name: String,
    },
    EmptyList {
        span: Span,
    },
    ExtraField {
        span: Span,
        field: String,
    },
    MissingArgument {
        span: Span,
        field: String,
    },
    UnknownField {
        span: Span,
        element: &'static str,
        field: String,
    },
    MissingField {
        span: Span,
        element: &'static str,
        field: &'static str,
    },
    Arity {
        span: Span,
        name: String,
        wanted: usize,
        found: usize,
    },
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::Mismatch {
                span,
                wanted,
                found,
            } => write!(f, "{span}: wanted {wanted}, found {found}"),
            Self::UnknownType { span, name } => write!(f, "{span}: no type is called {name}"),
            Self::Unknown { span, name } => write!(f, "{span}: nothing is called {name}"),
            Self::EmptyList { span } => {
                write!(
                    f,
                    "{span}: what this empty list holds cannot be told from here"
                )
            }
            Self::ExtraField { span, field } => {
                write!(f, "{span}: nothing here declares a field {field}")
            }
            Self::MissingArgument { span, field } => {
                write!(f, "{span}: the record given here has no {field}")
            }
            Self::UnknownField {
                span,
                element,
                field,
            } => write!(f, "{span}: {element} has no field {field}"),
            Self::MissingField {
                span,
                element,
                field,
            } => write!(f, "{span}: {element} needs a {field}"),
            Self::Arity {
                span,
                name,
                wanted,
                found,
            } => write!(f, "{span}: {name} takes {wanted} arguments, given {found}"),
        }
    }
}
