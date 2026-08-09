//! Public captures contracts.

use regexity::{Regex, regex};

regex!(Word, r"[a-z]{1,16}");

/// The `no_named_groups` helper the emitter installs for a pattern with no
/// named groups. It is public because generated code names it.
#[test]
fn a_pattern_without_named_groups_resolves_no_name() {
    assert_eq!(regexity::_private::no_named_groups("anything"), None);
    assert_eq!(Word.capture_names().count(), 1, "just the overall group");
}
