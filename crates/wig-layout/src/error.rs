use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    NoFont { id: String, font: String },
    TextSize { id: String, size: f64 },
    Solver(String),
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::NoFont { id, font } => write!(f, "{id}: the font {font} is not installed"),
            Self::TextSize { id, size } => {
                write!(f, "{id}: text cannot have a size of {size}")
            }
            Self::Solver(reason) => write!(f, "no layout: {reason}"),
        }
    }
}

impl std::error::Error for Error {}
