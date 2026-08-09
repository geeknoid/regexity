//! Independent bounded-field Count contracts; Rust-only patterns use regex as oracle.

#![allow(missing_docs, reason = "integration test fixtures")]

use std::thread;

use std::ops::Range;

use regexity::{Regex, regex};
use std::iter;

type Groups = Vec<Option<Range<usize>>>;

fn groups(captures: &regexity::Captures<'_, str>) -> Groups {
    (0..captures.len())
        .map(|index| captures.get(index).map(|matched| matched.range()))
        .collect()
}

fn oracle_groups(captures: &regex::Captures<'_>) -> Groups {
    captures
        .iter()
        .map(|matched| matched.map(|m| m.range()))
        .collect()
}

fn check<R: Regex>(matcher: &R, text: &str) {
    let oracle = regex::Regex::new(matcher.as_str()).expect("shared Rust syntax");
    check_oracle(matcher, &oracle, text);
}

#[expect(
    clippy::too_many_lines,
    reason = "keep the complete operation parity matrix together"
)]
fn check_oracle<R: Regex>(matcher: &R, oracle: &regex::Regex, text: &str) {
    let context = || {
        format!(
            "{:?}, bytes={}, text={:?}",
            matcher.as_str(),
            text.len(),
            text.chars().take(100).collect::<String>()
        )
    };
    let expected: Vec<_> = oracle.find_iter(text).map(|m| m.range()).collect();
    assert_eq!(matcher.count(text), expected.len(), "Count {}", context());
    assert_eq!(
        matcher.count(text),
        expected.len(),
        "reused Count {}",
        context()
    );
    assert_eq!(
        matcher.is_match(text),
        !expected.is_empty(),
        "IsMatch {}",
        context()
    );
    assert_eq!(
        matcher.find(text).map(|m| m.range()),
        expected.first().cloned(),
        "Find {}",
        context()
    );
    assert_eq!(
        matcher
            .find_iter(text)
            .map(|m| m.range())
            .collect::<Vec<_>>(),
        expected,
        "FindIter {}",
        context()
    );
    assert_eq!(
        matcher.count_span_bytes(text),
        expected.iter().map(Range::len).sum::<usize>(),
        "span bytes {}",
        context()
    );
    assert_eq!(
        matcher.captures(text).as_ref().map(groups),
        oracle.captures(text).as_ref().map(oracle_groups),
        "Captures {}",
        context()
    );
    assert_eq!(
        matcher
            .captures_iter(text)
            .map(|caps| groups(&caps))
            .collect::<Vec<_>>(),
        oracle
            .captures_iter(text)
            .map(|caps| oracle_groups(&caps))
            .collect::<Vec<_>>(),
        "CapturesIter {}",
        context()
    );
    let mut locations = matcher.capture_locations();
    for at in [0, text.len() / 2, text.len()] {
        if !text.is_char_boundary(at) {
            continue;
        }
        let wanted = oracle.find_at(text, at).map(|m| m.range());
        assert_eq!(
            matcher.find_at(text, at).map(|m| m.range()),
            wanted,
            "FindAt {at} {}",
            context()
        );
        assert_eq!(
            matcher.is_match_at(text, at),
            oracle.is_match_at(text, at),
            "IsMatchAt {at} {}",
            context()
        );
        let wanted_caps = oracle.captures_at(text, at);
        assert_eq!(
            matcher.captures_at(text, at).as_ref().map(groups),
            wanted_caps.as_ref().map(oracle_groups),
            "CapturesAt {at} {}",
            context()
        );
        assert_eq!(
            matcher
                .captures_read_at(&mut locations, text, at)
                .map(|m| m.range()),
            wanted,
            "locations at {at} {}",
            context()
        );
        if let Some(caps) = wanted_caps {
            assert_eq!(
                (0..locations.len())
                    .map(|i| locations.get(i).map(|(s, e)| s..e))
                    .collect::<Groups>(),
                oracle_groups(&caps),
                "locations groups {}",
                context()
            );
        }
    }
    assert_eq!(
        matcher
            .captures_read(&mut locations, text)
            .map(|m| m.range()),
        expected.first().cloned(),
        "reused locations {}",
        context()
    );
}

fn fixtures() -> Vec<String> {
    let mut texts = [
        "",
        ";",
        ";;",
        ";X",
        ";Y",
        ";aX;aY",
        ";aY;aX",
        ";abX;abXY",
        ";aXX;aY",
        ";ab/abY",
        ";aa:bbY",
        ";\0X",
        "\n;aX\n;aY\n",
        ";aAX;aBY",
        ";aBY;aAX",
        ";aa:bbAX",
        ";AXY;BY",
        ";AX;AXY",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect::<Vec<_>>();
    for length in [0, 1, 2, 3, 99, 100, 101] {
        texts.push(format!(";{}X;{}Y", "a".repeat(length), "b".repeat(length)));
        texts.push(format!(";{}XY;X", "a".repeat(length)));
        texts.push(format!(
            ";{}AX;{}BY",
            "a".repeat(length),
            "b".repeat(length)
        ));
    }
    for length in [31, 32, 63, 64, 4095, 4096, 32768] {
        texts.push(format!(
            "{};abX;aY{}",
            "!".repeat(length),
            "!".repeat(length)
        ));
    }
    texts.push(";aX;aY;abXY".repeat(2048));
    texts.push(format!(
        "{};aX{};bY",
        "\u{1f603}".repeat(8192),
        "\u{e9}".repeat(8192)
    ));
    texts
}

macro_rules! contract {
    ($name:ident, $pattern:literal) => {
        #[test]
        fn $name() {
            regex!(Matcher, $pattern, dialect = Rust);
            for text in fixtures() {
                check(&Matcher, &text);
            }
        }
    };
}

contract!(greedy_field_precedes_suffix_order, r";[^/]{0,100}(?:X|Y)");
contract!(reversed_suffix_order, r";[^/]{0,100}(?:Y|X)");
contract!(overlapping_short_first, r";[ab;XY]{0,100}(?:X|XY)");
contract!(overlapping_long_first, r";[ab;XY]{0,100}(?:XY|X)");
contract!(minimum_zero_maximum_one, r";[ab;XY]{0,1}(?:X|Y)");
contract!(minimum_one_maximum_two, r";[ab;XY]{1,2}(?:X|Y)");
contract!(minimum_two_maximum_hundred, r";[ab;XY]{2,100}(?:X|Y)");
contract!(exact_two, r";[ab;XY]{2}(?:X|Y)");
contract!(zero_width_field, r";[ab]{0}(?:X|Y)");
contract!(
    multiple_nullable_fields,
    r";[ab]{0,2}:[ab;XY]{0,100}(?:X|Y)"
);
contract!(
    adjacent_overlapping_fields,
    r";[ab;XY]{0,2}[ab;XY]{0,100}(?:X|Y)"
);
contract!(
    capture_wrappers,
    r"(?P<record>;(?P<field>[^/]{0,100})(?P<suffix>X|Y))"
);
contract!(lazy_field_fallback, r";[^/]{0,100}?(?:X|Y)");
contract!(unbounded_field_fallback, r";[^/]*(?:X|Y)");
contract!(empty_suffix_fallback, r";[^/]{0,2}(?:X|)");
contract!(nullable_record_progress, r"(?:;[ab]{0,2}(?:X|Y))?");
contract!(ascii_case_flag, r"(?i);[ab]{0,100}(?:XY|Z)");
contract!(
    unicode_case_flag,
    r"(?i);[a-z\x{17f}\x{212a}]{0,100}(?:KX|SY)"
);
contract!(multiline_anchor_fallback, r"(?m)^;[ab]{0,100}(?:X|Y)$");
contract!(dotall_bounded_fields, r"(?s);.{0,2}(?:X|Y)");
contract!(late_multibyte_suffixes, r";[^/]{0,100}(?:AX|BY)");
contract!(late_multibyte_suffixes_reversed, r";[^/]{0,100}(?:BY|AX)");
contract!(late_suffixes_minimum_one, r";[^/]{1,2}(?:AX|BY)");
contract!(late_suffixes_minimum_two, r";[^/]{2,100}(?:AX|BY)");
contract!(late_suffixes_maximum_one, r";[^/]{0,1}(?:AX|BY)");
contract!(
    late_suffixes_multiple_fields,
    r";[ab]{0,2}:[^/]{0,100}(?:AX|BY)"
);
contract!(
    late_suffixes_adjacent_fields,
    r";[^/]{0,2}[^/]{0,100}(?:AX|BY)"
);
contract!(
    late_suffixes_captures,
    r"(?P<record>;(?P<field>[^/]{0,100})(?P<end>AX|BY))"
);

#[test]
fn exhaustive_small_alphabet_preserves_greedy_continuation() {
    regex!(Greedy, r";[^/]{0,100}(?:AX|BY)", dialect = Rust);
    regex!(TwoFields, r";[^/]{0,2}[^/]{0,2}(?:AX|BY)", dialect = Rust);
    regex!(Overlapping, r";[^/]{0,2}(?:X|XY)", dialect = Rust);
    let greedy = regex::Regex::new(Greedy.as_str()).expect("greedy oracle");
    let fields = regex::Regex::new(TwoFields.as_str()).expect("fields oracle");
    let overlapping = regex::Regex::new(Overlapping.as_str()).expect("overlap oracle");
    let mut layer = vec![String::new()];
    for _ in 0..=6 {
        for text in &layer {
            check_oracle(&Greedy, &greedy, text);
            check_oracle(&TwoFields, &fields, text);
            check_oracle(&Overlapping, &overlapping, text);
        }
        layer = layer
            .iter()
            .flat_map(|text| [';', 'A', 'X', 'B', 'Y'].map(|ch| format!("{text}{ch}")))
            .collect();
    }
    // Whole-branch expansion would choose the first X and report two records.
    assert_eq!(Greedy.count(";aAX;aBY"), 1);
    assert_eq!(Greedy.find(";aAX;aBY").map(|m| m.range()), Some(0..8));
}

#[test]
fn unicode_retreat_counts_scalars_not_bytes() {
    regex!(
        Matcher,
        r";[a\x{e9}\x{100}\x{1f603};XY]{0,100}(?:AX|BY)",
        dialect = Rust
    );
    for scalar in ['a', '\u{e9}', '\u{100}', '\u{1f603}'] {
        for length in [0, 1, 2, 99, 100, 101] {
            let field = scalar.to_string().repeat(length);
            check(&Matcher, &format!("\u{1f603};{field}AX;{field}BY\u{e9}"));
        }
    }
    for text in [
        ";\u{e9}AX;\u{100}BY",
        ";\u{1f603}\u{1f603}AX;BY",
        ";\u{e9}\u{100}\u{1f603}BY",
    ]
    .map(str::to_owned)
    .into_iter()
    .chain([
        format!("{};\u{e9}AX", "\u{1f603}".repeat(32768)),
        ";\u{e9}AX;\u{1f603}BY".repeat(4096),
    ]) {
        check(&Matcher, &text);
    }
}

#[test]
fn unicode_terminal_literals_and_opener() {
    regex!(
        Matcher,
        r"\x{1f603}[a\x{e9}\x{100};]{0,2}(?:\x{e9}|;)",
        dialect = Rust
    );
    for text in [
        "",
        "\u{1f603}\u{e9}",
        "\u{1f603}a\u{e9};",
        "\u{e9}\u{1f603}aa;",
        "\u{1f603}\u{100}\u{e9}\u{1f603}a;",
    ] {
        check(&Matcher, text);
    }
}

#[test]
fn byte_mode_handles_arbitrary_invalid_utf8() {
    regex!(Matcher, r";[^/]{0,2}(?:AX|BY)", dialect = Rust, bytes);
    let oracle = regex::bytes::RegexBuilder::new(Matcher.as_str())
        .unicode(false)
        .build()
        .expect("shared byte syntax");
    let mut texts = vec![
        Vec::new(),
        b";aAX;aBY".to_vec(),
        ";\u{e9}AX;\u{1f603}BY".as_bytes().to_vec(),
    ];
    for byte in 0..=u8::MAX {
        texts.push(
            [
                vec![byte, b';', byte, b'A', b'X', b';', b'B', b'Y'],
                vec![0xc3, byte, 0xf0, 0x9f],
            ]
            .concat(),
        );
    }
    for text in texts {
        let expected: Vec<_> = oracle.find_iter(&text).map(|m| m.range()).collect();
        assert_eq!(Matcher.count(&text), expected.len(), "Count {text:?}");
        assert_eq!(
            Matcher
                .find_iter(&text)
                .map(|m| m.range())
                .collect::<Vec<_>>(),
            expected,
            "FindIter {text:?}"
        );
        assert_eq!(
            Matcher.find(&text).map(|m| m.range()),
            expected.first().cloned()
        );
        assert_eq!(Matcher.is_match(&text), !expected.is_empty());
        assert_eq!(
            Matcher.count_span_bytes(&text),
            expected.iter().map(Range::len).sum::<usize>()
        );
        let caps: Vec<_> = Matcher
            .captures_iter(&text)
            .map(|c| {
                (0..c.len())
                    .map(|i| c.get(i).map(|m| m.range()))
                    .collect::<Groups>()
            })
            .collect();
        let wanted: Vec<_> = oracle
            .captures_iter(&text)
            .map(|c| c.iter().map(|m| m.map(|m| m.range())).collect::<Groups>())
            .collect();
        assert_eq!(caps, wanted);
        for at in 0..=text.len() {
            assert_eq!(
                Matcher.find_at(&text, at).map(|m| m.range()),
                oracle.find_at(&text, at).map(|m| m.range())
            );
        }
    }
}

#[test]
fn disjoint_atomic_prefix_agrees_with_equivalent_rust_pattern() {
    regex!(
        Atomic,
        r";[ab]{0,2}+: [ab;AXBY]{0,100}(?:AX|BY)",
        dialect = Pcre
    );
    regex!(
        Plain,
        r";[ab]{0,2}: [ab;AXBY]{0,100}(?:AX|BY)",
        dialect = Rust
    );
    for text in [
        ";: AX",
        ";a: aAX;bBY",
        ";ab: aAX;ab: bBY",
        ";aaa: AX",
        ";ab: BY;: AX",
    ] {
        check(&Plain, text);
        assert_eq!(Atomic.count(text), Plain.count(text), "{text:?}");
        assert_eq!(
            Atomic
                .find_iter(text)
                .map(|m| m.range())
                .collect::<Vec<_>>(),
            Plain.find_iter(text).map(|m| m.range()).collect::<Vec<_>>()
        );
        assert_eq!(
            Atomic
                .captures_iter(text)
                .map(|c| groups(&c))
                .collect::<Vec<_>>(),
            Plain
                .captures_iter(text)
                .map(|c| groups(&c))
                .collect::<Vec<_>>()
        );
    }
}

#[test]
fn overlapping_possessive_prefix_must_not_backtrack() {
    regex!(Matcher, r";[ab]{0,2}+a[XY]{0,2}(?:X|Y)", dialect = Pcre);
    for text in [";aX", ";aaX", ";abX", ";aY;aX"] {
        assert_eq!(Matcher.count(text), 0, "{text:?}");
        assert!(!Matcher.is_match(text));
        assert!(Matcher.find(text).is_none());
        assert!(Matcher.captures(text).is_none());
        assert_eq!(Matcher.find_iter(text).count(), 0);
        assert_eq!(Matcher.captures_iter(text).count(), 0);
    }
    assert_eq!(Matcher.count(";aaaX"), 1);
}

#[test]
fn committed_final_field_must_not_backtrack() {
    regex!(Final, r";[aX]{0,2}+(?:X|Y)", dialect = Pcre);
    for text in [";X", ";aX", ";X;X"] {
        assert_eq!(Final.count(text), 0, "{text:?}");
        assert!(Final.find(text).is_none());
        assert!(!Final.is_match(text));
        assert_eq!(Final.find_iter(text).count(), 0);
        assert!(Final.captures(text).is_none());
        assert_eq!(Final.captures_iter(text).count(), 0);
        let mut locations = Final.capture_locations();
        assert!(Final.captures_read(&mut locations, text).is_none());
    }
    assert_eq!(Final.count(";aY"), 1);
}

#[test]
fn atomic_subtree_count_must_not_backtrack() {
    regex!(Subtree, r"(?>(;[aX]{0,2}))(?:X|Y)", dialect = Pcre);
    for text in [";X", ";aX", ";X;X"] {
        assert_eq!(Subtree.count(text), 0, "{text:?}");
    }
    assert_eq!(Subtree.count(";aY"), 1);
}

#[test]
fn atomic_subtree_other_operations_respect_commitment() {
    regex!(Subtree, r"(?>(;[aX]{0,2}))(?:X|Y)", dialect = Pcre);
    for text in [";X", ";aX", ";X;X"] {
        assert!(Subtree.find(text).is_none(), "Find {text:?}");
        assert!(!Subtree.is_match(text), "IsMatch {text:?}");
        assert_eq!(Subtree.find_iter(text).count(), 0, "FindIter {text:?}");
        assert!(Subtree.captures(text).is_none(), "Captures {text:?}");
        assert_eq!(
            Subtree.captures_iter(text).count(),
            0,
            "CapturesIter {text:?}"
        );
        let mut locations = Subtree.capture_locations();
        assert!(Subtree.captures_read(&mut locations, text).is_none());
    }
}

#[test]
fn capture_dependencies_are_not_erased_for_count() {
    regex!(Matcher, r";([ab]{1,2})(?:X|Y)\1", dialect = Pcre);
    for (text, wanted) in [
        (";aXa", 1),
        (";aXb", 0),
        (";abYab", 1),
        (";abYa", 0),
        (";aXa;bYb", 2),
        ("", 0),
    ] {
        assert_eq!(Matcher.count(text), wanted, "{text:?}");
        assert_eq!(Matcher.find_iter(text).count(), wanted);
        assert_eq!(Matcher.captures_iter(text).count(), wanted);
    }
}

#[test]
fn forced_nfa_preserves_semantics() {
    regex!(
        Forced,
        r";[^/]{0,2}(?:X|Y)",
        dialect = Rust,
        force_backend = Nfa
    );
    for text in fixtures() {
        check(&Forced, &text);
    }
}

#[test]
fn concurrent_count_initialization_and_reuse_are_independent() {
    regex!(Matcher, r";[^/]{0,100}(?:AX|BY)", dialect = Rust);
    thread::scope(|scope| {
        let handles: Vec<_> = (0..8)
            .map(|index| {
                scope.spawn(move || {
                    for round in 0..32 {
                        let text = format!("{};aAX;aBY/;bBY", "\u{1f603}".repeat(index * round));
                        check(&Matcher, &text);
                    }
                })
            })
            .collect();
        for handle in handles {
            handle.join().expect("independent Count worker");
        }
    });
}

fn hp_recipes<R: Regex>(matcher: &R, sample: &str) {
    let oracle = regex::Regex::new(matcher.as_str()).expect("original HP Rust oracle");
    assert!(oracle.is_match(sample), "positive HP recipe");
    for size in [256, 4096, 32768] {
        check_oracle(matcher, &oracle, &"~".repeat(size));
        let mut sparse = "~".repeat(size);
        let at = (size - sample.len()) / 2;
        sparse.replace_range(at..at + sample.len(), sample);
        check_oracle(matcher, &oracle, &sparse);
        let mut dense = "~".repeat(size);
        let mut at = 0;
        while at + sample.len() <= size {
            dense.replace_range(at..at + sample.len(), sample);
            at += sample.len() + 1;
        }
        check_oracle(matcher, &oracle, &dense);
        check_oracle(matcher, &oracle, &"\u{e9}".repeat(size / 2));
        let unicode_sample = sample
            .replace("DeskJet", "\u{e9}\u{1f603}")
            .replace("abc", "\u{e9}");
        let mut unicode_dense = String::new();
        while unicode_dense.len() + unicode_sample.len() <= size {
            unicode_dense.push_str(&unicode_sample);
            if unicode_dense.len() < size {
                unicode_dense.push('~');
            }
        }
        unicode_dense.extend(iter::repeat_n('~', size - unicode_dense.len()));
        check_oracle(matcher, &oracle, &unicode_dense);
    }
    for text in [
        "; HP a Build; HP b) AppleWebKit",
        "; HP a) AppleWebKit; HP b Build",
        "; HP / Build; HP abc Build",
        "; HP  Build",
        ";   HP abc Build",
        "; HP \u{e9}\u{1f603} Build; HP abc) AppleWebKit",
    ] {
        check_oracle(matcher, &oracle, text);
    }
    for length in [0, 1, 2, 4, 5, 49, 50, 51, 100] {
        for scalar in ['a', '\u{e9}', '\u{1f603}'] {
            check_oracle(
                matcher,
                &oracle,
                &format!(
                    "; HP {} Build; HP b) AppleWebKit",
                    scalar.to_string().repeat(length)
                ),
            );
        }
    }
}

macro_rules! hp_contract {
    ($name:ident, $pattern:literal, $sample:literal) => {
        #[test]
        fn $name() {
            regex!(Matcher, $pattern, dialect = Rust);
            hp_recipes(&Matcher, $sample);
        }
    };
}

hp_contract!(
    original_hp_field_fifty,
    r"; {0,2}HP ([^/]{1,50})(?: Build|\) AppleWebKit)",
    "; HP DeskJet Build"
);
hp_contract!(
    original_hp_field_four,
    r"; {0,2}HP ([^/]{1,4})(?: Build|\) AppleWebKit)",
    "; HP abc Build"
);
hp_contract!(
    original_hp_nullable_field,
    r"; {0,2}HP ([^/]{0,50})(?: Build|\) AppleWebKit)",
    "; HP DeskJet Build"
);
hp_contract!(
    original_hp_unicode_class,
    r"; {0,2}HP ([a-zA-Z\x{e9}\x{1f603}]{1,50})(?: Build|\) AppleWebKit)",
    "; HP DeskJet Build"
);
