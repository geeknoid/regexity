//! Integrated optimization contracts, checked against the Rust regex engine.

use regexity::helpers::{MergedLiteralSet, Substring};

#[test]
fn dense_literal_fallback_keeps_verified_prefix_and_unverified_candidate() {
    let searcher = Substring::new(b"ab~c");
    let reference = regex::bytes::Regex::new("ab~c").expect("literal regex");
    for successes in [0, 1, 3] {
        for failures in [14, 15, 16, 17, 32] {
            let text = format!(
                "{}{}{}ab~cab~c!",
                "ab~c!".repeat(successes),
                "!".repeat(1024),
                "xx~x".repeat(failures)
            );
            let bytes = text.as_bytes();
            let expected = reference.find_iter(bytes).count();
            assert_eq!(searcher.count_with_probe(bytes, 4), expected);
            assert_eq!(searcher.count_with_byte_probe(bytes, 4, b'~', 2), expected);
            for from in [0, successes * 5, successes * 5 + 513, text.len()] {
                assert_eq!(
                    searcher.find_with_byte_probe(bytes, from, b'~', 2),
                    reference.find_at(bytes, from).map(|m| m.start()),
                    "successes={successes}, failures={failures}, from={from}"
                );
            }
        }
    }
}

#[test]
fn merged_literal_density_and_minimum_length_keep_priority() {
    for patterns in [
        vec!["ab~c", "ab~cab", "xy~z"],
        vec!["ab~cab", "ab~c", "xy~z"],
        vec!["xy~z", "ab~c"],
    ] {
        let merged = MergedLiteralSet::new(&patterns);
        let reference = regex::bytes::Regex::new(&patterns.join("|")).expect("literal alternatives");
        for failures in [14, 15, 16, 17, 32] {
            for text in [
                String::new(),
                "ab~".to_owned(),
                "ab~c".to_owned(),
                format!(
                    "ab~c!{}{}ab~cabxy~zab~c",
                    "!".repeat(1024),
                    "xx~x".repeat(failures)
                ),
            ] {
                assert_eq!(
                    merged.count(text.as_bytes()),
                    reference.find_iter(text.as_bytes()).count(),
                    "{patterns:?}, failures={failures}"
                );
            }
        }
    }
    let empty = MergedLiteralSet::new(&[]);
    for bytes in [b"".as_slice(), b"a", b"ab~c"] {
        assert_eq!(empty.count(bytes), 0);
    }
}
