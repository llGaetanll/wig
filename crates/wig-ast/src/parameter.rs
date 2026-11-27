use serde::Deserialize;
use serde::Serialize;

use crate::name::Name;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Parameter {
    Name(Name),
    Fields(Vec<Name>),
}

impl Parameter {
    pub fn names(&self) -> Vec<&Name> {
        match self {
            Self::Name(name) => vec![name],
            Self::Fields(fields) => fields.iter().collect(),
        }
    }
}
