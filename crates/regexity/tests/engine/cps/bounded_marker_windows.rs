//! Independent full-result holdouts for the bounded CPS marker window.

use std::thread;

use regexity::{Regex, regex};

regex!(
    Greedy,
    r"[0-9]{2,6}-(a|aa)Z|[0-9]{2,6}-(aa|a)",
    dialect = Rust,
    force_backend = Cps
);
regex!(
    Lazy,
    r"[0-9]{2,6}?-(a|aa)Z|[0-9]{2,6}?-(aa|a)",
    dialect = Rust,
    force_backend = Cps
);
regex!(
    One,
    r"[0-9]{1}-hs33|[0-9]{1}-ir34|[0-9]{1}-jq35",
    dialect = Rust,
    force_backend = Cps
);
regex!(
    ThirtyTwo,
    r"[0-9]{32}-hs33|[0-9]{32}-ir34|[0-9]{32}-jq35",
    dialect = Rust,
    force_backend = Cps
);
regex!(
    Wide,
    r"[0-9]{2,32}-hs33|[0-9]{2,32}-ir34|[0-9]{2,32}-jq35",
    dialect = Rust,
    force_backend = Cps
);
regex!(
    Bytes,
    r"[0-9]{2,6}-(a|aa)Z|[0-9]{2,6}-(aa|a)",
    bytes,
    dialect = Rust,
    force_backend = Cps
);
regex!(
    Possessive,
    r"[0-9]{2,6}+-(a|aa)Z|[0-9]{2,6}+-(aa|a)",
    dialect = Pcre,
    force_backend = Cps
);

const PRIORITY: &str = r"[0-9]{2,6}-(a|aa)Z|[0-9]{2,6}-(aa|a)";

fn compare<R: Regex>(ours: &R, pattern: &str, text: &str) {
    let reference = regex::Regex::new(pattern).expect("independent regex oracle");
    let expected: Vec<_> = reference.find_iter(text).map(|m| m.range()).collect();
    let actual: Vec<_> = ours.find_iter(text).map(|m| m.start()..m.end()).collect();
    assert_eq!(actual, expected, "{pattern}: {text:?}");
    assert_eq!(ours.count(text), expected.len(), "{pattern}: {text:?}");
    assert_eq!(ours.is_match(text), reference.is_match(text));
    assert_eq!(
        ours.split(text).collect::<Vec<_>>(),
        reference.split(text).collect::<Vec<_>>()
    );
    assert_eq!(
        ours.replace_all(text, "#"),
        reference.replace_all(text, "#")
    );
    let actual: Vec<_> = ours
        .captures_iter(text)
        .map(|caps| {
            (0..reference.captures_len())
                .map(|i| caps.get(i).map(|m| m.start()..m.end()))
                .collect::<Vec<_>>()
        })
        .collect();
    let expected: Vec<_> = reference
        .captures_iter(text)
        .map(|caps| {
            caps.iter()
                .map(|m| m.map(|m| m.range()))
                .collect::<Vec<_>>()
        })
        .collect();
    assert_eq!(actual, expected, "ordered full captures: {text:?}");
    for from in text.char_indices().map(|(i, _)| i).chain([text.len()]) {
        assert_eq!(
            ours.find_at(text, from).map(|m| m.start()..m.end()),
            reference.find_at(text, from).map(|m| m.range()),
            "from {from}: {text:?}"
        );
        let actual = ours.captures_at(text, from).map(|caps| {
            (0..reference.captures_len())
                .map(|i| caps.get(i).map(|m| m.start()..m.end()))
                .collect::<Vec<_>>()
        });
        let expected = reference.captures_at(text, from).map(|caps| {
            caps.iter()
                .map(|m| m.map(|m| m.range()))
                .collect::<Vec<_>>()
        });
        assert_eq!(
            actual, expected,
            "full offset captures from {from}: {text:?}"
        );
    }
    for from in [text.len() + 1, usize::MAX] {
        assert!(ours.find_at(text, from).is_none());
        assert!(ours.captures_at(text, from).is_none());
    }
}

#[test]
fn malformed_marker_presence_is_not_acceptance_and_later_starts_survive() {
    for fragment in [
        "",
        "1",
        "12",
        "12-",
        "12x-A",
        "12x-aa",
        "12x-aaaaZ",
        "12xaaaaa-aa",
        "12aaaaaa",
        "1--aa",
        "------aa",
        "12-aa!",
        "12-aaZ",
        "12-aZ",
        "12-aaX",
        "123456-aa",
        "1234567-aa",
        "12\u{e9}-aa",
        "12\u{1f642}-aa",
        "12-\u{e9}",
        "12-aa\u{1f642}",
    ] {
        for text in [
            fragment.to_owned(),
            format!("\u{e9}!{fragment}!34-aaZ!56-aa"),
        ] {
            compare(&Greedy, PRIORITY, &text);
            compare(&Lazy, r"[0-9]{2,6}?-(a|aa)Z|[0-9]{2,6}?-(aa|a)", &text);
            // A disjoint marker prevents run give-back, so possessive and greedy
            // have the same independent Rust oracle for these prefixes.
            compare(&Possessive, PRIORITY, &text);
        }
    }
    let caps = Greedy.captures("12-aaZ").expect("first branch");
    assert_eq!(caps.get(1).map(|m| m.as_str()), Some("aa"));
    assert!(caps.get(2).is_none());
    let caps = Greedy
        .captures("12-aaX")
        .expect("later branch after suffix failure");
    assert!(caps.get(1).is_none());
    assert_eq!(caps.get(2).map(|m| m.as_str()), Some("aa"));
}

#[test]
fn minimum_maximum_max_plus_one_and_eof_use_original_matcher_bounds() {
    for length in [0, 1, 2, 3, 5, 6, 7, 31, 32, 33] {
        for suffix in ["", "-", "-hs33", "-ir34", "-jq35", "-hs3!", "x-hs33"] {
            let text = format!("\u{e9}{}{suffix}", "7".repeat(length));
            compare(&One, r"[0-9]{1}-hs33|[0-9]{1}-ir34|[0-9]{1}-jq35", &text);
            compare(
                &ThirtyTwo,
                r"[0-9]{32}-hs33|[0-9]{32}-ir34|[0-9]{32}-jq35",
                &text,
            );
            compare(
                &Wide,
                r"[0-9]{2,32}-hs33|[0-9]{2,32}-ir34|[0-9]{2,32}-jq35",
                &text,
            );
        }
    }
    // An unanchored search must recover at the next start, not reject the
    // whole input merely because the first start has max+1 run members.
    assert_eq!(
        ThirtyTwo
            .find(&format!("{}-hs33", "7".repeat(33)))
            .map(|m| m.start()),
        Some(1)
    );
}

#[test]
fn invalid_utf8_and_every_byte_offset_preserve_full_captures() {
    let reference = regex::bytes::Regex::new(PRIORITY).expect("byte oracle");
    for text in [
        b"".as_slice(),
        b"12x-A",
        b"\xff12x-aa\x8034-aaZ",
        b"12-\xffaa!34-aa",
        b"1234567-aa",
        b"12-aaZ\xff56-aa",
    ] {
        let expected: Vec<_> = reference.find_iter(text).map(|m| m.range()).collect();
        assert_eq!(
            Bytes
                .find_iter(text)
                .map(|m| m.start()..m.end())
                .collect::<Vec<_>>(),
            expected
        );
        assert_eq!(Bytes.count(text), expected.len());
        for from in 0..=text.len() {
            let actual = Bytes.captures_at(text, from).map(|caps| {
                (0..reference.captures_len())
                    .map(|i| caps.get(i).map(|m| m.start()..m.end()))
                    .collect::<Vec<_>>()
            });
            let expected = reference.captures_at(text, from).map(|caps| {
                caps.iter()
                    .map(|m| m.map(|m| m.range()))
                    .collect::<Vec<_>>()
            });
            assert_eq!(actual, expected, "{text:?} from {from}");
        }
    }
}

#[test]
fn concurrent_marker_false_positives_and_successes_do_not_share_state() {
    thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                for _ in 0..8 {
                    compare(&Greedy, PRIORITY, "\u{e9}12x-aa!34-aaZ!56-aaX");
                }
            });
        }
    });
}
