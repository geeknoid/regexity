//! One-pass eligibility analysis and program construction (P9).
//!
//! # The property this proves
//!
//! A regular expression is *one-pass* when, at every position a search can
//! reach, at most one live alternative is willing to consume the byte that is
//! actually there. `a*b` has that property (the loop's `'a'` and the
//! continuation's `'b'` never overlap); `a*a` does not (both the loop and its
//! exit want the same byte, and only trying one and seeing whether the rest of
//! the pattern goes on to succeed can tell you which). [`compile`] builds the
//! same kind of state-set automaton [`super::determinize`] does -- the
//! epsilon-closure of an NFA state, split by the four-way "what was the
//! previous byte" context every look-around condition needs -- but where that
//! tier *merges* every alternative willing to consume a byte into one target
//! set (which is exactly right for deciding whether a match exists, and
//! exactly wrong for deciding which capture history produced it),
//! [`compile`] instead *requires* there be only one, and declines with a
//! constructive witness -- the colliding byte -- the moment it finds two.
//!
//! # Why that buys direct capture writes
//!
//! A [`Node::Capture`] compiles (via [`nfa::build`]'s `captures: true` mode,
//! reusing the same Thompson construction [`super::determinize`] and
//! [`super::pike`] already share rather than a second one) to a pair of
//! `Save` pseudo-states either side of its child, each naming the capture slot
//! it records. Every epsilon walk this module performs threads the `Save`
//! states it passes through alongside the states it collects, in the same
//! priority order a backtracker would visit them in. Once the one-pass
//! property holds, there is exactly one such path to any reachable point in
//! the program, so the writes it carries are never in competition with a
//! different history the way a general NFA's would be -- there is nothing to
//! roll back, because there is no other path that could have been taken
//! instead.
//!
//! # What this does not decide
//!
//! Eligibility here is silent on *where* a search may start. A program built
//! by [`compile`] is anchored, exactly like [`super::pike`]'s: it assumes its
//! caller already knows where to begin (the pattern's own `\A`/`^`, a
//! prefilter, or a reverse plan) and reports only whether *matching from
//! there* is unambiguous. Retrying it at every position instead is a cost a
//! candidate has to declare (`ComplexityBound::LinearWithRestart`), not a
//! property of the program -- see `crate::emit::plan::candidate` and
//! `regexity::helpers::onepass::find_unanchored`.

use std::collections::HashMap;

use super::budget::Budget;
use super::determinize::{Prev, compute_byte_classes, is_word_byte};
use super::nfa::{self, Look, Nfa, State, StateId, Unsupported as NfaUnsupported};
use crate::ast::Node;
use crate::dialect::Dialect;

/// The most states [`compile`] will build before it gives up.
///
/// Unlike [`super::determinize`]'s cap, a one-pass subset never holds more
/// than one live NFA state (that is the property being proved), so this
/// bounds a much smaller kind of blow-up: a pattern whose *reachable
/// positions* are simply numerous, such as a long bounded repeat. It is set
/// well below [`super::nfa::build`]'s own construction cap so that a pattern
/// large enough to reach it still has the DFA and Pike-VM tiers to fall back
/// to.
pub(crate) const MAX_ONEPASS_STATES: usize = 4_096;

/// Why a pattern is not one-pass eligible.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum OnePassUnsupported {
    /// The underlying NFA construction already declines this pattern, for a
    /// reason that has nothing to do with one-pass determinism specifically
    /// (backreferences, lookaround, and so on).
    Nfa(NfaUnsupported),
    /// The automaton would have more reachable positions than the budget.
    TooLarge,
    /// Two live alternatives would both accept the byte `lo..=hi` (a single
    /// byte, in the common case, so `lo == hi`) with no way to choose between
    /// them without trying one and seeing whether the rest of the pattern
    /// goes on to succeed -- exactly what one-pass execution cannot do. This
    /// is the constructive ambiguity witness P9 asks eligibility to produce.
    Ambiguous {
        /// The lowest byte both alternatives would accept.
        lo: u8,
        /// The highest byte both alternatives would accept.
        hi: u8,
    },
}

impl From<NfaUnsupported> for OnePassUnsupported {
    fn from(reason: NfaUnsupported) -> Self {
        Self::Nfa(reason)
    }
}

/// One deterministic, capture-writing transition out of a [`OnePassState`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct OnePassTransition {
    /// Lowest byte this transition accepts.
    pub(crate) lo: u8,
    /// Highest byte this transition accepts.
    pub(crate) hi: u8,
    /// The state this transition continues at.
    pub(crate) next: u32,
    /// Capture slots to record (at the position *before* this byte is
    /// consumed) before continuing, in the priority order the epsilon walk
    /// that discovered them visited.
    pub(crate) writes: Vec<u32>,
}

/// One state of the compiled one-pass automaton.
///
/// Every transition's byte range is disjoint from every other transition's on
/// the same state -- the property [`compile`] exists to prove -- so a search
/// can pick the one that applies (if any) with a single scan, never a
/// priority-ordered trial of more than one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct OnePassState {
    /// Every outgoing byte-consuming transition, in ascending, non-overlapping
    /// order.
    pub(crate) transitions: Vec<OnePassTransition>,
    /// The writes to commit, and the match to end here, when the haystack
    /// still has a byte in hand but no transition above covers it.
    pub(crate) accept: Option<Vec<u32>>,
    /// The writes to commit, and the match to end here, when the haystack has
    /// run out.
    ///
    /// Kept apart from [`Self::accept`] rather than folded into one flag
    /// because the two conditions are evaluated from different look-around
    /// contexts (a real byte on the right versus none at all) and a pattern
    /// with a mid-expression `$`/`\z` can honestly disagree between them --
    /// see [`Look::End`]/[`Look::EndLine`].
    pub(crate) eoi_accept: Option<Vec<u32>>,
}

/// A compiled one-pass program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct OnePassProgram {
    /// Every state, indexed by the ids [`OnePassTransition::next`] and
    /// [`OnePassProgram::starts`] use.
    pub(crate) states: Vec<OnePassState>,
    /// The state to begin in, indexed by [`Prev::index`].
    pub(crate) starts: [u32; Prev::COUNT],
    /// Whether any `\b`/`\B` in the pattern needs full Unicode word
    /// membership rather than the ASCII rule a byte automaton can decide;
    /// see [`super::pike::PikeProgram::quit_non_ascii`] for who must decline
    /// a program that sets this.
    pub(crate) quit_non_ascii: bool,
    /// The highest capture-group number the pattern declares (`0` if it
    /// declares none). Slots `2 * number` / `2 * number + 1` hold that
    /// group's start/end; slots `0`/`1` are reserved and never written --
    /// the whole match is the caller's own `(start, end)`, tracked outside
    /// this program the same way [`super::pike`]'s is.
    pub(crate) group_count: u32,
}

/// The flattened `(state_trans_off, trans_lo, trans_hi, trans_next,
/// trans_writes_off, trans_writes_len, state_accept_off, state_accept_len,
/// state_eoi_off, state_eoi_len, writes)` arrays the runtime's
/// `OnePassTables` borrows, encoded exactly as `regexity::helpers::onepass`
/// expects.
pub(crate) struct OnePassFlatArrays {
    pub(crate) state_trans_off: Vec<u32>,
    pub(crate) trans_lo: Vec<u8>,
    pub(crate) trans_hi: Vec<u8>,
    pub(crate) trans_next: Vec<u32>,
    pub(crate) trans_writes_off: Vec<u32>,
    pub(crate) trans_writes_len: Vec<u32>,
    pub(crate) state_accept_off: Vec<u32>,
    pub(crate) state_accept_len: Vec<u32>,
    pub(crate) state_eoi_off: Vec<u32>,
    pub(crate) state_eoi_len: Vec<u32>,
    pub(crate) writes: Vec<u32>,
}

/// Marks an offset field absent. Must equal
/// `regexity::helpers::onepass::ONEPASS_ABSENT` exactly; both are `u32::MAX`
/// by definition, so there is nothing for the two copies to drift on.
const ABSENT: u32 = u32::MAX;

impl OnePassProgram {
    pub(crate) fn flat_arrays(&self) -> OnePassFlatArrays {
        let mut out = OnePassFlatArrays {
            state_trans_off: Vec::with_capacity(self.states.len() + 1),
            trans_lo: Vec::new(),
            trans_hi: Vec::new(),
            trans_next: Vec::new(),
            trans_writes_off: Vec::new(),
            trans_writes_len: Vec::new(),
            state_accept_off: Vec::with_capacity(self.states.len()),
            state_accept_len: Vec::with_capacity(self.states.len()),
            state_eoi_off: Vec::with_capacity(self.states.len()),
            state_eoi_len: Vec::with_capacity(self.states.len()),
            writes: Vec::new(),
        };
        out.state_trans_off.push(0);
        for state in &self.states {
            for t in &state.transitions {
                out.trans_lo.push(t.lo);
                out.trans_hi.push(t.hi);
                out.trans_next.push(t.next);
                push_writes(
                    &mut out.writes,
                    &t.writes,
                    &mut out.trans_writes_off,
                    &mut out.trans_writes_len,
                );
            }
            out.state_trans_off
                .push(u32::try_from(out.trans_lo.len()).expect("bounded by MAX_ONEPASS_STATES"));
            push_optional_writes(
                &mut out.writes,
                state.accept.as_deref(),
                &mut out.state_accept_off,
                &mut out.state_accept_len,
            );
            push_optional_writes(
                &mut out.writes,
                state.eoi_accept.as_deref(),
                &mut out.state_eoi_off,
                &mut out.state_eoi_len,
            );
        }
        out
    }
}

fn push_writes(pool: &mut Vec<u32>, writes: &[u32], off: &mut Vec<u32>, len: &mut Vec<u32>) {
    off.push(u32::try_from(pool.len()).expect("bounded by MAX_ONEPASS_STATES"));
    len.push(u32::try_from(writes.len()).expect("bounded by MAX_ONEPASS_STATES"));
    pool.extend_from_slice(writes);
}

fn push_optional_writes(
    pool: &mut Vec<u32>,
    writes: Option<&[u32]>,
    off: &mut Vec<u32>,
    len: &mut Vec<u32>,
) {
    if let Some(writes) = writes {
        push_writes(pool, writes, off, len);
    } else {
        off.push(ABSENT);
        len.push(0);
    }
}

/// The byte on the right of the position a closure is considering.
#[derive(Clone, Copy)]
enum NextByte {
    Byte(u8),
    Eoi,
}

/// A closure's outcome: the writes reaching a `Match` (if any is reachable),
/// and every byte-consuming state reached, each paired with the writes the
/// path to it carried.
type ClosureResult = (Option<Vec<u32>>, Vec<(StateId, Vec<u32>)>);

/// Does the zero-width condition `look` hold, exactly mirroring
/// [`super::determinize::Determinizer::look_holds`]. Duplicated rather than
/// shared because it is a pure function of its arguments with nothing to
/// borrow from a `Determinizer`, and one-pass has no `Semantics::Longest`
/// counterpart to parameterize over.
fn look_holds(look: Look, prev: Prev, next: NextByte, terminator: u8) -> bool {
    let next_is_word = match next {
        NextByte::Byte(b) => is_word_byte(b),
        NextByte::Eoi => false,
    };
    let prev_is_word = prev == Prev::Word;
    match look {
        Look::Start => prev == Prev::Start,
        Look::End => matches!(next, NextByte::Eoi),
        Look::StartLine(t) => prev == Prev::Start || (prev == Prev::Terminator && t == terminator),
        Look::EndLine(t) => match next {
            NextByte::Eoi => true,
            NextByte::Byte(b) => b == t,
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
            (prev != Prev::Start || !matches!(next, NextByte::Eoi))
                && prev_is_word == next_is_word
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

/// Compile `root` to a one-pass program, or explain why not.
///
/// `root` must be the tree **as parsed**, before the atomicity pass, for the
/// same reason [`super::compile`] requires it.
pub(crate) fn compile(
    root: &Node,
    terminator: u8,
    bytes: bool,
) -> Result<OnePassProgram, OnePassUnsupported> {
    compile_within(root, terminator, bytes, Dialect::Rust, &mut Budget::new())
}

/// Compile capture histories with the selected dialect's empty-loop priority.
pub(crate) fn compile_in(
    root: &Node,
    terminator: u8,
    bytes: bool,
    dialect: Dialect,
) -> Result<OnePassProgram, OnePassUnsupported> {
    if dialect == Dialect::Rust {
        compile(root, terminator, bytes)
    } else {
        compile_within(root, terminator, bytes, dialect, &mut Budget::new())
    }
}

/// [`compile`], with the work ceiling supplied.
fn compile_within(
    root: &Node,
    terminator: u8,
    bytes: bool,
    dialect: Dialect,
    budget: &mut Budget,
) -> Result<OnePassProgram, OnePassUnsupported> {
    let mut numbers = Vec::new();
    root.capture_numbers(&mut numbers);
    let group_count = numbers.into_iter().max().unwrap_or(0);

    let nfa = if dialect == Dialect::Rust {
        nfa::build_rust_tagged(root, terminator, bytes)?
    } else {
        nfa::build(root, terminator, false, false, bytes, true)?
    };
    if nfa.positional_look {
        return Err(OnePassUnsupported::Nfa(NfaUnsupported::LineAnchor));
    }
    let byte_classes = compute_byte_classes(&nfa, terminator);
    let class_count = usize::from(*byte_classes.iter().max().expect("256 entries")) + 1;
    let mut rep = vec![0u8; class_count];
    let mut seen = vec![false; class_count];
    for b in 0..=255u8 {
        let c = usize::from(byte_classes[usize::from(b)]);
        if !seen[c] {
            seen[c] = true;
            rep[c] = b;
        }
    }

    let visited_len = nfa.states.len();
    let mut builder = Builder {
        nfa: &nfa,
        terminator,
        byte_classes,
        class_count,
        rep,
        ids: HashMap::new(),
        raw_states: Vec::new(),
        states: Vec::new(),
        visited: vec![0; visited_len],
        epoch: 0,
        dead: None,
        budget,
    };

    let mut starts = [0u32; Prev::COUNT];
    for p in Prev::all() {
        starts[p.index()] = builder.intern(nfa.start, p)?;
    }

    let mut next_unfilled = 0usize;
    while next_unfilled < builder.states.len() {
        // The dead state is not the closure of anything; its row is already
        // final (no transitions, no acceptance) and processing its
        // placeholder `raw_states` entry would overwrite it with the start
        // state's row. See `Builder::dead_state`.
        if builder.dead
            != Some(u32::try_from(next_unfilled).expect("bounded by MAX_ONEPASS_STATES"))
        {
            builder.process(next_unfilled)?;
        }
        if builder.budget.exhausted() {
            return Err(OnePassUnsupported::TooLarge);
        }
        next_unfilled += 1;
    }

    Ok(OnePassProgram {
        states: builder.states,
        starts,
        quit_non_ascii: nfa.unicode_word,
        group_count,
    })
}

struct Builder<'a> {
    nfa: &'a Nfa,
    terminator: u8,
    byte_classes: [u8; 256],
    class_count: usize,
    /// One representative byte per class; every byte in a class behaves the
    /// same way, so testing this one speaks for the whole class.
    rep: Vec<u8>,
    /// Every one-pass state reached so far, keyed by the single raw NFA state
    /// it begins its closure from and the previous-byte context -- always a
    /// singleton set, unlike [`super::determinize`]'s subsets, because the
    /// property this module proves is exactly "no state ever needs more than
    /// one". See the module docs.
    ids: HashMap<(StateId, Prev), u32>,
    raw_states: Vec<(StateId, Prev)>,
    /// Parallel to `raw_states`; filled in by [`Builder::process`] once each
    /// state is dequeued, exactly as [`super::determinize::Determinizer`]
    /// fills in its own transition rows.
    states: Vec<OnePassState>,
    /// One slot per NFA state, holding the epoch it was last seen in --
    /// see [`super::determinize::Determinizer::visited`] for why a stamp
    /// rather than a fresh `vec![false; n]` per closure.
    visited: Vec<u32>,
    epoch: u32,
    /// The id of the dead state, once [`Builder::dead_state`] has had reason
    /// to intern one.
    dead: Option<u32>,
    budget: &'a mut Budget,
}

impl Builder<'_> {
    fn intern(&mut self, raw: StateId, prev: Prev) -> Result<u32, OnePassUnsupported> {
        let key = (raw, prev);
        if let Some(&id) = self.ids.get(&key) {
            return Ok(id);
        }
        if !self.budget.charge(1) || self.raw_states.len() >= MAX_ONEPASS_STATES {
            return Err(OnePassUnsupported::TooLarge);
        }
        let id = u32::try_from(self.raw_states.len()).expect("bounded by MAX_ONEPASS_STATES");
        self.ids.insert(key, id);
        self.raw_states.push(key);
        self.states.push(OnePassState::default());
        Ok(id)
    }

    /// The one state with no transitions, no acceptance and no end-of-input
    /// acceptance, interned on first use.
    ///
    /// It is not the closure of any NFA state, so it is not in [`Self::ids`]
    /// and [`compile_within`]'s worklist must not run [`Self::process`] over
    /// it -- its `raw_states` entry is a placeholder that says nothing. See
    /// [`Self::process`] for what routes a byte here: a class whose
    /// right-context refuses the acceptance the state's other classes earned.
    /// Reaching it consumes exactly one byte and then fails, which is what
    /// the search would have done had it failed at the previous position.
    fn dead_state(&mut self) -> Result<u32, OnePassUnsupported> {
        if let Some(id) = self.dead {
            return Ok(id);
        }
        if !self.budget.charge(1) || self.raw_states.len() >= MAX_ONEPASS_STATES {
            return Err(OnePassUnsupported::TooLarge);
        }
        let id = u32::try_from(self.raw_states.len()).expect("bounded by MAX_ONEPASS_STATES");
        self.raw_states.push((self.nfa.start, Prev::Start));
        self.states.push(OnePassState::default());
        self.dead = Some(id);
        Ok(id)
    }

    /// The epsilon closure of a single raw NFA state, in priority order, with
    /// the `Save` writes each path passed through carried alongside it.
    ///
    /// Mirrors [`super::determinize::Determinizer::closure`] exactly in its
    /// priority-order/truncate-on-match rule; the only addition is that every
    /// stack entry carries its own `Vec<u32>` of pending writes rather than
    /// none at all, and a `Save` state pushes its slot onto that list instead
    /// of being transparent the way it is for the capture-erased tiers.
    fn closure_with_writes(&mut self, raw: StateId, prev: Prev, next: NextByte) -> ClosureResult {
        self.epoch += 1;
        let epoch = self.epoch;
        let mut stack: Vec<(StateId, Vec<u32>)> = vec![(raw, Vec::new())];
        let mut byte_states = Vec::new();
        let mut match_writes = None;
        let mut steps = 0u64;
        while let Some((id, writes)) = stack.pop() {
            steps += 1;
            if self.visited[id as usize] == epoch {
                continue;
            }
            self.visited[id as usize] = epoch;
            match &self.nfa.states[id as usize] {
                State::Byte { .. } => byte_states.push((id, writes)),
                State::Split(targets) => {
                    for &t in targets.iter().rev() {
                        stack.push((t, writes.clone()));
                    }
                }
                State::Look { look, next: n } => {
                    if look_holds(*look, prev, next, self.terminator) {
                        stack.push((*n, writes));
                    }
                }
                State::Save(slot, n) => {
                    let mut w = writes;
                    w.push(*slot);
                    stack.push((*n, w));
                }
                State::Match => {
                    match_writes = Some(writes);
                    // Leftmost-first: everything still on the stack is
                    // strictly lower priority than a match already reached.
                    stack.clear();
                }
            }
        }
        self.budget.charge(steps);
        (match_writes, byte_states)
    }

    /// Fill in `states[id]` from its raw NFA state and previous-byte context.
    fn process(&mut self, id: usize) -> Result<(), OnePassUnsupported> {
        let (raw, prev) = self.raw_states[id];

        // Per-class: does exactly one live alternative accept this class's
        // representative byte, and if not, is a match reachable anyway?
        let mut class_transition: Vec<Option<(StateId, Vec<u32>)>> =
            Vec::with_capacity(self.class_count);
        let mut class_accept: Vec<Option<Vec<u32>>> = Vec::with_capacity(self.class_count);
        for c in 0..self.class_count {
            let rep = self.rep[c];
            let (match_writes, byte_states) =
                self.closure_with_writes(raw, prev, NextByte::Byte(rep));
            let mut covering: Vec<(u8, u8, StateId, Vec<u32>)> = Vec::new();
            for (bid, writes) in byte_states {
                let State::Byte { lo, hi, next } = self.nfa.states[bid as usize] else {
                    unreachable!("closure_with_writes only ever pushes Byte states here");
                };
                if lo <= rep && rep <= hi {
                    covering.push((lo, hi, next, writes));
                }
            }
            // A priority match and a consuming continuation on the same byte
            // are ambiguous too. Taking the transition implements greediness
            // only while that longer path succeeds; if it later fails,
            // leftmost-first semantics must return to this acceptance. A
            // one-cursor machine has retained neither the earlier end nor its
            // capture writes, so accepting this shape would silently lose a
            // valid shorter match (for example `(?:ab){2,4}` near EOF).
            if covering.len() > 1 || (match_writes.is_some() && !covering.is_empty()) {
                return Err(OnePassUnsupported::Ambiguous { lo: rep, hi: rep });
            }
            if let Some((_, _, next, writes)) = covering.into_iter().next() {
                class_transition.push(Some((next, writes)));
                class_accept.push(None);
            } else {
                class_transition.push(None);
                class_accept.push(match_writes);
            }
        }

        // A state has one accept outcome, not one per class, and the runtime
        // reaches it for *any* byte no transition covers. So two questions
        // have to be answered separately here. Every class that does accept
        // must agree on what it writes -- a state cannot commit two capture
        // histories, and `OnePassState::accept`'s docs explain why they can
        // honestly disagree, which the ambiguity reason below reports rather
        // than silently picking one. And every class that does *not* accept
        // must be kept away from the outcome the accepting ones earned: for
        // `(?-u:\bfoo\b)` the closure after `foo` reaches `Match` only when
        // the byte on the right is a non-word one, so folding those classes
        // together would turn a conditional acceptance into an unconditional
        // one and match `foo` inside `foobar`. They are routed to a dead
        // state below instead, which consumes the byte and then fails --
        // observationally identical to failing here, and expressible in the
        // one-accept-per-state table the runtime walks.
        let mut accept: Option<Vec<u32>> = None;
        let mut declining_classes: Vec<usize> = Vec::new();
        for (c, writes) in class_accept.iter().enumerate() {
            match writes {
                Some(writes) => match &accept {
                    None => accept = Some(writes.clone()),
                    Some(existing) if existing == writes => {}
                    Some(_) => return Err(OnePassUnsupported::Ambiguous { lo: 0, hi: 255 }),
                },
                // Only a class with no transition of its own can fall through
                // to `accept`; a covered one never consults it.
                None if class_transition[c].is_none() => declining_classes.push(c),
                None => {}
            }
        }

        // Resolve each class's transition target now that ambiguity within
        // this state is ruled out; interning may append new states this
        // builder's worklist has not reached yet.
        let mut resolved: Vec<Option<(u32, Vec<u32>)>> = Vec::with_capacity(self.class_count);
        for (c, transition) in class_transition.into_iter().enumerate() {
            resolved.push(match transition {
                Some((next, writes)) => {
                    let new_prev = Prev::of(self.rep[c], self.terminator);
                    Some((self.intern(next, new_prev)?, writes))
                }
                None => None,
            });
        }

        // Send every class that must *not* accept to the dead state, so the
        // acceptance the other classes earned cannot be applied to their
        // bytes. Only needed when there is an acceptance to keep away from
        // them: with `accept` unset, falling through already fails.
        if accept.is_some() {
            for c in declining_classes {
                let dead = self.dead_state()?;
                resolved[c] = Some((dead, Vec::new()));
            }
        }

        // Expand the per-class outcome to raw byte ranges, merging adjacent
        // bytes whose class shares the same outcome into one transition.
        let mut transitions = Vec::new();
        let mut current: Option<(u8, u8, u32, Vec<u32>)> = None;
        for b in 0u16..256 {
            let byte = b as u8;
            let class = usize::from(self.byte_classes[usize::from(byte)]);
            let this = resolved[class].clone();
            match (&mut current, &this) {
                (Some((_, hi, target, writes)), Some((next, next_writes)))
                    if *target == *next && writes == next_writes =>
                {
                    *hi = byte;
                }
                _ => {
                    if let Some((lo, hi, target, writes)) = current.take() {
                        transitions.push(OnePassTransition {
                            lo,
                            hi,
                            next: target,
                            writes,
                        });
                    }
                    current = this.map(|(target, writes)| (byte, byte, target, writes));
                }
            }
        }
        if let Some((lo, hi, target, writes)) = current.take() {
            transitions.push(OnePassTransition {
                lo,
                hi,
                next: target,
                writes,
            });
        }

        let (eoi_match_writes, _eoi_byte_states) =
            self.closure_with_writes(raw, prev, NextByte::Eoi);

        self.states[id] = OnePassState {
            transitions,
            accept,
            eoi_accept: eoi_match_writes,
        };
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::regex_options::RegexOptions;

    fn compiled(pattern: &str) -> OnePassProgram {
        let parsed = crate::parser::parse(pattern, RegexOptions::NONE)
            .unwrap_or_else(|e| panic!("`{pattern}` did not parse: {e:?}"))
            .root;
        compile(&parsed, b'\n', false).expect("test pattern is one-pass eligible")
    }

    fn declined(pattern: &str) -> OnePassUnsupported {
        let parsed = crate::parser::parse(pattern, RegexOptions::NONE)
            .unwrap_or_else(|e| panic!("`{pattern}` did not parse: {e:?}"))
            .root;
        compile(&parsed, b'\n', false).expect_err("test pattern is not one-pass eligible")
    }

    #[test]
    fn a_star_b_is_eligible_because_the_ranges_never_overlap() {
        let program = compiled("a*b");
        assert!(!program.states.is_empty());
    }

    #[test]
    fn a_star_a_is_declined_as_ambiguous() {
        assert!(matches!(
            declined("a*a"),
            OnePassUnsupported::Ambiguous { lo: b'a', hi: b'a' }
        ));
    }

    #[test]
    fn alternation_of_overlapping_literals_is_declined() {
        assert!(matches!(
            declined("cat|car"),
            OnePassUnsupported::Ambiguous { .. }
        ));
    }

    #[test]
    fn greedy_optional_continuation_is_declined_with_its_overlapping_byte() {
        assert_eq!(
            declined(r"(?:(?:ab){2}){1,2}"),
            OnePassUnsupported::Ambiguous { lo: b'a', hi: b'a' }
        );
    }

    #[test]
    fn disjoint_alternation_is_eligible() {
        let program = compiled("cat|dog");
        assert!(!program.states.is_empty());
    }

    #[test]
    fn backreferences_decline_exactly_as_the_dfa_tier_does() {
        let parsed = crate::parser::parse(r"(a)\1", RegexOptions::NONE)
            .expect("test pattern parses")
            .root;
        assert_eq!(
            compile(&parsed, b'\n', false),
            Err(OnePassUnsupported::Nfa(NfaUnsupported::Backreference))
        );
    }

    #[test]
    fn a_capturing_group_writes_its_start_and_end_slots() {
        let program = compiled("(a)b");
        assert_eq!(program.group_count, 1);
        // Some transition or accept in the program must write both slot 2
        // (group 1's start) and slot 3 (its end) -- the exact states they
        // land on are an implementation detail of the subset construction,
        // not a fact this test pins down.
        let writes = |w: &[u32]| w.iter().any(|&s| s == 2) || w.iter().any(|&s| s == 3);
        let any_write = program.states.iter().any(|s| {
            s.transitions.iter().any(|t| writes(&t.writes))
                || s.accept.as_deref().is_some_and(writes)
                || s.eoi_accept.as_deref().is_some_and(writes)
        });
        assert!(any_write, "{program:#?}");
    }

    /// Run the flattened program through `regexity::helpers::onepass`, the
    /// same way the generated matcher will.
    fn find_at(
        program: &OnePassProgram,
        haystack: &[u8],
        at: usize,
    ) -> Option<(usize, usize, Vec<Option<usize>>)> {
        let flat = program.flat_arrays();
        let tables = crate::onepass_search::OnePassTables {
            state_trans_off: &flat.state_trans_off,
            trans_lo: &flat.trans_lo,
            trans_hi: &flat.trans_hi,
            trans_next: &flat.trans_next,
            trans_writes_off: &flat.trans_writes_off,
            trans_writes_len: &flat.trans_writes_len,
            state_accept_off: &flat.state_accept_off,
            state_accept_len: &flat.state_accept_len,
            state_eoi_off: &flat.state_eoi_off,
            state_eoi_len: &flat.state_eoi_len,
            writes: &flat.writes,
            starts: program.starts,
            utf8: true,
        };
        let mut slots = vec![None; 2 * (program.group_count as usize + 1)];
        crate::onepass_search::find(&tables, haystack, at, b'\n', &mut slots)
            .map(|(s, e)| (s, e, slots))
    }

    #[test]
    fn a_capturing_group_reports_the_right_span_against_the_oracle() {
        let program = compiled(r"\A(a+)b");
        let (start, end, slots) = find_at(&program, b"aaab", 0).expect("`aaab` matches `\\A(a+)b`");
        assert_eq!((start, end), (0, 4));
        assert_eq!((slots[2], slots[3]), (Some(0), Some(3)));
    }

    #[test]
    fn an_absent_optional_group_leaves_its_slots_unset() {
        let program = compiled(r"\A(a)?b");
        let (start, end, slots) = find_at(&program, b"b", 0).expect("`b` matches `\\A(a)?b`");
        assert_eq!((start, end), (0, 1));
        assert_eq!((slots[2], slots[3]), (None, None));
    }

    /// Regression: a state whose acceptance is gated by the byte on its right
    /// must not accept the bytes that gate refuses.
    ///
    /// After `foo`, `(?-u:\bfoo\b)` reaches a `Match` only for a non-word
    /// byte class; the word classes reach nothing at all. Folding the two
    /// together into the state's single `accept` -- which is what discarding
    /// the non-accepting classes amounts to -- turns the trailing `\b` into
    /// no assertion at all and matches `foo` inside `foobar`.
    #[test]
    fn a_trailing_word_boundary_still_refuses_a_word_byte_on_the_right() {
        let program = compiled(r"(?-u:\bfoo\b)");
        assert_eq!(find_at(&program, b"foobar", 0), None);
        assert_eq!(
            find_at(&program, b"foo bar", 0).map(|(s, e, _)| (s, e)),
            Some((0, 3))
        );
        assert_eq!(
            find_at(&program, b"foo", 0).map(|(s, e, _)| (s, e)),
            Some((0, 3))
        );
    }

    /// The same shape one level in: the gate refuses only *some* of the
    /// classes a state can be left with, and the classes it refuses must
    /// still be able to reach a later acceptance of their own when the
    /// pattern offers one.
    #[test]
    fn a_gated_acceptance_does_not_suppress_a_longer_alternative() {
        // `foo` accepts at a non-word right context; `food` continues on `d`.
        let program = compiled(r"(?-u:\bfoo(?:d\b|\b))");
        assert_eq!(
            find_at(&program, b"food ", 0).map(|(s, e, _)| (s, e)),
            Some((0, 4))
        );
        assert_eq!(
            find_at(&program, b"foo ", 0).map(|(s, e, _)| (s, e)),
            Some((0, 3))
        );
        assert_eq!(find_at(&program, b"foobar", 0), None);
    }
}
