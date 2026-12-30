use crate::color::Color;
use crate::defaults::FONT_FAMILY;
use crate::defaults::FONT_SIZE;
use crate::defaults::FONT_WEIGHT;
use crate::defaults::TEXT_COLOR;

#[derive(Clone, Debug, PartialEq)]
pub struct Text {
    pub content: String,
    pub font: String,
    pub size: f64,
    pub weight: f64,
    pub color: Color,
}

impl Text {
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            font: FONT_FAMILY.to_owned(),
            size: FONT_SIZE,
            weight: FONT_WEIGHT,
            color: TEXT_COLOR,
        }
    }
}
