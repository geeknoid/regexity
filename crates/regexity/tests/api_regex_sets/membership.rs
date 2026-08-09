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
//! `RegexSet` behaviour, compared against `regex::RegexSet` where the patterns
//! are shared-subset features (so an oracle exists), plus explicit checks of the
//! `SetMatches` API.

use regexity::{RegexSet, regex_set};

regex_set!(Kinds, [r"\d+", r"[a-z]+", r"foo", r"\bbar\b"]);
regex_set!(Straddle, [r"deadbeef", r"foobar", r"abc", r"bcd"]);
regex_set!(Anchored, [r"^\d+$", r"^[a-z]+$"]);

/// Compare `regexity`'s matched-pattern set against `regex::RegexSet`.
fn assert_same(patterns: &[&str], ours: &[usize], haystack: &str) {
    let oracle = regex::RegexSet::new(patterns)
        .expect("test fixture must compile or produce the expected match");
    let theirs: Vec<usize> = oracle.matches(haystack).into_iter().collect();
    assert_eq!(ours, theirs, "set mismatch on {haystack:?}");
}

#[test]
fn matches_agree_with_regex_crate() {
    let pats = [r"\d+", r"[a-z]+", r"foo", r"\bbar\b"];
    for h in ["foo123", "bar baz", "FOO!!!", "abc def", "", "12 foo bar"] {
        let ours: Vec<usize> = Kinds.matches(h).iter().collect();
        assert_same(&pats, &ours, h);
    }
}

#[test]
fn straddling_literals_are_all_found() {
    // "deadbeef" ends with 'f', "foobar" starts with 'f'; "abc"/"bcd" overlap on
    // "bc". A sound presence scan must report every pattern that is present.
    let pats = [r"deadbeef", r"foobar", r"abc", r"bcd"];
    let h = "xdeadbeeffoobarabcdy";
    let ours: Vec<usize> = Straddle.matches(h).iter().collect();
    assert_same(&pats, &ours, h);
}

#[test]
fn anchored_patterns_agree() {
    let pats = [r"^\d+$", r"^[a-z]+$"];
    for h in ["123", "abc", "a1", "", "12\n34"] {
        let ours: Vec<usize> = Anchored.matches(h).iter().collect();
        assert_same(&pats, &ours, h);
    }
}

#[test]
fn set_matches_api() {
    let m = Kinds.matches("foo99");
    assert!(m.matched_any());
    assert!(m.matched(0)); // \d+
    assert!(m.matched(2)); // foo
    assert!(!m.matched(3)); // \bbar\b
    assert_eq!(m.len(), 4);
    assert_eq!(m.iter().collect::<Vec<_>>(), vec![0, 1, 2]);
}

// Patterns with no *leading* literal, so the shared set prefilter contributes no
// needle for them and each component runs on its own -- including its reverse
// inner-literal prefilter, whose interaction with set matching is what these
// pin. The risk is a prefilter that wrongly rules a pattern out, which the
// oracle catches directly.
regex_set!(
    InnerLiteral,
    [
        r"\w+@\w+",           // required "@", no leading literal
        r"[0-9]{3}-[0-9]{4}", // required "-"
        r"(cat|dog)s? food",  // required " food", plus a leading alternation
        r"\d+(foo|bar)\d+",   // required disjunction {foo, bar}
        r"a?bc",              // optional prefix: "bc" is required, "abc" is not
        r"(?i)x\w+yz",        // case-folded required literal
    ]
);

#[test]
fn inner_required_literals_agree_with_regex_crate() {
    let pats = [
        r"\w+@\w+",
        r"[0-9]{3}-[0-9]{4}",
        r"(cat|dog)s? food",
        r"\d+(foo|bar)\d+",
        r"a?bc",
        r"(?i)x\w+yz",
    ];
    for h in [
        "",
        "no literals here",
        "user@host",
        "555-1234",
        "cats food",
        "dog food",
        "1foo2",
        "9bar9",
        "bc",
        "abc",
        "xWWWyz",
        "XwwwYZ",
        // A haystack hitting several at once, and one that hits the needles but
        // must still fail verification (`@` present, but no word char before it).
        "user@host 555-1234 cats food 1bar2 abc XyyYZ",
        "@ - foo bc",
    ] {
        let ours: Vec<usize> = InnerLiteral.matches(h).iter().collect();
        assert_same(&pats, &ours, h);
        assert_eq!(
            InnerLiteral.is_match(h),
            !ours.is_empty(),
            "is_match disagrees with matches on {h:?}"
        );
    }
}

// Four literal-free components at least `MIN_PACKED_WIDTH` positions wide, so
// the macro packs them into one Shift-And word, plus one that cannot be packed:
// `\d+` is unbounded. `\s{7}` is Unicode-aware, so packing it switches the whole
// pass to character stepping and the other three ride along on that path. The
// packed and unpacked components must agree with the oracle together.
regex_set!(
    Packed,
    [
        r"[0-9A-Fa-f]{8}",
        r"[aeiou][b-df-hj-np-tv-z][aeiou][b-df-hj-np-tv-z][aeiou][b-df-hj-np-tv-z]",
        r"[A-Z]{7}",
        r"\d+",
        r"\s{7}",
    ]
);

#[test]
fn packed_components_agree_with_regex_crate() {
    let pats = [
        r"[0-9A-Fa-f]{8}",
        r"[aeiou][b-df-hj-np-tv-z][aeiou][b-df-hj-np-tv-z][aeiou][b-df-hj-np-tv-z]",
        r"[A-Z]{7}",
        r"\d+",
        r"\s{7}",
    ];
    for h in [
        "",
        "deadbeef",
        "deadbee",
        "xxdeadbeefxx",
        "banana",
        "bananax",
        "SHOUTED",
        "SHOUTE",
        // Every packed component at once, and the two unpackable ones as well.
        "cafebabe banana SHOUTED 42       x",
        // Only unpackable components.
        "42       x",
        // A packed match ending at the very last byte.
        "zz cafebabe",
        // Non-ASCII: must not be mistaken for a class member, and must not let a
        // match be reported straddling the multi-byte sequence.
        "dead\u{e9}beef",
        "ban\u{e9}ana",
        "b\u{2028}anana",
    ] {
        let ours: Vec<usize> = Packed.matches(h).iter().collect();
        assert_same(&pats, &ours, h);
        assert_eq!(
            Packed.is_match(h),
            !ours.is_empty(),
            "is_match disagrees with matches on {h:?}"
        );
    }
}

// Every packed component here reaches past ASCII -- Unicode `\d` and `\s`, and a
// negated class -- so the pass is character-stepped throughout and the generated
// wide test carries the whole non-ASCII answer. Byte stepping would get all
// three wrong.
regex_set!(Wide, [r"\d{6}", r"\s{6}", r"[^a-z ]{6}", r"[A-Z]{6}"]);

#[test]
fn character_stepped_components_agree_with_regex_crate() {
    let pats = [r"\d{6}", r"\s{6}", r"[^a-z ]{6}", r"[A-Z]{6}"];
    for h in [
        "",
        "123456",
        "12345",
        // Arabic-Indic digits: `\d` members that a byte-stepped pass cannot see.
        "\u{664}\u{665}\u{666}\u{667}\u{668}\u{669}",
        // Mixed ASCII and non-ASCII digits across the same six positions.
        "12\u{664}\u{665}67",
        // Five is not six, in either script.
        "\u{664}\u{665}\u{666}\u{667}\u{668}",
        // `U+00A0` and `U+2028` are Unicode whitespace but not ASCII whitespace.
        "\u{a0}\u{a0}\u{2028}\u{a0}\u{a0}\u{a0}",
        "  \u{a0}   ",
        // A negated class matches every non-ASCII character, six in a row here.
        "\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}",
        // ... and must not match when a member of the excluded set intrudes.
        "\u{e9}\u{e9}\u{e9}a\u{e9}\u{e9}\u{e9}",
        "SHOUTED",
        "SHOUTE",
        // Everything at once.
        "ABCDEF \u{664}\u{665}\u{666}\u{667}\u{668}\u{669} \u{a0}\u{a0}\u{a0}\u{a0}\u{a0}\u{a0}",
        // A match ending at the very last character, which is multi-byte.
        "zzz\u{664}\u{665}\u{666}\u{667}\u{668}\u{669}",
    ] {
        let ours: Vec<usize> = Wide.matches(h).iter().collect();
        assert_same(&pats, &ours, h);
        assert_eq!(
            Wide.is_match(h),
            !ours.is_empty(),
            "is_match disagrees with matches on {h:?}"
        );
    }
}

// ---- A set that outgrows the presence word ------------------------------
//
// `emit/set.rs` has two spellings of the prefilter's presence bits: a set of at
// most 128 components carries them in a bare `u128` and tests one with a shift,
// and a larger one pays for a heap bitset and tests one with an index. Both
// spellings are valid Rust, so picking the wrong one is a *miscompile* rather
// than an error -- and until this test arrived nothing in the suite compiled a
// set large enough to reach the second.
//
// 128 and 129 patterns, identical but for the last one, so the two spellings
// are asserted to agree over the same haystacks.

regex_set!(
    PresenceWord,
    [
        r"zaa", r"zab", r"zac", r"zad", r"zae", r"zaf", r"zag", r"zah", r"zai", r"zaj", r"zak",
        r"zal", r"zam", r"zan", r"zao", r"zap", r"zaq", r"zar", r"zas", r"zat", r"zau", r"zav",
        r"zaw", r"zax", r"zay", r"zaz", r"zba", r"zbb", r"zbc", r"zbd", r"zbe", r"zbf", r"zbg",
        r"zbh", r"zbi", r"zbj", r"zbk", r"zbl", r"zbm", r"zbn", r"zbo", r"zbp", r"zbq", r"zbr",
        r"zbs", r"zbt", r"zbu", r"zbv", r"zbw", r"zbx", r"zby", r"zbz", r"zca", r"zcb", r"zcc",
        r"zcd", r"zce", r"zcf", r"zcg", r"zch", r"zci", r"zcj", r"zck", r"zcl", r"zcm", r"zcn",
        r"zco", r"zcp", r"zcq", r"zcr", r"zcs", r"zct", r"zcu", r"zcv", r"zcw", r"zcx", r"zcy",
        r"zcz", r"zda", r"zdb", r"zdc", r"zdd", r"zde", r"zdf", r"zdg", r"zdh", r"zdi", r"zdj",
        r"zdk", r"zdl", r"zdm", r"zdn", r"zdo", r"zdp", r"zdq", r"zdr", r"zds", r"zdt", r"zdu",
        r"zdv", r"zdw", r"zdx", r"zdy", r"zdz", r"zea", r"zeb", r"zec", r"zed", r"zee", r"zef",
        r"zeg", r"zeh", r"zei", r"zej", r"zek", r"zel", r"zem", r"zen", r"zeo", r"zep", r"zeq",
        r"zer", r"zes", r"zet", r"zeu", r"zev", r"zew", r"zex"
    ]
);
regex_set!(
    PresenceBitset,
    [
        r"zaa", r"zab", r"zac", r"zad", r"zae", r"zaf", r"zag", r"zah", r"zai", r"zaj", r"zak",
        r"zal", r"zam", r"zan", r"zao", r"zap", r"zaq", r"zar", r"zas", r"zat", r"zau", r"zav",
        r"zaw", r"zax", r"zay", r"zaz", r"zba", r"zbb", r"zbc", r"zbd", r"zbe", r"zbf", r"zbg",
        r"zbh", r"zbi", r"zbj", r"zbk", r"zbl", r"zbm", r"zbn", r"zbo", r"zbp", r"zbq", r"zbr",
        r"zbs", r"zbt", r"zbu", r"zbv", r"zbw", r"zbx", r"zby", r"zbz", r"zca", r"zcb", r"zcc",
        r"zcd", r"zce", r"zcf", r"zcg", r"zch", r"zci", r"zcj", r"zck", r"zcl", r"zcm", r"zcn",
        r"zco", r"zcp", r"zcq", r"zcr", r"zcs", r"zct", r"zcu", r"zcv", r"zcw", r"zcx", r"zcy",
        r"zcz", r"zda", r"zdb", r"zdc", r"zdd", r"zde", r"zdf", r"zdg", r"zdh", r"zdi", r"zdj",
        r"zdk", r"zdl", r"zdm", r"zdn", r"zdo", r"zdp", r"zdq", r"zdr", r"zds", r"zdt", r"zdu",
        r"zdv", r"zdw", r"zdx", r"zdy", r"zdz", r"zea", r"zeb", r"zec", r"zed", r"zee", r"zef",
        r"zeg", r"zeh", r"zei", r"zej", r"zek", r"zel", r"zem", r"zen", r"zeo", r"zep", r"zeq",
        r"zer", r"zes", r"zet", r"zeu", r"zev", r"zew", r"zex", r"zey"
    ]
);

#[test]
fn a_set_past_the_presence_word_agrees_with_one_that_fits() {
    // The same names the two `regex_set!`s above list, in the same order:
    // `z` then two letters, `zaa` through `zey`.
    let owned: Vec<String> = ('a'..='e')
        .flat_map(|b| ('a'..='z').map(move |c| format!("z{b}{c}")))
        .take(129)
        .collect();
    let all: Vec<&str> = owned.iter().map(String::as_str).collect();
    assert_eq!(PresenceWord.len(), 128);
    assert_eq!(PresenceBitset.len(), 129);

    // Every component of the larger set, one at a time, plus the one haystack
    // that only the 129th pattern matches.
    for (i, w) in all.iter().enumerate() {
        let hay = format!("--{w}--");
        let got: Vec<usize> = PresenceBitset.matches(&hay).into_iter().collect();
        assert_eq!(got, vec![i], "bitset spelling missed {w}");
        assert_same(&all, &got, &hay);

        // The smaller set is the same patterns minus the last, so it must agree
        // on everything except that one.
        let small: Vec<usize> = PresenceWord.matches(&hay).into_iter().collect();
        if i < 128 {
            assert_eq!(small, vec![i], "word spelling missed {w}");
        } else {
            assert!(small.is_empty(), "word spelling has no pattern for {w}");
        }
    }

    // Several at once, so the bitset is indexed more than once per haystack.
    let hay = format!("{} {} {}", all[0], all[64], all[128]);
    let got: Vec<usize> = PresenceBitset.matches(&hay).into_iter().collect();
    assert_eq!(got, vec![0, 64, 128]);
    assert_same(&all, &got, &hay);

    // A haystack no component matches, which is the path the presence bits
    // exist to make cheap.
    assert!(
        PresenceBitset
            .matches("nothing here at all")
            .into_iter()
            .next()
            .is_none()
    );
    assert!(!PresenceBitset.is_match("nothing here at all"));
}
