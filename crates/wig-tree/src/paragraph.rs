use crate::color::Color;
use crate::line::Line;

#[derive(Clone, Debug, PartialEq)]
pub struct Paragraph {
    pub font: String,
    pub size: f64,
    pub weight: f64,
    pub color: Color,
    pub lines: Vec<Line>,
}
