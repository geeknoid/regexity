//! Keep the mandatory byte-EOI compilation contract active independently.

use regexity::{Regex, regex};

regex!(
    ByteEoi,
    r"(?s:.{1,2})\z",
    bytes,
    dialect = Rust,
    force_backend = Dfa
);

#[test]
fn end_of_input_is_not_byte_255() {
    let oracle = regex::bytes::Regex::new(r"(?s-u:.{1,2})\z").expect("byte oracle");
    for byte in u8::MIN..=u8::MAX {
        for text in [vec![byte], vec![0, byte, 255], vec![b'a', byte, b'\n']] {
            assert_eq!(
                ByteEoi.find(&text).map(|m| m.range()),
                oracle.find(&text).map(|m| m.range()),
                "{text:?}"
            );
            assert_eq!(ByteEoi.count(&text), oracle.find_iter(&text).count());
        }
    }
    assert_eq!(ByteEoi.count(b""), 0);
}
