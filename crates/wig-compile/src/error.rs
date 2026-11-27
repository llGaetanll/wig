use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    NoSource { path: String },
    Lex(wig_lex::Error),
    Parse(wig_parse::Error),
    Check(wig_check::Error),
    Eval(wig_eval::Error),
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::NoSource { path } => write!(f, "no wig source at {path}"),
            Self::Lex(err) => write!(f, "{err}"),
            Self::Parse(err) => write!(f, "{err}"),
            Self::Check(err) => write!(f, "{err}"),
            Self::Eval(err) => write!(f, "{err}"),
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

impl From<wig_check::Error> for Error {
    fn from(err: wig_check::Error) -> Self {
        Self::Check(err)
    }
}

impl From<wig_eval::Error> for Error {
    fn from(err: wig_eval::Error) -> Self {
        Self::Eval(err)
    }
}
