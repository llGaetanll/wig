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
    Prelude {
        span: Span,
        name: String,
    },
    UnknownClass {
        span: Span,
        name: String,
    },
    NotMethod {
        span: Span,
        class: String,
        name: String,
    },
    Missing {
        span: Span,
        class: String,
        method: String,
    },
    Head {
        span: Span,
        head: String,
    },
    ConstraintVar {
        span: Span,
        var: String,
    },
    MethodVar {
        span: Span,
        method: String,
        var: String,
    },
    AliasVar {
        span: Span,
        name: String,
        var: String,
    },
    AliasCycle {
        span: Span,
        name: String,
    },
    UnknownType {
        span: Span,
        name: String,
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
            | Self::PublicInRoot { span, .. }
            | Self::Prelude { span, .. }
            | Self::UnknownClass { span, .. }
            | Self::NotMethod { span, .. }
            | Self::Missing { span, .. }
            | Self::Head { span, .. }
            | Self::ConstraintVar { span, .. }
            | Self::MethodVar { span, .. }
            | Self::AliasVar { span, .. }
            | Self::AliasCycle { span, .. }
            | Self::UnknownType { span, .. } => Some(*span),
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
            Self::Prelude { span, name } => {
                write!(f, "{span}: {name} is already defined by the prelude")
            }
            Self::UnknownClass { span, name } => write!(f, "{span}: no class is called {name}"),
            Self::NotMethod { span, class, name } => {
                write!(f, "{span}: {class} has no method called {name}")
            }
            Self::Missing {
                span,
                class,
                method,
            } => write!(f, "{span}: this impl of {class} does not define {method}"),
            Self::Head { span, head } => write!(
                f,
                "{span}: an impl is for a named type or a list like [a], not {head}"
            ),
            Self::ConstraintVar { span, var } => {
                write!(
                    f,
                    "{span}: {var} is constrained but the type never mentions it"
                )
            }
            Self::AliasVar { span, name, var } => write!(
                f,
                "{span}: {name} is a name for one type, so it cannot leave {var} open"
            ),
            Self::AliasCycle { span, name } => {
                write!(f, "{span}: {name} is a name for itself")
            }
            Self::UnknownType { span, name } => write!(f, "{span}: no type is called {name}"),
            Self::MethodVar { span, method, var } => {
                write!(f, "{span}: the type of {method} must mention {var}")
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
