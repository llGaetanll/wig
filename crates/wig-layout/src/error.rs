use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    NoFont { id: String, font: String },
    TextSize { id: String, size: f64 },
    TextWeight { id: String, weight: f64 },
    Solver(String),
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::NoFont { id, font } => write!(f, "{id}: the font {font} is not installed"),
            Self::TextSize { id, size } => {
                write!(f, "{id}: text cannot have a size of {size}")
            }
            Self::TextWeight { id, weight } => {
                write!(
                    f,
                    "{id}: a weight is a hundred from 100 to 900, not {weight}"
                )
            }
            Self::Solver(reason) => write!(f, "no layout: {reason}"),
        }
    }
}

impl std::error::Error for Error {}
