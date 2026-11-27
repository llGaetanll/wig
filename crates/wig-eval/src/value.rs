use wig_tree::Color;
use wig_tree::Node;

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Number(f64),
    Bool(bool),
    Text(String),
    Colour(Color),
    Record(Vec<(String, Value)>),
    List(Vec<Value>),
    Element(Node),
    Function { name: String, given: Vec<Value> },
}

impl Value {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Number(_) => "a number",
            Self::Bool(_) => "a boolean",
            Self::Text(_) => "a string",
            Self::Colour(_) => "a colour",
            Self::Record(_) => "a record",
            Self::List(_) => "a list",
            Self::Element(_) => "a node",
            Self::Function { .. } => "a function",
        }
    }
}
