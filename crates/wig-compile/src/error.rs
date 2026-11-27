use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    In { path: String, err: Box<Error> },
    Lex(wig_lex::Error),
    Parse(wig_parse::Error),
    Resolve(wig_resolve::Error),
    Check(wig_check::Error),
    Eval(wig_eval::Error),
}

impl Error {
    pub fn within(self, path: &str) -> Self {
        Self::In {
            path: path.to_owned(),
            err: Box::new(self),
        }
    }

    pub fn inner(&self) -> &Self {
        match self {
            Self::In { err, .. } => err.inner(),
            found => found,
        }
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::In { path, err } => write!(f, "{path}:{err}"),
            Self::Lex(err) => write!(f, "{err}"),
            Self::Parse(err) => write!(f, "{err}"),
            Self::Resolve(err) => write!(f, "{err}"),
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

impl From<wig_resolve::Error> for Error {
    fn from(err: wig_resolve::Error) -> Self {
        Self::Resolve(err)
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
