use crate::node::Node;



pub struct RadixTree<T> {
    pub root: Node<T>
}

impl<T> RadixTree<T> {
    pub fn new() -> Self {
        Self { root: Node::new(Vec::new()) }
    }
}