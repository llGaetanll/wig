use std::collections::HashMap;

use wig_lex::Span;

use crate::frame::Frame;
use crate::instance::Instance;
use crate::typed::Typed;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Checked {
    pub typed: Vec<Typed>,
    pub instances: HashMap<(String, Span), Instance>,
    pub frames: HashMap<String, Frame>,
}
