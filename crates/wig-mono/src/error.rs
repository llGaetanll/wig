use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

use wig_lex::Span;

#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    Ambiguous {
        span: Span,
        class: String,
    },
    NoImpl {
        span: Span,
        class: String,
        found: String,
    },
    Recursive {
        span: Span,
        name: String,
    },
}

impl Error {
    pub fn span(&self) -> Span {
        match self {
            Self::Ambiguous { span, .. }
            | Self::NoImpl { span, .. }
            | Self::Recursive { span, .. } => *span,
        }
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::Ambiguous { span, class } => {
                write!(f, "{span}: nothing decides which type this {class} is for")
            }
            Self::NoImpl { span, class, found } => {
                write!(f, "{span}: {found} has no impl of {class}")
            }
            Self::Recursive { span, name } => write!(
                f,
                "{span}: {name} calls itself at a different type, so it has no end"
            ),
        }
    }
}
