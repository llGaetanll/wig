use crate::place::Place;
use serde::Deserialize;
use serde::Serialize;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Span {
    pub start: Place,
    pub end: Place,
}

impl Span {
    pub fn new(start: Place, end: Place) -> Self {
        Self { start, end }
    }

    pub fn at(place: Place) -> Self {
        Self {
            start: place,
            end: place,
        }
    }

    pub fn contains(self, place: Place) -> bool {
        self.start <= place && place < self.end
    }

    pub fn within(self, other: Self) -> bool {
        other.start <= self.start && self.end <= other.end
    }

    pub fn to(self, end: Self) -> Self {
        Self {
            start: self.start,
            end: end.end,
        }
    }
}

impl std::fmt::Display for Span {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.start)
    }
}
