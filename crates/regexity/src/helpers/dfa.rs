//! Running a compiled DFA table over a haystack.
//!
//! The compiler emits the tables; this is the loop that reads them. It is
//! shared verbatim with `regexity_macros_impl` rather than copied, because the
//! compiler's own tests simulate the tables with it and a second copy that
//! drifted would let the tests agree with the wrong loop.
//!
//! # Two passes, not one
//!
//! A DFA has no memory of the path it took, so a forward pass can say where a
//! match *ends* but not where it began. [`find_end`] runs the pattern forward to
//! get the end; [`find_start`] then runs the *mirrored* pattern backwards from
//! there to get the start. Two tables, two passes, and no backtracking in
//! either.
//!
//! The two passes are not looking for the same thing, which is easy to misread.
//! Forward is leftmost-first: it stops caring about alternatives ranked below a
//! match it has already found. Backward wants the *earliest* start, which is the
//! *longest* reverse match, so it must keep every alternative alive and take the
//! furthest one. That asymmetry is baked into the tables at compile time, not
//! decided here.
//! Count-only existence searches use [`find_any_start`] instead, stopping at
//! the first accepting reverse position without publishing it as a span.
//!
//! # Why it can refuse
//!
//! The search entry points return [`DfaOutcome::Quit`] rather than an answer when the
//! table says it cannot judge the input. That happens for exactly one reason: a
//! word boundary whose word set includes non-ASCII characters, which a byte at a
//! time cannot be evaluated correctly. The caller falls back to the matcher it
//! would have used had there been no DFA at all.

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

/// The state from which nothing can match, and which the tables reserve.
pub const DFA_DEAD: u16 = 0;

/// Set on a transition whose *source* position is the end of a match.
pub const DFA_MATCH_FLAG: u16 = 1 << 15;

/// The tables the compiler emits for one direction of one pattern.
#[derive(Clone, Copy, Debug)]
pub struct DfaTables<'a> {
    /// The equivalence class of every byte, which is the table's column index.
    pub byte_classes: &'a [u8; 256],
    /// How many columns a row has.
    pub class_count: usize,
    /// Row-major transitions, `class_count` wide, with [`DFA_MATCH_FLAG`] set on
    /// entries whose source position ends a match.
    pub trans: &'a [u16],
    /// Whether a match ends at the end of the input, per state.
    pub eoi_match: &'a [bool],
    /// The state to start in, indexed by the previous byte's context.
    pub starts: &'a [u16; 4],
    /// Whether the search must refuse a haystack containing non-ASCII bytes.
    pub quit_non_ascii: bool,
}

/// What a pass concluded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DfaOutcome {
    /// A match boundary was found at this offset.
    Found(usize),
    /// The input contains no match in the searched region.
    NoMatch,
    /// The table cannot judge this input; use the fallback matcher.
    Quit,
}

/// What the two-pass span search concluded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DfaSpanOutcome {
    /// The leftmost match span.
    Found(usize, usize),
    /// The searched region contains no match.
    NoMatch,
    /// A byte table cannot judge this haystack; use the fallback matcher.
    Quit,
}

/// Repeated searches of one immutable input with a shared ASCII eligibility proof.
///
/// Tables and the original haystack remain bound to the session, so a proof
/// cannot accidentally be reused for another input or a sliced assertion origin.
#[derive(Debug)]
pub struct DfaSession<'tables, 'haystack> {
    forward: DfaTables<'tables>,
    reverse: DfaTables<'tables>,
    haystack: &'haystack [u8],
    terminator: u8,
    ascii: core::cell::Cell<Option<bool>>,
}

impl<'tables, 'haystack> DfaSession<'tables, 'haystack> {
    /// Bind both directions without inspecting the input until a search needs it.
    #[must_use]
    pub fn new(
        forward: DfaTables<'tables>,
        reverse: DfaTables<'tables>,
        haystack: &'haystack [u8],
        terminator: u8,
    ) -> Self {
        Self {
            forward,
            reverse,
            haystack,
            terminator,
            ascii: core::cell::Cell::new(None),
        }
    }

    fn validated(&self, mut tables: DfaTables<'tables>) -> Option<DfaTables<'tables>> {
        if tables.quit_non_ascii {
            let ascii = self.ascii.get().unwrap_or_else(|| {
                let ascii = self.haystack.is_ascii();
                self.ascii.set(Some(ascii));
                ascii
            });
            if !ascii {
                return None;
            }
            tables.quit_non_ascii = false;
        }
        Some(tables)
    }

    /// Find the preferred forward end, checking ASCII eligibility at most once.
    #[must_use]
    #[inline]
    pub fn find_end(&self, at: usize) -> DfaOutcome {
        if at > self.haystack.len() {
            return DfaOutcome::NoMatch;
        }
        let Some(tables) = self.validated(self.forward) else {
            return DfaOutcome::Quit;
        };
        find_end(&tables, self.haystack, at, self.terminator)
    }

    /// Find any accepting forward end rather than completing a greedy match.
    #[must_use]
    #[inline]
    pub fn find_any_end(&self, at: usize) -> DfaOutcome {
        if at > self.haystack.len() {
            return DfaOutcome::NoMatch;
        }
        let Some(tables) = self.validated(self.forward) else {
            return DfaOutcome::Quit;
        };
        find_any_end(&tables, self.haystack, at, self.terminator)
    }

    /// Find the earliest reverse start using the original input's context.
    #[must_use]
    #[inline]
    pub fn find_start(&self, end: usize, floor: usize) -> DfaOutcome {
        let Some(tables) = self.validated(self.reverse) else {
            return DfaOutcome::Quit;
        };
        find_start(&tables, self.haystack, end, floor, self.terminator)
    }

    /// Find any reverse start for an operation that does not publish a span.
    #[must_use]
    #[inline]
    pub fn find_any_start(&self, end: usize, floor: usize) -> DfaOutcome {
        let Some(tables) = self.validated(self.reverse) else {
            return DfaOutcome::Quit;
        };
        find_any_start(&tables, self.haystack, end, floor, self.terminator)
    }

    /// Run both directions while sharing the input eligibility proof.
    #[must_use]
    #[inline]
    pub fn try_find_span(&self, at: usize) -> DfaSpanOutcome {
        let end = match self.find_end(at) {
            DfaOutcome::Found(end) => end,
            DfaOutcome::NoMatch => return DfaSpanOutcome::NoMatch,
            DfaOutcome::Quit => return DfaSpanOutcome::Quit,
        };
        match self.find_start(end, at) {
            DfaOutcome::Found(start) => DfaSpanOutcome::Found(start, end),
            DfaOutcome::NoMatch => DfaSpanOutcome::NoMatch,
            DfaOutcome::Quit => DfaSpanOutcome::Quit,
        }
    }
}

/// The context index for "there is no previous byte".
const PREV_START: usize = 0;
/// The context index for a previous ASCII word byte.
const PREV_WORD: usize = 1;
/// The context index for a previous line terminator.
const PREV_TERMINATOR: usize = 2;
/// The context index for anything else.
const PREV_OTHER: usize = 3;

/// Which start state a byte of left context selects.
///
/// Must agree exactly with the compiler's `Prev`, which is why the terminator
/// is passed in rather than assumed: a pattern compiled for a dialect whose
/// lines end with something other than `\n` indexes the same four slots on a
/// different byte.
#[inline]
fn prev_index(b: u8, terminator: u8) -> usize {
    if b == terminator {
        PREV_TERMINATOR
    } else if b.is_ascii_alphanumeric() || b == b'_' {
        PREV_WORD
    } else {
        PREV_OTHER
    }
}

/// Find where the leftmost match at or after `at` ends.
///
/// The table's start state is unanchored: the skip-forward loop is built into
/// the automaton as its lowest-priority alternative, so this scans for the match
/// rather than being called once per candidate position. That is the whole point
/// of the tier -- the cost is one table lookup per byte regardless of how many
/// alternatives the pattern has.
#[must_use]
#[inline(always)]
pub fn find_end(t: &DfaTables<'_>, haystack: &[u8], at: usize, terminator: u8) -> DfaOutcome {
    find_end_impl::<false, false, false>(
        t,
        haystack,
        at,
        terminator,
        (DFA_DEAD, |_, _| None),
        |state, byte| transition(t, state, byte),
    )
}

/// Find any accepting end, preserving a request to use the fallback matcher.
///
/// Unlike [`find_end`], the returned end need not be the preferred greedy end.
#[must_use]
#[inline]
pub fn find_any_end(t: &DfaTables<'_>, haystack: &[u8], at: usize, terminator: u8) -> DfaOutcome {
    find_end_impl::<true, false, false>(
        t,
        haystack,
        at,
        terminator,
        (DFA_DEAD, |_, _| None),
        |state, byte| transition(t, state, byte),
    )
}

/// Walk using the compiler's equivalent transition predicates instead of a table lookup.
#[doc(hidden)]
#[must_use]
#[expect(
    clippy::inline_always,
    reason = "specialize the walk for the emitted transition predicates"
)]
#[inline(always)]
pub fn find_end_dispatched<const EARLY: bool>(
    t: &DfaTables<'_>,
    haystack: &[u8],
    at: usize,
    terminator: u8,
    transition: impl FnMut(u16, u8) -> u16,
) -> DfaOutcome {
    find_end_impl::<EARLY, false, false>(
        t,
        haystack,
        at,
        terminator,
        (DFA_DEAD, |_, _| None),
        transition,
    )
}

#[inline]
fn transition(t: &DfaTables<'_>, state: u16, byte: u8) -> u16 {
    let class = usize::from(t.byte_classes[usize::from(byte)]);
    t.trans[usize::from(state) * t.class_count + class]
}

/// Walk a table while skipping unflagged self transitions of `accelerated_state`.
///
/// `next_exit` must not skip any byte whose transition is not an unflagged self
/// transition. It may stop earlier, or return `None` when every remaining byte loops.
/// The compiler proves this contract from the emitted transition row.
#[doc(hidden)]
#[must_use]
#[expect(
    clippy::inline_always,
    reason = "specialize the walk for constant emitted tables and scanners"
)]
#[inline(always)]
pub fn find_end_accelerated<const EARLY: bool>(
    t: &DfaTables<'_>,
    haystack: &[u8],
    at: usize,
    terminator: u8,
    accelerated_state: u16,
    next_exit: impl FnMut(&[u8], usize) -> Option<usize>,
) -> DfaOutcome {
    find_end_impl::<EARLY, true, false>(
        t,
        haystack,
        at,
        terminator,
        (accelerated_state, next_exit),
        |state, byte| transition(t, state, byte),
    )
}

/// Search a nonnullable pattern, skipping impossible starts while the DFA is idle.
///
/// `next_start` must return the earliest possible match start at or after its
/// offset (or an earlier false positive), and `None` only if none remain. A
/// returned offset must be within the haystack and no earlier than the request.
/// The caller must prove that the pattern cannot match an empty string.
#[doc(hidden)]
#[must_use]
#[expect(
    clippy::inline_always,
    reason = "specialize the walk for the emitted required-prefix scanner"
)]
#[inline(always)]
pub fn find_end_prefiltered(
    t: &DfaTables<'_>,
    haystack: &[u8],
    at: usize,
    terminator: u8,
    next_start: impl FnMut(&[u8], usize) -> Option<usize>,
) -> DfaOutcome {
    find_end_impl::<false, false, true>(
        t,
        haystack,
        at,
        terminator,
        (DFA_DEAD, next_start),
        |state, byte| transition(t, state, byte),
    )
}

#[expect(
    clippy::inline_always,
    reason = "erase unused acceleration and early-exit branches"
)]
#[inline(always)]
fn find_end_impl<const EARLY: bool, const ACCELERATE: bool, const PREFILTER: bool>(
    t: &DfaTables<'_>,
    haystack: &[u8],
    at: usize,
    terminator: u8,
    acceleration: (u16, impl FnMut(&[u8], usize) -> Option<usize>),
    mut transition: impl FnMut(u16, u8) -> u16,
) -> DfaOutcome {
    let (accelerated_state, mut next_exit) = acceleration;
    // `find_at` is public and its `start` is the caller's, so a start past the
    // end is a question to answer rather than a contract to assume.
    if at > haystack.len() {
        return DfaOutcome::NoMatch;
    }
    if t.quit_non_ascii && !haystack.is_ascii() {
        return DfaOutcome::Quit;
    }
    let prev = if at == 0 {
        PREV_START
    } else {
        prev_index(haystack[at - 1], terminator)
    };
    let mut state = t.starts[prev];
    let mut last = DfaOutcome::NoMatch;
    let mut i = at;
    while i < haystack.len() {
        if PREFILTER {
            let prev = if i == 0 {
                PREV_START
            } else {
                prev_index(haystack[i - 1], terminator)
            };
            if state == t.starts[prev] {
                let Some(candidate) = next_exit(haystack, i) else {
                    return last;
                };
                debug_assert!(candidate >= i && candidate < haystack.len());
                i = candidate;
                // A skipped prefix may change assertion context. Keep the
                // original haystack rather than making the candidate an origin.
                let prev = if i == 0 {
                    PREV_START
                } else {
                    prev_index(haystack[i - 1], terminator)
                };
                state = t.starts[prev];
            }
        }
        if ACCELERATE && state == accelerated_state {
            let Some(exit) = next_exit(haystack, i) else {
                break;
            };
            i = exit;
        }
        let entry = transition(state, haystack[i]);
        if entry & DFA_MATCH_FLAG != 0 {
            if EARLY {
                return DfaOutcome::Found(i);
            }
            last = DfaOutcome::Found(i);
        }
        state = entry & !DFA_MATCH_FLAG;
        if state == DFA_DEAD {
            return last;
        }
        i += 1;
    }
    if t.eoi_match[state as usize] {
        last = DfaOutcome::Found(haystack.len());
    }
    last
}

/// Whether any accepting state is reachable at or after `at`.
///
/// Unlike [`find_end`], this does not retain the leftmost branch's preferred
/// end. Boolean existence has no extent to preserve, so the first accepting
/// transition can return immediately.
#[must_use]
#[inline(always)]
pub fn is_match(t: &DfaTables<'_>, haystack: &[u8], at: usize, terminator: u8) -> bool {
    if at > haystack.len() || (t.quit_non_ascii && !haystack.is_ascii()) {
        return false;
    }
    let prev = if at == 0 {
        PREV_START
    } else {
        prev_index(haystack[at - 1], terminator)
    };
    let mut state = t.starts[prev];
    let mut i = at;
    while i < haystack.len() {
        let class = usize::from(t.byte_classes[usize::from(haystack[i])]);
        let entry = t.trans[state as usize * t.class_count + class];
        if entry & DFA_MATCH_FLAG != 0 {
            return true;
        }
        state = entry & !DFA_MATCH_FLAG;
        if state == DFA_DEAD {
            return false;
        }
        i += 1;
    }
    t.eoi_match[state as usize]
}

/// Find where the match ending at `end` begins, searching no earlier than
/// `floor`.
///
/// `t` must be the table for the *mirrored* pattern. Running it right to left
/// over the haystack is the same thing as running it left to right over the
/// reversed haystack, so the mirrored pattern's anchors and boundaries already
/// mean the right thing and nothing here has to swap them.
///
/// `floor` is the position the forward pass started from. No match can begin
/// before it, so stopping there is not a truncation -- and it keeps a
/// `find_iter` from re-scanning the whole prefix on every step.
#[must_use]
#[inline(always)]
pub fn find_start(
    t: &DfaTables<'_>,
    haystack: &[u8],
    end: usize,
    floor: usize,
    terminator: u8,
) -> DfaOutcome {
    find_start_impl::<false>(t, haystack, end, floor, terminator)
}

/// Find any start of a match ending at `end`, without finding the leftmost one.
///
/// The table and bounds have the same contract as [`find_start`]. This stops at
/// the first accepting reverse position, for operations that publish no span.
#[doc(hidden)]
#[must_use]
#[inline(always)]
pub fn find_any_start(
    t: &DfaTables<'_>,
    haystack: &[u8],
    end: usize,
    floor: usize,
    terminator: u8,
) -> DfaOutcome {
    find_start_impl::<true>(t, haystack, end, floor, terminator)
}

#[inline(always)]
fn find_start_impl<const STOP_ON_MATCH: bool>(
    t: &DfaTables<'_>,
    haystack: &[u8],
    end: usize,
    floor: usize,
    terminator: u8,
) -> DfaOutcome {
    if t.quit_non_ascii && !haystack.is_ascii() {
        return DfaOutcome::Quit;
    }
    // In the reversed haystack the byte before this position is the one to the
    // right of `end`.
    let prev = if end == haystack.len() {
        PREV_START
    } else {
        prev_index(haystack[end], terminator)
    };
    let mut state = usize::from(t.starts[prev]);
    let mut last = DfaOutcome::NoMatch;
    let mut i = end;
    loop {
        // Offset zero is where the reversed haystack truly ends, and the only
        // place the end-of-input conditions may fire. A higher floor is a place
        // the search chose to stop, so the byte to its left still supplies the
        // context the match condition needs.
        if i == 0 {
            if t.eoi_match[state] {
                last = DfaOutcome::Found(0);
            }
            return last;
        }
        let class = usize::from(t.byte_classes[usize::from(haystack[i - 1])]);
        let entry = t.trans[state * t.class_count + class];
        // Whether a reverse match ends here is a property of the state and the
        // byte to its left, so it must be read before the floor is honoured --
        // reaching the floor is the last position a match may begin at, not one
        // past it.
        if STOP_ON_MATCH {
            // Only nonzero, unflagged entries continue an existence search.
            if !(1..DFA_MATCH_FLAG).contains(&entry) {
                return if entry & DFA_MATCH_FLAG != 0 {
                    DfaOutcome::Found(i)
                } else {
                    DfaOutcome::NoMatch
                };
            }
        } else if entry & DFA_MATCH_FLAG != 0 {
            last = DfaOutcome::Found(i);
        }
        if i == floor {
            return last;
        }
        state = usize::from(entry & !DFA_MATCH_FLAG);
        if !STOP_ON_MATCH && state == usize::from(DFA_DEAD) {
            return last;
        }
        i -= 1;
    }
}

/// Run both passes and return the span of the leftmost match at or after `at`.
///
/// The generated code calls this rather than the two passes, because a matcher
/// is a token stream: one call is one call site, and two are two plus the
/// plumbing between them.
///
/// `Quit` cannot arise here. It exists for the tables that refuse non-ASCII
/// input, and the compiler declines to build those at all while there is no way
/// to emit a fallback matcher beside them -- so a table that reached this
/// function has nothing to quit over.
#[must_use]
#[inline(always)]
pub fn find_span(
    forward: &DfaTables<'_>,
    reverse: &DfaTables<'_>,
    haystack: &[u8],
    at: usize,
    terminator: u8,
) -> Option<(usize, usize)> {
    debug_assert!(
        !forward.quit_non_ascii && !reverse.quit_non_ascii,
        "a table that can quit needs a fallback matcher, and there is none here"
    );
    let DfaOutcome::Found(end) = find_end(forward, haystack, at, terminator) else {
        return None;
    };
    let DfaOutcome::Found(start) = find_start(reverse, haystack, end, at, terminator) else {
        // A forward match ending at `end` was reached from some start at or
        // after `at`, and the reverse pass explores every path the forward pass
        // could have taken. There is no input for which this branch is correct.
        return None;
    };
    Some((start, end))
}

/// Run both passes while preserving whether the table declined the haystack.
#[must_use]
#[inline(always)]
pub fn try_find_span(
    forward: &DfaTables<'_>,
    reverse: &DfaTables<'_>,
    haystack: &[u8],
    at: usize,
    terminator: u8,
) -> DfaSpanOutcome {
    DfaSession::new(*forward, *reverse, haystack, terminator).try_find_span(at)
}

/// Decode `N` transition entries from the little-endian bytes the compiler
/// emitted.
///
/// The table is data, and data in a proc macro's output is *tokens*: a
/// quarter-million integer literals would cross the bridge one at a time and be
/// re-parsed by rustc one at a time. A byte-string literal is one token, and
/// this turns it back into the array at compile time, so what lands in rodata
/// is the same array either way.
///
/// # Panics
///
/// If `bytes` is not exactly `2 * N` long, which only a defect in the emitter
/// could produce.
#[must_use]
pub const fn decode_u16s<const N: usize>(bytes: &[u8]) -> [u16; N] {
    assert!(
        bytes.len() == N * 2,
        "transition table has the wrong length"
    );
    let mut out = [0u16; N];
    let mut i = 0;
    while i < N {
        out[i] = u16::from_le_bytes([bytes[i * 2], bytes[i * 2 + 1]]);
        i += 1;
    }
    out
}

/// Decode `N` flags from the bytes the compiler emitted, one byte each.
///
/// # Panics
///
/// If `bytes` is not exactly `N` long.
#[must_use]
pub const fn decode_flags<const N: usize>(bytes: &[u8]) -> [bool; N] {
    assert!(bytes.len() == N, "flag table has the wrong length");
    let mut out = [false; N];
    let mut i = 0;
    while i < N {
        out[i] = bytes[i] != 0;
        i += 1;
    }
    out
}

/// Decode the byte-class map the compiler emitted.
///
/// # Panics
///
/// If `bytes` is not exactly 256 long.
#[must_use]
pub const fn decode_classes(bytes: &[u8]) -> [u8; 256] {
    assert!(bytes.len() == 256, "byte-class map has the wrong length");
    let mut out = [0u8; 256];
    let mut i = 0;
    while i < 256 {
        out[i] = bytes[i];
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{DFA_MATCH_FLAG, DfaOutcome, DfaTables, decode_u16s, find_any_start, find_start};

    #[test]
    fn reverse_existence_preserves_bounds_context_and_quit() {
        let mut classes = [1; 256];
        classes[usize::from(b'a')] = 0;
        let transitions = [0, 0, 2, 0, DFA_MATCH_FLAG | 2, DFA_MATCH_FLAG];
        let mut table = DfaTables {
            byte_classes: &classes,
            class_count: 2,
            trans: &transitions,
            eoi_match: &[false, false, true],
            starts: &[1; 4],
            quit_non_ascii: false,
        };
        assert_eq!(
            find_start(&table, b"xxaaa", 5, 0, b'\n'),
            DfaOutcome::Found(2)
        );
        assert_eq!(
            find_any_start(&table, b"xxaaa", 5, 0, b'\n'),
            DfaOutcome::Found(4)
        );
        assert_eq!(
            find_any_start(&table, b"xxaaa", 5, 4, b'\n'),
            DfaOutcome::Found(4)
        );
        assert_eq!(
            find_any_start(&table, b"xxaaa", 5, 5, b'\n'),
            DfaOutcome::NoMatch
        );
        assert_eq!(
            find_any_start(&table, b"a", 1, 0, b'\n'),
            DfaOutcome::Found(0)
        );
        assert_eq!(
            find_any_start(&table, b"", 0, 0, b'\n'),
            DfaOutcome::NoMatch
        );

        table.starts = &[2; 4];
        assert_eq!(
            find_any_start(&table, b"a", 1, 1, b'\n'),
            DfaOutcome::Found(1)
        );
        assert_eq!(
            find_any_start(&table, b"", 0, 0, b'\n'),
            DfaOutcome::Found(0)
        );

        let anchored = [0, 0, 2, 0, 2, 0];
        table.trans = &anchored;
        table.starts = &[1; 4];
        assert_eq!(
            find_any_start(&table, b"aaa", 3, 0, b'\n'),
            DfaOutcome::Found(0)
        );
        assert_eq!(
            find_any_start(&table, b"aaa", 3, 1, b'\n'),
            DfaOutcome::NoMatch
        );

        for trans in [&transitions, &anchored] {
            for starts in [[1; 4], [2; 4], [1, 0, 2, 0], [0, 1, 0, 2]] {
                let mut table = DfaTables {
                    trans,
                    starts: &starts,
                    ..table
                };
                for quit in [false, true] {
                    table.quit_non_ascii = quit;
                    for length in 0..=4 {
                        for mut ordinal in 0..4usize.pow(length) {
                            let mut bytes = Vec::new();
                            for _ in 0..length {
                                bytes.push([b'a', b'x', b';', 0xff][ordinal % 4]);
                                ordinal /= 4;
                            }
                            for end in 0..=bytes.len() {
                                for floor in 0..=end {
                                    let full = find_start(&table, &bytes, end, floor, b';');
                                    let any = find_any_start(&table, &bytes, end, floor, b';');
                                    match (full, any) {
                                        (DfaOutcome::Found(left), DfaOutcome::Found(start)) => {
                                            assert!((floor..=end).contains(&start));
                                            assert!(left <= start);
                                            assert_eq!(
                                                find_start(&table, &bytes, end, start, b';'),
                                                DfaOutcome::Found(start),
                                            );
                                            for later in start + 1..=end {
                                                assert_eq!(
                                                    find_start(&table, &bytes, end, later, b';'),
                                                    DfaOutcome::NoMatch,
                                                );
                                            }
                                        }
                                        (DfaOutcome::NoMatch, DfaOutcome::NoMatch)
                                        | (DfaOutcome::Quit, DfaOutcome::Quit) => {}
                                        other => panic!("existence differs: {other:?}"),
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn packed_transitions_are_explicitly_little_endian() {
        assert_eq!(
            decode_u16s::<3>(&[0x34, 0x12, 0xCD, 0xAB, 0, 0]),
            [0x1234, 0xABCD, 0,]
        );
    }
}
