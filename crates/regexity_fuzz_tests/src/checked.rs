use crate::case::bytes::byte_oracles;
use crate::case::{fancy_oracles, regex_oracles};
use crate::exclusion::Exclusion;
use crate::input::{clamp, clamp_to};
use crate::snap::snap_of_regex_oracle;
use crate::{
    BCase, BYTE_CASES, Case, Core, FANCY_CASES, MAX_HAYSTACK, MAX_HAYSTACK_LONG, REGEX_CASES,
    RtlCase, bsnap_of_regex_oracle, exclusion, watchdog,
};
/// Run one byte-mode differential case against `regex::bytes::Regex`.
///
/// # Errors
///
/// When regexity and the oracle disagree on any field of [`crate::BSnap`].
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

/// Run one forced byte-mode differential case against `regex::bytes::Regex`.
///
/// # Errors
///
/// When the forced byte backend and `regex::bytes::Regex` disagree on any
/// field of [`crate::BSnap`], or when count/span/capture fields disagree internally.
pub fn check_byte_backend_force(case: &BCase, haystack: &[u8]) -> Result<Checked, String> {
    if let Some(why) = exclusion::regex(case.pattern) {
        return Ok(Checked::Excluded(why));
    }
    let Some(oracle) = case.oracle() else {
        return Ok(Checked::Declined);
    };
    let haystack = &haystack[..haystack.len().min(MAX_HAYSTACK)];

    let _guard = watchdog::Guard::enter(|| case.describe(haystack));
    let got = (case.eval)(haystack);
    let want = bsnap_of_regex_oracle(&oracle, haystack);

    if got.count != got.find_iter.len()
        || got.count_span_bytes != got.find_iter.iter().map(|&(a, b)| b - a).sum::<usize>()
        || got.captures.as_ref().and_then(|caps| caps[0]) != got.find
        || got
            .captures_iter
            .iter()
            .map(|caps| caps[0])
            .collect::<Vec<_>>()
            != got.find_iter.iter().copied().map(Some).collect::<Vec<_>>()
        || got.captures_read != got.captures
    {
        return Err(format!(
            "forced byte backend {:?} has inconsistent Count/span/capture observations\n  {}\n  {got:?}",
            case.forced_backend,
            case.describe(haystack)
        ));
    }

    if got == want {
        Ok(Checked::Compared)
    } else {
        Err(format!(
            "forced byte backend {:?}/regex::bytes mismatch\n  {}\n  regexity: {got:?}\n  regex:    {want:?}",
            case.forced_backend,
            case.describe(haystack)
        ))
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
/// When the reduced and unreduced matchers disagree on any field of [`crate::Snap`].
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
/// When the reduced and unreduced matchers disagree on any field of [`crate::Snap`].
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
/// When the optimized and unoptimized matchers disagree on any field of [`crate::Snap`].
pub fn check_heuristics(case: &Case, haystack: &str) -> Result<(), String> {
    check_heuristics_to(case, haystack, MAX_HAYSTACK)
}

/// [`check_heuristics`] with an explicit haystack cap.
///
/// # Errors
///
/// When the optimized and unoptimized matchers disagree on any field of [`crate::Snap`].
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

/// T1: run one case from [`BACKEND_FORCE_CASES`](crate::BACKEND_FORCE_CASES) against the `regex` oracle.
///
/// Unlike [`check_regex`], `case.eval` here was compiled with
/// `RegexBuilder::force_backend` pinned to `case.forced_backend` and
/// `build.rs` has already confirmed the pin took effect (`CodegenFacts`'s
/// `backends.chosen` matched the request) before emitting the case -- so a
/// mismatch here is specifically that backend disagreeing with the semantic
/// oracle, not merely "regexity" in the abstract. This is the differential
/// side of forcing every eligible backend (T1): [`execution_plan.rs`][pin]
/// pins the *shape* of the forced portfolio, and this exercises the *answers*
/// every forced case produces across the full [`crate::Snap`] surface -- spans,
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
