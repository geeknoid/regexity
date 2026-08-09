#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    clippy::unreadable_literal,
    clippy::field_reassign_with_default,
    clippy::needless_collect,
    clippy::too_long_first_doc_paragraph,
    clippy::missing_panics_doc,
    reason = "test/bench/example code"
)]
//! Coverage-focused runtime tests: exercise public API paths not hit by the
//! functional suites — right-to-left search iteration, no-match replace returns,
//! `is_empty`/`Debug` paths, template expansion edge cases, inline vs heap
//! capture storage, and every macro flag (which drives the macro's flag-apply
//! branches).

use regexity::{Regex, RegexSet, regex, regex_set};

// One matcher per flag, so the proc-macro's flag-application arms are all hit.
regex!(FlagCi, r"abc", case_insensitive);
regex!(FlagMl, r"^a", multi_line);
regex!(FlagDot, r"a.b", dot_matches_new_line);
regex!(FlagX, r"a b c", ignore_whitespace);
regex!(FlagSwap, r"a+", swap_greed);
regex!(FlagCrlf, r"^a", crlf);
regex!(FlagEcma, r"\w+", ecma_script);
regex!(FlagOctal, r"\101", octal);
regex!(FlagMulti, r"\w+", case_insensitive, multi_line);

// Right-to-left matchers.
regex!(RtlDigits, r"\d+", right_to_left, dialect = DotNet);
regex!(RtlPair, r"(\d)(\d)", right_to_left, dialect = DotNet);
regex!(RtlEmpty, r"\d*", right_to_left, dialect = DotNet);

// Capture-storage variants: few groups (inline) vs many (heap).
regex!(FewGroups, r"(\w)(\w)");
regex!(ManyGroups, r"(\d)(\d)(\d)(\d)(\d)(\d)(\d)(\d)(\d)(\d)");
regex!(Word, r"\w+");
regex!(NoMatch, r"zzz");
regex!(NamedKv, r"(?<k>\w+)=(?<v>\w+)");

#[test]
fn all_flags_compile_and_run() {
    assert!(FlagCi.is_match("ABC"));
    assert!(FlagMl.find_iter("x\nay").count() >= 1);
    assert!(FlagDot.is_match("a\nb"));
    assert!(FlagX.is_match("abc"));
    assert_eq!(FlagSwap.find("aaa").map(|m| m.as_str()), Some("a")); // swap_greed: + is lazy
    assert!(FlagCrlf.is_match("a"));
    assert!(FlagEcma.is_match("word"));
    assert!(FlagOctal.is_match("A")); // \101 == 'A'
    assert!(FlagMulti.is_match("WORD"));
}

#[test]
fn right_to_left_iteration_and_captures() {
    // find / find_at
    assert_eq!(RtlDigits.find("a12b34").map(|m| m.as_str()), Some("34"));
    // find_iter over an RTL matcher (covers the RTL branch of find_all). Matches
    // are returned in left-to-right text order regardless of search direction.
    let spans: Vec<&str> = RtlDigits
        .find_iter("a12 b34 c5")
        .map(|m| m.as_str())
        .collect();
    assert_eq!(spans, vec!["12", "34", "5"]);
    // captures + captures_iter (covers RTL captures_all).
    let c = RtlPair.captures("z89").unwrap();
    assert_eq!(
        (c[1].to_string(), c[2].to_string()),
        ("8".into(), "9".into())
    );
    let pairs: Vec<String> = RtlPair
        .captures_iter("12 34")
        .map(|c| c[0].to_string())
        .collect();
    assert_eq!(pairs, vec!["12", "34"]);
    // count over RTL.
    assert_eq!(RtlDigits.find_iter("1 2 3").count(), 3);
    assert!(RtlDigits.is_match("x9"));
    assert!(!RtlDigits.is_match("abc"));
}

// RTL matchers that can match empty, to exercise the empty-match stepping and the
// position-0 termination in `find_all`/`captures_all`.
regex!(RtlOptDigit, r"(\d)?", right_to_left, dialect = DotNet);

#[test]
fn right_to_left_empty_matches() {
    // `\d*` can match empty; RTL empty-match stepping must still terminate.
    let n = RtlEmpty.find_iter("a1b").count();
    assert!(n >= 1);
    // An all-empty haystack: RTL stepping walks left to position 0 and stops.
    assert!(RtlEmpty.find_iter("ab").count() >= 1);
    assert!(RtlEmpty.find_iter("").count() >= 1);
    assert!(RtlEmpty.find_iter("a").count() >= 1);
    assert!(RtlOptDigit.captures_iter("").count() >= 1);
    assert!(RtlOptDigit.captures_iter("a").count() >= 1);
    // captures over an empty-capable RTL matcher (covers captures_all RTL empties).
    let caps: Vec<_> = RtlOptDigit.captures_iter("a1b").collect();
    assert!(!caps.is_empty());
    assert!(RtlOptDigit.captures_iter("xy").count() >= 1);
    // replace over RTL.
    assert_eq!(RtlDigits.replace_all("a1b2", "#"), "a#b#");
}

#[test]
fn right_to_left_empty_after_nonempty_is_deduplicated() {
    // `\d*` RTL over "12" matches "12" (0..2) then an empty match at start 0;
    // the empty match coinciding with the previous start is deduplicated.
    assert_eq!(RtlEmpty.find_iter("12").count(), 1);
    // Same dedup logic in `captures_all`: "2","1" then a deduplicated empty at 0.
    assert_eq!(RtlOptDigit.captures_iter("12").count(), 2);
    // `captures_all` dedup with a non-zero start: `\d*` RTL over "a12" matches
    // "12" (1..3), skips a coincident empty at start 1, then an empty at 0.
    assert_eq!(RtlEmpty.captures_iter("a12").count(), 2);
    // Exact counts for fully-empty / mixed haystacks.
    assert_eq!(RtlEmpty.find_iter("ab").count(), 3);
    assert_eq!(RtlEmpty.find_iter("a1b").count(), 3);
}

#[test]
fn replace_with_no_match_borrows() {
    // No match => the original is returned borrowed (no allocation path).
    assert_eq!(Word.replace("...", "X"), "...");
    assert_eq!(Word.replace_all("...", "X"), "...");
    assert_eq!(Word.replacen("...", 3, "X"), "...");
    assert_eq!(NoMatch.replace("hello world", "X"), "hello world");
}

#[test]
fn capture_storage_inline_and_heap() {
    // Few groups -> inline storage.
    let c = FewGroups.captures("ab").unwrap();
    assert_eq!(c.len(), 3);
    assert_eq!(c.get(1).unwrap().as_str(), "a");
    assert!(c.get(9).is_none());
    // Many groups -> heap storage.
    let c = ManyGroups.captures("0123456789").unwrap();
    assert_eq!(c.len(), 11);
    assert_eq!(c.get(10).unwrap().as_str(), "9");
}

#[test]
fn debug_formatting() {
    let m = Word.find("hello").unwrap();
    assert!(!format!("{m:?}").is_empty());
    let c = NamedKv.captures("a=1").unwrap();
    assert!(!format!("{c:?}").is_empty());
    let locs = NamedKv.capture_locations();
    assert!(!format!("{locs:?}").is_empty());
}

#[test]
fn expand_template_edge_cases() {
    let c = NamedKv.captures("key=val").unwrap();
    let mut s = String::new();
    c.expand("${k}=${v}", &mut s);
    assert_eq!(s, "key=val");
    // `$$` is a literal dollar; unknown names expand to empty.
    let mut s2 = String::new();
    c.expand("$$ ${missing} $0", &mut s2);
    assert!(s2.starts_with('$'));
}

#[test]
fn split_edge_cases() {
    regex!(Sep, r"\s*,\s*");
    // Leading and trailing separators yield empty fields.
    let parts: Vec<&str> = Sep.split(",a,,b,").collect();
    assert_eq!(parts, vec!["", "a", "", "b", ""]);
    // splitn limit.
    let two: Vec<&str> = Sep.splitn("a,b,c", 2).collect();
    assert_eq!(two, vec!["a", "b,c"]);
    // splitn with limit 1 returns the whole string.
    let one: Vec<&str> = Sep.splitn("a,b,c", 1).collect();
    assert_eq!(one, vec!["a,b,c"]);
    // No separator => single field.
    assert_eq!(Sep.split("abc").collect::<Vec<_>>(), vec!["abc"]);
}

#[test]
fn capture_locations_is_empty_and_get() {
    let mut locs = NamedKv.capture_locations();
    assert!(NamedKv.captures_read(&mut locs, "a=1").is_some());
    assert_eq!(locs.len(), 3);
    assert!(!locs.is_empty());
    assert_eq!(locs.get(0), Some((0, 3)));
    assert!(locs.get(99).is_none());
}

#[test]
fn set_matches_is_empty_and_iter() {
    regex_set!(S, [r"\d+", r"[a-z]+"]);
    let m = S.matches("abc123");
    assert!(!m.is_empty());
    assert!(m.matched_any());
    assert_eq!(m.len(), 2);
    let none = S.matches("...");
    assert!(!none.matched_any());
    assert_eq!(none.iter().count(), 0);
}

regex_set!(
    ManyCiLits,
    [
        r"alpha", r"bravo", r"charlie", r"delta", r"echo", r"foxtrot", r"golf", r"hotel", r"india"
    ],
    case_insensitive
);
regex!(TwoStops, r"[ab]");
regex!(ThreeStops, r"[abc]");

#[test]
fn prefilter_variants() {
    // >8 case-insensitive literals -> non-Teddy CI fallback automaton.
    assert!(ManyCiLits.is_match("see GOLF here"));
    assert!(!ManyCiLits.is_match("nothing"));
    // 2- and 3-byte stop sets -> memchr2 / memchr3.
    assert_eq!(TwoStops.find_iter("xxbxx").count(), 1);
    assert_eq!(ThreeStops.find_iter("xxcxx").count(), 1);
}

#[test]
fn iterator_full_exhaustion() {
    // Drive find_iter and captures_iter to completion (covers the `done` paths).
    let v: Vec<_> = Word.find_iter("a bb ccc").collect();
    assert_eq!(v.len(), 3);
    let cv: Vec<_> = NamedKv.captures_iter("a=1 b=2").collect();
    assert_eq!(cv.len(), 2);
    // Empty haystack.
    assert_eq!(Word.find_iter("").count(), 0);
}

// Runtime Unicode general-category matching evaluates the category of each input
// character. Scanning a string holding one character from (almost) every general
// category exercises the full category lookup.
regex!(AnyUpper, r"\p{Lu}");
regex!(AnyLetterGroup, r"\p{Letter}");
regex!(AnyLetterShort, r"\pL");
regex!(BasicLatinBlock, r"\p{IsGreek}");

#[test]
fn extra_api_paths() {
    // &String replacer.
    let rep = String::from("X");
    assert_eq!(Word.replace_all("a b", &rep), "X X");
    // Captures::is_empty is never true for a real match, but exercise it.
    let c = NamedKv.captures("a=1").unwrap();
    assert!(!c.is_empty());
    // Braced numeric template ${0} = whole match.
    let mut s = String::new();
    c.expand("[${0}]", &mut s);
    assert_eq!(s, "[a=1]");
    // Braced numeric group ${1}.
    let mut s2 = String::new();
    c.expand("${1}", &mut s2);
    assert_eq!(s2, "a");
    // replacen with limit 0 returns the input borrowed.
    assert_eq!(Word.replacen("a b c", 0, "X"), "a b c");
}

#[test]
fn exhaustive_count_drivers_preserve_model_semantics() {
    assert_eq!(Word.count_span_bytes("one two"), 6);
    assert_eq!(RtlDigits.count_span_bytes("1 22 333"), 6);
}

#[test]
#[should_panic(expected = "extract")]
fn extract_wrong_arity_panics() {
    let c = NamedKv.captures("a=1").unwrap();
    let _ = c.extract::<5>(); // only 2 explicit groups
}

#[test]
fn unicode_general_categories() {
    // One non-ASCII character from many general categories (ASCII chars hit a
    // separate fast path; surrogates can't appear in a `&str`).
    let diverse = concat!(
        "\u{00C0}", // Lu  À
        "\u{00E0}", // Ll  à
        "\u{01C5}", // Lt  ǅ
        "\u{02B0}", // Lm  ʰ
        "\u{4F60}", // Lo  你
        "\u{0300}", // Mn  combining grave
        "\u{0903}", // Mc  Devanagari visarga
        "\u{0488}", // Me  combining cyrillic
        "\u{0660}", // Nd  Arabic-indic zero
        "\u{2164}", // Nl  Roman numeral five
        "\u{00BD}", // No  ½
        "\u{203F}", // Pc  undertie
        "\u{2013}", // Pd  en dash
        "\u{300C}", // Ps  left corner bracket
        "\u{300D}", // Pe  right corner bracket
        "\u{00AB}", // Pi  «
        "\u{00BB}", // Pf  »
        "\u{00A1}", // Po  ¡
        "\u{00D7}", // Sm  ×
        "\u{00A3}", // Sc  £
        "\u{02C6}", // Sk  modifier circumflex
        "\u{00A9}", // So  ©
        "\u{2003}", // Zs  em space
        "\u{2028}", // Zl  line separator
        "\u{2029}", // Zp  paragraph separator
        "\u{0085}", // Cc  next line
        "\u{00AD}", // Cf  soft hyphen
        "\u{E000}", // Co  private use
        "\u{0378}", // Cn  unassigned
    );
    // Each matcher scans every character, computing its category.
    assert_eq!(AnyUpper.find_iter(diverse).count(), 1); // only À is Lu
    assert!(AnyLetterGroup.find_iter(diverse).count() >= 5);
    assert!(AnyLetterShort.find_iter(diverse).count() >= 5);
    // Block matcher (the `Is…` prefix path).
    assert!(BasicLatinBlock.find_iter("abcαβγ").count() >= 1);
}

// --- lib.rs runtime internals: forward iteration, template expansion, capture
// storage, set emptiness, and the owned-`String` replacer. ---

regex!(DigitsStar, r"\d*");
regex!(
    TenGroups,
    r"(?<first>\d)(\d)(\d)(\d)(\d)(\d)(\d)(\d)(\d)(\d)"
);
regex!(OptThenB, r"(a)?(b)");
regex_set!(EmptySet, []);
regex_set!(TwoPat, [r"\d+", r"[a-z]+"]);

#[test]
fn forward_iter_empty_match_stepping_exact_spans() {
    // `\d*` over "a12b": empty at 0, "12" at 1..3, empty at 4.
    let spans: Vec<(usize, usize)> = DigitsStar
        .find_iter("a12b")
        .map(|m| (m.start(), m.end()))
        .collect();
    assert_eq!(spans, vec![(0, 0), (1, 3), (4, 4)]);
    // With a 2-byte 'é' on both ends: empty at 0, "1" at 2..3, empty at 5,
    // exercising the multi-byte advance.
    let spans2: Vec<(usize, usize)> = DigitsStar
        .find_iter("é1é")
        .map(|m| (m.start(), m.end()))
        .collect();
    assert_eq!(spans2, vec![(0, 0), (2, 3), (5, 5)]);
    // `count` drives `helpers::count_matches`, whose empty-match dedup skips the
    // empty match coinciding with the previous match's end (the `(3,3)` between
    // "12" and the trailing empty).
    assert_eq!(DigitsStar.count("a12b"), 3);
    assert_eq!(DigitsStar.count("ab"), 3);
    // Empty matches over multi-byte chars (each α is 2 bytes): empties at
    // 0,2,4,6, exercising the multi-byte advance between empty matches.
    assert_eq!(DigitsStar.find_iter("ααα").count(), 4);
    // `count` (via `helpers::count_matches`) must use the same multi-byte advance
    // between consecutive empty matches: 4 empties over "ααα" (offsets 0,2,4,6).
    // Pins the `e + decode_char(..).len` cursor step in the empty-match branch.
    assert_eq!(DigitsStar.count("ααα"), 4);
}

#[test]
fn is_match_at_respects_start() {
    assert!(Word.is_match_at("  ab", 0));
    // Starting at the end (or past the only match) yields no match.
    assert!(!Word.is_match_at("ab", 2));
    assert!(!NoMatch.is_match_at("ab", 0));
}

#[test]
fn expand_template_numeric_named_and_literals() {
    let c = TenGroups.captures("0123456789").unwrap();
    // Single- and multi-digit `$N`.
    let mut s = String::new();
    c.expand("$1", &mut s);
    assert_eq!(s, "0");
    s.clear();
    c.expand("$10", &mut s);
    assert_eq!(s, "9");
    // `${name}` and `$0`/`${0}` whole match.
    s.clear();
    c.expand("${first}-$0", &mut s);
    assert_eq!(s, "0-0123456789");
    // A `$` before a word character starts a *name*, so `$z` is the unknown
    // group `z` and expands to nothing (this is what the `regex` crate does).
    s.clear();
    c.expand("a$z", &mut s);
    assert_eq!(s, "a");
    // A `$` before a non-word character has no name after it, so it stays literal.
    s.clear();
    c.expand("a$-b", &mut s);
    assert_eq!(s, "a$-b");
    // A trailing `$` (no following char) is emitted literally.
    s.clear();
    c.expand("x$", &mut s);
    assert_eq!(s, "x$");
    // An unbraced name is the longest run of word characters, so `$1x` is the
    // unknown name `1x` rather than group 1 followed by `x`.
    s.clear();
    c.expand("$1x", &mut s);
    assert_eq!(s, "");
    s.clear();
    c.expand("${1}x", &mut s);
    assert_eq!(s, "0x");
    // A bare `$name` resolves just like `${name}`.
    s.clear();
    c.expand("$first", &mut s);
    assert_eq!(s, "0");
    // `$$` is a single literal `$`.
    s.clear();
    c.expand("$$1", &mut s);
    assert_eq!(s, "$1");
    // Unknown `${name}` expands to empty.
    s.clear();
    c.expand("[${nope}]", &mut s);
    assert_eq!(s, "[]");
}

#[test]
fn capture_storage_exact_spans_inline_and_heap() {
    // Inline storage (few groups): exact spans, a non-participating group, and an
    // out-of-range index.
    let c = OptThenB.captures("b").unwrap();
    assert_eq!(c.get(0).map(|m| m.range()), Some(0..1));
    assert!(c.get(1).is_none()); // (a)? did not participate
    assert_eq!(c.get(2).map(|m| m.range()), Some(0..1));
    assert!(c.get(5).is_none());
    // Heap storage (>9 groups): exact span of a late group.
    let c = TenGroups.captures("0123456789").unwrap();
    assert_eq!(c.get(1).map(|m| m.range()), Some(0..1));
    assert_eq!(c.get(10).map(|m| m.range()), Some(9..10));
    assert!(c.get(11).is_none());
}

#[test]
fn regex_set_is_empty_and_set_matches_is_empty() {
    assert!(EmptySet.is_empty());
    assert!(!TwoPat.is_empty());
    // SetMatches::is_empty reflects the pattern count, not whether any matched.
    assert!(EmptySet.matches("anything").is_empty());
    assert!(!TwoPat.matches("...").is_empty());
    assert!(!TwoPat.matches("a1").is_empty());
}

#[test]
fn owned_string_replacer() {
    // Passing an owned `String` (not `&str`/`&String`) exercises
    // `impl Replacer for String`.
    assert_eq!(Word.replace_all("a b", String::from("X")), "X X");
    assert_eq!(Word.replace("a b", String::from("Y")), "Y b");
}

regex!(SevenGroups, r"(a)(b)(c)(d)(e)(f)(g)");

#[test]
fn match_len_and_is_empty() {
    // Non-empty match not anchored at 0: len = end - start.
    let m = Word.find(" ab").unwrap();
    assert_eq!(m.start(), 1);
    assert_eq!(m.end(), 3);
    assert_eq!(m.len(), 2);
    assert!(!m.is_empty());
    // Empty match: `\d*` over "xyz" matches empty at 0.
    let e = DigitsStar.find("xyz").unwrap();
    assert_eq!(e.len(), 0);
    assert!(e.is_empty());
}

#[test]
fn sub_capture_matches_iter_and_size_hint() {
    // `Captures::iter` yields every group slot (None for non-participating),
    // with an exact size_hint.
    let c = OptThenB.captures("b").unwrap(); // (a)? did not participate
    let mut it = c.iter();
    assert_eq!(it.size_hint(), (3, Some(3)));
    let first = it.next().unwrap();
    assert_eq!(first.map(|m| m.as_str()), Some("b")); // group 0
    assert_eq!(it.size_hint(), (2, Some(2)));
    assert_eq!(it.next().unwrap(), None); // group 1, absent
    assert_eq!(it.next().unwrap().map(|m| m.as_str()), Some("b")); // group 2
    assert!(it.next().is_none());
    assert_eq!(it.size_hint(), (0, Some(0)));
    // Full collect length matches group count.
    assert_eq!(c.iter().count(), 3);
}

#[test]
fn capture_locations_fresh_is_empty() {
    // A freshly allocated buffer (before any read) has no slots.
    let locs = NamedKv.capture_locations();
    assert!(locs.is_empty());
    assert_eq!(locs.len(), 0);
    // After a successful read it is non-empty (group 0 is always present).
    let mut locs = NamedKv.capture_locations();
    assert!(NamedKv.captures_read(&mut locs, "k=v").is_some());
    assert!(!locs.is_empty());
}

#[test]
fn captures_get_at_inline_boundary() {
    // 7 explicit groups + group 0 = 8 slots (the inline capacity); `get` at the
    // slot count must be `None`.
    let c = SevenGroups.captures("abcdefg").unwrap();
    assert_eq!(c.len(), 8);
    assert_eq!(c.get(7).map(|m| m.as_str()), Some("g"));
    assert!(c.get(8).is_none());
}

// Derived-trait and iterator-adaptor paths that the functional suites reach only
// through their blanket implementations.

#[test]
fn match_clone_and_eq_compare_span_and_contents() {
    let a = FewGroups.find("ab").unwrap();
    #[expect(clippy::clone_on_copy, reason = "exercising the explicit Clone impl")]
    let b = a.clone();
    assert_eq!(a, b);
    // Equal spans over separately-allocated but equal haystacks are equal:
    // the impl compares haystack *contents*, not addresses.
    let owned = String::from("ab");
    let c = FewGroups.find(owned.as_str()).unwrap();
    assert_eq!(a, c);
    // Differing contents at the same span are not equal.
    assert_ne!(a, FewGroups.find("cd").unwrap());
    // Differing spans are not equal.
    let longer = FewGroups.find("xxab").unwrap();
    assert_ne!(a, longer);
}

#[test]
fn captures_and_sub_capture_matches_are_cloneable() {
    let caps = ManyGroups.captures("0123456789").unwrap();
    let cloned = caps.clone();
    assert_eq!(cloned.len(), caps.len());
    assert_eq!(cloned.overall().as_str(), caps.overall().as_str());
    // The heap-backed group storage clones independently of the original.
    assert_eq!(cloned.get(5).map(|m| m.as_str()), Some("4"));

    let it = caps.iter();
    let cloned_it = it.clone();
    assert_eq!(cloned_it.count(), caps.iter().count());
}

#[test]
fn capture_names_nth_and_last() {
    // `nth` and `last` are overridden to delegate to the underlying slice
    // iterator rather than stepping one element at a time.
    let mut names = NamedKv.capture_names();
    let total = NamedKv.capture_names().count();
    assert!(total >= 3);
    assert_eq!(names.nth(1), Some(Some("k")));
    // `nth` consumed through index 1, so the next item is index 2.
    assert_eq!(names.next(), Some(Some("v")));

    let last = NamedKv.capture_names().last();
    assert_eq!(last, Some(Some("v")));
    // `last` on an already-exhausted iterator yields `None`.
    let mut drained = NamedKv.capture_names();
    for _ in 0..total {
        let _ = drained.next();
    }
    assert_eq!(drained.last(), None);
}

#[test]
fn captures_read_starts_from_the_end_for_rtl_matchers() {
    // `captures_read` picks its start position from `RIGHT_TO_LEFT`; for an RTL
    // matcher that is `haystack.len()`, not 0.
    let mut locs = RtlPair.capture_locations();
    let m = RtlPair.captures_read(&mut locs, "12 34").unwrap();
    assert_eq!((m.start(), m.end()), (3, 5));
    assert_eq!(locs.get(1), Some((3, 4)));
    assert_eq!(locs.get(2), Some((4, 5)));
}

// `Regex::count` keeps a hand-written loop instead of running the shared
// enumeration core, for the measured reason recorded on `count_matches`. These
// matchers cover the three places the two copies could disagree about which
// matches exist: empty matches (suppression at the previous match end), anchors
// (which read position, not just bytes), and multi-byte characters (where an
// empty match must step a whole character).
regex!(CountEmpty, r"x{0,2}");
regex!(CountEmptyAlt, r"a*");
regex!(CountAnchored, r"(?m)^\w+");
regex!(CountEndAnchored, r"(?m)\w+$");
regex!(CountUtf8, r"\p{L}*");
regex!(CountPlain, r"[^a]+");
regex!(CountWord, r"\b\w+\b");

#[test]
fn count_agrees_with_the_shared_cursor() {
    // `find_iter` runs `cursor::step`; `count` runs its own loop. Any drift
    // between the two rules shows up here as a differing number of matches.
    macro_rules! agree {
        ($re:expr, $hay:expr) => {{
            let hay: &str = $hay;
            assert_eq!(
                $re.count(hay),
                $re.find_iter(hay).count(),
                "`{}` over {hay:?}: count and find_iter disagree",
                $re.as_str(),
            );
        }};
    }

    for hay in [
        "",
        "x",
        "xx",
        "xxx",
        "axa",
        "a",
        "aaa",
        "abc",
        "a\nbb\nccc",
        "\n",
        "\n\n",
        "one two three",
        "héllo wörld",
        "日本語 テスト",
        "é",
        "ééé",
        "a é b",
        "  spaced  out  ",
    ] {
        agree!(CountEmpty, hay);
        agree!(CountEmptyAlt, hay);
        agree!(CountAnchored, hay);
        agree!(CountEndAnchored, hay);
        agree!(CountUtf8, hay);
        agree!(CountPlain, hay);
        agree!(CountWord, hay);
    }
}

#[test]
fn the_count_agreement_test_is_not_vacuous() {
    // If every case counted zero, the test above would pass no matter what the
    // two loops did. These are the answers it is actually comparing.
    assert_eq!(CountEmpty.count("xxx"), 2);
    assert_eq!(CountEmptyAlt.count("axa"), 2);
    assert_eq!(CountUtf8.count("ééé"), 1);
    assert_eq!(CountWord.count("one two three"), 3);
}
