//! Public captures contracts.

use regexity::{Regex, regex};

regex!(KvPair, r"(\w+)=(\w+)");

#[test]
fn capture_locations_reuse() {
    let mut locs = KvPair.capture_locations();
    let m = KvPair
        .captures_read(&mut locs, "ab=12")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(m.as_str(), "ab=12");
    assert_eq!(locs.len(), 3);
    assert_eq!(locs.get(0), Some((0, 5)));
    assert_eq!(locs.get(1), Some((0, 2)));
    assert_eq!(locs.get(2), Some((3, 5)));
    let m2 = KvPair
        .captures_read_at(&mut locs, "zz cd=9", 0)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(m2.as_str(), "cd=9");
    assert_eq!(locs.get(2), Some((6, 7)));
    assert!(KvPair.captures_read(&mut locs, "no pairs here").is_none());
}
