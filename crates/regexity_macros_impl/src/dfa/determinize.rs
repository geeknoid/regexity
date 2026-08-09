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

use std::collections::HashMap;

use super::nfa::{Look, Nfa, State, StateId};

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
    fn of(b: u8, terminator: u8) -> Self {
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
#[derive(Clone, Debug)]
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
const MAX_DFA_STATES: usize = 16_384;

/// Determinize `nfa`, or return `None` if it does not fit the budget.
pub(crate) fn determinize(nfa: &Nfa, semantics: Semantics, terminator: u8) -> Option<Dfa> {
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

    let mut d = Determinizer {
        nfa,
        semantics,
        terminator,
        class_count,
        ids: HashMap::new(),
        sets: Vec::new(),
        trans: Vec::new(),
        eoi_match: Vec::new(),
        visited: vec![0; nfa.states.len()],
        epoch: 0,
    };

    // State 0 is dead, so that a transition into it is recognisable without a
    // lookup and a state id of zero always means "stop".
    d.ids.insert((Vec::new(), Prev::Start), DEAD);
    d.sets.push((Vec::new(), Prev::Start));
    d.trans.extend(std::iter::repeat_n(DEAD, class_count));
    d.eoi_match.push(false);

    let mut starts = [DEAD; Prev::COUNT];
    for p in Prev::all() {
        starts[p.index()] = d.intern(vec![nfa.start], p)?;
    }

    // Worklist over states whose row is not yet filled in.
    let mut next_unfilled = 1usize;
    while next_unfilled < d.sets.len() {
        let id = next_unfilled;
        next_unfilled += 1;
        let (set, prev) = d.sets[id].clone();

        for (c, &b) in rep.iter().enumerate() {
            let (targets, matched) = d.step(&set, prev, b);
            let target = d.intern(targets, Prev::of(b, terminator))?;
            let entry = if matched { target | MATCH_FLAG } else { target };
            d.trans[id * class_count + c] = entry;
        }
        let (_, eoi) = d.closure(&set, prev, Next::Eoi);
        d.eoi_match[id] = eoi;

        if d.sets.len() > MAX_DFA_STATES {
            return None;
        }
    }

    Some(Dfa {
        byte_classes,
        class_count,
        trans: d.trans,
        eoi_match: d.eoi_match,
        starts,
    })
}

struct Determinizer<'a> {
    nfa: &'a Nfa,
    semantics: Semantics,
    terminator: u8,
    class_count: usize,
    ids: HashMap<(Vec<StateId>, Prev), u16>,
    sets: Vec<(Vec<StateId>, Prev)>,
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
}

impl Determinizer<'_> {
    /// The id for a state, creating it if this is the first time it is reached.
    fn intern(&mut self, set: Vec<StateId>, prev: Prev) -> Option<u16> {
        if set.is_empty() {
            return Some(DEAD);
        }
        let key = (set, prev);
        if let Some(&id) = self.ids.get(&key) {
            return Some(id);
        }
        if self.sets.len() > MAX_DFA_STATES {
            return None;
        }
        let id = u16::try_from(self.sets.len()).expect("bounded by MAX_DFA_STATES");
        self.ids.insert(key.clone(), id);
        self.sets.push(key);
        self.trans
            .extend(std::iter::repeat_n(DEAD, self.class_count));
        self.eoi_match.push(false);
        Some(id)
    }

    /// Consume `b` from `set`, returning the next set and whether a match ended
    /// at the position before `b`.
    fn step(&mut self, set: &[StateId], prev: Prev, b: u8) -> (Vec<StateId>, bool) {
        let (closed, matched) = self.closure(set, prev, Next::Byte(b));
        let mut out = Vec::new();
        for id in closed {
            if let State::Byte { lo, hi, next } = self.nfa.states[id as usize]
                && lo <= b
                && b <= hi
                && !out.contains(&next)
            {
                out.push(next);
            }
        }
        (out, matched)
    }

    /// The epsilon closure of `set`, in priority order.
    ///
    /// Returns only the states that consume a byte, plus whether a match was
    /// reached. Under [`Semantics::LeftmostFirst`] the walk stops at the first
    /// match, which is what discards the lower-priority alternatives.
    fn closure(&mut self, set: &[StateId], prev: Prev, next: Next) -> (Vec<StateId>, bool) {
        let mut out = Vec::new();
        let mut matched = false;
        self.epoch += 1;
        let epoch = self.epoch;
        // Depth-first with the children pushed in reverse, so they pop in
        // priority order. That ordering is the point: everything still on the
        // stack when a match is popped is strictly lower priority than the
        // match, so clearing the stack is exactly "discard the alternatives a
        // backtracker would never have reached".
        let mut stack: Vec<StateId> = set.iter().rev().copied().collect();
        while let Some(id) = stack.pop() {
            if self.visited[id as usize] == epoch {
                continue;
            }
            self.visited[id as usize] = epoch;
            match &self.nfa.states[id as usize] {
                State::Byte { .. } => out.push(id),
                State::Split(targets) => stack.extend(targets.iter().rev()),
                State::Look { look, next: n } => {
                    if self.look_holds(*look, prev, next) {
                        stack.push(*n);
                    }
                }
                State::Match => {
                    matched = true;
                    if self.semantics == Semantics::LeftmostFirst {
                        stack.clear();
                    }
                }
            }
        }
        (out, matched)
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
            Look::WordBoundary => prev_is_word != next_is_word,
            Look::NotWordBoundary => prev_is_word == next_is_word,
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
fn compute_byte_classes(nfa: &Nfa, terminator: u8) -> [u8; 256] {
    let mut class = [0u16; 256];
    let refine = |pred: &dyn Fn(u8) -> bool, class: &mut [u16; 256]| {
        let mut remap: HashMap<(u16, bool), u16> = HashMap::new();
        let mut next = 0u16;
        let mut out = [0u16; 256];
        for b in 0..256usize {
            let key = (class[b], pred(u8::try_from(b).expect("index below 256")));
            let id = *remap.entry(key).or_insert_with(|| {
                let id = next;
                next += 1;
                id
            });
            out[b] = id;
        }
        *class = out;
    };

    for s in &nfa.states {
        if let State::Byte { lo, hi, .. } = *s {
            refine(&|b| lo <= b && b <= hi, &mut class);
        }
    }
    // The conditions read bytes too, and must not straddle a class.
    refine(&is_word_byte, &mut class);
    refine(&|b| b == terminator, &mut class);

    // Renumber densely into a byte, which the 256-entry ceiling guarantees fits.
    let mut remap: HashMap<u16, u8> = HashMap::new();
    let mut next = 0u8;
    let mut out = [0u8; 256];
    for b in 0..256usize {
        let id = *remap.entry(class[b]).or_insert_with(|| {
            let id = next;
            next = next.saturating_add(1);
            id
        });
        out[b] = id;
    }
    out
}
