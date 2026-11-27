#[derive(Clone, Debug)]
pub enum RequestIdEditor {
    Number(i32),
    Text(String),
}
