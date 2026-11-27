use crate::operator::Operator;
use serde::Deserialize;
use serde::Serialize;
use wig_lex::Span;
use wig_tree::Color;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Expr {
    pub kind: Kind,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Kind {
    Number(f64),
    Bool(bool),
    Text(String),
    Colour(Color),
    Name(String),
    Record(Vec<(String, Expr)>),
    List(Vec<Expr>),
    Field {
        record: Box<Expr>,
        name: String,
    },
    Apply {
        function: Box<Expr>,
        argument: Box<Expr>,
    },
    Binary {
        operator: Operator,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Negate(Box<Expr>),
    Not(Box<Expr>),
    If {
        condition: Box<Expr>,
        then: Box<Expr>,
        otherwise: Box<Expr>,
    },
}

impl std::fmt::Display for Expr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", crate::printing::single(self))
    }
}
