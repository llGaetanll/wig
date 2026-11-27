use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

use wig_lex::Span;

#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    Unexpected {
        span: Span,
        wanted: String,
        found: String,
    },
    UnexpectedEnd {
        span: Span,
        wanted: String,
    },
    NoSignature {
        span: Span,
        name: String,
    },
    NoEquation {
        span: Span,
        name: String,
    },
    PublicEquation {
        span: Span,
        name: String,
    },
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::Unexpected {
                span,
                wanted,
                found,
            } => write!(f, "{span}: wanted {wanted}, found {found}"),
            Self::UnexpectedEnd { span, wanted } => {
                write!(f, "{span}: the file ends while wanting {wanted}")
            }
            Self::NoSignature { span, name } => {
                write!(f, "{span}: {name} is defined without a type signature")
            }
            Self::NoEquation { span, name } => {
                write!(f, "{span}: {name} has a type signature but no definition")
            }
            Self::PublicEquation { span, name } => {
                write!(
                    f,
                    "{span}: pub goes on the signature of {name}, not its equation"
                )
            }
        }
    }
}
