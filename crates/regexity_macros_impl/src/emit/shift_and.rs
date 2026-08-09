//! Planning the bit-parallel Shift-And pass a literal-poor `RegexSet` uses.
//!
//! A set of *k* components with no usable literal prefilter scans the haystack
//! *k* times, once per emitted matcher. Components that are a plain sequence of
//! ASCII character classes can instead be packed into one machine word and
//! answered in a single pass; see `regexity::helpers::shift_and` for the
//! simulation itself.
//!
//! This module decides which components qualify and lays out their bits. It is
//! deliberately narrow: anything with alternation, unbounded repetition, an
//! assertion or a backreference is left to its own matcher. The value is in the
//! shapes that already appear in a literal-poor set -- `\d{9}`, `[A-Z]{12}`,
//! `\s{20}`.
//!
//! A position whose class reaches beyond ASCII is still packable for a `str`
//! set. Its ASCII members go in `B` as usual and its non-ASCII members are
//! answered by a generated `fn(char) -> u64`, with the simulation stepping one
//! decoded character at a time. Byte sets keep the ASCII-only restriction: a
//! `[u8]` haystack has no character boundaries to step over.

use crate::ast::{AnchorKind, Node, SingleUnit};
use crate::char_class::{Builtin, CharClass, ClassItem};

/// The widest packing the simulation can hold, in bits.
///
/// One `u64` of NFA state. A 128-bit packing is possible with the SIMD backends
/// already present, and the ceiling is a real cliff rather than a soft limit:
/// components past the word do not pack at all, they fall back to their own
/// matchers. The `packed k=` family in `examples/cmp_set.rs` shows both sides of
/// it -- `k = 2` and `k = 8` cost the same, 560 us and 570 us, because one pass
/// answers any number of patterns that fit, while `k = 16` overflows the word
/// and rises to 850 us. Widening has not been needed: the five literal-poor
/// patterns in `examples/cmp_set.rs` total 56 positions and all pack.
pub(super) const MAX_PACKED_STATES: usize = 64;

/// The narrowest component worth packing, in positions.
///
/// Not a capacity limit -- a gate against making things slower, and it is
/// needed. The packed pass reads every byte at a fixed cost per byte, with no
/// start scan and no way to skip; a per-component matcher can skip to its first
/// plausible position with a SIMD scan and then fails in at most `width`
/// character tests. So the trade turns on width: a narrow component's own
/// scan-and-verify is already cheap, and replacing it with an unskippable pass
/// is a large loss.
///
/// Measured on `examples/cmp_set.rs`, packing components of width 3 regardless:
///
///   `scale k=5`   matches    85 us -> 361 us   (4.2x slower)
///   `scale k=5`   `is_match`   16 us -> 279 us   (17x slower)
///   `scale k=20`  `is_match`   15 us -> 280 us   (18x slower)
///
/// while the `literal-poor` set, whose components are 7 to 12 positions wide,
/// goes the other way by 5.7x on `matches`. Both families stay in that example
/// so the gate cannot be moved without seeing both sides of it.
const MIN_PACKED_WIDTH: usize = 6;

/// One packed position: which ASCII bytes it accepts, and -- when it reaches
/// past ASCII -- the class that decides the rest of Unicode.
#[derive(Clone)]
struct Position {
    /// Membership for the 128 ASCII bytes, resolved at build time.
    ascii: [bool; 128],
    /// The class to test at run time for characters at or above `U+0080`, or
    /// `None` when the position accepts nothing outside ASCII.
    wide: Option<CharClass>,
}

impl Position {
    /// A position confined to ASCII.
    fn ascii(ascii: [bool; 128]) -> Self {
        Self { ascii, wide: None }
    }
}

/// A component's positions, in order.
type Positions = Vec<Position>;

/// Where one component's states sit inside the packed word.
pub(super) struct PackedPattern {
    /// Index of the component within the `RegexSet`.
    pub(super) index: usize,
    /// Bit of the component's final position.
    pub(super) end_bit: u32,
}

/// The emitted form of a Shift-And pass over some of a set's components.
pub(super) struct ShiftAndPlan {
    /// `B[c]`: the positions whose class contains byte `c`.
    pub(super) table: Vec<u64>,
    /// A one at each packed component's first position.
    pub(super) init: u64,
    /// Positions that can match beyond ASCII, as `(bit, class)`. Empty means the
    /// pass can step one byte at a time.
    pub(super) wide: Vec<(u32, CharClass)>,
    /// The components covered, with their end bits.
    pub(super) patterns: Vec<PackedPattern>,
}

impl ShiftAndPlan {
    /// The union of every covered component's end bit.
    pub(super) fn ends(&self) -> u64 {
        self.patterns.iter().fold(0, |a, p| a | (1 << p.end_bit))
    }
}

/// Whether a class is confined to ASCII, so that stepping it one byte at a time
/// is the same as stepping it one character at a time.
///
/// Stricter than `heuristics::class_can_match_non_ascii`, and it has to be. That
/// predicate guards a *start scan*, where including a byte that cannot really
/// match only costs a rejected candidate. Here an error in either direction is a
/// wrong answer, so this admits nothing it cannot enumerate exactly: no negation
/// (`[^a]` matches every non-ASCII character), no set operations, and only the
/// shorthands a dialect has already pinned to ASCII.
///
/// This is why the Unicode-mode `\d` and `\s` of the default dialect cannot be
/// stepped a byte at a time. They genuinely match non-ASCII characters --
/// Arabic-Indic digits, `U+00A0` -- which occupy several bytes each, and a
/// one-bit-per-position simulation has nowhere to put the extra bytes. For a
/// `str` set they are packed anyway, by stepping characters instead; for a byte
/// set they are declined.
pub(super) fn class_ascii_only_or_shorthand(cc: &CharClass) -> bool {
    !cc.negated
        && cc.ops.is_empty()
        && cc.items.iter().all(|it| match it {
            ClassItem::Range(_, hi) => (*hi as u32) < 0x80,
            ClassItem::Builtin(b) => matches!(
                b,
                Builtin::AsciiDigit | Builtin::AsciiWord | Builtin::AsciiSpace
            ),
        })
}

/// The ASCII half of a class, always exact: `contains` evaluates every dialect's
/// shorthands at build time.
fn ascii_set(cc: &CharClass) -> [bool; 128] {
    let mut set = [false; 128];
    for (b, slot) in set.iter_mut().enumerate() {
        // `b` is an index into a 128-element array, so the conversions hold.
        *slot = u8::try_from(b).is_ok_and(|b| cc.contains(char::from(b)));
    }
    set
}

/// The position for a class.
fn class_positions(cc: &CharClass) -> Position {
    if class_ascii_only_or_shorthand(cc) {
        Position::ascii(ascii_set(cc))
    } else {
        Position {
            ascii: ascii_set(cc),
            wide: Some(cc.clone()),
        }
    }
}

/// The position for a single character.
fn char_positions(c: char) -> Position {
    let mut set = [false; 128];
    if c.is_ascii() {
        set[c as usize] = true;
        return Position::ascii(set);
    }
    let mut cc = CharClass::empty();
    cc.push_range(c, c);
    Position {
        ascii: set,
        wide: Some(cc),
    }
}

/// The position for one repeatable unit.
fn unit_positions(unit: &SingleUnit) -> Position {
    match unit {
        SingleUnit::One(c) => char_positions(*c),
        SingleUnit::Set(cc) => class_positions(cc),
        // `[^a]` matches every non-ASCII character, so it is only packable where
        // the simulation steps characters.
        SingleUnit::Notone(c) => {
            let mut cc = CharClass::empty();
            cc.push_range(*c, *c);
            cc.negated = true;
            Position {
                ascii: ascii_set(&cc),
                wide: Some(cc),
            }
        }
    }
}

/// Flatten `node` into one byte set per position, or `None` if it is not a plain
/// bounded sequence of ASCII classes.
///
/// Captures are transparent here because the only consumers are `is_match` and
/// `matches`, neither of which reports group spans.
fn flatten(node: &Node, out: &mut Positions) -> Option<()> {
    match node {
        Node::One(c) => out.push(char_positions(*c)),
        Node::Set(cc) => out.push(class_positions(cc)),
        Node::Multi(s) => {
            for c in s.chars() {
                out.push(char_positions(c));
            }
        }
        // Only an exact repeat has a fixed number of positions. `{n,m}` with
        // `n != m` would need an optional position, which Shift-And cannot
        // express without a second, wider recurrence.
        Node::SingleLoop { unit, min, max, .. } if min == max && *min > 0 => {
            let set = unit_positions(unit);
            for _ in 0..*min {
                if out.len() >= MAX_PACKED_STATES {
                    return None;
                }
                out.push(set.clone());
            }
        }
        Node::Loop {
            child, min, max, ..
        } if min == max && *min > 0 => {
            let mut body = Vec::new();
            flatten(child, &mut body)?;
            for _ in 0..*min {
                if out.len() + body.len() > MAX_PACKED_STATES {
                    return None;
                }
                out.extend(body.iter().cloned());
            }
        }
        Node::Concatenate(v) => {
            for n in v {
                flatten(n, out)?;
            }
        }
        // Atomicity is meaningless over a fixed-width sequence: there is nothing
        // to give back.
        Node::Atomic(child) => flatten(child, out)?,
        Node::Capture { child, .. } => flatten(child, out)?,
        _ => return None,
    }
    (out.len() <= MAX_PACKED_STATES).then_some(())
}

/// Pack the given components into one Shift-And pass, or `None` if fewer than
/// two of them qualify.
///
/// Fewer than two is not worth it: one component's Shift-And pass replaces one
/// straight-line matcher, which is a scan either way, and the straight-line
/// matcher has a start scan the simulation does not.
///
/// `candidates` should be only the components with no usable literal, since a
/// component the shared prefilter can rule out in one SIMD pass must keep that
/// path -- the prefilter answers a non-matching haystack in microseconds where
/// this reads every byte.
pub(super) fn plan<'a>(
    candidates: impl IntoIterator<Item = (usize, &'a Node)>,
    bytes: bool,
) -> Option<ShiftAndPlan> {
    plan_with_minimum(candidates, bytes, 2)
}

pub(super) fn plan_single(root: &Node) -> Option<ShiftAndPlan> {
    plan_with_minimum([(0, root)], false, 1)
}

pub(super) fn plan_line(root: &Node, terminator: u8) -> Option<ShiftAndPlan> {
    let Node::Concatenate(children) = root else {
        return None;
    };
    let (Some(Node::Anchor(AnchorKind::Bol)), Some(Node::Anchor(AnchorKind::Eol))) =
        (children.first(), children.last())
    else {
        return None;
    };
    let body = Node::concat(children.get(1..children.len() - 1)?.to_vec());
    let plan = plan_single(&body)?;
    (plan.table[terminator as usize] == 0).then_some(plan)
}

fn plan_with_minimum<'a>(
    candidates: impl IntoIterator<Item = (usize, &'a Node)>,
    bytes: bool,
    minimum_patterns: usize,
) -> Option<ShiftAndPlan> {
    let mut packed: Vec<(usize, Positions)> = Vec::new();
    let mut total = 0usize;
    for (index, root) in candidates {
        let mut positions = Positions::new();
        if flatten(root, &mut positions).is_none() || positions.len() < MIN_PACKED_WIDTH {
            continue;
        }
        // A byte haystack has no characters to step over, so a position that
        // reaches past ASCII cannot be simulated at all.
        if bytes && positions.iter().any(|p| p.wide.is_some()) {
            continue;
        }
        if total + positions.len() > MAX_PACKED_STATES {
            continue;
        }
        total += positions.len();
        packed.push((index, positions));
    }
    if packed.len() < minimum_patterns {
        return None;
    }

    let mut table = vec![0u64; 256];
    let mut init = 0u64;
    let mut wide = Vec::new();
    let mut patterns = Vec::with_capacity(packed.len());
    let mut bit = 0u32;
    for (index, positions) in packed {
        init |= 1 << bit;
        for pos in positions {
            for (b, &member) in pos.ascii.iter().enumerate() {
                if member {
                    table[b] |= 1 << bit;
                }
            }
            if let Some(cc) = pos.wide {
                wide.push((bit, cc));
            }
            bit += 1;
        }
        patterns.push(PackedPattern {
            index,
            end_bit: bit - 1,
        });
    }
    Some(ShiftAndPlan {
        table,
        init,
        wide,
        patterns,
    })
}
