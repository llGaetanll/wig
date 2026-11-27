#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub enum Level {
    Atom,
    Apply,
    Negate,
    Product,
    Sum,
    Compare,
    And,
    Or,
    Condition,
}
