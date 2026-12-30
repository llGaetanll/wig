use crate::paragraph::Paragraph;
use crate::placed::Placed;

#[derive(Clone, Debug, PartialEq)]
pub enum Content {
    Children(Vec<Placed>),
    Text(Paragraph),
}
