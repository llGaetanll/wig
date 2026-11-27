use wig_tree::Node;

pub trait Backend {
    fn render(&mut self, root: &Node);
}
