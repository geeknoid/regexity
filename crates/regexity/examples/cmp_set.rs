//! Compare `RegexSet` throughput against the `regex` crate's `RegexSet`.
//!
//! Run with `cargo run --release -p regexity --example cmp_set`.
//!
//! The cases below isolate where a compile-time set wins and where a combined
//! runtime automaton wins. `regex` compiles every pattern into one automaton and
//! answers in a single pass; `regexity` emits one straight-line matcher per
//! pattern plus a shared leading-literal prefilter, and packs the literal-poor
//! components that qualify into a single Shift-And pass.
//!
//! Three families, and all three must stay:
//!
//! - `literal-poor`, `inner-literal` and `mixed` are the shapes a real set has.
//! - `scale k=` is three positions wide and is *declined* by
//!   `MIN_PACKED_WIDTH`. It is the only case that catches a bad width gate --
//!   packing it regardless once measured 17x slower.
//! - `packed k=` is eight positions wide and does pack, so it measures the
//!   packed pass itself: flat in `k` until the 64-bit word overflows.

#![allow(
    missing_docs,
    reason = "example code: the generated set types are self-describing"
)]

use std::hint::black_box;
use std::time::{Duration, Instant};

use regexity::{RegexSet as _, regex_set};

/// The benchmark haystack, shared with the `sherlock` bench.
const HAYSTACK: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../regexity_benches/benches/sherlock/sherlock.txt"
));

/// Literal-poor and non-matching, so no prefilter applies and no component can
/// exit early: every matcher scans the whole haystack. Worst case for `regexity`.
const POOR: [&str; 5] = [
    r"\d{9}",
    r"[A-Z]{12}",
    r"[0-9][A-Z][0-9][A-Z][0-9][A-Z][0-9]",
    r"[aeiou]{8}",
    r"\s{20}",
];
regex_set!(
    Poor,
    [
        r"\d{9}",
        r"[A-Z]{12}",
        r"[0-9][A-Z][0-9][A-Z][0-9][A-Z][0-9]",
        r"[aeiou]{8}",
        r"\s{20}"
    ]
);

/// No *leading* literal, but every match must contain a long literal that is
/// absent. Each component's reverse inner-literal prefilter resolves this in
/// one SIMD pass.
const INNER: [&str; 5] = [
    r"\w+@\w+\.exampledomain",
    r"[A-Z][a-z]+ Zzyzxstreet",
    r"\d+ quibbleplex \d+",
    r"\w+ frobnicator\b",
    r"[a-z]+ wumpusdiscovery",
];
regex_set!(
    Inner,
    [
        r"\w+@\w+\.exampledomain",
        r"[A-Z][a-z]+ Zzyzxstreet",
        r"\d+ quibbleplex \d+",
        r"\w+ frobnicator\b",
        r"[a-z]+ wumpusdiscovery"
    ]
);

/// A realistic mix of literal-bearing and literal-poor patterns that do match.
const MIXED: [&str; 5] = [
    r"Sherlock Holmes",
    r"\w+ Watson",
    r"[A-Z][a-z]+ Street",
    r"\d{4}",
    r"\bmurder\b",
];
regex_set!(
    Mixed,
    [
        r"Sherlock Holmes",
        r"\w+ Watson",
        r"[A-Z][a-z]+ Street",
        r"\d{4}",
        r"\bmurder\b"
    ]
);

// ----- scaling in the number of literal-poor patterns ----------------------
//
// The cost of the per-component path is linear in `k`; the packed pass is not,
// until the word runs out. Every pattern here is three positions wide and has no
// filterable literal, so `k = 5` and `k = 20` pack completely (15 and 60 of 64
// positions) while `k = 50` needs 150 and only the first 21 fit -- the rest fall
// back to their own matchers. That cliff is the honest shape of this
// optimisation and is why it is reported rather than smoothed over.

const SCALE5: [&str; 5] = [
    r"[0-9][0-9][AB]",
    r"[0-9][0-9][AC]",
    r"[0-9][0-9][AD]",
    r"[0-9][0-9][AE]",
    r"[0-9][0-9][AF]",
];
regex_set!(
    Scale5,
    [
        r"[0-9][0-9][AB]",
        r"[0-9][0-9][AC]",
        r"[0-9][0-9][AD]",
        r"[0-9][0-9][AE]",
        r"[0-9][0-9][AF]"
    ]
);

const SCALE20: [&str; 20] = [
    r"[0-9][0-9][AB]",
    r"[0-9][0-9][AC]",
    r"[0-9][0-9][AD]",
    r"[0-9][0-9][AE]",
    r"[0-9][0-9][AF]",
    r"[0-9][0-9][AG]",
    r"[0-9][0-9][AH]",
    r"[0-9][0-9][AI]",
    r"[0-9][0-9][AJ]",
    r"[0-9][0-9][AK]",
    r"[0-9][0-9][AL]",
    r"[0-9][0-9][AM]",
    r"[0-9][0-9][AN]",
    r"[0-9][0-9][AO]",
    r"[0-9][0-9][AP]",
    r"[0-9][0-9][AQ]",
    r"[0-9][0-9][AR]",
    r"[0-9][0-9][AS]",
    r"[0-9][0-9][AT]",
    r"[0-9][0-9][AU]",
];
regex_set!(
    Scale20,
    [
        r"[0-9][0-9][AB]",
        r"[0-9][0-9][AC]",
        r"[0-9][0-9][AD]",
        r"[0-9][0-9][AE]",
        r"[0-9][0-9][AF]",
        r"[0-9][0-9][AG]",
        r"[0-9][0-9][AH]",
        r"[0-9][0-9][AI]",
        r"[0-9][0-9][AJ]",
        r"[0-9][0-9][AK]",
        r"[0-9][0-9][AL]",
        r"[0-9][0-9][AM]",
        r"[0-9][0-9][AN]",
        r"[0-9][0-9][AO]",
        r"[0-9][0-9][AP]",
        r"[0-9][0-9][AQ]",
        r"[0-9][0-9][AR]",
        r"[0-9][0-9][AS]",
        r"[0-9][0-9][AT]",
        r"[0-9][0-9][AU]"
    ]
);

const SCALE50: [&str; 50] = [
    r"[0-9][0-9][AB]",
    r"[0-9][0-9][AC]",
    r"[0-9][0-9][AD]",
    r"[0-9][0-9][AE]",
    r"[0-9][0-9][AF]",
    r"[0-9][0-9][AG]",
    r"[0-9][0-9][AH]",
    r"[0-9][0-9][AI]",
    r"[0-9][0-9][AJ]",
    r"[0-9][0-9][AK]",
    r"[0-9][0-9][AL]",
    r"[0-9][0-9][AM]",
    r"[0-9][0-9][AN]",
    r"[0-9][0-9][AO]",
    r"[0-9][0-9][AP]",
    r"[0-9][0-9][AQ]",
    r"[0-9][0-9][AR]",
    r"[0-9][0-9][AS]",
    r"[0-9][0-9][AT]",
    r"[0-9][0-9][AU]",
    r"[0-9][0-9][AV]",
    r"[0-9][0-9][AW]",
    r"[0-9][0-9][AX]",
    r"[0-9][0-9][AY]",
    r"[0-9][0-9][AZ]",
    r"[0-9][0-9][BC]",
    r"[0-9][0-9][BD]",
    r"[0-9][0-9][BE]",
    r"[0-9][0-9][BF]",
    r"[0-9][0-9][BG]",
    r"[0-9][0-9][BH]",
    r"[0-9][0-9][BI]",
    r"[0-9][0-9][BJ]",
    r"[0-9][0-9][BK]",
    r"[0-9][0-9][BL]",
    r"[0-9][0-9][BM]",
    r"[0-9][0-9][BN]",
    r"[0-9][0-9][BO]",
    r"[0-9][0-9][BP]",
    r"[0-9][0-9][BQ]",
    r"[0-9][0-9][BR]",
    r"[0-9][0-9][BS]",
    r"[0-9][0-9][BT]",
    r"[0-9][0-9][BU]",
    r"[0-9][0-9][BV]",
    r"[0-9][0-9][BW]",
    r"[0-9][0-9][BX]",
    r"[0-9][0-9][BY]",
    r"[0-9][0-9][BZ]",
    r"[0-9][0-9][CD]",
];
regex_set!(
    Scale50,
    [
        r"[0-9][0-9][AB]",
        r"[0-9][0-9][AC]",
        r"[0-9][0-9][AD]",
        r"[0-9][0-9][AE]",
        r"[0-9][0-9][AF]",
        r"[0-9][0-9][AG]",
        r"[0-9][0-9][AH]",
        r"[0-9][0-9][AI]",
        r"[0-9][0-9][AJ]",
        r"[0-9][0-9][AK]",
        r"[0-9][0-9][AL]",
        r"[0-9][0-9][AM]",
        r"[0-9][0-9][AN]",
        r"[0-9][0-9][AO]",
        r"[0-9][0-9][AP]",
        r"[0-9][0-9][AQ]",
        r"[0-9][0-9][AR]",
        r"[0-9][0-9][AS]",
        r"[0-9][0-9][AT]",
        r"[0-9][0-9][AU]",
        r"[0-9][0-9][AV]",
        r"[0-9][0-9][AW]",
        r"[0-9][0-9][AX]",
        r"[0-9][0-9][AY]",
        r"[0-9][0-9][AZ]",
        r"[0-9][0-9][BC]",
        r"[0-9][0-9][BD]",
        r"[0-9][0-9][BE]",
        r"[0-9][0-9][BF]",
        r"[0-9][0-9][BG]",
        r"[0-9][0-9][BH]",
        r"[0-9][0-9][BI]",
        r"[0-9][0-9][BJ]",
        r"[0-9][0-9][BK]",
        r"[0-9][0-9][BL]",
        r"[0-9][0-9][BM]",
        r"[0-9][0-9][BN]",
        r"[0-9][0-9][BO]",
        r"[0-9][0-9][BP]",
        r"[0-9][0-9][BQ]",
        r"[0-9][0-9][BR]",
        r"[0-9][0-9][BS]",
        r"[0-9][0-9][BT]",
        r"[0-9][0-9][BU]",
        r"[0-9][0-9][BV]",
        r"[0-9][0-9][BW]",
        r"[0-9][0-9][BX]",
        r"[0-9][0-9][BY]",
        r"[0-9][0-9][BZ]",
        r"[0-9][0-9][CD]"
    ]
);

// ----- scaling in the number of patterns that actually pack ----------------
//
// Every pattern here is eight positions wide, past `MIN_PACKED_WIDTH`, so these
// measure the packed pass itself rather than the width gate. Eight of them fill
// the 64-bit word exactly; at k = 16 only the first eight fit and the other
// eight fall back to their own matchers, which is the `MAX_PACKED_STATES` cliff
// made visible. None of them matches the haystack, so the reported time is the
// whole scan with no early exit.

const PACKED2: [&str; 2] = [
    r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AB]",
    r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AC]",
];
regex_set!(
    Packed2,
    [
        r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AB]",
        r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AC]"
    ]
);

const PACKED8: [&str; 8] = [
    r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AB]",
    r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AC]",
    r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AD]",
    r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AE]",
    r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AF]",
    r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AG]",
    r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AH]",
    r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AI]",
];
regex_set!(
    Packed8,
    [
        r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AB]",
        r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AC]",
        r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AD]",
        r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AE]",
        r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AF]",
        r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AG]",
        r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AH]",
        r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AI]"
    ]
);

const PACKED16: [&str; 16] = [
    r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AB]",
    r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AC]",
    r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AD]",
    r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AE]",
    r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AF]",
    r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AG]",
    r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AH]",
    r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AI]",
    r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AJ]",
    r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AK]",
    r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AL]",
    r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AM]",
    r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AN]",
    r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AO]",
    r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AP]",
    r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AQ]",
];
regex_set!(
    Packed16,
    [
        r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AB]",
        r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AC]",
        r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AD]",
        r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AE]",
        r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AF]",
        r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AG]",
        r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AH]",
        r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AI]",
        r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AJ]",
        r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AK]",
        r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AL]",
        r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AM]",
        r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AN]",
        r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AO]",
        r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AP]",
        r"[0-9][0-9][0-9][0-9][0-9][0-9][0-9][AQ]"
    ]
);

/// Median per-iteration time over `n` runs, after a short warm-up.
fn time(n: u32, mut f: impl FnMut() -> usize) -> Duration {
    for _ in 0..3 {
        black_box(f());
    }
    let start = Instant::now();
    for _ in 0..n {
        black_box(f());
    }
    start.elapsed() / n
}

fn report(name: &str, patterns: &[&str], matches: fn(&str) -> usize, is_match: fn(&str) -> usize) {
    let oracle = regex::RegexSet::new(patterns).expect("oracle set should build");
    for (op, ours, theirs) in [
        (
            "matches",
            time(50, || matches(HAYSTACK)),
            time(50, || oracle.matches(HAYSTACK).into_iter().count()),
        ),
        (
            "is_match",
            time(50, || is_match(HAYSTACK)),
            time(50, || usize::from(oracle.is_match(HAYSTACK))),
        ),
    ] {
        let ratio = ours.as_secs_f64() / theirs.as_secs_f64();
        println!(
            "{name:>13} {op:>9}: regexity {ours:>10.2?}   regex {theirs:>10.2?}   {ratio:.2}x"
        );
    }
}

fn main() {
    println!("ratio < 1 means regexity is faster\n");
    report(
        "literal-poor",
        &POOR,
        |h| Poor.matches(h).iter().count(),
        |h| usize::from(Poor.is_match(h)),
    );
    report(
        "inner-literal",
        &INNER,
        |h| Inner.matches(h).iter().count(),
        |h| usize::from(Inner.is_match(h)),
    );
    report(
        "mixed",
        &MIXED,
        |h| Mixed.matches(h).iter().count(),
        |h| usize::from(Mixed.is_match(h)),
    );
    println!();
    report(
        "scale k=5",
        &SCALE5,
        |h| Scale5.matches(h).iter().count(),
        |h| usize::from(Scale5.is_match(h)),
    );
    report(
        "scale k=20",
        &SCALE20,
        |h| Scale20.matches(h).iter().count(),
        |h| usize::from(Scale20.is_match(h)),
    );
    report(
        "scale k=50",
        &SCALE50,
        |h| Scale50.matches(h).iter().count(),
        |h| usize::from(Scale50.is_match(h)),
    );
    println!();
    report(
        "packed k=2",
        &PACKED2,
        |h| Packed2.matches(h).iter().count(),
        |h| usize::from(Packed2.is_match(h)),
    );
    report(
        "packed k=8",
        &PACKED8,
        |h| Packed8.matches(h).iter().count(),
        |h| usize::from(Packed8.is_match(h)),
    );
    report(
        "packed k=16",
        &PACKED16,
        |h| Packed16.matches(h).iter().count(),
        |h| usize::from(Packed16.is_match(h)),
    );
}
