//! Independent byte snapshots include byte-interior origins and raw bytes.

#![allow(missing_docs, clippy::unwrap_used, reason = "differential test code")]

use regexity::{Regex, regex};
use regexity_fuzz_tests::{BSnap, BYTE_CASES, Checked, bsnap, bsnap_of_regex_oracle, check_bytes};
use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{PlanBackend, RegexBuilder};

regex!(Captured, r"(a)(b?)", bytes, dialect = Rust);
regex!(
    CapturedCps,
    r"(a)(b)",
    bytes,
    dialect = Rust,
    force_backend = Cps
);
regex!(
    CapturedNfa,
    r"(a)(b)",
    bytes,
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    CapturedOnePass,
    r"(a)(b)",
    bytes,
    dialect = Rust,
    force_backend = OnePass
);
regex!(Nullable, r"(a*)", bytes, dialect = Rust);
regex!(Priority, r"(ab|a)(b?)", bytes, dialect = Rust);
regex!(Raw, r"([\x80-\xff]+)|(\x00)", bytes, dialect = Rust);
regex!(Context, r"(?m:^a$)|(\ba\b)|(\z)", bytes, dialect = Rust);

const HAYSTACKS: &[&[u8]] = &[
    b"",
    b"ab a abb",
    b"bbb",
    b"\x00a\xffab\x80",
    b"\xc3\xa9a\xf0\x9f\x98\x80ab",
    b"\xc3a\xe2\x82ab\xf0\x9fa",
    b"\xc0\xaf\xed\xa0\x80\xf4\x90\x80\x80",
    b"a\na\r\na\n",
];

fn compare<R: Regex<[u8]>>(re: &R, pattern: &str, haystack: &[u8]) -> BSnap {
    let oracle = regex::bytes::RegexBuilder::new(pattern)
        .unicode(false)
        .build()
        .expect("test fixture must compile or produce the expected match");
    let got = bsnap(re, haystack);
    let want = bsnap_of_regex_oracle(&oracle, haystack);
    assert_eq!(got, want, "pattern={pattern:?} haystack={haystack:?}");
    assert_eq!(got.count, got.find_iter.len());
    assert_eq!(
        got.count_span_bytes,
        got.find_iter.iter().map(|&(a, b)| b - a).sum::<usize>()
    );
    assert_eq!(got.captures.as_ref().and_then(|caps| caps[0]), got.find);
    assert_eq!(
        got.captures_iter
            .iter()
            .map(|caps| caps[0])
            .collect::<Vec<_>>(),
        got.find_iter.iter().copied().map(Some).collect::<Vec<_>>()
    );
    assert_eq!(got.find_at.len(), haystack.len() + 3);
    assert_eq!(&got.find_at[haystack.len() + 1..], &[None, None]);
    got
}

#[test]
fn byte_snapshots_match_independent_oracle_at_every_origin() {
    for haystack in HAYSTACKS {
        compare(&Captured, r"(a)(b?)", haystack);
        compare(&Nullable, r"(a*)", haystack);
        compare(&Priority, r"(ab|a)(b?)", haystack);
        compare(&Raw, r"([\x80-\xff]+)|(\x00)", haystack);
        compare(&Context, r"(?m:^a$)|(\ba\b)|(\z)", haystack);
    }
}

#[test]
fn byte_forced_capture_backends_are_genuine_and_match_the_oracle() {
    for backend in [PlanBackend::Cps, PlanBackend::Nfa, PlanBackend::OnePass] {
        let facts = RegexBuilder::new("ByteObservationPin", r"(a)(b)")
            .dialect(Dialect::Rust)
            .bytes(true)
            .force_backend(backend)
            .codegen_facts()
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(facts.backends.chosen, backend, "force declined {backend:?}");
    }
    for haystack in HAYSTACKS {
        compare(&CapturedCps, r"(a)(b)", haystack);
        compare(&CapturedNfa, r"(a)(b)", haystack);
        compare(&CapturedOnePass, r"(a)(b)", haystack);
    }
}

#[test]
fn byte_origins_do_not_round_to_utf8_boundaries() {
    let got = compare(&Raw, r"([\x80-\xff]+)|(\x00)", b"\xc3\xa9\x00\xff");
    assert_eq!(got.find_at[1], Some((1, 2)));
    assert_eq!(got.count, 3);
    assert_eq!(got.count_span_bytes, 4);
    let empty = compare(&Nullable, r"(a*)", b"\xc3\xa9");
    assert_eq!(empty.find_iter, [(0, 0), (1, 1), (2, 2)]);
}

#[test]
fn generated_byte_pool_observes_invalid_utf8_with_no_silent_declines() {
    assert!(!BYTE_CASES.is_empty());
    let mut compared = 0;
    let mut declined = 0;
    let mut excluded = 0;
    for idx in 0..BYTE_CASES.len() {
        for haystack in HAYSTACKS {
            match check_bytes(idx, haystack)
                .expect("test fixture must compile or produce the expected match")
            {
                Checked::Compared => compared += 1,
                Checked::Declined => declined += 1,
                Checked::Excluded(_) => excluded += 1,
            }
        }
    }
    eprintln!("byte observations: {compared} compared, {declined} declined, {excluded} excluded");
    assert!(compared > 0);
    assert_eq!(
        compared + declined + excluded,
        BYTE_CASES.len() * HAYSTACKS.len()
    );
}
