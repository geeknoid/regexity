//! Public API holdouts for strict ASCII pairs and Unicode nonpair boundaries.

use std::thread;

use regexity::{Regex, regex};

regex!(Pair, r"([kK])([sS])", dialect = Rust, force_backend = Cps);
regex!(
    ReverseOrder,
    r"([Kk])([Ss])",
    dialect = Rust,
    force_backend = Cps
);
regex!(
    Bytes,
    r"([kK])([sS])",
    bytes,
    dialect = Rust,
    force_backend = Cps
);
regex!(
    Folded,
    r"(?i:([k])([s]))",
    dialect = Rust,
    force_backend = Cps
);
regex!(
    Nonpair,
    r"([kK0])([^sS])",
    dialect = Rust,
    force_backend = Cps
);
regex!(
    Operations,
    r"([[kK\u{212a}]&&[kK]])",
    dialect = Rust,
    force_backend = Cps
);
regex!(
    SharedRun,
    r"[aA]{2,6}-hs33|[aA]{2,6}-ir34|[aA]{2,6}-jq35",
    dialect = Rust,
    force_backend = Cps
);

fn compare<R: Regex>(ours: &R, pattern: &str, text: &str) {
    let reference = regex::Regex::new(pattern).expect("independent Rust oracle");
    let expected: Vec<_> = reference.find_iter(text).map(|m| m.range()).collect();
    let actual: Vec<_> = ours.find_iter(text).map(|m| m.start()..m.end()).collect();
    assert_eq!(actual, expected, "{pattern}: {text:?}");
    assert_eq!(ours.count(text), expected.len(), "{pattern}: {text:?}");
    assert_eq!(ours.is_match(text), !expected.is_empty());
    for from in text
        .char_indices()
        .map(|(index, _)| index)
        .chain([text.len()])
    {
        assert_eq!(
            ours.find_at(text, from).map(|m| m.start()..m.end()),
            reference.find_at(text, from).map(|m| m.range()),
            "offset {from}: {pattern}: {text:?}"
        );
        let actual = ours.captures_at(text, from).map(|caps| {
            (0..reference.captures_len())
                .map(|index| caps.get(index).map(|m| m.start()..m.end()))
                .collect::<Vec<_>>()
        });
        let expected = reference.captures_at(text, from).map(|caps| {
            caps.iter()
                .map(|m| m.map(|m| m.range()))
                .collect::<Vec<_>>()
        });
        assert_eq!(actual, expected, "captures at {from}: {pattern}");
    }
    for from in [text.len() + 1, usize::MAX] {
        assert!(ours.find_at(text, from).is_none());
        assert!(ours.captures_at(text, from).is_none());
    }
}

#[test]
fn strict_pairs_preserve_captures_offsets_and_unicode_boundary_rejections() {
    for text in [
        "",
        "k",
        "s",
        "ks",
        "KS",
        "kS",
        "Ks",
        "ksKS",
        "\0\u{7f}\u{80}\u{ff}\u{100}\u{120}\u{d7ff}\u{e000}\u{10ffdf}\u{10ffff}ks",
        "\u{212a}s k\u{17f} \u{212a}\u{17f} Ks",
        "\u{1f642}KS\u{e9}kS",
    ] {
        compare(&Pair, r"([kK])([sS])", text);
        compare(&ReverseOrder, r"([Kk])([Ss])", text);
        compare(&Folded, r"(?i:([k])([s]))", text);
        compare(&Nonpair, r"([kK0])([^sS])", text);
        compare(&Operations, r"([[kK\u{212a}]&&[kK]])", text);
    }
}

#[test]
fn byte_pairs_scan_every_value_and_recover_after_invalid_utf8() {
    let reference = regex::bytes::Regex::new(r"([kK])([sS])").expect("byte oracle");
    let mut text: Vec<_> = (0..=u8::MAX).collect();
    text.extend_from_slice(b"\xffks\x80KS\xc0kS\xfeKs");
    let expected: Vec<_> = reference.find_iter(&text).map(|m| m.range()).collect();
    let actual: Vec<_> = Bytes.find_iter(&text).map(|m| m.start()..m.end()).collect();
    assert_eq!(actual, expected);
    assert_eq!(Bytes.count(&text), expected.len());
    assert_eq!(Bytes.count(b""), 0);
    for from in 0..=text.len() {
        assert_eq!(
            Bytes.find_at(&text, from).map(|m| m.start()..m.end()),
            reference.find_at(&text, from).map(|m| m.range())
        );
        let actual = Bytes.captures_at(&text, from).map(|caps| {
            (0..3)
                .map(|index| caps.get(index).map(|m| m.start()..m.end()))
                .collect::<Vec<_>>()
        });
        let expected = reference.captures_at(&text, from).map(|caps| {
            caps.iter()
                .map(|m| m.map(|m| m.range()))
                .collect::<Vec<_>>()
        });
        assert_eq!(actual, expected);
    }
}

#[test]
fn pair_shared_runs_keep_original_bounds_and_rejection_recovery() {
    let pattern = r"[aA]{2,6}-hs33|[aA]{2,6}-ir34|[aA]{2,6}-jq35";
    for length in [0, 1, 2, 5, 6, 7, 31, 32, 33] {
        for suffix in ["", "-", "-hs33", "-ir34", "-jq35", "-hs3!", "-\u{212a}"] {
            compare(
                &SharedRun,
                pattern,
                &format!("!{}{suffix}!aA-hs33!Aa-ir34", "a".repeat(length)),
            );
        }
    }
}

#[test]
fn pair_matchers_do_not_share_mutable_search_state() {
    thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                for _ in 0..32 {
                    compare(&Pair, r"([kK])([sS])", "\u{212a}s!Ks!k\u{17f}!kS");
                }
            });
        }
    });
}
