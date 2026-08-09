//! Turning the NFA into a deterministic table, without losing leftmost-first.
//!
//! # The one idea
//!
//! A DFA state is an *ordered* set of NFA states, highest priority first, and
//! when the closure of that set reaches a `Match` everything below it is thrown
//! away. That single rule is what makes the table agree with a backtracker.
//!
//! Seen from the backtracker, the ordered set is the set of alternatives it
//! still has on its stack, in the order it would try them; a match found at
//! some point in that order means every alternative it had not yet reached is
//! now unreachable, because the backtracker would have returned before getting
//! to them. Dropping them is not an optimisation, it is the semantics: keep
//! them and the automaton reports the *longest* match instead of the *first*,
//! which is the difference between us and a POSIX engine.
//!
//! # Why a state carries what came before it
//!
//! `^`, `\b` and friends are conditions on a position, not on a byte, and half
//! of what they need is the byte on the *left*. A table indexed only by the
//! byte in hand could not evaluate them, so the state identity carries a
//! summary of the previous byte -- start of input, word, line terminator, or
//! none of those. Four values, which is why this costs almost nothing.
//!
//! The other half of those conditions is the byte on the right, which is known
//! only when the transition is taken. So "does a match end here" is a property
//! of a state *and* the byte that follows it, not of the state alone, and the
//! transition table carries it as a flag on the entry rather than a column of
//! its own.
//!
//! # Both directions come from here
//!
//! A forward pass over the pattern finds where the leftmost match *ends*; it
//! cannot say where it began, because a DFA has no memory of the path it took.
//! The start is recovered by running the *mirrored* pattern backwards from that
//! end, and the mirrored pattern is an ordinary pattern, so it determinizes
//! here too. The only difference is the rule above: the reverse pass wants the
//! furthest start rather than the first, so it does not truncate on a match.
//! See [`Semantics`].

use std::mem;

use crate::fast_hash::{FastHashMap, FastHashSet, fast_map_with_capacity};
use std::rc::Rc;

use super::budget::Budget;
use super::nfa::{Look, Nfa, State, StateId};
use std::array;
use std::iter;

/// What the previous byte was, as far as any look condition can tell.
///
/// The whole reason a DFA state is more than a set of NFA states. Four values
/// suffice because no condition asks anything finer, and because a word byte is
/// never a line terminator.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum Prev {
    /// There is no previous byte: the search is at the very start.
    Start,
    /// An ASCII word byte.
    Word,
    /// The line terminator.
    Terminator,
    /// Anything else.
    Other,
}

impl Prev {
    /// How many there are, which is the number of start states a table needs.
    pub(crate) const COUNT: usize = 4;

    /// The context a byte leaves behind it.
    pub(super) fn of(b: u8, terminator: u8) -> Self {
        if b == terminator {
            Self::Terminator
        } else if is_word_byte(b) {
            Self::Word
        } else {
            Self::Other
        }
    }

    /// Index into a table of one entry per context.
    pub(crate) fn index(self) -> usize {
        match self {
            Self::Start => 0,
            Self::Word => 1,
            Self::Terminator => 2,
            Self::Other => 3,
        }
    }

    /// Every context, in index order.
    pub(crate) fn all() -> [Self; Self::COUNT] {
        [Self::Start, Self::Word, Self::Terminator, Self::Other]
    }
}

/// Is `b` a word byte under the ASCII rule?
///
/// The only rule a byte automaton can apply. A pattern whose dialect counts
/// non-ASCII characters as word characters records that in
/// [`Nfa::unicode_word`], and the search refuses non-ASCII input rather than
/// applying this to a byte that is half a character.
pub(crate) fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Which match a pass is looking for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Semantics {
    /// Stop at the first match in priority order, discarding every lower
    /// alternative. This is what the pattern as written means.
    LeftmostFirst,
    /// Keep every alternative alive and report the furthest match found.
    ///
    /// Used only by the reverse pass, whose job is to find how far back the
    /// match reaches. It must not truncate: the *earliest* start is the
    /// *longest* reverse match, and truncating would stop at the shortest.
    Longest,
}

/// The byte on the right of the position being considered.
#[derive(Clone, Copy)]
enum Next {
    /// A byte is there.
    Byte(u8),
    /// The input has run out.
    Eoi,
}

/// A determinized transition table.
///
/// Equality is table equality; see [`CompiledDfa`](crate::dfa::CompiledDfa).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Dfa {
    /// Which equivalence class each byte belongs to.
    ///
    /// Bytes that no transition and no look condition can tell apart share a
    /// class, so the table has a column per class rather than per byte. For a
    /// pattern over digits that is a handful of columns instead of 256.
    pub(crate) byte_classes: [u8; 256],
    /// How many classes there are.
    pub(crate) class_count: usize,
    /// `trans[state * class_count + class]`, with the match flag in the top bit.
    ///
    /// See [`MATCH_FLAG`]: a set flag means a match ends at the position
    /// *before* the byte being consumed.
    pub(crate) trans: Vec<u16>,
    /// Whether a match ends at the end of the input, per state.
    pub(crate) eoi_match: Vec<bool>,
    /// The state to begin in, per previous-byte context.
    pub(crate) starts: [u16; Prev::COUNT],
    /// Whether a forward walk may search for start literals alone while it
    /// stands in its single start state, as `forward_start_literals` finds
    /// them with no stops.
    pub(crate) literal_start: bool,
}

/// The state that has no NFA states left, from which nothing can match.
pub(crate) const DEAD: u16 = 0;

/// Marks a transition as passing through a position where a match ends.
pub(crate) const MATCH_FLAG: u16 = 1 << 15;

/// The most DFA states a pattern may produce before the tier gives up.
///
/// Determinization is worst-case exponential, and the whole reason this can be
/// done at build time is that exceeding the budget costs nothing but a fallback
/// to the matcher we would otherwise have used. The number is a code-size
/// judgement rather than a time one: at the widest alphabet this is eight
/// megabytes of packed table, and most patterns compress to a handful of byte
/// classes and land orders of magnitude below it.
///
/// It bounds the table, not the build. A state is an ordered *set* of NFA
/// states and costs one closure per byte class to expand, so two patterns that
/// both stop here can differ by orders of magnitude in what they spent getting
/// there. [`Budget`] is what bounds that.
const MAX_DFA_STATES: usize = 16_384;

/// Determinize `nfa`, or return `None` if it does not fit the budget.
///
/// `budget` is charged for the work done, and running out is a decline exactly
/// as exceeding [`MAX_DFA_STATES`] is: the caller falls back to the backtracking
/// matcher. It is passed in rather than created here so that the forward and
/// reverse passes of one compilation share a single ceiling.
pub(crate) fn determinize(
    nfa: &Nfa,
    semantics: Semantics,
    terminator: u8,
    budget: &mut Budget,
) -> Option<Dfa> {
    let byte_classes = compute_byte_classes(nfa, terminator);
    let class_count = usize::from(*byte_classes.iter().max().expect("256 entries")) + 1;
    // One representative byte per class. Every byte in a class behaves the same
    // way, which is the property `compute_byte_classes` establishes.
    let mut rep = vec![0u8; class_count];
    let mut seen = vec![false; class_count];
    for b in 0..=255u8 {
        let c = usize::from(byte_classes[usize::from(b)]);
        if !seen[c] {
            seen[c] = true;
            rep[c] = b;
        }
    }

    let mut first_class_ge = [0u16; 257];
    let mut next_class = 0usize;
    for (b, slot) in first_class_ge[..256].iter_mut().enumerate() {
        while next_class < class_count && usize::from(rep[next_class]) < b {
            next_class += 1;
        }
        *slot = u16::try_from(next_class).expect("bounded by 256 byte classes");
    }
    first_class_ge[256] = u16::try_from(class_count).expect("bounded by 256 byte classes");
    debug_assert!(rep.windows(2).all(|w| w[0] < w[1]));

    let next_is_byte_uniform = !nfa.states.iter().any(|state| {
        matches!(
            state,
            State::Look {
                look: Look::EndLine(_)
                    | Look::WordBoundary
                    | Look::UnicodeWordBoundary
                    | Look::PythonWordBoundary
                    | Look::DotNetWordBoundary
                    | Look::JavaWordBoundary
                    | Look::NotWordBoundary
                    | Look::NotUnicodeWordBoundary
                    | Look::NotDotNetWordBoundary
                    | Look::NotJavaWordBoundary
                    | Look::NotPythonWordBoundary
                    | Look::NotPythonAsciiWordBoundary
                    | Look::WordStart
                    | Look::UnicodeWordStart
                    | Look::WordEnd
                    | Look::UnicodeWordEnd,
                ..
            }
        )
    });

    let mut d = Determinizer {
        nfa,
        semantics,
        terminator,
        track_prev: nfa
            .states
            .iter()
            .any(|state| matches!(state, State::Look { .. })),
        contexts: context_classes(nfa, terminator),
        class_count,
        ids: array::from_fn(|_| FastHashMap::default()),
        sets: Vec::new(),
        trans: Vec::new(),
        eoi_match: Vec::new(),
        visited: vec![0; nfa.states.len()],
        epoch: 0,
        stack: Vec::new(),
        closed: Vec::new(),
        closure_steps: 0,
        budget,
    };

    // State 0 is dead, so that a transition into it is recognisable without a
    // lookup and a state id of zero always means "stop".
    d.sets.push((Rc::from([]), Prev::Start));
    d.trans.extend(iter::repeat_n(DEAD, class_count));
    d.eoi_match.push(false);

    let mut starts = [DEAD; Prev::COUNT];
    for p in Prev::all() {
        starts[p.index()] = d.intern(&[nfa.start], p)?;
    }

    // Reused across every transition of every state. The sets are the size of
    // the automaton, and a fresh allocation per transition is a term the tables
    // this tier exists for pay millions of times over.
    let mut set = Vec::new();
    let mut targets = Vec::new();
    let mut buckets: Vec<Vec<StateId>> = if next_is_byte_uniform {
        vec![Vec::new(); class_count]
    } else {
        Vec::new()
    };

    // Worklist over states whose row is not yet filled in.
    let mut next_unfilled = 1usize;
    while next_unfilled < d.sets.len() {
        let id = next_unfilled;
        next_unfilled += 1;
        set.clear();
        set.extend_from_slice(&d.sets[id].0);
        let prev = d.sets[id].1;

        let mut reusable_eoi_match = None;
        if next_is_byte_uniform {
            let matched = d.closure(&set, prev, Next::Byte(rep[0]));
            if !d.track_prev {
                reusable_eoi_match = Some(matched);
            }
            for &(lo, hi, next) in &d.closed {
                let c_lo = usize::from(first_class_ge[usize::from(lo)]);
                let c_hi = usize::from(first_class_ge[usize::from(hi) + 1]);
                for bucket in &mut buckets[c_lo..c_hi] {
                    bucket.push(next);
                }
            }
            let row_base = id * class_count;
            for (c, &b) in rep.iter().enumerate() {
                if c > 0 {
                    // Retain the established conservative work/refusal ceiling.
                    d.budget.charge(d.closure_steps);
                }
                let bucket = &mut buckets[c];
                let target = if bucket.is_empty() {
                    DEAD
                } else {
                    if bucket.len() > 1 {
                        d.epoch += 1;
                        let epoch = d.epoch;
                        let visited = &mut d.visited;
                        bucket.retain(|&next| {
                            if visited[next as usize] == epoch {
                                false
                            } else {
                                visited[next as usize] = epoch;
                                true
                            }
                        });
                    }
                    let target = d.intern(bucket, Prev::of(b, terminator))?;
                    bucket.clear();
                    target
                };
                d.trans[row_base + c] = if matched { target | MATCH_FLAG } else { target };
            }
        } else {
            let row_base = id * class_count;
            for (c, &b) in rep.iter().enumerate() {
                let matched = d.step(&set, prev, b, &mut targets);
                let target = d.intern(&targets, Prev::of(b, terminator))?;
                d.trans[row_base + c] = if matched { target | MATCH_FLAG } else { target };
            }
        }
        d.eoi_match[id] = if let Some(matched) = reusable_eoi_match {
            d.budget.charge(d.closure_steps);
            matched
        } else {
            d.closure(&set, prev, Next::Eoi)
        };

        if d.sets.len() > MAX_DFA_STATES || d.budget.exhausted() {
            return None;
        }
    }

    Some(minimize_dfa(Dfa {
        byte_classes,
        class_count,
        trans: d.trans,
        eoi_match: d.eoi_match,
        starts,
        literal_start: false,
    }))
}

/// Merge observationally equivalent DFA states via Hopcroft partition refinement.
///
/// Two states are equivalent when they agree on `eoi_match`, on `MATCH_FLAG`
/// for every byte class, and on the equivalence class of every transition
/// target. State 0 (`DEAD`) is pinned in its own singleton partition so that
/// live states (which quit on non-ASCII bytes under `quit_non_ascii`) are
/// never merged into `DEAD`.
fn minimize_dfa(dfa: Dfa) -> Dfa {
    let n = dfa.eoi_match.len();
    let c = dfa.class_count;
    if n <= 2 || n > 4096 || c == 0 {
        return dfa;
    }
    let words = c.div_ceil(64);
    let init_stride = 1 + words;
    let mut init_keys = vec![0u64; n * init_stride];
    for s in 0..n {
        let base = s * init_stride;
        init_keys[base] = if s == 0 {
            u64::MAX
        } else {
            u64::from(dfa.eoi_match[s])
        };
        let row = &dfa.trans[s * c..(s + 1) * c];
        for (k, &entry) in row.iter().enumerate() {
            if entry & MATCH_FLAG != 0 {
                init_keys[base + 1 + (k / 64)] |= 1u64 << (k % 64);
            }
        }
    }
    let mut part = vec![0u16; n];
    let mut num_blocks: usize;
    {
        let mut init_map: FastHashMap<&[u64], u16> = fast_map_with_capacity(n);
        let mut next_id = 0u16;
        for s in 0..n {
            let key = &init_keys[s * init_stride..(s + 1) * init_stride];
            let id = *init_map.entry(key).or_insert_with(|| {
                let assigned = next_id;
                next_id += 1;
                assigned
            });
            part[s] = id;
        }
        num_blocks = usize::from(next_id);
    };
    if num_blocks >= n {
        return dfa;
    }

    // Flat CSR inverse transition table: inv(target, k) = { src | trans[src, k] == target }.
    let nc = n * c;
    let mut inv_offsets = vec![0u32; nc + 1];
    for s in 0..n {
        let row = &dfa.trans[s * c..(s + 1) * c];
        for (k, &entry) in row.iter().enumerate() {
            let target = usize::from(entry & !MATCH_FLAG);
            inv_offsets[target * c + k + 1] += 1;
        }
    }
    for i in 1..=nc {
        inv_offsets[i] += inv_offsets[i - 1];
    }
    let mut inv_preds = vec![0u16; nc];
    let mut inv_cursor = inv_offsets[..nc].to_vec();
    for s in 0..n {
        let row = &dfa.trans[s * c..(s + 1) * c];
        for (k, &entry) in row.iter().enumerate() {
            let slot = usize::from(entry & !MATCH_FLAG) * c + k;
            let idx = inv_cursor[slot] as usize;
            inv_preds[idx] = s as u16;
            inv_cursor[slot] = (idx + 1) as u32;
        }
    }

    // Refinable partition: elems[block_first[b]..block_past[b]] holds block b.
    let mut block_first = vec![0u16; n];
    let mut block_past = vec![0u16; n];
    for &g in &part {
        block_past[usize::from(g)] += 1;
    }
    let mut sum = 0u16;
    for b in 0..num_blocks {
        let size = block_past[b];
        block_first[b] = sum;
        block_past[b] = sum;
        sum += size;
    }
    let mut elems = vec![0u16; n];
    let mut loc = vec![0u16; n];
    for (s, block) in part.iter().enumerate().take(n) {
        let b = usize::from(*block);
        let pos = usize::from(block_past[b]);
        elems[pos] = s as u16;
        loc[s] = pos as u16;
        block_past[b] = (pos + 1) as u16;
    }

    let mut largest_block = 0usize;
    let mut largest_size = block_past[0] - block_first[0];
    for b in 1..num_blocks {
        let size = block_past[b] - block_first[b];
        if size > largest_size {
            largest_size = size;
            largest_block = b;
        }
    }
    let mut worklist = Vec::with_capacity(n);
    for b in 0..num_blocks {
        if b != largest_block {
            worklist.push(b as u16);
        }
    }

    let mut split_count = vec![0u16; n];
    let mut touched = Vec::with_capacity(n);
    let mut splitter_buf = Vec::with_capacity(n);

    while let Some(splitter) = worklist.pop() {
        let sb = usize::from(splitter);
        splitter_buf.clear();
        splitter_buf
            .extend_from_slice(&elems[usize::from(block_first[sb])..usize::from(block_past[sb])]);
        for k in 0..c {
            for &t in &splitter_buf {
                let slot = usize::from(t) * c + k;
                let lo = inv_offsets[slot] as usize;
                let hi = inv_offsets[slot + 1] as usize;
                for &p in &inv_preds[lo..hi] {
                    let p_idx = usize::from(p);
                    let b = usize::from(part[p_idx]);
                    if block_past[b] - block_first[b] <= 1 {
                        continue;
                    }
                    let cnt = split_count[b];
                    if cnt == 0 {
                        touched.push(b as u16);
                    }
                    let cur = usize::from(loc[p_idx]);
                    let dst = usize::from(block_first[b] + cnt);
                    if cur != dst {
                        let other = elems[dst];
                        elems[dst] = p;
                        elems[cur] = other;
                        loc[p_idx] = dst as u16;
                        loc[usize::from(other)] = cur as u16;
                    }
                    split_count[b] = cnt + 1;
                }
            }
            for &b_u16 in &touched {
                let b = usize::from(b_u16);
                let cnt = split_count[b];
                split_count[b] = 0;
                let first = block_first[b];
                let past = block_past[b];
                let size = past - first;
                if cnt == 0 || cnt == size {
                    continue;
                }
                let new_b = num_blocks;
                num_blocks += 1;
                let mid = first + cnt;
                // Always move the smaller half into `new_b` and push `new_b`
                // to the worklist so every state is relabeled O(log n) times.
                if cnt <= size - cnt {
                    block_first[new_b] = first;
                    block_past[new_b] = mid;
                    block_first[b] = mid;
                } else {
                    block_first[new_b] = mid;
                    block_past[new_b] = past;
                    block_past[b] = mid;
                }
                let new_b_u16 = new_b as u16;
                for &s in &elems[usize::from(block_first[new_b])..usize::from(block_past[new_b])] {
                    part[usize::from(s)] = new_b_u16;
                }
                worklist.push(new_b_u16);
            }
            touched.clear();
            if num_blocks == n {
                return dfa;
            }
        }
    }

    if num_blocks >= n {
        return dfa;
    }
    let mut remap = vec![u16::MAX; num_blocks];
    let mut next_id = 0u16;
    let mut reps = Vec::with_capacity(num_blocks);
    for (s, block) in part.iter_mut().enumerate().take(n) {
        let b = usize::from(*block);
        if remap[b] == u16::MAX {
            remap[b] = next_id;
            next_id += 1;
            reps.push(s);
        }
        *block = remap[b];
    }
    let mut new_trans = Vec::with_capacity(num_blocks * c);
    let mut new_eoi = Vec::with_capacity(num_blocks);
    for &rep in &reps {
        new_eoi.push(dfa.eoi_match[rep]);
        let row = &dfa.trans[rep * c..(rep + 1) * c];
        for &entry in row {
            let flag = entry & MATCH_FLAG;
            let target = part[usize::from(entry & !MATCH_FLAG)];
            new_trans.push(flag | target);
        }
    }
    let new_starts = dfa.starts.map(|s| part[usize::from(s)]);
    Dfa {
        byte_classes: dfa.byte_classes,
        class_count: c,
        trans: new_trans,
        eoi_match: new_eoi,
        starts: new_starts,
        literal_start: dfa.literal_start,
    }
}

/// The context each [`Prev`] collapses to under the look assertions in `nfa`.
///
/// Contexts that no assertion tells apart share their states, so a pattern
/// that only asks whether it is at the start of the input gets one interior
/// start state rather than three.
fn context_classes(nfa: &Nfa, terminator: u8) -> [Prev; Prev::COUNT] {
    let (mut start, mut word, mut line) = (false, false, false);
    for state in &nfa.states {
        let State::Look { look, .. } = state else {
            continue;
        };
        match *look {
            Look::Start => start = true,
            Look::StartLine(t) => {
                start = true;
                line |= t == terminator;
            }
            Look::NotPythonWordBoundary | Look::NotPythonAsciiWordBoundary => {
                start = true;
                word = true;
            }
            Look::WordBoundary
            | Look::UnicodeWordBoundary
            | Look::PythonWordBoundary
            | Look::DotNetWordBoundary
            | Look::JavaWordBoundary
            | Look::NotWordBoundary
            | Look::NotUnicodeWordBoundary
            | Look::NotDotNetWordBoundary
            | Look::NotJavaWordBoundary
            | Look::WordStart
            | Look::UnicodeWordStart
            | Look::WordEnd
            | Look::UnicodeWordEnd => word = true,
            Look::End
            | Look::EndLine(_)
            | Look::StartLineCrlf
            | Look::EndLineCrlf
            | Look::StartLineAny { .. }
            | Look::EndLineAny { .. }
            | Look::EndZ
            | Look::EndZAny(_) => {}
        }
    }
    Prev::all().map(|prev| match prev {
        Prev::Start if start => Prev::Start,
        Prev::Word if word => Prev::Word,
        Prev::Terminator if line => Prev::Terminator,
        _ => Prev::Other,
    })
}

struct Determinizer<'a> {
    nfa: &'a Nfa,
    semantics: Semantics,
    terminator: u8,
    track_prev: bool,
    /// The context each [`Prev`] is interned under. See [`context_classes`].
    contexts: [Prev; Prev::COUNT],
    class_count: usize,
    ids: [FastHashMap<Rc<[StateId]>, u16>; Prev::COUNT],
    sets: Vec<(Rc<[StateId]>, Prev)>,
    trans: Vec<u16>,
    eoi_match: Vec<bool>,
    /// One slot per NFA state, holding the epoch it was last seen in.
    ///
    /// A fresh `vec![false; n]` per closure is quadratic in the automaton, and
    /// the automata that most need this tier are the large ones: a thousand-branch
    /// pattern would spend its whole build zeroing. Stamping an epoch instead
    /// makes marking visited O(1) and clearing free.
    visited: Vec<u32>,
    /// The stamp identifying the current closure walk.
    epoch: u32,
    /// The closure walk's stack, kept between walks so it is allocated once.
    stack: Vec<StateId>,
    /// Where a closure walk leaves the byte-consuming states it reached.
    closed: Vec<(u8, u8, StateId)>,
    closure_steps: u64,
    /// How much work this compilation has left. See [`Budget`].
    budget: &'a mut Budget,
}

impl Determinizer<'_> {
    /// The id for a state, creating it if this is the first time it is reached.
    fn intern(&mut self, set: &[StateId], prev: Prev) -> Option<u16> {
        if set.is_empty() {
            return Some(DEAD);
        }
        // The lookup hashes the whole set, and a first arrival also clones it,
        // so a state set costs its own length every time it is reached -- which
        // is the term the state cap cannot see.
        if !self.budget.charge(set.len() as u64) {
            return None;
        }
        // Left context no look assertion observes would only duplicate states
        // and hide otherwise exact self loops.
        let prev = self.contexts[prev.index()];
        if let Some(&id) = self.ids[prev.index()].get(set) {
            return Some(id);
        }
        if self.sets.len() > MAX_DFA_STATES {
            return None;
        }
        let id = u16::try_from(self.sets.len()).expect("bounded by MAX_DFA_STATES");
        let set: Rc<[StateId]> = Rc::from(set);
        self.ids[prev.index()].insert(Rc::clone(&set), id);
        self.sets.push((set, prev));
        self.trans.extend(iter::repeat_n(DEAD, self.class_count));
        self.eoi_match.push(false);
        Some(id)
    }

    /// Consume `b` from `set`, leaving the next set in `out` and reporting
    /// whether a match ended at the position before `b`.
    fn step(&mut self, set: &[StateId], prev: Prev, b: u8, out: &mut Vec<StateId>) -> bool {
        let matched = self.closure(set, prev, Next::Byte(b));
        self.targets(b, out);
        matched
    }

    fn targets(&mut self, b: u8, out: &mut Vec<StateId>) {
        // Taken out and put back so the walk's result can be read while the
        // membership stamps below are written.
        let closed = mem::take(&mut self.closed);
        out.clear();
        // A fresh epoch, so the same stamps that marked the closure now mark
        // membership of `out`. Testing that instead of scanning `out` keeps the
        // result identical -- first arrival still wins, and the order is still
        // priority order -- while removing the quadratic term that made a wide
        // state set cost its own square on every one of its transitions.
        self.epoch += 1;
        let epoch = self.epoch;
        for &(lo, hi, next) in &closed {
            if lo <= b && b <= hi && self.visited[next as usize] != epoch {
                self.visited[next as usize] = epoch;
                out.push(next);
            }
        }
        self.closed = closed;
    }

    /// The epsilon closure of `set`, in priority order, left in [`Self::closed`].
    ///
    /// Keeps only the states that consume a byte, and reports whether a match
    /// was reached. Under [`Semantics::LeftmostFirst`] the walk stops at the
    /// first match, which is what discards the lower-priority alternatives.
    fn closure(&mut self, set: &[StateId], prev: Prev, next: Next) -> bool {
        let mut matched = false;
        self.epoch += 1;
        let epoch = self.epoch;
        // Depth-first with the children pushed in reverse, so they pop in
        // priority order. That ordering is the point: everything still on the
        // stack when a match is popped is strictly lower priority than the
        // match, so clearing the stack is exactly "discard the alternatives a
        // backtracker would never have reached".
        let mut stack = mem::take(&mut self.stack);
        let mut out = mem::take(&mut self.closed);
        stack.clear();
        stack.extend(set.iter().rev().copied());
        out.clear();
        // Every state this walk touches is one unit of the cost the ceiling
        // exists to bound, and it is charged whether or not the state turns out
        // to have been visited already, because reaching it is the work.
        let mut steps = 0u64;
        while let Some(id) = stack.pop() {
            steps += 1;
            if self.visited[id as usize] == epoch {
                continue;
            }
            self.visited[id as usize] = epoch;
            match self.nfa.states[id as usize] {
                State::Byte { lo, hi, next } => out.push((lo, hi, next)),
                State::Split2(a, b) => {
                    stack.push(b);
                    stack.push(a);
                }
                State::Split { start, len } => {
                    stack.extend(self.nfa.split_targets(start, len).iter().rev().copied());
                }
                State::Look { look, next: n } => {
                    if self.look_holds(look, prev, next) {
                        stack.push(n);
                    }
                }
                // This tier is always built with `captures: false` (see
                // `crate::dfa::mod::compile_within`), so no `Save` state ever
                // reaches a real search here -- but the match is exhaustive
                // over every `State` variant regardless of who constructs
                // them, and a transparent epsilon pass-through is the correct
                // reading for a tier that has already erased captures rather
                // than one that never had them: it changes no set this tier
                // computes.
                State::Save(_, n) => stack.push(n),
                State::Match => {
                    matched = true;
                    if self.semantics == Semantics::LeftmostFirst {
                        stack.clear();
                    }
                }
            }
        }
        self.stack = stack;
        self.closed = out;
        self.closure_steps = steps;
        self.budget.charge(steps);
        matched
    }

    /// Does a zero-width condition hold between `prev` and `next`?
    fn look_holds(&self, look: Look, prev: Prev, next: Next) -> bool {
        let next_is_word = match next {
            Next::Byte(b) => is_word_byte(b),
            Next::Eoi => false,
        };
        let prev_is_word = prev == Prev::Word;
        match look {
            Look::Start => prev == Prev::Start,
            Look::End => matches!(next, Next::Eoi),
            Look::StartLine(t) => {
                prev == Prev::Start || (prev == Prev::Terminator && t == self.terminator)
            }
            Look::EndLine(t) => match next {
                Next::Eoi => true,
                Next::Byte(b) => b == t,
            },
            Look::WordBoundary
            | Look::UnicodeWordBoundary
            | Look::PythonWordBoundary
            | Look::DotNetWordBoundary
            | Look::JavaWordBoundary => prev_is_word != next_is_word,
            Look::NotWordBoundary
            | Look::NotUnicodeWordBoundary
            | Look::NotDotNetWordBoundary
            | Look::NotJavaWordBoundary => prev_is_word == next_is_word,
            Look::NotPythonWordBoundary | Look::NotPythonAsciiWordBoundary => {
                (prev != Prev::Start || !matches!(next, Next::Eoi)) && prev_is_word == next_is_word
            }
            Look::WordStart | Look::UnicodeWordStart => !prev_is_word && next_is_word,
            Look::WordEnd | Look::UnicodeWordEnd => prev_is_word && !next_is_word,
            Look::StartLineCrlf
            | Look::EndLineCrlf
            | Look::StartLineAny { .. }
            | Look::EndLineAny { .. }
            | Look::EndZ
            | Look::EndZAny(_) => false,
        }
    }
}

/// Partition the bytes into classes no transition and no condition can tell
/// apart.
///
/// Refining rather than hashing keeps this exact: two bytes end up together
/// only if every range agrees on them, and the extra refinements at the end
/// keep the look conditions class-uniform, so evaluating them on one
/// representative byte speaks for the whole class.
pub(super) fn compute_byte_classes(nfa: &Nfa, terminator: u8) -> [u8; 256] {
    let mut class = [0u16; 256];
    let mut single_bytes = [0u64; 4];
    let mut ranges: FastHashSet<(u8, u8)> = FastHashSet::default();
    let refine = |class: &mut [u16; 256], pred: fn(u8, u8, u8) -> bool, a: u8, c: u8| {
        let mut remap = [[u16::MAX; 2]; 256];
        let mut next = 0u16;
        let mut out = [0u16; 256];
        for b in 0..256usize {
            let byte = u8::try_from(b).expect("index below 256");
            let id = &mut remap[usize::from(class[b])][usize::from(pred(byte, a, c))];
            if *id == u16::MAX {
                *id = next;
                next += 1;
            }
            out[b] = *id;
        }
        *class = out;
    };

    for s in &nfa.states {
        if let State::Byte { lo, hi, .. } = *s {
            if lo == hi {
                single_bytes[usize::from(lo >> 6)] |= 1u64 << (lo & 63);
            } else if !(lo == 0 && hi == 255) {
                ranges.insert((lo, hi));
            }
        }
    }
    for (lo, hi) in ranges {
        refine(&mut class, |b, lo, hi| lo <= b && b <= hi, lo, hi);
    }
    // The conditions read bytes too, and must not straddle a class.
    refine(&mut class, |b, _, _| is_word_byte(b), 0, 0);
    // Terminator is a single-byte predicate, identical to a singleton range.
    single_bytes[usize::from(terminator >> 6)] |= 1u64 << (terminator & 63);

    // Every single-byte range (and the terminator) puts its byte in its own
    // singleton equivalence class without splitting any other pair of bytes.
    // Renumber by first byte encounter so the output is canonical.
    let mut remap = [u8::MAX; 256];
    let mut next = 0u8;
    let mut out = [0u8; 256];
    for b in 0..256usize {
        if (single_bytes[b >> 6] >> (b & 63)) & 1 != 0 {
            out[b] = next;
            next = next.wrapping_add(1);
        } else {
            let slot = &mut remap[usize::from(class[b])];
            if *slot == u8::MAX {
                *slot = next;
                next = next.wrapping_add(1);
            }
            out[b] = *slot;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alphabet_numbering_matches_complete_membership_signatures() {
        for ranges in [
            vec![(0, 255)],
            vec![
                (0, 0),
                (10, 13),
                (48, 57),
                (65, 90),
                (95, 95),
                (97, 122),
                (128, 255),
            ],
            vec![(0, 128), (32, 255), (60, 180), (95, 95)],
            (0..=255u8).map(|byte| (byte, byte)).collect(),
        ] {
            let nfa = Nfa {
                states: ranges
                    .iter()
                    .map(|&(lo, hi)| State::Byte { lo, hi, next: 0 })
                    .collect(),
                split_edges: vec![],
                zero_progress_exits: vec![],
                zero_progress_replays: vec![],
                start: 0,
                unicode_word: false,
                positional_look: false,
            };
            for terminator in [b'\n', b'_', 255] {
                let actual = compute_byte_classes(&nfa, terminator);
                let mut signatures = FastHashMap::default();
                for byte in 0..=255u8 {
                    let mut signature: Vec<_> = ranges
                        .iter()
                        .map(|&(lo, hi)| lo <= byte && byte <= hi)
                        .collect();
                    signature.extend([is_word_byte(byte), byte == terminator]);
                    let next = signatures.len() as u8;
                    let expected = *signatures.entry(signature).or_insert(next);
                    assert_eq!(actual[usize::from(byte)], expected);
                }
            }
        }
    }

    #[test]
    fn minimize_dfa_merges_equivalent_live_states_without_merging_dead() {
        // Class 0 = 'a', class 1 = everything else.
        // State 0 = DEAD, state 1 = start -> (a: state 2, other: state 4),
        // state 2 = accept-on-eoi -> (a: DEAD, other: DEAD),
        // state 3 = duplicate of state 2,
        // state 4 = non-accepting live state -> (a: DEAD, other: DEAD).
        let mut byte_classes = [1u8; 256];
        byte_classes[usize::from(b'a')] = 0;
        let dfa = Dfa {
            byte_classes,
            class_count: 2,
            trans: vec![
                0, 0, // state 0 (DEAD)
                2, 4, // state 1
                0, 0, // state 2
                0, 0, // state 3 (equivalent to state 2)
                0, 0, // state 4 (live non-accepting; must stay distinct from DEAD)
            ],
            eoi_match: vec![false, false, true, true, false],
            starts: [1, 3, 2, 1],
            literal_start: false,
        };
        let minimized = minimize_dfa(dfa);
        // States 2 and 3 merge into one accepting state, while state 4 stays distinct from DEAD.
        assert_eq!(minimized.eoi_match.len(), 4);
        assert_eq!(minimized.starts[1], minimized.starts[2]);
        let live_non_accept = minimized.trans[usize::from(minimized.starts[0]) * 2 + 1];
        assert_ne!(
            live_non_accept & !MATCH_FLAG,
            DEAD,
            "live states must not merge into DEAD so quit_non_ascii stays sound"
        );
    }
}
