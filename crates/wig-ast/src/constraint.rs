use serde::Deserialize;
use serde::Serialize;
use wig_lex::Span;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Constraint {
    pub class: String,
    pub var: String,
    pub span: Span,
}

impl std::fmt::Display for Constraint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {}", self.class, self.var)
    }
}

pub fn context(constraints: &[Constraint]) -> String {
    match constraints {
        [] => String::new(),
        [single] => format!("{single} => "),
        many => {
            let written: Vec<String> = many.iter().map(Constraint::to_string).collect();

            format!("({}) => ", written.join(", "))
        }
    }
}
