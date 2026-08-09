//! Independent byte-literal and public matcher contracts for filtered Count.

use std::thread;

use regexity::_private::helpers::{CiFoldedLiteralSet, CiLiteralSet, LiteralSet};
use regexity::{Regex, regex};

fn literal_find(
    patterns: &[&str],
    bytes: &[u8],
    from: usize,
    folded: bool,
) -> Option<(usize, usize, usize)> {
    for start in from..=bytes.len() {
        for (id, literal) in patterns.iter().enumerate() {
            if let Some(candidate) = bytes[start..].get(..literal.len())
                && if folded {
                    candidate.eq_ignore_ascii_case(literal.as_bytes())
                } else {
                    candidate == literal.as_bytes()
                }
            {
                return Some((start, start + literal.len(), id));
            }
        }
    }
    None
}

fn literal_oracle(patterns: &[&str], folded: bool) -> Option<regex::bytes::Regex> {
    if patterns.is_empty() {
        return None;
    }
    let expression = patterns
        .iter()
        .map(|pattern| regex::escape(pattern))
        .collect::<Vec<_>>()
        .join("|");
    Some(
        regex::bytes::RegexBuilder::new(&expression)
            .unicode(false)
            .case_insensitive(folded)
            .build()
            .expect("escaped literal byte oracle"),
    )
}

fn assert_literal_contract(patterns: &[&str], inputs: &[&[u8]], folded: bool) {
    let mut sets = vec![
        LiteralSet::new(patterns, folded),
        LiteralSet::new_nfa(patterns, folded),
        LiteralSet::new_dfa(patterns, folded),
    ];
    if !folded {
        sets.push(LiteralSet::new_filtered(patterns));
    }
    let oracle = literal_oracle(patterns, folded);
    for bytes in inputs {
        let expected_count = oracle
            .as_ref()
            .map_or(0, |reference| reference.find_iter(bytes).count());
        for (constructor, set) in sets.iter().enumerate() {
            assert_eq!(
                set.count(bytes),
                expected_count,
                "Count constructor={constructor}, patterns={patterns:?}, bytes={bytes:?}"
            );
            for from in (0..=bytes.len() + 1).chain([usize::MAX]) {
                let expected = literal_find(patterns, bytes, from, folded);
                assert_eq!(
                    set.find_pattern(bytes, from),
                    expected,
                    "Find constructor={constructor}, patterns={patterns:?}, bytes={bytes:?}, from={from}"
                );
                assert_eq!(
                    set.find(bytes, from),
                    expected.map(|(start, end, _)| (start, end))
                );
            }
            assert_eq!(set.count(bytes), expected_count, "reused Count");
        }
    }
}

#[test]
fn filtered_alphabet_runs_do_not_bridge_nonmembers() {
    assert_literal_contract(
        &["ab.cd", "cd", "a_b", "ab"],
        &[
            b"",
            b"a",
            b"ab.cd",
            b"ab!cd",
            b"ab.\0cd",
            b"a_bab.cd",
            b"aaab.cdab.cd",
            b"ab\xff.cd",
            b"\0ab.cd\xffcd",
        ],
        false,
    );
}

#[test]
fn filtered_ties_duplicates_and_overlap_preserve_original_priority() {
    for patterns in [
        &["ab", "abcd", "cd", "ab"][..],
        &["abcd", "ab", "cd", "abcd"][..],
        &["bc", "abc", "c", "bcd"][..],
    ] {
        assert_literal_contract(patterns, &[b"abcdabcd", b"zabcdbcd", b"ab!cd"], false);
    }
}

#[test]
fn filtered_empty_sets_empty_literals_and_singletons_make_byte_progress() {
    for patterns in [
        &[][..],
        &[""][..],
        &["ab"][..],
        &["", "ab"][..],
        &["ab", ""][..],
        &["ab", "", "ab"][..],
    ] {
        assert_literal_contract(
            patterns,
            &[b"", b"a", b"abab", b"\xc3\xa9", b"\xffab\x80", b"ab\0"],
            false,
        );
    }
}

#[test]
fn filtered_utf8_alphabet_is_a_byte_union_not_a_character_boundary() {
    assert_literal_contract(
        &["\u{e9}x", "\u{e8}", "x\u{e9}", "\u{1f642}!"],
        &[
            "\u{e8}\u{e9}xx\u{e9}\u{1f642}!".as_bytes(),
            b"\xc3\xa9x\xc3\xa8",
            b"\xc3\xff\xa9x",
            b"\xc3\xa8\xa9x",
            b"\x80\xc3\xa9x\xf0\x9f\x99\x82!",
            b"\xf0\x9f!\x99\x82",
        ],
        false,
    );
}

#[test]
fn filtered_nonmember_runs_and_truncated_literals_at_scanner_boundaries() {
    let set = LiteralSet::new_filtered(&["ab.cd", "cd", "a_b"]);
    let reference = literal_oracle(&["ab.cd", "cd", "a_b"], false).expect("literal oracle");
    for alignment in 0..=33 {
        for length in [0, 1, 4, 5, 31, 32, 33, 63, 64, 65, 127, 128, 129, 4096] {
            let mut bytes = vec![0xff; alignment + length];
            bytes.extend_from_slice(b"ab.\0cd!ab.cd!a_b!ab.");
            let bytes = &bytes[alignment..];
            assert_eq!(set.count(bytes), reference.find_iter(bytes).count());
            assert_eq!(set.find(bytes, 0), Some((length + 4, length + 6)));
            assert_eq!(set.find(bytes, length + 7), Some((length + 7, length + 12)));
        }
    }
}

#[test]
fn filtered_exhaustive_small_byte_haystacks_agree_with_independent_oracles() {
    let patterns = ["ab", "aba", "b.", "\u{e9}"];
    let alphabet = [b'a', b'b', b'.', 0xff];
    for length in 0..=5 {
        for mut value in 0..4_usize.pow(length) {
            let mut bytes = Vec::new();
            for _ in 0..length {
                bytes.push(alphabet[value % alphabet.len()]);
                value /= alphabet.len();
            }
            assert_literal_contract(&patterns, &[&bytes], false);
        }
    }
}

#[test]
fn aho_ascii_subset_sizes_one_through_eight_and_nine_plus() {
    for size in 1..=10 {
        let owned = (0..size).map(|i| format!("token{i}!")).collect::<Vec<_>>();
        let mut patterns = owned.iter().map(String::as_str).collect::<Vec<_>>();
        patterns.insert(0, "\u{e9}");
        patterns.push("\u{1f642}");
        let dense = patterns.join(" ");
        let ascii = owned.join("");
        assert_literal_contract(
            &patterns,
            &[
                b"",
                b"to",
                ascii.as_bytes(),
                dense.as_bytes(),
                b"\xffTOKEN0!\x80",
            ],
            true,
        );
    }
}

#[test]
fn aho_ascii_subset_nonascii_anywhere_retains_full_original_priority() {
    for patterns in [
        &["\u{e9}", "AB", "ABC", "CD"][..],
        &["ABC", "\u{e9}", "AB", "CD"][..],
        &["ab", "\u{e9}ab", "abc", "cd"][..],
        &["\u{e9}ab", "ab", "abc", "cd"][..],
    ] {
        assert_literal_contract(
            patterns,
            &[
                b"ABCDABCD",
                "\u{e9}ABCD".as_bytes(),
                "ABCD\u{e9}ABCD".as_bytes(),
                "ABCD\u{e9}".as_bytes(),
                b"ABCD\xffABCD",
            ],
            true,
        );
    }
}

#[test]
fn aho_nullable_patterns_decline_ascii_subset_without_losing_empty_matches() {
    for patterns in [&["", "AB", "\u{e9}"][..], &["AB", "", "\u{e9}"][..]] {
        assert_literal_contract(
            patterns,
            &[b"", b"ABAB", b"xAB", "\u{e9}AB".as_bytes(), b"\xffAB"],
            true,
        );
    }
}

#[test]
fn aho_ascii_subset_checks_the_entire_haystack_before_discarding_unicode_patterns() {
    let patterns = ["\u{e9}", "AB", "ABC", "CD"];
    let reference = literal_oracle(&patterns, true).expect("mixed literal oracle");
    for constructor in [LiteralSet::new_nfa, LiteralSet::new_dfa] {
        let set = constructor(&patterns, true);
        for length in [31, 32, 33, 128, 512, 1024, 4096] {
            let mut bytes = b"abcd".repeat(length);
            bytes.extend_from_slice("\u{e9}".as_bytes());
            assert_eq!(set.count(&bytes), reference.find_iter(&bytes).count());
            assert_eq!(set.count(&bytes), 2 * length + 1);
            assert_eq!(
                set.find_pattern(&bytes, 4 * length),
                Some((4 * length, 4 * length + 2, 0))
            );
        }
    }
}

fn assert_ci_contract(patterns: &[&str], bytes: &[u8]) {
    let set = CiLiteralSet::new(patterns);
    let expected = literal_oracle(patterns, true)
        .expect("nonempty CI set")
        .find_iter(bytes)
        .count();
    assert_eq!(set.count(bytes), expected, "{patterns:?}, {bytes:?}");
    for from in (0..=bytes.len() + 1).chain([usize::MAX]) {
        let next = literal_find(patterns, bytes, from, true);
        assert_eq!(
            set.find_pattern(bytes, from),
            next,
            "{patterns:?}, from={from}"
        );
        assert_eq!(
            set.find(bytes, from),
            next.map(|(start, end, _)| (start, end))
        );
    }
}

#[test]
fn ci_common_prefix_single_byte_suffix_keeps_priority_and_retries_misses() {
    for patterns in [
        &["AbC!", "aBc?", "ABC!", "abcX"][..],
        &["prefixA", "PREFIXb", "PrefixC"][..],
        &["aa", "aB", "AA"][..],
        &["only"][..],
    ] {
        for bytes in [
            &b""[..],
            b"abc",
            b"aBc#aBc!ABC?abcX",
            b"prefix?PREFIXaprefixBPREFIXc",
            b"aaaaBaB",
            b"\xffABC!\x80only",
        ] {
            assert_ci_contract(patterns, bytes);
        }
    }
}

#[test]
fn ci_nonuniform_prefix_lengths_and_suffixes_use_full_literal_semantics() {
    for patterns in [
        &["ab", "abc", "ab!"][..],
        &["abc!", "abd?", "ab"][..],
        &["a", "ab", "a"][..],
        &["xy!", "xy?long", "zz!"][..],
    ] {
        assert_ci_contract(patterns, b"ABC!abAB!abcxy?longZZ!xy!");
    }
}

#[test]
fn ci_folded_unicode_orbits_survive_ascii_fast_constructor() {
    for patterns in [
        &["sk!", "sk?"][..],
        &["ks!", "KS?"][..],
        &["alpha!", "alpha?"][..],
    ] {
        let expression = format!("(?i:{})", patterns.join("|").replace('?', r"\?"));
        let reference = regex::Regex::new(&expression).expect("Unicode fold oracle");
        for prefer_teddy in [false, true] {
            let set = CiFoldedLiteralSet::new(patterns, prefer_teddy);
            for text in [
                "",
                "SK!sk?",
                "\u{17f}\u{212a}!\u{17f}k?",
                "\u{212a}\u{17f}!KS?",
                "ALPHA!alpha?",
                "sk#SK!alpha!",
            ] {
                assert_eq!(
                    set.count(text.as_bytes()),
                    reference.find_iter(text).count()
                );
                for from in text.char_indices().map(|(i, _)| i).chain([text.len()]) {
                    assert_eq!(
                        set.find(text.as_bytes(), from),
                        reference.find_at(text, from).map(|m| (m.start(), m.end())),
                        "patterns={patterns:?}, text={text:?}, from={from}"
                    );
                }
            }
        }
    }
}

fn assert_text<R: Regex>(matcher: &R, text: &str) {
    let reference = regex::Regex::new(matcher.as_str()).expect("Rust public oracle");
    let expected = reference
        .find_iter(text)
        .map(|m| m.range())
        .collect::<Vec<_>>();
    assert_eq!(matcher.is_match(text), reference.is_match(text));
    assert_eq!(
        matcher.count(text),
        expected.len(),
        "{:?}, {text:?}",
        matcher.as_str()
    );
    assert_eq!(
        matcher
            .find_iter(text)
            .map(|m| m.range())
            .collect::<Vec<_>>(),
        expected
    );
    assert_text_tail(matcher, text);
    assert_eq!(
        matcher
            .captures_iter(text)
            .map(|caps| {
                (0..caps.len())
                    .map(|i| caps.get(i).map(|m| (m.start(), m.end())))
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>(),
        reference
            .captures_iter(text)
            .map(|caps| {
                caps.iter()
                    .map(|m| m.map(|m| (m.start(), m.end())))
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>()
    );
    let mut locations = matcher.capture_locations();
    for from in text.char_indices().map(|(i, _)| i).chain([text.len()]) {
        assert_eq!(
            matcher.is_match_at(text, from),
            reference.is_match_at(text, from)
        );
        assert_eq!(
            matcher.find_at(text, from).map(|m| m.range()),
            reference.find_at(text, from).map(|m| m.range())
        );
        let captures = reference.captures_at(text, from).map(|caps| {
            caps.iter()
                .map(|m| m.map(|m| (m.start(), m.end())))
                .collect::<Vec<_>>()
        });
        assert_eq!(
            matcher.captures_at(text, from).map(|caps| {
                (0..caps.len())
                    .map(|i| caps.get(i).map(|m| (m.start(), m.end())))
                    .collect::<Vec<_>>()
            }),
            captures
        );
        assert_eq!(
            matcher
                .captures_read_at(&mut locations, text, from)
                .map(|_| {
                    (0..locations.len())
                        .map(|i| locations.get(i))
                        .collect::<Vec<_>>()
                }),
            captures
        );
    }
}

fn assert_text_tail<R: Regex>(matcher: &R, text: &str) {
    let mut locations = matcher.capture_locations();
    for from in [text.len() + 1, usize::MAX] {
        assert!(matcher.find_at(text, from).is_none());
        assert!(matcher.captures_at(text, from).is_none());
        assert!(!matcher.is_match_at(text, from));
        assert!(
            matcher
                .captures_read_at(&mut locations, text, from)
                .is_none()
        );
    }
}

fn assert_bytes<R: Regex<[u8]>>(matcher: &R, bytes: &[u8]) {
    let reference = regex::bytes::RegexBuilder::new(matcher.as_str())
        .unicode(false)
        .build()
        .expect("ASCII-oriented byte oracle");
    let expected = reference
        .find_iter(bytes)
        .map(|m| m.range())
        .collect::<Vec<_>>();
    assert_eq!(matcher.is_match(bytes), reference.is_match(bytes));
    assert_eq!(
        matcher.count(bytes),
        expected.len(),
        "{:?}, {bytes:?}",
        matcher.as_str()
    );
    assert_eq!(
        matcher
            .find_iter(bytes)
            .map(|m| m.range())
            .collect::<Vec<_>>(),
        expected
    );
    assert_byte_tail(matcher, bytes);
    assert_eq!(
        matcher
            .captures_iter(bytes)
            .map(|caps| {
                (0..caps.len())
                    .map(|i| caps.get(i).map(|m| (m.start(), m.end())))
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>(),
        reference
            .captures_iter(bytes)
            .map(|caps| {
                caps.iter()
                    .map(|m| m.map(|m| (m.start(), m.end())))
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>()
    );
    let mut locations = matcher.capture_locations();
    for from in 0..=bytes.len() {
        assert_eq!(
            matcher.is_match_at(bytes, from),
            reference.is_match_at(bytes, from)
        );
        assert_eq!(
            matcher.find_at(bytes, from).map(|m| m.range()),
            reference.find_at(bytes, from).map(|m| m.range())
        );
        let captures = reference.captures_at(bytes, from).map(|caps| {
            caps.iter()
                .map(|m| m.map(|m| (m.start(), m.end())))
                .collect::<Vec<_>>()
        });
        assert_eq!(
            matcher.captures_at(bytes, from).map(|caps| {
                (0..caps.len())
                    .map(|i| caps.get(i).map(|m| (m.start(), m.end())))
                    .collect::<Vec<_>>()
            }),
            captures
        );
        assert_eq!(
            matcher
                .captures_read_at(&mut locations, bytes, from)
                .map(|_| {
                    (0..locations.len())
                        .map(|i| locations.get(i))
                        .collect::<Vec<_>>()
                }),
            captures
        );
    }
}

fn assert_byte_tail<R: Regex<[u8]>>(matcher: &R, bytes: &[u8]) {
    let mut locations = matcher.capture_locations();
    for from in [bytes.len() + 1, usize::MAX] {
        assert!(matcher.find_at(bytes, from).is_none());
        assert!(matcher.captures_at(bytes, from).is_none());
        assert!(!matcher.is_match_at(bytes, from));
        assert!(
            matcher
                .captures_read_at(&mut locations, bytes, from)
                .is_none()
        );
    }
}

macro_rules! commands {
    ($name:ident $(, $option:ident)?) => {
        regex!($name, r"\b(go (test|build|vet|run|mod|get|install|generate|work|clean)|brew (install|upgrade|uninstall|reinstall|tap)|golangci-lint|gofmt|pytest|python3? -m|uv (run|pip)|pip install|ruff|mypy|npm|npx|pnpm|yarn|bun |cargo |make\b|cmake|ctest|ninja|meson|bazel|buck2|gh (pr|run|release|issue|workflow|api)|git [a-z-]+|docker|kubectl|helm|terraform|psql|mysql|latexmk|mvn|gradle|dotnet|swift (build|test)|bundle exec|rails|rake|rspec|phpunit|composer (install|update|require)|tox|nox|jest|vitest|playwright|cypress|deno|tsc|sbt|stack (build|test|run|exec)|cabal|ghc|dune|zig|nix|rustc|clang\+\+|clang|g\+\+|gcc|pdm run|poetry run|deja )", dialect = Rust $(, $option)?);
    };
}

commands!(CapturedCommands);
commands!(CapturedCommandBytes, bytes);
regex!(Priority, r"(ab|abcd|cd|ab)", dialect = Rust);
regex!(
    Greedy,
    r"\b(alpha{1,3}|alphabet|beta|gamma|delta)",
    dialect = Rust
);
regex!(Nullable, r"(ab|)", dialect = Rust);
regex!(NullableBytes, r"(ab|)", bytes, dialect = Rust);
regex!(
    CiPrefix,
    r"(?i:alpha!|ALPHA\?|alphabet|sk!|sk\?)",
    dialect = Rust
);
regex!(
    CiBytes,
    r"(?i:alpha!|ALPHA\?|alphabet|sk!|sk\?)",
    bytes,
    dialect = Rust
);
regex!(
    Minimum,
    r"abcdefgh|ijklmnop|qrstuvwx|yzabcdef",
    dialect = Rust
);

regex!(ShortFold, "(?i:\u{212a}!|\u{17f}\\?)", dialect = Rust);
regex!(
    Utf8Text,
    "(\u{e9}x|\u{e8}|x\u{e9}|\u{1f642}!)",
    dialect = Rust
);
regex!(
    Utf8Bytes,
    "(\u{e9}x|\u{e8}|x\u{e9}|\u{1f642}!)",
    bytes,
    dialect = Rust
);

#[test]
fn public_unicode_literal_byte_union_preserves_valid_spans_and_raw_byte_offsets() {
    for text in ["", "\u{e8}\u{e9}xx\u{e9}\u{1f642}!", "\u{e9}x\u{e9}x"] {
        assert_text(&Utf8Text, text);
        assert_bytes(&Utf8Bytes, text.as_bytes());
    }
    assert_bytes(&Utf8Bytes, b"\xff\xc3\xa9x\xc3\xa8\x80\xf0\x9f\x99\x82!");
    assert_bytes(&Utf8Bytes, b"\xc3\xff\xa9x\xf0\x9f!\x99\x82");
}

#[test]
fn public_ci_minimum_accepts_shorter_ascii_members_of_unicode_orbits() {
    for text in ["", "k!", "S?", "\u{212a}!\u{17f}?", "K!s?k!S?"] {
        assert_text(&ShortFold, text);
    }
    assert_eq!(ShortFold.count("k!"), 1);
    assert_eq!(ShortFold.count("S?"), 1);
}

struct LazyGate;

mod lazy_gate {
    use regexity::_private::helpers::LiteralSet;
    use std::sync::OnceLock;
    use std::sync::atomic::{AtomicUsize, Ordering};

    pub(super) const NCAPS: usize = 1;
    pub(super) const NGROUPS: usize = 1;
    pub(super) const MIN_LEN: usize = 4;
    pub(super) const STATIC_NGROUPS: Option<usize> = Some(1);
    pub(super) const PATTERN: &str = "abcd|efgh";
    pub(super) static CAPTURE_NAMES: &[Option<&str>] = &[None];
    pub(super) static ACCESSES: AtomicUsize = AtomicUsize::new(0);
    static SET: OnceLock<LiteralSet> = OnceLock::new();

    pub(super) fn set() -> &'static LiteralSet {
        ACCESSES.fetch_add(1, Ordering::Relaxed);
        SET.get_or_init(|| LiteralSet::new_dfa(&["abcd", "efgh"], false))
    }

    pub(super) fn initialized() -> bool {
        SET.get().is_some()
    }

    type Caps = [Option<(usize, usize)>; 1];

    pub(super) fn run_from(bytes: &[u8], from: usize) -> Option<(usize, usize, Caps)> {
        set()
            .find(bytes, from)
            .map(|(start, end)| (start, end, [None]))
    }
}

regexity::impl_regex!(@set LazyGate, lazy_gate, str);

#[test]
fn public_set_count_minimum_gate_precedes_lazy_cache_access() {
    use std::sync::atomic::Ordering;

    assert!(!lazy_gate::initialized());
    for text in ["", "a", "ab", "abc"] {
        assert_eq!(LazyGate.count(text), 0);
    }
    assert_eq!(lazy_gate::ACCESSES.load(Ordering::Relaxed), 0);
    assert!(!lazy_gate::initialized());
    assert_eq!(LazyGate.count("abcd"), 1);
    assert!(lazy_gate::initialized());
    assert_eq!(LazyGate.count("abcdefgh"), 2);
    let accesses = lazy_gate::ACCESSES.load(Ordering::Relaxed);
    assert_eq!(LazyGate.count("abc"), 0);
    assert_eq!(lazy_gate::ACCESSES.load(Ordering::Relaxed), accesses);
}

#[test]
fn public_captured_filtered_count_keeps_boundaries_validators_and_captures() {
    for text in [
        "",
        "go test go build git --help make maker",
        "xgo test\ncargo build git \ngit status--short",
        "brew reinstall python3 -m python -m clang++ clang gcc",
        "\u{e9}go test \u{212a}make \u{17f}git status",
        "go testing go testbuild git abc-XYZ make! make_",
        "go tes!t python33 -m composer require uv pip",
    ] {
        assert_text(&CapturedCommands, text);
    }
}

#[test]
fn public_captured_filtered_byte_count_accepts_invalid_utf8() {
    for bytes in [
        &b""[..],
        b"\xffgo test\x80make\0git status--short",
        b"git \xffgit abc-def\x80brew upgrade",
        b"python3 -m\xffclang++",
        b"xgo test make_ make! cargo \xffgit --help",
    ] {
        assert_bytes(&CapturedCommandBytes, bytes);
    }
}

#[test]
fn public_literal_priority_greedy_and_nullable_count_matches_find_and_capture() {
    for text in [
        "",
        "abcdabcd",
        "ab\u{e9}ab",
        "alphaaa alphabet alpha beta gamma delta",
    ] {
        assert_text(&Priority, text);
        assert_text(&Greedy, text);
        assert_text(&Nullable, text);
        assert_bytes(&NullableBytes, text.as_bytes());
    }
    assert_bytes(&NullableBytes, b"\xffab\x80");
}

#[test]
fn public_ci_unicode_orbits_and_byte_ascii_folding_are_distinct() {
    for text in [
        "",
        "ALPHA!alpha?alphabet",
        "SK!\u{17f}\u{212a}?\u{17f}k!",
        "\u{212a}SK!alpha#ALPHA!",
        "alphALPHA!sk#sk?",
    ] {
        assert_text(&CiPrefix, text);
        assert_bytes(&CiBytes, text.as_bytes());
    }
    assert_bytes(&CiBytes, b"\xffALPHA!\x80SK?\0");
}

#[test]
fn public_minimum_count_gate_does_not_skip_exact_length_or_reused_calls() {
    for text in [
        "",
        "abcdefg",
        "abcdefgh",
        "ijklmnop",
        "abcdefghqrstuvwx",
        "no match",
    ] {
        assert_text(&Minimum, text);
    }
    assert_eq!(Minimum.count("abcdefgh"), 1);
    assert_eq!(Minimum.count(""), 0);
    assert_eq!(Minimum.count("ijklmnop"), 1);
}

#[test]
fn public_find_and_capture_offsets_past_end_return_none() {
    for from in [1, usize::MAX] {
        assert!(Minimum.find_at("", from).is_none());
        assert!(Minimum.captures_at("", from).is_none());
        let mut locations = Minimum.capture_locations();
        assert!(Minimum.captures_read_at(&mut locations, "", from).is_none());
        assert!(CapturedCommandBytes.find_at(b"", from).is_none());
        assert!(CapturedCommandBytes.captures_at(b"", from).is_none());
    }
}

#[test]
#[should_panic(expected = "boundary")]
fn public_text_find_rejects_mid_codepoint_start() {
    let _ = CapturedCommands.find_at("\u{e9}go test", 1);
}

#[test]
fn filtered_and_ci_counts_are_reentrant_across_threads_and_alignment_boundaries() {
    let filtered = LiteralSet::new_filtered(&["ab.cd", "cd", "ab"]);
    let ci = CiLiteralSet::new(&["prefixA", "PREFIXb", "prefixC"]);
    thread::scope(|scope| {
        for alignment in 0..8 {
            let filtered = &filtered;
            let ci = &ci;
            scope.spawn(move || {
                for length in [0, 1, 31, 32, 33, 63, 64, 65, 4096] {
                    let bytes =
                        format!("{}{}!ab.cd", "!".repeat(alignment), "ab.cd".repeat(length));
                    assert_eq!(filtered.count(bytes.as_bytes()), length + 1);
                    let bytes = format!(
                        "{}{}prefix?",
                        "!".repeat(alignment),
                        "PREFIXa".repeat(length)
                    );
                    assert_eq!(ci.count(bytes.as_bytes()), length);
                }
            });
        }
    });
}
