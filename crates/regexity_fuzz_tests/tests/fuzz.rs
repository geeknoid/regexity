//! Bolero-driven differential fuzz targets.
//!
//! Bolero generates `(pattern_index, haystack)` pairs. The index selects one of
//! the patterns `build.rs` compiled into real `regexity` matchers, so the fuzzer
//! explores the joint pattern × haystack space even though the pattern axis is
//! fixed at build time.
//!
//! Under plain `cargo test` these run as bounded property tests, which keeps
//! them cheap enough for `cargo test --workspace`. Under
//! `cargo bolero test --package regexity_fuzz_tests <target>` the same bodies run with
//! coverage-guided mutation and shrinking.

#![allow(
    clippy::panic,
    reason = "a differential mismatch is reported by panicking with the report"
)]

use std::env;

use bolero::check;
use regexity_fuzz_tests::external::{self, Engine};
use regexity_fuzz_tests::{
    BYTE_BACKEND_FORCE_CASES, BYTE_CASES, Checked, DOTNET_CASES, FANCY_CASES,
    FULL_BACKEND_FORCE_CASES, FULL_NFA_FORCE_CASES, FULL_ONEPASS_FORCE_CASES, JAVA_CASES, JS_CASES,
    MAX_HAYSTACK_EXTERNAL, MAX_HAYSTACK_LONG, NARROW_LANES, PY_CASES, REGEX_CASES, RTL_CASES,
    WIDE_LANES, all_cases, byte_oracles_available, check_backend_force, check_byte_backend_force,
    check_bytes, check_bytes_reduce, check_fancy, check_heuristics, check_reduce, check_reduce_to,
    check_regex, check_regex_to, check_rtl_reduce, exclusion::Exclusion, project,
    snap_of_regex_case, watchdog,
};

/// Bolero's own recursion bound for generated values. Independent of the pattern
/// generator's bounds, but the same principle: never let generation run away.
const MAX_GEN_DEPTH: usize = 4;

/// Iterations per target under plain `cargo test`.
///
/// This bound is what keeps `cargo test --workspace` viable: each iteration runs
/// two engines over a haystack that is *designed* to match, so the work per
/// iteration is real. Without a cap the property engine runs until its own time
/// budget expires, which pushed a single `cargo test -p regexity_fuzz_tests` past ten
/// minutes.
///
/// It is ignored under `cargo bolero test`, where the fuzzing engine runs until
/// *it* is told to stop — so raising coverage is a matter of running the fuzzer,
/// not of slowing down everyone's test suite. Override with
/// `BOLERO_RANDOM_ITERATIONS` for a longer local property run.
fn iterations() -> usize {
    env::var("BOLERO_RANDOM_ITERATIONS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(2_000)
}

#[test]
fn differential_against_regex() {
    watchdog::init();
    assert!(
        !REGEX_CASES.is_empty(),
        "no regex-compatible cases compiled"
    );

    check!()
        .with_type::<(usize, String)>()
        .with_max_depth(MAX_GEN_DEPTH)
        .with_iterations(iterations())
        .for_each(|(idx, haystack)| {
            let haystack = project(haystack);
            if let Err(report) = check_regex(idx % REGEX_CASES.len(), &haystack) {
                panic!("{report}");
            }
        });
}

/// Every pattern accepted into the full Rust-oracle pool, forced through the
/// generated Pike backend, must agree with `regex` across the complete public
/// operation snapshot.
#[test]
fn differential_forced_nfa_against_regex() {
    watchdog::init();
    assert_eq!(
        FULL_NFA_FORCE_CASES.len(),
        REGEX_CASES.len(),
        "every Rust-oracle case must have a forced-NFA twin"
    );

    check!()
        .with_type::<(usize, String)>()
        .with_max_depth(MAX_GEN_DEPTH)
        .with_iterations(iterations())
        .for_each(|(idx, haystack)| {
            let haystack = project(haystack);
            let case = &FULL_NFA_FORCE_CASES[idx % FULL_NFA_FORCE_CASES.len()];
            if let Err(report) = check_backend_force(case, &haystack) {
                panic!("{report}");
            }
        });
}

/// Every one-pass-eligible pattern in the generated Rust-oracle corpus must
/// agree with `regex` across the complete public operation snapshot.
#[test]
fn differential_forced_onepass_against_regex() {
    watchdog::init();
    assert!(
        !FULL_ONEPASS_FORCE_CASES.is_empty(),
        "the Rust-oracle corpus contained no one-pass-eligible patterns"
    );

    check!()
        .with_type::<(usize, String)>()
        .with_max_depth(MAX_GEN_DEPTH)
        .with_iterations(iterations())
        .for_each(|(idx, haystack)| {
            let haystack = project(haystack);
            let case = &FULL_ONEPASS_FORCE_CASES[idx % FULL_ONEPASS_FORCE_CASES.len()];
            if let Err(report) = check_backend_force(case, &haystack) {
                panic!("{report}");
            }
        });
}

/// Every eligible forced backend across the entire generated Rust-oracle corpus
/// must agree with `regex` across the complete public operation snapshot.
#[test]
fn differential_forced_all_backends_against_regex() {
    watchdog::init();
    assert!(
        !FULL_BACKEND_FORCE_CASES.is_empty(),
        "the Rust-oracle corpus contained no forced-backend cases"
    );

    check!()
        .with_type::<(usize, String)>()
        .with_max_depth(MAX_GEN_DEPTH)
        .with_iterations(iterations())
        .for_each(|(idx, haystack)| {
            let haystack = project(haystack);
            let case = &FULL_BACKEND_FORCE_CASES[idx % FULL_BACKEND_FORCE_CASES.len()];
            if let Err(report) = check_backend_force(case, &haystack) {
                panic!("{report}");
            }
        });
}

/// Every eligible forced byte-mode backend across the generated byte corpus
/// must agree with `regex::bytes::Regex`, including on raw invalid UTF-8 bytes.
#[test]
fn differential_forced_byte_backends_against_regex() {
    watchdog::init();
    assert!(
        !BYTE_BACKEND_FORCE_CASES.is_empty(),
        "the byte corpus contained no forced-backend cases"
    );

    check!()
        .with_type::<(usize, Vec<u8>)>()
        .with_max_depth(MAX_GEN_DEPTH)
        .with_iterations(iterations())
        .for_each(|(idx, haystack)| {
            let case = &BYTE_BACKEND_FORCE_CASES[idx % BYTE_BACKEND_FORCE_CASES.len()];
            if let Err(report) = check_byte_backend_force(case, haystack) {
                panic!("{report}");
            }
        });
}

/// Every generated pattern, compiled with and without the AST reduction pass,
/// must agree on spans and captures.
///
/// `reduce.rs` rewrites the AST on every compilation — merging branches into
/// classes, factoring prefixes, collapsing quantifiers, making loops atomic —
/// and several of those rewrites are unsound in general, guarded by
/// hand-written side conditions (`contains_capture`, `contains_backref`,
/// `content_disjoint_from_following`). A bug in one of those *gates* silently
/// enables an unsound rewrite rather than failing, which is precisely the shape
/// of defect an end-to-end differential is worst at finding: it needs a corpus
/// pattern that triggers the rewrite *and* a corpus haystack that distinguishes
/// the results.
///
/// Comparing a pattern against itself sidesteps both problems. Every pattern
/// reaches the transform by construction, and no external engine is involved, so
/// this covers the whole pool rather than the subset `regex` or `fancy-regex`
/// can also express.
///
/// # What this was measured to catch
///
/// The check is live rather than vacuous: making
/// `content_disjoint_from_following` return `true` unconditionally — which
/// atomicizes greedy loops whose body *can* overlap what follows — fails
/// `corpus_sweep_reduce` immediately, on a pattern the default pool already
/// contains.
///
/// It does **not** currently reach the `has_backref && contains_capture(child)`
/// gate above it. Making `contains_capture` return `false` for
/// `Node::Capture` passes both targets even at `REGEXITY_FUZZ_PATTERNS=500`
/// (1346 patterns, 32304 case/haystack combinations). That gate needs a
/// three-way conjunction — a greedy loop whose body captures, a backreference
/// somewhere in the same pattern, and a following token disjoint from the loop
/// body — and `gen.rs` does not appear to produce it. Whether that is a gap in
/// the generator or evidence the gate is redundant under disjointness is not
/// resolved; do not read a pass here as coverage of it.
#[test]
fn reduce_parity() {
    watchdog::init();
    let cases = all_cases();
    assert!(!cases.is_empty(), "no cases compiled");

    check!()
        .with_type::<(usize, String)>()
        .with_max_depth(MAX_GEN_DEPTH)
        .with_iterations(iterations())
        .for_each(|(idx, haystack)| {
            let haystack = project(haystack);
            if let Err(report) = check_reduce(cases[idx % cases.len()], &haystack) {
                panic!("{report}");
            }
        });
}

/// The deterministic half of [`reduce_parity`], over the same adversarial
/// haystacks the other corpus sweeps use.
#[test]
fn corpus_sweep_reduce() {
    watchdog::init();
    let cases = all_cases();
    sweep("reduce parity", &cases, HAYSTACKS, |case, h| {
        check_reduce(case, h)
    });
}

/// Every generated pattern, compiled with and without the emit-stage search
/// heuristics, must agree on spans and captures.
///
/// The sibling of [`reduce_parity`] over the compile pipeline's *other*
/// optimization seam. `reduce` decides what is matched; the emit heuristics
/// decide where matching is attempted — prefilter selection, the reverse
/// inner-literal walk, the trailing class-pair anchor, start analysis and
/// leading-run fusion — and each is gated by a hand-written side condition
/// (`backward_safe`, `backward_atomicity_valid`, the `min_length == 0`
/// rejection, the backreference exclusion on the forward pre-check).
///
/// The failure mode is quieter than reduction's. A prefilter chooses which
/// haystack positions may be skipped unexamined, so one that skips a position a
/// match starts at answers "no match" — which is exactly what a haystack that
/// genuinely does not match looks like. Nothing crashes and no span is
/// suspicious; the answer is simply wrong.
///
/// As with reduction, comparing a pattern against itself covers the whole pool
/// rather than the subset `regex` or `fancy-regex` can also express, and every
/// pattern reaches the transform by construction.
///
/// # What this was measured to catch
///
/// Removing the backreference exclusion from the forward pre-check in
/// `emit/prefilter.rs` — re-admitting a suffix that reads capture state to a
/// check run against a freshly declared all-`None` capture array — fails
/// `corpus_sweep_heuristics` on the default pool. That defect was found by
/// reading the code, and before this target existed no test in the workspace
/// went red in either direction: mutating the pre-check away was an
/// *improvement* nothing could observe. Reaching it needed a pattern shaped to
/// hold all three of its preconditions at once, which nothing generated
/// supplied -- hence the fixed `(a)b+_c\1` in `fixed_patterns` and the `ab_ca`
/// haystack that separates the two compilations.
///
/// Dropping `backward_atomicity_valid` is caught too, on the already-pinned
/// `(?:z|cc)c+_` / `ccc_` pair.
///
/// Two of `detect_reverse_inner`'s other side conditions are **not** reached:
/// removing the `min_length == 0` rejection, and removing the `backward_safe`
/// rejection, both leave this target green. Each needs a pattern whose prefix
/// is respectively empty-capable or backward-unsafe *while still* offering a
/// selective inner literal, and the generator does not appear to produce that
/// combination. As with the `contains_capture` gate in [`reduce_parity`], do
/// not read a pass here as coverage of them.
#[test]
fn heuristic_parity() {
    watchdog::init();
    let cases = all_cases();
    assert!(!cases.is_empty(), "no cases compiled");

    check!()
        .with_type::<(usize, String)>()
        .with_max_depth(MAX_GEN_DEPTH)
        .with_iterations(iterations())
        .for_each(|(idx, haystack)| {
            let haystack = project(haystack);
            if let Err(report) = check_heuristics(cases[idx % cases.len()], &haystack) {
                panic!("{report}");
            }
        });
}

/// The deterministic half of [`heuristic_parity`], over the same adversarial
/// haystacks the other corpus sweeps use.
#[test]
fn corpus_sweep_heuristics() {
    watchdog::init();
    let cases = all_cases();
    sweep("heuristic parity", &cases, HAYSTACKS, |case, h| {
        check_heuristics(case, h)
    });
}

/// Backtracking constructs: lookaround, backreferences, atomic groups and
/// possessive quantifiers.
///
/// The pool is generated under
/// [`Dialect::Pcre`], which additionally keeps `fancy-regex`'s unsound
/// variable-length lookbehind out of the corpus altogether (see "Oracle
/// limitations" in this crate's `README.md`). The target therefore runs by default again.
#[test]
fn differential_against_fancy_regex() {
    watchdog::init();
    assert!(!FANCY_CASES.is_empty(), "no backtracking cases compiled");

    check!()
        .with_type::<(usize, String)>()
        .with_max_depth(MAX_GEN_DEPTH)
        .with_iterations(iterations())
        .for_each(|(idx, haystack)| {
            let haystack = project(haystack);
            if let Err(report) = check_fancy(idx % FANCY_CASES.len(), &haystack) {
                panic!("{report}");
            }
        });
}

/// Sweeps every `regex`-comparable pattern against a fixed corpus of awkward
/// haystacks.
///
/// Bolero's random generation rarely produces the adversarial shapes that break
/// regex engines (empty input, lone newlines, combining marks, astral-plane
/// characters), so this deterministic pass complements it and runs identically
/// on every CI job.
#[test]
fn corpus_sweep_regex() {
    watchdog::init();
    sweep_oracle("regex", REGEX_CASES.len(), check_regex);
}

/// Deterministic full-corpus counterpart to
/// [`differential_forced_nfa_against_regex`].
#[test]
fn corpus_sweep_forced_nfa() {
    watchdog::init();
    assert_eq!(
        FULL_NFA_FORCE_CASES.len(),
        REGEX_CASES.len(),
        "every Rust-oracle case must have a forced-NFA twin"
    );
    sweep_case_oracle(
        "forced NFA/regex",
        FULL_NFA_FORCE_CASES,
        HAYSTACKS,
        check_backend_force,
    );
}

/// Deterministic full-corpus counterpart to
/// [`differential_forced_onepass_against_regex`].
#[test]
fn corpus_sweep_forced_onepass() {
    watchdog::init();
    assert!(
        !FULL_ONEPASS_FORCE_CASES.is_empty(),
        "the Rust-oracle corpus contained no one-pass-eligible patterns"
    );
    sweep_case_oracle(
        "forced one-pass/regex",
        FULL_ONEPASS_FORCE_CASES,
        HAYSTACKS,
        check_backend_force,
    );
}

/// The `fancy-regex` half of [`corpus_sweep_regex`].
#[test]
fn corpus_sweep_fancy() {
    watchdog::init();
    sweep_oracle("fancy-regex", FANCY_CASES.len(), check_fancy);
}

/// The replace and split cells of [`Snap`] must actually do something.
///
/// Widening a snapshot type is silent: if every generated pattern produced an
/// empty `split` and a `replace` equal to the haystack, the new fields would
/// compare equal on both sides forever and the widening would be decoration. So
/// assert that the corpus genuinely exercises them.
#[test]
fn replace_and_split_cells_are_exercised() {
    let mut substituted = 0usize;
    let mut multi_piece_split = 0usize;
    let mut limited_replacen = 0usize;
    let mut limited_splitn = 0usize;

    for idx in 0..REGEX_CASES.len() {
        for h in HAYSTACKS {
            let s = snap_of_regex_case(idx, h);
            if s.replace_all != *h {
                substituted += 1;
            }
            if s.split.len() > 1 {
                multi_piece_split += 1;
            }
            // `replacen(2)` differing from `replace_all` needs three or more
            // matches, which is the case the limit exists to distinguish.
            if s.replacen2 != s.replace_all {
                limited_replacen += 1;
            }
            if s.splitn3 != s.split {
                limited_splitn += 1;
            }
        }
    }

    assert!(substituted > 0, "no pattern ever substituted anything");
    assert!(multi_piece_split > 0, "no pattern ever split a haystack");
    assert!(
        limited_replacen > 0,
        "`replacen(2)` never differed from `replace_all`, so the limit is untested"
    );
    assert!(
        limited_splitn > 0,
        "`splitn(3)` never differed from `split`, so the limit is untested"
    );
    println!(
        "replace/split cells: {substituted} substitutions, {multi_piece_split} multi-piece \
         splits, {limited_replacen} limited replacens, {limited_splitn} limited splitns"
    );
}

/// Byte haystacks, including sequences that are not valid UTF-8.
///
/// This is the whole point of byte mode: a `&str` haystack cannot express a lone
/// continuation byte, a truncated sequence, an overlong encoding, or a surrogate
/// half, so the `&str` pools cannot reach the code that has to handle them.
fn byte_haystacks() -> Vec<Vec<u8>> {
    let mut v: Vec<Vec<u8>> = Vec::new();

    // The `&str`-expressible haystacks, so byte mode is checked on the same
    // ground the other pools stand on.
    for h in HAYSTACKS {
        v.push(h.as_bytes().to_vec());
    }

    // Ill-formed UTF-8 in every shape that matters, each also embedded between
    // ordinary bytes so a match can be attempted on either side of it.
    for bad in [
        &[0x80u8][..],       // lone continuation
        &[0xFF],             // never valid in UTF-8
        &[0xC3],             // truncated 2-byte lead
        &[0xE4, 0xB8],       // truncated 3-byte lead
        &[0xF0, 0x9D, 0x94], // truncated 4-byte lead
        &[0xC0, 0x80],       // overlong NUL
        &[0xED, 0xA0, 0x80], // UTF-16 surrogate half
        &[0xC3, 0x28],       // lead followed by a non-continuation
        &[0x00],             // interior NUL, legal but easy to mishandle
    ] {
        v.push(bad.to_vec());
        let mut wrapped = b"ab".to_vec();
        wrapped.extend_from_slice(bad);
        wrapped.extend_from_slice(b"cd");
        v.push(wrapped);
    }

    // Every byte value once, so no class membership test can be wrong for a
    // value no other haystack happens to contain.
    v.push((0u8..=255).collect());

    v
}

/// Byte-mode matching against `regex::bytes::Regex`.
///
/// The `&str` pools cannot reach this: byte mode has its own emitters, its own
/// class membership tests, and no UTF-8 well-formedness invariant to lean on.
#[test]
fn corpus_sweep_bytes() {
    watchdog::init();
    assert!(!BYTE_CASES.is_empty(), "no byte-mode cases compiled");
    let haystacks = byte_haystacks();
    let slow_mark = watchdog::mark();
    let mut tally = Tally::default();
    for idx in 0..BYTE_CASES.len() {
        for h in &haystacks {
            tally.record(check_bytes(idx, h));
        }
    }
    // A pool whose every pattern the oracle declined would pass vacuously and
    // look identical to one that was genuinely checked.
    let oracled = byte_oracles_available();
    assert!(
        oracled * 2 >= BYTE_CASES.len(),
        "only {oracled} of {} byte cases have a `regex::bytes` oracle; the sweep is mostly vacuous",
        BYTE_CASES.len()
    );
    tally.report("bytes", &format!(", over {oracled} oracled patterns"));
    report_slow("bytes", slow_mark);
}

/// [`corpus_sweep_reduce`] for the right-to-left pool.
///
/// Every other pool compiles left-to-right, so before this target the reverse
/// direction was covered only by the hand-written pairs in
/// `regexity/tests/scan_reverse/rtl_metamorphic.rs`. That is not enough: `c43434b` fixed a
/// bug where both atomicity passes reasoned in *pattern* order rather than
/// *execution* order, so a greedy loop whose class overlapped its left-hand
/// neighbour was made atomic and could never give back -- and
/// `regex!(R, r"a\w*", right_to_left, dialect = DotNet)` matched nothing at all,
/// on every haystack, for both `find` and `is_match`.
///
/// # What this was measured to catch
///
/// Non-vacuous by the same demonstration `reduce_parity` uses, but it needs a
/// deeper pool. Reverting `c43434b`'s change -- forcing `backward` to `false` in
/// `reduce`, so both atomicity passes look at the following token in *pattern*
/// order again -- fails this target at `REGEXITY_FUZZ_PATTERNS=400`, on
///
/// ```text
/// ((?:(?<=a?c+|_{2}a{1,4})|\D{1}?)(?:(?>a{2}c*?|b{2}\b1{2,4}a)[^a])_?)\A_
///   |[ab0](.*|((_*|0)\D)\1(?<!(?<=c|b)|\B(?:\z0{1,2}|10*)(?=a?_+\A0|10)))
/// ```
///
/// against the haystack `"a"`. It does **not** fail on the default pool: the
/// shape needs a greedy loop that is disjoint from its right-hand neighbour and
/// overlapping with its left-hand one, plus a haystack that tells the two apart,
/// and 22 patterns do not reach it. That is the ordinary division of labour in
/// this crate -- the default pool is a smoke test and `sweep.sh` is the real
/// run -- but it is worth stating rather than implying, because a target that
/// only bites in the deep sweep is one a `cargo test` run cannot vouch for.
#[test]
fn corpus_sweep_rtl_reduce() {
    watchdog::init();
    sweep("rtl reduce", RTL_CASES, HAYSTACKS, |case, h| {
        check_rtl_reduce(case, h)
    });
}

/// [`corpus_sweep_reduce`] for the byte pool, at [`MAX_HAYSTACK_LONG`].
#[test]
fn corpus_sweep_bytes_reduce() {
    watchdog::init();
    let haystacks = byte_haystacks();
    sweep("bytes reduce", BYTE_CASES, &haystacks, |case, h| {
        check_bytes_reduce(case, h)
    });
}

/// Bolero-driven byte-mode differential. Generates raw `Vec<u8>` rather than
/// projecting through [`project`], since arbitrary bytes are the point.
#[test]
fn differential_against_regex_bytes() {
    watchdog::init();
    assert!(!BYTE_CASES.is_empty(), "no byte-mode cases compiled");

    check!()
        .with_type::<(usize, Vec<u8>)>()
        .with_max_depth(MAX_GEN_DEPTH)
        .with_iterations(iterations())
        .for_each(|(idx, haystack)| {
            if let Err(report) = check_bytes(idx % BYTE_CASES.len(), haystack) {
                panic!("{report}");
            }
        });
}

/// Long haystacks, so the scanners' main loops actually run.
///
/// The generated pool's 24-byte cap drives at most one SSE2 iteration and never
/// a full AVX2 one, so multi-chunk scanning was never exercised end to end. Each
/// string here is built to be well past 32 bytes and to put the interesting
/// event at a different phase of the chunk grid: inside the first chunk, exactly
/// on a 16- or 32-byte boundary, and in the ragged tail after the last full
/// chunk.
///
/// `regex` is the oracle, and it is linear-time by construction, so the only
/// side that can run away is regexity's -- which the watchdog covers. The
/// `fancy-regex` pool is deliberately *not* swept at this length.
fn long_haystacks() -> Vec<String> {
    let mut v = Vec::new();

    // Nothing to find, at several lengths straddling the chunk boundaries. These
    // are the cases that run the main loop to completion and then the tail.
    for n in [31usize, 32, 33, 63, 64, 65, 127, 200, MAX_HAYSTACK_LONG] {
        v.push("b".repeat(n));
    }

    // A single hit placed at each phase of the grid: before the first chunk, on
    // the 16- and 32-byte boundaries, just after them, and in the tail.
    for at in [0usize, 1, 15, 16, 17, 31, 32, 33, 63, 64, 128, 190] {
        let mut s = "b".repeat(200);
        s.replace_range(at..=at, "a");
        v.push(s);
    }

    // Dense hits, so the scanner returns a candidate on nearly every iteration
    // and the handoff to the backtracker runs at every offset rather than once.
    v.push("ab".repeat(100));
    v.push("a".repeat(200));

    // Line terminators far into the haystack, for the multi-line and `.`-related
    // scans, and a run of them adjacent to a chunk boundary.
    let mut nl = "b".repeat(200);
    nl.replace_range(30..34, "\n\n\n\n");
    v.push(nl);
    v.push("bbbbbbbbbbbbbbbb\n".repeat(12));

    // Multi-byte characters, so a chunk boundary lands inside a UTF-8 sequence
    // at every possible offset within it.
    for pad in 0..4usize {
        v.push(format!("{}{}", "b".repeat(30 + pad), "é中𝔞".repeat(20)));
    }

    // Word boundaries and case pairs deep in the haystack, past anything the
    // 24-byte pool could reach.
    v.push("aaaa bbbb ".repeat(20));
    v.push("aAbBcC01_- ".repeat(18));

    v
}

/// [`corpus_sweep_regex`] at [`MAX_HAYSTACK_LONG`], so the SIMD main loops run.
#[test]
fn long_haystack_sweep_regex() {
    watchdog::init();
    let haystacks = long_haystacks();
    let indices: Vec<usize> = (0..REGEX_CASES.len()).collect();
    // The `Checked` verdict is discarded: at this length the point is that the
    // SIMD main loops run without disagreeing, and a declined cell is still a
    // cell regexity ran.
    sweep("regex long", &indices, &haystacks, |idx, h| {
        check_regex_to(*idx, h, MAX_HAYSTACK_LONG).map(|_| ())
    });
}

/// [`corpus_sweep_reduce`] at [`MAX_HAYSTACK_LONG`].
///
/// Both sides are regexity, so this needs no oracle and covers all four pools --
/// including the backtracking one, which no external engine can be run at this
/// length safely.
#[test]
fn long_haystack_sweep_reduce() {
    watchdog::init();
    let haystacks = long_haystacks();
    let cases = all_cases();
    sweep("reduce long", &cases, &haystacks, |case, h| {
        check_reduce_to(case, h, MAX_HAYSTACK_LONG)
    });
}

/// Deterministic haystacks exercising empty input, line terminators, case pairs,
/// combining marks, the astral plane, and repetitive text that provokes
/// backtracking.
const HAYSTACKS: &[&str] = &[
    "",
    "a",
    "A",
    "ab",
    "aaa",
    "abc",
    "aBc",
    "\n",
    "a\n",
    "\na",
    "a\nb",
    "a\r\nb",
    "0",
    "a0_",
    " ",
    "\t",
    "é",
    "É",
    "e\u{301}",
    "\u{1D51E}",
    "aaaaaaaaaa",
    "ababababab",
    // Exactly three `ab`. This is the haystack that separates
    // `(?:(?:ab){2}){1,2}` from an unguarded merge of it to `(?:ab){2,4}`: the
    // nested form admits 2 or 4 repeats and so matches only `abab`, while the
    // merged form also admits 3 and takes all six bytes. An even number of
    // repeats -- which every other repetitive haystack here supplies -- lets the
    // two agree and hides the difference.
    "ababab",
    // Three c characters force c+ to give one back to the preceding cc branch
    // when walking backward. Two characters cannot expose an incorrectly
    // atomic loop.
    "ccc_",
    "abcabcabc",
    "aaaaaaaaab",
    // For the fixed pattern `(a)b+_c\1`: `(a)` takes the leading `a`, `b+` the
    // `b`, `_c` is the inner literal the reverse prefilter searches for, and
    // `\1` matches the trailing `a`. The whole haystack matches -- which is what
    // makes it discriminating, because the pre-check that prunes candidates for
    // that prefilter cannot see group 1 yet and would reject this position.
    "ab_ca",
];

/// Whether this cell's capture verdict must be dropped because the oracle is
/// Java and the pattern contains an atomic group or a possessive quantifier.
///
/// `java.util.regex` does not unwind capture groups when it backtracks out of
/// an atomic group, so a group set inside an alternative that then *failed*
/// keeps its span in the successful match. Measured on JDK 21:
///
/// ```text
/// "(?>(a))x|ab"  over "ab"  ->  group 1 = [0,1)
/// "(?:(a))x|ab"  over "ab"  ->  group 1 = unset
/// "(a)*+x|ab"    over "ab"  ->  group 1 = [0,1)
/// "(a)+x|ab"     over "ab"  ->  group 1 = unset
/// ```
///
/// The two rows differ only in atomicity, which is not supposed to change what
/// a *successful* match captured. `regexity`, PCRE and .NET all report the
/// group unset, and `regexity` will not copy the wart, so this is the one
/// verdict Java cannot arbitrate. Everything else about these patterns --
/// `is_match`, `find` and `find_iter` -- is still compared, which is where the
/// atomicity rules actually live.
fn java_leaks_captures(engine: Engine, pattern: &str) -> bool {
    engine == Engine::Java
        && (pattern.contains("(?>")
            || pattern
                .as_bytes()
                .windows(2)
                .any(|w| matches!(w, [b'*' | b'+' | b'?' | b'}', b'+'])))
}

/// Haystacks long enough for the vector scanners' main loops to run, for the
/// sweeps whose oracle is an external engine.
///
/// [`HAYSTACKS`] tops out at ten bytes, which is below [`NARROW_LANES`] and so
/// below every scanner's *first* vector iteration: the entire external
/// differential -- the only thing checking regexity against a real .NET, Node or
/// `CPython` -- ran on the scalar tail. A SIMD defect that only appears once the
/// chunk loop is entered could not be seen by it. This is the same blind spot
/// the scanner property tests attack from the other side; what is new here is
/// that it is checked *in composition*, against a foreign engine, on the path a
/// user actually takes.
///
/// Three rules shape the set.
///
/// The lengths are written against [`NARROW_LANES`] and [`WIDE_LANES`] rather
/// than spelled as numbers, so retuning a backend moves the corpus with it. Each
/// length either fills a whole number of chunks or leaves a specific ragged
/// tail, and each single-character hit is placed at a different phase of the
/// chunk grid -- before the first chunk, on a boundary, just after one, and in
/// the tail -- because a scanner that mishandles one phase usually handles the
/// others.
///
/// The filler is `~`: outside the generator's `ALPHABET`, not a `\w` member, and
/// not a line terminator. A long run the pattern cannot partially match keeps
/// the external backtrackers linear over it, which matters because they take no
/// step limit from this harness and run in a subprocess it does not time out.
/// Runs of `a` at this length are exactly what [`MAX_HAYSTACK`]'s doc warns
/// against.
///
/// Everything stays in the BMP: `Engine::is_comparable` refuses astral input for
/// Node and .NET, so an astral haystack here would be silently declined by two
/// of the three oracles and quietly shrink the sweep instead of widening it.
///
/// [`MAX_HAYSTACK`]: regexity_fuzz_tests::MAX_HAYSTACK
fn external_long_haystacks() -> Vec<String> {
    const FILLER: &str = "~";
    let mut v = Vec::new();

    // Whole-chunk and ragged-tail lengths, either side of each width.
    for n in [
        NARROW_LANES - 1,
        NARROW_LANES,
        NARROW_LANES + 1,
        WIDE_LANES - 1,
        WIDE_LANES,
        WIDE_LANES + 1,
        WIDE_LANES * 2,
        MAX_HAYSTACK_EXTERNAL,
    ] {
        v.push(FILLER.repeat(n));
    }

    // One interesting byte at every phase of both grids, inside a haystack long
    // enough that the main loop has already iterated before reaching it.
    for at in [
        0,
        1,
        NARROW_LANES - 1,
        NARROW_LANES,
        NARROW_LANES + 1,
        WIDE_LANES - 1,
        WIDE_LANES,
        WIDE_LANES + 1,
        WIDE_LANES * 2,
        MAX_HAYSTACK_EXTERNAL - 1,
    ] {
        let mut s = FILLER.repeat(MAX_HAYSTACK_EXTERNAL);
        s.replace_range(at..=at, "a");
        v.push(s);
    }

    // A line terminator straddling the wide boundary, for the anchors and the
    // dot-matching scans, whose behaviour differs across all three dialects.
    let mut nl = FILLER.repeat(MAX_HAYSTACK_EXTERNAL);
    nl.replace_range(WIDE_LANES - 1..=WIDE_LANES, "\r\n");
    v.push(nl);

    // A chunk boundary landing inside a multi-byte sequence, at each of the four
    // offsets within one. `é` is two bytes and `中` three, so the two together
    // walk the boundary through every alignment.
    for pad in 0..4 {
        v.push(format!(
            "{}{}",
            FILLER.repeat(WIDE_LANES - 2 + pad),
            "é中".repeat(16)
        ));
    }

    // Case pairs and word boundaries deep in the haystack, past anything
    // `HAYSTACKS` reaches.
    v.push("aAbB _".repeat(16));
    v.push("abc ".repeat(24));

    v
}

/// The corpus is only worth its runtime if it actually crosses the thresholds it
/// is named after, and a filler character that crept into the alphabet would
/// quietly turn the long sweep into an exponential one.
#[test]
fn the_external_long_haystacks_cross_every_vector_threshold() {
    let hs = external_long_haystacks();

    for width in [NARROW_LANES, WIDE_LANES] {
        let full_loops = hs.iter().filter(|h| h.len() >= width * 2).count();
        assert!(
            full_loops >= 10,
            "only {full_loops} haystacks are long enough for two {width}-byte \
             chunks; the main loop is barely entered"
        );
    }

    assert!(
        hs.iter().any(|h| h.len() % WIDE_LANES != 0),
        "every haystack fills whole wide chunks, so the tail is never reached"
    );
    assert!(
        hs.iter().all(|h| h.len() <= MAX_HAYSTACK_EXTERNAL * 2),
        "a haystack outgrew MAX_HAYSTACK_EXTERNAL's exponential-exposure budget"
    );
    assert!(
        hs.iter().all(|h| h.chars().all(|c| (c as u32) <= 0xFFFF)),
        "astral input is declined by the Node and .NET oracles, which would \
         shrink this sweep rather than widen it"
    );
}

/// The watchdog's actual firing path, end to end.
///
/// Ignored because a breach ends in [`std::process::abort`], which takes the
/// whole test binary down — that is the entire point of the mechanism, and it is
/// why it cannot be asserted in-process. It is *not* a manual step:
/// [`the_watchdog_aborts_and_names_the_case`] runs this as a subprocess and
/// asserts the signal and the banner, so the `#[ignore]` is now an
/// implementation detail of how that assertion is made.
#[test]
#[ignore = "aborts the process on success; driven as a subprocess by the_watchdog_aborts_and_names_the_case"]
fn watchdog_fires_on_catastrophic_backtracking() {
    watchdog::init();
    // The canonical exponential blowup: the number of ways to split a run of
    // `a`s between the inner and outer quantifier grows as 2^n, and the trailing
    // `b` never matches, so every one of them is tried.
    //
    // The backtrack limit is lifted precisely because the harness normally sets
    // it — this test must exercise the watchdog, not the limit that usually
    // makes the watchdog unnecessary. With it lifted, 2^64 steps is effectively
    // an infinite loop, which is exactly the scenario being guarded.
    // The inner lookahead is load-bearing: fancy-regex delegates patterns with
    // no fancy constructs to the linear `regex` engine, so a plain `(a+)+b` runs
    // in microseconds. The `(?=a)` forces its own backtracking VM.
    let re = fancy_regex::RegexBuilder::new(r"((?=a)a+)+b")
        .backtrack_limit(usize::MAX)
        .build()
        .expect("static pattern is valid");
    let haystack = "a".repeat(64);
    let _guard = watchdog::Guard::enter(|| format!("watchdog self-test on {haystack:?}"));
    let _ = re.is_match(&haystack);
    panic!("watchdog did not fire: the runaway guard is no longer working");
}

/// Drives [`watchdog_fires_on_catastrophic_backtracking`] in a child process and
/// asserts what an in-process test cannot: that the guard reaches `abort`, and
/// that the report it prints on the way names the case responsible.
///
/// Everything downstream of the watchdog's *decision* used to be unexercised.
/// The decision functions are tested at the threshold, but the polling thread,
/// `rss_bytes` and `breach` had one exercise between them, `#[ignore]`d behind a
/// comment asking a human to run it — and that comment said, correctly, that a
/// clean pass means the watchdog has silently stopped working. Deleting the
/// `abort()` turned nothing red.
///
/// Three separate claims are checked, because each fails differently:
///
/// The child dies of `SIGABRT`. A normal test failure means the guard did not
/// fire and the child's own final `panic!` ran instead; a clean exit means the
/// runaway finished, which at `usize::MAX` backtrack steps it cannot.
///
/// The banner names the in-flight case. A report that aborts without saying what
/// was running is what a nightly hang leaves behind, and it is unusable.
///
/// The limit quoted in the banner is the *default*, because
/// `REGEXITY_FUZZ_CASE_TIMEOUT_MS` is removed from the child's environment. That
/// is the branch of `case_timeout_ms` no CI job used to execute: `ci.yml` runs
/// the fuzz crate only with the override set, so the default was reached by
/// nothing anywhere. It now runs inside this child on every platform that runs
/// the suite, and waiting out the whole budget is the price of that — 15 s in a
/// debug build, where the budget is looser because a debug build backtracks an
/// order of magnitude slower.
#[cfg(unix)]
#[test]
fn the_watchdog_aborts_and_names_the_case() {
    use std::os::unix::process::ExitStatusExt;
    use std::process::Command;

    let exe = std::env::current_exe().expect("a test binary knows its own path");
    let output = Command::new(exe)
        .args([
            "--ignored",
            "--exact",
            "--nocapture",
            "--test-threads=1",
            "watchdog_fires_on_catastrophic_backtracking",
        ])
        // The default branch, deliberately: see above.
        .env_remove("REGEXITY_FUZZ_CASE_TIMEOUT_MS")
        .output()
        .expect("re-running this test binary should succeed");

    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let report = format!("--- child stderr ---\n{stderr}\n--- child stdout ---\n{stdout}");

    assert_eq!(
        output.status.signal(),
        Some(libc_sigabrt()),
        "the watchdog must abort the process, not let the case finish or the \
         test fail normally\n{report}"
    );
    assert!(
        stderr.contains("regexity_fuzz_tests watchdog: case timeout"),
        "the breach banner is missing\n{report}"
    );
    assert!(
        stderr.contains("watchdog self-test on"),
        "the report must name the in-flight case, or a nightly hang cannot be \
         diagnosed\n{report}"
    );
    assert!(
        stderr.contains("REGEXITY_FUZZ_SEED="),
        "the report must name the pool so the case can be reproduced\n{report}"
    );

    // The default timeout, quoted by the banner. Asserted through the message
    // rather than by calling `case_timeout_ms()` here, because this process may
    // have the override set and the child is where the default branch ran.
    let default_ms = watchdog::DEFAULT_CASE_TIMEOUT_MS;
    assert!(
        stderr.contains(&format!("exceeding the {default_ms} ms limit")),
        "the child should have used the default case timeout of {default_ms} ms\n{report}"
    );
}

/// `SIGABRT`, spelled out rather than depended upon: the crate has no `libc`
/// dependency and is not about to grow one for a single constant.
#[cfg(unix)]
const fn libc_sigabrt() -> i32 {
    6
}

/// Differential sweep of the `JavaScript` dialect against Node.
///
/// The dialect's semantics are derived from Node's observed behavior; this
/// sweep makes the real engine a standing check on that derivation.
#[test]
fn corpus_sweep_node() {
    sweep_external(Engine::Node, JS_CASES, "JavaScript");
}

/// The `CPython` counterpart of [`corpus_sweep_node`].
#[test]
fn corpus_sweep_python() {
    sweep_external(Engine::Python, PY_CASES, "Python");
}

/// The .NET counterpart of [`corpus_sweep_node`].
///
/// This pool is forward-matching; the right-to-left `DotNet` pool has no oracle
/// and is checked by reduce-parity in [`corpus_sweep_rtl_reduce`] instead.
#[test]
fn corpus_sweep_dotnet() {
    sweep_external(Engine::DotNet, DOTNET_CASES, "DotNet");
}

/// The `java.util.regex` counterpart of [`corpus_sweep_node`].
///
/// `Dialect::Java` used to have no differential oracle at all: its entire
/// runtime evidence was two `regex!` sites checking `\w` and `\d`, so a change
/// to the profile's line-terminator set, its `\s`, its `\b` or its `&&` class
/// semantics could not fail anything.
#[test]
fn corpus_sweep_java() {
    sweep_external(Engine::Java, JAVA_CASES, "Java");
}

/// Check every case/haystack cell of a sweep whose two sides are both regexity,
/// so there is no oracle to decline anything and every cell is a real
/// comparison.
///
/// The count is asserted non-zero rather than merely reported: a pool that
/// compiled to nothing, or a haystack list that came back empty, would otherwise
/// leave the sweep green having checked nothing at all — the same vacuity floor
/// [`sweep_external`] and [`sweep_oracle`] enforce for the sweeps that do have an
/// oracle.
fn sweep<C, H, F>(label: &str, cases: &[C], haystacks: &[H], mut check: F)
where
    F: FnMut(&C, &H) -> Result<(), String>,
{
    let slow_mark = watchdog::mark();
    let mut checked = 0usize;
    for case in cases {
        for h in haystacks {
            if let Err(report) = check(case, h) {
                panic!("{report}");
            }
            checked += 1;
        }
    }
    assert!(checked > 0, "{label} sweep checked nothing");
    println!("{label} sweep: {checked} case/haystack combinations");
    report_slow(label, slow_mark);
}

/// Running counts for a sweep against an oracle that may decline a pattern or be
/// excluded on one.
///
/// Shared by the `str` and `[u8]` sweeps so that a new exclusion cannot be
/// counted in one and silently dropped in the other — which is exactly what
/// happened when `check_bytes` had no exclusion check at all and the byte pool
/// reported the empty-able-repeat divergence the `str` pool already skipped.
#[derive(Default)]
struct Tally {
    compared: usize,
    declined: usize,
    excluded: Vec<(Exclusion, usize)>,
}

impl Tally {
    fn record(&mut self, outcome: Result<Checked, String>) {
        match outcome {
            Ok(Checked::Compared) => self.compared += 1,
            Ok(Checked::Declined) => self.declined += 1,
            Ok(Checked::Excluded(why)) => match self.excluded.iter_mut().find(|(w, _)| *w == why) {
                Some((_, n)) => *n += 1,
                None => self.excluded.push((why, 1)),
            },
            Err(report) => panic!("{report}"),
        }
    }

    fn excluded_total(&self) -> usize {
        self.excluded.iter().map(|(_, n)| n).sum()
    }

    /// Assert the sweep was not vacuous, then print what it did.
    ///
    /// `note` is appended to the headline for a sweep with something extra to
    /// say about its pool.
    fn report(&self, label: &str, note: &str) {
        let total = self.excluded_total();
        let skipped = self.declined + total;
        assert!(
            self.compared * 2 >= self.compared + skipped,
            "{label} sweep compared only {} of {} cells; the oracle is \
             declining or excluded on most of the pool and this sweep is close to vacuous",
            self.compared,
            self.compared + skipped
        );
        println!(
            "{label} corpus sweep: {} compared, {} declined, {total} excluded{note}",
            self.compared, self.declined
        );
        // Printed per reason rather than as one total: an exclusion is a hole this
        // harness cut in itself, and the number that matters is how wide each
        // individual hole has become, not their sum.
        for (why, n) in &self.excluded {
            println!("  {n} excluded: {}", why.reason());
        }
    }
}

/// Sweep a pool against an external oracle that may decline a pattern it does
/// not support.
///
/// Counts comparisons, not iterations. `compared + declined` is just the size of
/// the loop and would stay large even if the oracle declined every case, leaving
/// the sweep green having checked nothing. Same floor as [`sweep_external`] and
/// `byte_parity`.
fn sweep_oracle<F>(label: &str, cases: usize, mut check: F)
where
    F: FnMut(usize, &str) -> Result<Checked, String>,
{
    let slow_mark = watchdog::mark();
    let mut tally = Tally::default();
    for idx in 0..cases {
        for h in HAYSTACKS {
            tally.record(check(idx, h));
        }
    }
    tally.report(label, "");
    report_slow(label, slow_mark);
}

fn sweep_case_oracle<F>(
    label: &str,
    cases: &[regexity_fuzz_tests::Case],
    haystacks: &[&str],
    mut check: F,
) where
    F: FnMut(&regexity_fuzz_tests::Case, &str) -> Result<Checked, String>,
{
    let slow_mark = watchdog::mark();
    let mut tally = Tally::default();
    for case in cases {
        for haystack in haystacks {
            tally.record(check(case, haystack));
        }
    }
    tally.report(label, "");
    report_slow(label, slow_mark);
}

/// Report any case in this sweep that ran past the watchdog's threshold.
///
/// Deliberately after the loop rather than during it. A slow case used to abort
/// the process, which meant every test that had not yet run did not run: a
/// 20260819 case cost the whole growth sweep, and re-running that alone in
/// release showed no case exceeding `n^3.0`. Reporting at the end costs the run
/// one failure instead of all of them, and the message says which kind of
/// warning it is so a reader does not go looking for a wrong answer. Slow
/// generated patterns remain visible but do not make a correctness sweep
/// permanently fail.
fn report_slow(label: &str, mark: usize) {
    let slow = watchdog::slow_since(mark);
    if !slow.is_empty() {
        eprintln!(
            "{SLOW_MARKER}\n{label} sweep: {} case(s) exceeded the {} ms reporting threshold. This is a \
         *performance* finding, not a wrong answer: every comparison in this sweep \
         still ran and agreed.\n{}",
            slow.len(),
            regexity_fuzz_tests::watchdog::SLOW_CASE_MS,
            slow.iter()
                .map(|c| format!("  - {} ms: {}", c.elapsed_ms, c.description))
                .collect::<Vec<_>>()
                .join("\n")
        );
    }
}

/// The first line of every slow-case report, and nothing else's.
///
/// Kept stable so scheduled-run logs can classify the warning without parsing
/// prose.
const SLOW_MARKER: &str = "REGEXITY-SLOW-CASE";

/// Evaluate a whole pool in one subprocess and compare every cell.
///
/// Skips (rather than fails) when the interpreter is absent, so the suite still
/// passes on a machine without Node, Python or the .NET SDK. It does *not* skip when the
/// interpreter is present but misbehaves: that is a harness fault, and silently
/// checking nothing is the failure mode this test exists to prevent.
fn sweep_external(engine: Engine, cases: &'static [regexity_fuzz_tests::Case], dialect: &str) {
    if !engine.available() {
        assert!(
            !external::oracles_required(),
            "{dialect} oracle ({}) is not available, and REGEXITY_REQUIRE_ORACLES \
             is set. A missing oracle silently discards this dialect's entire \
             differential coverage while the run stays green, which is exactly \
             what this variable exists to prevent.",
            engine.program_name()
        );
        eprintln!("skipping {dialect} sweep: interpreter not available");
        return;
    }
    assert!(!cases.is_empty(), "no {dialect} cases compiled");

    // Short haystacks first, then the ones that reach the vector main loops. One
    // subprocess for both: the oracle protocol evaluates a whole pool per call,
    // and a second call would double the interpreter startup for nothing.
    let long = external_long_haystacks();
    let haystacks: Vec<&str> = HAYSTACKS
        .iter()
        .copied()
        .chain(long.iter().map(String::as_str))
        .collect();

    let results = external::evaluate(engine, cases, &haystacks).expect("external oracle failed");

    let mut checked = 0usize;
    let mut skipped = 0usize;
    for (case, per_case) in cases.iter().zip(&results) {
        for (haystack, want) in haystacks.iter().zip(per_case) {
            // The engine declined the pattern: no verdict to compare against.
            let Some(want) = want else {
                skipped += 1;
                continue;
            };
            let mut got = (case.eval)(haystack).core();
            let mut want = want.clone();
            if java_leaks_captures(engine, case.pattern) {
                got.captures = None;
                want.captures = None;
            }
            assert!(
                got == want,
                "regexity/{dialect} mismatch\n  {}\n  regexity: {got:?}\n  {dialect}: {want:?}",
                case.describe(haystack)
            );
            checked += 1;
        }
    }

    // A pool the oracle rejects wholesale would pass vacuously, which is exactly
    // the "compiles but tests nothing" state this guards against.
    assert!(
        checked * 2 >= checked + skipped,
        "{dialect} oracle declined {skipped} of {} cells; the generator and the dialect \
         have diverged",
        checked + skipped
    );
    println!("{dialect} corpus sweep: {checked} case/haystack combinations ({skipped} declined)");
}
