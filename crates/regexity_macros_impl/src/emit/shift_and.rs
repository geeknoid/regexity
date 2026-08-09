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

use std::ptr;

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

/// One packed position before its byte set is resolved.
///
/// Deciding whether to *use* the pass needs only how many positions a
/// component occupies and whether any of them reaches past ASCII. Resolving a
/// position costs a membership test for each of the 128 ASCII bytes and, for
/// a class, a clone of it -- which is nearly the whole cost of planning, and
/// is wasted on a component the caller then declines. Flattening to sources
/// first is what lets the two questions be asked in that order.
#[derive(Clone, Copy)]
enum PositionSource<'a> {
    Char(char),
    Class(&'a CharClass),
    Unit(&'a SingleUnit),
}

impl PositionSource<'_> {
    /// The resolved position, exactly as flattening used to produce directly.
    fn position(self) -> Position {
        match self {
            Self::Char(c) => char_positions(c),
            Self::Class(cc) => class_positions(cc),
            Self::Unit(unit) => unit_positions(unit),
        }
    }

    /// Whether this position reaches past ASCII, which is exactly whether
    /// [`Self::position`] carries a `wide` class.
    fn wide(self) -> bool {
        match self {
            Self::Char(c) => !c.is_ascii(),
            Self::Unit(SingleUnit::One(c)) => !c.is_ascii(),
            Self::Class(cc) | Self::Unit(SingleUnit::Set(cc)) => !class_ascii_only_or_shorthand(cc),
            // `[^a]` matches every non-ASCII character.
            Self::Unit(SingleUnit::Notone(_)) => true,
        }
    }

    /// Whether this position accepts `byte`, which is exactly whether
    /// [`Self::position`] sets `byte`'s bit in the packed table.
    fn accepts(self, byte: u8) -> bool {
        if byte >= 0x80 {
            return false;
        }
        let c = char::from(byte);
        match self {
            Self::Char(one) => one == c,
            Self::Unit(SingleUnit::One(one)) => *one == c,
            Self::Class(cc) | Self::Unit(SingleUnit::Set(cc)) => cc.contains(c),
            // The negated single-character class `unit_positions` builds.
            Self::Unit(SingleUnit::Notone(one)) => *one != c,
        }
    }

    /// Whether two sources resolve to the same position, so that a repeat
    /// resolves its unit once rather than once per copy.
    fn same(self, other: Self) -> bool {
        match (self, other) {
            (Self::Char(a), Self::Char(b)) => a == b,
            (Self::Class(a), Self::Class(b)) => ptr::eq(a, b),
            (Self::Unit(a), Self::Unit(b)) => ptr::eq(a, b),
            _ => false,
        }
    }
}

/// A component's position sources, in order.
///
/// A fixed buffer rather than a `Vec`, because [`MAX_PACKED_STATES`] is a hard
/// ceiling on how many positions any component can contribute: flattening is
/// asked of every pattern the primary portfolio compares, and a growing
/// allocation for an answer that is bounded at sixty-four sixteen-byte
/// entries is the whole cost of asking.
struct Sources<'a> {
    items: [PositionSource<'a>; MAX_PACKED_STATES],
    len: usize,
}

impl<'a> Sources<'a> {
    fn new() -> Self {
        Self {
            items: [PositionSource::Char('\0'); MAX_PACKED_STATES],
            len: 0,
        }
    }

    const fn len(&self) -> usize {
        self.len
    }

    fn as_slice(&self) -> &[PositionSource<'a>] {
        &self.items[..self.len]
    }

    /// Append one source. Silently full at [`MAX_PACKED_STATES`], which every
    /// caller has already refused to exceed.
    fn push(&mut self, source: PositionSource<'a>) {
        if self.len < MAX_PACKED_STATES {
            self.items[self.len] = source;
            self.len += 1;
        }
    }

    /// Append a copy of the `count` sources starting at `start`, which is how
    /// an exact repeat of a multi-position body is unrolled.
    fn repeat_from(&mut self, start: usize, count: usize) {
        for offset in 0..count {
            self.push(self.items[start + offset]);
        }
    }
}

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
fn flatten<'a>(node: &'a Node, out: &mut Sources<'a>) -> Option<()> {
    match node {
        Node::One(c) => out.push(PositionSource::Char(*c)),
        Node::Set(cc) => out.push(PositionSource::Class(cc)),
        Node::Multi(s) => {
            for c in s.chars() {
                out.push(PositionSource::Char(c));
            }
        }
        // Only an exact repeat has a fixed number of positions. `{n,m}` with
        // `n != m` would need an optional position, which Shift-And cannot
        // express without a second, wider recurrence.
        Node::SingleLoop { unit, min, max, .. } if min == max && *min > 0 => {
            for _ in 0..*min {
                if out.len() >= MAX_PACKED_STATES {
                    return None;
                }
                out.push(PositionSource::Unit(unit));
            }
        }
        // The body is flattened once, in place, and repeated from where it
        // landed: the copies are identical by construction, and a separate
        // buffer per nesting level is an allocation this asks of every
        // pattern.
        Node::Loop {
            child, min, max, ..
        } if min == max && *min > 0 => {
            let start = out.len();
            flatten(child, out)?;
            let body = out.len() - start;
            for copies in 1..*min {
                if start + (copies as usize + 1) * body > MAX_PACKED_STATES {
                    return None;
                }
                out.repeat_from(start, body);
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

/// What a component packs into, before any of its positions is resolved.
///
/// Everything a caller needs to decide whether to use the pass at all; see
/// [`PositionSource`] for why that is worth having separately from the plan.
#[derive(Clone, Copy)]
pub(super) struct PackedShape {
    /// How many packed positions the component occupies, which is one more
    /// than the `end_bit` a single-component plan would report.
    pub(super) width: usize,
    /// Whether any position reaches past ASCII, which is exactly whether a
    /// single-component plan would carry a non-empty `wide`.
    pub(super) wide: bool,
}

impl PackedShape {
    fn of(sources: &[PositionSource<'_>]) -> Self {
        Self {
            width: sources.len(),
            wide: sources.iter().any(|source| source.wide()),
        }
    }
}

/// The shape [`plan_single`] would pack `root` into, or `None` where it packs
/// nothing.
pub(super) fn single_shape(root: &Node) -> Option<PackedShape> {
    let mut sources = Sources::new();
    flatten(root, &mut sources)?;
    (sources.len() >= MIN_PACKED_WIDTH).then(|| PackedShape::of(sources.as_slice()))
}

/// The shape [`plan_line`] would pack `root` into, or `None` where it packs
/// nothing -- including where a packed position accepts `terminator`, which
/// is the condition `plan_line` reads off the built table.
pub(super) fn line_shape(root: &Node, terminator: u8) -> Option<PackedShape> {
    let mut sources = Sources::new();
    flatten_line_body(line_body(root)?, &mut sources)?;
    if sources.len() < MIN_PACKED_WIDTH
        || sources
            .as_slice()
            .iter()
            .any(|source| source.accepts(terminator))
    {
        return None;
    }
    Some(PackedShape::of(sources.as_slice()))
}

/// The nodes between a line-anchored pattern's `^` and `$`, or `None` where it
/// is not one.
fn line_body(root: &Node) -> Option<&[Node]> {
    let Node::Concatenate(children) = root else {
        return None;
    };
    let (Some(Node::Anchor(AnchorKind::Bol)), Some(Node::Anchor(AnchorKind::Eol))) =
        (children.first(), children.last())
    else {
        return None;
    };
    children.get(1..children.len() - 1)
}

/// Flatten a line-anchored pattern's body, which is the sequence between its
/// two anchors.
///
/// [`Node::Empty`] is dropped rather than refused, because the body was
/// re-assembled with [`Node::concat`] before it was flattened and that
/// constructor drops it: a `^(?:)abc$` whose reduction leaves an empty branch
/// packs exactly as `^abc$` does.
fn flatten_line_body<'a>(body: &'a [Node], out: &mut Sources<'a>) -> Option<()> {
    for node in body {
        if matches!(node, Node::Empty) {
            continue;
        }
        flatten(node, out)?;
    }
    Some(())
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
    let mut sources = Sources::new();
    flatten_line_body(line_body(root)?, &mut sources)?;
    if sources.len() < MIN_PACKED_WIDTH {
        return None;
    }
    let plan = build(vec![(0, sources)]);
    (plan.table[terminator as usize] == 0).then_some(plan)
}

fn plan_with_minimum<'a>(
    candidates: impl IntoIterator<Item = (usize, &'a Node)>,
    bytes: bool,
    minimum_patterns: usize,
) -> Option<ShiftAndPlan> {
    let mut packed: Vec<(usize, Sources<'a>)> = Vec::new();
    let mut total = 0usize;
    for (index, root) in candidates {
        let mut sources = Sources::new();
        if flatten(root, &mut sources).is_none() || sources.len() < MIN_PACKED_WIDTH {
            continue;
        }
        // A byte haystack has no characters to step over, so a position that
        // reaches past ASCII cannot be simulated at all.
        if bytes && sources.as_slice().iter().any(|source| source.wide()) {
            continue;
        }
        if total + sources.len() > MAX_PACKED_STATES {
            continue;
        }
        total += sources.len();
        packed.push((index, sources));
    }
    if packed.len() < minimum_patterns {
        return None;
    }
    Some(build(packed))
}

/// Resolve every packed component's positions and lay them out in the word.
///
/// Repeated sources resolve once: an exact repeat pushes the same unit at
/// every copy, and resolving a class costs a membership test per ASCII byte.
fn build(packed: Vec<(usize, Sources<'_>)>) -> ShiftAndPlan {
    let mut table = vec![0u64; 256];
    let mut init = 0u64;
    let mut wide = Vec::new();
    let mut patterns = Vec::with_capacity(packed.len());
    let mut resolved: Vec<(PositionSource<'_>, Position)> = Vec::new();
    let mut bit = 0u32;
    for (index, sources) in packed {
        init |= 1 << bit;
        for &source in sources.as_slice() {
            let seen = resolved
                .iter()
                .find(|(seen, _)| seen.same(source))
                .map(|(_, position)| position.clone());
            let position = if let Some(position) = seen {
                position
            } else {
                let position = source.position();
                resolved.push((source, position.clone()));
                position
            };
            for (b, &member) in position.ascii.iter().enumerate() {
                if member {
                    table[b] |= 1 << bit;
                }
            }
            if let Some(cc) = position.wide {
                wide.push((bit, cc));
            }
            bit += 1;
        }
        patterns.push(PackedPattern {
            index,
            end_bit: bit - 1,
        });
    }
    ShiftAndPlan {
        table,
        init,
        wide,
        patterns,
    }
}
