// tests/basic-radix-tree.rs

use redix::RadixTree;

#[test]
fn basic_radix_tree_operations() {
    let mut tree = RadixTree::new();

    // Insert some keys
    tree.insert(b"foo", 42);
    tree.insert(b"foobar", 100);
    tree.insert(b"bar", 7);

    // Retrieve values
    assert_eq!(tree.get(b"foo"), Some(&42));
    assert_eq!(tree.get(b"foobar"), Some(&100));
    assert_eq!(tree.get(b"bar"), Some(&7));
    assert_eq!(tree.get(b"baz"), None);

    // Check if keys exist
    assert!(tree.contains(b"foo"));
    assert!(tree.contains(b"foobar"));
    assert!(tree.contains(b"bar"));
    assert!(!tree.contains(b"baz"));

    // Check if tree is empty
    assert!(!tree.is_empty());

    // Insert a key at root (empty key)
    tree.insert(b"", 999);
    assert_eq!(tree.get(b""), Some(&999));
}