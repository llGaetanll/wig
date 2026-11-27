use crate::range::Range;

#[derive(Clone, Debug)]
pub struct Hover {
    pub range: Range,
    pub text: String,
}
