#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    clippy::unreadable_literal,
    clippy::field_reassign_with_default,
    clippy::too_long_first_doc_paragraph,
    clippy::missing_panics_doc,
    reason = "test/bench/example code"
)]
//! Public API-surface integration tests: the ergonomics around `Captures`,
//! `replace`/`replacen`, templates (`expand`), `extract`, `split`/`splitn`,
//! and reusable `CaptureLocations`. These exercise the same surface a downstream
//! crate would use.

use regexity::{Haystack, Regex, regex};

regex!(Date, r"(?<y>\d{4})-(?<m>\d{2})-(?<d>\d{2})");
regex!(Kv, r"(\w+)=(\w+)");
regex!(Word, r"\w+");
regex!(Comma, r"\s*,\s*");

#[test]
fn named_and_indexed_group_access() {
    let c = Date.captures("2024-01-31").unwrap();
    assert_eq!(c.get(0).unwrap().as_str(), "2024-01-31");
    assert_eq!(c.name("y").unwrap().as_str(), "2024");
    assert_eq!(c.name_text("m"), Some("01"));
    assert_eq!(&c[3], "31"); // Index<usize>
    assert_eq!(&c["d"], "31"); // Index<&str>
    assert_eq!(c.len(), 4); // whole match + 3 groups
    assert!(c.name("missing").is_none());
}

#[test]
fn captures_iter_collects_all() {
    let pairs: Vec<(String, String)> = Kv
        .captures_iter("a=1 b=2 c=3")
        .map(|c| (c[1].to_string(), c[2].to_string()))
        .collect();
    assert_eq!(
        pairs,
        vec![
            ("a".into(), "1".into()),
            ("b".into(), "2".into()),
            ("c".into(), "3".into()),
        ]
    );
}

#[test]
fn extract_destructures_groups() {
    let (whole, [y, m, d]) = Date.captures("2024-01-31").unwrap().extract();
    assert_eq!(whole, "2024-01-31");
    assert_eq!([y, m, d], ["2024", "01", "31"]);
}

#[test]
fn expand_template() {
    let c = Date.captures("2024-01-31").unwrap();
    let mut out = String::new();
    c.expand("${d}/${m}/${y}", &mut out);
    assert_eq!(out, "31/01/2024");
}

#[test]
fn replace_with_template_and_closure() {
    // `${name}` templates (named groups must be braced).
    assert_eq!(
        Date.replace("on 2024-01-31!", "${d}-${m}-${y}"),
        "on 31-01-2024!"
    );
    // Closure replacer.
    let shout = Word.replace_all("hi there", |c: &regexity::Captures| c[0].to_uppercase());
    assert_eq!(shout, "HI THERE");
}

#[test]
fn replacen_limits_replacements() {
    assert_eq!(Word.replacen("a b c d", 2, "X"), "X X c d");
}

#[test]
fn split_and_splitn() {
    let parts: Vec<&str> = Comma.split("a, b ,c,d").collect();
    assert_eq!(parts, vec!["a", "b", "c", "d"]);

    let limited: Vec<&str> = Comma.splitn("a,b,c,d", 2).collect();
    assert_eq!(limited, vec!["a", "b,c,d"]);
}

#[test]
fn reusable_capture_locations() {
    let mut locs = Date.capture_locations();
    let m = Date.captures_read(&mut locs, "2024-01-31");
    assert!(m.is_some());
    assert_eq!(locs.get(0), Some((0, 10)));
    assert_eq!(locs.get(1), Some((0, 4))); // year
    assert_eq!(locs.get(3), Some((8, 10))); // day
}

regex!(Rtl, r"(\w)\d", right_to_left, dialect = DotNet);

/// Both match iterators must be usable where a [`FusedIterator`] bound is
/// required, for every haystack type and in both directions.
///
/// This is a compile-time assertion: it is the bound itself that is under test,
/// so the body only has to be instantiated, not run. The behavioural half is
/// `both_match_iterators_keep_yielding_none` below.
const _: fn() = || {
    fn assert_fused<I: core::iter::FusedIterator>(_: I) {}

    // Generic over the haystack, so this holds for `[u8]` as much as for `str`
    // without needing a byte-mode pattern to instantiate it.
    fn over<H: Haystack + ?Sized, R: Regex<H> + ?Sized>(re: &R, h: &H) {
        assert_fused(re.find_iter(h));
        assert_fused(re.captures_iter(h));
    }

    over(&Word, "");
    over(&Rtl, "");
};

/// The contract [`FusedIterator`] states, in both directions: the right-to-left
/// iterators take a different code path (a materialized `vec::IntoIter`) from
/// the forward ones (a latching cursor), so both need exercising.
#[test]
fn both_match_iterators_keep_yielding_none() {
    let mut finds = Word.find_iter("one two");
    assert_eq!(finds.by_ref().count(), 2);
    for _ in 0..3 {
        assert!(finds.next().is_none());
    }

    let mut caps = Kv.captures_iter("a=1 b=2");
    assert_eq!(caps.by_ref().count(), 2);
    for _ in 0..3 {
        assert!(caps.next().is_none());
    }

    let mut rtl = Rtl.find_iter("a1 b2");
    assert_eq!(rtl.by_ref().count(), 2);
    for _ in 0..3 {
        assert!(rtl.next().is_none());
    }

    let mut rtl_caps = Rtl.captures_iter("a1 b2");
    assert_eq!(rtl_caps.by_ref().count(), 2);
    for _ in 0..3 {
        assert!(rtl_caps.next().is_none());
    }
}
