use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

use wig_lex::Span;

#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    Unknown {
        span: Span,
        name: String,
    },
    NoModule {
        span: Span,
        module: String,
    },
    Undefined {
        span: Span,
        module: String,
        name: String,
    },
    Private {
        span: Span,
        module: String,
        name: String,
    },
    Duplicate {
        span: Span,
        name: String,
    },
    Element {
        span: Span,
        name: String,
    },
    PublicInRoot {
        span: Span,
        name: String,
    },
    Cycle {
        modules: Vec<String>,
    },
}

impl Error {
    pub fn span(&self) -> Option<Span> {
        match self {
            Self::Unknown { span, .. }
            | Self::NoModule { span, .. }
            | Self::Undefined { span, .. }
            | Self::Private { span, .. }
            | Self::Duplicate { span, .. }
            | Self::Element { span, .. }
            | Self::PublicInRoot { span, .. } => Some(*span),
            Self::Cycle { .. } => None,
        }
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::Unknown { span, name } => write!(f, "{span}: nothing is called {name}"),
            Self::NoModule { span, module } => write!(f, "{span}: no module is called {module}"),
            Self::Undefined { span, module, name } => {
                write!(f, "{span}: {module} defines nothing called {name}")
            }
            Self::Private { span, module, name } => {
                write!(f, "{span}: {module}::{name} is not pub")
            }
            Self::Duplicate { span, name } => write!(f, "{span}: {name} is defined twice"),
            Self::Element { span, name } => {
                write!(
                    f,
                    "{span}: {name} is an element and cannot be defined again"
                )
            }
            Self::PublicInRoot { span, name } => write!(
                f,
                "{span}: nothing can use main.wig, so {name} cannot be pub"
            ),
            Self::Cycle { modules } => {
                let names: Vec<&str> = modules.iter().map(|name| display(name)).collect();

                write!(f, "modules cannot use each other: {}", names.join(" -> "))
            }
        }
    }
}

fn display(module: &str) -> &str {
    match module {
        "" => "main",
        found => found,
    }
}
