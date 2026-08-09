#![allow(missing_docs, missing_debug_implementations, reason = "test code")]

use regexity::{Regex, regex};

regex!(LookaheadEmptyCount, r"c|(?=a)", dialect = Pcre);
regex!(LookbehindEmptyCount, r"c|(?<=a)", dialect = Pcre);
regex!(UnconditionalEmptyCount, r"c|", dialect = Pcre);

#[test]
fn nullable_count_respects_lookaround() {
    for input in ["", "bbb", "é"] {
        assert_eq!(LookaheadEmptyCount.count(input), 0, "{input:?}");
        assert_eq!(LookbehindEmptyCount.count(input), 0, "{input:?}");
    }
    assert_eq!(LookaheadEmptyCount.count("a"), 1);
    assert_eq!(LookbehindEmptyCount.count("a"), 1);
    assert_eq!(UnconditionalEmptyCount.count("bbb"), 4);
}
