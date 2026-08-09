//! A vectorized greedy loop must give characters back only as far as its
//! character-count minimum, even when that boundary is not one byte wide.

use regexity::{Regex as _, regex};

regex!(GreedyNonComma, r"[^,]+é");

#[test]
fn a_multibyte_character_cannot_be_given_back_below_the_minimum() {
    let reference = regex::Regex::new(r"[^,]+é").expect("reference pattern is valid");
    for haystack in ["é", "xé", "éé", "中é", ",é"] {
        let ours = GreedyNonComma.find(haystack).map(|m| (m.start(), m.end()));
        let theirs = reference.find(haystack).map(|m| (m.start(), m.end()));
        assert_eq!(ours, theirs, "{haystack:?}");
    }
}
