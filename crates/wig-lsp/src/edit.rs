use crate::range::Range;

#[derive(Clone, Debug)]
pub struct Edit {
    pub range: Range,
    pub text: String,
}
