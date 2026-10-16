//! Running a compiled one-pass program (P9).
//!
//! The compiler builds the program (see `crate::dfa::onepass` and
//! `regexity_macros_impl::emit::onepass`); this is the loop the compact table
//! form calls and the loop the direct control-flow form is unrolled from, so
//! both forms answer with the identical algorithm. Shared verbatim with
//! `regexity_macros_impl` for the same reason [`super::dfa`] and
//! [`super::nfa`] are: the compiler's own tests run patterns through this
//! loop, and a drifted second copy would let them agree with a loop the
//! generated code does not use.
//!
//! # Why "one pass" needs no active-thread list
//!
//! [`super::nfa`]'s Pike VM carries a whole list of live threads because an
//! arbitrary regular expression can be genuinely ambiguous at a position: two
//! alternatives both willing to continue on the same byte, with no way to know
//! which one a backtracker would have kept without trying both. The one-pass
//! eligibility analysis in `crate::dfa::onepass` proves the *opposite* property
//! before this ever runs: at every reachable position, at most one live
//! alternative accepts any given byte. That is what collapses the thread list
//! to a single cursor -- `state` and `pos` are the entire search state, and a
//! transition is chosen by a single disjoint-range lookup rather than a
//! priority-ordered epsilon closure walk.
//!
//! # Where the captures come from
//!
//! Every transition and every accepting state carries the capture slots to
//! write, in the order the compiler's own priority-respecting closure visited
//! them (see `crate::dfa::onepass::compile`). Because the ranges are disjoint,
//! there is exactly one path through the program for a given haystack, so
//! "write directly" is sound: nothing here ever has to roll a write back the
//! way the CPS matcher's `emit_capture` does for a branch that later fails,
//! because a one-pass program cannot reach a state whose only continuation
//! fails and then retry a different one.
//!
//! # Anchored once, or restarted
//!
//! The program itself has no self-restarting search loop (unlike the DFA
//! tier's automaton): [`find`] is anchored, trying exactly one start position,
//! because that is what an eligibility witness proved sound at zero extra
//! cost. [`find_unanchored`] restarts it at every later position instead, for
//! a pattern whose start a caller has not otherwise pinned down; the candidate
//! that selects it prices that restart explicitly rather than hiding it behind
//! a per-position linear claim (see `ComplexityBound::LinearWithRestart` in
//! `regexity_macros_impl::emit::plan::candidate`).

// This file is compiled into both crates. In the runtime these items are
// re-exported and genuinely public; in the compiler the module is private and
// exists only so the tier's tests run the same loop the generated code will.
// The lint is right about one of those and wrong about the other, and there is
// no attribute that is right about both.
#![allow(
    unreachable_pub,
    dead_code,
    clippy::allow_attributes,
    reason = "shared verbatim between the runtime, which exports these, and the \
              compiler, whose copy of the module is private and, until codegen \
              selects the tier, reached only from its tests"
)]
// Unlike `super::nfa`'s Pike VM, this loop carries no active-thread list -- a
// single cursor is the whole search state (see the module docs) -- so it
// needs no `alloc` import at all, in either crate's copy.

/// Marks an offset field absent: no legitimate offset into a bounded program's
/// tables can ever equal it.
pub const ONEPASS_ABSENT: u32 = u32::MAX;

/// The compiled one-pass program's tables, in the flattened,
/// compressed-sparse-row form the compiler packs and a proc macro emits as
/// byte strings.
///
/// # Layout
///
/// Every state `s` owns the transitions
/// `state_trans_off[s]..state_trans_off[s + 1]`, each a disjoint byte range
/// `trans_lo[t]..=trans_hi[t]` continuing at
/// `trans_next[t]` after writing the capture slots
/// `writes[trans_writes_off[t]..trans_writes_off[t] + trans_writes_len[t]]`.
///
/// When the byte in hand (or the end of input) matches none of a state's
/// transitions, the state accepts -- ending the match at the current position
/// after writing `writes[state_accept_off[s]..state_accept_off[s] +
/// state_accept_len[s]]` -- exactly when `state_accept_off[s]` is not
/// [`ONEPASS_ABSENT`]; likewise for end-of-input specifically via
/// `state_eoi_off`/`state_eoi_len`, which is evaluated only when the haystack
/// has actually run out (see the module docs on why the two are not merged
/// into one flag).
#[derive(Clone, Copy, Debug)]
pub struct OnePassTables<'a> {
    /// Row pointers into the `trans_*` arrays, one more than the state count.
    pub state_trans_off: &'a [u32],
    /// Lowest byte each transition accepts.
    pub trans_lo: &'a [u8],
    /// Highest byte each transition accepts.
    pub trans_hi: &'a [u8],
    /// The state each transition continues at.
    pub trans_next: &'a [u32],
    /// Offset into [`Self::writes`] of each transition's capture writes.
    /// Always meaningful, even when the matching `trans_writes_len` entry is
    /// zero: unlike the two accept offsets below, a transition always exists,
    /// so there is no "absent" case for [`ONEPASS_ABSENT`] to mark.
    pub trans_writes_off: &'a [u32],
    /// How many entries of [`Self::writes`], starting at the matching
    /// `trans_writes_off` entry, each transition writes.
    pub trans_writes_len: &'a [u32],
    /// Per-state offset into [`Self::writes`] for the "no transition covers
    /// this byte" acceptance, or [`ONEPASS_ABSENT`] if this state never
    /// accepts that way.
    pub state_accept_off: &'a [u32],
    /// How many entries of [`Self::writes`] the acceptance above writes.
    pub state_accept_len: &'a [u32],
    /// Per-state offset into [`Self::writes`] for end-of-input acceptance, or
    /// [`ONEPASS_ABSENT`] if this state never accepts at end of input.
    pub state_eoi_off: &'a [u32],
    /// How many entries of [`Self::writes`] the end-of-input acceptance above
    /// writes.
    pub state_eoi_len: &'a [u32],
    /// The flattened pool every offset above slices into.
    pub writes: &'a [u32],
    /// The state to begin in, indexed by the previous byte's context (see
    /// `regexity_macros_impl::dfa::determinize::Prev`): no previous byte,
    /// an ASCII word byte, the line terminator, or anything else.
    pub starts: [u32; 4],
    /// Whether the haystack this program is run over is a `str` rather than a
    /// byte slice.
    ///
    /// Packed by the compiler, which knows which of the two the matcher was
    /// generated for (see
    /// `regexity_macros_impl::emit::onepass::emit_onepass_tables`). The
    /// program itself is anchored, so -- exactly as in
    /// [`super::nfa`]'s Pike VM -- the *restart* rule lives in the loop
    /// around it, and it is that rule which must not offer a start position
    /// interior to a character: a span beginning there is unsliceable over a
    /// `str`. See [`find_unanchored`] and [`next_start`].
    pub utf8: bool,
}

/// The position an unanchored retry may next begin at, after a failed attempt
/// at `at`.
///
/// One byte on in byte mode. Over a `str`, the next UTF-8 character boundary:
/// any position whose byte is not a continuation byte (`0b10xxxxxx`). Written
/// as a scan over the continuation bytes rather than as a decode of the
/// character at `at` so that it always advances -- and so terminates -- even
/// on input that is not valid UTF-8, which only a caller that lied about the
/// mode can produce.
#[must_use]
#[inline]
pub fn next_start(haystack: &[u8], at: usize, utf8: bool) -> usize {
    let mut next = at + 1;
    if utf8 {
        while next < haystack.len() && (haystack[next] & 0xC0) == 0x80 {
            next += 1;
        }
    }
    next
}

/// The context index for "there is no previous byte".
const PREV_START: usize = 0;
/// The context index for a previous ASCII word byte.
const PREV_WORD: usize = 1;
/// The context index for a previous line terminator.
const PREV_TERMINATOR: usize = 2;
/// The context index for anything else.
const PREV_OTHER: usize = 3;

/// Is `b` a word byte under the ASCII rule?
///
/// The only rule a byte automaton can apply; a program whose word-boundary
/// conditions need full Unicode word membership must be declined before it
/// reaches here (see `crate::dfa::onepass::OnePassProgram::quit_non_ascii`).
#[inline]
fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Which start state the byte of left context at `pos` selects.
///
/// Must agree exactly with the compiler's `Prev`, for the same reason
/// [`super::dfa`]'s identical function must.
#[inline]
fn prev_index(haystack: &[u8], pos: usize, terminator: u8) -> usize {
    if pos == 0 {
        return PREV_START;
    }
    let b = haystack[pos - 1];
    if b == terminator {
        PREV_TERMINATOR
    } else if is_word_byte(b) {
        PREV_WORD
    } else {
        PREV_OTHER
    }
}

/// Apply one write list to `slots`, recording the byte position `pos`.
#[inline]
fn apply_writes(
    t: &OnePassTables<'_>,
    off: u32,
    len: u32,
    pos: usize,
    slots: &mut [Option<usize>],
) {
    let off = off as usize;
    let len = len as usize;
    for &slot in &t.writes[off..off + len] {
        slots[slot as usize] = Some(pos);
    }
}

/// Try the program anchored at exactly `at`, or `None` if it does not match
/// there.
///
/// `slots` is sized to the pattern's own capture-slot count (`2 *
/// group_count`, group `0` excluded: the whole match is the caller's `(start,
/// end)` to track, not a slot here) and is left untouched at every index this
/// attempt did not write, so a caller must reset it between attempts if it
/// reuses the buffer -- [`find`] and [`find_unanchored`] both do.
///
#[must_use]
#[inline(always)]
pub fn try_at(
    t: &OnePassTables<'_>,
    haystack: &[u8],
    at: usize,
    terminator: u8,
    slots: &mut [Option<usize>],
) -> Option<(usize, usize)> {
    try_at_impl::<true>(t, haystack, at, terminator, slots)
}

/// Find the anchored span without initializing or writing capture slots.
#[must_use]
#[inline(always)]
pub fn find_span(
    t: &OnePassTables<'_>,
    haystack: &[u8],
    at: usize,
    terminator: u8,
) -> Option<(usize, usize)> {
    try_at_impl::<false>(t, haystack, at, terminator, &mut [])
}

#[inline(always)]
fn try_at_impl<const CAPTURES: bool>(
    t: &OnePassTables<'_>,
    haystack: &[u8],
    at: usize,
    terminator: u8,
    slots: &mut [Option<usize>],
) -> Option<(usize, usize)> {
    if at > haystack.len() {
        return None;
    }
    let mut state = t.starts[prev_index(haystack, at, terminator)];
    let mut pos = at;
    loop {
        let idx = state as usize;
        if pos < haystack.len() {
            let byte = haystack[pos];
            let row_start = t.state_trans_off[idx] as usize;
            let row_end = t.state_trans_off[idx + 1] as usize;
            let mut taken = false;
            for i in row_start..row_end {
                if t.trans_lo[i] <= byte && byte <= t.trans_hi[i] {
                    if CAPTURES {
                        apply_writes(t, t.trans_writes_off[i], t.trans_writes_len[i], pos, slots);
                    }
                    state = t.trans_next[i];
                    taken = true;
                    break;
                }
            }
            if taken {
                pos += 1;
                continue;
            }
            let off = t.state_accept_off[idx];
            if off == ONEPASS_ABSENT {
                return None;
            }
            if CAPTURES {
                apply_writes(t, off, t.state_accept_len[idx], pos, slots);
            }
            return Some((at, pos));
        }
        let off = t.state_eoi_off[idx];
        if off == ONEPASS_ABSENT {
            return None;
        }
        if CAPTURES {
            apply_writes(t, off, t.state_eoi_len[idx], pos, slots);
        }
        return Some((at, pos));
    }
}

/// Try the program anchored at exactly `at`, answering only whether it
/// accepts.
///
/// Identical to [`try_at`] except it carries no `slots` buffer at all: a
/// caller that only wants a boolean has nothing to write capture positions
/// into, and every write [`try_at`] performs would otherwise be dead work an
/// optimizer must prove dead on its own. Below the state count where the
/// generated direct walk still inlines into its caller, that proof goes
/// through for free; past it, the un-inlined function actually performs
/// every write, roughly doubling the instruction count for no reason
/// `is_match` can observe (see `regexity_macros_impl::emit::onepass`'s
/// `is_match_body`, and the sixth finding in `PERF-PLAN.md`). This function
/// makes the omission structural instead of relying on that proof.
#[must_use]
#[inline(always)]
pub fn try_at_is_match(t: &OnePassTables<'_>, haystack: &[u8], at: usize, terminator: u8) -> bool {
    if at > haystack.len() {
        return false;
    }
    let mut state = t.starts[prev_index(haystack, at, terminator)];
    let mut pos = at;
    loop {
        let idx = state as usize;
        if pos < haystack.len() {
            let byte = haystack[pos];
            let row_start = t.state_trans_off[idx] as usize;
            let row_end = t.state_trans_off[idx + 1] as usize;
            let mut taken = false;
            for i in row_start..row_end {
                if t.trans_lo[i] <= byte && byte <= t.trans_hi[i] {
                    state = t.trans_next[i];
                    taken = true;
                    break;
                }
            }
            if taken {
                pos += 1;
                continue;
            }
            return t.state_accept_off[idx] != ONEPASS_ABSENT;
        }
        return t.state_eoi_off[idx] != ONEPASS_ABSENT;
    }
}

/// Whether the program matches anchored at exactly `at`.
///
/// For a pattern whose start is already pinned down, this is the whole
/// search, exactly as [`find`] is for a caller that also wants the span and
/// captures.
#[must_use]
#[inline(always)]
pub fn is_match(t: &OnePassTables<'_>, haystack: &[u8], at: usize, terminator: u8) -> bool {
    try_at_is_match(t, haystack, at, terminator)
}

/// Whether the program matches at or after `at`, retrying at every later
/// legal start the way [`find_unanchored`] does.
#[must_use]
#[inline(always)]
pub fn is_match_unanchored(
    t: &OnePassTables<'_>,
    haystack: &[u8],
    at: usize,
    terminator: u8,
) -> bool {
    let mut start = at;
    loop {
        if try_at_is_match(t, haystack, start, terminator) {
            return true;
        }
        if start >= haystack.len() {
            return false;
        }
        start = next_start(haystack, start, t.utf8);
    }
}

/// Find the match anchored at exactly `at`, resetting `slots` first.
///
/// For a pattern whose start is already pinned down -- anchored to the
/// beginning of the haystack, or supplied by a sound prefilter or reverse
/// plan -- this is the whole search: `O(haystack bytes)`, one disjoint-range
/// lookup per byte, no restart.
#[must_use]
#[inline(always)]
pub fn find(
    t: &OnePassTables<'_>,
    haystack: &[u8],
    at: usize,
    terminator: u8,
    slots: &mut [Option<usize>],
) -> Option<(usize, usize)> {
    slots.fill(None);
    try_at(t, haystack, at, terminator, slots)
}

/// Find the leftmost match at or after `at`, retrying the anchored attempt at
/// every later position.
///
/// Used only when nothing has pinned the start down for the candidate that
/// selected this backend; its cost is priced as
/// `ComplexityBound::LinearWithRestart`
/// (`regexity_macros_impl::emit::plan::candidate`) precisely because this
/// loop, unlike [`find`], can revisit the same byte range once per rejected
/// start.
///
/// "Every later position" means every position the haystack's own alphabet
/// admits as a start: over a `str` that is the character boundaries alone (see
/// [`OnePassTables::utf8`]), which is both correct and strictly less work.
#[must_use]
#[inline(always)]
pub fn find_unanchored(
    t: &OnePassTables<'_>,
    haystack: &[u8],
    at: usize,
    terminator: u8,
    slots: &mut [Option<usize>],
) -> Option<(usize, usize)> {
    let mut start = at;
    loop {
        slots.fill(None);
        if let Some(result) = try_at(t, haystack, start, terminator, slots) {
            return Some(result);
        }
        if start >= haystack.len() {
            return None;
        }
        start = next_start(haystack, start, t.utf8);
    }
}

/// Decode `N` `u32`s from the little-endian bytes the compiler emitted.
///
/// See [`super::dfa::decode_u16s`] for why the table crosses the proc-macro
/// bridge as a byte string rather than as individual integer literals.
///
/// # Panics
///
/// If `bytes` is not exactly `4 * N` long, which only a defect in the emitter
/// could produce.
#[must_use]
pub const fn decode_u32s<const N: usize>(bytes: &[u8]) -> [u32; N] {
    assert!(bytes.len() == N * 4, "one-pass table has the wrong length");
    let mut out = [0u32; N];
    let mut i = 0;
    while i < N {
        out[i] = u32::from_le_bytes([
            bytes[i * 4],
            bytes[i * 4 + 1],
            bytes[i * 4 + 2],
            bytes[i * 4 + 3],
        ]);
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{
        ONEPASS_ABSENT, OnePassTables, find, find_unanchored, is_match, is_match_unanchored,
        next_start,
    };

    /// `(a)?`, anchored, group 1 wrapping the `a`.
    ///
    /// State 0 has one transition, consuming `'a'` and writing the group's
    /// start (slot 0) before continuing to state 1, and accepts with no
    /// writes when the byte is anything else -- the skip branch, which never
    /// enters the group at all. State 1 has no transitions and always
    /// accepts, writing the group's end (slot 1); reaching it is only
    /// possible by having consumed the `'a'`, so its write is unconditional.
    fn optional_group_a() -> OnePassTables<'static> {
        OnePassTables {
            state_trans_off: &[0, 1, 1],
            trans_lo: &[b'a'],
            trans_hi: &[b'a'],
            trans_next: &[1],
            trans_writes_off: &[0],
            trans_writes_len: &[1],
            state_accept_off: &[0, 1],
            state_accept_len: &[0, 1],
            state_eoi_off: &[0, 1],
            state_eoi_len: &[0, 1],
            writes: &[0, 1],
            starts: [0, 0, 0, 0],
            utf8: false,
        }
    }

    /// `(?-u:\xa9)`, over a `str`: one transition consuming the byte `0xA9`
    /// and a start state that accepts nothing else.
    ///
    /// The byte is the *trailing* byte of `é`, so the only position it occurs
    /// at is interior to a character. A `str` matcher must therefore report no
    /// match at all rather than a span beginning inside one.
    fn continuation_byte() -> OnePassTables<'static> {
        OnePassTables {
            state_trans_off: &[0, 1, 1],
            trans_lo: &[0xA9],
            trans_hi: &[0xA9],
            trans_next: &[1],
            trans_writes_off: &[0],
            trans_writes_len: &[0],
            state_accept_off: &[ONEPASS_ABSENT, 0],
            state_accept_len: &[0, 0],
            state_eoi_off: &[ONEPASS_ABSENT, 0],
            state_eoi_len: &[0, 0],
            writes: &[],
            starts: [0, 0, 0, 0],
            utf8: true,
        }
    }

    #[test]
    fn an_unanchored_str_retry_skips_positions_interior_to_a_character() {
        let t = continuation_byte();
        let mut slots: [Option<usize>; 0] = [];
        assert_eq!(
            find_unanchored(&t, "\u{e9}".as_bytes(), 0, b'\n', &mut slots),
            None
        );
    }

    #[test]
    fn an_unanchored_byte_retry_still_visits_every_position() {
        let t = OnePassTables {
            utf8: false,
            ..continuation_byte()
        };
        let mut slots: [Option<usize>; 0] = [];
        assert_eq!(
            find_unanchored(&t, "\u{e9}".as_bytes(), 0, b'\n', &mut slots),
            Some((1, 2))
        );
    }

    #[test]
    fn next_start_advances_over_a_whole_character_only_in_str_mode() {
        let bytes = "a\u{e9}b".as_bytes();
        assert_eq!(next_start(bytes, 1, true), 3);
        assert_eq!(next_start(bytes, 1, false), 2);
        // The end of the haystack is a boundary, and nothing scans past it.
        assert_eq!(next_start(bytes, 3, true), 4);
    }

    #[test]
    fn greedy_optional_group_writes_its_span_when_present() {
        let t = optional_group_a();
        let mut slots = [None; 2];
        assert_eq!(find(&t, b"a", 0, b'\n', &mut slots), Some((0, 1)));
        assert_eq!(slots, [Some(0), Some(1)]);
    }

    #[test]
    fn greedy_optional_group_leaves_its_slots_unset_when_absent() {
        let t = optional_group_a();
        let mut slots = [None; 2];
        assert_eq!(find(&t, b"b", 0, b'\n', &mut slots), Some((0, 0)));
        assert_eq!(slots, [None, None]);
    }

    #[test]
    fn unanchored_search_finds_the_leftmost_empty_match_before_retrying() {
        let t = optional_group_a();
        let mut slots = [None; 2];
        // Anchored at 1, the program only ever sees the `'a'` and matches it.
        assert_eq!(find(&t, b"ba", 1, b'\n', &mut slots), Some((1, 2)));
        // Unanchored from 0, the very first position already accepts (the
        // skip branch matches empty before any `'a'` byte is even in hand),
        // so the leftmost match wins there rather than at the `'a'` found by
        // restarting -- exactly the greedy priority the anchored walk above
        // does not get to express because it was never offered position 0.
        assert_eq!(
            find_unanchored(&t, b"ba", 0, b'\n', &mut slots),
            Some((0, 0))
        );
        assert_eq!(slots, [None, None]);
    }

    #[test]
    fn absent_sentinel_is_the_maximum_offset() {
        assert_eq!(ONEPASS_ABSENT, u32::MAX);
    }

    /// `is_match` must agree with `find(...).is_some()` on every case above,
    /// since it is meant to answer the identical question with no captures
    /// tracked -- the entire point of adding it (see the sixth finding in
    /// `PERF-PLAN.md`) is that it must never disagree with the full walk.
    #[test]
    fn is_match_agrees_with_find_on_a_present_group() {
        let t = optional_group_a();
        assert!(is_match(&t, b"a", 0, b'\n'));
    }

    #[test]
    fn is_match_agrees_with_find_on_an_absent_group() {
        let t = optional_group_a();
        assert!(is_match(&t, b"b", 0, b'\n'));
    }

    #[test]
    fn is_match_agrees_with_find_on_a_rejecting_start() {
        let t = continuation_byte();
        assert!(!is_match(&t, "\u{e9}".as_bytes(), 0, b'\n'));
    }

    #[test]
    fn is_match_unanchored_skips_positions_interior_to_a_character() {
        let t = continuation_byte();
        assert!(!is_match_unanchored(&t, "\u{e9}".as_bytes(), 0, b'\n'));
    }

    #[test]
    fn is_match_unanchored_still_visits_every_position_in_byte_mode() {
        let t = OnePassTables {
            utf8: false,
            ..continuation_byte()
        };
        assert!(is_match_unanchored(&t, "\u{e9}".as_bytes(), 0, b'\n'));
    }

    #[test]
    fn is_match_unanchored_finds_the_same_leftmost_match_as_find_unanchored() {
        let t = optional_group_a();
        let mut slots = [None; 2];
        assert!(find_unanchored(&t, b"ba", 0, b'\n', &mut slots).is_some());
        assert!(is_match_unanchored(&t, b"ba", 0, b'\n'));
    }
}
