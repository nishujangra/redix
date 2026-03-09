
#[derive(Debug)]
pub struct RadixNode<T> {
    /// For fast search
    pub prefix: Vec<u8>,

    /// Real value in that node
    pub value: Option<T>,

    /// Children
    pub children: Vec<RadixNode<T> >
}

impl<T> RadixNode<T> {
    pub fn new(prefix: Vec<u8>) -> Self {
        Self {
            prefix,
            value: None,
            children: Vec::new()
        }
    }
}