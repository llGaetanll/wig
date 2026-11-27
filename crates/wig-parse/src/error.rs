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
    NoEquation {
        span: Span,
        name: String,
    },
    PublicSignature {
        span: Span,
        name: String,
    },
    LetSignature {
        span: Span,
        name: String,
    },
    Chained {
        span: Span,
    },
}

impl Error {
    pub fn span(&self) -> Span {
        match self {
            Self::Unexpected { span, .. }
            | Self::UnexpectedEnd { span, .. }
            | Self::NoEquation { span, .. }
            | Self::PublicSignature { span, .. }
            | Self::LetSignature { span, .. }
            | Self::Chained { span } => *span,
        }
    }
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
            Self::NoEquation { span, name } => {
                write!(f, "{span}: {name} has a type signature but no definition")
            }
            Self::PublicSignature { span, name } => {
                write!(
                    f,
                    "{span}: pub goes on the equation of {name}, not its signature"
                )
            }
            Self::LetSignature { span, name } => {
                write!(f, "{span}: the signature of {name} is written without let")
            }
            Self::Chained { span } => {
                write!(
                    f,
                    "{span}: comparisons do not chain; join them with && instead"
                )
            }
        }
    }
}
