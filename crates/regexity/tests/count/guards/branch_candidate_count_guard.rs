//! Held-out public operations for candidate-filtered CPS Count.

use std::thread;

use regexity::{Regex, regex};

#[macro_use]
#[path = "../../support/branch_count_guard_fixture.rs"]
mod fixture;

macro_rules! define_matchers {
    ($pattern:literal) => {
        const PATTERN: &str = $pattern;
        regex!(Heldout, $pattern);
        regex!(HeldoutBytes, $pattern, bytes);
        regex!(Unfiltered, $pattern, force_backend = Cps);
    };
}
with_branch_count_guard_fixture!(define_matchers);

regex!(Nullable, r"quartz[A-Z]{2}|[0-9]{2,6}-plum|z*");
regex!(Anchored, r"(?m)^(?:quartz[A-Z]{2}|[0-9]{2,6}-plum)$");
regex!(
    PrefixOverride,
    r"!(?:quartz[A-Z]{2}|raven[A-Z]{2}|[0-9]{2,6}-plum)"
);
regex!(Ties, r"quartz[A-Z]{2}|quartz[A-Z]{3}|quartz|quartz[A-Z]");

#[track_caller]
fn public_parity<R: Regex>(compiled: &R, pattern: &str, hay: &str) {
    let reference = regex::Regex::new(pattern).expect("reference pattern");
    let expected = reference
        .find_iter(hay)
        .map(|found| found.range())
        .collect::<Vec<_>>();
    assert_eq!(
        compiled
            .find_iter(hay)
            .map(|found| found.range())
            .collect::<Vec<_>>(),
        expected,
        "{pattern}: {hay:?}"
    );
    assert_eq!(compiled.count(hay), expected.len(), "{pattern}: {hay:?}");
    assert_eq!(compiled.is_match(hay), reference.is_match(hay));
    assert_eq!(
        compiled.count_span_bytes(hay),
        expected.iter().map(std::ops::Range::len).sum::<usize>()
    );
    assert_eq!(
        compiled
            .captures_iter(hay)
            .map(|caps| caps.get(0).expect("group zero").range())
            .collect::<Vec<_>>(),
        expected
    );
    assert_eq!(compiled.replace(hay, "#"), reference.replace(hay, "#"));
    assert_eq!(
        compiled.replace_all(hay, "#"),
        reference.replace_all(hay, "#")
    );
    assert_eq!(
        compiled.replacen(hay, 2, "#"),
        reference.replacen(hay, 2, "#")
    );
    assert_eq!(
        compiled.split(hay).collect::<Vec<_>>(),
        reference.split(hay).collect::<Vec<_>>()
    );
    assert_eq!(
        compiled.splitn(hay, 3).collect::<Vec<_>>(),
        reference.splitn(hay, 3).collect::<Vec<_>>()
    );
    let mut locations = compiled.capture_locations();
    for from in (0..=hay.len()).filter(|&offset| hay.is_char_boundary(offset)) {
        let expected = reference.find_at(hay, from).map(|found| found.range());
        assert_eq!(
            compiled.find_at(hay, from).map(|found| found.range()),
            expected
        );
        assert_eq!(compiled.is_match_at(hay, from), expected.is_some());
        assert_eq!(
            compiled
                .captures_at(hay, from)
                .map(|caps| caps.get(0).expect("group zero").range()),
            expected
        );
        assert_eq!(
            compiled
                .captures_read_at(&mut locations, hay, from)
                .map(|found| found.range()),
            expected
        );
    }
    assert!(compiled.find_at(hay, hay.len() + 1).is_none());
}

#[test]
fn every_heldout_branch_and_restart_matches_rust_and_unfiltered_cps() {
    for witness in [
        "quartzAZ",
        "ravenAZ",
        "sableAZ",
        "TULIPAZ",
        "umberAZ",
        "vividAZ",
        "WHORLAZ",
        "xenonAZ",
        "!Q",
        "!R",
        "!S",
        "!T",
        "ABCDEFGHIJKLMNOPQRST-OPAL",
        "12-plum",
        "1234567-reed",
        "12-silt",
    ] {
        let hay = format!("\u{e9}!x{witness}!TquartzAZ");
        public_parity(&Heldout, PATTERN, &hay);
        public_parity(&Unfiltered, PATTERN, &hay);
    }
}

#[test]
fn simd_and_leading_run_boundaries_do_not_drop_matches() {
    let reference = regex::Regex::new(PATTERN).expect("reference");
    for padding in [0, 1, 15, 16, 17, 31, 32, 63, 64, 65] {
        for width in [0, 1, 2, 6, 7, 19, 20, 21, 1023, 1024, 1025] {
            let hay = format!(
                "{}{}-OPAL!Q{}-plum",
                ".".repeat(padding),
                "A".repeat(width),
                "1".repeat(width)
            );
            let expected = reference
                .find_iter(&hay)
                .map(|found| found.range())
                .collect::<Vec<_>>();
            assert_eq!(
                Heldout.count(&hay),
                expected.len(),
                "padding={padding}, width={width}"
            );
            assert_eq!(
                Heldout
                    .find_iter(&hay)
                    .map(|found| found.range())
                    .collect::<Vec<_>>(),
                expected
            );
            assert_eq!(Unfiltered.count(&hay), expected.len());
        }
    }
}

#[test]
fn candidate_hits_still_require_original_case_class_and_length_validation() {
    for hay in [
        "",
        "quartz",
        "quartzA",
        "quartzaz",
        "ravenaz",
        "RAVENAZ",
        "QUARTZaz",
        "!q!r!s!t",
        "1-plum",
        "xy-plum",
        "12-PLUM",
        "19-reedx",
        "quartzA!T",
        "QUARTZAZ RAVENAZ TULIPAZ WHORLAZ",
        "ravenAAquartzAZ!Q!R!S!T",
        "\u{1f600}quartzAZ\u{4e2d}12-silt\u{e9}",
    ] {
        public_parity(&Heldout, PATTERN, hay);
    }
    assert_eq!(Heldout.count("quartzaz RAVENAZ 1-plum !q"), 0);
}

#[test]
fn bytes_with_invalid_utf8_preserve_all_restarts_and_count() {
    let reference = regex::bytes::Regex::new(PATTERN).expect("byte reference");
    for hay in [
        b"".as_slice(),
        b"\xffquartzAZ\x80!T",
        b"\xc3ravenAZ\xfe12-plum",
        b"\x80\x80QUARTZaz!q",
        b"!Q!Q!Q\xff\xfe",
    ] {
        assert_eq!(HeldoutBytes.count(hay), reference.find_iter(hay).count());
        for from in 0..=hay.len() + 1 {
            assert_eq!(
                HeldoutBytes.find_at(hay, from).map(|found| found.range()),
                reference.find_at(hay, from).map(|found| found.range()),
                "{hay:?}, from={from}"
            );
        }
    }
}

#[test]
fn exhaustive_short_collision_alphabet_preserves_count_and_spans() {
    let reference = regex::Regex::new(PATTERN).expect("reference");
    for length in 0..=5 {
        for mut value in 0..5usize.pow(length) {
            let mut hay = String::new();
            for _ in 0..length {
                hay.push(char::from(b"!Qq0-"[value % 5]));
                value /= 5;
            }
            let expected = reference
                .find_iter(&hay)
                .map(|found| found.range())
                .collect::<Vec<_>>();
            assert_eq!(Heldout.count(&hay), expected.len(), "{hay:?}");
            assert_eq!(
                Heldout
                    .find_iter(&hay)
                    .map(|found| found.range())
                    .collect::<Vec<_>>(),
                expected
            );
        }
    }
}

#[test]
fn nullable_anchor_prefix_override_and_leftmost_tie_controls() {
    for hay in [
        "",
        "z",
        "zz",
        "abc",
        "quartzAZ",
        "quartzAZZquartz",
        "12-plum\nquartzAZ\n",
        "xquartzAZ\n12-plumx",
        "!quartzAZ !12-plum !!ravenAZ",
        "\u{e9}z\u{1f600}",
    ] {
        public_parity(&Nullable, Nullable.as_str(), hay);
        public_parity(&Anchored, Anchored.as_str(), hay);
        public_parity(&PrefixOverride, PrefixOverride.as_str(), hay);
        public_parity(&Ties, Ties.as_str(), hay);
    }
}

#[test]
fn concurrent_first_use_and_repeated_counts_share_no_search_state() {
    thread::scope(|scope| {
        for worker in 0..8 {
            scope.spawn(move || {
                let hay = format!("{}quartzAZ!T12-plum", ".".repeat(worker * 16));
                for _ in 0..32 {
                    assert_eq!(Heldout.count(&hay), 3);
                    assert_eq!(HeldoutBytes.count(hay.as_bytes()), 3);
                    assert_eq!(Heldout.count("quartzaz !q"), 0);
                }
            });
        }
    });
}
