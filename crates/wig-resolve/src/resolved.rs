use std::collections::BTreeSet;

use wig_ast::Class;
use wig_ast::Definition;
use wig_ast::Impl;

use crate::reference::Reference;

#[derive(Clone, Debug, PartialEq)]
pub struct Resolved {
    pub definitions: Vec<Definition>,
    pub classes: Vec<Class>,
    pub impls: Vec<Impl>,
    pub uses: BTreeSet<String>,
    pub references: Vec<Reference>,
}
