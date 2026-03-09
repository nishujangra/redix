/// Radix tree
use crate::{node::RadixNode, utils::prefix::longest_common_prefix};


pub struct RadixTree<T> {
    pub root: RadixNode<T>
}

// Public API
impl<T> RadixTree<T> {
    pub fn new() -> Self {
        Self { root: RadixNode::new(Vec::new()) }
    }

    pub fn from_root(root: RadixNode<T>) -> Self {
        Self {
            root: root
        }
    }

    pub fn is_empty(&self) -> bool {
        self.root.value.is_none() && self.root.children.is_empty()
    }

    pub fn children(&self) -> &Vec<RadixNode<T>> {
        &self.root.children
    }
    
    pub fn contains(&self, key: &[u8]) -> bool {
        if key.is_empty() {
            return self.root.value.is_some();
        }

        Self::contains_at(&self.root, key)
    }

    // insert(key, val)
    pub fn insert(&mut self, key: &[u8], value: T) {
        // empty key == root node
        if key.is_empty() {
            return self.root.value = Some(value);
        }

        Self::insert_at(&mut self.root, key, value);        
    }

    // get(key: &str)
    pub fn get(&self, key: &[u8]) -> Option<&T> {
        // empty key == root node
        if key.is_empty() {
            return self.root.value.as_ref();
        }

        Self::get_at(&self.root, key)
    }
}


// Private API
impl<T> RadixTree<T> {
    fn insert_at(node: &mut RadixNode<T>, key: &[u8], value: T) {
        let lcp_len = longest_common_prefix(&node.prefix, key);

        // Case 1: Split if prefix partially macthes
        if lcp_len < node.prefix.len() {
            let old_suffix = node.prefix[lcp_len..].to_vec();

            // child of old now are child of new node (fixing the current radix tree)
            // insert new node in the end with key_remaining
            let new_child =  RadixNode {
                prefix: old_suffix,
                value: node.value.take(),
                children: std::mem::take(&mut node.children),
            };

            node.prefix.truncate(lcp_len); // trim prefix
            node.children = vec![new_child]; // new child
        } 

        let key_remain = &key[lcp_len..];


        // Case 2: Exact match, add it has the child of that node
        if key_remain.is_empty() {
            node.value = Some(value);
            return;
        }

        // Case 3: Check children for match
        for child in node.children.iter_mut() {
            let child_lcp = longest_common_prefix(&child.prefix, key_remain);
            if child_lcp > 0 {
                // recursion on children
                return Self::insert_at(child, key_remain, value);
            }
        }

        // Case 4: No matching child, add new child
        node.children.push(RadixNode { 
            prefix: key_remain.to_vec(), 
            value: Some(value), 
            children: Vec::new(),
        });
    }


    fn get_at<'g>(node: &'g RadixNode<T>, key: &[u8]) -> Option<&'g T> {
        let lcp_len = longest_common_prefix(&node.prefix, key);

        // If lcp < node prefix, key does not exist
        if lcp_len < node.prefix.len() {
            return None;
        }

        let key_remain = &key[lcp_len..];

        // exact match case
        if key_remain.is_empty() {
            return node.value.as_ref();
        }

        // Search in child recusrively
        for child in node.children.iter() {
            let child_lcp = longest_common_prefix(&child.prefix, key_remain);
            if child_lcp > 0 {
                return Self::get_at(child, key_remain);
            }
        }

        // No match
        None
    }

    fn contains_at(node: &RadixNode<T>, key: &[u8]) -> bool {
        let lcp_len = longest_common_prefix(&node.prefix, key);

        // key does not exists
        if lcp_len < node.prefix.len() {
            return false;
        }

        let key_remain = &key[lcp_len..];

        // for exact match
        if key_remain.is_empty() {
            return node.value.is_some();
        }

        // check child
        for child in node.children.iter() {
            let child_lcp = longest_common_prefix(&child.prefix, key_remain);
            if child_lcp > 0 {
                return Self::contains_at(child, key_remain);
            }
        }

        // no matching child
        false
    }

}