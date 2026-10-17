//! Regex node tree (AST).

use crate::char_class::{CharClass, ClassItem};

/// Special unbounded maximum for loops (`*`, `+`, `{n,}`).
pub(crate) const INFINITE: u32 = u32::MAX;

/// Greediness of a loop / quantifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LoopKind {
    /// Greedy: match as much as possible, backtrack on failure (`a*`).
    Greedy,
    /// Lazy: match as little as possible, expand on failure (`a*?`).
    Lazy,
    /// Atomic / possessive: match greedily with no backtracking (`(?>a*)`, `a*+`).
    Atomic,
}

/// A single-character-matching unit that a specialized loop iterates over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SingleUnit {
    /// A specific character.
    One(char),
    /// Anything other than a specific character.
    Notone(char),
    /// A character class.
    Set(CharClass),
}

/// A word-boundary style assertion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BoundaryKind {
    /// `\b`
    Boundary,
    /// `\B`
    NonBoundary,
    /// `\b` in ECMAScript mode.
    EcmaBoundary,
    /// `\B` in ECMAScript mode.
    NonEcmaBoundary,
    /// `\b` using Python's `\w` set.
    PythonBoundary,
    /// `\B` using Python's `\w` set.
    NonPythonBoundary,
    /// Python 3.12 `\B` with ASCII words, excluding empty input.
    NonPythonAsciiBoundary,
    /// `\b` using .NET's `\w` set.
    DotNetBoundary,
    /// `\B` using .NET's `\w` set.
    NonDotNetBoundary,
    /// `\b` under Java's rule, which is ASCII plus combining marks.
    JavaBoundary,
    /// `\B` under Java's rule.
    NonJavaBoundary,
    /// `\<` — the start of a word.
    WordStart,
    /// `\>` — the end of a word.
    WordEnd,
    /// `\<` with Unicode disabled.
    AsciiWordStart,
    /// `\>` with Unicode disabled.
    AsciiWordEnd,
}

/// A positional anchor assertion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AnchorKind {
    /// Beginning of line (`^` in multiline mode).
    Bol,
    /// End of line (`$` in multiline mode).
    Eol,
    /// Beginning of line in CRLF mode (`^` with multiline + crlf).
    BolCrlf,
    /// End of line in CRLF mode (`$` with multiline + crlf).
    EolCrlf,
    /// Beginning of line where the dialect ends lines at any of a set of
    /// characters rather than at one byte (`^` with multiline in JavaScript or
    /// Java).
    BolAny {
        /// The dialect's line terminators.
        set: &'static [char],
        /// Whether `\r\n` counts as one terminator rather than two, so the
        /// position between them is not a line start.
        pair_crlf: bool,
        /// Whether the end of the input is a line start. Java says no; see
        /// [`DialectProfile::caret_at_end_of_input`](crate::DialectProfile::caret_at_end_of_input).
        at_end: bool,
    },
    /// End of line for a dialect with a set of line terminators.
    EolAny {
        /// The dialect's line terminators.
        set: &'static [char],
        /// Whether `\r\n` counts as one terminator, so the position between
        /// them is not a line end.
        pair_crlf: bool,
    },
    /// `\Z` (or `$` outside multiline) for a dialect with a set of line
    /// terminators.
    EndZAny(&'static [char]),
    /// Beginning of string (`\A`, or `^` outside multiline).
    Beginning,
    /// Start of the previous match (`\G`).
    Start,
    /// End of string or before a final newline (`\Z`, or `$` outside multiline).
    EndZ,
    /// End of string only (`\z`).
    End,
}

/// A node in the regex tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Node {
    /// Matches the empty string.
    Empty,
    /// Always fails (e.g. `(?!)`).
    Nothing,

    /// A specific character.
    One(char),
    /// Anything other than a specific character.
    Notone(char),
    /// A character class.
    Set(CharClass),
    /// A run of two or more specific characters (`abc`).
    Multi(String),

    /// A loop over a single-character unit (`a*`, `[a-z]+?`, `(?>\d{2,5})`).
    SingleLoop {
        /// The per-iteration unit.
        unit: SingleUnit,
        /// Minimum iterations.
        min: u32,
        /// Maximum iterations ([`INFINITE`] for unbounded).
        max: u32,
        /// Greediness.
        kind: LoopKind,
    },

    /// A word-boundary assertion.
    Boundary(BoundaryKind),
    /// A positional anchor.
    Anchor(AnchorKind),

    /// A backreference to a previously captured group (`\1`, `\k<name>`).
    Backreference {
        /// The captured group number.
        index: u32,
        /// Whether the comparison is case-insensitive.
        ignore_case: bool,
    },

    /// A call to capture group `index` as a subroutine (`(?2)`, `\g<2>`).
    ///
    /// The called group's subexpression is re-matched at the current position.
    /// The call is **atomic** — once it has matched it is never re-entered —
    /// and every capture slot it writes is restored when it returns, which is
    /// what PCRE2 and Perl both do. See
    /// [`DialectProfile::subroutine_calls`](crate::DialectProfile::subroutine_calls).
    SubroutineCall {
        /// The called group's 1-based capture number.
        index: u32,
    },

    /// `\K`: reset the **reported** start of the overall match to this
    /// position, without giving back the text consumed before it.
    ///
    /// Zero width, and unlike an anchor it can never fail; what it does is
    /// write the reported start into a capture slot, to be rolled back if the
    /// branch it sits in is later abandoned.
    MatchStartReset,

    /// A concatenation / sequence of nodes.
    Concatenate(Vec<Self>),
    /// An alternation between branches (`a|b|c`).
    Alternate(Vec<Self>),

    /// A loop around an arbitrary subexpression (`(ab|cd)*`).
    Loop {
        /// The looped subexpression.
        child: Box<Self>,
        /// Minimum iterations.
        min: u32,
        /// Maximum iterations ([`INFINITE`] for unbounded).
        max: u32,
        /// Greediness.
        kind: LoopKind,
    },

    /// A capturing group.
    Capture {
        /// 1-based capture number.
        number: u32,
        /// The optional group name.
        name: Option<String>,
        /// The captured subexpression.
        child: Box<Self>,
    },

    /// An atomic (non-backtracking) group (`(?>...)`).
    Atomic(Box<Self>),

    /// A lookaround assertion.
    Lookaround {
        /// Whether this is a negative assertion (`(?!...)` / `(?<!...)`).
        negative: bool,
        /// Whether this looks behind (`(?<=...)` / `(?<!...)`).
        behind: bool,
        /// The asserted subexpression.
        child: Box<Self>,
    },

    /// A backreference conditional (`(?(1)yes|no)`).
    BackreferenceConditional {
        /// The referenced capture group number.
        index: u32,
        /// Branch used when the group matched.
        yes: Box<Self>,
        /// Branch used when the group did not match.
        no: Box<Self>,
    },

    /// An expression conditional (`(?(cond)yes|no)`).
    ExpressionConditional {
        /// The condition, evaluated as a positive lookahead.
        cond: Box<Self>,
        /// Branch used when the condition matched.
        yes: Box<Self>,
        /// Branch used when the condition did not match.
        no: Box<Self>,
    },
}

impl Node {
    /// Collect the numbers of every capturing group in this subexpression,
    /// including those nested inside loops, lookarounds and conditionals.
    ///
    /// Used by lookaround codegen: a lookaround's inner captures are visible
    /// after a *successful* assertion, but must be rolled back if the enclosing
    /// branch later fails. The per-group restore in `emit_capture` cannot do
    /// that on its own, because inside an assertion the group's continuation is
    /// the assertion's `accept`, which always succeeds.
    pub(crate) fn capture_numbers(&self, out: &mut Vec<u32>) {
        match self {
            Self::Capture { number, child, .. } => {
                out.push(*number);
                child.capture_numbers(out);
            }
            Self::Concatenate(v) | Self::Alternate(v) => {
                for n in v {
                    n.capture_numbers(out);
                }
            }
            Self::Loop { child, .. } | Self::Atomic(child) | Self::Lookaround { child, .. } => {
                child.capture_numbers(out);
            }
            Self::BackreferenceConditional { yes, no, .. } => {
                yes.capture_numbers(out);
                no.capture_numbers(out);
            }
            Self::ExpressionConditional { cond, yes, no } => {
                cond.capture_numbers(out);
                yes.capture_numbers(out);
                no.capture_numbers(out);
            }
            // Leaves: nothing can capture inside them.
            Self::Empty
            | Self::Nothing
            | Self::One(_)
            | Self::Notone(_)
            | Self::Set(_)
            | Self::Multi(_)
            | Self::SingleLoop { .. }
            | Self::Boundary(_)
            | Self::Anchor(_)
            | Self::MatchStartReset
            // A subroutine call restores every slot it wrote before it
            // returns, so nothing it touches is live at its call site.
            | Self::SubroutineCall { .. }
            | Self::Backreference { .. } => {}
        }
    }

    /// Whether failure memoization is sound for this subexpression.
    ///
    /// Memoization records that a matcher function failed at a position and
    /// trusts that answer forever after. That is only valid when a function's
    /// result is a pure function of its position — which holds for every
    /// construct here except the two that consult the capture slots to decide
    /// what to do. A backreference matches whatever text a group captured, and a
    /// backreference conditional branches on whether it participated; both can
    /// answer differently at the same position on a later attempt, so a recorded
    /// failure would be a lie. Neither is expressible in the dialects that most
    /// need memoization, so this rejects rather than trying to be clever.
    pub(crate) fn memo_safe(&self) -> bool {
        match self {
            // A subroutine call consults its own recursion-guard slot, so the
            // same call at the same position answers differently at different
            // depths -- exactly the dependence on state outside `(vertex, pos)`
            // that memoization assumes away.
            Self::Backreference { .. }
            | Self::BackreferenceConditional { .. }
            | Self::SubroutineCall { .. } => false,
            Self::Concatenate(v) | Self::Alternate(v) => v.iter().all(Self::memo_safe),
            Self::Capture { child, .. }
            | Self::Loop { child, .. }
            | Self::Atomic(child)
            | Self::Lookaround { child, .. } => child.memo_safe(),
            Self::ExpressionConditional { cond, yes, no } => {
                cond.memo_safe() && yes.memo_safe() && no.memo_safe()
            }
            Self::Empty
            | Self::Nothing
            | Self::One(_)
            | Self::Notone(_)
            | Self::Set(_)
            | Self::Multi(_)
            | Self::SingleLoop { .. }
            | Self::Boundary(_)
            | Self::MatchStartReset
            | Self::Anchor(_) => true,
        }
    }

    /// The number of capturing groups inside this subexpression that take part
    /// in **every** match of it, or `None` if that count varies between matches.
    ///
    /// Backs `Regex::static_captures_len`, and follows the `regex` crate's
    /// definition: a group counts only when it is guaranteed to participate, so
    /// `(a)|(b)` is `Some(1)` (one group either way) while `(a)|b` and `(b)*`
    /// are `None`. The whole-match group is not counted here; the caller adds it.
    pub(crate) fn static_capture_count(&self) -> Option<u32> {
        match self {
            Self::Capture { child, .. } => Some(child.static_capture_count()? + 1),

            Self::Concatenate(v) => {
                let mut total = 0u32;
                for n in v {
                    total = total.saturating_add(n.static_capture_count()?);
                }
                Some(total)
            }

            // Every branch must contribute the same count, or the number of
            // participating groups depends on which branch matched.
            Self::Alternate(v) => {
                let mut it = v.iter().map(Self::static_capture_count);
                let first = it.next().unwrap_or(Some(0))?;
                for n in it {
                    if n? != first {
                        return None;
                    }
                }
                Some(first)
            }

            Self::Loop {
                child, min, max, ..
            } => {
                let inner = child.static_capture_count()?;
                // A body with no groups, or one that can never run, is invariant
                // whatever the iteration count. Otherwise the groups participate
                // only if at least one iteration is guaranteed.
                if inner == 0 || *max == 0 {
                    Some(0)
                } else if *min >= 1 {
                    Some(inner)
                } else {
                    None
                }
            }

            Self::Atomic(child) => child.static_capture_count(),

            // A positive assertion must match, so its groups always participate
            // (and are published, as Perl/PCRE/Python do). A negative one
            // succeeds precisely when its body failed, so its groups never are.
            Self::Lookaround {
                negative, child, ..
            } => {
                if *negative {
                    Some(0)
                } else {
                    child.static_capture_count()
                }
            }

            // Conditionals pick a branch at match time, and the expression form
            // additionally publishes the condition's groups only on the `yes`
            // path. Treat them as invariant only when no groups are involved.
            Self::BackreferenceConditional { yes, no, .. } => {
                (yes.static_capture_count()? == 0 && no.static_capture_count()? == 0).then_some(0)
            }
            Self::ExpressionConditional { cond, yes, no } => (cond.static_capture_count()? == 0
                && yes.static_capture_count()? == 0
                && no.static_capture_count()? == 0)
                .then_some(0),

            // Leaves contain no groups. `Nothing` never matches, so any answer is
            // vacuous; zero keeps it from poisoning an enclosing alternation.
            Self::Empty
            | Self::Nothing
            | Self::One(_)
            | Self::Notone(_)
            | Self::Set(_)
            | Self::Multi(_)
            | Self::SingleLoop { .. }
            | Self::Boundary(_)
            | Self::Anchor(_)
            | Self::MatchStartReset
            // Whatever the call captured is restored when it returns, so no
            // group it names participates in the reported result.
            | Self::SubroutineCall { .. }
            | Self::Backreference { .. } => Some(0),
        }
    }

    /// The number of *characters* this subexpression can match, as an
    /// inclusive `(min, max)` range, with [`INFINITE`] for an unbounded
    /// maximum.
    ///
    /// Used to police the per-dialect lookbehind width limits. The answer is
    /// conservative in the direction that matters: anything whose width cannot
    /// be determined statically reports an unbounded maximum, so it is
    /// rejected by the dialects that demand a known width rather than being
    /// silently accepted.
    ///
    /// Counting characters rather than bytes is deliberate: lookbehind width
    /// limits are described in characters by every engine that imposes one.
    pub(crate) fn width(&self) -> (u32, u32) {
        /// Saturating so that a pathological `{65535}{65535}` nest reports
        /// "unbounded" instead of wrapping around to a small width.
        fn mul(a: u32, b: u32) -> u32 {
            if a == INFINITE || b == INFINITE {
                if a == 0 || b == 0 { 0 } else { INFINITE }
            } else {
                a.saturating_mul(b)
            }
        }
        fn add(a: u32, b: u32) -> u32 {
            if a == INFINITE || b == INFINITE {
                INFINITE
            } else {
                a.saturating_add(b)
            }
        }

        match self {
            // Zero-width. A nested lookaround asserts without consuming, so it
            // contributes nothing to the enclosing lookbehind's width.
            Self::Empty
            | Self::Nothing
            | Self::Boundary(_)
            | Self::Anchor(_)
            | Self::MatchStartReset
            | Self::Lookaround { .. } => (0, 0),

            Self::One(_) | Self::Notone(_) | Self::Set(_) => (1, 1),
            Self::Multi(s) => {
                let n = u32::try_from(s.chars().count()).unwrap_or(INFINITE);
                (n, n)
            }

            Self::SingleLoop { min, max, .. } => (*min, *max),
            Self::Loop {
                child, min, max, ..
            } => {
                let (cmin, cmax) = child.width();
                (mul(cmin, *min), mul(cmax, *max))
            }

            Self::Capture { child, .. } | Self::Atomic(child) => child.width(),

            Self::Concatenate(nodes) => nodes.iter().fold((0, 0), |(lo, hi), n| {
                let (a, b) = n.width();
                (add(lo, a), add(hi, b))
            }),

            Self::Alternate(branches) => branches
                .iter()
                .map(Self::width)
                .reduce(|(lo, hi), (a, b)| (lo.min(a), hi.max(b)))
                .unwrap_or((0, 0)),

            // The width of a backreference is whatever the referenced group
            // captured, which is not known until match time. A subroutine call
            // may recurse, so its width is bounded by the subject rather than
            // by the pattern.
            Self::Backreference { .. } | Self::SubroutineCall { .. } => (0, INFINITE),

            // The condition is evaluated as a zero-width assertion, so only the
            // branches contribute.
            Self::BackreferenceConditional { yes, no, .. }
            | Self::ExpressionConditional { yes, no, .. } => {
                let (ylo, yhi) = yes.width();
                let (nlo, nhi) = no.width();
                (ylo.min(nlo), yhi.max(nhi))
            }
        }
    }

    /// The widest UTF-8 encoding, in bytes, of any character this subexpression
    /// can consume; `1` for one that consumes none.
    ///
    /// [`Self::width`] counts characters, but a push matcher's window is bytes,
    /// so something has to convert. The flat "assume four" that conversion used
    /// to make inflates an all-ASCII pattern's window four-fold, and the window
    /// is the matcher's entire memory footprint.
    ///
    /// **Over-estimates, never under-estimates.** Under-retaining is a missed
    /// match at a block boundary, not a slow one, so every construct whose
    /// membership is not enumerable here answers 4. Call this on the *reduced*
    /// tree: case folding and `\p{...}` resolution both widen what a class can
    /// match, and a width taken before either and used after would be wrong.
    pub(crate) fn max_char_bytes(&self) -> usize {
        fn unit_bytes(unit: &SingleUnit) -> usize {
            match unit {
                SingleUnit::One(c) => c.len_utf8(),
                // The complement of one character is every other character.
                SingleUnit::Notone(_) => 4,
                SingleUnit::Set(cc) => cc.max_char_bytes(),
            }
        }

        match self {
            // Consume nothing, so they constrain nothing.
            Self::Empty
            | Self::Nothing
            | Self::Boundary(_)
            | Self::Anchor(_)
            | Self::MatchStartReset => 1,

            // A lookaround consumes nothing, but the characters it inspects are
            // characters in the haystack that the window has to hold -- and for
            // a lookbehind they are exactly the ones `max_lookbehind` counts.
            Self::Lookaround { child, .. } => child.max_char_bytes(),

            Self::One(c) => c.len_utf8(),
            Self::Notone(_) => 4,
            Self::Set(cc) => cc.max_char_bytes(),
            Self::Multi(s) => s.chars().map(char::len_utf8).max().unwrap_or(1),
            Self::SingleLoop { unit, .. } => unit_bytes(unit),

            Self::Capture { child, .. } | Self::Atomic(child) | Self::Loop { child, .. } => {
                child.max_char_bytes()
            }

            Self::Concatenate(nodes) | Self::Alternate(nodes) => {
                nodes.iter().map(Self::max_char_bytes).max().unwrap_or(1)
            }

            // A backreference replays text some group captured, so it is bounded
            // by the rest of the pattern -- but only the *whole tree's* maximum
            // sees that group, and a subtree's does not. Answer 4 rather than
            // depend on where this is called from.
            // A subroutine call re-matches a group defined elsewhere in the
            // tree, which this subtree cannot see, for the same reason.
            Self::Backreference { .. } | Self::SubroutineCall { .. } => 4,

            Self::BackreferenceConditional { yes, no, .. }
            | Self::ExpressionConditional { yes, no, .. } => {
                yes.max_char_bytes().max(no.max_char_bytes())
            }
        }
    }

    /// Maximum characters this node can require to the *left* of the position it
    /// is evaluated at.
    ///
    /// This is not the same quantity as [`Self::width`], and push matching needs both:
    /// `width` says how far a match extends forward, this says how much already-
    /// consumed input has to still be around for the assertions to be decidable.
    /// A lookbehind nested inside another lookbehind reaches further left than
    /// either alone, so the widths add.
    ///
    /// Deliberately conservative in both places it could be tightened: a
    /// lookbehind inside a lookahead is counted at full width even though the
    /// lookahead has already moved right, and a lookaround's own width is added
    /// rather than maximized. Over-retaining costs memory; under-retaining is a
    /// wrong answer.
    pub(crate) fn max_lookbehind(&self) -> u32 {
        fn add(a: u32, b: u32) -> u32 {
            if a == INFINITE || b == INFINITE {
                INFINITE
            } else {
                a.saturating_add(b)
            }
        }
        match self {
            Self::Lookaround { behind, child, .. } => {
                let inner = child.max_lookbehind();
                if *behind {
                    add(child.width().1, inner)
                } else {
                    inner
                }
            }
            Self::Concatenate(v) | Self::Alternate(v) => {
                v.iter().map(Self::max_lookbehind).max().unwrap_or(0)
            }
            Self::Capture { child, .. } | Self::Atomic(child) | Self::Loop { child, .. } => {
                child.max_lookbehind()
            }
            Self::BackreferenceConditional { yes, no, .. } => {
                yes.max_lookbehind().max(no.max_lookbehind())
            }
            Self::ExpressionConditional { cond, yes, no } => cond
                .max_lookbehind()
                .max(yes.max_lookbehind())
                .max(no.max_lookbehind()),
            _ => 0,
        }
    }

    /// Maximum characters this node can require to the *right* of the position
    /// its match ends at.
    ///
    /// The mirror of [`Self::max_lookbehind`], and push matching needs it for
    /// the same reason: [`Self::width`] counts what a match *consumes*, and a
    /// lookahead reads past that without consuming, so a window sized from
    /// `width` alone can discard input a still-undecided match will need. The
    /// failure mode is a silently missed match at a block boundary.
    pub(crate) fn max_lookahead(&self) -> u32 {
        fn add(a: u32, b: u32) -> u32 {
            if a == INFINITE || b == INFINITE {
                INFINITE
            } else {
                a.saturating_add(b)
            }
        }
        match self {
            Self::Lookaround {
                behind: false,
                child,
                ..
            } => add(child.width().1, child.max_lookahead()),
            Self::Lookaround { child, .. } => child.max_lookahead(),
            Self::Concatenate(v) | Self::Alternate(v) => {
                v.iter().map(Self::max_lookahead).max().unwrap_or(0)
            }
            Self::Capture { child, .. } | Self::Atomic(child) | Self::Loop { child, .. } => {
                child.max_lookahead()
            }
            Self::BackreferenceConditional { yes, no, .. } => {
                yes.max_lookahead().max(no.max_lookahead())
            }
            Self::ExpressionConditional { cond, yes, no } => cond
                .max_lookahead()
                .max(yes.max_lookahead())
                .max(no.max_lookahead()),
            _ => 0,
        }
    }

    /// Describe the first subexpression that makes this node's width unbounded,
    /// for a compile error that names what to change rather than just refusing.
    ///
    /// Returns `None` when the width is finite.
    pub(crate) fn describe_unbounded(&self) -> Option<String> {
        if self.width().1 != INFINITE {
            return None;
        }
        match self {
            Self::Backreference { .. } => Some(
                "a backreference, whose length is whatever the referenced group captured and so is not known until match time"
                    .to_string(),
            ),
            Self::SubroutineCall { index } => Some(format!(
                "the subroutine call `(?{index})`, which re-matches a group that may itself recurse, so its length is not known until match time"
            )),
            Self::SingleLoop { max, .. } | Self::Loop { max, .. } if *max == INFINITE => Some(
                "an unbounded quantifier (`*`, `+`, or `{n,}`); give it an upper bound such as `{0,64}` to make the match width statically known"
                    .to_string(),
            ),
            Self::Loop { child, .. } => child.describe_unbounded(),
            Self::Capture { child, .. } | Self::Atomic(child) => child.describe_unbounded(),
            Self::Concatenate(v) | Self::Alternate(v) => {
                v.iter().find_map(Self::describe_unbounded)
            }
            Self::BackreferenceConditional { yes, no, .. } => {
                yes.describe_unbounded().or_else(|| no.describe_unbounded())
            }
            Self::ExpressionConditional { yes, no, .. } => {
                yes.describe_unbounded().or_else(|| no.describe_unbounded())
            }
            _ => None,
        }
    }

    /// Convenience: wrap a list of nodes into a concatenation, collapsing trivial cases.
    pub(crate) fn concat(mut nodes: Vec<Self>) -> Self {
        nodes.retain(|n| !matches!(n, Self::Empty));
        match nodes.len() {
            0 => Self::Empty,
            1 => nodes.pop().unwrap(),
            _ => Self::Concatenate(nodes),
        }
    }

    /// Convenience: wrap a list of branches into an alternation, collapsing trivial cases.
    pub(crate) fn alternate(mut nodes: Vec<Self>) -> Self {
        match nodes.len() {
            0 => Self::Nothing,
            1 => nodes.pop().unwrap(),
            _ => Self::Alternate(nodes),
        }
    }

    /// Whether reductions can treat this node as atomic without changing
    /// surrounding-loop behavior.
    pub(crate) fn is_atomic_by_nature(&self) -> bool {
        matches!(
            self,
            Self::One(_)
                | Self::Notone(_)
                | Self::Set(_)
                | Self::Multi(_)
                | Self::Empty
                | Self::Nothing
                | Self::Boundary(_)
                | Self::Anchor(_)
                | Self::Atomic(_)
                | Self::Lookaround { .. }
        )
    }
}

/// Build a node from a character class, collapsing to `One`/`Notone` where possible.
///
/// Both the parser and the reducer need this; leaving them each a copy let them
/// drift over which shapes collapse.
pub(crate) fn set_node(cc: CharClass) -> Node {
    if let Some(c) = cc.as_single_char() {
        return Node::One(c);
    }
    // `[^x]` with a single literal becomes Notone.
    if cc.negated
        && !cc.has_ops()
        && cc.items.len() == 1
        && let ClassItem::Range(lo, hi) = &cc.items[0]
        && lo == hi
    {
        return Node::Notone(*lo);
    }
    Node::Set(cc)
}

#[cfg(test)]
mod tests {
    use super::Node;

    #[test]
    fn concat_collapses_trivial_cases() {
        // Empty input collapses to `Empty`.
        assert_eq!(Node::concat(vec![]), Node::Empty);
        // `Empty` children are dropped before counting.
        assert_eq!(Node::concat(vec![Node::Empty, Node::Empty]), Node::Empty);
        // A single remaining child is unwrapped.
        assert_eq!(Node::concat(vec![Node::One('a')]), Node::One('a'));
        assert_eq!(
            Node::concat(vec![Node::Empty, Node::One('a')]),
            Node::One('a')
        );
        // Two or more become a `Concatenate`.
        assert_eq!(
            Node::concat(vec![Node::One('a'), Node::One('b')]),
            Node::Concatenate(vec![Node::One('a'), Node::One('b')])
        );
    }

    #[test]
    fn alternate_collapses_trivial_cases() {
        assert_eq!(Node::alternate(vec![]), Node::Nothing);
        assert_eq!(Node::alternate(vec![Node::One('a')]), Node::One('a'));
        assert_eq!(
            Node::alternate(vec![Node::One('a'), Node::One('b')]),
            Node::Alternate(vec![Node::One('a'), Node::One('b')])
        );
    }

    #[test]
    fn is_atomic_by_nature_classifies_nodes() {
        // Single-unit / zero-width nodes are atomic by nature.
        assert!(Node::Empty.is_atomic_by_nature());
        assert!(Node::Nothing.is_atomic_by_nature());
        assert!(Node::One('a').is_atomic_by_nature());
        // Composite nodes are not.
        assert!(!Node::Concatenate(vec![Node::One('a'), Node::One('b')]).is_atomic_by_nature());
        assert!(!Node::Alternate(vec![Node::One('a'), Node::One('b')]).is_atomic_by_nature());
    }
}
