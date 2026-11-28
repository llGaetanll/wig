use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

use wig_lex::Span;

use crate::checker::ENTRY;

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
    ExtraField {
        span: Span,
        field: String,
    },
    MissingArgument {
        span: Span,
        field: String,
    },
    Arity {
        span: Span,
        name: String,
        wanted: usize,
        found: usize,
    },
    Recursive {
        span: Span,
    },
    Entry {
        span: Span,
        found: String,
    },
    NoImpl {
        span: Span,
        class: String,
        found: String,
    },
    Ambiguous {
        span: Span,
        class: String,
    },
    MissingConstraint {
        span: Span,
        constraint: String,
    },
    Overlap {
        span: Span,
        class: String,
        head: String,
    },
}

impl Error {
    pub fn span(&self) -> Span {
        match self {
            Self::Mismatch { span, .. }
            | Self::UnknownType { span, .. }
            | Self::Unknown { span, .. }
            | Self::ExtraField { span, .. }
            | Self::MissingArgument { span, .. }
            | Self::Arity { span, .. }
            | Self::Recursive { span }
            | Self::Entry { span, .. }
            | Self::NoImpl { span, .. }
            | Self::Ambiguous { span, .. }
            | Self::MissingConstraint { span, .. }
            | Self::Overlap { span, .. } => *span,
        }
    }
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
            Self::ExtraField { span, field } => {
                write!(f, "{span}: nothing here declares a field {field}")
            }
            Self::MissingArgument { span, field } => {
                write!(f, "{span}: the record given here has no {field}")
            }
            Self::Arity {
                span,
                name,
                wanted,
                found,
            } => write!(f, "{span}: {name} takes {wanted} arguments, given {found}"),
            Self::Recursive { span } => {
                write!(f, "{span}: this would need a type that contains itself")
            }
            Self::Entry { span, found } => {
                write!(f, "{span}: {ENTRY} must be a Node, found {found}")
            }
            Self::NoImpl { span, class, found } => {
                write!(f, "{span}: {found} has no impl of {class}")
            }
            Self::Ambiguous { span, class } => {
                write!(f, "{span}: nothing decides which type this {class} is for")
            }
            Self::MissingConstraint { span, constraint } => {
                write!(f, "{span}: the signature needs {constraint}")
            }
            Self::Overlap { span, class, head } => {
                write!(f, "{span}: {head} already has an impl of {class}")
            }
        }
    }
}
