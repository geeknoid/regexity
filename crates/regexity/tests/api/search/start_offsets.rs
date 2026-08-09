//! A `start` that is not a character boundary must be rejected at the call, not
//! deferred into an unsliceable [`Match`].

use regexity::{Regex, regex};

regex!(Dot, r".");
regex!(Empty, r"");

#[test]
fn start_beyond_the_haystack_yields_none() {
    assert!(Dot.find_at("abc", 100).is_none());
    assert!(Dot.find_at("abc", 3).is_none());
    assert!(
        Empty
            .find_at("abc", 3)
            .is_some_and(|m| m.start() == 3 && m.end() == 3)
    );
}

#[test]
#[should_panic(expected = "character boundary")]
fn start_inside_a_multi_byte_character_panics() {
    let _ = Dot.find_at("\u{e9}\u{2603}x", 1);
}

#[test]
#[should_panic(expected = "character boundary")]
fn captures_at_inside_a_multi_byte_character_panics() {
    let _ = Dot.captures_at("\u{e9}\u{2603}x", 1);
}

#[test]
fn byte_haystacks_accept_every_offset() {
    regex!(ByteDot, r"(?-u).", bytes);
    let haystack = "\u{e9}\u{2603}x".as_bytes();
    for start in 0..=haystack.len() {
        let _ = ByteDot.find_at(haystack, start);
    }
}
