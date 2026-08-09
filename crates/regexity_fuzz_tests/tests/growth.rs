//! The growth sweep: the whole pattern pool searched for super-polynomial
//! backtracking.
//!
//! Separate from `fuzz.rs` because it is a different kind of check. The
//! differential targets there compare answers against an oracle and are fast
//! enough to run on every `cargo test --workspace`; this one measures *time*, so
//! it costs roughly a second per suspicious pattern and is meaningless when the
//! machine is saturated by the rest of the suite.
//!
//! It is therefore off by default and enabled with `REGEXITY_GROWTH=1`, which
//! `sweep.sh` sets. See `src/growth.rs` for why the signal is a fitted exponent
//! rather than a duration, and why the search is over haystacks and not only
//! lengths.

use regexity_fuzz_tests::growth::{EXPONENT_LIMIT, Finding, probe};
use regexity_fuzz_tests::{all_cases, watchdog};

/// Whether the sweep runs at all.
///
/// Skipping by default rather than being marked `#[ignore]`: an ignored test is
/// invisible in the common run, whereas this prints why it did nothing, which is
/// the difference between a check someone knows to enable and one they forget
/// exists.
fn enabled() -> bool {
    std::env::var("REGEXITY_GROWTH").is_ok_and(|v| v != "0")
}

/// A ceiling on how many pooled cases are probed, so a deep pool does not turn
/// this into an unbounded run. Unset means all of them.
fn limit() -> usize {
    std::env::var("REGEXITY_GROWTH_CASES")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(usize::MAX)
}

/// Every pooled pattern, grown on its own worst haystack.
///
/// This is COR1's instrument. The pool includes the backtracking flavors, so
/// patterns carrying backreferences, lookaround and atomic groups are covered —
/// which matters because backreferences opt a pattern out of memoization
/// entirely, making them the residue most likely to still blow up.
#[test]
fn no_pattern_grows_faster_than_the_unanchored_floor() {
    if !enabled() {
        println!(
            "growth sweep skipped; set REGEXITY_GROWTH=1 to run it \
             (it measures wall time, so it wants a quiet machine)"
        );
        return;
    }
    watchdog::init();

    let cases = all_cases();
    assert!(!cases.is_empty(), "no cases compiled");
    let n = cases.len().min(limit());
    println!("growth sweep over {n} of {} pooled cases", cases.len());

    let findings: Vec<Finding> = cases.iter().take(n).filter_map(|c| probe(c)).collect();

    assert!(
        findings.is_empty(),
        "{} of {n} patterns grow faster than n^{EXPONENT_LIMIT:.1}:\n\n{}",
        findings.len(),
        findings
            .iter()
            .map(Finding::describe)
            .collect::<Vec<_>>()
            .join("\n")
    );
    println!("no case exceeded n^{EXPONENT_LIMIT:.1}");
}

/// The sweep is only worth anything if it can actually see a blowup, and a
/// sweep that reports nothing looks identical whether it is working or broken.
///
/// So this drives [`probe`] at a pattern known to be super-polynomial when its
/// memoization is removed, and asserts it is caught. `[abc]+(b*?b+)(_)(?:c*_?b+?)`
/// is the reduced form of the COR1 fuzz pattern; with the unbounded-loop bypass
/// removed from the memo gate it fits near n^4 on a run of `b`, and this test
/// fails without it — which is the sabotage demonstration for the sweep above.
///
/// It is deliberately *not* asserting a blowup today. The pattern is memoized
/// now, so what is pinned here is that the machinery reaches it at all: the seed
/// search picks the adversarial haystack, and enough points clear the noise
/// floor to fit an exponent. Those are the two ways this instrument can silently
/// stop working.
#[test]
fn the_sweep_reaches_the_pattern_that_motivated_it() {
    use regexity::regex;
    use regexity_fuzz_tests::{Case, snap};

    regex!(Motivating, r"[abc]+(b*?b+)(_)(?:c*_?b+?)");

    fn eval(s: &str) -> regexity_fuzz_tests::Snap {
        snap(&Motivating, s)
    }

    let case = Case {
        pattern: r"[abc]+(b*?b+)(_)(?:c*_?b+?)",
        dialect: "Pcre",
        unicode: true,
        case_insensitive: false,
        multi_line: false,
        dot_matches_new_line: false,
        swap_greed: false,
        eval,
        eval_unreduced: eval,
        eval_unheuristic: eval,
        forced_backend: None,
        complexity_bound: "Unspecified",
        per_byte_bound_proven: false,
    };

    // The seed search must find a character the pattern's loops overlap on.
    // `_` and the digits would each answer instantly.
    let seeds = regexity_fuzz_tests::growth::seeds(case.pattern);
    for c in ['a', 'b', 'c'] {
        assert!(
            seeds.contains(&c.to_string()),
            "the seed search does not consider {c:?}, which the pattern's loops all accept"
        );
    }

    // Memoized, it must not be reported.
    assert!(
        probe(&case).is_none(),
        "the motivating pattern is memoized and must no longer be super-polynomial"
    );
}

/// The sweep above is only worth running if it can see a blowup, and "no
/// findings" looks identical whether the instrument works or is broken. So this
/// hands it a pattern that genuinely is super-polynomial today.
///
/// `([ab]+)([ab]+)([ab]+)([ab]+)\1\2\3\4[ab]$` is four ambiguous unbounded loops whose
/// divisions are then checked against each other by backreference. The growth
/// schedule uses even lengths, which cannot satisfy its odd total width, while
/// every required byte is still present in a run of `b`; a required-byte guard
/// therefore cannot bypass the backtracking this test exists to detect.
///
/// Memoization cannot reach it. A backreference reads captured text, so failure
/// is not a function of `(vertex, position)`, and the liveness test that decides
/// memoization per point declines every candidate here because all three groups
/// are read after all three are captured. Growing the key with the capture slots
/// was measured and does not help: counting visits against distinct keys over
/// this pattern's whole search gives a collapse factor of exactly 1.00 at every
/// candidate point and every length, because each of the `O(n^3)` divisions
/// carries its own slot triple. The table would be all misses and would need
/// `O(n^3)` entries — 178 million of them at 256 bytes — to be so.
///
/// That measurement is why this is a *documented limitation* rather than an open
/// defect; see the Limitations section of `regexity`'s crate docs. This test's
/// job is unchanged and is now permanent: it is the standing proof that the
/// sweep can still see a blowup, which "no findings" otherwise cannot
/// distinguish from a broken instrument.
#[test]
fn the_sweep_catches_a_pattern_that_is_still_super_polynomial() {
    use regexity::regex;
    use regexity_fuzz_tests::{Case, snap};

    regex!(
        Quartic,
        r"([ab]+)([ab]+)([ab]+)([ab]+)\1\2\3\4[ab]$",
        dialect = Pcre
    );

    fn eval(s: &str) -> regexity_fuzz_tests::Snap {
        snap(&Quartic, s)
    }

    let case = Case {
        pattern: r"([ab]+)([ab]+)([ab]+)([ab]+)\1\2\3\4[ab]$",
        dialect: "Pcre",
        unicode: true,
        case_insensitive: false,
        multi_line: false,
        dot_matches_new_line: false,
        swap_greed: false,
        eval,
        eval_unreduced: eval,
        eval_unheuristic: eval,
        forced_backend: None,
        complexity_bound: "Unspecified",
        per_byte_bound_proven: false,
    };

    let finding = probe(&case).expect(
        "the sweep failed to catch a pattern measured at ~n^4; \
         either the instrument is broken or backreference memoization landed",
    );
    // Two verdicts are correct here and which one arrives depends on the build,
    // so the test accepts either rather than pinning the one release happens to
    // produce -- that is what used to make this test fail under `cargo test`.
    //
    // In release the schedule reaches 128 bytes, three points clear the noise
    // floor and the fit says n^4. In debug every measurement is some 16x more
    // expensive, so the schedule stops one doubling earlier, on the growth cap,
    // with two points and no fit. `probe` documents that case explicitly: no
    // exponent means the growth outran the instrument, which is worse than any
    // number it could have printed, not weaker.
    if let Some(exponent) = finding.exponent {
        assert!(
            exponent > EXPONENT_LIMIT,
            "reported n^{exponent} but the limit is n^{EXPONENT_LIMIT}"
        );
    } else {
        assert!(
            finding.samples.len() > 1,
            "a finding with no exponent must still carry its evidence"
        );
        let base = finding.samples[0].1;
        let last = finding.samples[finding.samples.len() - 1].1;
        assert!(
            last > base * 8.0,
            "no exponent, so the samples must show the growth that stopped the \
             schedule: {:?}",
            finding.samples
        );
    }
    // The report has to carry the haystack, or a finding cannot be reproduced.
    assert!(finding.describe().contains(&finding.seed));
}
