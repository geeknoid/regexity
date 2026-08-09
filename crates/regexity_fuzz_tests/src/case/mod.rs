pub(crate) mod bytes;
pub(crate) mod growth;
pub(crate) mod operation_force;
pub(crate) mod rtl;

use crate::external::oracle_for;
use crate::{
    BACKTRACK_LIMIT, DOTNET_CASES, FANCY_CASES, JS_CASES, ORACLE_VERSIONS, POOL_PATTERNS,
    POOL_SEED, PY_CASES, REGEX_CASES, Snap,
};
use std::fmt::Write as _;
use std::sync::OnceLock;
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
    /// Reduction is an optimization, so this must produce the same [`crate::Snap`] as
    /// [`eval`](Self::eval) on every haystack. It is a *self*-differential
    /// oracle: unlike the external engines it needs no shared feature subset, so
    /// it covers patterns no other oracle can express.
    pub eval_unreduced: fn(&str) -> Snap,
    /// The same pattern compiled with the emit-stage search heuristics disabled.
    ///
    /// Prefilter selection, the reverse inner-literal walk, the trailing
    /// class-pair anchor, start analysis and leading-run fusion are likewise
    /// optimizations, so this too must produce the same [`crate::Snap`] as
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

impl Case {
    pub(super) fn regex_oracle(&self) -> Option<regex::Regex> {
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

/// Lazily-built oracle pools.
///
/// Oracle construction dominates the cost of a differential check (compiling a
/// `regex` is orders of magnitude slower than running one), so each pattern's
/// oracle is built once and reused across every haystack. Rebuilding per call
/// made the corpus sweep take two minutes; caching brings it to seconds.
pub(super) fn regex_oracles() -> &'static [Option<regex::Regex>] {
    static ORACLES: OnceLock<Vec<Option<regex::Regex>>> = OnceLock::new();
    ORACLES.get_or_init(|| REGEX_CASES.iter().map(Case::regex_oracle).collect())
}

pub(super) fn fancy_oracles() -> &'static [Option<fancy_regex::Regex>] {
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
