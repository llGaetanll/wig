use crate::align::Align;
use crate::border::Border;
use crate::color::Color;
use crate::direction::Direction;
use crate::padding::Padding;
use crate::shadow::Shadow;
use crate::size::Size;

#[derive(Clone, Debug, PartialEq)]
pub struct Style {
    pub width: Size,
    pub height: Size,
    pub grow: f64,
    pub direction: Direction,
    pub gap: f64,
    pub padding: Padding,
    pub align: Align,
    pub justify: Align,
    pub border: Border,
    pub border_radius: f64,
    pub shadow: Vec<Shadow>,
    pub background: Option<Color>,
    pub opacity: f64,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            width: Size::Auto,
            height: Size::Auto,
            grow: 0.0,
            direction: Direction::Down,
            gap: 0.0,
            padding: Padding::default(),
            align: Align::Stretch,
            justify: Align::Start,
            border: Border::default(),
            border_radius: 0.0,
            shadow: Vec::new(),
            background: None,
            opacity: 1.0,
        }
    }
}
