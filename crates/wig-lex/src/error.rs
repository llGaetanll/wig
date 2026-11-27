use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

use crate::span::Span;

#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    UnknownCharacter { span: Span, found: char },
    UnterminatedText { span: Span },
    UnterminatedComment { span: Span },
    BadColour { span: Span, found: String },
    BadNumber { span: Span, found: String },
}

impl Error {
    pub fn span(&self) -> Span {
        match self {
            Self::UnknownCharacter { span, .. }
            | Self::UnterminatedText { span }
            | Self::UnterminatedComment { span }
            | Self::BadColour { span, .. }
            | Self::BadNumber { span, .. } => *span,
        }
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::UnknownCharacter { span, found } => {
                write!(f, "{span}: {found:?} means nothing here")
            }
            Self::UnterminatedText { span } => write!(f, "{span}: this string never ends"),
            Self::UnterminatedComment { span } => write!(f, "{span}: this comment never ends"),
            Self::BadColour { span, found } => write!(f, "{span}: {found} is not a colour"),
            Self::BadNumber { span, found } => write!(f, "{span}: {found} is not a number"),
        }
    }
}
