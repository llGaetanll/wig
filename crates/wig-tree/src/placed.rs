use crate::border::Border;
use crate::color::Color;
use crate::content::Content;
use crate::shadow::Shadow;

#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    pub id: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub border: Border,
    pub border_radius: f64,
    pub shadow: Vec<Shadow>,
    pub background: Option<Color>,
    pub opacity: f64,
    pub content: Content,
}
