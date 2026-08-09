//! Overlapping alternatives keep their source priority in generated code.

use regexity::regex;

macro_rules! priority {
    ($test:ident, $matcher:ident, $pattern:literal) => {
        regex!($matcher, $pattern, dialect = Rust, force_backend = Nfa);

        #[test]
        fn $test() {
            let oracle = regex::Regex::new($pattern).expect("priority oracle");
            for text in [
                "", "a", "ab", "aba", "aab", "abb", "ba", "bab", "éab", "🦀aba",
            ] {
                super::tagged_arena_lifecycle::parity(&$matcher, &oracle, text);
            }
        }
    };
}

priority!(
    long_alternative_before_empty_continuation,
    LongFirst,
    "ab|a|a|ab"
);
priority!(
    short_alternative_before_long_continuation,
    ShortFirst,
    "a|ab|ab|a"
);
priority!(interleaved_duplicate_alternatives, Interleaved, "a|ab|a|ab");
priority!(empty_first_alternative, EmptyFirst, "|ab|a|a|ab");
priority!(empty_middle_alternative, EmptyMiddle, "ab|a||a|ab");
