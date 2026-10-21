//! Leftmost-search orchestration, capture assembly, and replace/split helpers.
//!
//! Generated matchers pass function items into these generics so each call
//! monomorphizes and inlines back to optimal, pattern-specific code.

use alloc::vec::Vec;
use core::iter::once;

use crate::{CaptureLocations, Captures, Haystack, Match, Regex};

use super::{
    nfa::{PikeTables, SpanWorkspace, starts_at_zero},
    unicode::{prev_pos, step_forward},
};

/// The capture-slot array a generated matcher fills in: `N` byte-span slots.
pub type Caps<const N: usize> = [Option<(usize, usize)>; N];

/// Whether a match span `[start, end)` is empty.
///
/// Extracted and skipped so that inverting the comparison — a mutation whose only
/// effect is to spin an empty-match loop forever — is not reported as a survivor
/// that a mutation test could "kill" solely by timing out.
#[cfg_attr(test, mutants::skip)]
#[inline]
pub(crate) fn is_empty_match(start: usize, end: usize) -> bool {
    start == end
}

/// Advance a byte index by one, guaranteeing forward progress.
///
/// Extracted and skipped so that mutating the `+ 1` into a non-advancing form
/// (which only ever hangs a scan loop) is not reported as a timeout-only survivor.
#[cfg_attr(test, mutants::skip)]
#[inline]
pub(crate) fn advance_index(at: usize) -> usize {
    at + 1
}

/// The candidate position `next` for a forward scan told to start at `floor`, or
/// `None` if the scan regressed *before* `floor`.
///
/// A correct matcher never resumes earlier than `floor`, so the `None` arm never
/// fires in practice; it exists only so that a mutated scan or prefilter returning
/// a fixed or earlier position terminates the loop (yielding a wrong result the
/// suite catches) instead of spinning forever.
#[cfg_attr(test, mutants::skip)]
#[inline]
pub(crate) fn forward_candidate(next: usize, floor: usize) -> Option<usize> {
    (next >= floor).then_some(next)
}

/// Reject a search origin that would produce an unsliceable span.
///
/// Over `str`, a `start` inside a multi-byte character makes the matcher report
/// a span beginning mid-character; the failure would otherwise surface much
/// later, from [`Match::as_str`](crate::Match::as_str), as a panic that blames
/// the haystack rather than the call that caused it.
///
/// # Panics
///
/// Panics if `start` is not a character boundary of `haystack`.
/// Whether a match of at least `min_len` characters cannot fit in what remains of
/// `haystack` after `start`.
///
/// Every character is at least one byte, so a remainder shorter than `min_len`
/// bytes cannot hold one -- a whole search rejected by one comparison.
///
/// This is the *outer* gate, run once per search by the generated `find_at`,
/// `captures_at` and `captures_read_at`. The equivalent check inside `run_from`
/// is restricted to start-anchored patterns, because for an unanchored pattern
/// `run_from` is the body of the counting and iteration loops and a check there
/// cost 5.3% on `loop/general`. Here the value is loop-invariant by construction:
/// it depends only on the haystack length, the start, and a compile-time
/// constant.
///
/// Lookbehind is unaffected: the characters it needs sit *before* `start`, which
/// this never counts.
#[inline]
#[must_use]
pub fn too_short<H: Haystack + ?Sized>(haystack: &H, start: usize, min_len: usize) -> bool {
    haystack.as_bytes().len().saturating_sub(start) < min_len
}

#[inline]
pub fn check_start<H: Haystack + ?Sized>(haystack: &H, start: usize) {
    assert!(
        haystack.is_valid_start(start),
        "start index is not a character boundary",
    );
}

/// Forward leftmost search: scan starts via `next_start` and invoke `entry`.
/// Generated matchers pass function items so this monomorphizes and inlines.
#[inline]
pub fn run_forward<const N: usize, NS, E>(
    bytes: &[u8],
    utf8: bool,
    from: usize,
    next_start: NS,
    mut entry: E,
) -> Option<(usize, usize, Caps<N>)>
where
    NS: Fn(&[u8], usize) -> Option<usize>,
    // `FnMut`, not `Fn`: a memoizing matcher passes a closure holding the search's
    // one memo table, which has to outlive the start-position loop below.
    E: FnMut(&[u8], &mut Caps<N>, usize) -> Option<usize>,
{
    let n = bytes.len();
    let mut start = from;
    loop {
        // A forward scan never resumes before where it was told to start; if a
        // mutated `next_start` regresses, terminate rather than loop forever.
        start = forward_candidate(next_start(bytes, start)?, start)?;
        let mut caps: Caps<N> = [None; N];
        if let Some(end) = entry(bytes, &mut caps, start) {
            return Some((start, end, caps));
        }

        if start >= n {
            return None;
        }

        // Advance to the next char boundary.
        start = step_forward(bytes, start, utf8);
    }
}

/// Forward leftmost search that skips redundant starts inside a failed leading
/// run.
///
/// `skip_run` returns the first position after the run beginning at `start`.
/// Generated matchers use this only when every later start in that run offers a
/// strict subset of the failed attempt's possibilities.
#[inline]
pub fn run_forward_skip_run<const N: usize, NS, S, E>(
    bytes: &[u8],
    utf8: bool,
    from: usize,
    next_start: NS,
    skip_run: S,
    mut entry: E,
) -> Option<(usize, usize, Caps<N>)>
where
    NS: Fn(&[u8], usize) -> Option<usize>,
    S: Fn(&[u8], usize) -> usize,
    E: FnMut(&[u8], &mut Caps<N>, usize) -> Option<usize>,
{
    let n = bytes.len();
    let mut start = from;
    loop {
        start = forward_candidate(next_start(bytes, start)?, start)?;
        let mut caps: Caps<N> = [None; N];
        if let Some(end) = entry(bytes, &mut caps, start) {
            return Some((start, end, caps));
        }
        if start >= n {
            return None;
        }
        let stepped = step_forward(bytes, start, utf8);
        start = skip_run(bytes, start).max(stepped);
    }
}

/// Forward search whose scanner also returns the byte endpoint of a leading run
/// it has already validated.
#[inline]
pub fn run_forward_confirmed<const N: usize, NS, E>(
    bytes: &[u8],
    utf8: bool,
    from: usize,
    next_start: NS,
    mut entry: E,
) -> Option<(usize, usize, Caps<N>)>
where
    NS: Fn(&[u8], usize) -> Option<(usize, usize)>,
    E: FnMut(&[u8], &mut Caps<N>, usize) -> Option<usize>,
{
    let n = bytes.len();
    let mut floor = from;
    loop {
        let (start, confirmed_end) = next_start(bytes, floor)?;
        let start = forward_candidate(start, floor)?;
        let mut caps: Caps<N> = [None; N];
        if let Some(end) = entry(bytes, &mut caps, confirmed_end) {
            return Some((start, end, caps));
        }
        if start >= n {
            return None;
        }
        floor = step_forward(bytes, start, utf8);
    }
}

/// Right-to-left search.
///
/// Attempts a full (backward) match ending at each position from `end` toward the
/// start of input, stepping back a character on failure. Returns the rightmost
/// match whose end is `<= end`.
#[inline]
pub fn run_backward_from<const N: usize, E>(
    bytes: &[u8],
    utf8: bool,
    end: usize,
    mut entry: E,
) -> Option<(usize, usize, Caps<N>)>
where
    E: FnMut(&[u8], &mut Caps<N>, usize) -> Option<usize>,
{
    let mut start = end;
    loop {
        let mut caps: Caps<N> = [None; N];
        if let Some(left) = entry(bytes, &mut caps, start) {
            return Some((left, start, caps));
        }
        if start == 0 {
            return None;
        }
        start = prev_pos(bytes, start, utf8);
    }
}

/// Count non-overlapping leftmost matches, driving `run_from` and handling
/// empty-match advancement.
///
/// This is the one driver that does **not** run [`cursor::step`], and the
/// exception is measured rather than assumed. Nine ways of routing it through
/// the shared rule were tried — a resumable `step`, a callback `walk`, a
/// dedicated counting driver, with and without an enum payload, a latch, a
/// non-capturing probe, and `inline(always)` — and every one of them costs
/// exactly one extra instruction per match in the `memchr`-driven class scans,
/// worth 1.3% on `class/stop-1`. Every other case is unaffected, so the cost is
/// specific to a loop whose body is otherwise almost nothing.
///
/// The duplicated rule is therefore pinned instead of trusted:
/// `count_agrees_with_the_shared_cursor` in `tests/coverage_runtime.rs` asserts
/// this loop and `find_iter` report the same number of matches across the
/// patterns where they could disagree — empty matches, anchors, and multi-byte
/// stepping. If they ever drift, that test fails rather than a user's results.
///
/// [`cursor::step`]: crate::cursor::step
#[inline]
pub fn count_matches<const N: usize, R>(
    bytes: &[u8],
    utf8: bool,
    min_len: usize,
    run_from: R,
    bump_after_empty: bool,
) -> usize
where
    R: Fn(&[u8], usize) -> Option<(usize, usize, Caps<N>)>,
{
    let n = bytes.len();
    // A match needs `min_len` characters, each at least one byte, so a shorter
    // haystack cannot contain one. Checked once here rather than per attempt: the
    // value depends only on the haystack length and a compile-time constant, so
    // it is loop-invariant, and putting it in the loop body is what cost 5.3% on
    // `loop/general` when this was first tried.
    if n < min_len {
        return 0;
    }
    let mut at = 0usize;
    let mut count = 0usize;
    let mut last_end: Option<usize> = None;
    while let Some((s, e, _)) = run_from(bytes, at) {
        let empty = is_empty_match(s, e);
        if empty && last_end == Some(e) {
            if e >= n {
                break;
            }
            at = step_forward(bytes, e, utf8);
            continue;
        }
        count += 1;
        last_end = Some(e);
        if empty {
            if e >= n {
                break;
            }
            // See `Cursor::bump_after_empty`: a `\K` match reported empty may
            // still have consumed input, so the position it ended at is one a
            // later match can start from.
            at = if bump_after_empty {
                step_forward(bytes, e, utf8)
            } else {
                e
            };
        } else {
            at = e;
            if at >= n {
                break;
            }
        }
    }
    count
}

/// Count non-overlapping matches from a whole-span-only runner.
#[inline]
#[must_use]
pub fn count_spans<R>(bytes: &[u8], utf8: bool, min_len: usize, mut run_from: R) -> usize
where
    R: FnMut(&[u8], usize) -> Option<(usize, usize)>,
{
    let n = bytes.len();
    if n < min_len {
        return 0;
    }
    let mut at = 0usize;
    let mut count = 0usize;
    let mut last_end: Option<usize> = None;
    while let Some((s, e)) = run_from(bytes, at) {
        let empty = is_empty_match(s, e);
        if empty && last_end == Some(e) {
            if e >= n {
                break;
            }
            at = step_forward(bytes, e, utf8);
            continue;
        }
        count += 1;
        last_end = Some(e);
        if empty {
            if e >= n {
                break;
            }
            at = step_forward(bytes, e, utf8);
        } else {
            at = e;
            if at >= n {
                break;
            }
        }
    }
    count
}

/// Count indexed Pike spans, retaining search buffers for this call only.
///
/// `prepare` applies generated search guards and returns the first candidate
/// position. Rejected candidates do not allocate a workspace.
///
/// # Panics
///
/// If `prepare` returns a position past the end of the haystack.
#[inline]
#[must_use]
pub fn count_spans_indexed<F>(
    prog: &PikeTables<'_>,
    haystack: &[u8],
    min_len: usize,
    mut prepare: F,
) -> usize
where
    F: FnMut(&[u8], usize) -> Option<usize>,
{
    if haystack.len() < min_len {
        return 0;
    }
    let Some(first) = prepare(haystack, 0) else {
        return 0;
    };
    count_prepared_spans_indexed::<false, _, _>(prog, haystack, first, prepare, |_, _| None)
}

/// Count indexed Pike spans with a proven whole-span shortcut.
///
/// `shortcut` must return the same leftmost span as the Pike search, or `None`
/// to retain the ordinary search. Preparation and empty-match progress are
/// identical to [`count_spans_indexed`].
///
/// # Panics
///
/// If preparation returns a position past the haystack, or the shortcut
/// returns a reversed, out-of-bounds, or earlier-than-prepared span.
#[inline]
#[must_use]
pub fn count_spans_indexed_shortcut<F, S>(
    prog: &PikeTables<'_>,
    haystack: &[u8],
    min_len: usize,
    mut prepare: F,
    mut shortcut: S,
) -> usize
where
    F: FnMut(&[u8], usize) -> Option<usize>,
    S: FnMut(&[u8], usize) -> Option<(usize, usize)>,
{
    if haystack.len() < min_len {
        return 0;
    }
    let Some(first) = prepare(haystack, 0) else {
        return 0;
    };
    count_prepared_spans_indexed::<true, _, _>(prog, haystack, first, prepare, |bytes, at| {
        shortcut(bytes, at).map(|(start, end)| IndexedSpanShortcut::Match { start, end })
    })
}

/// A structurally proven indexed Count search result or prefix handoff.
#[derive(Clone, Copy, Debug)]
pub enum IndexedSpanShortcut {
    /// The exact leftmost-first span.
    Match {
        /// Original match start.
        start: usize,
        /// Match end.
        end: usize,
    },
    /// Restart the whole program after a proven prefix, preserving its origin.
    Prefix {
        /// Original match start.
        start: usize,
        /// Scalar boundary at which the whole program has equivalent priority.
        at: usize,
    },
    /// No match remains at or after the prepared position.
    NoMatch,
}

/// Count indexed Pike spans with a proven span, prefix, or exhaustion shortcut.
///
/// A prefix must guarantee a nonempty match starting at its resume position,
/// with exactly the same winning end as the original search. Assertions still
/// run against the entire original haystack. `None` retains ordinary search.
///
/// # Panics
///
/// If preparation or a shortcut returns out-of-bounds or unordered positions,
/// or a prefix search does not match at its promised resume position.
#[inline]
#[must_use]
pub fn count_spans_indexed_prefix_shortcut<F, S>(
    prog: &PikeTables<'_>,
    haystack: &[u8],
    min_len: usize,
    mut prepare: F,
    shortcut: S,
) -> usize
where
    F: FnMut(&[u8], usize) -> Option<usize>,
    S: FnMut(&[u8], usize) -> Option<IndexedSpanShortcut>,
{
    if haystack.len() < min_len {
        return 0;
    }
    let Some(first) = prepare(haystack, 0) else {
        return 0;
    };
    count_prepared_spans_indexed::<true, _, _>(prog, haystack, first, prepare, shortcut)
}

// Keep the workspace walker out of the caller's first-search rejection paths.
#[inline(never)]
fn count_prepared_spans_indexed<const SHORTCUT: bool, F, S>(
    prog: &PikeTables<'_>,
    haystack: &[u8],
    first: usize,
    mut prepare: F,
    mut shortcut: S,
) -> usize
where
    F: FnMut(&[u8], usize) -> Option<usize>,
    S: FnMut(&[u8], usize) -> Option<IndexedSpanShortcut>,
{
    let mut first = Some(first);
    let mut workspace = None;
    count_spans(haystack, prog.utf8, 0, |bytes, from| {
        let at = first.take().or_else(|| prepare(bytes, from))?;
        assert!(
            at <= bytes.len(),
            "search start past the end of the haystack"
        );
        if prog.tags.is_empty() {
            return None;
        }
        let anchored = starts_at_zero(prog);
        if anchored && at != 0 {
            return None;
        }
        let mut resume = at;
        let mut origin = None;
        if SHORTCUT && let Some(shortcut) = shortcut(bytes, at) {
            match shortcut {
                IndexedSpanShortcut::Match { start, end } => {
                    assert!(
                        at <= start && start <= end && end <= bytes.len(),
                        "shortcut span outside the prepared search"
                    );
                    return Some((start, end));
                }
                IndexedSpanShortcut::Prefix { start, at: next } => {
                    assert!(
                        !anchored && at <= start && start <= next && next < bytes.len(),
                        "shortcut prefix outside the prepared search"
                    );
                    resume = next;
                    origin = Some(start);
                }
                IndexedSpanShortcut::NoMatch => return None,
            }
        }
        let workspace = workspace.get_or_insert_with(|| SpanWorkspace::new(prog.tags.len()));
        let found = if anchored || origin.is_some() {
            workspace.find::<true>(prog, bytes, resume)
        } else {
            workspace.find::<false>(prog, bytes, resume)
        };
        if let Some(origin) = origin {
            assert!(
                found.is_some_and(|(start, end)| start == resume && end > resume),
                "shortcut prefix did not retain its promised nonempty match"
            );
            found.map(|(_, end)| (origin, end))
        } else {
            found
        }
    })
}

/// Sum the byte lengths of non-overlapping matches from a whole-span runner.
#[inline]
#[must_use]
pub fn sum_span_bytes<R>(bytes: &[u8], utf8: bool, min_len: usize, run_from: R) -> usize
where
    R: FnMut(&[u8], usize) -> Option<(usize, usize)>,
{
    sum_span_bytes_stepping(bytes, utf8, min_len, run_from, true)
}

/// [`sum_span_bytes`], with the empty-match rule spelled out. See
/// [`count_matches`] for what the flag decides and why only `\K` needs it.
#[inline]
fn sum_span_bytes_stepping<R>(
    bytes: &[u8],
    utf8: bool,
    min_len: usize,
    mut run_from: R,
    bump_after_empty: bool,
) -> usize
where
    R: FnMut(&[u8], usize) -> Option<(usize, usize)>,
{
    let n = bytes.len();
    if n < min_len {
        return 0;
    }
    let mut at = 0usize;
    let mut total = 0usize;
    let mut last_end: Option<usize> = None;
    while let Some((s, e)) = run_from(bytes, at) {
        let empty = is_empty_match(s, e);
        if empty && last_end == Some(e) {
            if e >= n {
                break;
            }
            at = step_forward(bytes, e, utf8);
            continue;
        }
        total += e - s;
        last_end = Some(e);
        if empty {
            if e >= n {
                break;
            }
            at = if bump_after_empty {
                step_forward(bytes, e, utf8)
            } else {
                e
            };
        } else {
            at = e;
            if at >= n {
                break;
            }
        }
    }
    total
}

/// Sum match byte lengths while discarding capture slots from a generated runner.
#[inline]
#[must_use]
pub fn sum_capture_span_bytes<const N: usize, R>(
    bytes: &[u8],
    utf8: bool,
    min_len: usize,
    mut run_from: R,
    bump_after_empty: bool,
) -> usize
where
    R: FnMut(&[u8], usize) -> Option<(usize, usize, Caps<N>)>,
{
    sum_span_bytes_stepping(
        bytes,
        utf8,
        min_len,
        |bytes, at| run_from(bytes, at).map(|(start, end, _)| (start, end)),
        bump_after_empty,
    )
}

/// Apply a `\K` reported-start reset to a finished match.
///
/// A pattern containing `\K` writes the position of the last `\K` it ran into
/// capture slot 0 — the slot group 0 would occupy, and the one slot no capture
/// group and no loop ever takes — and this is where that becomes the reported
/// start. Everything before it was still consumed: the end, and where the next
/// search resumes, are unchanged.
///
/// Generated `run_from`s that cannot contain a `\K` never call this, so it costs
/// them nothing; the emitter attaches it only to the patterns that have one.
#[inline]
#[must_use]
pub fn reset_match_start<const N: usize>(
    found: (usize, usize, Caps<N>),
) -> (usize, usize, Caps<N>) {
    let (start, end, caps) = found;
    match caps[0] {
        Some((reset, _)) => (reset, end, caps),
        None => (start, end, caps),
    }
}

/// Build a [`Captures`] from a successful match: group 0 is the overall span, then
/// each participating capture slot (normalized so `start <= end`). Borrows `text`.
#[inline]
#[must_use]
pub fn build_captures<'h, H: ?Sized + Haystack>(
    s: usize,
    e: usize,
    caps: &[Option<(usize, usize)>],
    ngroups: usize,
    lookup: fn(&str) -> Option<usize>,
    text: &'h H,
) -> Captures<'h, H> {
    let group0 = once(Some((s, e)));
    let rest = caps
        .iter()
        .take(ngroups)
        .skip(1)
        .map(|slot| slot.map(|(a, b)| if a <= b { (a, b) } else { (b, a) }));
    Captures::from_spans(ngroups, group0.chain(rest), lookup, text)
}

/// Refill a reusable [`CaptureLocations`] buffer from a successful match.
///
/// Group 0 is the overall span, then each participating capture slot, normalized
/// so `start <= end`. This is the runtime path behind `Regex::captures_read_at`:
/// it reuses `locs` rather than allocating a fresh `Captures` per match.
#[inline]
pub fn fill_locations(
    locs: &mut CaptureLocations,
    s: usize,
    e: usize,
    caps: &[Option<(usize, usize)>],
    ngroups: usize,
) {
    let rest = caps
        .iter()
        .take(ngroups)
        .skip(1)
        .map(|slot| slot.map(|(a, b)| if a <= b { (a, b) } else { (b, a) }));
    locs.fill(s, e, rest);
}

// --- Right-to-left iteration ---
//
// For RTL matchers, `run_to(bytes, end)` returns the rightmost match whose end is
// `<= end`. Matches are enumerated right-to-left (each next match ends at or before
// the previous match's start), but `replace`/`split` emit results in normal
// left-to-right text order — matching .NET's `RightToLeft` semantics.

/// Enumerate up to `limit` non-overlapping matches right-to-left, calling `f` with
/// each `(start, end, caps)` in right-to-left order. Handles empty-match advancement.
#[inline]
fn for_each_match_rtl<const N: usize, R, F>(
    bytes: &[u8],
    utf8: bool,
    run_to: R,
    limit: usize,
    mut f: F,
) where
    R: Fn(&[u8], usize) -> Option<(usize, usize, Caps<N>)>,
    F: FnMut(usize, usize, &Caps<N>),
{
    let mut end_limit = bytes.len();
    let mut done = 0usize;
    let mut last_start: Option<usize> = None;
    while done < limit {
        let Some((s, e, caps)) = run_to(bytes, end_limit) else {
            break;
        };
        let empty = is_empty_match(s, e);
        // An empty match repeating at a start already reported makes no progress,
        // so it is skipped rather than reported again; the scan still steps left
        // past it below.
        if !(empty && last_start == Some(s)) {
            f(s, e, &caps);
            last_start = Some(s);
            done += 1;
        }
        // Nothing can end before offset 0, so the scan is finished. This also
        // guarantees `prev_pos`' `s >= 1` precondition below.
        if s == 0 {
            break;
        }
        // Next match must end at or before this match's start (`<= s`); for an empty
        // match step one character left to make progress.
        end_limit = if empty { prev_pos(bytes, s, utf8) } else { s };
    }
}

/// Count non-overlapping right-to-left matches.
#[inline]
pub fn count_matches_rtl<const N: usize, R>(
    bytes: &[u8],
    utf8: bool,
    min_len: usize,
    run_to: R,
) -> usize
where
    R: Fn(&[u8], usize) -> Option<(usize, usize, Caps<N>)>,
{
    if bytes.len() < min_len {
        return 0;
    }
    let mut count = 0usize;
    for_each_match_rtl::<N, _, _>(bytes, utf8, run_to, usize::MAX, |_, _, _| count += 1);
    count
}

// --- Generic iteration over the `Regex` trait ---
//
// `find_all`/`captures_all` enumerate matches using a matcher's `find_at` /
// `captures_at` primitives plus its direction, returning them in left-to-right text
// order. They are the shared logic behind `Regex::find_iter`/`captures_iter`.

/// All non-overlapping matches of a **right-to-left** matcher `R` in `haystack`,
/// returned in left-to-right text order. Only ever called for RTL matchers (the
/// left-to-right `find_iter` uses a lazy cursor); see `MatchCursor::Rtl`.
pub(crate) fn find_all<'h, R: Regex<H> + ?Sized, H: ?Sized + Haystack>(
    re: &R,
    haystack: &'h H,
) -> Vec<Match<'h, H>> {
    let utf8 = H::UTF8;
    let bytes = haystack.as_bytes();
    let n = bytes.len();
    let mut out: Vec<Match<'h, H>> = Vec::new();
    let mut end_limit = n;
    let mut last_start: Option<usize> = None;
    while let Some(m) = re.find_at(haystack, end_limit) {
        let (s, e) = (m.start(), m.end());
        let empty = is_empty_match(s, e);
        // An empty match repeating at a start already collected makes no progress,
        // so it is skipped; the scan still steps left past it below.
        if !(empty && last_start == Some(s)) {
            out.push(m);
            last_start = Some(s);
        }
        // Nothing can end before offset 0, so the scan is finished. This also
        // guarantees `prev_pos`' `s >= 1` precondition below.
        if s == 0 {
            break;
        }
        end_limit = if empty { prev_pos(bytes, s, utf8) } else { s };
    }
    out.reverse();
    out
}

/// The capture groups of all non-overlapping matches of a **right-to-left**
/// matcher `R` in `haystack`, in left-to-right text order. Only ever called for
/// RTL matchers; see `CapCursor::Rtl`.
pub(crate) fn captures_all<'h, R: Regex<H> + ?Sized, H: ?Sized + Haystack>(
    re: &R,
    haystack: &'h H,
) -> Vec<Captures<'h, H>> {
    let utf8 = H::UTF8;
    let bytes = haystack.as_bytes();
    let n = bytes.len();
    let mut out: Vec<Captures<'h, H>> = Vec::new();
    let mut end_limit = n;
    let mut last_start: Option<usize> = None;
    while let Some(c) = re.captures_at(haystack, end_limit) {
        let m = c.overall();
        let (s, e) = (m.start(), m.end());
        let empty = is_empty_match(s, e);
        // An empty match repeating at a start already collected makes no progress,
        // so it is skipped; the scan still steps left past it below.
        if !(empty && last_start == Some(s)) {
            out.push(c);
            last_start = Some(s);
        }
        // Nothing can end before offset 0, so the scan is finished. This also
        // guarantees `prev_pos`' `s >= 1` precondition below.
        if s == 0 {
            break;
        }
        end_limit = if empty { prev_pos(bytes, s, utf8) } else { s };
    }
    out.reverse();
    out
}

#[cfg(test)]
mod tests {
    use super::{
        Caps, PikeTables, build_captures, captures_all, count_matches, count_matches_rtl,
        count_spans_indexed, count_spans_indexed_shortcut, fill_locations, find_all,
        for_each_match_rtl, forward_candidate, run_backward_from, run_forward,
        run_forward_skip_run, too_short,
    };
    use crate::helpers::nfa::{PIKE_BYTE, PIKE_MATCH};
    use crate::{CaptureLocations, CaptureNames, Captures, Match, Regex};
    use alloc::vec::Vec;

    #[test]
    fn indexed_shortcuts_preserve_preparation_and_workspace_fallback() {
        let prog = PikeTables {
            tags: &[PIKE_BYTE, PIKE_MATCH],
            arg_a: &[u32::from(b'a'), 0],
            arg_b: &[u32::from(b'a'), 0],
            arg_c: &[1, 0],
            splits: &[],
            start: 0,
            terminator: b'\n',
            utf8: true,
        };
        // A consumed match at EOF needs no further search. A trailing space does;
        // the longer inputs also reuse the workspace after an intervening shortcut.
        for (bytes, count, expected) in [
            (b"a a a".as_slice(), 3, [0, 1, 3].as_slice()),
            (b"a a a ".as_slice(), 3, [0, 1, 3, 5].as_slice()),
            (b"a a a a".as_slice(), 4, [0, 1, 3, 5].as_slice()),
            (b"a a a a ".as_slice(), 4, [0, 1, 3, 5, 7].as_slice()),
        ] {
            let mut prepared = Vec::new();
            let mut shortcuts = Vec::new();
            assert_eq!(
                count_spans_indexed_shortcut(
                    &prog,
                    bytes,
                    0,
                    |bytes, from| {
                        prepared.push(from);
                        (from < bytes.len()).then_some(from)
                    },
                    |bytes, from| {
                        shortcuts.push(from);
                        if from == 0 || from == 4 {
                            Some((from, from + 1))
                        } else if from == 3 && bytes.get(4) == Some(&b'a') {
                            Some((4, 5))
                        } else {
                            None
                        }
                    },
                ),
                count
            );
            assert_eq!(prepared, expected);
            assert_eq!(shortcuts, expected);
        }
    }

    #[test]
    #[should_panic(expected = "shortcut span outside the prepared search")]
    fn indexed_shortcut_rejects_a_reversed_span() {
        let prog = PikeTables {
            tags: &[PIKE_MATCH],
            arg_a: &[0],
            arg_b: &[0],
            arg_c: &[0],
            splits: &[],
            start: 0,
            terminator: b'\n',
            utf8: true,
        };
        let _ =
            count_spans_indexed_shortcut(&prog, b"aa", 0, |_, at| Some(at), |_, _| Some((1, 0)));
    }

    #[test]
    fn indexed_count_prepares_each_search_once() {
        let prog = PikeTables {
            tags: &[PIKE_BYTE, PIKE_MATCH],
            arg_a: &[u32::from(b'a'), 0],
            arg_b: &[u32::from(b'a'), 0],
            arg_c: &[1, 0],
            splits: &[],
            start: 0,
            terminator: b'\n',
            utf8: true,
        };
        let mut starts = Vec::new();
        for (bytes, expected) in [
            (b"a a".as_slice(), [0].as_slice()),
            (b"a a ".as_slice(), [0, 3].as_slice()),
        ] {
            starts.clear();
            let count = count_spans_indexed(&prog, bytes, 0, |_, from| {
                starts.push(from);
                Some(if from == 0 { 1 } else { from })
            });
            assert_eq!(count, 1);
            assert_eq!(starts, expected);
        }

        starts.clear();
        assert_eq!(
            count_spans_indexed(&prog, b"a a", 4, |_, from| {
                starts.push(from);
                Some(from)
            }),
            0
        );
        assert!(starts.is_empty());
        assert_eq!(
            count_spans_indexed(&prog, b"a a", 0, |_, from| {
                starts.push(from);
                None
            }),
            0
        );
        assert_eq!(starts, [0]);
    }

    /// A matcher that always reports an empty match at offset 0, however far into
    /// the haystack it is asked to look. Real matchers cannot do this; it stands in
    /// for a mutated one so the RTL scan loops' termination guards are exercised.
    struct AlwaysEmptyAtZero;

    impl Regex<str> for AlwaysEmptyAtZero {
        const RIGHT_TO_LEFT: bool = true;

        fn as_str(&self) -> &'static str {
            ""
        }

        fn captures_len(&self) -> usize {
            1
        }

        fn static_captures_len(&self) -> Option<usize> {
            Some(0)
        }

        fn capture_names(&self) -> CaptureNames<'_> {
            CaptureNames::from_slice(&[])
        }

        fn find_at<'h>(&self, haystack: &'h str, _start: usize) -> Option<Match<'h, str>> {
            Some(Match::new(haystack, 0, 0))
        }

        fn captures_at<'h>(&self, haystack: &'h str, _start: usize) -> Option<Captures<'h, str>> {
            Some(build_captures(0, 0, &[None], 1, |_| None, haystack))
        }

        fn captures_read_at<'h>(
            &self,
            _locs: &mut CaptureLocations,
            haystack: &'h str,
            start: usize,
        ) -> Option<Match<'h, str>> {
            self.find_at(haystack, start)
        }

        fn count(&self, _haystack: impl AsRef<str>) -> usize {
            0
        }
    }

    #[test]
    fn forward_candidate_rejects_a_regressed_scan() {
        assert_eq!(forward_candidate(5, 3), Some(5));
        assert_eq!(forward_candidate(3, 3), Some(3));
        // A scan that resumes before where it was told to start is refused, so the
        // caller's loop terminates instead of spinning.
        assert_eq!(forward_candidate(2, 3), None);
    }

    #[test]
    fn run_forward_stops_when_the_scan_regresses() {
        // `next_start` ignores its floor and always answers 0.
        let stuck = |_: &[u8], _: usize| Some(0usize);
        let never = |_: &[u8], _: &mut Caps<1>, _: usize| None;
        assert!(run_forward::<1, _, _>(b"aaa", true, 1, stuck, never).is_none());
    }

    #[test]
    fn count_matches_stops_when_a_match_ends_past_the_haystack() {
        // A non-empty match reported as ending beyond the haystack would otherwise
        // leave `at` past the end forever.
        let overrun = |bytes: &[u8], _: usize| {
            let e = bytes.len() + 1;
            Some((0usize, e, [Some((0, e))]))
        };
        assert_eq!(count_matches::<1, _>(b"abc", true, 0, overrun, true), 1);
    }

    #[test]
    fn rtl_scans_stop_on_a_repeated_empty_match_at_zero() {
        // `run_to` re-reports the same empty match at 0 no matter what end limit it
        // is given; each RTL loop must break rather than accumulate forever.
        let stuck = |_: &[u8], _: usize| Some((0usize, 0usize, [None; 1]));
        let mut seen = 0usize;
        for_each_match_rtl::<1, _, _>(b"abc", true, stuck, usize::MAX, |_, _, _| seen += 1);
        assert_eq!(seen, 1);

        assert_eq!(find_all(&AlwaysEmptyAtZero, "abc").len(), 1);
        assert_eq!(captures_all(&AlwaysEmptyAtZero, "abc").len(), 1);
    }

    // A forward `run_from` closure that finds the next `b'a'` as a 1-byte,
    // non-empty match.
    fn find_a(bytes: &[u8], at: usize) -> Option<(usize, usize, Caps<1>)> {
        (at..bytes.len())
            .find(|&i| bytes[i] == b'a')
            .map(|i| (i, i + 1, [Some((i, i + 1))]))
    }

    // A `run_from`/`run_to` closure that matches the empty string everywhere.
    fn empty_fwd(bytes: &[u8], at: usize) -> Option<(usize, usize, Caps<1>)> {
        (at <= bytes.len()).then_some((at, at, [Some((at, at))]))
    }

    #[test]
    fn count_matches_non_empty() {
        assert_eq!(count_matches::<1, _>(b"a.a.a", true, 0, find_a, true), 3);
        assert_eq!(count_matches::<1, _>(b"zzz", true, 0, find_a, true), 0);
        assert_eq!(count_matches::<1, _>(b"aaa", true, 0, find_a, true), 3);
    }

    #[test]
    fn count_matches_empty_steps_each_position() {
        // Empty matches at 0,1,2 over a 2-byte haystack -> 3 matches. Exercises
        // the `e + decode_char(e).1` advance and the `e >= n` termination.
        assert_eq!(count_matches::<1, _>(b"ab", true, 0, empty_fwd, true), 3);
        assert_eq!(count_matches::<1, _>(b"", true, 0, empty_fwd, true), 1);
        // Multi-byte char: stepping must advance by the char's byte length.
        assert_eq!(
            count_matches::<1, _>("é".as_bytes(), true, 0, empty_fwd, true),
            2
        );
        // With `utf8` off (byte mode) the same haystack steps one byte at a time,
        // so both bytes of `é` are separate empty-match positions.
        assert_eq!(
            count_matches::<1, _>("é".as_bytes(), false, 0, empty_fwd, true),
            3
        );
    }

    #[test]
    fn run_forward_advances_over_multibyte() {
        // Match only the ASCII 'x' that follows the 2-byte 'é'. The scan must
        // advance past 'é' by its byte length to reach it.
        let bytes = "éx".as_bytes(); // [0xC3, 0xA9, b'x']
        let next_start = |_: &[u8], s: usize| Some(s);
        let entry = |b: &[u8], caps: &mut Caps<1>, s: usize| {
            (b.get(s) == Some(&b'x')).then(|| {
                caps[0] = Some((s, s + 1));
                s + 1
            })
        };
        assert_eq!(
            run_forward::<1, _, _>(bytes, true, 0, next_start, entry),
            Some((2, 3, [Some((2, 3))]))
        );
    }

    #[test]
    fn run_forward_no_match() {
        let next_start = |_: &[u8], s: usize| Some(s);
        let entry = |_: &[u8], _: &mut Caps<1>, _: usize| None;
        assert_eq!(
            run_forward::<1, _, _>(b"abc", true, 0, next_start, entry),
            None
        );
    }

    #[test]
    fn run_forward_skip_run_does_not_retry_inside_a_failed_run() {
        let starts = std::cell::RefCell::new(Vec::new());
        let next = |bytes: &[u8], from: usize| (from..bytes.len()).find(|&at| bytes[at] == b'a');
        let skip = |bytes: &[u8], mut at: usize| {
            while bytes.get(at) == Some(&b'a') {
                at += 1;
            }
            at
        };
        let fail = |_: &[u8], _: &mut Caps<1>, start: usize| {
            starts.borrow_mut().push(start);
            None
        };

        assert!(run_forward_skip_run::<1, _, _, _>(b"aaaa.x", true, 0, next, skip, fail).is_none());
        assert_eq!(*starts.borrow(), [0]);
    }

    #[test]
    fn run_forward_skip_run_returns_a_success_without_scanning_the_run_again() {
        let skips = std::cell::Cell::new(0);
        let skip = |_: &[u8], start: usize| {
            skips.set(skips.get() + 1);
            start + 1
        };
        let entry = |_: &[u8], caps: &mut Caps<1>, start: usize| {
            caps[0] = Some((start, start + 1));
            Some(start + 1)
        };

        assert_eq!(
            run_forward_skip_run::<1, _, _, _>(
                b"abc",
                true,
                0,
                |_, start| Some(start),
                skip,
                entry,
            ),
            Some((0, 1, [Some((0, 1))]))
        );
        assert_eq!(skips.get(), 0);
    }

    #[test]
    fn run_backward_finds_rightmost() {
        // entry matches a 1-byte 'a' ending exactly at `end`.
        let entry = |b: &[u8], caps: &mut Caps<1>, end: usize| {
            (end > 0 && b[end - 1] == b'a').then(|| {
                caps[0] = Some((end - 1, end));
                end - 1
            })
        };
        // Rightmost 'a' in "xaxa" ends at 4.
        assert_eq!(
            run_backward_from::<1, _>(b"xaxa", true, 4, entry),
            Some((3, 4, [Some((3, 4))]))
        );
        // No 'a' before position 1.
        let entry2 = |_: &[u8], _: &mut Caps<1>, _: usize| None::<usize>;
        assert_eq!(run_backward_from::<1, _>(b"xyz", true, 3, entry2), None);
    }

    // RTL `run_to`: rightmost `b'a'` whose end is `<= end`.
    fn find_a_rtl(bytes: &[u8], end: usize) -> Option<(usize, usize, Caps<1>)> {
        (0..end)
            .rev()
            .find(|&i| bytes[i] == b'a')
            .map(|i| (i, i + 1, [Some((i, i + 1))]))
    }

    #[test]
    fn count_matches_honours_the_minimum_length_gate() {
        // The gate must reject only haystacks that genuinely cannot hold a match.
        // `find_a` finds one `a` per occurrence, so a min length above the
        // haystack length is the only case that should short-circuit.
        assert_eq!(count_matches::<1, _>(b"a.a.a", true, 5, find_a, true), 3);
        assert_eq!(count_matches::<1, _>(b"a.a.a", true, 6, find_a, true), 0);
        // A gate of zero is the "no minimum known" case and must never reject.
        assert_eq!(count_matches::<1, _>(b"", true, 0, find_a, true), 0);
        assert_eq!(count_matches::<1, _>(b"a", true, 1, find_a, true), 1);
        // Same contract on the reverse driver.
        assert_eq!(count_matches_rtl::<1, _>(b"a.a.a", true, 5, find_a_rtl), 3);
        assert_eq!(count_matches_rtl::<1, _>(b"a.a.a", true, 6, find_a_rtl), 0);
    }

    #[test]
    fn too_short_measures_the_remainder_not_the_haystack() {
        // The gate is about what is left *after* `start`, which is what makes it
        // correct for `find_at`. Comparing against the whole haystack length
        // would wrongly accept a start deep into a long haystack.
        assert!(!too_short("abcdef", 0, 6));
        assert!(too_short("abcdef", 1, 6));
        assert!(!too_short("abcdef", 1, 5));
        // A start past the end saturates rather than wrapping; `find_at` permits
        // it, and a wrap would turn the gate into a pass.
        assert!(too_short("ab", 99, 1));
        // A zero minimum never rejects, however little is left.
        assert!(!too_short("ab", 99, 0));
    }

    #[test]
    fn count_matches_rtl_non_empty() {
        assert_eq!(count_matches_rtl::<1, _>(b"a.a.a", true, 0, find_a_rtl), 3);
        assert_eq!(count_matches_rtl::<1, _>(b"zzz", true, 0, find_a_rtl), 0);
        assert_eq!(count_matches_rtl::<1, _>(b"a", true, 0, find_a_rtl), 1);
    }

    // RTL `run_to`: empty match at `min(end, n)`, stepping left.
    #[expect(
        clippy::unnecessary_wraps,
        reason = "signature is fixed by the `run_to` callback contract, which must be able to report no match"
    )]
    fn empty_rtl(_bytes: &[u8], end: usize) -> Option<(usize, usize, Caps<1>)> {
        Some((end, end, [Some((end, end))]))
    }

    #[test]
    fn count_matches_rtl_empty_steps_each_position() {
        // Empty matches at 2,1,0 over a 2-byte haystack -> 3 matches.
        assert_eq!(count_matches_rtl::<1, _>(b"ab", true, 0, empty_rtl), 3);
        assert_eq!(count_matches_rtl::<1, _>(b"", true, 0, empty_rtl), 1);
    }

    // Greedy `a*`-style RTL `run_to`: the longest run of `b'a'` ending at `end`,
    // or an empty match when the byte before `end` is not `b'a'`.
    #[expect(
        clippy::unnecessary_wraps,
        reason = "signature is fixed by the `run_to` callback contract, which must be able to report no match"
    )]
    fn greedy_a_rtl(bytes: &[u8], end: usize) -> Option<(usize, usize, Caps<1>)> {
        if end > 0 && bytes[end - 1] == b'a' {
            let mut s = end;
            while s > 0 && bytes[s - 1] == b'a' {
                s -= 1;
            }
            Some((s, end, [Some((s, end))]))
        } else {
            Some((end, end, [Some((end, end))]))
        }
    }

    #[test]
    fn count_matches_rtl_dedups_empty_at_previous_start() {
        // Over "baa": "aa" (1..3), an empty match at start 1 (coincides with the
        // previous start, skipped), then an empty match at 0 -> two matches.
        assert_eq!(count_matches_rtl::<1, _>(b"baa", true, 0, greedy_a_rtl), 2);
    }

    #[test]
    fn for_each_match_rtl_respects_limit() {
        // A limit below the match count visits only the rightmost `limit`
        // matches, right-to-left.
        let mut v: Vec<(usize, usize)> = Vec::new();
        for_each_match_rtl::<1, _, _>(b"a.a.a", true, find_a_rtl, 2, |s, e, _| v.push((s, e)));
        assert_eq!(v, [(4, 5), (2, 3)]);
        // limit 0 visits nothing.
        let mut none: Vec<(usize, usize)> = Vec::new();
        for_each_match_rtl::<1, _, _>(b"a.a.a", true, find_a_rtl, 0, |s, e, _| none.push((s, e)));
        assert!(none.is_empty());
    }

    #[test]
    fn build_captures_normalizes_and_borrows() {
        let text = "abcd";
        // group 1 reversed (b > a) must be normalized to (1, 3).
        let caps: Caps<2> = [None, Some((3, 1))];
        let c = build_captures(0, 4, &caps, 2, |_| None, text);
        assert_eq!(c.get(0).map(|m| m.as_str()), Some("abcd"));
        assert_eq!(c.get(1).map(|m| m.as_str()), Some("bc"));
    }

    #[test]
    fn fill_locations_normalizes() {
        let mut locs = CaptureLocations::new(2);
        let caps: Caps<2> = [None, Some((3, 1))];
        fill_locations(&mut locs, 0, 4, &caps, 2);
        assert_eq!(locs.get(0), Some((0, 4)));
        assert_eq!(locs.get(1), Some((1, 3)));
    }
}
