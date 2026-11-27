use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    BadSettings { path: String, reason: String },
    Lex(wig_lex::Error),
    Parse(wig_parse::Error),
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::BadSettings { path, reason } => write!(f, "{path}: {reason}"),
            Self::Lex(err) => write!(f, "{err}"),
            Self::Parse(err) => write!(f, "{err}"),
        }
    }
}

impl From<wig_lex::Error> for Error {
    fn from(err: wig_lex::Error) -> Self {
        Self::Lex(err)
    }
}

impl From<wig_parse::Error> for Error {
    fn from(err: wig_parse::Error) -> Self {
        Self::Parse(err)
    }
}
