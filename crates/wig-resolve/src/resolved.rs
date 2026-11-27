use std::collections::BTreeSet;

use wig_ast::Definition;

#[derive(Clone, Debug, PartialEq)]
pub struct Resolved {
    pub definitions: Vec<Definition>,
    pub uses: BTreeSet<String>,
}
