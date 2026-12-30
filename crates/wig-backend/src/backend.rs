use wig_tree::Placed;

pub trait Backend {
    fn render(&mut self, root: &Placed);
}
