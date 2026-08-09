//! A byte-level Thompson NFA, built so that determinization can preserve
//! leftmost-first order.
//!
//! # Why the transitions are bytes
//!
//! The automaton reads the haystack one byte at a time, so a character class is
//! not one transition but an alternation of the byte sequences that encode it
//! (see [`super::utf8`]). Working in bytes is what lets the determinized table
//! be indexed directly by the byte in hand, with no decoding step and no
//! variable-width position arithmetic in the inner loop.
//!
//! # Why the epsilon targets are ordered
//!
//! [`State::Split`] holds its targets in **priority order**, highest first. That
//! single fact is what carries leftmost-first semantics through to the DFA: a
//! greedy loop lists "go round again" before "leave", a lazy loop lists them the
//! other way, and an alternation lists its branches as written. The determinizer
//! keeps the state set ordered by the same priority and discards everything
//! below a match, which is how a backtracker's "first branch that succeeds
//! wins" becomes a table lookup.
//!
//! Losing that order does not make the automaton wrong about *whether* a
//! pattern matches -- only about *which* match it reports, which is precisely
//! the difference between us and a leftmost-longest engine.

use crate::ast::{AnchorKind, BoundaryKind, INFINITE, LoopKind, Node, SingleUnit};
use crate::char_class::{CharClass, ClassItem};
use std::collections::VecDeque;

use crate::fast_hash::FastHashMap;
use std::rc::Rc;

use super::utf8::{ByteSeq, char_range_to_byte_seqs};
use std::mem;

/// An index into [`Nfa::states`].
pub(crate) type StateId = u32;

/// A zero-width condition, evaluated from the bytes either side of a position.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Look {
    /// `\A` -- the very start of the haystack.
    Start,
    /// `\z` -- the very end.
    End,
    /// `^` in multiline mode.
    StartLine(u8),
    /// `$` in multiline mode.
    EndLine(u8),
    /// `\b` -- the two sides differ in word-ness.
    WordBoundary,
    /// `\b` using Rust/UTS#18 Unicode word semantics.
    UnicodeWordBoundary,
    /// `\b` using Python's Unicode word semantics.
    PythonWordBoundary,
    /// `\b` using .NET's Unicode word semantics.
    DotNetWordBoundary,
    /// `\b` using Java's boundary semantics.
    JavaWordBoundary,
    /// `\B` -- the two sides agree.
    NotWordBoundary,
    /// `\B` using Rust/UTS#18 Unicode word semantics.
    NotUnicodeWordBoundary,
    /// `\B` using Python's Unicode word semantics.
    NotPythonWordBoundary,
    /// Python 3.12 `\B` with ASCII words, excluding empty input.
    NotPythonAsciiWordBoundary,
    /// `\B` using .NET's Unicode word semantics.
    NotDotNetWordBoundary,
    /// `\B` using Java's boundary semantics.
    NotJavaWordBoundary,
    /// `\<` -- a word character follows and none precedes.
    WordStart,
    /// `\<` using Rust/UTS#18 Unicode word semantics.
    UnicodeWordStart,
    /// `\>` -- a word character precedes and none follows.
    WordEnd,
    /// `\>` using Rust/UTS#18 Unicode word semantics.
    UnicodeWordEnd,
    /// `^` in multiline CRLF mode.
    StartLineCrlf,
    /// `$` in multiline CRLF mode.
    EndLineCrlf,
    /// `^` with a dialect-defined line-terminator set.
    StartLineAny {
        mask: u8,
        pair_crlf: bool,
        at_end: bool,
    },
    /// `$` with a dialect-defined line-terminator set.
    EndLineAny { mask: u8, pair_crlf: bool },
    /// `\Z` with the configured one-byte line terminator.
    EndZ,
    /// `\Z` with a dialect-defined line-terminator set.
    EndZAny(u8),
}

/// A state of the automaton.
#[derive(Clone, Debug)]
pub(crate) enum State {
    /// Consume any byte in `lo..=hi`, then continue at `next`.
    Byte {
        /// Lowest byte accepted.
        lo: u8,
        /// Highest byte accepted.
        hi: u8,
        /// Where to continue.
        next: StateId,
    },
    /// Continue at each target without consuming, in priority order.
    ///
    /// An empty target list is a dead end, which is how `(?!)` is represented.
    Split(Vec<StateId>),
    /// Continue at `next` if `look` holds at this position.
    Look {
        /// The condition to test.
        look: Look,
        /// Where to continue when it holds.
        next: StateId,
    },
    /// Record the current position into capture slot `0`, then continue at
    /// `1` without consuming a byte.
    ///
    /// Zero-width, exactly like [`State::Look`], and epsilon-only: nothing
    /// downstream of the caller's `captures` flag ever needs to interpret it
    /// as anything but "continue at `1`" unless it is specifically trying to
    /// recover capture history (see `crate::dfa::onepass`). Emitted only when
    /// [`build`] is called with `captures: true` (see [`Node::Capture`]'s
    /// compilation in [`Builder::node`]); every other caller passes `false`
    /// and so never constructs one.
    Save(u32, StateId),
    /// The pattern has matched.
    Match,
}

/// A compiled Thompson NFA.
#[derive(Clone, Debug)]
pub(crate) struct Nfa {
    /// Every state, indexed by [`StateId`].
    pub(crate) states: Vec<State>,
    /// For an unbounded loop's entry split, the branch to take when its body
    /// returns to the entry without consuming input.
    pub(crate) zero_progress_exits: Vec<Option<StateId>>,
    /// For a capture `Save` on a nullable return path, the loop exit whose
    /// capture history must be replayed when ordinary closure deduplication
    /// reaches that `Save` a second time at the same input position.
    pub(crate) zero_progress_replays: Vec<Option<StateId>>,
    /// Where a match attempt begins.
    pub(crate) start: StateId,
    /// Whether any `\b` or `\B` in the pattern uses a word set with non-ASCII
    /// members.
    ///
    /// A byte automaton decides word-ness from the byte beside the position,
    /// which is only the whole character when that character is ASCII. When
    /// this is set the search must refuse to run on non-ASCII input rather than
    /// answer from half a character; see [`super::Dfa::quit_non_ascii`].
    pub(crate) unicode_word: bool,
    /// Whether the program contains a positional assertion that needs the
    /// concrete haystack position rather than one byte of summarized context.
    pub(crate) positional_look: bool,
}

/// Why a pattern cannot be compiled to an automaton.
///
/// Every variant is a construct whose meaning depends on *how* a match was
/// found rather than only on which strings match, so no finite automaton over
/// the input alphabet can express it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Unsupported {
    /// `\1` -- the language is not regular.
    Backreference,
    /// `(?=...)`, `(?<!...)` and friends.
    Lookaround,
    /// `(?>...)` or a possessive quantifier: these discard matches a plain
    /// automaton would find.
    Atomic,
    /// `(?(1)a|b)`.
    Conditional,
    /// `\G`, whose meaning depends on where the previous match ended.
    PreviousMatchAnchor,
    /// A bounded repeat whose expansion would exceed the state budget.
    TooLarge,
    /// A line anchor a one-byte lookahead cannot evaluate.
    ///
    /// `\Z` asks whether the byte *after* the next one ends the input; the CRLF
    /// and multi-terminator rules read two characters or a set of them. The
    /// transition table sees one byte on the right, so none of these is a
    /// property of a state and the byte in hand.
    LineAnchor,
    /// The determinized tables would be larger than they are worth emitting.
    TableTooBig,
    /// `(?2)`: a call whose language is context-free, not regular.
    SubroutineCall,
    /// `\K`: an automaton has no capture slots to record a reported start in.
    MatchStartReset,
}

/// The most NFA states a pattern may produce.
///
/// A bounded repeat is expanded by copying its body, so `(?:a|b){1000}` is a
/// thousand copies. The ceiling is generous because the states are cheap and
/// the determinizer downstream has its own, much tighter, cap -- this one only
/// stops a pathological repeat from exhausting memory during construction.
pub(super) const MAX_NFA_STATES: usize = 100_000;

fn terminator_mask(set: &[char]) -> u8 {
    set.iter().fold(0, |mask, c| {
        mask | match c {
            '\n' => 1 << 0,
            '\r' => 1 << 1,
            '\u{85}' => 1 << 2,
            '\u{2028}' => 1 << 3,
            '\u{2029}' => 1 << 4,
            _ => 0,
        }
    })
}

#[expect(
    clippy::fn_params_excessive_bools,
    reason = "independent matching semantics are passed separately by the compiler"
)]
/// Build an NFA for `root`, or say which construct prevented it.
///
/// When `unanchored`, the machine is prefixed with a loop that skips forward
/// one character at a time, so a match may begin anywhere. The loop is listed
/// *after* the pattern at its choice point, which makes it the lowest-priority
/// alternative there is: entering the pattern here is always preferred to
/// starting one character later, and that preference is precisely what makes
/// the leftmost match win.
///
/// The loop steps whole characters rather than bytes so that a match can only
/// begin on a character boundary. It matters for a pattern that can match
/// nothing at all: a byte-stepping prefix would report an empty match in the
/// middle of a multi-byte character. A forward pattern that matches nothing
/// only where an anchor holds, which is never inside a character, starts every
/// other match with a byte that begins a character, so its loop steps single
/// bytes, which keeps the multi-byte states out of the start state.
pub(crate) fn build(
    root: &Node,
    line_terminator: u8,
    unanchored: bool,
    reversed: bool,
    bytes: bool,
    captures: bool,
) -> Result<Nfa, Unsupported> {
    let priority = if captures {
        CapturePriority::ReplayEmpty
    } else {
        CapturePriority::Erased
    };
    build_with_capture_priority(root, line_terminator, unanchored, reversed, bytes, priority)
}

/// Build tagged Rust loops without publishing a final non-progressing iteration.
pub(crate) fn build_rust_tagged(
    root: &Node,
    line_terminator: u8,
    bytes: bool,
) -> Result<Nfa, Unsupported> {
    build_with_capture_priority(
        root,
        line_terminator,
        false,
        false,
        bytes,
        CapturePriority::PreserveConsuming,
    )
}

/// Whether `node` may match nothing inside a multi-byte character: some way
/// for it to match nothing passes no condition that holds only between
/// characters.
///
/// The conditions that qualify read an ASCII byte on one side of the position,
/// or an end of the haystack, and neither occurs inside a character.
fn may_match_empty_inside_character(node: &Node, line_terminator: u8) -> bool {
    let recurse = |child: &Node| may_match_empty_inside_character(child, line_terminator);
    match node {
        Node::Nothing | Node::One(_) | Node::Notone(_) | Node::Set(_) => false,
        Node::Multi(s) => s.is_empty(),
        Node::Concatenate(v) => v.iter().all(recurse),
        Node::Alternate(v) => v.iter().any(recurse),
        Node::Capture { child, .. } | Node::Atomic(child) => recurse(child),
        Node::SingleLoop { min, .. } => *min == 0,
        Node::Loop { child, min, .. } => *min == 0 || recurse(child),
        Node::Anchor(
            AnchorKind::Beginning
            | AnchorKind::End
            | AnchorKind::EndZ
            | AnchorKind::BolCrlf
            | AnchorKind::EolCrlf,
        )
        | Node::Boundary(
            BoundaryKind::EcmaBoundary | BoundaryKind::AsciiWordStart | BoundaryKind::AsciiWordEnd,
        ) => false,
        Node::Anchor(AnchorKind::Bol | AnchorKind::Eol) => !line_terminator.is_ascii(),
        _ => true,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CapturePriority {
    Erased,
    ReplayEmpty,
    PreserveConsuming,
}

fn build_with_capture_priority(
    root: &Node,
    line_terminator: u8,
    unanchored: bool,
    reversed: bool,
    bytes: bool,
    capture_priority: CapturePriority,
) -> Result<Nfa, Unsupported> {
    let mut b = Builder {
        states: Vec::new(),
        zero_progress_exits: Vec::new(),
        zero_progress_replays: Vec::new(),
        line_terminator,
        unicode_word: false,
        positional_look: false,
        reversed,
        bytes,
        has_boundary: root_has_boundary(root),
        captures: capture_priority != CapturePriority::Erased,
        capture_priority,
        classes: FastHashMap::default(),
    };
    let accept = b.push(State::Match);
    let pattern = b.node(root, accept)?;
    let start = if unanchored {
        let entry = b.push(State::Split(Vec::new()));
        let skip = if reversed || may_match_empty_inside_character(root, line_terminator) {
            let mut any = CharClass::empty();
            any.push_range('\0', char::MAX);
            b.class(&any, entry)?
        } else {
            b.push(State::Byte {
                lo: 0,
                hi: u8::MAX,
                next: entry,
            })
        };
        b.states[entry as usize] = State::Split(vec![pattern, skip]);
        entry
    } else {
        pattern
    };
    Ok(Nfa {
        states: b.states,
        zero_progress_exits: b.zero_progress_exits,
        zero_progress_replays: b.zero_progress_replays,
        start,
        unicode_word: b.unicode_word,
        positional_look: b.positional_look,
    })
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "these independent semantic switches cannot be represented as exclusive states"
)]
struct Builder {
    classes: FastHashMap<CharClass, Rc<[ByteSeq]>>,
    states: Vec<State>,
    zero_progress_exits: Vec<Option<StateId>>,
    zero_progress_replays: Vec<Option<StateId>>,
    line_terminator: u8,
    unicode_word: bool,
    positional_look: bool,
    /// Whether this automaton will be run right to left.
    ///
    /// Mirroring the tree reverses the order of the *nodes*, which is all a
    /// tree of characters can express. It cannot reverse the order of the
    /// bytes *inside* a character, because at that level the tree has no
    /// bytes -- the encoding happens here. So a reversed automaton has to
    /// encode each character back to front, or it would look for `\xCE\xB1`
    /// in a stream that hands it `\xB1` first and never match a non-ASCII
    /// character at all.
    reversed: bool,
    /// Whether each class member denotes one input byte rather than a Unicode
    /// scalar encoded as UTF-8.
    bytes: bool,
    /// Whether the pattern contains any word-boundary assertion, which forbids
    /// collapsing non-ASCII UTF-8 bytes in unbounded negated-ASCII loops.
    has_boundary: bool,
    /// Whether a [`Node::Capture`] compiles to a pair of [`State::Save`]
    /// states around its child rather than being fully erased.
    ///
    /// `false` for every existing caller ([`super::determinize`] and
    /// [`super::pike`]): both are capture-erased tiers, and erasing captures
    /// here rather than filtering them out downstream is what lets their
    /// closures stay ignorant that captures exist at all. `true` only for
    /// [`super::onepass`], which needs the slot positions to write directly.
    captures: bool,
    capture_priority: CapturePriority,
}

impl Builder {
    fn push(&mut self, s: State) -> StateId {
        let id = self.states.len();
        self.states.push(s);
        self.zero_progress_exits.push(None);
        self.zero_progress_replays.push(None);
        u32::try_from(id).expect("state count is capped well below u32::MAX")
    }

    fn over_budget(&self) -> bool {
        self.states.len() > MAX_NFA_STATES
    }

    /// Build `node` so that on success control reaches `next`.
    ///
    /// Building backwards from the continuation is what removes the usual
    /// dangling-exit patching: every fragment is finished when it is created,
    /// because it already knows where it goes. The one exception is a loop,
    /// which has to reach back to itself and so reserves its entry state first.
    fn node(&mut self, node: &Node, next: StateId) -> Result<StateId, Unsupported> {
        if self.over_budget() {
            return Err(Unsupported::TooLarge);
        }
        match node {
            Node::Empty => Ok(next),
            Node::Nothing => Ok(self.push(State::Split(Vec::new()))),

            Node::One(c) => self.char_seq(*c, next),
            Node::Notone(c) => {
                let mut cc = CharClass::empty();
                if let Some(prev) = char_before(*c) {
                    cc.push_range('\0', prev);
                }
                if let Some(nxt) = char_after(*c) {
                    cc.push_range(nxt, char::MAX);
                }
                self.class(&cc, next)
            }
            Node::Set(cc) => self.class(cc, next),
            Node::Multi(s) => {
                let mut at = next;
                for c in s.chars().rev() {
                    at = self.char_seq(c, at)?;
                }
                Ok(at)
            }

            Node::Concatenate(v) => {
                let mut at = next;
                for n in v.iter().rev() {
                    at = self.node(n, at)?;
                }
                Ok(at)
            }

            // Branches are listed in source order, which is priority order.
            Node::Alternate(v) => {
                let mut targets = Vec::with_capacity(v.len());
                for n in v {
                    targets.push(self.node(n, next)?);
                }
                Ok(self.push(State::Split(targets)))
            }

            Node::Capture { number, child, .. } => {
                if self.captures {
                    // Slot `2*number` records the group's start, `2*number +
                    // 1` its end; slots `0`/`1` are reserved for the whole
                    // match, which the caller tracks itself rather than
                    // through a `Save` (there is no `Node::Capture` wrapping
                    // the whole pattern to compile one from). Building this
                    // backwards from `next` means the close is placed before
                    // the child, so it is what the child's own continuation
                    // reaches on success.
                    let close_slot = number
                        .checked_mul(2)
                        .and_then(|s| s.checked_add(1))
                        .ok_or(Unsupported::TooLarge)?;
                    let open_slot = number.checked_mul(2).ok_or(Unsupported::TooLarge)?;
                    let close = self.push(State::Save(close_slot, next));
                    let body = self.node(child, close)?;
                    Ok(self.push(State::Save(open_slot, body)))
                } else {
                    self.node(child, next)
                }
            }

            Node::SingleLoop {
                unit: SingleUnit::Set(cc),
                min,
                max,
                kind,
            } if *max == INFINITE
                && matches!(kind, LoopKind::Greedy | LoopKind::Atomic)
                && !self.reversed
                && !self.bytes
                && !self.captures
                && !self.has_boundary
                && class_contains_all_non_ascii(cc) =>
            {
                let mut cur = self.utf8_all_non_ascii_byte_star(cc, next)?;
                for _ in 0..*min {
                    cur = self.class(cc, cur)?;
                }
                Ok(cur)
            }
            Node::SingleLoop {
                unit,
                min,
                max,
                kind,
            } => {
                let body = unit_node(unit);
                self.repeat(&body, *min, *max, *kind, next)
            }
            Node::Loop {
                child,
                min,
                max,
                kind,
            } => self.repeat(child, *min, *max, *kind, next),

            Node::Boundary(k) => {
                let look = match k {
                    BoundaryKind::Boundary => Look::UnicodeWordBoundary,
                    BoundaryKind::EcmaBoundary => Look::WordBoundary,
                    BoundaryKind::PythonBoundary => Look::PythonWordBoundary,
                    BoundaryKind::DotNetBoundary => Look::DotNetWordBoundary,
                    BoundaryKind::JavaBoundary => Look::JavaWordBoundary,
                    BoundaryKind::NonBoundary => Look::NotUnicodeWordBoundary,
                    BoundaryKind::NonEcmaBoundary => Look::NotWordBoundary,
                    BoundaryKind::NonPythonBoundary => Look::NotPythonWordBoundary,
                    BoundaryKind::NonPythonAsciiBoundary => Look::NotPythonAsciiWordBoundary,
                    BoundaryKind::NonDotNetBoundary => Look::NotDotNetWordBoundary,
                    BoundaryKind::NonJavaBoundary => Look::NotJavaWordBoundary,
                    BoundaryKind::WordStart => Look::UnicodeWordStart,
                    BoundaryKind::AsciiWordStart => Look::WordStart,
                    BoundaryKind::WordEnd => Look::UnicodeWordEnd,
                    BoundaryKind::AsciiWordEnd => Look::WordEnd,
                };
                // Every dialect but ECMAScript's counts some non-ASCII
                // character as a word character, and a byte automaton cannot
                // see whole characters. Recording it here makes the search
                // refuse such input rather than answer from a lead byte.
                if !matches!(
                    k,
                    BoundaryKind::EcmaBoundary
                        | BoundaryKind::NonEcmaBoundary
                        | BoundaryKind::NonPythonAsciiBoundary
                        | BoundaryKind::AsciiWordStart
                        | BoundaryKind::AsciiWordEnd
                ) {
                    self.unicode_word = true;
                }
                Ok(self.push(State::Look { look, next }))
            }

            Node::Anchor(k) => {
                let t = self.line_terminator;
                let look = match k {
                    AnchorKind::Beginning => Look::Start,
                    AnchorKind::End => Look::End,
                    AnchorKind::Bol => Look::StartLine(t),
                    AnchorKind::Eol => Look::EndLine(t),
                    // `\G` is relative to the previous match, which is not a
                    // property of the position alone.
                    AnchorKind::Start => return Err(Unsupported::PreviousMatchAnchor),
                    AnchorKind::BolCrlf => Look::StartLineCrlf,
                    AnchorKind::EolCrlf => Look::EndLineCrlf,
                    AnchorKind::BolAny {
                        set,
                        pair_crlf,
                        at_end,
                    } => Look::StartLineAny {
                        mask: terminator_mask(set),
                        pair_crlf: *pair_crlf,
                        at_end: *at_end,
                    },
                    AnchorKind::EolAny { set, pair_crlf } => Look::EndLineAny {
                        mask: terminator_mask(set),
                        pair_crlf: *pair_crlf,
                    },
                    AnchorKind::EndZ => Look::EndZ,
                    AnchorKind::EndZAny(set) => Look::EndZAny(terminator_mask(set)),
                };
                if matches!(
                    look,
                    Look::StartLineCrlf
                        | Look::EndLineCrlf
                        | Look::StartLineAny { .. }
                        | Look::EndLineAny { .. }
                        | Look::EndZ
                        | Look::EndZAny(_)
                ) {
                    self.positional_look = true;
                }
                Ok(self.push(State::Look { look, next }))
            }

            Node::Backreference { .. } => Err(Unsupported::Backreference),
            Node::SubroutineCall { .. } => Err(Unsupported::SubroutineCall),
            Node::MatchStartReset => Err(Unsupported::MatchStartReset),
            Node::Lookaround { .. } => Err(Unsupported::Lookaround),
            Node::Atomic(_) => Err(Unsupported::Atomic),
            Node::BackreferenceConditional { .. } | Node::ExpressionConditional { .. } => {
                Err(Unsupported::Conditional)
            }
        }
    }

    /// A repeat, expanded into copies of its body.
    ///
    /// An automaton has no counters, so `a{3,5}` is three mandatory copies
    /// followed by two optional ones. Only an unbounded maximum becomes an
    /// actual cycle.
    fn repeat(
        &mut self,
        body: &Node,
        mut min: u32,
        max: u32,
        kind: LoopKind,
        next: StateId,
    ) -> Result<StateId, Unsupported> {
        // A possessive or atomic loop refuses to give back what it consumed,
        // which can make a pattern match *less* than the same loop written
        // greedily. That is a property of the search, not of the language.
        if kind == LoopKind::Atomic {
            return Err(Unsupported::Atomic);
        }
        let greedy = kind == LoopKind::Greedy;

        let mut at = if max == INFINITE {
            // The unbounded tail: an entry state that either runs the body
            // again or leaves. The body's continuation is the entry state
            // itself, which is the cycle.
            let entry = self.push(State::Split(Vec::new()));
            let body_start = self.node(body, entry)?;
            let nullable = self.epsilon_reaches(body_start, entry);
            if nullable && self.capture_priority == CapturePriority::ReplayEmpty {
                let reaches_entry = self.epsilon_predecessors(entry);
                for state in entry as usize + 1..self.states.len() {
                    if matches!(self.states[state], State::Save(..))
                        && reaches_entry[state - entry as usize]
                    {
                        self.zero_progress_replays[state].get_or_insert(next);
                    }
                }
            }
            // Priority is the whole difference between greedy and lazy: the
            // branch listed first is the one a backtracker would try first.
            let targets = if greedy {
                vec![body_start, next]
            } else {
                vec![next, body_start]
            };
            self.states[entry as usize] = State::Split(targets.clone());
            if nullable && self.capture_priority == CapturePriority::PreserveConsuming {
                // Put the cycle after the first body, so an initially empty
                // capture can exit but a later empty iteration cannot bypass
                // the already visited cycle with a new capture history.
                if min == 0 {
                    self.push(State::Split(targets))
                } else {
                    min -= 1;
                    body_start
                }
            } else {
                self.zero_progress_exits[entry as usize] = Some(next);
                entry
            }
        } else {
            // Every stop edge leaves the repetition. Entering an inner optional
            // copy instead would reorder the body's backtracking choices.
            let mut at = next;
            for _ in min..max {
                if self.over_budget() {
                    return Err(Unsupported::TooLarge);
                }

                let body_start = self.node(body, at)?;
                at = self.push(State::Split(if greedy {
                    vec![body_start, next]
                } else {
                    vec![next, body_start]
                }));
            }
            at
        };

        // The mandatory copies.
        for _ in 0..min {
            if self.over_budget() {
                return Err(Unsupported::TooLarge);
            }
            at = self.node(body, at)?;
        }
        Ok(at)
    }

    fn epsilon_reaches(&self, start: StateId, entry: StateId) -> bool {
        if start == entry {
            return true;
        }
        if matches!(
            self.states[start as usize],
            State::Byte { .. } | State::Match
        ) {
            return false;
        }
        let base = entry as usize;
        let mut seen = vec![false; self.states.len() - base];
        let mut stack = vec![start];
        while let Some(state) = stack.pop() {
            if state == entry {
                return true;
            }
            let index = state as usize;
            // States predating this fragment cannot point into its new entry.
            if index < base || seen[index - base] {
                continue;
            }
            seen[index - base] = true;
            match &self.states[index] {
                State::Split(targets) => stack.extend(targets),
                State::Look { next, .. } | State::Save(_, next) => stack.push(*next),
                State::Byte { .. } | State::Match => {}
            }
        }
        false
    }

    fn epsilon_predecessors(&self, entry: StateId) -> Vec<bool> {
        let base = entry as usize;
        let count = self.states.len() - base;
        let mut heads = vec![usize::MAX; count];
        let mut edges = Vec::new();
        for (source, state) in self.states[base..].iter().enumerate() {
            let mut add = |target: StateId| {
                if target as usize >= base {
                    let target = target as usize - base;
                    edges.push((source, heads[target]));
                    heads[target] = edges.len() - 1;
                }
            };
            match state {
                State::Split(targets) => targets.iter().copied().for_each(add),
                State::Look { next, .. } | State::Save(_, next) => add(*next),
                State::Byte { .. } | State::Match => {}
            }
        }
        let mut seen = vec![false; count];
        let mut stack = vec![0];
        seen[0] = true;
        while let Some(target) = stack.pop() {
            let mut edge = heads[target];
            while edge != usize::MAX {
                let (source, next) = edges[edge];
                if !seen[source] {
                    seen[source] = true;
                    stack.push(source);
                }
                edge = next;
            }
        }
        seen
    }

    /// One character, as the byte sequence that encodes it.
    fn char_seq(&mut self, c: char, next: StateId) -> Result<StateId, Unsupported> {
        if self.bytes {
            let Ok(byte) = u8::try_from(u32::from(c)) else {
                return Ok(self.push(State::Split(Vec::new())));
            };
            return Ok(self.push(State::Byte {
                lo: byte,
                hi: byte,
                next,
            }));
        }
        let mut buf = [0u8; 4];
        let bytes = c.encode_utf8(&mut buf).as_bytes();
        let mut at = next;
        for b in encoding_order(bytes, self.reversed) {
            at = self.push(State::Byte {
                lo: b,
                hi: b,
                next: at,
            });
        }
        Ok(at)
    }

    fn utf8_all_non_ascii_byte_star(
        &mut self,
        cc: &CharClass,
        next: StateId,
    ) -> Result<StateId, Unsupported> {
        let entry = self.push(State::Split(Vec::new()));
        let mut targets = Vec::new();
        for &(lo, hi) in class_ranges(cc).iter() {
            let lo = u32::from(lo);
            if lo > 0x7F {
                break;
            }
            let hi = u32::from(hi).min(0x7F);
            if self.over_budget() {
                return Err(Unsupported::TooLarge);
            }
            targets.push(self.push(State::Byte {
                lo: lo as u8,
                hi: hi as u8,
                next: entry,
            }));
        }
        if self.over_budget() {
            return Err(Unsupported::TooLarge);
        }
        targets.push(self.push(State::Byte {
            lo: 0x80,
            hi: u8::MAX,
            next: entry,
        }));
        targets.push(next);
        self.states[entry as usize] = State::Split(targets);
        Ok(entry)
    }

    /// A character class, as an alternation over the byte sequences of its
    /// ranges.
    fn class(&mut self, cc: &CharClass, next: StateId) -> Result<StateId, Unsupported> {
        let sequences = if let Some(sequences) = self.classes.get(cc) {
            Rc::clone(sequences)
        } else {
            let mut sequences = Vec::new();
            for &(lo, hi) in class_ranges(cc).iter() {
                if self.bytes {
                    let lo = u32::from(lo);
                    if lo > u32::from(u8::MAX) {
                        continue;
                    }
                    let hi = u32::from(hi).min(u32::from(u8::MAX));
                    sequences.push(ByteSeq::byte_range(lo as u8, hi as u8));
                } else {
                    sequences.extend(char_range_to_byte_seqs(lo, hi));
                }
            }
            let sequences: Rc<[ByteSeq]> = sequences.into();
            self.classes.insert(cc.clone(), Rc::clone(&sequences));
            sequences
        };
        let mut targets = Vec::new();
        for seq in sequences.iter() {
            if self.over_budget() {
                return Err(Unsupported::TooLarge);
            }
            let mut at = next;
            for (blo, bhi) in encoding_order(seq, self.reversed) {
                at = self.push(State::Byte {
                    lo: blo,
                    hi: bhi,
                    next: at,
                });
            }
            targets.push(at);
        }
        // An empty class matches nothing, and `Split(vec![])` is exactly that.
        Ok(self.push(State::Split(targets)))
    }
}

/// The node a single-character loop iterates over.
fn unit_node(unit: &SingleUnit) -> Node {
    match unit {
        SingleUnit::One(c) => Node::One(*c),
        SingleUnit::Notone(c) => Node::Notone(*c),
        SingleUnit::Set(cc) => Node::Set(cc.clone()),
    }
}

/// The character ranges a class matches when they are already present in its
/// syntax tree.
///
/// Ordinary classes, including negated ones, contain only explicit ranges and
/// need no membership sweep. This is the common case and the important one for
/// large generated patterns: rebar's date expression contains hundreds of
/// distinct classes, but every one except `\d` already says exactly which
/// ranges it contains.
fn structural_class_ranges(cc: &CharClass) -> Option<Vec<(char, char)>> {
    if !cc.ops.is_empty() {
        return None;
    }
    let ranges: Vec<_> = cc
        .items
        .iter()
        .map(|item| match item {
            ClassItem::Range(lo, hi) => Some(vec![(*lo, *hi)]),
            ClassItem::Builtin(builtin) => builtin_ranges(builtin),
        })
        .collect::<Option<Vec<_>>>()?
        .into_iter()
        .flatten()
        .collect();
    let merged = merge_ranges(ranges);
    Some(if cc.negated {
        complement_ranges(merged)
    } else {
        split_surrogate_hole(merged)
    })
}

fn split_surrogate_hole(ranges: Vec<(char, char)>) -> Vec<(char, char)> {
    let mut out = Vec::with_capacity(ranges.len() + 1);
    for (lo, hi) in ranges {
        if lo <= '\u{D7FF}' && hi >= '\u{E000}' {
            out.push((lo, '\u{D7FF}'));
            out.push(('\u{E000}', hi));
        } else {
            out.push((lo, hi));
        }
    }
    out
}

fn merge_ranges(mut ranges: Vec<(char, char)>) -> Vec<(char, char)> {
    ranges.sort_unstable_by_key(|&(lo, _)| lo);

    let mut merged: Vec<(char, char)> = Vec::with_capacity(ranges.len());
    for (lo, hi) in ranges {
        if let Some((_, merged_hi)) = merged.last_mut()
            && char_after(*merged_hi).is_some_and(|next| lo <= next)
        {
            *merged_hi = (*merged_hi).max(hi);
        } else {
            merged.push((lo, hi));
        }
    }
    merged
}

fn complement_ranges(merged: Vec<(char, char)>) -> Vec<(char, char)> {
    let mut complement = Vec::with_capacity(merged.len() + 1);
    let mut next = Some('\0');
    for (lo, hi) in merged {
        if let Some(start) = next
            && start < lo
        {
            complement.push((
                start,
                char_before(lo).expect("a range above the cursor has a predecessor"),
            ));
        }
        next = char_after(hi);
    }
    if let Some(start) = next {
        complement.push((start, char::MAX));
    }
    split_surrogate_hole(complement)
}

/// The scalar values in general-category `mask`, as merged inclusive ranges.
///
/// Shares one copy of the run table with the rest of the compiler; see
/// [`crate::unicode_categories::mask_ranges`].
fn category_ranges(mask: u32) -> Vec<(char, char)> {
    crate::unicode_categories::mask_ranges(mask)
}

fn builtin_ranges(builtin: &crate::char_class::Builtin) -> Option<Vec<(char, char)>> {
    use crate::char_class::Builtin;

    let categories = |mask| category_ranges(mask);
    let complement = |ranges| complement_ranges(merge_ranges(ranges));
    Some(match builtin {
        Builtin::Digit => categories(1 << 8),
        Builtin::NotDigit => complement(categories(1 << 8)),
        Builtin::Word => {
            let mut ranges = categories(0x1F | 0xE0 | (1 << 8) | (1 << 9) | (1 << 11));
            ranges.extend(
                crate::general_category::EXTRA_WORD_RANGES
                    .iter()
                    .filter_map(|&(lo, hi)| Some((char::from_u32(lo)?, char::from_u32(hi)?))),
            );
            merge_ranges(ranges)
        }
        Builtin::NotWord => complement(builtin_ranges(&Builtin::Word)?),
        Builtin::Space => {
            let mut ranges = categories((1 << 22) | (1 << 23) | (1 << 24));
            ranges.extend([('\t', '\r'), ('\u{85}', '\u{85}')]);
            merge_ranges(ranges)
        }
        Builtin::NotSpace => complement(builtin_ranges(&Builtin::Space)?),
        Builtin::AsciiDigit => vec![('0', '9')],
        Builtin::AsciiNotDigit => complement(vec![('0', '9')]),
        Builtin::AsciiWord => vec![('0', '9'), ('A', 'Z'), ('_', '_'), ('a', 'z')],
        Builtin::AsciiNotWord => complement(builtin_ranges(&Builtin::AsciiWord)?),
        Builtin::AsciiSpace => vec![('\t', '\r'), (' ', ' ')],
        Builtin::AsciiNotSpace => complement(builtin_ranges(&Builtin::AsciiSpace)?),
        Builtin::PythonWord => {
            let mut ranges = categories(0x1F | (1 << 8) | (1 << 9) | (1 << 10));
            ranges.push(('_', '_'));
            merge_ranges(ranges)
        }
        Builtin::PythonNotWord => complement(builtin_ranges(&Builtin::PythonWord)?),
        Builtin::PythonSpace => {
            let mut ranges = builtin_ranges(&Builtin::Space)?;
            ranges.push(('\u{1C}', '\u{1F}'));
            merge_ranges(ranges)
        }
        Builtin::PythonNotSpace => complement(builtin_ranges(&Builtin::PythonSpace)?),
        Builtin::DotNetWord => categories(0x1F | (1 << 5) | (1 << 8) | (1 << 11)),
        Builtin::DotNetNotWord => complement(builtin_ranges(&Builtin::DotNetWord)?),
        Builtin::UnicodeCategory(name) => {
            categories(crate::unicode_categories::category_mask(name)?)
        }
        Builtin::NotUnicodeCategory(name) => {
            complement(categories(crate::unicode_categories::category_mask(name)?))
        }
        Builtin::CategoryMask(mask) => categories(*mask),
        Builtin::NotCategoryMask(mask) => complement(categories(*mask)),
        Builtin::CharRanges(ranges) => merge_ranges(ranges.clone()),
        Builtin::NotCharRanges(ranges) => complement(ranges.clone()),
        Builtin::CaseFolded { .. } => return None,
    })
}

/// The character ranges a class matches when membership must be enumerated.
///
/// Set operations and named properties do not carry a range list, so their
/// ranges are recovered by sweeping the code point space. Callers reach this
/// through [`class_ranges`], which memoizes the expensive fallback.
fn sweep_class_ranges(cc: &CharClass) -> Vec<(char, char)> {
    #[cfg(test)]
    SWEEP_COUNT.with(|count| count.set(count.get() + 1));
    let mut out: Vec<(char, char)> = Vec::new();
    let mut run: Option<(u32, u32)> = None;
    for cp in 0u32..=0x0010_FFFF {
        let inside = char::from_u32(cp).is_some_and(|c| cc.contains(c));
        match (&mut run, inside) {
            (Some(r), true) => r.1 = cp,
            (Some(r), false) => {
                out.push((
                    char::from_u32(r.0).expect("run bounds come from valid chars"),
                    char::from_u32(r.1).expect("run bounds come from valid chars"),
                ));
                run = None;
            }
            (None, true) => run = Some((cp, cp)),
            (None, false) => {}
        }
    }
    if let Some(r) = run {
        out.push((
            char::from_u32(r.0).expect("run bounds come from valid chars"),
            char::from_u32(r.1).expect("run bounds come from valid chars"),
        ));
    }
    out
}

const RANGE_MEMO_ENTRIES: usize = 64;
const RANGE_MEMO_BYTES: usize = 512 * 1024;

type RangeMemoEntry = (Rc<[(char, char)]>, usize);

#[derive(Default)]
struct RangeMemo {
    entries: FastHashMap<Rc<CharClass>, RangeMemoEntry>,
    order: VecDeque<Rc<CharClass>>,
    bytes: usize,
}

impl RangeMemo {
    fn insert(&mut self, class: &CharClass, ranges: Rc<[(char, char)]>) {
        let bytes = class_storage(class).saturating_add(mem::size_of_val(ranges.as_ref()));
        if bytes > RANGE_MEMO_BYTES {
            return;
        }
        while self.entries.len() >= RANGE_MEMO_ENTRIES || self.bytes + bytes > RANGE_MEMO_BYTES {
            let oldest = self
                .order
                .pop_front()
                .expect("nonempty memo exceeds capacity");
            let (_, removed) = self
                .entries
                .remove(&oldest)
                .expect("memo order tracks entries");
            self.bytes -= removed;
        }
        let key = Rc::new(class.clone());
        self.order.push_back(Rc::clone(&key));
        self.entries.insert(key, (ranges, bytes));
        self.bytes += bytes;
    }
}

fn class_storage(class: &CharClass) -> usize {
    fn builtin_storage(builtin: &crate::char_class::Builtin) -> usize {
        use crate::char_class::Builtin;
        match builtin {
            Builtin::UnicodeCategory(name) | Builtin::NotUnicodeCategory(name) => name.len(),
            Builtin::CharRanges(ranges) | Builtin::NotCharRanges(ranges) => {
                mem::size_of_val(ranges.as_slice())
            }
            Builtin::CaseFolded { inner, .. } => {
                size_of::<Builtin>().saturating_add(builtin_storage(inner))
            }
            _ => 0,
        }
    }
    let mut bytes = size_of::<CharClass>()
        .saturating_add(mem::size_of_val(class.items.as_slice()))
        .saturating_add(mem::size_of_val(class.ops.as_slice()));
    for item in &class.items {
        if let ClassItem::Builtin(builtin) = item {
            bytes = bytes.saturating_add(builtin_storage(builtin));
        }
    }
    for (_, operand) in &class.ops {
        bytes = bytes.saturating_add(class_storage(operand).saturating_sub(size_of::<CharClass>()));
    }
    bytes
}

thread_local! {
    /// Memo for [`class_ranges`], keyed by the class itself.
    ///
    static RANGE_MEMO: std::cell::RefCell<RangeMemo> = std::cell::RefCell::new(RangeMemo::default());
    #[cfg(test)]
    static SWEEP_COUNT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The character below `c`, or `None` if there is none.
///
/// Scalar values are not contiguous: the surrogates are a hole in the middle of
/// them. Stepping with plain arithmetic lands in the hole and `char::from_u32`
/// answers `None`, which a caller reading it as "there is nothing below `c`"
/// turns into a silently missing range -- `[^\u{E000}]` would stop matching
/// every character below the hole. Neither end is a special case worth
/// discovering twice, so both live here.
fn char_before(c: char) -> Option<char> {
    let below = (c as u32).checked_sub(1)?;
    let below = if below == 0xDFFF { 0xD7FF } else { below };
    char::from_u32(below)
}

/// The character above `c`, or `None` if there is none.
fn char_after(c: char) -> Option<char> {
    let above = c as u32 + 1;
    let above = if above == 0xD800 { 0xE000 } else { above };
    char::from_u32(above)
}

/// The order in which a character's bytes must be laid down.
///
/// Fragments are built backwards from their continuation, so the state pushed
/// last is the one entered first. A forward automaton therefore lays the bytes
/// down back to front to consume them front to back; a reversed one does the
/// opposite, because the stream will hand it the character's last byte first.
fn encoding_order<T: Copy>(items: &[T], reversed: bool) -> impl Iterator<Item = T> + '_ {
    (0..items.len()).map(move |index| {
        items[if reversed {
            index
        } else {
            items.len() - index - 1
        }]
    })
}

pub(crate) fn class_ranges(cc: &CharClass) -> Rc<[(char, char)]> {
    if let Some(ranges) = structural_class_ranges(cc) {
        return ranges.into();
    }
    RANGE_MEMO.with(|m| {
        if let Some((ranges, _)) = m.borrow().entries.get(cc) {
            return Rc::clone(ranges);
        }
        let ranges: Rc<[(char, char)]> = sweep_class_ranges(cc).into();
        m.borrow_mut().insert(cc, Rc::clone(&ranges));
        ranges
    })
}

fn root_has_boundary(node: &Node) -> bool {
    match node {
        Node::Boundary(_) => true,
        Node::Concatenate(children) | Node::Alternate(children) => {
            children.iter().any(root_has_boundary)
        }
        Node::Loop { child, .. }
        | Node::Capture { child, .. }
        | Node::Atomic(child)
        | Node::Lookaround { child, .. } => root_has_boundary(child),
        Node::BackreferenceConditional { yes, no, .. } => {
            root_has_boundary(yes) || root_has_boundary(no)
        }
        Node::ExpressionConditional { cond, yes, no } => {
            root_has_boundary(cond) || root_has_boundary(yes) || root_has_boundary(no)
        }
        _ => false,
    }
}

fn class_contains_all_non_ascii(cc: &CharClass) -> bool {
    let mut covered = 0x80u32;
    for &(lo, hi) in class_ranges(cc).iter() {
        let lo = u32::from(lo);
        let hi = u32::from(hi);
        if hi < covered {
            continue;
        }
        if lo > covered {
            return false;
        }
        covered = hi.saturating_add(1);
        if covered == 0xD800 {
            covered = 0xE000;
        }
        if covered > 0x10_FFFF {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fallback_memo_reuses_ranges_and_evicts_oldest_keys() {
        let mut class = CharClass::empty();
        class.push_range('a', 'z');
        let mut excluded = CharClass::empty();
        excluded.push_range('a', 'a');
        class
            .ops
            .push((crate::char_class::SetOp::Difference, excluded));
        RANGE_MEMO.with(|memo| *memo.borrow_mut() = RangeMemo::default());
        SWEEP_COUNT.with(|count| count.set(0));
        let first = class_ranges(&class);
        let second = class_ranges(&class);
        assert!(Rc::ptr_eq(&first, &second));
        assert_eq!(first.as_ref(), &[('b', 'z')]);
        SWEEP_COUNT.with(|count| assert_eq!(count.get(), 1));

        let mut memo = RangeMemo::default();
        for codepoint in 0..=RANGE_MEMO_ENTRIES {
            let mut key = CharClass::empty();
            let character = char::from_u32(codepoint as u32).unwrap();
            key.push_range(character, character);
            memo.insert(&key, Rc::from([(character, character)]));
        }
        assert_eq!(memo.entries.len(), RANGE_MEMO_ENTRIES);
        assert!(memo.bytes <= RANGE_MEMO_BYTES);
        let mut evicted = CharClass::empty();
        evicted.push_range('\0', '\0');
        assert!(!memo.entries.contains_key(&evicted));
        let oversized: Rc<[(char, char)]> =
            vec![('\0', 'z'); RANGE_MEMO_BYTES / size_of::<(char, char)>()].into();
        memo.insert(&evicted, oversized);
        assert!(!memo.entries.contains_key(&evicted));
        assert_eq!(memo.entries.len(), RANGE_MEMO_ENTRIES);
    }

    #[test]
    fn nullable_replay_marks_only_epsilon_returns_through_nested_loops() {
        let parsed = crate::parser::parse_with(
            r"(?:(a?)(?:(b?))*)*",
            crate::regex_options::RegexOptions::NONE,
            b'\n',
            crate::dialect::Dialect::Pcre.profile(),
        )
        .unwrap();
        let nfa = build(&parsed.root, b'\n', false, false, false, true).unwrap();
        let replayed: Vec<_> = nfa
            .states
            .iter()
            .zip(&nfa.zero_progress_replays)
            .filter_map(|(state, replay)| {
                replay.and_then(|_| match state {
                    State::Save(slot, _) => Some(*slot),
                    _ => None,
                })
            })
            .collect();
        assert!(replayed.contains(&2));
        assert!(replayed.contains(&3));
        assert!(replayed.contains(&4));
        assert!(replayed.contains(&5));
        for (state, replay) in nfa.states.iter().zip(&nfa.zero_progress_replays) {
            assert!(replay.is_none() || matches!(state, State::Save(..)));
        }
    }

    #[test]
    fn explicit_ranges_never_sweep_unicode() {
        let mut class = CharClass::empty();
        class.push_range('a', 'z');
        class.push_range('0', '9');
        class.push_range('m', 'q');

        SWEEP_COUNT.with(|count| count.set(0));
        assert_eq!(class_ranges(&class).as_ref(), &[('0', '9'), ('a', 'z')]);
        SWEEP_COUNT.with(|count| assert_eq!(count.get(), 0));

        class.negated = true;
        let structural = class_ranges(&class);
        let swept = sweep_class_ranges(&class);
        assert_eq!(structural.as_ref(), swept.as_slice());
        SWEEP_COUNT.with(|count| assert_eq!(count.get(), 1));
    }

    #[test]
    fn builtin_ranges_never_use_per_class_membership_sweeps() {
        for builtin in [
            crate::char_class::Builtin::Digit,
            crate::char_class::Builtin::NotDigit,
            crate::char_class::Builtin::Word,
            crate::char_class::Builtin::NotWord,
            crate::char_class::Builtin::Space,
            crate::char_class::Builtin::NotSpace,
            crate::char_class::Builtin::PythonWord,
            crate::char_class::Builtin::PythonSpace,
            crate::char_class::Builtin::DotNetWord,
            crate::char_class::Builtin::UnicodeCategory("L".to_owned()),
            crate::char_class::Builtin::NotUnicodeCategory("Nd".to_owned()),
        ] {
            let class = CharClass {
                negated: false,
                items: vec![ClassItem::Builtin(builtin)],
                ops: Vec::new(),
            };
            SWEEP_COUNT.with(|count| count.set(0));
            let structural = class_ranges(&class);
            SWEEP_COUNT.with(|count| assert_eq!(count.get(), 0));
            assert_eq!(structural.as_ref(), sweep_class_ranges(&class).as_slice());
            SWEEP_COUNT.with(|count| assert_eq!(count.get(), 1));
        }
    }

    #[test]
    fn generated_category_runs_match_the_unicode_dependency() {
        static RUNS: &[(char, char, u32)] = include!("category_ranges.rs");
        let mut run = 0;
        for codepoint in 0..=char::MAX as u32 {
            let Some(character) = char::from_u32(codepoint) else {
                continue;
            };
            while character > RUNS[run].1 {
                run += 1;
            }
            let (lo, hi, bit) = RUNS[run];
            assert!(
                (lo..=hi).contains(&character),
                "U+{codepoint:04X} is absent from the generated category runs"
            );
            let actual = 1
                << crate::general_category::category_bit(
                    unicode_general_category::get_general_category(character),
                );
            assert_eq!(
                bit, actual,
                "U+{codepoint:04X} changed general category; regenerate category_ranges.rs"
            );
        }
    }
}
