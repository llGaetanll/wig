use wig_resolve::ROOT;

#[derive(Clone, Debug, PartialEq)]
pub struct Source {
    pub module: String,
    pub path: String,
    pub text: String,
}

impl Source {
    pub fn new(module: &str, path: &str, text: &str) -> Self {
        Self {
            module: module.to_owned(),
            path: path.to_owned(),
            text: text.to_owned(),
        }
    }

    pub fn root(text: &str) -> Self {
        Self::new(ROOT, "main.wig", text)
    }
}
