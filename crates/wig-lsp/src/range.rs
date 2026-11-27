use crate::position::Position;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Range {
    pub start: Position,
    pub end: Position,
}
