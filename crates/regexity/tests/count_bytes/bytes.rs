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
//! Byte-haystack matching (`bytes` option), the analogue of `regex::bytes`.
//!
//! Every expectation here was pinned against `regex::bytes::Regex` with Unicode
//! disabled, using the probe haystack `b"a\xc3\xa9b\xe9c\xffd"`.

use regexity::bytes::Regex as _;
use regexity::bytes::RegexSet as _;
use regexity::{regex, regex_set};

regex!(Any, r".", bytes);
regex!(AnyS, r"(?s).", bytes);
regex!(NotA, r"[^a]", bytes);
regex!(HighRun, r"[\x80-\xff]+", bytes);
regex!(Word, r"\w+", bytes);
regex!(RawByte, r"\xe9", bytes);
regex!(CodePoint, r"\u00e9", bytes);
regex!(NonAsciiLit, r"é", bytes);
regex!(CiAscii, r"(?i)abc", bytes);
regex!(Boundary, r"\bcat\b", bytes);
regex!(Kv, r"(\w+)=([^;]+)", bytes);
regex!(Comma, r",", bytes);
regex!(Doubled, r"(?i)(\w)\1", bytes, dialect = Pcre);
regex!(ByteInnerSet, r"[\x80]+(?:A|aaaaaaaaZ)", bytes);

/// The probe haystack: valid UTF-8 `é`, then a lone `\xe9`, then a lone `\xff`.
const H: &[u8] = b"a\xc3\xa9b\xe9c\xffd";

#[test]
fn matches_haystacks_that_are_not_utf8() {
    assert!(NotA.is_match(H));
    assert_eq!(
        HighRun
            .find(H)
            .expect("test fixture must compile or produce the expected match")
            .as_bytes(),
        b"\xc3\xa9"
    );
}

#[test]
fn reverse_inner_set_handles_arbitrary_probe_bytes() {
    let found = ByteInnerSet
        .find(b"\x80A")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!((found.start(), found.end()), (0, 2));
}

#[test]
fn dot_is_a_single_byte() {
    // `.` steps one byte at a time, so the two bytes of `é` are two matches.
    assert_eq!(Any.find_iter(H).count(), H.len());
    assert_eq!(
        Any.find(H)
            .expect("test fixture must compile or produce the expected match")
            .range(),
        0..1
    );
    // `.` still excludes `\n` without the `s` flag; `(?s).` takes everything.
    assert_eq!(Any.find_iter(b"a\nb".as_slice()).count(), 2);
    assert_eq!(AnyS.find_iter(b"a\nb".as_slice()).count(), 3);
}

#[test]
fn negated_class_accepts_high_bytes() {
    // Byte-wise negation: every byte other than `a`, including `\xff`.
    let found: Vec<&[u8]> = NotA.find_iter(H).map(|m| m.as_bytes()).collect();
    assert_eq!(
        found,
        vec![
            b"\xc3".as_slice(),
            b"\xa9",
            b"b",
            b"\xe9",
            b"c",
            b"\xff",
            b"d",
        ]
    );
}

#[test]
fn raw_byte_escape_is_one_byte_but_code_point_escape_is_utf8() {
    // `\xNN` is a raw byte, so it finds the lone `\xe9` at index 4.
    assert_eq!(
        RawByte
            .find(H)
            .expect("test fixture must compile or produce the expected match")
            .range(),
        4..5
    );
    // `\uNNNN` is a code point, so it finds the UTF-8 encoding at 1..3.
    assert_eq!(
        CodePoint
            .find(H)
            .expect("test fixture must compile or produce the expected match")
            .range(),
        1..3
    );
    // A bare non-ASCII literal behaves like the code-point form.
    assert_eq!(
        NonAsciiLit
            .find(H)
            .expect("test fixture must compile or produce the expected match")
            .range(),
        1..3
    );
}

#[test]
fn word_class_and_case_folding_are_ascii_only() {
    // High bytes are not word bytes, so `\w+` stops at them.
    let found: Vec<&[u8]> = Word.find_iter(H).map(|m| m.as_bytes()).collect();
    assert_eq!(found, vec![b"a".as_slice(), b"b", b"c", b"d"]);

    // `(?i)` folds ASCII only.
    assert!(CiAscii.is_match(b"xxABCxx".as_slice()));
    assert!(!CiAscii.is_match("ABÇ".as_bytes()));

    // `\b` uses the ASCII word definition, so a high byte is a boundary.
    assert!(Boundary.is_match(b"\xff cat \xff".as_slice()));
    assert!(!Boundary.is_match(b"scatter".as_slice()));
}

#[test]
fn captures_over_bytes() {
    let c = Kv
        .captures(b"k=v\xffw;rest".as_slice())
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(c.text(1), Some(b"k".as_slice()));
    assert_eq!(c.text(2), Some(b"v\xffw".as_slice()));
}

#[test]
fn case_insensitive_backreference_folds_ascii_only() {
    assert!(Doubled.is_match(b"xAaZ".as_slice()));
    // Two identical high bytes still match (they compare exactly).
    assert!(!Doubled.is_match(b"x\xff\xffz".as_slice()));
}

#[test]
fn replace_and_split_over_byte_buffers() {
    assert_eq!(
        Comma.replace_all(b"a,\xff,b".as_slice(), b"-".as_slice()),
        b"a-\xff-b".as_slice()
    );
    let parts: Vec<&[u8]> = Comma.split(b"a,\xff,b".as_slice()).collect();
    assert_eq!(parts, vec![b"a".as_slice(), b"\xff", b"b"]);

    // `$N` expansion works the same way over bytes.
    assert_eq!(
        Kv.replace_all(b"k=v;".as_slice(), b"$2=$1".as_slice()),
        b"v=k;".as_slice()
    );
}

regex_set!(ByteSet, [r"\xff", r"^a", r"z"], bytes);

#[test]
fn regex_set_over_bytes() {
    assert!(ByteSet.is_match(H));
    let m = ByteSet.matches(H);
    assert!(m.matched(0));
    assert!(m.matched(1));
    assert!(!m.matched(2));
}

#[test]
fn owned_and_borrowed_vec_replacements() {
    // `Vec<u8>` and `&Vec<u8>` have their own `Replacer<[u8]>` impls alongside
    // the `&[u8]` one, so each needs its own call to be exercised.
    let owned: Vec<u8> = b"$2=$1".to_vec();
    assert_eq!(
        Kv.replace_all(b"k=v;".as_slice(), owned.clone()),
        b"v=k;".as_slice()
    );
    assert_eq!(
        Kv.replace_all(b"k=v;".as_slice(), &owned),
        b"v=k;".as_slice()
    );
}

#[test]
fn group_reference_that_is_not_utf8_expands_to_nothing() {
    // Group names come from the pattern and are always UTF-8, so a `${...}` key
    // holding invalid UTF-8 cannot name a group; it expands to nothing rather
    // than panicking.
    let template = b"[${\xff}]".as_slice();
    assert_eq!(
        Kv.replace_all(b"k=v;".as_slice(), template),
        b"[];".as_slice()
    );
}
