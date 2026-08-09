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

use core::cell::Cell;

/// The state from which nothing can match, and which the tables reserve.
pub const DFA_DEAD: u16 = 0;

/// Set on a transition whose *source* position is the end of a match.
pub const DFA_MATCH_FLAG: u16 = 1 << 15;

/// Set on a transition whose target the walk must inspect before continuing.
///
/// The compiler sets it on every entry into the dead state, and on entries into
/// a state that a walk may accelerate, except for that state's own self loops.
pub const DFA_SPECIAL_FLAG: u16 = 1 << 14;

/// The bits of a transition entry that name its target state.
pub const DFA_STATE_MASK: u16 = DFA_SPECIAL_FLAG - 1;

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
    /// Whether a state names the offset of its row rather than its index.
    pub premultiplied: bool,
    /// How many low bits a premultiplied name drops from its row offset, so
    /// that a table too large for row offsets below the flags can still name
    /// its states by them. Every row offset is then a multiple of
    /// `1 << row_shift`.
    pub row_shift: u32,
    /// Every entry below this names an ordinary state, and the walk inspects only
    /// entries at or above it.
    ///
    /// A nonzero limit promises that [`DFA_SPECIAL_FLAG`] marks every entry into
    /// the dead state and into each accelerated state, that every state is below
    /// the limit, and that `trans` extends at least 255 entries past the start of
    /// the row of the largest state. Zero promises nothing, so the walk inspects
    /// every entry.
    pub ordinary_limit: u16,
}

impl DfaTables<'_> {
    #[expect(
        clippy::inline_always,
        reason = "hot matcher leaf operations must inline into their specialized caller"
    )]
    /// The offset in [`trans`](Self::trans) of the row of `state`.
    #[must_use]
    #[inline(always)]
    pub fn row(&self, state: u16) -> usize {
        if self.premultiplied {
            usize::from(state) << self.row_shift
        } else {
            usize::from(state) * self.class_count
        }
    }

    #[expect(
        clippy::inline_always,
        reason = "hot matcher leaf operations must inline into their specialized caller"
    )]
    /// The index of `state` in [`eoi_match`](Self::eoi_match).
    #[must_use]
    #[inline(always)]
    pub fn state_index(&self, state: u16) -> usize {
        self.index_of(usize::from(state))
    }

    #[expect(
        clippy::inline_always,
        reason = "hot matcher leaf operations must inline into their specialized caller"
    )]
    #[inline(always)]
    fn index_of(&self, state: usize) -> usize {
        if self.premultiplied {
            (state << self.row_shift) / self.class_count
        } else {
            state
        }
    }

    #[expect(
        clippy::inline_always,
        reason = "hot matcher leaf operations must inline into their specialized caller"
    )]
    #[inline(always)]
    fn entry(&self, state: usize, byte: u8) -> u16 {
        let row = if self.premultiplied {
            state << self.row_shift
        } else {
            state * self.class_count
        };
        self.trans[row + usize::from(self.byte_classes[usize::from(byte)])]
    }
}

/// Where a probe walk stopped undecided, so that a later walk on the same
/// table and haystack can go on from there instead of from its start.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, Default)]
pub struct DfaCursor {
    state: usize,
    at: usize,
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
    ascii: Cell<Option<bool>>,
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
            ascii: Cell::new(None),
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

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
/// The start state for a walk whose neighbor byte is `neighbor`, or `None` at
/// an edge of the haystack.
///
/// Tables whose interior starts agree skip classifying the neighbor, and
/// static tables fold that test away.
#[inline(always)]
fn start_state(t: &DfaTables<'_>, neighbor: Option<&u8>, terminator: u8) -> usize {
    let starts = t.starts;
    let context = match neighbor {
        None => PREV_START,
        Some(_)
            if starts[PREV_WORD] == starts[PREV_OTHER]
                && starts[PREV_TERMINATOR] == starts[PREV_OTHER] =>
        {
            PREV_OTHER
        }
        Some(&b) => prev_index(b, terminator),
    };
    usize::from(starts[context])
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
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
    find_end_impl::<false, false, false, false, 0>(
        t,
        haystack,
        at,
        terminator,
        usize::MAX,
        DFA_SPECIAL_FLAG,
        (DFA_DEAD, DFA_DEAD, |_, _| None),
        (DFA_DEAD, |_, _| None),
        (DFA_DEAD, |_, _| None),
        None,
    )
}

/// Find any accepting end, preserving a request to use the fallback matcher.
///
/// Unlike [`find_end`], the returned end need not be the preferred greedy end.
#[must_use]
#[inline]
pub fn find_any_end(t: &DfaTables<'_>, haystack: &[u8], at: usize, terminator: u8) -> DfaOutcome {
    find_end_impl::<true, false, false, false, 0>(
        t,
        haystack,
        at,
        terminator,
        usize::MAX,
        DFA_SPECIAL_FLAG,
        (DFA_DEAD, DFA_DEAD, |_, _| None),
        (DFA_DEAD, |_, _| None),
        (DFA_DEAD, |_, _| None),
        None,
    )
}

/// The two-byte excursions a walk may skip from one accelerated state.
///
/// Bucket bit `k` of `first[a] & second[b]` admits byte `a` followed by byte
/// `b`. The compiler admits such a pair only when the state reads `a` through
/// an entry without [`DFA_MATCH_FLAG`] into another live state, which reads `b`
/// through an entry without the flag back into the state, and `b` itself
/// loops in the state. The walk then stands in the state again after `b`, so
/// skipping both bytes changes nothing. No skipped `b` leaves the state, so a
/// skip never steps over a byte that would. That keeps every byte a scan
/// stops on one the walk reaches in the state.
#[doc(hidden)]
#[derive(Debug)]
pub struct DfaExitPairs {
    first: [u8; 256],
    second: [u8; 256],
}

impl DfaExitPairs {
    /// Build from at most eight buckets of first bytes and the second bytes
    /// admitted after them, each as bit `b % 128` of word `b / 128`.
    ///
    /// # Panics
    ///
    /// Panics if there are more than eight buckets.
    #[must_use]
    pub const fn new(buckets: &[([u128; 2], [u128; 2])]) -> Self {
        assert!(buckets.len() <= 8, "a bucket takes one of eight bits");
        let mut first = [0u8; 256];
        let mut second = [0u8; 256];
        let mut bucket = 0;
        while bucket < buckets.len() {
            let (firsts, seconds) = buckets[bucket];
            let mut byte = 0;
            while byte < 256 {
                if (firsts[byte / 128] >> (byte % 128)) & 1 != 0 {
                    first[byte] |= 1 << bucket;
                }
                if (seconds[byte / 128] >> (byte % 128)) & 1 != 0 {
                    second[byte] |= 1 << bucket;
                }
                byte += 1;
            }
            bucket += 1;
        }
        Self { first, second }
    }

    /// Whether the bytes at `at` and after it form an excursion a scan may
    /// skip. A scan steps over an exit whose excursion is admitted, and the
    /// byte after that exit loops, so it is no exit either.
    #[inline]
    #[must_use]
    pub fn admits(&self, bytes: &[u8], at: usize) -> bool {
        bytes
            .get(at..)
            .and_then(<[u8]>::first_chunk::<2>)
            .is_some_and(|&[byte, next]| {
                self.first[usize::from(byte)] & self.second[usize::from(next)] != 0
            })
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit to preserve the specialized calling convention"
)]
/// Walk a table while skipping unflagged self transitions of `accelerated_state`.
///
/// `next_exit` must not skip any byte whose transition is not an unflagged self
/// transition, other than the excursions a [`DfaExitPairs`] admits. It may stop
/// earlier, or return `None` when every remaining byte loops.
/// The compiler proves this contract from the emitted transition row.
///
/// With a nonzero [`DfaTables::ordinary_limit`], the walk runs the scanner only
/// when it starts in the state, enters it through an entry marked
/// [`DFA_SPECIAL_FLAG`], or enters it through an entry at or above
/// `accelerated_from`. The compiler numbers the accelerated states last, so
/// that this one comparison finds their entries without marking them. It
/// passes any value at or above the ordinary limit, such as
/// [`DFA_SPECIAL_FLAG`], when it marks them instead. A state at or above
/// `accelerated_from` that the walk does not accelerate is stepped one byte at
/// a time, which is correct but slower.
///
/// Once the scanner's calls skip too few bytes to pay for themselves, the walk
/// stops calling it and walks those entries as ordinary transitions, apart from
/// the marked ones. That changes the cost of the walk, never its result.
///
/// A `PROBE` walk is an `EARLY` one that steps at most `budget` bytes, as
/// [`probe_end`] does, while its scans skip any number. Other walks ignore
/// `budget`.
///
/// A `PROBE` walk that quits for its budget or for a byte the table cannot
/// judge stores in `cursor` where it stopped. Any other walk given a `cursor`
/// starts from it instead of from `at`, so it goes on where the probe on the
/// same table and haystack stopped.
#[doc(hidden)]
#[must_use]
#[expect(
    clippy::inline_always,
    reason = "specialize the walk for constant emitted tables and scanners"
)]
#[inline(always)]
pub fn find_end_accelerated<const EARLY: bool, const PROBE: bool, const SKIP_PROBE_MASK: u8>(
    t: &DfaTables<'_>,
    haystack: &[u8],
    at: usize,
    terminator: u8,
    budget: usize,
    accelerated_from: u16,
    accelerated_state: u16,
    next_exit: impl FnMut(&[u8], usize) -> Option<usize>,
    cursor: Option<&mut DfaCursor>,
) -> DfaOutcome {
    find_end_impl::<EARLY, PROBE, true, false, SKIP_PROBE_MASK>(
        t,
        haystack,
        at,
        terminator,
        budget,
        accelerated_from,
        (accelerated_state, accelerated_state, next_exit),
        (DFA_DEAD, |_, _| None),
        (DFA_DEAD, |_, _| None),
        cursor,
    )
}

#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit to preserve the specialized calling convention"
)]
/// Walk a table while accelerating two states independently.
///
/// Each scanner must satisfy [`find_end_accelerated`]'s exit contract for its
/// state, and `budget` and `accelerated_from` have the same meaning as there.
#[doc(hidden)]
#[must_use]
#[expect(
    clippy::inline_always,
    reason = "specialize both proven self-loop scans for emitted tables"
)]
#[inline(always)]
pub fn find_end_accelerated_pair<
    const EARLY: bool,
    const PROBE: bool,
    const SKIP_PROBE_MASK: u8,
>(
    t: &DfaTables<'_>,
    haystack: &[u8],
    at: usize,
    terminator: u8,
    budget: usize,
    accelerated_from: u16,
    first: (u16, impl FnMut(&[u8], usize) -> Option<usize>),
    second: (u16, impl FnMut(&[u8], usize) -> Option<usize>),
    cursor: Option<&mut DfaCursor>,
) -> DfaOutcome {
    let (state, next_exit) = first;
    find_end_impl::<EARLY, PROBE, true, true, SKIP_PROBE_MASK>(
        t,
        haystack,
        at,
        terminator,
        budget,
        accelerated_from,
        (state, state, next_exit),
        (DFA_DEAD, |_, _| None),
        second,
        cursor,
    )
}

#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit to preserve the specialized calling convention"
)]
/// Walk a table while accelerating a group of states with one scanner.
///
/// The group is every state named from `group.0` through `group.1`. Its
/// scanner may skip a byte only if every state of the group reads that byte
/// through an unflagged entry into the same state of the group. After a scan,
/// the walk steps the last skipped byte from whichever state it was in, which
/// names the state the skipped bytes left it in. `budget`, `second`, and
/// `accelerated_from` have the same meaning as in [`find_end_accelerated_pair`],
/// and a `second` state of [`DFA_DEAD`] accelerates nothing. A `member` state
/// other than [`DFA_DEAD`], in the group or outside it, is scanned with its own
/// scanner instead of the group's, which must satisfy
/// [`find_end_accelerated`]'s exit contract for it. A group of one state
/// thus walks with three scanners.
#[doc(hidden)]
#[must_use]
#[expect(
    clippy::inline_always,
    reason = "specialize the group and state scans for emitted tables"
)]
#[inline(always)]
pub fn find_end_accelerated_group<
    const EARLY: bool,
    const PROBE: bool,
    const SKIP_PROBE_MASK: u8,
>(
    t: &DfaTables<'_>,
    haystack: &[u8],
    at: usize,
    terminator: u8,
    budget: usize,
    accelerated_from: u16,
    group: (u16, u16, impl FnMut(&[u8], usize) -> Option<usize>),
    member: (u16, impl FnMut(&[u8], usize) -> Option<usize>),
    second: (u16, impl FnMut(&[u8], usize) -> Option<usize>),
    cursor: Option<&mut DfaCursor>,
) -> DfaOutcome {
    find_end_impl::<EARLY, PROBE, true, true, SKIP_PROBE_MASK>(
        t,
        haystack,
        at,
        terminator,
        budget,
        accelerated_from,
        group,
        member,
        second,
        cursor,
    )
}

/// Search a nonnullable pattern, skipping impossible starts while the DFA is idle.
///
/// `next_start` must return the earliest possible match start at or after its
/// offset (or an earlier false positive), and `None` only if none remain. A
/// returned offset must be within the haystack and no earlier than the request.
/// The caller must prove that the pattern cannot match an empty string. The
/// table's start state is unanchored, as for [`find_end`], so once candidates
/// come too close together to pay for finding them, the walk goes on without
/// `next_start`.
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
    mut next_start: impl FnMut(&[u8], usize) -> Option<usize>,
) -> DfaOutcome {
    if at > haystack.len() {
        return DfaOutcome::NoMatch;
    }
    if t.quit_non_ascii && !haystack.is_ascii() {
        return DfaOutcome::Quit;
    }
    let context = |i: usize| {
        if i == 0 {
            PREV_START
        } else {
            prev_index(haystack[i - 1], terminator)
        }
    };
    let mut state = t.starts[context(at)];
    let mut last = DfaOutcome::NoMatch;
    let mut i = at;
    let mut credit = ACCELERATION_CREDIT;
    while i < haystack.len() {
        if state == t.starts[context(i)] {
            let Some(candidate) = next_start(haystack, i) else {
                return last;
            };
            debug_assert!(candidate >= i && candidate < haystack.len());
            let skipped = isize::try_from(candidate - i)
                .unwrap_or(isize::MAX)
                .min(ACCELERATION_CREDIT_CAP);
            credit = (credit + skipped - ACCELERATION_BREAK_EVEN).min(ACCELERATION_CREDIT_CAP);
            i = candidate;
            if credit < 0 && matches!(last, DfaOutcome::NoMatch) {
                // Candidates this dense cost more to find than the unanchored
                // table costs to walk, so the walk goes on without them. The
                // haystack was already checked for bytes the table cannot read.
                let ascii = DfaTables {
                    quit_non_ascii: false,
                    ..*t
                };
                return find_end(&ascii, haystack, i, terminator);
            }
            // A skipped prefix may change assertion context. Keep the
            // original haystack rather than making the candidate an origin.
            state = t.starts[context(i)];
        }
        let entry = t.entry(usize::from(state), haystack[i]);
        if entry & DFA_MATCH_FLAG != 0 {
            last = DfaOutcome::Found(i);
        }
        state = entry & DFA_STATE_MASK;
        if state == DFA_DEAD {
            return last;
        }
        i += 1;
    }
    if t.eoi_match[t.state_index(state)] {
        last = DfaOutcome::Found(haystack.len());
    }
    last
}

/// What [`find_end_gated`] concluded.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GatedOutcome {
    /// The leftmost match ends at this offset.
    Found(usize),
    /// No match ends at or after the start.
    NoMatch,
    /// The walk went back to an idle state before this offset with no match
    /// pending, so the next match starts at a later gate byte.
    Idle(usize),
    /// A live partial match reached a byte above `0x7f`, which the ASCII
    /// table cannot read.
    NonAscii,
}

/// Walk from a gate byte at `at` until the leftmost match ends or the walk
/// goes back to an idle state, reading ASCII bytes only.
///
/// The caller promises that `idle` is the inclusive id range of the states
/// that hold no partial match, that it holds every start state, and that
/// every byte which leaves it goes to one state from all of them. That makes
/// the walk's context before `at` irrelevant.
#[doc(hidden)]
#[must_use]
#[inline]
pub fn find_end_gated(
    t: &DfaTables<'_>,
    haystack: &[u8],
    at: usize,
    idle: (u16, u16),
) -> GatedOutcome {
    let idle = usize::from(idle.0)..=usize::from(idle.1);
    let mut state = usize::from(t.starts[PREV_START]);
    let mut last = None;
    let mut i = at;
    while let Some(&byte) = haystack.get(i) {
        if !byte.is_ascii() {
            return GatedOutcome::NonAscii;
        }
        let entry = t.entry(state, byte);
        if entry & DFA_MATCH_FLAG != 0 {
            last = Some(i);
        }
        state = usize::from(entry & DFA_STATE_MASK);
        if state == usize::from(DFA_DEAD) {
            return last.map_or(GatedOutcome::NoMatch, GatedOutcome::Found);
        }
        i += 1;
        if last.is_none() && idle.contains(&state) {
            return GatedOutcome::Idle(i);
        }
    }
    if t.eoi_match[t.index_of(state)] {
        return GatedOutcome::Found(haystack.len());
    }
    last.map_or(GatedOutcome::NoMatch, GatedOutcome::Found)
}

/// Walk ordinary entries from `state` until one at or above `limit`.
///
/// Returns that entry and the offset of the byte that produced it, or `None`
/// with `state` left at the end of `bytes`. The caller promises that `state`
/// is below `limit`, which keeps every row read in bounds. Each chunk of
/// sixteen lookups is unrolled so that they share one loop test.
///
/// When `TRACK`, an accepting entry that is otherwise ordinary does not stop
/// the walk. The walk stores one past the offset of the last such entry, plus
/// `base`, in `matched` instead, and leaves `matched` alone when there is none.
#[inline(always)]
fn walk_ordinary<const TRACK: bool>(
    t: &DfaTables<'_>,
    bytes: &[u8],
    state: &mut usize,
    limit: u16,
    base: usize,
    matched: &mut usize,
) -> Option<(u16, usize)> {
    const CHUNK: usize = 16;
    debug_assert!(*state < usize::from(limit) && limit <= DFA_SPECIAL_FLAG);
    // Restating the promise lets the compiler bound every state the loop
    // reads, so a padded table needs no bounds check per byte.
    let mut current = (*state).min(usize::from(limit.saturating_sub(1)));
    let (chunks, tail) = bytes.as_chunks::<CHUNK>();
    for (chunk_index, chunk) in chunks.iter().enumerate() {
        macro_rules! step {
            ($($k:literal)*) => {$(
                let entry = t.entry(current, chunk[$k]);
                if let Some(next) = accepting_ordinary::<TRACK>(entry, limit) {
                    *matched = base + chunk_index * CHUNK + $k + 1;
                    current = next;
                } else if entry < limit {
                    current = usize::from(entry);
                } else {
                    *state = current;
                    return Some((entry, chunk_index * CHUNK + $k));
                }
            )*};
        }
        step!(0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15);
    }
    let tail_base = bytes.len() - tail.len();
    for (k, &byte) in tail.iter().enumerate() {
        let entry = t.entry(current, byte);
        if let Some(next) = accepting_ordinary::<TRACK>(entry, limit) {
            *matched = base + tail_base + k + 1;
            current = next;
        } else if entry < limit {
            current = usize::from(entry);
        } else {
            *state = current;
            return Some((entry, tail_base + k));
        }
    }
    *state = current;
    None
}

/// The ordinary state that `entry` names when a walk that tracks matches may
/// pass it: it accepts, is not special, and names a state below `limit`.
///
/// A walk tracks matches once they come at every byte, so this test comes
/// first. A limit of at most [`DFA_SPECIAL_FLAG`] makes one subtraction and
/// one comparison check the flags and the state together.
#[expect(clippy::inline_always, reason = "part of the hot walk loops")]
#[inline(always)]
fn accepting_ordinary<const TRACK: bool>(entry: u16, limit: u16) -> Option<usize> {
    let next = usize::from(entry).wrapping_sub(usize::from(DFA_MATCH_FLAG));
    (TRACK && next < usize::from(limit)).then_some(next)
}

/// [`walk_ordinary`] from the end of `bytes` toward its start.
///
/// Returns how many bytes remain unconsumed, so the byte whose entry is at or
/// above `limit` is the last of them, and `state` is the state that reads it.
/// When `TRACK`, `matched` receives one past the offset of the leftmost byte
/// whose ordinary entry accepts, plus `base`, which is where that match starts.
#[inline(always)]
fn walk_ordinary_reverse<const TRACK: bool>(
    t: &DfaTables<'_>,
    bytes: &[u8],
    state: &mut usize,
    limit: u16,
    base: usize,
    matched: &mut usize,
) -> usize {
    const CHUNK: usize = 16;
    debug_assert!(*state < usize::from(limit) && limit <= DFA_SPECIAL_FLAG);
    let mut current = (*state).min(usize::from(limit.saturating_sub(1)));
    let (head, chunks) = bytes.as_rchunks::<CHUNK>();
    for (chunk_index, chunk) in chunks.iter().enumerate().rev() {
        macro_rules! step {
            ($($k:literal)*) => {$(
                let entry = t.entry(current, chunk[$k]);
                if let Some(next) = accepting_ordinary::<TRACK>(entry, limit) {
                    *matched = base + head.len() + chunk_index * CHUNK + $k + 1;
                    current = next;
                } else if entry < limit {
                    current = usize::from(entry);
                } else {
                    *state = current;
                    return head.len() + chunk_index * CHUNK + $k + 1;
                }
            )*};
        }
        step!(15 14 13 12 11 10 9 8 7 6 5 4 3 2 1 0);
    }
    for (k, &byte) in head.iter().enumerate().rev() {
        let entry = t.entry(current, byte);
        if let Some(next) = accepting_ordinary::<TRACK>(entry, limit) {
            *matched = base + k + 1;
            current = next;
        } else if entry < limit {
            current = usize::from(entry);
        } else {
            *state = current;
            return k + 1;
        }
    }
    *state = current;
    0
}

/// The state after a scan skipped `from..end` from `state`: the target of the
/// last skipped byte when `regroup`, and `state` otherwise.
///
/// A closure here would capture `t` by reference, and an uninlined call would
/// then keep the compiler from folding the table's fields into the hot loop.
#[expect(clippy::inline_always, reason = "keep the tables foldable")]
#[inline(always)]
fn restep(
    t: &DfaTables<'_>,
    haystack: &[u8],
    state: usize,
    from: usize,
    end: usize,
    regroup: bool,
) -> usize {
    if regroup && end > from {
        usize::from(t.entry(state, haystack[end - 1]) & DFA_STATE_MASK)
    } else {
        state
    }
}

/// Credit a walk starts with before a scanner call must earn its keep.
const ACCELERATION_CREDIT: isize = 32;
/// The most credit a walk banks, so a long run early on cannot keep a scanner
/// that has stopped paying off.
const ACCELERATION_CREDIT_CAP: isize = 256;
/// Bytes a scanner call must skip to pay for itself.
const ACCELERATION_BREAK_EVEN: isize = 24;
/// Below this many bytes left, the ordinary loop walks the rest for less
/// than a scanner call and its bookkeeping cost.
const ACCELERATION_MIN_REST: usize = 48;
/// Self-loop bytes stepped inline before invoking an unproven SIMD scanner,
/// avoiding scanner call overhead on dense haystacks while still accelerating
/// sparse medium-length haystacks.
const ACCELERATION_PROBE_BYTES: usize = 4;

/// The position a walk keeps while it has found no match.
const NO_MATCH: usize = usize::MAX;

/// The outcome for the match position `at`, or for none when `NO_MATCH`.
#[expect(clippy::inline_always, reason = "part of the hot walk loops")]
#[inline(always)]
const fn outcome(at: usize) -> DfaOutcome {
    if at == NO_MATCH {
        DfaOutcome::NoMatch
    } else {
        DfaOutcome::Found(at)
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit to preserve the specialized calling convention"
)]
#[expect(
    clippy::too_many_lines,
    reason = "one lowering or scanner keeps its mutually dependent grammar branches together"
)]
#[expect(
    clippy::inline_always,
    reason = "erase unused acceleration and early-exit branches"
)]
#[inline(always)]
fn find_end_impl<
    const EARLY: bool,
    const PROBE: bool,
    const ACCELERATE: bool,
    const SECOND: bool,
    const SKIP_PROBE_MASK: u8,
>(
    t: &DfaTables<'_>,
    haystack: &[u8],
    at: usize,
    terminator: u8,
    budget: usize,
    accelerated_from: u16,
    acceleration: (u16, u16, impl FnMut(&[u8], usize) -> Option<usize>),
    member: (u16, impl FnMut(&[u8], usize) -> Option<usize>),
    secondary: (u16, impl FnMut(&[u8], usize) -> Option<usize>),
    mut cursor: Option<&mut DfaCursor>,
) -> DfaOutcome {
    let (group_first, group_last, mut next_exit) = acceleration;
    let grouped = group_first != group_last;
    let group = usize::from(group_first)..=usize::from(group_last);
    let (member_state, mut next_member_exit) = member;
    let (secondary_state, mut next_secondary_exit) = secondary;
    // `find_at` is public and its `start` is the caller's, so a start past the
    // end is a question to answer rather than a contract to assume.
    const {
        assert!(
            EARLY || !PROBE,
            "a probe stops at the first accepting entry"
        );
    };
    if at > haystack.len() {
        return DfaOutcome::NoMatch;
    }
    // While the walk accelerates, an entry into a state at or above
    // `accelerated_from` leaves the ordinary loop so the scanner can run. Once
    // the scans skip too little to pay for leaving the loop, the walk lowers
    // its guard to the ordinary limit and reads those entries as ordinary.
    let mut accelerating = ACCELERATE || SECOND;
    if t.quit_non_ascii {
        if !PROBE {
            if !haystack.is_ascii() {
                return DfaOutcome::Quit;
            }
        } else if haystack[at..haystack.len().min(at.saturating_add(budget))].is_ascii() {
            // Scans may pass the bytes checked here, so a probe only steps.
            accelerating = false;
        } else {
            if let Some(cursor) = cursor {
                *cursor = DfaCursor {
                    state: start_state(t, haystack[..at].last(), terminator),
                    at,
                };
            }
            return DfaOutcome::Quit;
        }
    }
    // The bytes a probe may still step; scans do not spend them.
    let mut remaining = budget;
    let ordinary = t.ordinary_limit;
    let mut limit = if accelerating {
        accelerated_from.min(ordinary)
    } else {
        ordinary
    };
    // A probe settles short answers, so its first scan gets no slack.
    let mut credit = if PROBE { 0 } else { ACCELERATION_CREDIT };
    let (mut state, mut i) = match cursor.as_deref() {
        Some(&DfaCursor { state, at }) if !PROBE => (state, at),
        _ => (start_state(t, haystack[..at].last(), terminator), at),
    };
    // One past where the last match found so far ends, or zero for none, so
    // that a match at the byte before `i` is the test `after == i`.
    let mut after = 0_usize;
    // Whether the last two bytes read here both ended a match.
    let mut dense = false;
    // The start state is inspected exactly as the target of a special entry is.
    let mut special = true;
    loop {
        if special {
            if state == usize::from(DFA_DEAD) {
                return outcome(after.wrapping_sub(1));
            }
            if accelerating && haystack.len() - i < ACCELERATION_MIN_REST {
                accelerating = false;
                limit = ordinary;
            } else if accelerating {
                // A member with its own scanner skips only its self loops.
                let own = ACCELERATE && state == usize::from(member_state);
                let in_group = ACCELERATE && !own && group.contains(&state);
                let second = !own && !in_group && SECOND && state == usize::from(secondary_state);
                if own || in_group || second {
                    let mut probed = 0usize;
                    let mut exited_early = false;
                    let skip_probe = (own && (SKIP_PROBE_MASK & 1) != 0)
                        || (in_group && (SKIP_PROBE_MASK & 2) != 0)
                        || (second && (SKIP_PROBE_MASK & 4) != 0);
                    if !PROBE && !skip_probe && credit <= ACCELERATION_CREDIT {
                        let probe_end = (i + ACCELERATION_PROBE_BYTES).min(haystack.len());
                        let mut p = i;
                        let mut s = state;
                        while p < probe_end {
                            let entry = t.entry(s, haystack[p]);
                            if entry & (DFA_MATCH_FLAG | DFA_SPECIAL_FLAG) != 0 {
                                exited_early = true;
                                break;
                            }
                            let next = usize::from(entry);
                            let stays = if in_group {
                                group.contains(&next)
                            } else {
                                next == s
                            };
                            if !stays {
                                exited_early = true;
                                break;
                            }
                            s = next;
                            p += 1;
                        }
                        probed = p - i;
                        state = s;
                        i = p;
                    }
                    if exited_early {
                        credit -= ACCELERATION_BREAK_EVEN;
                        if credit < 0 {
                            accelerating = false;
                            limit = ordinary;
                        }
                    } else {
                        let exit = if own {
                            next_member_exit(haystack, i)
                        } else if in_group {
                            next_exit(haystack, i)
                        } else {
                            next_secondary_exit(haystack, i)
                        };
                        // A group's skipped bytes leave it in the state its last
                        // skipped byte names, whichever member read that byte.
                        let regroup = grouped && in_group;
                        let Some(exit) = exit else {
                            state = restep(t, haystack, state, i, haystack.len(), regroup);
                            break;
                        };
                        state = restep(t, haystack, state, i, exit, regroup);
                        let skipped = isize::try_from(probed + (exit - i))
                            .unwrap_or(isize::MAX)
                            .min(ACCELERATION_CREDIT_CAP);
                        credit = (credit + skipped - ACCELERATION_BREAK_EVEN)
                            .min(ACCELERATION_CREDIT_CAP);
                        if credit < 0 {
                            accelerating = false;
                            limit = ordinary;
                        }
                        if !PROBE && !EARLY {
                            let Some(&exit_byte) = haystack.get(exit) else {
                                break;
                            };
                            let entry = t.entry(state, exit_byte);
                            state = usize::from(entry & DFA_STATE_MASK);
                            if entry & DFA_MATCH_FLAG != 0 {
                                dense = after == exit && after != 0;
                                after = exit + 1;
                            }
                            i = exit + 1;
                            if entry & DFA_SPECIAL_FLAG != 0 || state >= usize::from(limit) {
                                special = true;
                                continue;
                            }
                            if i >= haystack.len() {
                                break;
                            }
                        } else {
                            i = exit;
                        }
                    }
                }
            }
        }
        // `entry` is the next entry at or above the limit, read at offset `i`.
        let entry = if state < usize::from(limit) {
            let end = if PROBE {
                haystack.len().min(i.saturating_add(remaining))
            } else {
                haystack.len()
            };
            // Every ordinary entry names a state below the limit, whose row the
            // promised padding keeps in bounds for any byte class. Each limit
            // gets its own loop, so the loop compares against a constant.
            // Once a walk that reports every match sees two in a row, it is
            // usually inside a greedy repetition that accepts at every byte it
            // consumes, so it records those entries and goes on. Until then it
            // keeps the loop free of that bookkeeping.
            let bytes = &haystack[i..end];
            let walked = if !EARLY && dense {
                if accelerating {
                    let limit = accelerated_from.min(ordinary);
                    walk_ordinary::<true>(t, bytes, &mut state, limit, i, &mut after)
                } else {
                    walk_ordinary::<true>(t, bytes, &mut state, ordinary, i, &mut after)
                }
            } else if accelerating {
                let limit = accelerated_from.min(ordinary);
                walk_ordinary::<false>(t, bytes, &mut state, limit, i, &mut after)
            } else {
                walk_ordinary::<false>(t, bytes, &mut state, ordinary, i, &mut after)
            };
            let Some((entry, offset)) = walked else {
                if PROBE && end < haystack.len() {
                    if let Some(cursor) = cursor.as_deref_mut() {
                        *cursor = DfaCursor { state, at: end };
                    }
                    return DfaOutcome::Quit;
                }
                break;
            };
            if PROBE {
                remaining -= offset + 1;
            }
            i += offset;
            entry
        } else {
            let Some(&byte) = haystack.get(i) else {
                break;
            };
            if PROBE {
                let Some(rest) = remaining.checked_sub(1) else {
                    if let Some(cursor) = cursor.as_deref_mut() {
                        *cursor = DfaCursor { state, at: i };
                    }
                    return DfaOutcome::Quit;
                };
                remaining = rest;
            }
            t.entry(state, byte)
        };
        state = usize::from(entry & DFA_STATE_MASK);
        // A zero limit marks nothing, so every target needs inspecting.
        special = entry & DFA_SPECIAL_FLAG != 0 || state >= usize::from(limit);
        if entry & DFA_MATCH_FLAG != 0 {
            if EARLY {
                return DfaOutcome::Found(i);
            }
            // `after` is zero before the first match, which `i` can also be.
            dense = after == i && after != 0;
            after = i + 1;
        }
        i += 1;
    }
    if t.eoi_match[t.index_of(state)] {
        after = haystack.len() + 1;
    }
    outcome(after.wrapping_sub(1))
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
/// Whether any accepting state is reachable at or after `at`.
///
/// Unlike [`find_end`], this does not retain the leftmost branch's preferred
/// end. Boolean existence has no extent to preserve, so the first accepting
/// transition can return immediately.
#[must_use]
#[inline(always)]
pub fn is_match(t: &DfaTables<'_>, haystack: &[u8], at: usize, terminator: u8) -> bool {
    matches!(
        find_any_end(t, haystack, at, terminator),
        DfaOutcome::Found(_)
    )
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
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

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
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

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
/// Walk `t` backwards from `end` to find the earliest match start, quitting
/// only when the walk reaches a non-ASCII byte while `t.quit_non_ascii` is set.
#[doc(hidden)]
#[must_use]
#[inline(always)]
pub fn find_start_tail(
    t: &DfaTables<'_>,
    haystack: &[u8],
    end: usize,
    terminator: u8,
) -> DfaOutcome {
    find_start_tail_impl::<false>(t, haystack, end, terminator)
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
/// Walk `t` backwards from `end` until any match start is found or the walk
/// dies, quitting only when the walk reaches a non-ASCII byte while
/// `t.quit_non_ascii` is set.
#[doc(hidden)]
#[must_use]
#[inline(always)]
pub fn find_any_start_tail(
    t: &DfaTables<'_>,
    haystack: &[u8],
    end: usize,
    terminator: u8,
) -> DfaOutcome {
    find_start_tail_impl::<true>(t, haystack, end, terminator)
}

/// Count the matches of a nonnullable pattern from the occurrences of an
/// inner literal that every match holds at the end of its prefix.
///
/// `prefix` is the mirrored table of the part of the pattern before the
/// literal, and the caller promises that this part cannot read the
/// literal's first byte. So no match starts before the start that a walk back
/// from the first literal occurrence recovers, and no such walk crosses an
/// earlier occurrence. `find_literal` returns the first occurrence at or after
/// its offset. `find_end` is the unanchored forward walk of the whole pattern,
/// and returns the end of the leftmost match at or after its offset. Once
/// occurrences come too close together to pay for finding them, the count
/// goes on with `find_end` alone.
#[doc(hidden)]
#[must_use]
#[expect(
    clippy::inline_always,
    reason = "specialize the loop for the emitted literal search and forward walk"
)]
#[inline(always)]
pub fn count_reverse_inner(
    prefix: &DfaTables<'_>,
    haystack: &[u8],
    min_len: usize,
    terminator: u8,
    mut find_literal: impl FnMut(&[u8], usize) -> Option<usize>,
    mut find_end: impl FnMut(&[u8], usize) -> Option<usize>,
) -> usize {
    debug_assert!(min_len > 0 && !prefix.quit_non_ascii);
    let mut count = 0;
    // No match starts before `from`, and every match that starts at or after
    // it holds its literal at or after `literal_from`.
    let mut from = 0;
    let mut literal_from = 0;
    let mut credit = ACCELERATION_CREDIT;
    while haystack.len() - from >= min_len {
        if credit < 0 {
            let Some(end) = find_end(haystack, from) else {
                break;
            };
            count += 1;
            from = end;
            continue;
        }
        let Some(at) = find_literal(haystack, literal_from) else {
            break;
        };
        let skipped = isize::try_from(at - literal_from)
            .unwrap_or(isize::MAX)
            .min(ACCELERATION_CREDIT_CAP);
        credit = (credit + skipped - ACCELERATION_BREAK_EVEN).min(ACCELERATION_CREDIT_CAP);
        let DfaOutcome::Found(start) = find_start(prefix, haystack, at, from, terminator) else {
            literal_from = at + 1;
            continue;
        };
        let Some(end) = find_end(haystack, start) else {
            break;
        };
        count += 1;
        from = end;
        literal_from = end;
    }
    count
}

/// Walk a table without acceleration.
///
/// `EARLY`, `PROBE`, `budget`, and `cursor` have the same meaning as in
/// [`find_end_accelerated`].
#[doc(hidden)]
#[must_use]
#[expect(
    clippy::inline_always,
    reason = "specialize the walk for constant emitted tables"
)]
#[inline(always)]
pub fn walk_end<const EARLY: bool, const PROBE: bool>(
    t: &DfaTables<'_>,
    haystack: &[u8],
    at: usize,
    terminator: u8,
    budget: usize,
    cursor: Option<&mut DfaCursor>,
) -> DfaOutcome {
    find_end_impl::<EARLY, PROBE, false, false, 0>(
        t,
        haystack,
        at,
        terminator,
        budget,
        DFA_SPECIAL_FLAG,
        (DFA_DEAD, DFA_DEAD, |_, _| None),
        (DFA_DEAD, |_, _| None),
        (DFA_DEAD, |_, _| None),
        cursor,
    )
}

/// Decide within `budget` stepped bytes whether the walk from `at` accepts
/// anywhere, as [`find_any_end`] would.
///
/// Returns [`DfaOutcome::Found`] once the walk accepts and
/// [`DfaOutcome::NoMatch`] once it dies or exhausts the input without
/// accepting. Returns [`DfaOutcome::Quit`] when it is still undecided after
/// `budget` bytes, or when the table cannot judge the bytes it would walk.
#[doc(hidden)]
#[must_use]
#[inline]
pub fn probe_end(
    t: &DfaTables<'_>,
    haystack: &[u8],
    at: usize,
    terminator: u8,
    budget: usize,
) -> DfaOutcome {
    find_end_impl::<true, true, false, false, 0>(
        t,
        haystack,
        at,
        terminator,
        budget,
        DFA_SPECIAL_FLAG,
        (DFA_DEAD, DFA_DEAD, |_, _| None),
        (DFA_DEAD, |_, _| None),
        (DFA_DEAD, |_, _| None),
        None,
    )
}

/// Decide within `budget` bytes whether any match ends at `end`.
///
/// Returns `Some(true)` once a start is found, `Some(false)` once the walk dies
/// or exhausts the input without one, and `None` when it is still undecided at
/// the budget or the table cannot judge the bytes it would walk.
#[doc(hidden)]
#[must_use]
#[expect(
    clippy::inline_always,
    reason = "specialize the walk for constant emitted tables"
)]
#[inline(always)]
pub fn probe_any_start(
    t: &DfaTables<'_>,
    haystack: &[u8],
    end: usize,
    budget: usize,
    terminator: u8,
) -> Option<bool> {
    let floor = end.saturating_sub(budget);
    if t.quit_non_ascii && !haystack[floor..haystack.len().min(end + 1)].is_ascii() {
        return None;
    }
    let limit = t.ordinary_limit;
    let mut state = start_state(t, haystack.get(end), terminator);
    let mut i = end;
    loop {
        if limit != 0 && i > floor {
            i = floor
                + walk_ordinary_reverse::<false>(
                    t,
                    &haystack[floor..i],
                    &mut state,
                    limit,
                    0,
                    &mut 0,
                );
        }
        if i == 0 {
            return Some(t.eoi_match[t.index_of(state)]);
        }
        let entry = t.entry(state, haystack[i - 1]);
        if entry & DFA_MATCH_FLAG != 0 {
            return Some(true);
        }
        if i == floor {
            return None;
        }
        state = usize::from(entry & DFA_STATE_MASK);
        if state == usize::from(DFA_DEAD) {
            return Some(false);
        }
        i -= 1;
    }
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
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
    let limit = t.ordinary_limit;
    let mut state = start_state(t, haystack.get(end), terminator);
    // Where the leftmost match found so far starts, or `NO_MATCH`.
    let mut last = NO_MATCH;
    // Whether the last two bytes read here both began a match.
    let mut dense = false;
    let mut i = end;
    loop {
        if limit != 0 && i > floor {
            // Entries below the limit neither accept nor die, so only the floor
            // and the first entry at or above the limit end this stretch. That
            // entry is read again below. Once a walk that reports the leftmost
            // start sees two in a row, it is usually inside a greedy repetition
            // that accepts at every byte, so it records those entries and goes
            // on.
            let bytes = &haystack[floor..i];
            i = floor
                + if !STOP_ON_MATCH && dense {
                    walk_ordinary_reverse::<true>(t, bytes, &mut state, limit, floor, &mut last)
                } else {
                    walk_ordinary_reverse::<false>(t, bytes, &mut state, limit, floor, &mut last)
                };
        }
        // Offset zero is where the reversed haystack truly ends, and the only
        // place the end-of-input conditions may fire. A higher floor is a place
        // the search chose to stop, so the byte to its left still supplies the
        // context the match condition needs.
        if i == 0 {
            if t.eoi_match[t.index_of(state)] {
                last = 0;
            }
            return outcome(last);
        }
        let entry = t.entry(state, haystack[i - 1]);
        // Whether a reverse match ends here is a property of the state and the
        // byte to its left, so it must be read before the floor is honoured --
        // reaching the floor is the last position a match may begin at, not one
        // past it.
        if entry & DFA_MATCH_FLAG != 0 {
            if STOP_ON_MATCH {
                return DfaOutcome::Found(i);
            }
            dense = last == i + 1;
            last = i;
        }
        if i == floor {
            return outcome(last);
        }
        state = usize::from(entry & DFA_STATE_MASK);
        if state == usize::from(DFA_DEAD) {
            return outcome(last);
        }
        i -= 1;
    }
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
#[inline(always)]
fn find_start_tail_impl<const STOP_ON_MATCH: bool>(
    t: &DfaTables<'_>,
    haystack: &[u8],
    end: usize,
    terminator: u8,
) -> DfaOutcome {
    if !t.quit_non_ascii {
        return find_start_impl::<STOP_ON_MATCH>(t, haystack, end, 0, terminator);
    }
    if haystack.get(end).is_some_and(|&byte| byte >= 0x80) {
        return DfaOutcome::Quit;
    }
    let mut state = start_state(t, haystack.get(end), terminator);
    let mut last = NO_MATCH;
    let mut i = end;
    loop {
        if i == 0 {
            if t.eoi_match[t.index_of(state)] {
                last = 0;
            }
            return outcome(last);
        }
        let byte = haystack[i - 1];
        if byte >= 0x80 {
            return DfaOutcome::Quit;
        }
        let entry = t.entry(state, byte);
        if entry & DFA_MATCH_FLAG != 0 {
            if STOP_ON_MATCH {
                return DfaOutcome::Found(i);
            }
            last = i;
        }
        state = usize::from(entry & DFA_STATE_MASK);
        if state == usize::from(DFA_DEAD) {
            return outcome(last);
        }
        i -= 1;
    }
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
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

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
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

/// Decode `N` little-endian `u32`s from the bytes the compiler emitted.
///
/// # Panics
///
/// If `bytes` is not exactly `4 * N` long.
#[must_use]
pub const fn decode_u32s<const N: usize>(bytes: &[u8]) -> [u32; N] {
    assert!(bytes.len() == N * 4, "u32 table has the wrong length");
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
    use super::{
        DFA_MATCH_FLAG, DFA_SPECIAL_FLAG, DfaCursor, DfaOutcome, DfaTables, decode_u16s,
        find_any_start, find_start, probe_end, walk_end,
    };

    /// A probe either agrees with the unbudgeted walk or stays undecided, and
    /// it must decide when `decides`.
    #[track_caller]
    fn assert_probe_agrees(probe: DfaOutcome, any: DfaOutcome, decides: bool) {
        if decides || probe != DfaOutcome::Quit && any != DfaOutcome::Quit {
            assert_eq!(probe, any);
        }
    }

    #[test]
    #[expect(
        clippy::too_many_lines,
        reason = "the test keeps its table fixture and all dependent assertions together"
    )]
    fn paired_acceleration_preserves_accepting_exits_eof_bounds_and_quit() {
        let mut classes = [3; 256];
        classes[usize::from(b'a')] = 0;
        classes[usize::from(b'b')] = 1;
        classes[usize::from(b'!')] = 2;
        let transitions = [0, 0, 0, 0, 1, 2, 0, 0, 0, 2, DFA_MATCH_FLAG, 0];
        let mut table = DfaTables {
            byte_classes: &classes,
            class_count: 4,
            trans: &transitions,
            eoi_match: &[false, false, true],
            starts: &[1; 4],
            quit_non_ascii: false,
            premultiplied: false,
            row_shift: 0,
            ordinary_limit: 0,
        };
        let mut first_calls = 0;
        let mut second_calls = 0;
        // Long enough that both runs leave more than the minimum rest to scan.
        let run = super::ACCELERATION_MIN_REST + 4;
        let mut haystack = Vec::with_capacity(run * 2 + 1);
        haystack.resize(run, b'a');
        haystack.resize(run * 2, b'b');
        haystack.push(b'!');
        let result = super::find_end_accelerated_pair::<false, false, 0>(
            &table,
            &haystack,
            0,
            b'\n',
            usize::MAX,
            DFA_SPECIAL_FLAG,
            (1, |bytes, from| {
                first_calls += 1;
                (from..bytes.len()).find(|&at| bytes[at] != b'a')
            }),
            (2, |bytes, from| {
                second_calls += 1;
                (from..bytes.len()).find(|&at| bytes[at] != b'b')
            }),
            None,
        );
        assert_eq!(result, DfaOutcome::Found(run * 2));
        assert_eq!((first_calls, second_calls), (1, 1));
        assert_eq!(
            super::find_end(&table, b"aaabbb", 0, b'\n'),
            DfaOutcome::Found(6)
        );
        for quit in [false, true] {
            table.quit_non_ascii = quit;
            for length in 0..=5 {
                for mut ordinal in 0..5usize.pow(length) {
                    let mut bytes = Vec::new();
                    for _ in 0..length {
                        bytes.push([b'a', b'b', b'!', b'\n', 0xff][ordinal % 5]);
                        ordinal /= 5;
                    }
                    for from in 0..=bytes.len() + 1 {
                        let first = (1, |bytes: &[u8], from| {
                            (from..bytes.len()).find(|&at| bytes[at] != b'a')
                        });
                        let second = (2, |bytes: &[u8], from| {
                            (from..bytes.len()).find(|&at| bytes[at] != b'b')
                        });
                        assert_eq!(
                            super::find_end_accelerated_pair::<false, false, 0>(
                                &table,
                                &bytes,
                                from,
                                b'\n',
                                usize::MAX,
                                DFA_SPECIAL_FLAG,
                                first,
                                second,
                                None,
                            ),
                            super::find_end(&table, &bytes, from, b'\n'),
                            "{bytes:?} from {from}, quit {quit}",
                        );
                        let any = super::find_any_end(&table, &bytes, from, b'\n');
                        assert_eq!(
                            super::find_end_accelerated_pair::<true, false, 0>(
                                &table,
                                &bytes,
                                from,
                                b'\n',
                                usize::MAX,
                                DFA_SPECIAL_FLAG,
                                first,
                                second,
                                None,
                            ),
                            any,
                        );
                        for budget in [0, 1, 2, 4, usize::MAX] {
                            let mut cursor = DfaCursor::default();
                            let probe = super::find_end_accelerated_pair::<true, true, 0>(
                                &table,
                                &bytes,
                                from,
                                b'\n',
                                budget,
                                DFA_SPECIAL_FLAG,
                                first,
                                second,
                                Some(&mut cursor),
                            );
                            assert_probe_agrees(
                                probe,
                                any,
                                !quit && budget >= bytes.len().saturating_sub(from),
                            );
                            if probe == DfaOutcome::Quit && from <= bytes.len() {
                                let resumed = super::find_end_accelerated_pair::<true, false, 0>(
                                    &table,
                                    &bytes,
                                    from,
                                    b'\n',
                                    usize::MAX,
                                    DFA_SPECIAL_FLAG,
                                    first,
                                    second,
                                    Some(&mut cursor),
                                );
                                assert_eq!(resumed, any, "{bytes:?} from {from} budget {budget}");
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    #[expect(
        clippy::too_many_lines,
        reason = "the test keeps its table fixture and all dependent assertions together"
    )]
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
            premultiplied: false,
            row_shift: 0,
            ordinary_limit: 0,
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
                                        (left, right) => {
                                            assert_eq!(left, right, "existence differs");
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// Encode a plain table as the compiler does: padded, optionally
    /// premultiplied, with entries into dead and accelerated states marked.
    fn encode(
        trans: &[u16],
        class_count: usize,
        premultiplied: bool,
        accelerated: &[u16],
    ) -> (Vec<u16>, u16) {
        use super::{DFA_SPECIAL_FLAG, DFA_STATE_MASK};
        let states = trans.len() / class_count;
        let id = |state: u16| {
            if premultiplied {
                state
                    * u16::try_from(class_count)
                        .expect("test fixture must compile or produce the expected match")
            } else {
                state
            }
        };
        let mut encoded: Vec<u16> = trans
            .iter()
            .enumerate()
            .map(|(index, &entry)| {
                let target = entry & DFA_STATE_MASK;
                let source = u16::try_from(index / class_count)
                    .expect("test fixture must compile or produce the expected match");
                let special = target == 0 || (target != source && accelerated.contains(&target));
                id(target) | (entry & DFA_MATCH_FLAG) | if special { DFA_SPECIAL_FLAG } else { 0 }
            })
            .collect();
        encoded.resize((states - 1) * class_count + 256, DFA_SPECIAL_FLAG);
        (
            encoded,
            id(u16::try_from(states - 1)
                .expect("test fixture must compile or produce the expected match"))
                + 1,
        )
    }

    #[test]
    #[expect(
        clippy::too_many_lines,
        reason = "the test keeps its table fixture and all dependent assertions together"
    )]
    fn encoded_tables_walk_like_plain_tables() {
        let mut classes = [0u8; 256];
        for (byte, class) in classes.iter_mut().enumerate() {
            *class = u8::try_from(byte % 3)
                .expect("test fixture must compile or produce the expected match");
        }
        let alphabet = [0u8, 1, 2, b'\n'];
        let mut seed = 0x2545_F491_u32;
        let mut random = move |bound: u16| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            u16::try_from(seed % u32::from(bound))
                .expect("test fixture must compile or produce the expected match")
        };
        for _ in 0..96 {
            let states = 2 + random(4);
            // Dense accepting entries form the runs the walks consume in bulk.
            let match_odds = 1 + random(4);
            let trans: Vec<u16> = (0..states * 3)
                .map(|index| {
                    if index < 3 {
                        return 0;
                    }
                    let flag = if random(match_odds) == 0 {
                        DFA_MATCH_FLAG
                    } else {
                        0
                    };
                    random(states) | flag
                })
                .collect();
            let eoi: Vec<bool> = (0..states)
                .map(|state| state > 0 && random(3) == 0)
                .collect();
            let starts = [0, 0, 0, 0].map(|_: u16| random(states));
            let accelerated = 1 + random(states - 1);
            let plain = DfaTables {
                byte_classes: &classes,
                class_count: 3,
                trans: &trans,
                eoi_match: &eoi,
                starts: &starts,
                quit_non_ascii: false,
                premultiplied: false,
                row_shift: 0,
                ordinary_limit: 0,
            };
            let row = usize::from(accelerated) * 3;
            let scan = |bytes: &[u8], from: usize| {
                (from..bytes.len()).find(|&at| {
                    trans[row + usize::from(classes[usize::from(bytes[at])])] != accelerated
                })
            };
            for premultiplied in [false, true] {
                let (encoded, limit) = encode(&trans, 3, premultiplied, &[accelerated]);
                let id = |state: u16| if premultiplied { state * 3 } else { state };
                let encoded_starts = starts.map(id);
                let fast = DfaTables {
                    trans: &encoded,
                    starts: &encoded_starts,
                    premultiplied,
                    row_shift: 0,
                    ordinary_limit: limit,
                    ..plain
                };
                for length in 0..=6u32 {
                    for mut ordinal in 0..4usize.pow(length) {
                        let mut bytes = Vec::new();
                        for _ in 0..length {
                            bytes.push(alphabet[ordinal % 4]);
                            ordinal /= 4;
                        }
                        for from in 0..=bytes.len() {
                            let expected = super::find_end(&plain, &bytes, from, b'\n');
                            assert_eq!(super::find_end(&fast, &bytes, from, b'\n'), expected);
                            assert_eq!(
                                super::find_end_accelerated::<false, false, 0>(
                                    &fast,
                                    &bytes,
                                    from,
                                    b'\n',
                                    usize::MAX,
                                    DFA_SPECIAL_FLAG,
                                    id(accelerated),
                                    scan,
                                    None,
                                ),
                                expected,
                            );
                            let any = super::find_any_end(&plain, &bytes, from, b'\n');
                            assert_eq!(super::find_any_end(&fast, &bytes, from, b'\n'), any);
                            for budget in [0, 1, 2, 3, usize::MAX] {
                                let mut cursor = DfaCursor::default();
                                let probe = super::find_end_accelerated::<true, true, 0>(
                                    &fast,
                                    &bytes,
                                    from,
                                    b'\n',
                                    budget,
                                    DFA_SPECIAL_FLAG,
                                    id(accelerated),
                                    scan,
                                    Some(&mut cursor),
                                );
                                assert_probe_agrees(probe, any, budget >= bytes.len() - from);
                                if probe == DfaOutcome::Quit {
                                    let resumed = super::find_end_accelerated::<true, false, 0>(
                                        &fast,
                                        &bytes,
                                        from,
                                        b'\n',
                                        usize::MAX,
                                        DFA_SPECIAL_FLAG,
                                        id(accelerated),
                                        scan,
                                        Some(&mut cursor),
                                    );
                                    assert_eq!(
                                        resumed, any,
                                        "{bytes:?} from {from} budget {budget}"
                                    );
                                }
                            }
                            assert_eq!(
                                matches!(expected, DfaOutcome::Found(_)),
                                matches!(any, DfaOutcome::Found(_)),
                            );
                            for floor in 0..=from {
                                assert_eq!(
                                    find_start(&fast, &bytes, from, floor, b'\n'),
                                    find_start(&plain, &bytes, from, floor, b'\n'),
                                );
                                assert_eq!(
                                    find_any_start(&fast, &bytes, from, floor, b'\n'),
                                    find_any_start(&plain, &bytes, from, floor, b'\n'),
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    #[expect(
        clippy::too_many_lines,
        reason = "the test keeps its table fixture and all dependent assertions together"
    )]
    fn chunked_walks_agree_across_chunk_boundaries() {
        let mut classes = [0u8; 256];
        for (byte, class) in classes.iter_mut().enumerate() {
            *class = u8::try_from(byte % 3)
                .expect("test fixture must compile or produce the expected match");
        }
        let alphabet = [0u8, 1, 2, b'\n'];
        let mut seed = 0x9E37_79B9_u32;
        let mut random = move |bound: u32| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed % bound
        };
        for _ in 0..24 {
            let states = 2 + u16::try_from(random(4))
                .expect("test fixture must compile or produce the expected match");
            // Rare dead and accepting entries leave ordinary runs longer
            // than one 16-byte chunk.
            let trans: Vec<u16> = (0..states * 3)
                .map(|index| {
                    if index < 3 {
                        return 0;
                    }
                    let target = if random(40) == 0 {
                        0
                    } else {
                        1 + u16::try_from(random(u32::from(states) - 1))
                            .expect("test fixture must compile or produce the expected match")
                    };
                    target | if random(24) == 0 { DFA_MATCH_FLAG } else { 0 }
                })
                .collect();
            let eoi: Vec<bool> = (0..states)
                .map(|state| state > 0 && random(2) == 0)
                .collect();
            let starts = [0, 0, 0, 0].map(|_: u16| {
                1 + u16::try_from(random(u32::from(states) - 1))
                    .expect("test fixture must compile or produce the expected match")
            });
            let plain = DfaTables {
                byte_classes: &classes,
                class_count: 3,
                trans: &trans,
                eoi_match: &eoi,
                starts: &starts,
                quit_non_ascii: false,
                premultiplied: false,
                row_shift: 0,
                ordinary_limit: 0,
            };
            let quit = DfaTables {
                quit_non_ascii: true,
                ..plain
            };
            assert_eq!(probe_end(&quit, &[0, 0xff], 0, b'\n', 2), DfaOutcome::Quit);
            for premultiplied in [false, true] {
                let (encoded, limit) = encode(&trans, 3, premultiplied, &[]);
                let id = |state: u16| if premultiplied { state * 3 } else { state };
                let encoded_starts = starts.map(id);
                let fast = DfaTables {
                    trans: &encoded,
                    starts: &encoded_starts,
                    premultiplied,
                    row_shift: 0,
                    ordinary_limit: limit,
                    ..plain
                };
                for length in [0, 1, 15, 16, 17, 31, 32, 33, 34, 47, 48, 49] {
                    for _ in 0..2 {
                        let bytes: Vec<u8> = (0..length)
                            .map(|_| {
                                alphabet[usize::try_from(random(4)).expect(
                                    "test fixture must compile or produce the expected match",
                                )]
                            })
                            .collect();
                        for from in 0..=bytes.len() {
                            assert_eq!(
                                super::find_end(&fast, &bytes, from, b'\n'),
                                super::find_end(&plain, &bytes, from, b'\n'),
                                "{bytes:?} from {from}",
                            );
                            let any = super::find_any_end(&plain, &bytes, from, b'\n');
                            assert_eq!(super::find_any_end(&fast, &bytes, from, b'\n'), any);
                            for budget in [0, 1, 15, 16, 17, 33, usize::MAX] {
                                for table in [&plain, &fast] {
                                    let probe = probe_end(table, &bytes, from, b'\n', budget);
                                    assert_probe_agrees(probe, any, budget >= bytes.len() - from);
                                    let mut cursor = DfaCursor::default();
                                    let probe = walk_end::<true, true>(
                                        table,
                                        &bytes,
                                        from,
                                        b'\n',
                                        budget,
                                        Some(&mut cursor),
                                    );
                                    assert_probe_agrees(probe, any, budget >= bytes.len() - from);
                                    if probe == DfaOutcome::Quit {
                                        let resumed = walk_end::<true, false>(
                                            table,
                                            &bytes,
                                            from,
                                            b'\n',
                                            usize::MAX,
                                            Some(&mut cursor),
                                        );
                                        assert_eq!(resumed, any, "{bytes:?} from {from}");
                                    }
                                }
                            }
                            for floor in [0, 1, 15, 16, 17, 32, from] {
                                if floor > from {
                                    continue;
                                }
                                assert_eq!(
                                    find_start(&fast, &bytes, from, floor, b'\n'),
                                    find_start(&plain, &bytes, from, floor, b'\n'),
                                    "{bytes:?} from {from} floor {floor}",
                                );
                                assert_eq!(
                                    find_any_start(&fast, &bytes, from, floor, b'\n'),
                                    find_any_start(&plain, &bytes, from, floor, b'\n'),
                                );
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
