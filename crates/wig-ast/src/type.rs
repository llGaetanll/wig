use crate::type_field::TypeField;
use serde::Deserialize;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Type {
    Name(String),
    Var(String),
    Function(Box<Type>, Box<Type>),
    List(Box<Type>),
    Record(Vec<TypeField>, Option<String>),
}

impl std::fmt::Display for Type {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Name(name) | Self::Var(name) => write!(f, "{name}"),
            Self::Function(from, to) => match **from {
                Self::Function(_, _) => write!(f, "({from}) -> {to}"),
                _ => write!(f, "{from} -> {to}"),
            },
            Self::List(of) => write!(f, "[{of}]"),
            Self::Record(fields, rest) => {
                write!(f, "{{ ")?;

                for (at, field) in fields.iter().enumerate() {
                    let default = match &field.default {
                        Some(default) => format!(" = {default}"),
                        None => String::new(),
                    };
                    let comma = if at + 1 == fields.len() { "" } else { "," };

                    write!(f, "{} : {}{default}{comma} ", field.name, field.of)?;
                }

                if let Some(rest) = rest {
                    write!(f, "| {rest} ")?;
                }

                write!(f, "}}")
            }
        }
    }
}

impl Type {
    pub fn arguments(&self) -> Vec<&Self> {
        let mut out = Vec::new();
        let mut rest = self;

        while let Self::Function(from, to) = rest {
            out.push(&**from);
            rest = to;
        }

        out
    }

    pub fn after(&self, arguments: usize) -> Option<&Self> {
        match (arguments, self) {
            (0, _) => Some(self),
            (_, Self::Function(_, to)) => to.after(arguments - 1),
            _ => None,
        }
    }
}
