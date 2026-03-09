
pub fn longest_common_prefix(a: &[u8], b: &[u8]) -> usize {
    let mut i = 0;

    while i < a.len() && i < b.len() {
        if a[i] != b[i] {
            break;
        }
        i += 1;
    }

    i
}