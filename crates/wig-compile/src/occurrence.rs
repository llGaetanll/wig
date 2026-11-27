use crate::location::Location;

#[derive(Clone, Debug, PartialEq)]
pub struct Occurrence {
    pub at: Location,
    pub ty: Option<String>,
    pub target: Option<Location>,
}
