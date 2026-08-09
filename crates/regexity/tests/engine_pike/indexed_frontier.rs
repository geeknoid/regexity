//! Priority, origin, and workspace reuse through generated native searches.

use regexity::{Regex, regex};

macro_rules! frontier {
    ($test:ident, $text:ident, $bytes:ident, $pattern:literal) => {
        regex!($text, $pattern, dialect = Rust, force_backend = Nfa);
        regex!($bytes, $pattern, bytes, dialect = Rust, force_backend = Nfa);

        #[test]
        fn $test() {
            let oracle = regex::Regex::new($pattern).expect("text oracle");
            let byte_oracle = regex::bytes::Regex::new($pattern).expect("byte oracle");
            let mut inputs: Vec<String> = [
                "",
                "abb",
                "acbbb",
                "xxabbbbb",
                "bbb!ab!ac",
                "aaab",
                "aaaa",
                "xaba!aaab!ab",
                "aaac",
                "xaaab!ac!aab",
                "aaxab",
                "ab",
                "bb",
                "aaaab",
                "baab",
                "aaac!aaab!bb",
                "!",
                "ab!",
                "ab!ab",
                "é",
                "abéba!",
                "🦀a",
                "xaaa!xaaaa",
                "éaaa!xaaa",
                "!aaa!",
            ]
            .map(str::to_owned)
            .into();
            for length in [1, 2, 3, 17, 129] {
                inputs.push(format!("!!{}b", "a".repeat(length)));
            }
            inputs.push(format!("{}!ab!{}c!aaab", "a".repeat(513), "a".repeat(257)));
            for repetitions in [1, 2, 31, 257] {
                inputs.push("abb!ac!a!bbb!".repeat(repetitions));
                inputs.push("abb!aaab!aaaa!x!".repeat(repetitions));
                inputs.push(format!("é{}bbb", "!bbbb!ac!a!b!🦀".repeat(repetitions)));
            }
            for text in inputs {
                for at in (0..=text.len()).filter(|&at| text.is_char_boundary(at)) {
                    assert_eq!(
                        $text.find_at(&text, at).map(|m| (m.start(), m.end())),
                        oracle.find_at(&text, at).map(|m| (m.start(), m.end())),
                        "{} on {text:?} at {at}",
                        $pattern
                    );
                }
                let bytes = text.as_bytes();
                for at in 0..=bytes.len() {
                    assert_eq!(
                        $bytes.find_at(bytes, at).map(|m| (m.start(), m.end())),
                        byte_oracle.find_at(bytes, at).map(|m| (m.start(), m.end())),
                        "{} on {bytes:?} at {at}",
                        $pattern
                    );
                }
                for _ in 0..2 {
                    assert_eq!($text.count(&text), oracle.find_iter(&text).count());
                    assert_eq!($bytes.count(bytes), byte_oracle.find_iter(bytes).count());
                }
                assert_eq!(
                    $text
                        .find_iter(&text)
                        .map(|m| (m.start(), m.end()))
                        .collect::<Vec<_>>(),
                    oracle
                        .find_iter(&text)
                        .map(|m| (m.start(), m.end()))
                        .collect::<Vec<_>>()
                );
                assert_eq!(
                    $bytes
                        .find_iter(bytes)
                        .map(|m| (m.start(), m.end()))
                        .collect::<Vec<_>>(),
                    byte_oracle
                        .find_iter(bytes)
                        .map(|m| (m.start(), m.end()))
                        .collect::<Vec<_>>()
                );
            }
        }
    };
}

frontier!(
    epsilon_match_cuts_later_seeds,
    Cutoff,
    ByteCutoff,
    "ac|a|b+"
);
frontier!(
    earlier_continuations_survive_acceptance,
    Retained,
    ByteRetained,
    "ab|a+"
);
frontier!(
    carried_seeds_keep_start_origins,
    Origins,
    ByteOrigins,
    "a+b|ac"
);
frontier!(
    shared_targets_keep_first_origin,
    Shared,
    ByteShared,
    "(?:a|a|[ab]|a)a*b"
);
frontier!(
    nullable_progress_at_eof_and_utf8,
    Nullable,
    ByteNullable,
    "[ab]*"
);
frontier!(eof_assertion_after_loop, End, ByteEnd, r"[ab]*\z");
frontier!(
    prefix_handoff_preserves_left_context,
    Context,
    ByteContext,
    r"(?-u:\B)a+"
);
