use std::collections::BTreeSet;

use wig_ast::Definition;

use crate::reference::Reference;

#[derive(Clone, Debug, PartialEq)]
pub struct Resolved {
    pub definitions: Vec<Definition>,
    pub uses: BTreeSet<String>,
    pub references: Vec<Reference>,
}
