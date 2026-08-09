//! Properties of the *pattern pool derivation*, checked without compiling or
//! running a single matcher.
//!
//! The generator is included directly rather than reached through the library,
//! because the library's pools are frozen at build time into whatever
//! `REGEXITY_FUZZ_SEED` happened to be set to. These tests need to vary the seed,
//! which only the generator can do.

#![allow(
    dead_code,
    reason = "gen.rs is shared with build.rs, which uses more of it"
)]
#![allow(
    missing_docs,
    clippy::must_use_candidate,
    clippy::doc_markdown,
    clippy::cast_possible_truncation,
    clippy::match_same_arms,
    clippy::struct_excessive_bools,
    missing_debug_implementations,
    reason = "shared pattern generator, not published API"
)]

use std::collections::HashSet;

include!("../gen.rs");

/// How many patterns each synthetic pool draws. Large enough that an overlap of
/// the kind this guards against would be unmissable, small enough to stay fast.
const POOL: usize = 200;

fn pool(seed: u64, flavor: Flavor) -> Vec<String> {
    let mut rng = pool_stream(seed, flavor);
    (0..POOL)
        .map(|_| {
            let p = gen_pattern(&mut rng, flavor);
            let o = FOpts::sample(&mut rng);
            format!("{p}|{o:?}")
        })
        .collect()
}

fn overlap(a: &[String], b: &[String]) -> usize {
    let a: HashSet<&String> = a.iter().collect();
    b.iter().filter(|p| a.contains(p)).count()
}

/// The regression that would have caught the original defect.
///
/// Patterns were keyed on `seed.wrapping_add(index)`, making seed and index
/// interchangeable: the pool was a sliding window over one global sequence, so
/// `SEED=7` shared all but six of `SEED=1`'s 120 patterns. Anyone who bumped the
/// seed by a small number and saw no new findings had learned nothing.
///
/// The bar here is deliberately not "zero overlap": the generator draws from a
/// small alphabet under tight budgets, so short patterns such as `a` recur
/// across independent streams by chance. What must not happen is *systematic*
/// sharing.
#[test]
fn nearby_seeds_give_independent_pools() {
    for flavor in [
        Flavor::RegexCompatible,
        Flavor::Backtracking,
        Flavor::JavaScript,
        Flavor::Python,
    ] {
        let base = pool(1, flavor);
        for seed in 2..=8 {
            let other = pool(seed, flavor);
            let shared = overlap(&base, &other);
            assert!(
                shared * 10 < POOL,
                "{flavor:?}: seeds 1 and {seed} share {shared} of {POOL} patterns; \
                 the seed is not being mixed into the stream"
            );
        }
    }
}

/// The four pools must not be four views of the same stream either.
#[test]
fn flavors_give_independent_pools() {
    let flavors = [
        Flavor::RegexCompatible,
        Flavor::Backtracking,
        Flavor::JavaScript,
        Flavor::Python,
        Flavor::DotNet,
    ];
    for (i, a) in flavors.iter().enumerate() {
        for b in &flavors[i + 1..] {
            let shared = overlap(&pool(1, *a), &pool(1, *b));
            assert!(
                shared * 4 < POOL,
                "{a:?} and {b:?} share {shared} of {POOL} patterns"
            );
        }
    }
}

/// Growing the pool must extend it, not shift it.
///
/// This is what makes `REGEXITY_FUZZ_PATTERNS` a genuine superset by
/// construction: a failure reported at index `k` in a deep sweep is the same
/// case at index `k` in a shallow one, so it stays reproducible without
/// reproducing the whole sweep.
#[test]
fn a_larger_pool_is_a_superset() {
    let mut rng = pool_stream(1, Flavor::RegexCompatible);
    let short: Vec<String> = (0..50)
        .map(|_| gen_pattern(&mut rng, Flavor::RegexCompatible))
        .collect();

    let mut rng = pool_stream(1, Flavor::RegexCompatible);
    let long: Vec<String> = (0..POOL)
        .map(|_| gen_pattern(&mut rng, Flavor::RegexCompatible))
        .collect();

    assert_eq!(short.as_slice(), &long[..short.len()]);
}

/// The stream is reproducible, which is the whole basis for reporting a seed.
#[test]
fn a_seed_reproduces_its_pool() {
    assert_eq!(
        pool(42, Flavor::Backtracking),
        pool(42, Flavor::Backtracking)
    );
}

/// The rotation `sweep.sh` performs must actually rotate.
///
/// The script seeds from `date -u +%Y%m%d`, so consecutive runs differ by one --
/// but as large numbers (20260810, 20260811) rather than the small ones
/// [`nearby_seeds_give_independent_pools`] covers. A hash that avalanched well
/// for small seeds but, say, dropped the high bits would leave every day of a
/// month sharing a pool, which is precisely the defect that made the original
/// `seed + index` keying useless.
///
/// Month and year boundaries are included because the date encoding jumps
/// there: 20260831 to 20260901 is a step of 70, and 20261231 to 20270101 a step
/// of 8870.
#[test]
fn consecutive_daily_seeds_give_independent_pools() {
    for (a, b) in [
        (20_260_810u64, 20_260_811u64),
        (20_260_831, 20_260_901),
        (20_261_231, 20_270_101),
        (20_260_101, 20_270_101),
    ] {
        for flavor in [Flavor::RegexCompatible, Flavor::Backtracking] {
            let shared = overlap(&pool(a, flavor), &pool(b, flavor));
            assert!(
                shared * 10 < POOL,
                "{flavor:?}: date seeds {a} and {b} share {shared} of {POOL} patterns; \
                 the daily rotation in sweep.sh would be a no-op"
            );
        }
    }
}

/// `is_bounded_only` is the gate that decides whether the generator may nest a
/// quantifier, so it carries two obligations at once: it must keep admitting the
/// bounded shapes the reduce oracle needs, and it must keep rejecting the
/// exponential ones the watchdog exists to catch. Both directions are pinned,
/// because a predicate that simply returned `true` would satisfy the first.
#[test]
fn bounded_nesting_is_admitted_and_unbounded_nesting_is_not() {
    // Bounded: safe to wrap, and the only route to loop-over-loop in `reduce.rs`.
    for atom in [
        "(?:ab){2}",
        "(?:ab){1,2}",
        "(?:a{2}b{3}){4}",
        "(?:ab){2,3}+", // possessive marker on a bounded repeat
        "(?:ab){2,3}?", // lazy marker on a bounded repeat
        "(?:a?)",       // `?` is bounded
        "(?:abc)",
        "(?:[*+|]{2})", // metacharacters are literals inside a class
        r"(?:a\+b){2}", // an escaped `+` is a literal
    ] {
        assert!(
            bounded_repeats(atom).is_some(),
            "should be admitted: {atom}"
        );
    }

    // The count, not just the verdict, decides how deep a stack may get.
    assert_eq!(bounded_repeats("(?:abc)"), Some(0));
    assert_eq!(bounded_repeats("(?:ab){2}"), Some(1));
    assert_eq!(bounded_repeats("(?:a{2}b{3}){4}"), Some(3));

    // Unbounded or alternating: the documented backtracking recipes.
    for atom in [
        // The `+` here quantifies a Unicode class; the `}` before it closes
        // `\p{Ll}`, not a repeat. Misreading it as a possessive marker let
        // `(?:\p{Ll}+){1,3}` through, which ran for 30 s on 200 bytes.
        r"(?:\p{Ll}+)",
        r"(?:\p{Ll}{2,})",
        "(?:a+)",
        "(?:a*)",
        "(?:a{2,})",
        "(?:a|a)",
        "(?:ab)+",
        "(?:ab)*",
        "(?:a{1,2}|b)",
        "(?:[abc]+)",
        r"(?:a\]b+)", // the class closed before the `+`
    ] {
        assert!(
            bounded_repeats(atom).is_none(),
            "should be rejected: {atom}"
        );
    }
}

/// The guard that consumes the predicate must actually let a nested bounded
/// repeat out of the generator. Before this, `gen_quantified` also matched `{`,
/// which made `(?:X{c,d}){a,b}` unreachable and hid a real reduce defect.
#[test]
fn the_generator_emits_a_nested_bounded_repeat() {
    let mut found = None;
    'outer: for seed in 0..40u64 {
        for flavor in [
            Flavor::RegexCompatible,
            Flavor::Backtracking,
            Flavor::JavaScript,
            Flavor::Python,
        ] {
            let mut rng = pool_stream(seed, flavor);
            for _ in 0..400 {
                let p = gen_pattern(&mut rng, flavor);
                // A `}` followed by a `{` is a repeat applied to something that
                // already ends in one -- the loop-over-loop shape.
                if let Some(close) = p.find('}')
                    && (p[close..].contains("){") || p[close..].contains("}{"))
                {
                    found = Some(p);
                    break 'outer;
                }
            }
        }
    }
    assert!(
        found.is_some(),
        "no nested bounded repeat in 40 seeds x 4 flavors x 400 patterns; \
         the quantifier guard has closed over the shape again"
    );
}

/// No generated pattern may exceed its unbounded-quantifier allowance.
///
/// This is a *cost* bound, not a correctness one, and it is what keeps the pool
/// safe to re-draw: the nightly sweep varies the seed daily, so a generator that
/// can occasionally emit a superlinear pattern does not fail rarely, it fails on
/// a schedule. Counting is structural for the same reason `bounded_repeats` is —
/// `*` and `+` are literals inside a character class, and a `+` after `}` is a
/// possessive marker.
#[test]
fn no_pattern_exceeds_its_unbounded_quantifier_allowance() {
    let mut worst = (0usize, String::new());
    for seed in 0..25u64 {
        for flavor in [
            Flavor::RegexCompatible,
            Flavor::Backtracking,
            Flavor::JavaScript,
            Flavor::Python,
        ] {
            let mut rng = pool_stream(seed, flavor);
            for _ in 0..300 {
                let p = gen_pattern(&mut rng, flavor);
                let n = scan_quantifiers(&p).unbounded;
                if n > worst.0 {
                    worst = (n, p);
                }
            }
        }
    }
    assert!(
        worst.0 <= MAX_UNBOUNDED,
        "pattern uses {} unbounded quantifiers, allowance is {MAX_UNBOUNDED}: {:?}",
        worst.0,
        worst.1
    );
    // Non-vacuity: the generator must still be *using* the allowance, or this
    // test would pass just as well against a generator that emits no `*`/`+`.
    assert_eq!(
        worst.0, MAX_UNBOUNDED,
        "no pattern reached the allowance; unbounded quantifiers have stopped \
         being generated and this bound is no longer measuring anything"
    );
}

/// Whether `p` has the shape that hid a wrong answer for as long as this fuzzer
/// has existed: an alternation, an unbounded loop over a character one of the
/// alternation's branches can also end with, and a plain literal tail.
///
/// The overlap is the part that matters. Without it the loop and the alternation
/// never compete for the same character, and a backward walk that refuses to
/// backtrack into the loop still finds the match.
///
/// Scanning is deliberately shallow -- one group, then a quantified single
/// character, then one trailing literal -- because it only has to recognize the
/// family, not parse the language. A pattern it declines may still be
/// interesting; a pattern it accepts definitely is.
fn has_overlapping_alternation_loop_literal(p: &str) -> bool {
    let Some(open) = p.find("(?:").or_else(|| p.find('(')) else {
        return false;
    };
    let body_start = open + if p[open..].starts_with("(?:") { 3 } else { 1 };
    let Some(close) = p[body_start..].find(')').map(|i| body_start + i) else {
        return false;
    };
    let body = &p[body_start..close];
    if !body.contains('|') || !body.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'|') {
        return false;
    }

    // A single character, an unbounded quantifier, then exactly one more byte:
    // the literal tail.
    let rest = &p.as_bytes()[close + 1..];
    let [unit, b'*' | b'+', tail] = rest else {
        return false;
    };
    unit.is_ascii_alphanumeric()
        && body.contains(char::from(*unit))
        && !b"*+?{}()[]|.\\^$".contains(tail)
}

/// The pool must carry the [`has_overlapping_alternation_loop_literal`] shape
/// outright rather than hope to sample it.
///
/// `(?:z|cc)c+_` on `"ccc_"` returned `false` where every other engine returns
/// `true`, and no run of this fuzzer -- of any seed, in any flavor -- ever
/// produced it. The conjunction is simply too narrow for a sampler over a
/// four-character alphabet, so the shape is carried as a fixed pattern and this
/// test pins that it stays carried.
#[test]
fn every_pool_carries_the_backward_prefilter_shape() {
    for flavor in [
        Flavor::RegexCompatible,
        Flavor::Backtracking,
        Flavor::JavaScript,
        Flavor::Python,
        Flavor::DotNet,
    ] {
        assert!(
            fixed_patterns(flavor)
                .iter()
                .any(|p| has_overlapping_alternation_loop_literal(p)),
            "{flavor:?} carries no alternation/unbounded-loop/literal-tail pattern; \
             the shape that produced a silent wrong answer is unreachable again"
        );
    }
}

/// Non-vacuity for the scan above: it must accept the shape it is named for and
/// decline each of the three properties' absence, or the guarantee it underwrites
/// is that a constant `false` is never generated.
#[test]
fn the_backward_prefilter_shape_scan_needs_all_three_properties() {
    for p in ["(?:z|cc)c+_", "(?:zz|cc)c*_", "(z|cc)c+x"] {
        assert!(
            has_overlapping_alternation_loop_literal(p),
            "should match: {p}"
        );
    }
    for p in [
        "(?:z|cc)c_",  // bounded: no loop
        "(?:z|cc)c+.", // not a literal tail
        "(?:z|zz)c+_", // no overlap between the loop and the alternation
        "(?:cc)c+_",   // no alternation
        "cc+_",        // no group at all
    ] {
        assert!(
            !has_overlapping_alternation_loop_literal(p),
            "should not match: {p}"
        );
    }
}

/// Every flavor, and the shapes its pool must and must not contain: non-ASCII
/// literals, flag-scoped groups `(?i:...)`, and scoped inline flags `((?i)...)`.
///
/// Written out here rather than read back from `Flavor`'s own predicates, and
/// that is the whole design of these tests. An assertion phrased as `if
/// flavor.has_non_ascii_literals() { ... }` is not a test of the gate, it is a
/// restatement of it: flipping the gate flips the expectation along with it and
/// the suite stays green. This table is a second, independent statement of what
/// each pool is for, so a change to either side has to be justified against the
/// other.
///
/// The `false` entries are the load-bearing ones. JavaScript and Java run with
/// `unicode = false` against oracles that still fold non-ASCII, so a non-ASCII
/// literal there reports the pool's own option mapping as a regexity
/// difference; Node 22 rejects `(?i:a)` outright; and a mid-pattern `(?i)` is
/// unportable enough that only the three engines that agree about its scope
/// generate one.
const SHAPES: &[(Flavor, bool, bool, bool)] = &[
    (Flavor::RegexCompatible, true, true, true),
    (Flavor::Backtracking, true, true, true),
    (Flavor::JavaScript, false, false, false),
    (Flavor::Python, true, true, false),
    (Flavor::DotNet, true, true, true),
    (Flavor::Java, false, true, false),
];

/// Draw a wide sample of one flavor's patterns, across seeds.
fn wide_sample(flavor: Flavor) -> Vec<String> {
    let mut out = Vec::new();
    for seed in 0..20u64 {
        let mut rng = pool_stream(seed, flavor);
        for _ in 0..400 {
            out.push(gen_pattern(&mut rng, flavor));
        }
    }
    out
}

/// The generator's predicates must say what [`SHAPES`] says.
///
/// The predicates carry the reasoning -- which oracle can compare which shape --
/// and the table carries the conclusion. Checking them against each other is
/// what makes the three coverage tests below meaningful: without this, a flipped
/// gate would silently narrow the pattern space, and with it, a flipped gate
/// fails here first and by name.
#[test]
fn the_generator_gates_match_the_shape_table() {
    for &(flavor, non_ascii, flag_group, flag_span) in SHAPES {
        assert_eq!(
            flavor.has_non_ascii_literals(),
            non_ascii,
            "{flavor:?}: non-ASCII literal support disagrees with SHAPES"
        );
        assert_eq!(
            flavor.has_inline_flag_groups(),
            flag_group,
            "{flavor:?}: flag-scoped group support disagrees with SHAPES"
        );
        assert_eq!(
            flavor.has_scoped_flag_spans(),
            flag_span,
            "{flavor:?}: scoped inline flag support disagrees with SHAPES"
        );
    }
}

/// The non-ASCII alphabet must actually be non-ASCII, and each character must
/// be one half of a *clean* case pair.
///
/// This is the guard on the selection criterion the alphabet was chosen by. A
/// pair that is 1:1 in simple folding but not in full folding (`ss`), or that
/// JavaScript's `Canonicalize` maps somewhere else (dotless i, the Kelvin sign),
/// turns a differential finding into an argument about which engine is right.
/// Any future addition has to clear the same bar, and if someone quietly narrows
/// the alphabet back to ASCII to make a failure go away, this fails first.
#[test]
fn the_non_ascii_alphabet_is_a_clean_case_pair() {
    assert!(
        !LITERALS_NON_ASCII.is_empty(),
        "the non-ASCII alphabet is empty; the `(?i)` + non-ASCII combination \
         that the expand_case_variants defect needed is unreachable again"
    );
    for lit in LITERALS_NON_ASCII {
        let mut chars = lit.chars();
        let c = chars.next().expect("literal is not empty");
        assert!(chars.next().is_none(), "{lit:?} is not a single character");
        assert!(!c.is_ascii(), "{c:?} is ASCII; it belongs in LITERALS");
        let up: Vec<char> = c.to_uppercase().collect();
        let down: Vec<char> = c.to_lowercase().collect();
        assert_eq!(up.len(), 1, "{c:?} upper-cases to more than one character");
        assert_eq!(
            down.len(),
            1,
            "{c:?} lower-cases to more than one character"
        );
        assert_eq!(
            down[0].to_uppercase().next(),
            Some(up[0]),
            "{c:?} does not round-trip through its case pair"
        );
    }
}

/// A non-ASCII literal must reach the pools that can compare one, and must stay
/// out of the pools that cannot.
///
/// Both halves matter. The first is the coverage the `expand_case_variants`
/// defect escaped through -- 35% of pools are case-insensitive, but with an
/// ASCII-only alphabet `(?i)` never met a character whose folding is
/// interesting. The second is the reason the shape is gated at all.
#[test]
fn a_non_ascii_literal_reaches_exactly_the_flavors_that_can_compare_one() {
    for &(flavor, want, _, _) in SHAPES {
        let sample = wide_sample(flavor);
        let hit = sample
            .iter()
            .find(|p| LITERALS_NON_ASCII.iter().any(|l| p.contains(*l)));
        assert_eq!(
            hit.is_some(),
            want,
            "{flavor:?}: SHAPES says non-ASCII literals are {want}, but in {} \
             patterns the pool {}",
            sample.len(),
            hit.map_or_else(|| "drew none".to_string(), |p| format!("drew {p:?}"))
        );
    }
}

/// A flag-scoped group must reach the pools whose oracle parses one.
///
/// Node 22 -- the version CI installs -- rejects `(?i:a)` outright, so the
/// JavaScript pool must never emit one; every other engine here accepts it.
#[test]
fn a_flag_scoped_group_reaches_exactly_the_flavors_that_parse_one() {
    for &(flavor, _, want, _) in SHAPES {
        let sample = wide_sample(flavor);
        let hit = sample
            .iter()
            .find(|p| p.contains("(?i:") || p.contains("(?-i:"));
        assert_eq!(
            hit.is_some(),
            want,
            "{flavor:?}: SHAPES says flag-scoped groups are {want}, but the pool {}",
            hit.map_or_else(|| "emits none".to_string(), |p| format!("emits {p:?}"))
        );
    }
}

/// An inline `(?i)` must reach the pools whose engines agree about its scope,
/// and it must always be written *inside* a group.
///
/// The second half is the point. The closed inline-flag-leak defect was that
/// `((?i)a)b` folded the `b` as well, and it took a hand-written case to find
/// because the generator only ever set flags on the builder. A generated `(?i)`
/// that sat at the top level would not exercise the scope boundary at all --
/// there would be nothing outside the span for the flag to leak into -- so a
/// bare one is as bad as none.
#[test]
fn an_inline_flag_is_always_confined_to_a_group() {
    for &(flavor, _, _, want) in SHAPES {
        let sample = wide_sample(flavor);
        let mut scoped = 0usize;
        for p in &sample {
            for (i, _) in p.match_indices("(?i)").chain(p.match_indices("(?-i)")) {
                assert!(
                    i > 0 && p.as_bytes()[i - 1] == b'(',
                    "{flavor:?}: {p:?} opens an inline flag at {i} that is not \
                     confined to a group; its scope reaches the whole pattern \
                     and the boundary goes untested"
                );
                scoped += 1;
            }
        }
        assert_eq!(
            scoped > 0,
            want,
            "{flavor:?}: SHAPES says scoped inline flags are {want}, but the \
             pool emitted {scoped}"
        );
    }
}
