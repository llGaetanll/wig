use std::collections::BTreeSet;

use wig_ast::Definition;
use wig_ast::Type;

use crate::reference::Reference;

#[derive(Clone, Debug, PartialEq)]
pub struct Expansion {
    pub of: Type,
    pub defaults: Vec<Definition>,
    pub uses: BTreeSet<String>,
    pub references: Vec<Reference>,
}
