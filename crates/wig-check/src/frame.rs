#[derive(Clone, Debug, Default, PartialEq)]
pub struct Frame {
    pub vars: Vec<usize>,
    pub names: Vec<String>,
}
