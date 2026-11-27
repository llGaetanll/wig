use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

use wig_lex::Span;

#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    In {
        name: String,
        err: Box<Error>,
    },
    Duplicate {
        span: Span,
        name: String,
    },
    Unknown {
        span: Span,
        name: String,
    },
    NotCallable {
        span: Span,
    },
    WrongType {
        span: Span,
        wanted: &'static str,
        found: &'static str,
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
    DivideByZero {
        span: Span,
    },
    Incomparable {
        span: Span,
    },
    Cycle {
        name: String,
    },
    NoEntry {
        name: String,
    },
}

impl Error {
    pub fn span(&self) -> Option<Span> {
        match self {
            Self::In { err, .. } => err.span(),
            Self::Duplicate { span, .. }
            | Self::Unknown { span, .. }
            | Self::NotCallable { span }
            | Self::WrongType { span, .. }
            | Self::UnknownField { span, .. }
            | Self::MissingField { span, .. }
            | Self::MissingArgument { span, .. }
            | Self::Arity { span, .. }
            | Self::DivideByZero { span }
            | Self::Incomparable { span } => Some(*span),
            Self::Cycle { .. } | Self::NoEntry { .. } => None,
        }
    }

    pub fn inner(&self) -> &Self {
        match self {
            Self::In { err, .. } => err.inner(),
            found => found,
        }
    }

    pub fn within(self, name: &str) -> Self {
        match self {
            Self::In { .. } => self,
            found => Self::In {
                name: name.to_owned(),
                err: Box::new(found),
            },
        }
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::In { name, err } => write!(f, "in {name}, {err}"),
            Self::Duplicate { span, name } => write!(f, "{span}: {name} is defined twice"),
            Self::Unknown { span, name } => write!(f, "{span}: nothing is called {name}"),
            Self::NotCallable { span } => write!(f, "{span}: this is not a function"),
            Self::WrongType {
                span,
                wanted,
                found,
            } => write!(f, "{span}: wanted {wanted}, found {found}"),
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
            Self::MissingArgument { span, field } => {
                write!(f, "{span}: the record given here has no {field}")
            }
            Self::Arity {
                span,
                name,
                wanted,
                found,
            } => write!(f, "{span}: {name} takes {wanted} arguments, given {found}"),
            Self::DivideByZero { span } => write!(f, "{span}: this divides by zero"),
            Self::Incomparable { span } => write!(f, "{span}: two functions cannot be compared"),
            Self::Cycle { name } => write!(f, "{name} is defined in terms of itself"),
            Self::NoEntry { name } => write!(f, "nothing is called {name}"),
        }
    }
}
