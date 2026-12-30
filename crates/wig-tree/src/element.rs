use crate::text::Text;

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Element {
    #[default]
    Box,
    Text(Text),
}
