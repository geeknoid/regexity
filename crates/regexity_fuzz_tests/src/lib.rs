//! Differential fuzzing for `regexity`, with hard guards against runaway
//! resource use.
//!
//! # Design
//!
//! `regexity` compiles patterns at **build time**, so a runtime fuzzer cannot
//! synthesise new pattern text. Instead:
//!
//! * `build.rs` compiles a bounded pool of randomly generated patterns
//!   (see `gen.rs`) into real `regexity` matchers.
//! * Bolero fuzzes the pair `(pattern_index, haystack)` at runtime, so the
//!   search still covers the joint pattern × input space, with the pattern axis
//!   sampled rather than mutated.
//! * Each result is diffed against an oracle: the `regex` crate for patterns it
//!   can parse, `fancy-regex` for backtracking-only constructs.
//!
//! # Runaway protection
//!
//! Neither engine under test is linear-time. `regexity` explicitly offers **no
//! linear-time guarantee** (`docs/DESIGN.md`, "Consequences of the design")
//! and `fancy-regex`
//! backtracks, so a generated pattern such as `(a*)*b` can cost time exponential
//! in the haystack length. An earlier ad-hoc version of this harness with no
//! limits reached 36 GB RSS and had to be killed.
//!
//! Protection is layered, because no single mechanism covers every case:
//!
//! | Layer | Guards against | Where |
//! |---|---|---|
//! | Depth + node budget | pattern size explosion | `gen.rs` |
//! | Repetition cap (`{0,3}`) | blowup from large counted repeats | `gen.rs` |
//! | Haystack cap ([`MAX_HAYSTACK`]) | exponential cost in input length | here |
//! | `backtrack_limit` | `fancy-regex` oracle runaway | `Case::fancy_oracle` |
//! | Watchdog: wall-clock | infinite / exponential loops | [`watchdog`] |
//! | Watchdog: RSS | memory exhaustion | [`watchdog`] |
//!
//! The haystack cap matters most: backtracking cost is exponential in *input*
//! length, so bounding it to a few dozen bytes keeps even pathological patterns
//! finishing in milliseconds. The watchdog is the backstop that turns a missed
//! case into a clean, diagnosable abort instead of a dead machine.
//!
//! Crucially the watchdog runs under plain `cargo test`, so the protection does
//! not depend on libFuzzer's `-timeout` / `-rss_limit_mb`.

#![expect(
    clippy::expect_used,
    reason = "test-only harness: a failure to build the watchdog or oracles is \
              unrecoverable and should abort the run loudly"
)]
// This crate now inherits the workspace lints, which are tuned for published
// library code. The categories below are pure noise in a fuzz harness whose
// entire public surface exists to be called from `tests/` and from generated
// drivers, so they are suppressed once here rather than at hundreds of sites.
// Anything not listed is expected to stay clean.
#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::must_use_candidate,
    clippy::panic,
    clippy::struct_excessive_bools,
    clippy::option_option,
    clippy::cast_possible_truncation,
    clippy::semicolon_outside_block,
    clippy::match_same_arms,
    clippy::if_then_some_else_none,
    clippy::too_many_lines,
    reason = "differential fuzz harness, not published API"
)]

use std::fmt::Write as _;
use std::sync::OnceLock;

pub mod exclusion;

use crate::exclusion::Exclusion;
use crate::external::{BYTE_ORACLE, RTL_ORACLE, oracle_for};

pub mod growth;
pub mod watchdog;

/// Longest haystack the fuzzer will feed to either engine.
///
/// This is the single most effective structural guard: backtracking cost grows
/// exponentially in the *haystack* length, so halving the cap squares-roots the
/// worst case. 24 bytes is far longer than any generated pattern needs in order
/// to exercise every branch, quantifier bound and anchor.
pub const MAX_HAYSTACK: usize = 24;

/// Longest haystack the *long* pools will feed to either engine.
///
/// 24 bytes is far too short to reach the scanners' main loops: the SSE2 and
/// NEON backends consume 16-byte chunks and AVX2 consumes 32, so the default cap
/// drives at most one SSE2 iteration and never a single full AVX2 one. The
/// multi-chunk loop, the chunk-to-tail transition, and the handoff from a
/// scanner's answer to the backtracker that consumes it therefore went
/// unexercised end to end. (Each scanner is separately property-tested against a
/// scalar oracle on long inputs across every backend in `TEST_BACKENDS`; what was
/// missing is the *composition*, not the primitive.)
///
/// 256 bytes gives several full AVX2 iterations plus a ragged tail. It is a
/// second cap rather than a raised one: backtracking cost is exponential in
/// haystack length, so this is only ever applied to drivers whose oracle is
/// linear-time or is regexity itself, never to the `fancy-regex` pool. The
/// watchdog still stands behind it either way.
pub const MAX_HAYSTACK_LONG: usize = 256;

/// Longest haystack fed to an *external* oracle.
///
/// A third cap, between [`MAX_HAYSTACK`] and [`MAX_HAYSTACK_LONG`], and it exists
/// because the external oracles sit on the wrong side of the line
/// [`MAX_HAYSTACK_LONG`] draws. Node, `CPython` and .NET are backtrackers, like
/// `fancy-regex` and unlike `regex`; unlike `fancy-regex` they take no step
/// limit from us, they run in a subprocess this harness does not time out, and
/// the watchdog guards *this* process, not that one. Feeding them 256 bytes
/// would put the suite's only unbounded runaway path outside every guard the
/// crate has.
///
/// 96 bytes is chosen against the two lane widths named in
/// [`NARROW_LANES`](crate::NARROW_LANES) and [`WIDE_LANES`](crate::WIDE_LANES):
/// six full 16-byte chunks, three full 32-byte ones, and a tail at every phase
/// in between. That is enough for the main loop to iterate, exit, and hand off
/// to the tail -- which is the composition [`MAX_HAYSTACK`] never reaches -- at
/// four times the exponential exposure rather than the eleven times 256 would
/// be.
pub const MAX_HAYSTACK_EXTERNAL: usize = 96;

/// The narrow vector width every SIMD backend has: SSE2 and NEON, 16 bytes.
///
/// Named here, rather than left implicit in a haystack length, so that retuning
/// a scanner moves the corpus with it instead of silently leaving the sweep back
/// on the scalar tail. See `helpers::simd`, where each backend spells this as a
/// local `LANES`.
pub const NARROW_LANES: usize = 16;

/// The wide vector width: AVX2, 32 bytes. The counterpart to [`NARROW_LANES`].
pub const WIDE_LANES: usize = 32;

/// Backtracking steps allowed to the `fancy-regex` oracle before it gives up.
///
/// Omitting this is exactly what let the previous harness consume 36 GB: the
/// default is effectively unbounded. On overrun `fancy-regex` returns an error,
/// which we treat as "no verdict" and skip.
pub const BACKTRACK_LIMIT: usize = 100_000;

/// One build-time-compiled pattern plus the options it was compiled with.
pub struct Case {
    pub pattern: &'static str,
    /// The `Debug` name of the dialect this case was compiled in.
    ///
    /// A string rather than a `Dialect`, so that the library keeps its
    /// dependency on the compiler crate out of the non-test build. The mirror
    /// property in `tests/mirror.rs` maps it back.
    pub dialect: &'static str,
    pub unicode: bool,
    pub case_insensitive: bool,
    pub multi_line: bool,
    pub dot_matches_new_line: bool,
    pub swap_greed: bool,
    pub eval: fn(&str) -> Snap,
    /// The same pattern compiled with the AST reduction pass disabled.
    ///
    /// Reduction is an optimization, so this must produce the same [`Snap`] as
    /// [`eval`](Self::eval) on every haystack. It is a *self*-differential
    /// oracle: unlike the external engines it needs no shared feature subset, so
    /// it covers patterns no other oracle can express.
    pub eval_unreduced: fn(&str) -> Snap,
    /// The same pattern compiled with the emit-stage search heuristics disabled.
    ///
    /// Prefilter selection, the reverse inner-literal walk, the trailing
    /// class-pair anchor, start analysis and leading-run fusion are likewise
    /// optimizations, so this too must produce the same [`Snap`] as
    /// [`eval`](Self::eval) on every haystack. They differ from reduction in
    /// what a bug costs: a prefilter decides which positions are *skipped*, so
    /// one that skips a position a match starts at reports "no match" and looks
    /// exactly like a correct answer.
    pub eval_unheuristic: fn(&str) -> Snap,
    /// The `Debug` name of the [`regexity_macros_impl::PlanBackend`] this case's
    /// [`eval`](Self::eval) was compiled with `RegexBuilder::force_backend`
    /// pinned to, or `None` for the ordinary pool (T1: forcing every eligible
    /// backend through the differential oracle).
    ///
    /// A string for the same reason `dialect` is one: keeping the compiler
    /// crate's types out of this library's non-test build. `build.rs` only
    /// emits an entry once it has confirmed
    /// `CodegenFacts::backends::chosen` actually equals the requested
    /// backend, so a `Some` here is a guarantee the named backend really ran,
    /// not merely that it was requested and gracefully declined.
    pub forced_backend: Option<&'static str>,
    /// The `Debug` text of this case's chosen backend's
    /// [`regexity_macros_impl::ComplexityBound`] (P12/P14), or
    /// `"Unspecified"` for a case `build.rs` did not record one for.
    ///
    /// T2: the geometric growth harness (`tests/complexity_bound.rs`) reads
    /// this to decide how far it may safely grow a case's haystack. A bound
    /// naming a proven per-byte cost (`LinearBytes`, `LinearBytesTimesStates`,
    /// `LazyLinearBytes`) is swept across the full geometric schedule and its
    /// growth checked against that bound; `Backtracking` (or no bound at all)
    /// is capped at a small declared maximum instead, per T2's own text:
    /// "A bounded small-input CPS arm is tested only through its declared
    /// maximum size."
    pub complexity_bound: &'static str,
    /// Whether that bound is a proven *per-byte* worst case
    /// (`ComplexityBound::per_byte_worst_case_is_proven`), evaluated by
    /// `build.rs` against the compiler's own predicate rather than re-derived
    /// from the `Debug` text above.
    ///
    /// T2 sweeps only these across the full geometric schedule. The
    /// distinction is not cosmetic: a restarting candidate whose validation
    /// distance and candidate count are both unbounded is `O(n^2)`, so its
    /// `Debug` text names a restart factor while its growth is quadratic, and
    /// a substring match on the variant name alone would sweep it as if it
    /// were linear.
    pub per_byte_bound_proven: bool,
}

/// A forced backend case reduced to the single operation T2 times.
pub struct GrowthCase {
    pub pattern: &'static str,
    pub eval: fn(&str) -> bool,
    pub forced_backend: &'static str,
    pub complexity_bound: &'static str,
    pub per_byte_bound_proven: bool,
}

/// The observable behaviour of a matcher on one haystack.
///
/// Captured as plain data so the two engines can be compared field by field and
/// any difference printed verbatim.
#[derive(Debug, PartialEq, Eq)]
pub struct Snap {
    pub is_match: bool,
    pub is_match_at: Vec<bool>,
    pub find: Option<(usize, usize)>,
    pub find_at: Vec<Option<(usize, usize)>>,
    pub find_iter: Vec<(usize, usize)>,
    pub captures: Option<Vec<Option<(usize, usize)>>>,
    pub captures_at: Vec<Option<Vec<Option<(usize, usize)>>>>,
    pub captures_iter: Vec<Vec<Option<(usize, usize)>>>,
    /// `captures_read` into a reused `CaptureLocations`. A separate code path
    /// from `captures` rather than a wrapper around it, so it must be observed
    /// separately.
    pub captures_read: Option<Vec<Option<(usize, usize)>>>,
    pub captures_read_at: Vec<Option<Vec<Option<(usize, usize)>>>>,
    pub count: usize,
    pub count_span_bytes: usize,
    pub replace: String,
    pub replace_all: String,
    /// `replacen` with a limit of 2, which distinguishes "replaces one" from
    /// "replaces all" on a haystack with three or more matches.
    pub replacen2: String,
    pub split: Vec<String>,
    /// `splitn` with a limit of 3, so the final piece keeps its unsplit tail.
    pub splitn3: Vec<String>,
}

/// Complete observable output for all three streaming operations under every
/// one-cut partition of a haystack.
#[derive(Debug, PartialEq, Eq)]
pub struct PushSnap {
    pub find: Vec<Vec<(u64, u64)>>,
    pub replacement: Vec<String>,
    pub split: Vec<Vec<String>>,
}

/// One genuinely forced operation/backend pair from the P11 acceptance matrix.
pub struct OperationForceCase {
    pub operation: &'static str,
    pub backend: &'static str,
    pub pattern: &'static str,
    pub eval: fn(&str) -> Snap,
    pub push_eval: Option<fn(&str) -> PushSnap>,
}

/// One structurally ineligible operation/backend pair from the P11 matrix.
pub struct OperationForceDecline {
    pub operation: &'static str,
    pub backend: &'static str,
    pub reason: &'static str,
}

/// The subset of [`Snap`] that every oracle can express.
///
/// `fancy-regex` has no `replacen`/`splitn`, and the Node and Python bridges
/// would have to reimplement regexity's replacement-template syntax to report
/// the wider fields at all -- which would make the harness compare this crate
/// against a reimplementation of itself. Those three oracles compare cores; the
/// `regex` crate, whose API and `${n}` template syntax regexity's are modelled
/// on, compares whole [`Snap`]s.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Core {
    pub is_match: bool,
    pub find: Option<(usize, usize)>,
    pub find_iter: Vec<(usize, usize)>,
    pub captures: Option<Vec<Option<(usize, usize)>>>,
}

impl Snap {
    /// Drop the fields an oracle without a replace/split API cannot supply.
    #[must_use]
    pub fn core(self) -> Core {
        Core {
            is_match: self.is_match,
            find: self.find,
            find_iter: self.find_iter,
            captures: self.captures,
        }
    }
}

/// The replacement template every snapshot substitutes.
///
/// Deliberately an expansion rather than a literal: `${0}` is the whole match
/// and `${1}` the first group, which is absent for most generated patterns --
/// and *how* an engine renders an absent group is exactly the kind of difference
/// no hand-written test thinks to check. The braced form avoids the two engines
/// parsing the name differently. Same template as the parity corpus in
/// `regexity_tests`, so a disagreement means the same thing in both harnesses.
const REPL: &str = "<${0}|${1}>";

/// One byte-mode case: the same shape as [`Case`], over `&[u8]`.
///
/// A separate type rather than a generic parameter on [`Case`], for the same
/// reason [`BSnap`] is separate from [`Snap`]: `Regex<str>` and `Regex<[u8]>`
/// have distinct methods with distinct return types, and any shared abstraction
/// would have to be written by the same reasoning the emitters use -- which is
/// the reasoning under test.
pub struct BCase {
    pub pattern: &'static str,
    pub case_insensitive: bool,
    pub multi_line: bool,
    pub dot_matches_new_line: bool,
    pub swap_greed: bool,
    pub eval: fn(&[u8]) -> BSnap,
    pub eval_unreduced: fn(&[u8]) -> BSnap,
}

/// The byte-haystack counterpart of [`Snap`].
#[derive(Debug, PartialEq, Eq)]
pub struct BSnap {
    pub is_match: bool,
    /// Offsets are every byte boundary, then `len + 1` and `usize::MAX`.
    pub is_match_at: Vec<bool>,
    pub find: Option<(usize, usize)>,
    pub find_at: Vec<Option<(usize, usize)>>,
    pub find_iter: Vec<(usize, usize)>,
    pub captures: Option<Vec<Option<(usize, usize)>>>,
    pub captures_at: Vec<Option<Vec<Option<(usize, usize)>>>>,
    pub captures_iter: Vec<Vec<Option<(usize, usize)>>>,
    pub captures_read: Option<Vec<Option<(usize, usize)>>>,
    pub captures_read_at: Vec<Option<Vec<Option<(usize, usize)>>>>,
    pub count: usize,
    pub count_span_bytes: usize,
    pub replace: Vec<u8>,
    pub replace_all: Vec<u8>,
    pub replacen2: Vec<u8>,
    pub split: Vec<Vec<u8>>,
    pub splitn3: Vec<Vec<u8>>,
}

/// Snapshot a compiled `regexity` byte matcher.
pub fn bsnap<R: regexity::Regex<[u8]>>(re: &R, s: &[u8]) -> BSnap {
    let starts = (0..=s.len())
        .chain([s.len() + 1, usize::MAX])
        .collect::<Vec<_>>();
    let mut locs = re.capture_locations();
    let captures_read = re
        .captures_read(&mut locs, s)
        .map(|_| (0..locs.len()).map(|i| locs.get(i)).collect());

    BSnap {
        is_match: re.is_match(s),
        is_match_at: starts.iter().map(|&at| re.is_match_at(s, at)).collect(),
        find: re.find(s).map(|m| (m.start(), m.end())),
        find_at: starts
            .iter()
            .map(|&at| re.find_at(s, at).map(|m| (m.start(), m.end())))
            .collect(),
        find_iter: re.find_iter(s).map(|m| (m.start(), m.end())).collect(),
        captures: re.captures(s).map(|c| {
            (0..c.len())
                .map(|i| c.get(i).map(|m| (m.start(), m.end())))
                .collect()
        }),
        captures_at: starts
            .iter()
            .map(|&at| {
                re.captures_at(s, at).map(|c| {
                    (0..c.len())
                        .map(|i| c.get(i).map(|m| (m.start(), m.end())))
                        .collect()
                })
            })
            .collect(),
        captures_iter: re
            .captures_iter(s)
            .map(|c| {
                (0..c.len())
                    .map(|i| c.get(i).map(|m| (m.start(), m.end())))
                    .collect()
            })
            .collect(),
        captures_read,
        captures_read_at: starts
            .iter()
            .map(|&at| {
                re.captures_read_at(&mut locs, s, at)
                    .map(|_| (0..locs.len()).map(|i| locs.get(i)).collect())
            })
            .collect(),
        count: re.count(s),
        count_span_bytes: re.count_span_bytes(s),
        replace: re.replace(s, REPL.as_bytes()).into_owned(),
        replace_all: re.replace_all(s, REPL.as_bytes()).into_owned(),
        replacen2: re.replacen(s, 2, REPL.as_bytes()).into_owned(),
        split: re.split(s).map(<[u8]>::to_vec).collect(),
        splitn3: re.splitn(s, 3).map(<[u8]>::to_vec).collect(),
    }
}

impl BCase {
    #[must_use]
    pub fn describe(&self, haystack: &[u8]) -> String {
        let mut s = String::new();
        let _ = write!(
            s,
            "pattern={:?} haystack={:?} bytes=true i={} m={} s={} U={} \
             ({BYTE_ORACLE}) \
             (REGEXITY_FUZZ_SEED={POOL_SEED} REGEXITY_FUZZ_PATTERNS={POOL_PATTERNS} oracles: {ORACLE_VERSIONS})",
            self.pattern,
            haystack,
            self.case_insensitive,
            self.multi_line,
            self.dot_matches_new_line,
            self.swap_greed,
        );
        s
    }

    fn oracle(&self) -> Option<regex::bytes::Regex> {
        regex::bytes::RegexBuilder::new(self.pattern)
            .unicode(false)
            .case_insensitive(self.case_insensitive)
            .multi_line(self.multi_line)
            .dot_matches_new_line(self.dot_matches_new_line)
            .swap_greed(self.swap_greed)
            .build()
            .ok()
    }
}

/// Snapshot one `REGEX_CASES` entry, for tests that inspect the snapshot itself
/// rather than compare it against an oracle.
#[must_use]
pub fn snap_of_regex_case(idx: usize, haystack: &str) -> Snap {
    (REGEX_CASES[idx].eval)(clamp(haystack))
}

/// How many byte-mode cases have a usable `regex::bytes` oracle.
///
/// [`check_bytes`] returns `Ok(())` when the oracle declined a pattern, so a
/// pool the oracle rejected wholesale would pass vacuously and look exactly like
/// one that was checked. The sweeps assert on this.
#[must_use]
pub fn byte_oracles_available() -> usize {
    byte_oracles().iter().filter(|o| o.is_some()).count()
}

fn byte_oracles() -> &'static [Option<regex::bytes::Regex>] {
    static ORACLES: OnceLock<Vec<Option<regex::bytes::Regex>>> = OnceLock::new();
    ORACLES.get_or_init(|| BYTE_CASES.iter().map(BCase::oracle).collect())
}

/// Run one byte-mode differential case against `regex::bytes::Regex`.
///
/// # Errors
///
/// When regexity and the oracle disagree on any field of [`BSnap`].
pub fn check_bytes(idx: usize, haystack: &[u8]) -> Result<Checked, String> {
    let case = &BYTE_CASES[idx];
    if let Some(why) = exclusion::regex(case.pattern) {
        return Ok(Checked::Excluded(why));
    }
    let Some(oracle) = byte_oracles()[idx].as_ref() else {
        return Ok(Checked::Declined);
    };
    let haystack = &haystack[..haystack.len().min(MAX_HAYSTACK)];

    let _guard = watchdog::Guard::enter(|| case.describe(haystack));
    let got = (case.eval)(haystack);

    let want = bsnap_of_regex_oracle(oracle, haystack);

    if got == want {
        Ok(Checked::Compared)
    } else {
        Err(format!(
            "regexity/regex bytes mismatch\n  {}\n  regexity: {got:?}\n  regex:    {want:?}",
            case.describe(haystack)
        ))
    }
}

/// Snapshot an independently compiled Unicode-off byte oracle.
///
/// Out-of-range origins use regexity's documented no-match contract, rather
/// than invoking the reference engine outside its supported search range.
pub fn bsnap_of_regex_oracle(oracle: &regex::bytes::Regex, haystack: &[u8]) -> BSnap {
    let starts = (0..=haystack.len())
        .chain([haystack.len() + 1, usize::MAX])
        .collect::<Vec<_>>();
    let mut locs = oracle.capture_locations();
    let captures_read = oracle
        .captures_read(&mut locs, haystack)
        .map(|_| (0..locs.len()).map(|i| locs.get(i)).collect());

    BSnap {
        is_match: oracle.is_match(haystack),
        is_match_at: starts
            .iter()
            .map(|&at| at <= haystack.len() && oracle.is_match_at(haystack, at))
            .collect(),
        find: oracle.find(haystack).map(|m| (m.start(), m.end())),
        find_at: starts
            .iter()
            .map(|&at| {
                (at <= haystack.len())
                    .then(|| oracle.find_at(haystack, at))
                    .flatten()
                    .map(|m| (m.start(), m.end()))
            })
            .collect(),
        find_iter: oracle
            .find_iter(haystack)
            .map(|m| (m.start(), m.end()))
            .collect(),
        captures: oracle.captures(haystack).map(|c| {
            (0..c.len())
                .map(|i| c.get(i).map(|m| (m.start(), m.end())))
                .collect()
        }),
        captures_at: starts
            .iter()
            .map(|&at| {
                (at <= haystack.len())
                    .then(|| oracle.captures_at(haystack, at))
                    .flatten()
                    .map(|c| {
                        (0..c.len())
                            .map(|i| c.get(i).map(|m| (m.start(), m.end())))
                            .collect()
                    })
            })
            .collect(),
        captures_iter: oracle
            .captures_iter(haystack)
            .map(|c| {
                (0..c.len())
                    .map(|i| c.get(i).map(|m| (m.start(), m.end())))
                    .collect()
            })
            .collect(),
        captures_read,
        captures_read_at: starts
            .iter()
            .map(|&at| {
                (at <= haystack.len())
                    .then(|| oracle.captures_read_at(&mut locs, haystack, at))
                    .flatten()
                    .map(|_| (0..locs.len()).map(|i| locs.get(i)).collect())
            })
            .collect(),
        count: oracle.find_iter(haystack).count(),
        count_span_bytes: oracle.find_iter(haystack).map(|m| m.len()).sum(),
        replace: oracle.replace(haystack, REPL.as_bytes()).into_owned(),
        replace_all: oracle.replace_all(haystack, REPL.as_bytes()).into_owned(),
        replacen2: oracle.replacen(haystack, 2, REPL.as_bytes()).into_owned(),
        split: oracle.split(haystack).map(<[u8]>::to_vec).collect(),
        splitn3: oracle.splitn(haystack, 3).map(<[u8]>::to_vec).collect(),
    }
}

/// Check one byte-mode case against itself compiled without AST reduction.
///
/// # Errors
///
/// When the reduced and unreduced byte matchers disagree.
pub fn check_bytes_reduce(case: &BCase, haystack: &[u8]) -> Result<(), String> {
    let haystack = &haystack[..haystack.len().min(MAX_HAYSTACK_LONG)];
    let _guard = watchdog::Guard::enter(|| case.describe(haystack));
    let got = (case.eval)(haystack);
    let want = (case.eval_unreduced)(haystack);
    if got == want {
        Ok(())
    } else {
        Err(format!(
            "reduction changed the meaning of a byte pattern\n  {}\n  reduced:   {got:?}\n  \
             unreduced: {want:?}",
            case.describe(haystack)
        ))
    }
}

/// One right-to-left case: the same shape as [`Case`], minus every oracle.
///
/// The missing oracle methods are the point. Neither `regex` nor `fancy-regex`
/// has a right-to-left mode, so there is nothing external to differ against, and
/// a type that simply cannot be handed to one makes that a compile-time fact
/// rather than a comment someone has to read. Reduce-parity is the whole check
/// available here -- and it is the check that would have caught `c43434b`, where
/// the two atomicity passes reasoned in pattern order rather than execution
/// order and `r"a\w*"` compiled right-to-left matched nothing at all.
pub struct RtlCase {
    pub pattern: &'static str,
    pub unicode: bool,
    pub case_insensitive: bool,
    pub multi_line: bool,
    pub dot_matches_new_line: bool,
    pub eval: fn(&str) -> Snap,
    /// The same pattern compiled right-to-left with the AST reduction pass
    /// disabled.
    pub eval_unreduced: fn(&str) -> Snap,
}

impl RtlCase {
    #[must_use]
    pub fn describe(&self, haystack: &str) -> String {
        let mut s = String::new();
        let _ = write!(
            s,
            "pattern={:?} haystack={:?} right_to_left=true dialect=DotNet i={} m={} s={} U={} \
             ({RTL_ORACLE}) \
             (REGEXITY_FUZZ_SEED={POOL_SEED} REGEXITY_FUZZ_PATTERNS={POOL_PATTERNS} oracles: {ORACLE_VERSIONS})",
            self.pattern,
            haystack,
            self.case_insensitive,
            self.multi_line,
            self.dot_matches_new_line,
            self.unicode,
        );
        s
    }
}

/// Check one right-to-left case against itself compiled without AST reduction.
///
/// # Errors
///
/// When the reduced and unreduced right-to-left matchers disagree.
pub fn check_rtl_reduce(case: &RtlCase, haystack: &str) -> Result<(), String> {
    let haystack = clamp_to(haystack, MAX_HAYSTACK_LONG);
    let _guard = watchdog::Guard::enter(|| case.describe(haystack));
    let got = (case.eval)(haystack);
    let want = (case.eval_unreduced)(haystack);
    if got == want {
        Ok(())
    } else {
        Err(format!(
            "reduction changed the meaning of a right-to-left pattern\n  {}\n  reduced:   \
             {got:?}\n  unreduced: {want:?}",
            case.describe(haystack)
        ))
    }
}

pub mod external;

include!(concat!(env!("OUT_DIR"), "/fuzz_generated.rs"));

/// Snapshot a compiled `regexity` matcher.
pub fn snap<R>(re: &R, s: &str) -> Snap
where
    R: regexity::Regex,
{
    let starts = s
        .char_indices()
        .map(|(index, _)| index)
        .chain(core::iter::once(s.len()))
        .collect::<Vec<_>>();
    let mut locs = re.capture_locations();
    let captures_read = re
        .captures_read(&mut locs, s)
        .map(|_| (0..locs.len()).map(|i| locs.get(i)).collect());
    let find_at = starts
        .iter()
        .map(|&start| re.find_at(s, start).map(|m| (m.start(), m.end())))
        .collect();
    let captures_at = starts
        .iter()
        .map(|&start| {
            re.captures_at(s, start).map(|c| {
                (0..c.len())
                    .map(|i| c.get(i).map(|m| (m.start(), m.end())))
                    .collect()
            })
        })
        .collect();
    let captures_read_at = starts
        .iter()
        .map(|&start| {
            re.captures_read_at(&mut locs, s, start)
                .map(|_| (0..locs.len()).map(|i| locs.get(i)).collect())
        })
        .collect();

    Snap {
        is_match: re.is_match(s),
        is_match_at: starts
            .iter()
            .map(|&start| re.is_match_at(s, start))
            .collect(),
        find: re.find(s).map(|m| (m.start(), m.end())),
        find_at,
        find_iter: re.find_iter(s).map(|m| (m.start(), m.end())).collect(),
        captures: re.captures(s).map(|c| {
            (0..c.len())
                .map(|i| c.get(i).map(|m| (m.start(), m.end())))
                .collect()
        }),
        captures_at,
        captures_iter: re
            .captures_iter(s)
            .map(|c| {
                (0..c.len())
                    .map(|i| c.get(i).map(|m| (m.start(), m.end())))
                    .collect()
            })
            .collect(),
        captures_read,
        captures_read_at,
        count: re.count(s),
        count_span_bytes: re.count_span_bytes(s),
        replace: re.replace(s, REPL).into_owned(),
        replace_all: re.replace_all(s, REPL).into_owned(),
        replacen2: re.replacen(s, 2, REPL).into_owned(),
        split: re.split(s).map(str::to_owned).collect(),
        splitn3: re.splitn(s, 3).map(str::to_owned).collect(),
    }
}

/// Snapshot every push operation at every valid one-cut partition.
pub fn push_snap<R>(s: &str) -> PushSnap
where
    R: regexity::Regex + regexity::Pushable,
    <R as regexity::Pushable>::Pusher: regexity::Push<str>,
{
    use regexity::{Fields, Push};

    let cuts = s
        .char_indices()
        .map(|(index, _)| index)
        .chain(core::iter::once(s.len()));
    let mut find = Vec::new();
    let mut replacement = Vec::new();
    let mut split = Vec::new();
    for cut in cuts {
        let mut pusher = R::pusher();
        let mut matches = Vec::new();
        pusher.push(&s[..cut], |m| matches.push((m.start(), m.end())));
        pusher.push(&s[cut..], |m| matches.push((m.start(), m.end())));
        pusher.finish(|m| matches.push((m.start(), m.end())));
        find.push(matches);

        let mut pusher = R::pusher();
        let mut output = String::new();
        let mut replacement_template = REPL;
        pusher.push_replace(&s[..cut], &mut replacement_template, &mut output);
        pusher.push_replace(&s[cut..], &mut replacement_template, &mut output);
        pusher.finish_replace(&mut replacement_template, &mut output);
        replacement.push(output);

        let mut pusher = R::pusher();
        let mut fields = Fields::<str>::new();
        pusher.push_split(&s[..cut], &mut fields);
        pusher.push_split(&s[cut..], &mut fields);
        pusher.finish_split(&mut fields);
        split.push(fields.into_vec());
    }
    PushSnap {
        find,
        replacement,
        split,
    }
}

/// Snapshot the `regex` oracle for a default Rust-dialect pattern.
pub fn regex_snap(pattern: &str, s: &str) -> Snap {
    let oracle = regex::Regex::new(pattern).expect("matrix patterns are regex-compatible");
    snap_of_regex_oracle(&oracle, s)
}

/// Snapshot a `regex`-crate oracle the same way [`snap`] snapshots regexity,
/// so the two [`Snap`]s can be compared field by field.
fn snap_of_regex_oracle(oracle: &regex::Regex, haystack: &str) -> Snap {
    let starts = haystack
        .char_indices()
        .map(|(index, _)| index)
        .chain(core::iter::once(haystack.len()))
        .collect::<Vec<_>>();
    let mut locs = oracle.capture_locations();
    let captures_read = oracle
        .captures_read(&mut locs, haystack)
        .map(|_| (0..locs.len()).map(|i| locs.get(i)).collect());
    let find_at = starts
        .iter()
        .map(|&start| {
            oracle
                .find_at(haystack, start)
                .map(|m| (m.start(), m.end()))
        })
        .collect();
    let captures_at = starts
        .iter()
        .map(|&start| {
            oracle.captures_at(haystack, start).map(|c| {
                (0..c.len())
                    .map(|i| c.get(i).map(|m| (m.start(), m.end())))
                    .collect()
            })
        })
        .collect();
    let captures_read_at = starts
        .iter()
        .map(|&start| {
            oracle
                .captures_read_at(&mut locs, haystack, start)
                .map(|_| (0..locs.len()).map(|i| locs.get(i)).collect())
        })
        .collect();
    Snap {
        is_match: oracle.is_match(haystack),
        is_match_at: starts
            .iter()
            .map(|&start| oracle.is_match_at(haystack, start))
            .collect(),
        find: oracle.find(haystack).map(|m| (m.start(), m.end())),
        find_at,
        find_iter: oracle
            .find_iter(haystack)
            .map(|m| (m.start(), m.end()))
            .collect(),
        captures: oracle.captures(haystack).map(|c| {
            (0..c.len())
                .map(|i| c.get(i).map(|m| (m.start(), m.end())))
                .collect()
        }),
        captures_at,
        captures_iter: oracle
            .captures_iter(haystack)
            .map(|c| {
                (0..c.len())
                    .map(|i| c.get(i).map(|m| (m.start(), m.end())))
                    .collect()
            })
            .collect(),
        captures_read,
        captures_read_at,
        count: oracle.find_iter(haystack).count(),
        count_span_bytes: oracle.find_iter(haystack).map(|m| m.len()).sum(),
        replace: oracle.replace(haystack, REPL).into_owned(),
        replace_all: oracle.replace_all(haystack, REPL).into_owned(),
        replacen2: oracle.replacen(haystack, 2, REPL).into_owned(),
        split: oracle.split(haystack).map(str::to_owned).collect(),
        splitn3: oracle.splitn(haystack, 3).map(str::to_owned).collect(),
    }
}

impl Case {
    fn regex_oracle(&self) -> Option<regex::Regex> {
        regex::RegexBuilder::new(self.pattern)
            .unicode(self.unicode)
            .case_insensitive(self.case_insensitive)
            .multi_line(self.multi_line)
            .dot_matches_new_line(self.dot_matches_new_line)
            .swap_greed(self.swap_greed)
            .size_limit(1 << 22)
            .build()
            .ok()
    }

    /// Build the `fancy-regex` oracle with a **bounded** backtracking budget.
    fn fancy_oracle(&self) -> Option<fancy_regex::Regex> {
        let mut inline = String::new();
        if self.case_insensitive {
            inline.push('i');
        }
        if self.multi_line {
            inline.push('m');
        }
        if self.dot_matches_new_line {
            inline.push('s');
        }
        if self.swap_greed {
            inline.push('U');
        }
        if !self.unicode {
            inline.push_str("-u");
        }
        let pattern = if inline.is_empty() {
            self.pattern.to_string()
        } else {
            format!("(?{inline}:{})", self.pattern)
        };

        fancy_regex::RegexBuilder::new(&pattern)
            .backtrack_limit(BACKTRACK_LIMIT)
            .build()
            .ok()
    }

    /// The failure report, which names the *provenance* of the oracle and not
    /// just the case.
    ///
    /// A reader who sees a `Pcre` disagreement needs to know before anything
    /// else that the other side is `fancy-regex` rather than PCRE, because that
    /// decides whether the finding is a regexity bug or a difference between two
    /// backtrackers. Printing it costs a line and removes the step where someone
    /// has to go and find that out.
    pub fn describe(&self, haystack: &str) -> String {
        let mut s = String::new();
        let provenance = oracle_for(self.dialect).map_or_else(
            || format!("no oracle declared for dialect {}", self.dialect),
            |o| o.to_string(),
        );
        let _ = write!(
            s,
            "pattern={:?} haystack={:?} dialect={} unicode={} i={} m={} s={} U={} \
             ({provenance}) \
             (REGEXITY_FUZZ_SEED={POOL_SEED} REGEXITY_FUZZ_PATTERNS={POOL_PATTERNS} oracles: {ORACLE_VERSIONS})",
            self.pattern,
            haystack,
            self.dialect,
            self.unicode,
            self.case_insensitive,
            self.multi_line,
            self.dot_matches_new_line,
            self.swap_greed,
        );
        s
    }
}

/// Truncate `s` to at most [`MAX_HAYSTACK`] bytes, respecting char boundaries.
fn clamp(s: &str) -> &str {
    clamp_to(s, MAX_HAYSTACK)
}

fn clamp_to(s: &str, max: usize) -> &str {
    if s.len() <= max {
        return s;
    }
    let mut end = max;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

/// The characters fuzzed haystacks are drawn from.
///
/// Bolero generates arbitrary `String`s, but arbitrary Unicode is a poor fit
/// here: patterns are built from a six-character alphabet, so a random code
/// point almost never participates in a match and the run degenerates into
/// testing "no match" over and over. Projecting onto a curated alphabet raises
/// the hit rate by orders of magnitude while still covering the awkward cases
/// (case pairs, combining marks, astral plane, line terminators).
///
/// The UTS#18 `\w` members and the case-folding outliers are deliberately
/// **included**: they are the differential regression coverage for those two
/// behaviors.
const ALPHABET: &[char] = &[
    'a', 'b', 'c', 'A', 'B', 'C', '0', '1', '_', '-', ' ', '\t', '\n', '\r', 'é', 'É',
    '\u{0300}', // Mn combining grave
    '中',       // Lo
    '𝔞',        // Ll, astral plane
    // UTS#18 `\w` members that exercise each non-`L*` branch of `is_word_char`.
    '\u{2167}', // Nl, Roman numeral eight
    '\u{24D0}', // Other_Alphabetic So, circled latin small a
    '\u{0903}', // Mc, Devanagari sign visarga
    '\u{0488}', // Me, combining cyrillic hundred thousands sign
    '\u{200D}', // Join_Control, ZWJ
    // Characters where simple case *folding* differs from case *mapping*.
    '\u{00DF}', // ß, folds with ẞ U+1E9E although it uppercases to "SS"
    '\u{1E9E}', // ẞ
    '\u{0131}', // ı, uppercases to 'I' but is excluded from folding
    '\u{212A}', // Kelvin sign, folds with 'k'
    '\u{017F}', // ſ long s, folds with 's'
];

/// Project an arbitrary fuzzer-generated string onto the fuzz alphabet.
#[must_use]
pub fn project(s: &str) -> String {
    s.chars()
        .take(MAX_HAYSTACK)
        .map(|c| ALPHABET[(c as usize) % ALPHABET.len()])
        .collect()
}

/// Lazily-built oracle pools.
///
/// Oracle construction dominates the cost of a differential check (compiling a
/// `regex` is orders of magnitude slower than running one), so each pattern's
/// oracle is built once and reused across every haystack. Rebuilding per call
/// made the corpus sweep take two minutes; caching brings it to seconds.
fn regex_oracles() -> &'static [Option<regex::Regex>] {
    static ORACLES: OnceLock<Vec<Option<regex::Regex>>> = OnceLock::new();
    ORACLES.get_or_init(|| REGEX_CASES.iter().map(Case::regex_oracle).collect())
}

fn fancy_oracles() -> &'static [Option<fancy_regex::Regex>] {
    static ORACLES: OnceLock<Vec<Option<fancy_regex::Regex>>> = OnceLock::new();
    ORACLES.get_or_init(|| FANCY_CASES.iter().map(Case::fancy_oracle).collect())
}

/// Every compiled case, across all five forward dialect pools.
///
/// Reduction is dialect-independent — it rewrites the AST before any dialect
/// specific emission — so the reduce-parity check has no reason to look at only
/// one pool, and the backtracking pools carry exactly the constructs (atomic
/// groups, backreferences, lookaround) whose rewrite gates are most delicate.
#[must_use]
pub fn all_cases() -> Vec<&'static Case> {
    [REGEX_CASES, FANCY_CASES, JS_CASES, PY_CASES, DOTNET_CASES]
        .into_iter()
        .flatten()
        .collect()
}

/// Check one case against itself compiled without the AST reduction pass.
///
/// This is the only oracle that needs no second engine, so it applies to every
/// generated pattern rather than to the subset some external engine can also
/// express. It targets `reduce.rs` directly: an end-to-end differential catches
/// a broken rewrite only when a corpus pattern happens to trigger it *and* a
/// corpus haystack happens to distinguish the results, whereas this compiles
/// every pattern both ways and compares.
///
/// Returns `Err(report)` on disagreement.
///
/// # Errors
///
/// When the reduced and unreduced matchers disagree on any field of [`Snap`].
pub fn check_reduce(case: &Case, haystack: &str) -> Result<(), String> {
    check_reduce_to(case, haystack, MAX_HAYSTACK)
}

/// [`check_reduce`] with an explicit haystack cap.
///
/// Both sides are regexity, so the only runaway risk is regexity's own
/// backtracker, which the watchdog covers.
///
/// # Errors
///
/// When the reduced and unreduced matchers disagree on any field of [`Snap`].
pub fn check_reduce_to(case: &Case, haystack: &str, max: usize) -> Result<(), String> {
    let haystack = clamp_to(haystack, max);
    let _guard = watchdog::Guard::enter(|| case.describe(haystack));
    let got = (case.eval)(haystack);
    let want = (case.eval_unreduced)(haystack);
    if got == want {
        Ok(())
    } else {
        Err(format!(
            "reduction changed the meaning of a pattern\n  {}\n  reduced:   {got:?}\n  \
             unreduced: {want:?}",
            case.describe(haystack)
        ))
    }
}

/// Check one case against itself compiled without the emit-stage search
/// heuristics.
///
/// The sibling of [`check_reduce`], aimed at the other optimization seam in the
/// compile pipeline. `reduce` rewrites *what* is matched; the emit heuristics
/// decide *where* it is attempted -- which haystack positions a search may skip
/// without looking at them. That makes their failure mode quieter: a rewrite bug
/// tends to change a span, while a prefilter that skips a position a match
/// begins at simply reports no match, which is indistinguishable from a haystack
/// that genuinely does not match.
///
/// Each is guarded by a hand-written side condition -- `backward_safe`,
/// `backward_atomicity_valid`, the `min_length == 0` rejection, the
/// backreference exclusion on the forward pre-check -- and, as with reduction, a
/// bug in one of those *gates* enables an unsound heuristic silently rather than
/// failing. Compiling every pattern both ways and comparing is the only check
/// that reaches them directly.
///
/// Returns `Err(report)` on disagreement.
///
/// # Errors
///
/// When the optimized and unoptimized matchers disagree on any field of [`Snap`].
pub fn check_heuristics(case: &Case, haystack: &str) -> Result<(), String> {
    check_heuristics_to(case, haystack, MAX_HAYSTACK)
}

/// [`check_heuristics`] with an explicit haystack cap.
///
/// # Errors
///
/// When the optimized and unoptimized matchers disagree on any field of [`Snap`].
pub fn check_heuristics_to(case: &Case, haystack: &str, max: usize) -> Result<(), String> {
    let haystack = clamp_to(haystack, max);
    let _guard = watchdog::Guard::enter(|| case.describe(haystack));
    let got = (case.eval)(haystack);
    let want = (case.eval_unheuristic)(haystack);
    if got == want {
        Ok(())
    } else {
        Err(format!(
            "a search heuristic changed the meaning of a pattern\n  {}\n  \
             with heuristics:    {got:?}\n  without heuristics: {want:?}",
            case.describe(haystack)
        ))
    }
}

/// Whether a differential check actually compared anything.
///
/// An oracle that declines a pattern -- because it cannot express it, or because
/// it hit its own backtrack limit -- is not a failure, so these checks return
/// `Ok`. But counting those cells as "checked" makes a sweep's non-vacuity floor
/// meaningless: if the generator and the oracle drifted until every case were
/// declined, the loop would still run, the count would still be large, and the
/// sweep would stay green having compared nothing. Callers need to tell the two
/// apart to assert a floor that means something.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Checked {
    /// regexity's answer was compared against the oracle's.
    Compared,
    /// The oracle declined; nothing was compared.
    Declined,
    /// The comparison was skipped because the oracle is known to be wrong for
    /// this shape.
    ///
    /// Distinct from [`Declined`](Self::Declined) because the two decay
    /// differently and need watching differently. An oracle declines when it
    /// cannot express a pattern, which is a fact about the generator drifting
    /// away from the oracle's feature set; an exclusion is a hole this harness
    /// cut deliberately, and one that grows is a hole this harness is widening
    /// on itself. Both are counted, and each exclusion is counted by reason.
    Excluded(Exclusion),
}

/// Run one differential case against the `regex` oracle.
///
/// `idx` indexes [`REGEX_CASES`].
///
/// # Errors
///
/// Returns `Err(report)` on a genuine mismatch between `regexity` and the
/// oracle, where `report` describes the disagreement. Returns `Ok(())` when the
/// two engines agree, and also when the oracle declined the pattern — a pattern
/// `regex` cannot express is not evidence of a defect.
pub fn check_regex(idx: usize, haystack: &str) -> Result<Checked, String> {
    check_regex_to(idx, haystack, MAX_HAYSTACK)
}

/// [`check_regex`] with an explicit haystack cap.
///
/// Safe to run long: the `regex` crate oracle is linear-time by construction, so
/// only regexity's side can run away, and the watchdog covers that.
///
/// # Errors
///
/// When regexity and the `regex` oracle disagree.
pub fn check_regex_to(idx: usize, haystack: &str, max: usize) -> Result<Checked, String> {
    let case = &REGEX_CASES[idx];
    if let Some(why) = exclusion::regex(case.pattern) {
        return Ok(Checked::Excluded(why));
    }
    let Some(oracle) = regex_oracles()[idx].as_ref() else {
        return Ok(Checked::Declined);
    };
    let haystack = clamp_to(haystack, max);

    let _guard = watchdog::Guard::enter(|| case.describe(haystack));
    let got = (case.eval)(haystack);
    let want = snap_of_regex_oracle(oracle, haystack);

    if got == want {
        Ok(Checked::Compared)
    } else {
        Err(format!(
            "regexity/regex mismatch\n  {}\n  regexity: {got:?}\n  regex:    {want:?}",
            case.describe(haystack)
        ))
    }
}

/// T1: run one case from [`BACKEND_FORCE_CASES`] against the `regex` oracle.
///
/// Unlike [`check_regex`], `case.eval` here was compiled with
/// `RegexBuilder::force_backend` pinned to `case.forced_backend` and
/// `build.rs` has already confirmed the pin took effect (`CodegenFacts`'s
/// `backends.chosen` matched the request) before emitting the case -- so a
/// mismatch here is specifically that backend disagreeing with the semantic
/// oracle, not merely "regexity" in the abstract. This is the differential
/// side of forcing every eligible backend (T1): [`execution_plan.rs`][pin]
/// pins the *shape* of the forced portfolio, and this exercises the *answers*
/// every forced case produces across the full [`Snap`] surface -- spans,
/// captures, replacement, split and empty-match advancement alike.
///
/// [pin]: https://docs.rs/regexity_macros_impl (crate-internal `tests/execution_plan.rs`)
///
/// # Errors
///
/// Returns `Err(report)` when the forced backend and the `regex` oracle
/// disagree. Returns `Ok(Checked::Declined)` when the oracle itself cannot
/// express the pattern, which is not evidence of a defect in the forced
/// backend.
pub fn check_backend_force(case: &Case, haystack: &str) -> Result<Checked, String> {
    check_backend_force_to(case, haystack, MAX_HAYSTACK)
}

/// [`check_backend_force`] with an explicit, UTF-8-safe haystack cap.
///
/// Large caps are intended only for curated, bounded-work fixtures, not the
/// unrestricted backtracking pool. Every existing snapshot field is retained,
/// including searches from every valid UTF-8 origin.
///
/// # Errors
///
/// When the forced backend and the independent oracle disagree.
pub fn check_backend_force_to(case: &Case, haystack: &str, max: usize) -> Result<Checked, String> {
    if let Some(why) = exclusion::regex(case.pattern) {
        return Ok(Checked::Excluded(why));
    }
    let Some(oracle) = case.regex_oracle() else {
        return Ok(Checked::Declined);
    };
    let haystack = clamp_to(haystack, max);

    let _guard = watchdog::Guard::enter(|| case.describe(haystack));
    let got = (case.eval)(haystack);
    let want = snap_of_regex_oracle(&oracle, haystack);

    if got.count != got.find_iter.len()
        || got.count_span_bytes != got.find_iter.iter().map(|&(a, b)| b - a).sum::<usize>()
        || got.captures.as_ref().and_then(|caps| caps[0]) != got.find
        || got
            .captures_iter
            .iter()
            .map(|caps| caps[0])
            .collect::<Vec<_>>()
            != got.find_iter.iter().copied().map(Some).collect::<Vec<_>>()
    {
        return Err(format!(
            "forced backend {:?} has inconsistent Count/span/capture observations\n  {}\n  {got:?}",
            case.forced_backend,
            case.describe(haystack)
        ));
    }

    if got == want {
        Ok(Checked::Compared)
    } else {
        Err(format!(
            "forced backend {:?}/regex mismatch\n  {}\n  regexity: {got:?}\n  regex:    {want:?}",
            case.forced_backend,
            case.describe(haystack)
        ))
    }
}

/// Run one differential case against the `fancy-regex` oracle.
///
/// `idx` indexes [`FANCY_CASES`].
///
/// # Errors
///
/// Returns `Err(report)` on a genuine mismatch between `regexity` and the
/// oracle. A backtrack-limit overrun inside `fancy-regex` is *not* reported as
/// an error: that is a resource verdict rather than a correctness one, so the
/// case is skipped and `Ok(())` returned.
pub fn check_fancy(idx: usize, haystack: &str) -> Result<Checked, String> {
    let case = &FANCY_CASES[idx];
    let haystack = clamp(haystack);
    if let Some(why) = exclusion::fancy(case, haystack) {
        return Ok(Checked::Excluded(why));
    }
    let Some(oracle) = fancy_oracles()[idx].as_ref() else {
        return Ok(Checked::Declined);
    };

    let _guard = watchdog::Guard::enter(|| case.describe(haystack));
    let got = (case.eval)(haystack);

    let (Ok(is_match), Ok(first)) = (oracle.is_match(haystack), oracle.find(haystack)) else {
        return Ok(Checked::Declined);
    };

    let mut find_iter = Vec::new();
    for m in oracle.find_iter(haystack) {
        let Ok(m) = m else {
            return Ok(Checked::Declined);
        };
        find_iter.push((m.start(), m.end()));
    }

    let Ok(caps) = oracle.captures(haystack) else {
        return Ok(Checked::Declined);
    };

    let got = got.core();
    let want = Core {
        is_match,
        find: first.map(|m| (m.start(), m.end())),
        find_iter,
        captures: caps.map(|c| {
            (0..c.len())
                .map(|i| c.get(i).map(|m| (m.start(), m.end())))
                .collect()
        }),
    };

    if got == want {
        Ok(Checked::Compared)
    } else {
        Err(format!(
            "regexity/fancy-regex mismatch\n  {}\n  regexity:    {got:?}\n  fancy-regex: {want:?}",
            case.describe(haystack)
        ))
    }
}
