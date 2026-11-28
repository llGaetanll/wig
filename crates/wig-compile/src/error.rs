use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

use wig_lex::Span;

#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    In { path: String, err: Box<Error> },
    Lex(wig_lex::Error),
    Parse(wig_parse::Error),
    Resolve(wig_resolve::Error),
    Check(wig_check::Error),
    Mono(wig_mono::Error),
    Eval(wig_eval::Error),
    Reserved { module: String },
}

impl Error {
    pub fn within(self, path: &str) -> Self {
        Self::In {
            path: path.to_owned(),
            err: Box::new(self),
        }
    }

    pub fn path(&self) -> Option<&str> {
        match self {
            Self::In { path, .. } => Some(path),
            _ => None,
        }
    }

    pub fn span(&self) -> Option<Span> {
        match self.inner() {
            Self::In { .. } => None,
            Self::Lex(err) => Some(err.span()),
            Self::Parse(err) => Some(err.span()),
            Self::Resolve(err) => err.span(),
            Self::Check(err) => Some(err.span()),
            Self::Mono(err) => Some(err.span()),
            Self::Eval(err) => err.span(),
            Self::Reserved { .. } => None,
        }
    }

    pub fn message(&self) -> String {
        let written = self.inner().to_string();

        match self.span() {
            Some(span) => written
                .strip_prefix(&format!("{span}: "))
                .unwrap_or(&written)
                .to_owned(),
            None => written,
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
            Self::Mono(err) => write!(f, "{err}"),
            Self::Eval(err) => write!(f, "{err}"),
            Self::Reserved { module } => {
                write!(f, "the module {module} is the prelude's; rename the file")
            }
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

impl From<wig_mono::Error> for Error {
    fn from(err: wig_mono::Error) -> Self {
        Self::Mono(err)
    }
}

impl From<wig_eval::Error> for Error {
    fn from(err: wig_eval::Error) -> Self {
        Self::Eval(err)
    }
}
