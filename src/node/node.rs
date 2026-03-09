
#[derive(Debug)]
pub struct Node<T> {
    pub prefix: Vec<u8>,
    pub value: Option<T>,
    pub children: Vec<Node<T> >
}

impl<T> Node<T> {
    pub fn new(prefix: Vec<u8>) -> Self {
        Self {
            prefix,
            value: None,
            children: Vec::new()
        }
    }
}