//! Structural queries over the reduced AST: leading characters and literals,
//! nullability, anchoring, and how a search should choose its start positions.

use proc_macro2::{Ident, Literal, Span, TokenStream};
use quote::quote;

use std::collections::BTreeSet;

use crate::fast_hash::{FastHashMap, FastHashSet};
use std::ptr;

use crate::ast::{AnchorKind, BoundaryKind, INFINITE, LoopKind, Node, SingleUnit};
use crate::char_class::{Builtin, CharClass, ClassItem, SetOp, case_variants};
use crate::dir::Dir;
use crate::follow::Follow;
use crate::reduce::{
    FirstSet, adjacent_required_set, adjacent_required_set_nodes, classes_disjoint,
};

use super::byte_rank;
use super::emitter::{CaptureLayout, CaptureSlot, MATCH_START_SLOT_U32, has_match_start_reset};
use super::heuristics::{class_ascii_membership_reliable, class_can_match_non_ascii};
use super::scan::{class_is_any, class_run_ranges};
use super::tuning::MAX_UNROLL;
use core::iter;
use core::mem;

pub(super) fn class_is_universal(class: &CharClass) -> bool {
    if class_is_any(class) || class.negated || class.has_ops() {
        return class_is_any(class);
    }
    let has = |builtin| {
        class
            .items
            .iter()
            .any(|item| matches!(item, ClassItem::Builtin(found) if *found == builtin))
    };
    [
        (Builtin::Digit, Builtin::NotDigit),
        (Builtin::Word, Builtin::NotWord),
        (Builtin::Space, Builtin::NotSpace),
        (Builtin::AsciiDigit, Builtin::AsciiNotDigit),
        (Builtin::AsciiWord, Builtin::AsciiNotWord),
        (Builtin::AsciiSpace, Builtin::AsciiNotSpace),
        (Builtin::PythonWord, Builtin::PythonNotWord),
        (Builtin::PythonSpace, Builtin::PythonNotSpace),
        (Builtin::DotNetWord, Builtin::DotNetNotWord),
    ]
    .into_iter()
    .any(|(positive, negative)| has(positive) && has(negative))
}

pub(super) fn required_ascii_mask(node: &Node) -> u128 {
    match node {
        Node::One(character) if character.is_ascii() => 1u128 << u32::from(*character as u8),
        Node::Multi(literal) => literal
            .bytes()
            .filter(u8::is_ascii)
            .fold(0u128, |mask, byte| mask | (1u128 << u32::from(byte))),
        Node::SingleLoop {
            unit: SingleUnit::One(character),
            min,
            ..
        } if *min > 0 && character.is_ascii() => 1u128 << u32::from(*character as u8),
        Node::Concatenate(children) => children
            .iter()
            .fold(0u128, |mask, child| mask | required_ascii_mask(child)),
        Node::Alternate(branches) => {
            let mut branches = branches.iter();
            let Some(first) = branches.next() else {
                return 0;
            };
            let mut required = required_ascii_mask(first);
            for branch in branches {
                if required == 0 {
                    break;
                }
                required &= required_ascii_mask(branch);
            }
            required
        }
        Node::Loop { child, min, .. } if *min > 0 => required_ascii_mask(child),
        Node::Capture { child, .. } | Node::Atomic(child) => required_ascii_mask(child),
        Node::Lookaround {
            negative: false,
            behind: false,
            child,
        } => required_ascii_mask(child),
        Node::BackreferenceConditional { yes, no, .. }
        | Node::ExpressionConditional { yes, no, .. } => {
            let required = required_ascii_mask(yes);
            if required == 0 {
                0
            } else {
                required & required_ascii_mask(no)
            }
        }
        _ => 0,
    }
}

fn ascii_mask_to_set(mut mask: u128) -> BTreeSet<u8> {
    let mut set = BTreeSet::new();
    while mask != 0 {
        let byte = mask.trailing_zeros() as u8;
        set.insert(byte);
        mask &= mask - 1;
    }
    set
}

/// ASCII bytes that every successful match must contain at or after its start.
///
/// Concatenation accumulates requirements, while alternation keeps only their
/// intersection. Optional loops and assertions contribute nothing: a lookbehind
/// may require text before the search start, and a negative assertion requires
/// absence rather than presence.
pub(super) fn required_ascii_bytes(node: &Node) -> BTreeSet<u8> {
    ascii_mask_to_set(required_ascii_mask(node))
}

/// A superset of the ASCII characters that any unit of `node` can match,
/// lookarounds included, as a bit mask. Text a match consumes, or a positive
/// lookahead reads, holds only these characters.
///
/// `None` when a unit can match text the pattern does not spell out, such as a
/// backreference or a subroutine call.
pub(super) fn readable_ascii_mask(node: &Node) -> Option<u128> {
    fn class_exact(class: &CharClass) -> bool {
        class.items.iter().all(|item| match item {
            ClassItem::Builtin(Builtin::CaseFolded { .. }) => false,
            ClassItem::Builtin(
                Builtin::UnicodeCategory(name) | Builtin::NotUnicodeCategory(name),
            ) => crate::unicode::categories::category_membership_exact(name),
            _ => true,
        }) && class.ops.iter().all(|(_, rhs)| class_exact(rhs))
    }
    fn char_mask(character: char) -> u128 {
        if character.is_ascii() {
            1 << u32::from(character)
        } else {
            0
        }
    }
    fn class_mask(class: &CharClass) -> u128 {
        if !class_exact(class) {
            return u128::MAX;
        }
        (0..128u8).fold(0, |mask, byte| {
            mask | (u128::from(class.contains(char::from(byte))) << byte)
        })
    }
    fn unit_mask(unit: &SingleUnit) -> u128 {
        match unit {
            SingleUnit::One(character) => char_mask(*character),
            SingleUnit::Notone(character) => !char_mask(*character),
            SingleUnit::Set(class) => class_mask(class),
        }
    }
    match node {
        Node::Empty
        | Node::Nothing
        | Node::Anchor(_)
        | Node::Boundary(_)
        | Node::MatchStartReset => Some(0),
        Node::One(character) => Some(char_mask(*character)),
        Node::Notone(character) => Some(!char_mask(*character)),
        Node::Set(class) => Some(class_mask(class)),
        Node::Multi(literal) => Some(literal.chars().fold(0, |mask, c| mask | char_mask(c))),
        Node::SingleLoop { unit, .. } => Some(unit_mask(unit)),
        Node::Loop { child, .. }
        | Node::Capture { child, .. }
        | Node::Atomic(child)
        | Node::Lookaround { child, .. } => readable_ascii_mask(child),
        Node::Concatenate(children) | Node::Alternate(children) => children
            .iter()
            .try_fold(0, |mask, child| Some(mask | readable_ascii_mask(child)?)),
        Node::BackreferenceConditional { yes, no, .. } => {
            Some(readable_ascii_mask(yes)? | readable_ascii_mask(no)?)
        }
        Node::ExpressionConditional { cond, yes, no } => {
            Some(readable_ascii_mask(cond)? | readable_ascii_mask(yes)? | readable_ascii_mask(no)?)
        }
        Node::Backreference { .. } | Node::SubroutineCall { .. } => None,
    }
}

/// Whether an attempt of `node` can read an unbounded run that holds ASCII
/// letters or digits before it consumes the required `byte`.
///
/// With `skip_leading`, the leading unbounded single-unit loop does not count,
/// so the answer covers an attempt whose leading run is empty.
pub(super) fn reads_alphanumeric_run_before(node: &Node, byte: u8, skip_leading: bool) -> bool {
    const ALPHANUMERIC: u128 =
        (((1 << 10) - 1) << b'0') | (((1 << 26) - 1) << b'A') | (((1 << 26) - 1) << b'a');

    fn broad_unbounded(node: &Node) -> bool {
        match node {
            Node::SingleLoop { max: INFINITE, .. } | Node::Loop { max: INFINITE, .. } => {
                readable_ascii_mask(node).is_none_or(|mask| mask & ALPHANUMERIC != 0)
            }
            Node::Loop { child, .. }
            | Node::Capture { child, .. }
            | Node::Atomic(child)
            | Node::Lookaround { child, .. } => broad_unbounded(child),
            Node::Concatenate(children) | Node::Alternate(children) => {
                children.iter().any(broad_unbounded)
            }
            Node::BackreferenceConditional { yes, no, .. } => {
                broad_unbounded(yes) || broad_unbounded(no)
            }
            Node::ExpressionConditional { cond, yes, no } => {
                broad_unbounded(cond) || broad_unbounded(yes) || broad_unbounded(no)
            }
            Node::Backreference { .. } | Node::SubroutineCall { .. } => true,
            _ => false,
        }
    }

    match node {
        Node::One(_) | Node::Multi(_) | Node::SingleLoop { .. } => false,
        Node::Concatenate(children) => {
            let mut skip_leading = skip_leading;
            for child in children {
                if byte.is_ascii() && (required_ascii_mask(child) & (1u128 << u32::from(byte))) != 0
                {
                    return reads_alphanumeric_run_before(child, byte, skip_leading);
                }
                let leading =
                    skip_leading && matches!(child, Node::SingleLoop { max: INFINITE, .. });
                if !leading && broad_unbounded(child) {
                    return true;
                }
                skip_leading &= matches!(child, Node::Empty | Node::Anchor(_) | Node::Boundary(_));
            }
            true
        }
        Node::Alternate(branches) => branches
            .iter()
            .any(|branch| reads_alphanumeric_run_before(branch, byte, skip_leading)),
        Node::Capture { child, .. } | Node::Atomic(child) | Node::Loop { child, .. } => {
            reads_alphanumeric_run_before(child, byte, skip_leading)
        }
        _ => true,
    }
}

/// Literal strings that every successful match must contain at or after its
/// start.
///
/// Adjacent literal children of a concatenation join into one string, and an
/// alternation keeps only the strings every branch requires. The same
/// exclusions apply as for [`required_ascii_bytes`].
pub(super) fn required_literals(node: &Node) -> Vec<String> {
    fn append_concat(node: &Node, run: &mut String, required: &mut Vec<String>) {
        match node {
            Node::One(character) => run.push(*character),
            Node::Multi(literal) => run.push_str(literal),
            Node::SingleLoop {
                unit: SingleUnit::One(character),
                min,
                max,
                ..
            } if *min > 0 => {
                let copies = (*min as usize).min(16);
                run.extend(iter::repeat_n(*character, copies));
                if *max != *min {
                    required.push(mem::take(run));
                    run.extend(iter::repeat_n(*character, copies));
                }
            }
            Node::Concatenate(children) => {
                for child in children {
                    append_concat(child, run, required);
                }
            }
            Node::Capture { child, .. } | Node::Atomic(child) => {
                append_concat(child, run, required);
            }
            _ => {
                if !run.is_empty() {
                    required.push(mem::take(run));
                }
                required.extend(required_literals(node));
            }
        }
    }

    match node {
        Node::One(character) => vec![character.to_string()],
        Node::Multi(literal) => vec![literal.clone()],
        Node::SingleLoop {
            unit: SingleUnit::One(character),
            min,
            ..
        } if *min > 0 => {
            vec![core::iter::repeat_n(*character, (*min as usize).min(16)).collect()]
        }
        Node::Concatenate(children) => {
            let mut required = Vec::new();
            let mut run = String::new();
            for child in children {
                append_concat(child, &mut run, &mut required);
            }
            if !run.is_empty() {
                required.push(run);
            }
            required
        }
        Node::Alternate(branches) => {
            let mut branches = branches.iter();
            let Some(first) = branches.next() else {
                return Vec::new();
            };
            let mut required = required_literals(first);
            for branch in branches {
                let branch_required = required_literals(branch);
                required.retain(|literal| branch_required.contains(literal));
            }
            required
        }
        Node::Loop { child, min, .. } if *min > 0 => required_literals(child),
        Node::Capture { child, .. } | Node::Atomic(child) => required_literals(child),
        Node::Lookaround {
            negative: false,
            behind: false,
            child,
        } => required_literals(child),
        _ => Vec::new(),
    }
}

/// ASCII bytes required by every non-empty match of a nullable node.
///
/// This is intentionally narrower than [`required_ascii_bytes`]. It recognizes
/// optional repetitions whose body itself cannot be empty, which is enough to
/// prove that an absent byte forces every match to be empty.
fn nonempty_required_ascii_mask(node: &Node) -> u128 {
    if !node_nullable(node) {
        return required_ascii_mask(node);
    }

    match node {
        Node::SingleLoop {
            unit: SingleUnit::One(character),
            max,
            ..
        } if *max > 0 && character.is_ascii() => 1u128 << u32::from(*character as u8),
        Node::Loop { child, max, .. } if *max > 0 && !node_nullable(child) => {
            required_ascii_mask(child)
        }
        Node::Capture { child, .. } | Node::Atomic(child) => nonempty_required_ascii_mask(child),
        _ => 0,
    }
}

pub(super) fn nonempty_required_ascii_bytes(node: &Node) -> BTreeSet<u8> {
    ascii_mask_to_set(nonempty_required_ascii_mask(node))
}

/// The character class consumed by a matcher that is exactly one character.
pub(super) fn single_match_class(node: &Node) -> Option<CharClass> {
    match node {
        Node::One(character) => Some(CharClass::single(*character)),
        Node::Notone(character) => Some(CharClass {
            negated: true,
            items: vec![ClassItem::Range(*character, *character)],
            ops: Vec::new(),
        }),
        Node::Set(class) => Some(class.clone()),
        Node::Multi(literal) if literal.chars().count() == 1 => {
            literal.chars().next().map(CharClass::single)
        }
        Node::Capture { child, .. } | Node::Atomic(child) => single_match_class(child),
        Node::Concatenate(children) if children.len() == 1 => single_match_class(&children[0]),
        Node::Loop {
            child,
            min: 1,
            max: 1,
            ..
        } => single_match_class(child),
        Node::Alternate(branches) => {
            let mut classes = branches.iter().map(single_match_class);
            let mut class = classes.next()??;
            if class.negated || class.has_ops() {
                return None;
            }
            for next in classes {
                let next = next?;
                if next.negated || next.has_ops() {
                    return None;
                }
                class.union_with(next);
            }
            Some(class)
        }
        _ => None,
    }
}

/// Exact consumed-character union for Count, which does not publish captures.
pub(super) fn single_count_class(node: &Node) -> Option<CharClass> {
    match node {
        Node::Capture { child, .. } | Node::Atomic(child) => single_count_class(child),
        Node::Concatenate(children) if children.len() == 1 => single_count_class(&children[0]),
        Node::Alternate(branches) => {
            let classes = branches
                .iter()
                .map(single_count_class)
                .collect::<Option<Vec<_>>>()?;
            if classes.is_empty() {
                return None;
            }
            let mut union = CharClass::empty();
            if classes
                .iter()
                .all(|class| !class.negated && !class.has_ops())
            {
                for class in classes {
                    union.items.extend(class.items);
                }
            } else {
                // Keep outer negation and compound operands inside their own
                // union node rather than extending their left-hand items.
                union.ops = classes
                    .into_iter()
                    .map(|class| (SetOp::Union, class))
                    .collect();
            }
            Some(union)
        }
        _ => single_match_class(node),
    }
}

/// The class of the final character every non-empty match must consume.
pub(super) fn required_last_class(node: &Node) -> Option<CharClass> {
    match node {
        Node::One(character) => Some(CharClass::single(*character)),
        Node::Notone(character) => Some(CharClass {
            negated: true,
            items: vec![ClassItem::Range(*character, *character)],
            ops: Vec::new(),
        }),
        Node::Set(class) => Some(class.clone()),
        Node::Multi(literal) => literal.chars().last().map(CharClass::single),
        Node::SingleLoop { unit, min, .. } if *min > 0 => Some(unit_to_class(unit)),
        Node::Loop { child, min, .. } if *min > 0 => required_last_class(child),
        Node::Capture { child, .. } | Node::Atomic(child) => required_last_class(child),
        Node::Concatenate(children) => {
            for child in children.iter().rev() {
                if let Some(class) = required_last_class(child) {
                    return Some(class);
                }
                if !node_nullable(child) {
                    return None;
                }
            }
            None
        }
        Node::Alternate(branches) => {
            let mut classes = branches.iter().map(required_last_class);
            let mut class = classes.next()??;
            if class.negated || class.has_ops() {
                return None;
            }
            for next in classes {
                let next = next?;
                if next.negated || next.has_ops() {
                    return None;
                }
                class.union_with(next);
            }
            Some(class)
        }
        _ => None,
    }
}

/// What must hold before a position for a node to match text that ends there.
#[derive(Debug)]
pub(super) struct PrecedingGate {
    /// The class of the character before the position.
    pub(super) class: CharClass,
    /// Whether the position may also be the start of the haystack.
    pub(super) at_start: bool,
}

/// The [`PrecedingGate`] of `node`: its [`required_last_class`] when it is not
/// nullable, or the line terminators and start that its line-start anchors
/// admit. Each line terminator must be ASCII, or the haystack text, so that
/// the byte or character before the position decides the anchor.
pub(super) fn preceding_gate(
    node: &Node,
    bytes: bool,
    line_terminator: u8,
) -> Option<PrecedingGate> {
    let anchored = |chars: &[char]| {
        let mut class = CharClass::empty();
        for &character in chars {
            class.union_with(CharClass::single(character));
        }
        Some(PrecedingGate {
            class,
            at_start: true,
        })
    };
    match node {
        Node::Anchor(AnchorKind::Beginning) => anchored(&[]),
        Node::Anchor(AnchorKind::Bol) if line_terminator.is_ascii() => {
            anchored(&[char::from(line_terminator)])
        }
        Node::Anchor(AnchorKind::BolCrlf) => anchored(&['\n', '\r']),
        Node::Anchor(AnchorKind::BolAny { set, .. })
            if !bytes || set.iter().all(char::is_ascii) =>
        {
            anchored(set)
        }
        Node::Capture { child, .. } | Node::Atomic(child) => {
            preceding_gate(child, bytes, line_terminator)
        }
        Node::Alternate(branches) => {
            let mut gates = branches
                .iter()
                .map(|branch| preceding_gate(branch, bytes, line_terminator));
            let mut gate = gates.next()??;
            for next in gates {
                let next = next?;
                if gate.class.negated
                    || gate.class.has_ops()
                    || next.class.negated
                    || next.class.has_ops()
                {
                    return None;
                }
                gate.class.union_with(next.class);
                gate.at_start |= next.at_start;
            }
            Some(gate)
        }
        _ if !node_nullable(node) => required_last_class(node).map(|class| PrecedingGate {
            class,
            at_start: false,
        }),
        _ => None,
    }
}

/// An anchored whole-haystack validator made from a leading class run followed
/// by zero or more optional-prefix plus terminal-class units.
pub(super) fn anchored_run_tail_validator(
    node: &Node,
) -> Option<(CharClass, u32, Option<char>, CharClass)> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            node => node,
        }
    }

    let Node::Concatenate(children) = node else {
        return None;
    };
    let [
        Node::Anchor(AnchorKind::Beginning),
        leading,
        tail,
        Node::Anchor(AnchorKind::End),
    ] = children.as_slice()
    else {
        return None;
    };
    let Node::SingleLoop {
        unit: SingleUnit::Set(leading),
        min,
        max: INFINITE,
        ..
    } = peel(leading)
    else {
        return None;
    };
    if *min == 0 {
        return None;
    }
    let Node::Loop {
        child,
        min: 0,
        max: INFINITE,
        ..
    } = tail
    else {
        return None;
    };
    let Node::Concatenate(unit) = peel(child) else {
        return None;
    };
    let (prefix, terminal) = match unit.as_slice() {
        [terminal] => (None, terminal),
        [
            Node::SingleLoop {
                unit: SingleUnit::One(prefix),
                min: 0,
                max: 1,
                ..
            },
            terminal,
        ] => (Some(*prefix), terminal),
        _ => return None,
    };
    let terminal = single_match_class(peel(terminal))?;
    if !classes_disjoint(leading, &terminal)
        || prefix.is_some_and(|prefix| !leading.contains(prefix))
    {
        return None;
    }
    Some((leading.clone(), *min, prefix, terminal))
}

/// A whole matcher that consumes one unbounded run of one ASCII byte.
pub(super) fn unbounded_single_byte_run(node: &Node) -> Option<(u8, u32)> {
    match node {
        Node::SingleLoop {
            unit,
            min,
            max: INFINITE,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        } if *min > 0 => {
            let character = match unit {
                SingleUnit::One(character) => *character,
                SingleUnit::Set(class)
                    if !class.negated
                        && !class.has_ops()
                        && matches!(
                            class.items.as_slice(),
                            [ClassItem::Range(lo, hi)] if lo == hi
                        ) =>
                {
                    let [ClassItem::Range(character, _)] = class.items.as_slice() else {
                        unreachable!()
                    };
                    *character
                }
                _ => return None,
            };
            character.is_ascii().then_some((character as u8, *min))
        }
        Node::Capture { child, .. } | Node::Atomic(child) => unbounded_single_byte_run(child),
        Node::Concatenate(children) => {
            let [Node::One(prefix), tail] = children.as_slice() else {
                return None;
            };
            let (byte, min) = unbounded_single_byte_run(tail)?;
            (*prefix == byte as char).then_some((byte, min + 1))
        }
        _ => None,
    }
}

/// A complete matcher that greedily consumes runs from a small ASCII set.
pub(super) fn unbounded_small_ascii_run(node: &Node) -> Option<(Vec<u8>, u32)> {
    let Node::SingleLoop {
        unit: SingleUnit::Set(class),
        min,
        max: INFINITE,
        kind: LoopKind::Atomic,
    } = node
    else {
        return None;
    };
    if *min != 2 || class.negated || class.has_ops() {
        return None;
    }
    let bytes = (0u8..=0x7f)
        .filter(|&byte| class.contains(byte as char))
        .collect::<Vec<_>>();
    (bytes.len() >= 2 && bytes.len() <= 3).then_some((bytes, *min))
}

/// A single-character matcher immediately following a multiline start anchor.
pub(super) fn line_start_single_class(node: &Node, terminator: u8) -> Option<CharClass> {
    match node {
        Node::Concatenate(children)
            if matches!(children.as_slice(), [Node::Anchor(AnchorKind::Bol), _]) =>
        {
            single_match_class(&children[1])
        }
        Node::Concatenate(children)
            if matches!(
                children.as_slice(),
                [
                    Node::Anchor(AnchorKind::Bol),
                    _,
                    Node::SingleLoop {
                        unit: SingleUnit::Notone(excluded),
                        min: 0,
                        max: INFINITE,
                        ..
                    }
                ] if *excluded as u32 == u32::from(terminator)
            ) =>
        {
            single_match_class(&children[1])
        }
        Node::Capture { child, .. } | Node::Atomic(child) => {
            line_start_single_class(child, terminator)
        }
        _ => None,
    }
}

/// ASCII delimiters for `OPEN [^CLOSE]* CLOSE`.
pub(super) fn simple_delimited_bytes(node: &Node) -> Option<(Vec<u8>, Vec<u8>)> {
    let node = match node {
        Node::Capture { child, .. } | Node::Atomic(child) => {
            return simple_delimited_bytes(child);
        }
        node => node,
    };
    let Node::Concatenate(children) = node else {
        return None;
    };
    let [opening, middle, closing] = children.as_slice() else {
        return None;
    };
    let opening = single_match_class(opening)?;
    let closing = single_match_class(closing)?;
    let Node::SingleLoop {
        unit,
        min: 0,
        max: INFINITE,
        ..
    } = middle
    else {
        return None;
    };
    let ascii_bytes = |class: &CharClass| {
        if class.negated || class.has_ops() || class_can_match_non_ascii(class) {
            return None;
        }
        let bytes = (0u8..=0x7f)
            .filter(|&byte| class.contains(byte as char))
            .collect::<Vec<_>>();
        (!bytes.is_empty() && bytes.len() <= 3).then_some(bytes)
    };
    let opens = ascii_bytes(&opening)?;
    let closes = ascii_bytes(&closing)?;
    let exact_ascii_exclusions = |class: &CharClass| {
        if !class.negated || class.has_ops() {
            return None;
        }
        let mut bytes = Vec::with_capacity(class.items.len());
        for item in &class.items {
            let ClassItem::Range(lo, hi) = item else {
                return None;
            };
            if lo != hi || !lo.is_ascii() {
                return None;
            }
            bytes.push(*lo as u8);
        }
        bytes.sort_unstable();
        bytes.dedup();
        if bytes.iter().any(|byte| {
            byte.is_ascii_alphabetic()
                && bytes.contains(&if byte.is_ascii_lowercase() {
                    byte.to_ascii_uppercase()
                } else {
                    byte.to_ascii_lowercase()
                })
        }) {
            return None;
        }
        Some(bytes)
    };
    let excluded = match unit {
        SingleUnit::Notone(character) if character.is_ascii() => vec![*character as u8],
        SingleUnit::Set(interior) => exact_ascii_exclusions(interior)?,
        _ => return None,
    };
    (excluded == closes).then_some((opens, closes))
}

/// Literal openers for an alternation of unbounded, terminated spans.
///
/// Each branch must begin with a multi-byte literal, contain an unbounded
/// repetition, and require a trailing literal. The opener set is only a
/// candidate source; the original matcher verifies the complete branch.
pub(super) fn multi_delimited_openers(node: &Node) -> Option<(Vec<String>, bool, Vec<u8>)> {
    fn unwrap(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => unwrap(child),
            _ => node,
        }
    }

    fn has_unbounded_repeat(node: &Node) -> bool {
        match node {
            Node::SingleLoop { max: INFINITE, .. } | Node::Loop { max: INFINITE, .. } => true,
            Node::Capture { child, .. } | Node::Atomic(child) => has_unbounded_repeat(child),
            Node::Concatenate(children) | Node::Alternate(children) => {
                children.iter().any(has_unbounded_repeat)
            }
            _ => false,
        }
    }

    fn required_trailing_literal(node: &Node) -> Option<String> {
        match unwrap(node) {
            Node::One(character) => Some(character.to_string()),
            Node::Multi(literal) if !literal.is_empty() => Some(literal.clone()),
            Node::Concatenate(children) => children.last().and_then(required_trailing_literal),
            _ => None,
        }
    }

    let Node::Alternate(branches) = unwrap(node) else {
        return None;
    };
    if branches.len() < 2 {
        return None;
    }
    let mut openers = Vec::with_capacity(branches.len());
    let mut closing_bytes = Vec::with_capacity(branches.len());
    let mut case_insensitive = false;
    for branch in branches {
        let branch = unwrap(branch);
        let closing = required_trailing_literal(branch)?;
        if !has_unbounded_repeat(branch) || !closing.is_ascii() {
            return None;
        }
        closing_bytes.push(*closing.as_bytes().last()?);
        let (branch_openers, folded) = leading_literal_set(branch)?;
        if branch_openers.len() != 1 || branch_openers[0].len() < 2 || !branch_openers[0].is_ascii()
        {
            return None;
        }
        case_insensitive |= folded;
        if !openers.contains(&branch_openers[0]) {
            openers.push(branch_openers[0].clone());
        }
    }
    closing_bytes.sort_unstable();
    closing_bytes.dedup();
    (openers.len() >= 2 && closing_bytes.len() <= 3).then_some((
        openers,
        case_insensitive,
        closing_bytes,
    ))
}

/// Selective literal prefixes for alternatives with repeated suffixes.
///
/// Every branch must expose an ASCII prefix and contain a repetition. Prefixes
/// shorter than three bytes must be two-byte, case-sensitive alternatives with
/// the same first byte and at most three distinct second bytes.
/// The prefixes are candidate-only: callers must
/// verify the complete capture-free expression at the reported position.
pub(super) fn repeated_alternation_prefixes(node: &Node) -> Option<(Vec<String>, bool)> {
    fn unwrap(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => unwrap(child),
            _ => node,
        }
    }

    fn has_repeat(node: &Node) -> bool {
        match node {
            Node::SingleLoop { .. } | Node::Loop { .. } => true,
            Node::Capture { child, .. } | Node::Atomic(child) => has_repeat(child),
            Node::Concatenate(children) | Node::Alternate(children) => {
                children.iter().any(has_repeat)
            }
            _ => false,
        }
    }

    let (branches, shared_first) = match unwrap(node) {
        Node::Alternate(branches) => (branches, None),
        Node::Concatenate(children) => {
            let [Node::One(first), tail] = children.as_slice() else {
                return None;
            };
            let Node::Alternate(branches) = unwrap(tail) else {
                return None;
            };
            if !first.is_ascii() {
                return None;
            }
            (branches, Some(*first))
        }
        _ => return None,
    };
    if branches.len() < 2 || branches.iter().any(|branch| !has_repeat(branch)) {
        return None;
    }
    let mut prefixes = Vec::new();
    let mut case_insensitive = false;
    for branch in branches {
        for (chars, folded) in extract_lit_variants(branch)? {
            let mut prefix = shared_first.into_iter().chain(chars).collect::<String>();
            if shared_first.is_some() && prefix.len() != 2 {
                return None;
            }
            if prefix.len() < 2 || !prefix.is_ascii() {
                return None;
            }
            if folded {
                prefix.make_ascii_lowercase();
            }
            if !prefixes.contains(&prefix) {
                prefixes.push(prefix);
            }
            case_insensitive |= folded;
        }
    }
    if prefixes.iter().any(|prefix| prefix.len() == 2) {
        let first = prefixes.first()?.as_bytes()[0];
        if case_insensitive
            || prefixes.len() > 3
            || prefixes
                .iter()
                .any(|prefix| prefix.len() != 2 || prefix.as_bytes()[0] != first)
        {
            return None;
        }
    }
    (prefixes.len() >= 2 && prefixes.len() <= 32).then_some((prefixes, case_insensitive))
}

fn required_class_union(classes: &[CharClass]) -> Option<CharClass> {
    if classes
        .iter()
        .all(|class| !class.negated && !class.has_ops())
    {
        let mut classes = classes.iter().cloned();
        let mut union = classes.next()?;
        for class in classes {
            union.union_with(class);
        }
        return Some(union);
    }
    // Materialize complements before unioning: adding exclusions to a negated
    // class would intersect its members instead of taking their union.
    let mut items = Vec::new();
    for class in classes {
        let (ranges, include_high) = class_run_ranges(class)?;
        items.extend(
            ranges
                .into_iter()
                .map(|(lo, hi)| ClassItem::Range(char::from(lo), char::from(hi))),
        );
        if include_high {
            items.push(ClassItem::Range('\u{80}', '\u{10ffff}'));
        }
    }
    Some(CharClass {
        negated: false,
        items,
        ops: Vec::new(),
    })
}

/// A consecutive run of this class that every successful path must consume.
pub(super) fn required_class_run_minimum(node: &Node, class: &CharClass) -> u32 {
    fn covered(source: &CharClass, target: &CharClass, ascii: Option<u128>) -> bool {
        source == target
            || ascii.is_some_and(|mask| {
                class_run_ranges(source).is_some_and(|(ranges, high)| {
                    !high
                        && ranges
                            .iter()
                            .all(|&(low, high)| (low..=high).all(|byte| (mask >> byte) & 1 != 0))
                })
            })
    }

    // The second fact is a minimum length only when every consumed character
    // belongs to the class. An optional separator must still break a run.
    fn measure(node: &Node, class: &CharClass, ascii: Option<u128>) -> (u32, Option<u32>) {
        let unit = |source: &CharClass, minimum| {
            if covered(source, class, ascii) {
                (minimum, Some(minimum))
            } else {
                (0, None)
            }
        };
        match node {
            Node::One(character) => unit(&CharClass::single(*character), 1),
            Node::Notone(character) => unit(&unit_to_class(&SingleUnit::Notone(*character)), 1),
            Node::Set(source) => unit(source, 1),
            Node::Multi(literal) => {
                let mut run = 0_u32;
                let mut longest = 0_u32;
                let mut whole = Some(0_u32);
                for character in literal.chars() {
                    if covered(&CharClass::single(character), class, ascii) {
                        run = run.saturating_add(1);
                        longest = longest.max(run);
                        whole = whole.map(|length| length.saturating_add(1));
                    } else {
                        run = 0;
                        whole = None;
                    }
                }
                (longest, whole)
            }
            Node::SingleLoop { max: 0, .. } | Node::Loop { max: 0, .. } => (0, Some(0)),
            Node::SingleLoop {
                unit: source, min, ..
            } => unit(&unit_to_class(source), *min),
            Node::Capture { child, .. } | Node::Atomic(child) => measure(child, class, ascii),
            Node::Loop { child, min, .. } => {
                let (run, whole) = measure(child, class, ascii);
                let whole = whole.map(|length| length.saturating_mul(*min));
                let run = if *min == 0 { 0 } else { run };
                (run.max(whole.unwrap_or(0)), whole)
            }
            Node::Concatenate(children) => {
                let mut longest = 0;
                let mut adjacent = 0_u32;
                let mut whole = Some(0_u32);
                for child in children {
                    let (run, length) = measure(child, class, ascii);
                    longest = longest.max(run);
                    whole = whole
                        .zip(length)
                        .map(|(left, right)| left.saturating_add(right));
                    adjacent = length.map_or(0, |length| adjacent.saturating_add(length));
                    longest = longest.max(adjacent);
                }
                (longest, whole)
            }
            Node::Alternate(branches) => branches
                .iter()
                .map(|branch| measure(branch, class, ascii))
                .reduce(|(run, whole), (other_run, other_whole)| {
                    (
                        run.min(other_run),
                        whole.zip(other_whole).map(|(a, b)| a.min(b)),
                    )
                })
                .unwrap_or((0, Some(0))),
            Node::Empty
            | Node::Anchor(_)
            | Node::Boundary(_)
            | Node::Lookaround { .. }
            | Node::MatchStartReset => (0, Some(0)),
            _ => (0, None),
        }
    }

    let ascii = class_run_ranges(class)
        .filter(|(_, high)| !high)
        .map(|(ranges, _)| {
            ranges.iter().fold(0_u128, |mask, &(low, high)| {
                (low..=high).fold(mask, |mask, byte| mask | (1 << byte))
            })
        });
    measure(node, class, ascii).0
}

/// A character class from which every match must consume at least one member.
///
/// Concatenation needs only one required child. Alternation unions the required
/// classes of every branch: a match takes one branch, and therefore consumes a
/// member of that union. Nullable loops contribute nothing.
pub(super) fn required_character_classes(node: &Node) -> Vec<CharClass> {
    let unit_class = |unit: &SingleUnit| match unit {
        SingleUnit::One(character) => CharClass::single(*character),
        SingleUnit::Notone(character) => CharClass {
            negated: true,
            items: vec![ClassItem::Range(*character, *character)],
            ops: Vec::new(),
        },
        SingleUnit::Set(class) => class.clone(),
    };

    match node {
        Node::One(character) => vec![CharClass::single(*character)],
        Node::Multi(literal) => literal
            .chars()
            .next()
            .map(CharClass::single)
            .into_iter()
            .collect(),
        Node::Set(class) => vec![class.clone()],
        Node::Notone(character) => vec![CharClass {
            negated: true,
            items: vec![ClassItem::Range(*character, *character)],
            ops: Vec::new(),
        }],
        Node::SingleLoop { unit, min, .. } if *min > 0 => vec![unit_class(unit)],
        Node::Concatenate(children) => children
            .iter()
            .flat_map(required_character_classes)
            .collect(),
        Node::Alternate(branches) => {
            let branch_required: Vec<_> = branches.iter().map(required_character_classes).collect();
            let Some(first) = branch_required.first() else {
                return Vec::new();
            };
            let mut indexed = FastHashMap::default();
            for (branch_index, branch) in branch_required.iter().enumerate() {
                for class in branch {
                    let (count, last_branch) = indexed.entry(class).or_insert((0usize, usize::MAX));
                    if *last_branch != branch_index {
                        *count += 1;
                        *last_branch = branch_index;
                    }
                }
            }
            let mut common: Vec<_> = first
                .iter()
                .filter(|required| indexed[*required].0 == branch_required.len())
                .cloned()
                .collect();

            let score = |class: &CharClass| {
                class_run_ranges(class).map_or((usize::MAX, u32::MAX), |(ranges, include_high)| {
                    let width = ranges
                        .iter()
                        .map(|(lo, hi)| usize::from(*hi - *lo) + 1)
                        .sum::<usize>()
                        + usize::from(include_high) * 256;
                    let frequency = ranges
                        .iter()
                        .flat_map(|&(lo, hi)| lo..=hi)
                        .map(|byte| u32::from(byte_rank(byte)))
                        .min()
                        .unwrap_or(u32::MAX);
                    (width, frequency)
                })
            };
            let scores: FastHashMap<_, _> =
                indexed.keys().map(|class| (*class, score(class))).collect();
            let Some(alternatives) = branch_required
                .iter()
                .map(|branch| {
                    let candidates: Vec<_> = branch
                        .iter()
                        .filter(|candidate| !common.contains(candidate))
                        .collect();
                    let has_unique_selective = candidates
                        .iter()
                        .any(|candidate| indexed[*candidate].0 == 1 && scores[*candidate].0 <= 16);
                    candidates
                        .into_iter()
                        .min_by_key(|candidate| {
                            let (width, frequency) = scores[*candidate];
                            (
                                usize::from(has_unique_selective && indexed[*candidate].0 > 1),
                                frequency,
                                width,
                            )
                        })
                        .cloned()
                })
                .collect::<Option<Vec<_>>>()
            else {
                return common;
            };
            if let Some(alternative) = required_class_union(&alternatives) {
                common.push(alternative);
            }
            // A narrow requirement need not reject the same misses as a broad
            // complement. Keep both proofs without expanding the branch product.
            if branch_required.iter().flatten().any(|class| class.negated) {
                for seed in first {
                    let mut union = seed.clone();
                    let mut complete = true;
                    for branch in &branch_required[1..] {
                        let next = branch
                            .iter()
                            .filter_map(|class| {
                                required_class_union(&[union.clone(), class.clone()])
                            })
                            .min_by_key(&score);
                        let Some(next) = next else {
                            complete = false;
                            break;
                        };
                        union = next;
                    }
                    if complete && !common.contains(&union) {
                        common.push(union);
                    }
                }
            }
            common
        }
        Node::Loop { child, min, .. } if *min > 0 => required_character_classes(child),
        Node::Capture { child, .. } | Node::Atomic(child) => required_character_classes(child),
        Node::Lookaround {
            negative: false,
            behind: false,
            child,
        } => required_character_classes(child),
        Node::BackreferenceConditional { yes, no, .. } => {
            let (Some(required), Some(no_required)) = (
                required_character_classes(yes).into_iter().next(),
                required_character_classes(no).into_iter().next(),
            ) else {
                return Vec::new();
            };
            required_class_union(&[required, no_required])
                .into_iter()
                .collect()
        }
        Node::ExpressionConditional { yes, no, .. } => {
            let (Some(required), Some(no_required)) = (
                required_character_classes(yes).into_iter().next(),
                required_character_classes(no).into_iter().next(),
            ) else {
                return Vec::new();
            };
            required_class_union(&[required, no_required])
                .into_iter()
                .collect()
        }
        _ => Vec::new(),
    }
}

/// Build `match`-pattern arms for a list of inclusive char ranges (single-char
/// ranges become a bare char pattern). The compiler lowers these to an efficient
/// jump-table / binary-search membership test.
pub(super) fn range_match_arms(ranges: &[(char, char)]) -> Vec<TokenStream> {
    ranges
        .iter()
        .map(|(lo, hi)| {
            if lo == hi {
                let lit = Literal::character(*lo);
                quote! { #lit }
            } else {
                let lo = Literal::character(*lo);
                let hi = Literal::character(*hi);
                quote! { #lo..=#hi }
            }
        })
        .collect()
}

/// Statements that save every capture slot reachable inside `child`, and the
/// matching statements that restore them.
///
/// Needed at any construct that runs a subexpression against `accept` rather
/// than against the real continuation. There are **four**, and all four need it:
/// atomic groups, lookarounds, the condition of an expression conditional, and
/// the body of an atomic general loop. Such a construct truncates the
/// continuation chain, so the per-group rollback in `emit_capture` never fires
/// for groups inside it: their continuation is `accept`, which always succeeds.
/// Without an explicit restore at the boundary, a capture made inside would stay
/// visible even after the enclosing branch failed and a later alternative
/// matched.
///
/// Note that auto-atomicity reaches the loop case through
/// `Node::Loop { kind: Atomic }` rather than `Node::Atomic(Node::Loop { .. })`,
/// so the guard is required on both spellings or the same logical construct gets
/// opposite treatment depending on which pass produced it.
pub(super) fn capture_save_restore(
    child: &Node,
    layout: CaptureLayout,
) -> (Vec<TokenStream>, Vec<TokenStream>) {
    let slots = capture_slot_numbers(child);

    let stmts = |f: fn(CaptureSlot, &Ident) -> TokenStream| -> Vec<TokenStream> {
        slots
            .iter()
            .map(|n| {
                let slot = layout
                    .user_slot(*n)
                    .expect("capture rollback names an allocated operation slot");
                let var = Ident::new(&format!("saved_{n}"), Span::call_site());
                f(slot, &var)
            })
            .collect()
    };

    (
        stmts(|slot, var| quote! { let #var = caps[#slot]; }),
        stmts(|slot, var| quote! { caps[#slot] = #var; }),
    )
}

/// Every capture slot a subexpression writes, in slot order and without
/// repeats.
///
/// "Writes" includes `\K`, which records the reported match start in slot 0 and
/// rolls it back exactly as a group does. Anything that has to undo a
/// subexpression's effect on `caps` has to undo that too, so the two belong in
/// one list rather than in two that could drift apart.
pub(super) fn capture_slot_numbers(child: &Node) -> Vec<u32> {
    let mut slots = Vec::new();
    child.capture_numbers(&mut slots);
    if has_match_start_reset(child) {
        slots.push(MATCH_START_SLOT_U32);
    }
    slots.sort_unstable();
    slots.dedup();
    slots
}

/// Fast "find next candidate start" strategy for narrowing full-match attempts.
#[derive(Clone, Debug)]
#[cfg_attr(test, derive(PartialEq))]
pub(crate) enum StartOpt {
    /// Pattern is anchored to the start of input; only position 0 is viable.
    AnchoredStart,
    /// Pattern is anchored to the start of a newline-delimited line.
    LineStart,
    /// Every match begins with this literal char sequence (case-sensitive).
    Literal(Vec<char>),
    /// Every match begins with one of these literals (Aho-Corasick prefilter).
    Literals { literals: Vec<String>, ci: bool },
    /// Every match begins with a char in this set (OR of classes).
    FirstSet(Vec<CharClass>),
    /// Every match begins with at least `min` consecutive characters of one
    /// class, whose ASCII members are exactly `ranges` (plus every high byte
    /// when `include_high`). Scan for a run rather than for a member.
    ClassRun {
        ranges: Vec<(u8, u8)>,
        include_high: bool,
        min: u32,
        variable: bool,
    },
    /// The same requirement as [`StartOpt::ClassRun`], for a class a byte scan
    /// cannot measure: its ASCII membership is not exactly known, or it takes
    /// some high characters and not others, so whether a byte continues the run
    /// can only be settled by decoding. Scan for the run in characters.
    CharClassRun { class: CharClass, min: u32 },
    /// No useful narrowing.
    None,
}

/// The shortest leading class run worth scanning for.
///
/// The saving per rejected position is proportional to `min` -- that is the work
/// the match attempt would have done before failing -- while the cost is one
/// bounded window scan per run whatever `min` is. So there is a floor below
/// which the extra scan does not pay, and it is not zero.
///
/// Measured by sweeping this constant, every case run with the scan and without
/// it. `run/min-*` is `[A-Za-z0-9+/]{n}` over the log corpus, whose natural runs
/// of that class are two to eight bytes; the two prose cases are `[a-z]{n}` over
/// English text, where words average five letters and a low threshold therefore
/// has nothing to skip:
///
///   `run/min-2`            2,188,417 -> 3,202,627  (1.46x slower)
///   `run/min-4`            2,355,951 -> 2,252,633  (1.05x faster)
///   `prefilter/none-hit`   2,103,152 -> 1,506,599  (1.40x faster)
///   `run/min-8`            4,554,590 -> 1,627,958  (2.80x faster)
///   `run/word-8`           4,218,943 ->   880,197  (4.79x faster)
///   `run/min-16`           4,575,201 -> 1,491,133  (3.07x faster)
///   `run/min-32`           9,272,941 ->   885,647  (10.5x faster)
///
/// So 4 is the smallest minimum that wins, and it wins on prose as well as on
/// the corpus the optimisation was built for. At 2 the required run is short
/// enough to occur naturally everywhere, so the scan confirms rather than skips,
/// and confirming costs more than the attempt it replaces.
///
/// The win grows steeply with the minimum, which is the point: a long
/// requirement is exactly what makes the unscanned form slow, because every
/// rejected position pays for the whole of it.
///
/// The shape that used to lose is a haystack that is a single unbroken run,
/// where there is nothing to skip and the window scan re-read bytes the loop was
/// about to read anyway. That cost is gone: the confirmed run is now handed to
/// the loop rather than rediscovered by it, which took `loop/bounded-large`
/// (`[a-z]{40}` over all-lowercase text) from 1,888,671 to 360,414. The sweep
/// above therefore understates every row; see `DESIGN.md` for the fusion and the
/// three conditions it holds to.
const MIN_CLASS_RUN: u32 = 4;

/// If every match must open with a run of one character class, return the class
/// and the least number of characters that run must contain.
///
/// Leading zero-width assertions are skipped: they consume nothing, so the run
/// still has to start at the match start. Anything that can consume — including
/// a lookaround, which this deliberately does not look inside — ends the search.
pub(super) fn leading_class_run(node: &Node) -> Option<(&CharClass, u32, u32)> {
    leading_class_run_at_least(node, MIN_CLASS_RUN)
}

pub(super) fn leading_class_run_at_least(
    node: &Node,
    minimum: u32,
) -> Option<(&CharClass, u32, u32)> {
    match node {
        Node::SingleLoop {
            unit: SingleUnit::Set(cc),
            min,
            max,
            ..
        } if *min >= minimum => Some((cc, *min, *max)),
        Node::Capture { child, .. } | Node::Atomic(child) => {
            leading_class_run_at_least(child, minimum)
        }
        Node::Concatenate(v) => v
            .iter()
            .find(|n| !matches!(n, Node::Boundary(_) | Node::Anchor(_)))
            .and_then(|child| leading_class_run_at_least(child, minimum)),
        _ => None,
    }
}

/// An unbounded single-unit run at the first consuming position whose
/// continuation is substantial enough to make failed retries expensive.
///
/// After a complete attempt from the beginning of such a run fails, an attempt
/// from inside the same run cannot succeed: it can only offer a suffix of the
/// iterations and continuations the earlier attempt already exhausted. Capture
/// reads are excluded by the caller because changing the run's captured prefix
/// can change a later backreference.
pub(super) fn leading_unbounded_unit(node: &Node) -> Option<&SingleUnit> {
    leading_unbounded_unit_with_assertions(node, true)
}

/// Unlike a content guard, skipping failed starts must not skip a leading
/// assertion whose answer can change inside the run, or an atomic cut that
/// prevents the earlier attempt from exhausting the continuation.
pub(super) fn retryable_leading_unbounded_unit(node: &Node) -> Option<&SingleUnit> {
    leading_unbounded_unit_with_assertions(node, false)
}

fn leading_unbounded_unit_with_assertions(
    node: &Node,
    skip_assertions: bool,
) -> Option<&SingleUnit> {
    visit_leading_unbounded_unit(node, false, skip_assertions)
}

fn leading_unbounded_unit_in_sequence(
    children: &[Node],
    has_continuation: bool,
    skip_assertions: bool,
) -> Option<&SingleUnit> {
    let first = children.iter().position(|child| match child {
        Node::Empty => false,
        Node::Anchor(_) | Node::Boundary(_) => !skip_assertions,
        _ => true,
    })?;
    let suffix = &children[first + 1..];
    let substantial = !matches!(
        suffix,
        [] | [Node::One(_)
            | Node::Notone(_)
            | Node::Set(_)
            | Node::Lookaround { negative: true, .. }]
    );
    visit_leading_unbounded_unit(
        &children[first],
        has_continuation || substantial,
        skip_assertions,
    )
}

fn visit_leading_unbounded_unit(
    node: &Node,
    has_continuation: bool,
    skip_assertions: bool,
) -> Option<&SingleUnit> {
    match node {
        Node::SingleLoop {
            unit,
            max: INFINITE,
            kind,
            ..
        } if has_continuation && (skip_assertions || *kind != LoopKind::Atomic) => Some(unit),
        Node::Capture { child, .. } => {
            visit_leading_unbounded_unit(child, has_continuation, skip_assertions)
        }
        Node::Atomic(child) if skip_assertions => {
            visit_leading_unbounded_unit(child, has_continuation, skip_assertions)
        }
        Node::Loop {
            child, min, kind, ..
        } if *min > 0 && (skip_assertions || *kind != LoopKind::Atomic) => {
            visit_leading_unbounded_unit(child, has_continuation, skip_assertions)
        }
        Node::Concatenate(children) => {
            leading_unbounded_unit_in_sequence(children, has_continuation, skip_assertions)
        }
        _ => None,
    }
}

/// Whether the first consuming run is reduced as `X X*` rather than `X+`.
///
/// Some dialect reductions preserve the mandatory first character separately.
/// This shape has the same expensive dense start set as one unbounded run, but
/// it cannot use [`leading_unbounded_unit`] because its first node is a leaf.
pub(super) fn has_split_leading_unbounded_unit(node: &Node) -> bool {
    fn leaf_unit(node: &Node) -> Option<SingleUnit> {
        match node {
            Node::One(character) => Some(SingleUnit::One(*character)),
            Node::Notone(character) => Some(SingleUnit::Notone(*character)),
            Node::Set(class) => Some(SingleUnit::Set(class.clone())),
            _ => None,
        }
    }

    match node {
        Node::Capture { child, .. } | Node::Atomic(child) => {
            has_split_leading_unbounded_unit(child)
        }
        Node::Concatenate(children) => {
            let mut consuming = children.iter().filter(|child| {
                !matches!(child, Node::Anchor(_) | Node::Boundary(_) | Node::Empty)
            });
            let (Some(first), Some(second)) = (consuming.next(), consuming.next()) else {
                return false;
            };
            let Some(first_unit) = leaf_unit(first) else {
                return has_split_leading_unbounded_unit(first);
            };
            matches!(
                second,
                Node::SingleLoop {
                    unit,
                    max: INFINITE,
                    ..
                } if *unit == first_unit
            )
        }
        _ => false,
    }
}

fn starts_with_unbounded_unit(node: &Node) -> bool {
    match node {
        Node::SingleLoop { max: INFINITE, .. } => true,
        Node::Loop {
            child,
            max: INFINITE,
            ..
        } => crate::reduce::min_length(child) > 0,
        Node::Loop { child, .. } | Node::Capture { child, .. } | Node::Atomic(child) => {
            starts_with_unbounded_unit(child)
        }
        Node::Concatenate(children) => {
            for child in children {
                if starts_with_unbounded_unit(child) {
                    return true;
                }
                if !node_nullable(child) {
                    return false;
                }
            }
            false
        }
        _ => false,
    }
}

/// Whether the first consuming node is a nullable unbounded single-unit run.
///
/// This is narrower than general nullability: it identifies patterns such as
/// `,*\s*DEV_` whose required literal is hidden behind dense optional runs,
/// without adding a guard to ordinary bounded or mandatory repetitions. A
/// skippable prefix before a [`leading_unbounded_unit`] counts as well.
pub(super) fn has_leading_nullable_unbounded_unit(node: &Node) -> bool {
    match node {
        Node::SingleLoop {
            min: 0,
            max: INFINITE,
            ..
        } => true,
        Node::Loop {
            child,
            min: 0,
            max: INFINITE,
            ..
        } => crate::reduce::min_length(child) > 0,
        Node::Loop { child, min: 0, .. } => starts_with_unbounded_unit(child),
        Node::Capture { child, .. } | Node::Atomic(child) => {
            has_leading_nullable_unbounded_unit(child)
        }
        Node::Concatenate(children) => {
            for (index, child) in children.iter().enumerate() {
                if has_leading_nullable_unbounded_unit(child) {
                    return true;
                }
                if !node_nullable(child) {
                    // A skippable prefix leaves the next leading run just as dense.
                    return leading_unbounded_unit_in_sequence(&children[index..], false, true)
                        .is_some();
                }
            }
            false
        }
        _ => false,
    }
}

/// Whether the pattern can enter an unbounded leading single-unit run,
/// including through an alternation branch or past leading assertions.
pub(super) fn has_leading_unbounded_run(node: &Node) -> bool {
    if leading_unbounded_unit(node).is_some()
        || has_split_leading_unbounded_unit(node)
        || has_leading_nullable_unbounded_unit(node)
    {
        return true;
    }
    match node {
        Node::Capture { child, .. } | Node::Atomic(child) => has_leading_unbounded_run(child),
        Node::Alternate(branches) => branches.iter().any(has_leading_unbounded_run),
        Node::Concatenate(children) => {
            for child in children {
                if matches!(child, Node::Empty | Node::Anchor(_) | Node::Boundary(_)) {
                    continue;
                }
                if has_leading_unbounded_run(child) {
                    return true;
                }
                if !node_nullable(child) {
                    return false;
                }
            }
            false
        }
        _ => false,
    }
}

/// Whether a node can match the empty string.
pub(super) fn node_nullable(node: &Node) -> bool {
    crate::reduce::min_length(node) == 0
}

/// Whether a literal can drive the `&str`-based prefilters in byte mode.
///
/// Those prefilters (Aho-Corasick, Teddy, `CiSubstring`) take `&str` and search
/// its UTF-8 bytes, but a byte-mode literal is Latin-1 — one `char` per byte. The
/// two encodings agree exactly when the literal is ASCII, so a non-ASCII literal
/// forgoes those prefilters rather than searching for the wrong bytes.
///
/// [`literal_needle`] is the way out for the prefilters that take bytes directly:
/// they need no restriction at all, because the literal can simply be encoded as
/// what it means.
pub(super) fn literal_prefilter_ok(bytes: bool, literal: &str) -> bool {
    !bytes || literal.is_ascii()
}

/// Encode a literal into the haystack bytes it stands for.
///
/// In text mode a literal is UTF-8, exactly as it appears in a `&str` haystack.
/// In byte mode each `char` is one byte, so it is *truncated* rather than encoded:
/// `\x89` means the single byte `0x89`, not the two UTF-8 bytes `C2 89`. Byte mode
/// rejects any literal that would not round-trip, so the truncation is lossless.
pub(super) fn literal_needle(bytes: bool, literal: &str) -> Vec<u8> {
    if bytes {
        literal.chars().map(|c| c as u8).collect()
    } else {
        literal.as_bytes().to_vec()
    }
}

/// Compute a leading-start optimization for a forward pattern.
pub(super) fn compute_start_opt(root: &Node, bytes: bool) -> StartOpt {
    if anchored_to_start(root) {
        return StartOpt::AnchoredStart;
    }
    if anchored_to_line(root) {
        return StartOpt::LineStart;
    }
    // A set of leading literals (covers alternations and case-insensitive folded
    // literals) → Aho-Corasick prefilter; a single case-sensitive literal → memmem.
    if let Some((literals, ci)) = leading_literal_set(root)
        && literals.iter().all(|s| !s.is_empty())
    {
        // `Substring` searches raw bytes, so the single case-sensitive literal
        // needs no byte-mode restriction. The multi-literal and case-insensitive
        // prefilters still take `&str`, so those keep it.
        if literals.len() == 1 && !ci {
            return StartOpt::Literal(literals[0].chars().collect());
        }

        if literals.iter().all(|s| literal_prefilter_ok(bytes, s)) {
            return StartOpt::Literals { literals, ci };
        }
    }
    // `leading_literal` never yields an empty literal (its only `Some` shapes are a
    // non-empty `One`/`Multi`/concatenation), so an emptiness guard here would be
    // dead — and any mutation of it therefore equivalent. Omit it entirely.
    if let Some(lit) = leading_literal(root) {
        return StartOpt::Literal(lit);
    }
    if !node_nullable(root)
        && let Some(set) = first_chars(root)
        && !set.is_empty()
    {
        // A leading run beats a leading member whenever the pattern demands
        // one: scanning for the run visits each byte a bounded number of times
        // however dense the class is, where scanning for a member hands the
        // backtracker a candidate at nearly every position of a dense one.
        if let Some((cc, min, max)) = leading_class_run(root)
            && let Some((ranges, include_high)) = class_run_ranges(cc)
        {
            return StartOpt::ClassRun {
                ranges,
                include_high,
                min,
                variable: min != max,
            };
        }
        // The byte scan refused, which for a `\p{...}` class is the common
        // case: it is neither exactly known on ASCII nor uniform on high
        // characters, so no byte test can say whether a byte continues the run.
        //
        // Falling back to `FirstSet` here throws the run requirement away
        // entirely, and the requirement is precisely what makes the pattern
        // slow without it -- every rejected position pays the whole minimum
        // before failing, so the search costs `min` passes over the haystack.
        // Measured on `\p{L}{8,13}` over Russian text, the cost was linear in
        // the minimum (4,845,555 instructions at `{8,13}`, 8,312,427 at
        // `{16,20}`), which is that redundancy and nothing else.
        //
        // So keep the requirement and pay a decode for it. Counting the run in
        // characters costs more per character than the byte scan does per byte,
        // but it visits each character a bounded number of times where the
        // unscanned form visits it `min` times.
        if let Some((cc, min, _)) = leading_class_run(root) {
            return StartOpt::CharClassRun {
                class: cc.clone(),
                min,
            };
        }
        return StartOpt::FirstSet(set);
    }
    StartOpt::None
}

pub(super) fn anchored_to_line(node: &Node) -> bool {
    match node {
        Node::Anchor(AnchorKind::Bol) => true,
        Node::Concatenate(v) => v.first().is_some_and(anchored_to_line),
        Node::Capture { child, .. } | Node::Atomic(child) => anchored_to_line(child),
        _ => false,
    }
}

pub(super) fn is_line_spanning_lazy_match(node: &Node) -> bool {
    fn unwrap(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => unwrap(child),
            _ => node,
        }
    }

    let Node::Concatenate(children) = node else {
        return false;
    };
    let [
        Node::Anchor(AnchorKind::Bol),
        lazy,
        optional @ ..,
        Node::Anchor(AnchorKind::Eol),
    ] = children.as_slice()
    else {
        return false;
    };
    matches!(
        unwrap(lazy),
        Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min: 1,
            max: INFINITE,
            kind: LoopKind::Lazy,
        } if class_is_universal(class)
    ) && optional
        .iter()
        .all(|child| matches!(child, Node::Loop { min: 0, max: 1, .. }))
}

pub(super) fn mandatory_suffix_after_optional_prefix(
    node: &Node,
    line_terminator: u8,
) -> Option<Node> {
    let Node::Concatenate(children) = node else {
        return None;
    };
    let split = children
        .iter()
        .take_while(|child| matches!(child, Node::Loop { min: 0, .. }))
        .count();
    if split == 0 || split == children.len() {
        return None;
    }
    let mut reads = FastHashSet::default();
    backref_reads(node, &mut reads);
    if !reads.is_empty() {
        return None;
    }
    let suffix = Node::concat(children[split..].to_vec());
    let single_match_end = match children.last() {
        Some(Node::Anchor(AnchorKind::End)) => true,
        Some(Node::Anchor(AnchorKind::EndZ)) => {
            crate::reduce::min_length(&suffix) > 0
                && readable_ascii_mask(&suffix)
                    .is_some_and(|mask| (mask >> line_terminator) & 1 == 0)
        }
        _ => false,
    };
    single_match_end.then_some(suffix)
}

/// A literal immediately after a repeated single unit at a multiline line
/// start.
///
/// This exact shape can search for the literal first, then walk backward over
/// the repeated unit to recover the earliest viable line start. Longer or
/// branching prefixes are left to the ordinary line scanner.
pub(super) fn line_start_run_literal(node: &Node) -> Option<(&SingleUnit, String, bool)> {
    fn unbounded_unit(node: &Node) -> Option<&SingleUnit> {
        match node {
            Node::SingleLoop {
                unit,
                max: INFINITE,
                ..
            } => Some(unit),
            Node::Capture { child, .. } | Node::Atomic(child) => unbounded_unit(child),
            _ => None,
        }
    }

    if let Node::Capture { child, .. } | Node::Atomic(child) = node {
        return line_start_run_literal(child);
    }
    let Node::Concatenate(children) = node else {
        return None;
    };

    let (unit, suffix_start) = match children.as_slice() {
        [Node::Anchor(AnchorKind::Bol), run, ..] => (unbounded_unit(run)?, 2),
        [Node::Capture { child, .. }, ..] => {
            let Node::Concatenate(prefix) = child.as_ref() else {
                return None;
            };
            let [Node::Anchor(AnchorKind::Bol), run] = prefix.as_slice() else {
                return None;
            };
            (unbounded_unit(run)?, 1)
        }
        _ => return None,
    };
    let suffix = Node::Concatenate(children[suffix_start..].to_vec());
    let (literal, ci) = extract_lit(&suffix)?;
    let literal: String = literal.into_iter().collect();
    Some((unit, literal, ci))
}

/// If `cc` is exactly an ASCII case pair `{x, X}`, return its lowercase letter.
pub(super) fn set_as_case_pair(cc: &CharClass) -> Option<char> {
    if cc.negated || cc.has_ops() || cc.items.len() != 2 {
        return None;
    }
    let mut chars = Vec::with_capacity(2);
    for it in &cc.items {
        match it {
            ClassItem::Range(lo, hi) if lo == hi && lo.is_ascii_alphabetic() => chars.push(*lo),
            _ => return None,
        }
    }
    let (a, b) = (chars[0], chars[1]);
    (a != b && a.eq_ignore_ascii_case(&b)).then(|| a.to_ascii_lowercase())
}

/// If `cc` is exactly one Unicode simple-fold orbit, return a representative.
pub(super) fn set_as_case_fold(cc: &CharClass) -> Option<char> {
    if let Some(c) = set_as_case_pair(cc) {
        return Some(c);
    }
    if cc.negated || cc.has_ops() {
        return None;
    }
    let mut chars = Vec::new();
    for item in &cc.items {
        let ClassItem::Range(lo, hi) = item else {
            return None;
        };
        for cp in (*lo as u32)..=(*hi as u32) {
            chars.push(char::from_u32(cp)?);
            if chars.len() > 4 {
                return None;
            }
        }
    }
    chars.sort_unstable();
    chars.dedup();
    let representative = *chars.first()?;
    let mut variants: Vec<char> = case_variants(representative).collect();
    variants.sort_unstable();
    variants.dedup();
    (variants.len() > 1 && chars == variants).then_some(representative)
}

/// Extract leading literal chars, skipping boundaries and treating exact simple
/// case-fold orbits as case-insensitive. Returns the chars plus whether folding
/// was used.
fn extract_lit_deep(node: &Node) -> Option<(Vec<char>, bool)> {
    fn append(node: &Node, out: &mut Vec<char>, ci: &mut bool) -> bool {
        match node {
            Node::One(c) => out.push(*c),
            Node::Multi(s) => out.extend(s.chars()),
            Node::Set(cc) => {
                let Some(c) = set_as_case_fold(cc) else {
                    return false;
                };
                out.push(c);
                *ci = true;
            }
            Node::Boundary(_) | Node::Anchor(_) if out.is_empty() => {}
            Node::Capture { child, .. } | Node::Atomic(child) => {
                return append(child, out, ci);
            }
            Node::Concatenate(children) => {
                for child in children {
                    if !append(child, out, ci) {
                        return false;
                    }
                }
            }
            _ => return false,
        }
        true
    }

    let mut out = Vec::new();
    let mut ci = false;
    append(node, &mut out, &mut ci);
    (!out.is_empty()).then_some((out, ci))
}

pub(super) fn extract_lit(node: &Node) -> Option<(Vec<char>, bool)> {
    match node {
        Node::One(c) => Some((vec![*c], false)),
        Node::Multi(s) => Some((s.chars().collect(), false)),
        Node::Set(cc) => set_as_case_fold(cc).map(|c| (vec![c], true)),
        Node::Capture { child, .. } | Node::Atomic(child) => extract_lit(child),
        Node::Loop { child, min, .. } if *min >= 1 => extract_lit(child),
        Node::Concatenate(children) => {
            let mut out = Vec::new();
            let mut ci = false;
            for child in children {
                match child {
                    Node::Boundary(_) | Node::Anchor(_) if out.is_empty() => continue,
                    Node::One(c) => out.push(*c),
                    Node::Multi(s) => out.extend(s.chars()),
                    Node::Set(cc) => match set_as_case_fold(cc) {
                        Some(c) => {
                            out.push(c);
                            ci = true;
                        }
                        None => break,
                    },
                    _ => break,
                }
            }
            (!out.is_empty()).then_some((out, ci))
        }
        _ => None,
    }
}

pub(super) fn extract_lit_variants(node: &Node) -> Option<Vec<(Vec<char>, bool)>> {
    if let Some(literal) = extract_lit_deep(node) {
        return Some(vec![literal]);
    }
    match node {
        Node::Alternate(branches) => {
            let mut variants = Vec::new();
            for branch in branches {
                variants.extend(extract_lit_variants(branch)?);
            }
            (!variants.is_empty()).then_some(variants)
        }
        Node::Capture { child, .. } | Node::Atomic(child) => extract_lit_variants(child),
        Node::Concatenate(children) => children
            .iter()
            .find(|child| !matches!(child, Node::Boundary(_) | Node::Anchor(_) | Node::Empty))
            .and_then(extract_lit_variants),
        _ => None,
    }
}

/// A set of leading literals such that every match begins with one of them
/// (one per alternation branch), plus whether to match case-insensitively.
pub(super) fn leading_literal_set(root: &Node) -> Option<(Vec<String>, bool)> {
    /// [`extract_lit_variants`], which also reads the first iteration of a
    /// loop that runs at least once.
    fn leading_lit_variants(node: &Node) -> Option<Vec<(Vec<char>, bool)>> {
        if let Some(variants) = extract_lit_variants(node) {
            return Some(variants);
        }
        match node {
            Node::Loop { child, min, .. } if *min > 0 => leading_lit_variants(child),
            Node::Capture { child, .. } | Node::Atomic(child) => leading_lit_variants(child),
            Node::Concatenate(children) => children
                .iter()
                .find(|child| !matches!(child, Node::Boundary(_) | Node::Anchor(_) | Node::Empty))
                .and_then(leading_lit_variants),
            Node::Alternate(branches) => {
                let mut variants = Vec::new();
                for branch in branches {
                    variants.extend(leading_lit_variants(branch)?);
                }
                (!variants.is_empty()).then_some(variants)
            }
            _ => None,
        }
    }

    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn finite_literal(node: &Node) -> bool {
        match peel(node) {
            Node::Empty | Node::One(_) | Node::Multi(_) => true,
            Node::Set(class) => set_as_case_fold(class).is_some(),
            Node::SingleLoop {
                unit: SingleUnit::One(_),
                max,
                ..
            } => *max <= 8,
            Node::Alternate(children) | Node::Concatenate(children) => {
                children.iter().all(finite_literal)
            }
            _ => false,
        }
    }

    if let Node::Concatenate(children) = peel(root)
        && let Some(first) = children
            .iter()
            .find(|child| !matches!(child, Node::Boundary(_) | Node::Anchor(_) | Node::Empty))
        && matches!(peel(first), Node::Concatenate(_))
    {
        return leading_literal_set(first);
    }

    if let Node::Concatenate(children) = peel(root)
        && let Some(start) = children
            .iter()
            .position(|child| !matches!(child, Node::Boundary(_) | Node::Anchor(_) | Node::Empty))
    {
        let first_is_alternate = matches!(peel(&children[start]), Node::Alternate(_));
        let is_ascii_set = |node: &Node| {
            matches!(
                peel(node),
                Node::Set(class) if !class.negated && !class.has_ops() && class.items.iter().all(|item| {
                    matches!(item, ClassItem::Range(lo, hi) if lo.is_ascii() && hi.is_ascii())
                })
            )
        };
        let short_factored_prefix = !first_is_alternate
            && finite_literal(&children[start])
            && crate::reduce::min_length(&children[start]) <= 2
            && start + 1 < children.len()
            && finite_literal(&children[start + 1])
            && ((matches!(peel(&children[start]), Node::One(_) | Node::Multi(_))
                && (matches!(peel(&children[start + 1]), Node::Alternate(_))
                    || is_ascii_set(&children[start + 1])))
                || (is_ascii_set(&children[start])
                    && matches!(peel(&children[start + 1]), Node::One(_) | Node::Multi(_))));
        if first_is_alternate || short_factored_prefix {
            let max_literals = if first_is_alternate { 32 } else { 8 };
            let end = (start..children.len().min(start + 16))
                .take_while(|&at| finite_literal(&children[at]))
                .last()
                .map_or(start, |last| last + 1);
            for end in (start + 2..=end).rev() {
                let prefix = Node::Concatenate(children[start..end].to_vec());
                if let Some(set) = super::regex::as_pure_literal_set(&prefix)
                    && set.sequence.original.len() <= max_literals
                    && set.sequence.original.iter().all(|literal| {
                        !literal.is_empty() && (first_is_alternate || literal.len() >= 2)
                    })
                {
                    return Some((set.sequence.original, set.case_insensitive));
                }
            }
        }
        // When a finite leading alternation has 1-byte arms followed by a
        // node with finite ASCII leading variants, extend only the 1-byte arms
        // with 2-byte prefixes of the next child so every resulting literal is
        // at least 2 bytes long.
        if first_is_alternate
            && finite_literal(&children[start])
            && start + 1 < children.len()
            && let Some(head) = super::regex::as_pure_literal_set(&children[start])
            && head.sequence.original.len() <= 16
            && head
                .sequence
                .original
                .iter()
                .all(|literal| !literal.is_empty() && literal.is_ascii())
            && head
                .sequence
                .original
                .iter()
                .any(|literal| literal.len() == 1)
        {
            fn expand_ascii_case(
                literals: &[String],
                case_insensitive: bool,
                limit: usize,
            ) -> Option<Vec<String>> {
                if !case_insensitive {
                    return Some(literals.to_vec());
                }
                let mut out = Vec::new();
                for literal in literals {
                    let mut variants = vec![String::new()];
                    for ch in literal.chars() {
                        if ch.is_ascii_alphabetic() {
                            let lo = ch.to_ascii_lowercase();
                            let hi = ch.to_ascii_uppercase();
                            let mut next = Vec::with_capacity(variants.len() * 2);
                            for prefix in variants {
                                let mut a = prefix.clone();
                                a.push(lo);
                                next.push(a);
                                let mut b = prefix;
                                b.push(hi);
                                next.push(b);
                                if out.len() + next.len() > limit {
                                    return None;
                                }
                            }
                            variants = next;
                        } else {
                            for prefix in &mut variants {
                                prefix.push(ch);
                            }
                        }
                    }
                    out.extend(variants);
                    if out.len() > limit {
                        return None;
                    }
                }
                out.sort();
                out.dedup();
                Some(out)
            }
            fn peel_positive(node: &Node) -> (&Node, u32) {
                match node {
                    Node::Capture { child, .. } | Node::Atomic(child) => peel_positive(child),
                    Node::Loop { child, min, .. } if *min > 0 => {
                        let (inner, inner_min) = peel_positive(child);
                        (inner, min.saturating_mul(inner_min))
                    }
                    _ => (node, 1),
                }
            }
            let head_literals =
                expand_ascii_case(&head.sequence.original, head.case_insensitive, 16);
            let (next_inner, next_min) = peel_positive(&children[start + 1]);
            let next_prefixes: Option<Vec<String>> = super::regex::as_pure_literal_set(next_inner)
                .filter(|next| {
                    !next.sequence.original.is_empty()
                        && next
                            .sequence
                            .original
                            .iter()
                            .all(|literal| !literal.is_empty() && literal.is_ascii())
                })
                .and_then(|next| {
                    let truncated: Vec<String> = next
                        .sequence
                        .original
                        .into_iter()
                        .map(|literal| literal.chars().take(2).collect())
                        .collect();
                    let mut expanded = expand_ascii_case(&truncated, next.case_insensitive, 16)?;
                    if next_min >= 2 && expanded.iter().any(|prefix| prefix.len() == 1) {
                        let mut doubled = Vec::new();
                        for first in &expanded {
                            if first.len() >= 2 {
                                doubled.push(first.clone());
                            } else {
                                for second in &expanded {
                                    let mut pair = String::with_capacity(2);
                                    pair.push_str(first);
                                    if let Some(ch) = second.chars().next() {
                                        pair.push(ch);
                                    }
                                    doubled.push(pair);
                                }
                            }
                        }
                        doubled.sort();
                        doubled.dedup();
                        if doubled.len() <= 16 {
                            expanded = doubled;
                        }
                    }
                    Some(expanded)
                })
                .or_else(|| {
                    let next_variants = leading_lit_variants(&children[start + 1])?;
                    (!next_variants.is_empty()
                        && next_variants.iter().all(|(chars, folded)| {
                            !folded && !chars.is_empty() && chars.iter().all(char::is_ascii)
                        }))
                    .then(|| {
                        next_variants
                            .into_iter()
                            .map(|(chars, _)| chars.into_iter().take(2).collect())
                            .collect()
                    })
                });
            if let (Some(head_literals), Some(mut next_prefixes)) = (head_literals, next_prefixes) {
                next_prefixes.sort();
                next_prefixes.dedup();
                let mut extended = Vec::new();
                for literal in head_literals {
                    if literal.len() >= 2 {
                        extended.push(literal);
                    } else {
                        for suffix in &next_prefixes {
                            let mut combined = String::with_capacity(literal.len() + suffix.len());
                            combined.push_str(&literal);
                            combined.push_str(suffix);
                            extended.push(combined);
                        }
                    }
                }
                extended.sort();
                extended.dedup();
                if extended.len() <= 16 && extended.iter().all(|literal| literal.len() >= 2) {
                    return Some((extended, false));
                }
            }
        }
    }

    let variants = leading_lit_variants(root)?;
    let mut lits = Vec::with_capacity(variants.len());
    let mut ci = false;
    for (chars, folded) in variants {
        ci |= folded;
        let literal: String = chars.into_iter().collect();
        if !lits.contains(&literal) {
            lits.push(literal);
        }
    }
    Some((lits, ci))
}

/// [`leading_literal_set`] for the matches that start after the first byte of
/// the haystack, which no top-level branch anchored to the start can begin.
pub(super) fn leading_literal_set_after_start(root: &Node) -> Option<(Vec<String>, bool)> {
    match root {
        Node::Capture { child, .. } | Node::Atomic(child) => leading_literal_set_after_start(child),
        Node::Alternate(branches) if branches.iter().any(anchored_to_start) => {
            let unanchored: Vec<Node> = branches
                .iter()
                .filter(|branch| !anchored_to_start(branch))
                .cloned()
                .collect();
            if unanchored.is_empty() {
                return None;
            }
            leading_literal_set(&Node::Alternate(unanchored))
        }
        _ => leading_literal_set(root),
    }
}

/// The most bytes one match attempt can read, when the pattern's own width
/// proves a ceiling at all.
///
/// This is the second factor of a restarting candidate's work equation --
/// `candidate positions × validation distance` -- and the only one a pattern
/// can bound statically: a match of at most `w` characters reads at most
/// `4 * w` bytes (UTF-8's longest encoding), whatever the haystack is. An
/// unbounded width returns `None`, which is what keeps a per-position retry
/// from claiming a per-byte worst case it cannot prove; see
/// [`ComplexityBound::LinearWithRestart`](crate::emit::plan::ComplexityBound::LinearWithRestart).
pub(super) fn bounded_match_bytes(node: &Node) -> Option<u32> {
    let (_, max_chars) = node.width();
    (max_chars != INFINITE).then(|| max_chars.saturating_mul(4).max(1))
}

/// Whether the pattern requires matching at the very start of input.
///
/// Leading zero-width assertions (such as `$^` or `\b\A`) consume no input
/// before the `\A` anchor, so the whole concatenation still cannot match past
/// offset 0.
pub(super) fn anchored_to_start(node: &Node) -> bool {
    match node {
        Node::Anchor(AnchorKind::Beginning) => true,
        Node::Concatenate(v) => {
            for part in v {
                if anchored_to_start(part) {
                    return true;
                }
                if !matches!(part, Node::Empty | Node::Anchor(_) | Node::Boundary(_)) {
                    break;
                }
            }
            false
        }
        Node::Capture { child, .. } | Node::Atomic(child) => anchored_to_start(child),
        Node::Loop { child, min, .. } if *min >= 1 => anchored_to_start(child),
        Node::Alternate(branches) => !branches.is_empty() && branches.iter().all(anchored_to_start),
        _ => false,
    }
}

#[expect(
    clippy::option_option,
    reason = "the outer option reports applicability and the inner option reports a match or retained node"
)]
/// The pattern as a match attempt past position 0 sees it, or `None` when it
/// has no `\A` to remove.
///
/// A forward attempt never moves left, so an attempt that starts after
/// position 0 fails every `\A` it reaches. Removing each path through one
/// leaves exactly the matches such an attempt can find, and [`Node::Nothing`]
/// when none is left. Lookarounds keep their `\A`, which only keeps a dead
/// path. Conditionals and subroutine calls decline, because a call can reach
/// an anchor this walk does not follow.
pub(super) fn without_input_start(root: &Node) -> Option<Node> {
    /// The outer `None` declines. The inner `None` is a path that cannot match.
    fn prune(node: &Node, changed: &mut bool) -> Option<Option<Node>> {
        Some(match node {
            Node::Anchor(AnchorKind::Beginning) => {
                *changed = true;
                None
            }
            Node::SubroutineCall { .. }
            | Node::BackreferenceConditional { .. }
            | Node::ExpressionConditional { .. } => return None,
            Node::Concatenate(children) => {
                let mut kept = Vec::with_capacity(children.len());
                for child in children {
                    match prune(child, changed)? {
                        Some(child) => kept.push(child),
                        None => return Some(None),
                    }
                }
                Some(Node::Concatenate(kept))
            }
            Node::Alternate(branches) => {
                let mut kept = Vec::with_capacity(branches.len());
                for branch in branches {
                    kept.extend(prune(branch, changed)?);
                }
                match kept.len() {
                    0 => None,
                    1 => kept.pop(),
                    _ => Some(Node::Alternate(kept)),
                }
            }
            Node::Loop {
                child,
                min,
                max,
                kind,
            } => match prune(child, changed)? {
                Some(child) => Some(Node::Loop {
                    child: Box::new(child),
                    min: *min,
                    max: *max,
                    kind: *kind,
                }),
                None => (*min == 0).then_some(Node::Empty),
            },
            Node::Capture {
                number,
                name,
                child,
            } => prune(child, changed)?.map(|child| Node::Capture {
                number: *number,
                name: name.clone(),
                child: Box::new(child),
            }),
            Node::Atomic(child) => {
                prune(child, changed)?.map(|child| Node::Atomic(Box::new(child)))
            }
            _ => Some(node.clone()),
        })
    }
    let mut changed = false;
    let pruned = prune(root, &mut changed)?;
    changed.then(|| pruned.unwrap_or(Node::Nothing))
}

#[expect(
    clippy::option_option,
    reason = "the outer option reports applicability and the inner option reports a match or retained node"
)]
/// The pattern as a match attempt at a position that is not a line start sees
/// it, or `None` when it has no leading multiline `^` to remove.
///
/// Only a `^` reached before the attempt consumes anything is tested at the
/// attempt's own start, so only those are removed: the head of a
/// concatenation, each branch of an alternation, and the inside of a group. A
/// `^` behind a loop or after consumed text can still hold, so it stays.
/// Returns [`Node::Nothing`] when every path needs a leading `^`.
pub(super) fn without_leading_line_start(root: &Node) -> Option<Node> {
    /// The outer `None` declines. The inner `None` is a path that cannot match.
    fn prune(node: &Node, changed: &mut bool) -> Option<Option<Node>> {
        Some(match node {
            Node::Anchor(AnchorKind::Bol) => {
                *changed = true;
                None
            }
            Node::SubroutineCall { .. }
            | Node::BackreferenceConditional { .. }
            | Node::ExpressionConditional { .. } => return None,
            Node::Concatenate(children) => match children.split_first() {
                Some((head, tail)) => prune(head, changed)?.map(|head| {
                    let mut kept = Vec::with_capacity(children.len());
                    kept.push(head);
                    kept.extend_from_slice(tail);
                    Node::Concatenate(kept)
                }),
                None => Some(node.clone()),
            },
            Node::Alternate(branches) => {
                let mut kept = Vec::with_capacity(branches.len());
                for branch in branches {
                    kept.extend(prune(branch, changed)?);
                }
                match kept.len() {
                    0 => None,
                    1 => kept.pop(),
                    _ => Some(Node::Alternate(kept)),
                }
            }
            Node::Capture {
                number,
                name,
                child,
            } => prune(child, changed)?.map(|child| Node::Capture {
                number: *number,
                name: name.clone(),
                child: Box::new(child),
            }),
            Node::Atomic(child) => {
                prune(child, changed)?.map(|child| Node::Atomic(Box::new(child)))
            }
            _ => Some(node.clone()),
        })
    }
    let mut changed = false;
    let pruned = prune(root, &mut changed)?;
    changed.then(|| pruned.unwrap_or(Node::Nothing))
}

pub(super) fn end_anchor_slack(node: &Node) -> Option<usize> {
    match node {
        Node::Anchor(AnchorKind::End) => Some(0),
        Node::Anchor(AnchorKind::EndZ) => Some(2),
        Node::Anchor(AnchorKind::EndZAny(_)) => Some(4),
        Node::Concatenate(children) => children.last().and_then(end_anchor_slack),
        Node::Capture { child, .. } | Node::Atomic(child) => end_anchor_slack(child),
        Node::Alternate(branches) => branches
            .iter()
            .map(end_anchor_slack)
            .collect::<Option<Vec<_>>>()
            .and_then(|slacks| slacks.into_iter().max()),
        _ => None,
    }
}

pub(crate) fn end_anchor_kind(node: &Node) -> Option<AnchorKind> {
    match node {
        Node::Anchor(kind @ (AnchorKind::End | AnchorKind::EndZ | AnchorKind::EndZAny(_))) => {
            Some(*kind)
        }
        Node::Concatenate(children) => children.last().and_then(end_anchor_kind),
        Node::Capture { child, .. } | Node::Atomic(child) => end_anchor_kind(child),
        Node::Alternate(branches) => {
            let mut kinds = branches.iter().map(end_anchor_kind);
            let kind = kinds.next()??;
            kinds.all(|next| next == Some(kind)).then_some(kind)
        }
        _ => None,
    }
}

/// Rewrite the tail anchor [`end_anchor_kind`] identifies to plain
/// [`AnchorKind::End`], leaving every other node untouched.
///
/// `\Z`/`$`-outside-multiline (and their dialect variants with a set of line
/// terminators) admit more than one valid end position -- the haystack's own
/// end, or the position before a trailing terminator -- which a byte
/// automaton's one-byte lookahead cannot decide on its own; see
/// `crate::dfa::nfa`'s `Unsupported::LineAnchor`. The reverse backend (P10)
/// resolves this outside the automaton instead: a caller enumerates each
/// admissible end position, validates it against the real haystack with
/// `regexity::helpers::anchor::is_end_z`/`is_end_z_any`, and hands the
/// automaton a haystack slice *truncated* to that position. A plain
/// `AnchorKind::End` — already fully supported by every automaton tier —
/// then says exactly what the truncation already proved, since every
/// backward driver derives "is this the true end" from the slice's own
/// length rather than from a separately threaded boundary.
///
/// Identity when the tail anchor is already `AnchorKind::End`, so applying
/// this unconditionally before compiling a reverse program never changes the
/// already-supported case.
pub(crate) fn end_anchor_to_end(node: &Node) -> Node {
    match node {
        Node::Anchor(AnchorKind::End | AnchorKind::EndZ | AnchorKind::EndZAny(_)) => {
            Node::Anchor(AnchorKind::End)
        }
        Node::Concatenate(children) => {
            let mut children = children.clone();
            if let Some(last) = children.last_mut() {
                *last = end_anchor_to_end(last);
            }
            Node::Concatenate(children)
        }
        Node::Capture {
            number,
            name,
            child,
        } => Node::Capture {
            number: *number,
            name: name.clone(),
            child: Box::new(end_anchor_to_end(child)),
        },
        Node::Atomic(child) => Node::Atomic(Box::new(end_anchor_to_end(child))),
        Node::Alternate(branches) => {
            Node::Alternate(branches.iter().map(end_anchor_to_end).collect())
        }
        _ => node.clone(),
    }
}

/// Returns the single soft end-of-string anchor kind (`\Z` or Java `$`) used
/// anywhere in `node`, or `None` if none appears (or if two different kinds
/// appear in the same pattern).
pub(super) fn end_z_flavor(node: &Node) -> Option<AnchorKind> {
    fn visit(node: &Node, found: &mut Option<AnchorKind>) -> bool {
        match node {
            Node::Anchor(kind @ (AnchorKind::EndZ | AnchorKind::EndZAny(_))) => match *found {
                None => {
                    *found = Some(*kind);
                    true
                }
                Some(prev) => prev == *kind,
            },
            Node::Concatenate(children) | Node::Alternate(children) => {
                children.iter().all(|child| visit(child, found))
            }
            Node::Loop { child, .. }
            | Node::Capture { child, .. }
            | Node::Atomic(child)
            | Node::Lookaround { child, .. } => visit(child, found),
            Node::BackreferenceConditional { yes, no, .. } => visit(yes, found) && visit(no, found),
            Node::ExpressionConditional { cond, yes, no } => {
                visit(cond, found) && visit(yes, found) && visit(no, found)
            }
            Node::Empty
            | Node::Nothing
            | Node::One(_)
            | Node::Notone(_)
            | Node::Set(_)
            | Node::Multi(_)
            | Node::SingleLoop { .. }
            | Node::Boundary(_)
            | Node::Anchor(_)
            | Node::Backreference { .. }
            | Node::SubroutineCall { .. }
            | Node::MatchStartReset => true,
        }
    }
    let mut found = None;
    if visit(node, &mut found) { found } else { None }
}

/// Replaces every soft end-of-string anchor (`EndZ` / `EndZAny`) anywhere in
/// `node` with the absolute end-of-string anchor (`AnchorKind::End`).
pub(super) fn replace_end_z_with_end(node: &Node) -> Node {
    match node {
        Node::Anchor(AnchorKind::EndZ | AnchorKind::EndZAny(_)) => Node::Anchor(AnchorKind::End),
        Node::Concatenate(children) => {
            Node::Concatenate(children.iter().map(replace_end_z_with_end).collect())
        }
        Node::Alternate(branches) => {
            Node::Alternate(branches.iter().map(replace_end_z_with_end).collect())
        }
        Node::Loop {
            child,
            min,
            max,
            kind,
        } => Node::Loop {
            child: Box::new(replace_end_z_with_end(child)),
            min: *min,
            max: *max,
            kind: *kind,
        },
        Node::Capture {
            number,
            name,
            child,
        } => Node::Capture {
            number: *number,
            name: name.clone(),
            child: Box::new(replace_end_z_with_end(child)),
        },
        Node::Atomic(child) => Node::Atomic(Box::new(replace_end_z_with_end(child))),
        Node::Lookaround {
            negative,
            behind,
            child,
        } => Node::Lookaround {
            negative: *negative,
            behind: *behind,
            child: Box::new(replace_end_z_with_end(child)),
        },
        Node::BackreferenceConditional { index, yes, no } => Node::BackreferenceConditional {
            index: *index,
            yes: Box::new(replace_end_z_with_end(yes)),
            no: Box::new(replace_end_z_with_end(no)),
        },
        Node::ExpressionConditional { cond, yes, no } => Node::ExpressionConditional {
            cond: Box::new(replace_end_z_with_end(cond)),
            yes: Box::new(replace_end_z_with_end(yes)),
            no: Box::new(replace_end_z_with_end(no)),
        },
        _ => node.clone(),
    }
}

/// Returns true if `node` contains `AnchorKind::End` (`\z`) anywhere.
pub(super) fn contains_anchor_end(node: &Node) -> bool {
    match node {
        Node::Anchor(AnchorKind::End) => true,
        Node::Concatenate(children) | Node::Alternate(children) => {
            children.iter().any(contains_anchor_end)
        }
        Node::Loop { child, .. }
        | Node::Capture { child, .. }
        | Node::Atomic(child)
        | Node::Lookaround { child, .. } => contains_anchor_end(child),
        Node::BackreferenceConditional { yes, no, .. } => {
            contains_anchor_end(yes) || contains_anchor_end(no)
        }
        Node::ExpressionConditional { cond, yes, no } => {
            contains_anchor_end(cond) || contains_anchor_end(yes) || contains_anchor_end(no)
        }
        _ => false,
    }
}

/// Returns true if `node` contains a single-byte or CRLF `Eol` anchor anywhere.
pub(super) fn contains_eol_anchor(node: &Node) -> bool {
    match node {
        Node::Anchor(AnchorKind::Eol | AnchorKind::EolCrlf) => true,
        Node::Concatenate(children) | Node::Alternate(children) => {
            children.iter().any(contains_eol_anchor)
        }
        Node::Loop { child, .. }
        | Node::Capture { child, .. }
        | Node::Atomic(child)
        | Node::Lookaround { child, .. } => contains_eol_anchor(child),
        Node::BackreferenceConditional { yes, no, .. } => {
            contains_eol_anchor(yes) || contains_eol_anchor(no)
        }
        Node::ExpressionConditional { cond, yes, no } => {
            contains_eol_anchor(cond) || contains_eol_anchor(yes) || contains_eol_anchor(no)
        }
        _ => false,
    }
}

/// Returns true if `node` contains a `BolAny` anchor that refuses EOF
/// (`at_end: false`), which can behave differently at `cut` on `&bytes[..cut]`
/// than on `bytes`.
pub(super) fn contains_bol_not_at_end(node: &Node) -> bool {
    match node {
        Node::Anchor(AnchorKind::BolAny { at_end: false, .. }) => true,
        Node::Concatenate(children) | Node::Alternate(children) => {
            children.iter().any(contains_bol_not_at_end)
        }
        Node::Loop { child, .. }
        | Node::Capture { child, .. }
        | Node::Atomic(child)
        | Node::Lookaround { child, .. } => contains_bol_not_at_end(child),
        Node::BackreferenceConditional { yes, no, .. } => {
            contains_bol_not_at_end(yes) || contains_bol_not_at_end(no)
        }
        Node::ExpressionConditional { cond, yes, no } => {
            contains_bol_not_at_end(cond)
                || contains_bol_not_at_end(yes)
                || contains_bol_not_at_end(no)
        }
        _ => false,
    }
}

/// Returns true if `node` contains a Python non-word boundary (`\B`), whose
/// answer at position 0 depends on whether the full haystack is empty.
pub(super) fn contains_python_not_word_boundary(node: &Node) -> bool {
    match node {
        Node::Boundary(BoundaryKind::NonPythonBoundary | BoundaryKind::NonPythonAsciiBoundary) => {
            true
        }
        Node::Concatenate(children) | Node::Alternate(children) => {
            children.iter().any(contains_python_not_word_boundary)
        }
        Node::Loop { child, .. }
        | Node::Capture { child, .. }
        | Node::Atomic(child)
        | Node::Lookaround { child, .. } => contains_python_not_word_boundary(child),
        Node::BackreferenceConditional { yes, no, .. } => {
            contains_python_not_word_boundary(yes) || contains_python_not_word_boundary(no)
        }
        Node::ExpressionConditional { cond, yes, no } => {
            contains_python_not_word_boundary(cond)
                || contains_python_not_word_boundary(yes)
                || contains_python_not_word_boundary(no)
        }
        _ => false,
    }
}

/// The class of the final character every successful match must consume.
pub(super) fn end_required_class(node: &Node) -> Option<CharClass> {
    match node {
        Node::One(_) | Node::Notone(_) | Node::Set(_) => single_match_class(node),
        Node::Multi(literal) => literal.chars().last().map(CharClass::single),
        Node::SingleLoop { unit, min, .. } if *min > 0 => Some(match unit {
            SingleUnit::One(character) => CharClass::single(*character),
            SingleUnit::Notone(character) => CharClass {
                negated: true,
                items: vec![ClassItem::Range(*character, *character)],
                ops: Vec::new(),
            },
            SingleUnit::Set(class) => class.clone(),
        }),
        Node::Loop { child, min, .. } if *min > 0 => end_required_class(child),
        Node::Capture { child, .. } | Node::Atomic(child) => end_required_class(child),
        Node::Concatenate(children) => {
            for child in children.iter().rev() {
                if matches!(
                    child,
                    Node::Empty | Node::Anchor(_) | Node::Boundary(_) | Node::Lookaround { .. }
                ) {
                    continue;
                }
                return end_required_class(child);
            }
            None
        }
        Node::Alternate(branches) => {
            let mut classes = branches.iter().map(end_required_class);
            let mut class = classes.next()??;
            for next in classes {
                class.union_with(next?);
            }
            Some(class)
        }
        _ => None,
    }
}

/// A boundary every match must test at its consumed end.
pub(super) fn end_required_boundary(node: &Node) -> Option<BoundaryKind> {
    match node {
        Node::Boundary(kind) => Some(*kind),
        Node::Capture { child, .. } | Node::Atomic(child) => end_required_boundary(child),
        Node::Loop { child, min, .. } if *min > 0 => end_required_boundary(child),
        Node::Concatenate(children) => children
            .iter()
            .rev()
            .find(|child| !matches!(child, Node::Empty | Node::Anchor(_)))
            .and_then(end_required_boundary),
        Node::Alternate(branches) => {
            let mut kinds = branches.iter().map(end_required_boundary);
            let kind = kinds.next()??;
            kinds.all(|next| next == Some(kind)).then_some(kind)
        }
        _ => None,
    }
}

/// The ASCII characters a match of `node` can end with, as a mask over
/// `0..128`, when every match consumes at least one character.
///
/// The mask is a superset: a class whose build-time ASCII membership is not
/// exact contributes every ASCII character. Non-ASCII final characters are not
/// in it, so a caller tests it only against an ASCII final byte.
pub(super) fn end_required_ascii_mask(node: &Node) -> Option<u128> {
    enum Last {
        Required(u128),
        Nullable(u128),
        Unknown,
    }

    fn char_mask(character: char) -> u128 {
        if character.is_ascii() {
            1u128 << u32::from(character)
        } else {
            0
        }
    }

    fn class_mask(class: &CharClass) -> u128 {
        if class.has_ops() || !class_ascii_membership_reliable(class) {
            return u128::MAX;
        }
        (0..128u8).fold(0u128, |mask, byte| {
            mask | (u128::from(class.contains(char::from(byte))) << byte)
        })
    }

    fn unit_mask(unit: &SingleUnit) -> u128 {
        match unit {
            SingleUnit::One(character) => char_mask(*character),
            SingleUnit::Notone(character) => !char_mask(*character),
            SingleUnit::Set(class) => class_mask(class),
        }
    }

    fn last(node: &Node) -> Last {
        match node {
            Node::Empty
            | Node::Anchor(_)
            | Node::Boundary(_)
            | Node::Lookaround { .. }
            | Node::MatchStartReset
            | Node::Loop { max: 0, .. }
            | Node::SingleLoop { max: 0, .. } => Last::Nullable(0),
            Node::Nothing => Last::Required(0),
            Node::One(character) => Last::Required(char_mask(*character)),
            Node::Notone(character) => Last::Required(!char_mask(*character)),
            Node::Set(class) => Last::Required(class_mask(class)),
            Node::Multi(literal) => literal
                .chars()
                .next_back()
                .map_or(Last::Nullable(0), |character| {
                    Last::Required(char_mask(character))
                }),
            Node::SingleLoop { unit, min, .. } => {
                if *min > 0 {
                    Last::Required(unit_mask(unit))
                } else {
                    Last::Nullable(unit_mask(unit))
                }
            }
            Node::Capture { child, .. } | Node::Atomic(child) => last(child),
            Node::Loop { child, min, .. } => match last(child) {
                Last::Required(mask) if *min > 0 => Last::Required(mask),
                Last::Required(mask) | Last::Nullable(mask) => Last::Nullable(mask),
                Last::Unknown => Last::Unknown,
            },
            Node::Concatenate(children) => {
                let mut acc = 0;
                for child in children.iter().rev() {
                    match last(child) {
                        Last::Required(mask) => return Last::Required(acc | mask),
                        Last::Nullable(mask) => acc |= mask,
                        Last::Unknown => return Last::Unknown,
                    }
                }
                Last::Nullable(acc)
            }
            Node::Alternate(branches) => {
                let mut acc = 0;
                let mut nullable = false;
                for branch in branches {
                    match last(branch) {
                        Last::Required(mask) => acc |= mask,
                        Last::Nullable(mask) => {
                            acc |= mask;
                            nullable = true;
                        }
                        Last::Unknown => return Last::Unknown,
                    }
                }
                if nullable {
                    Last::Nullable(acc)
                } else {
                    Last::Required(acc)
                }
            }
            Node::Backreference { .. }
            | Node::SubroutineCall { .. }
            | Node::BackreferenceConditional { .. }
            | Node::ExpressionConditional { .. } => Last::Unknown,
        }
    }

    match last(node) {
        Last::Required(mask) => Some(mask),
        Last::Nullable(_) | Last::Unknown => None,
    }
}

pub(crate) fn maximum_match_bytes(node: &Node, bytes_mode: bool) -> Option<usize> {
    let unit = |unit: &SingleUnit| match unit {
        SingleUnit::One(character) => Some(if bytes_mode { 1 } else { character.len_utf8() }),
        SingleUnit::Notone(_) => Some(if bytes_mode { 1 } else { 4 }),
        SingleUnit::Set(class) => Some(if bytes_mode || !class_can_match_non_ascii(class) {
            1
        } else {
            4
        }),
    };
    match node {
        Node::Empty
        | Node::Nothing
        | Node::Anchor(_)
        | Node::Boundary(_)
        | Node::Lookaround { .. }
        | Node::MatchStartReset => Some(0),
        Node::One(character) => Some(if bytes_mode { 1 } else { character.len_utf8() }),
        Node::Notone(_) => Some(if bytes_mode { 1 } else { 4 }),
        Node::Set(class) => Some(if bytes_mode || !class_can_match_non_ascii(class) {
            1
        } else {
            4
        }),
        Node::Multi(literal) => Some(if bytes_mode {
            literal.chars().count()
        } else {
            literal.len()
        }),
        Node::SingleLoop {
            unit: repeated,
            max,
            ..
        } if *max != INFINITE => unit(repeated)?.checked_mul(*max as usize),
        Node::Loop { child, max, .. } if *max != INFINITE => {
            maximum_match_bytes(child, bytes_mode)?.checked_mul(*max as usize)
        }
        Node::Capture { child, .. } | Node::Atomic(child) => maximum_match_bytes(child, bytes_mode),
        Node::Concatenate(children) => children.iter().try_fold(0usize, |total, child| {
            total.checked_add(maximum_match_bytes(child, bytes_mode)?)
        }),
        Node::Alternate(branches) => branches
            .iter()
            .map(|branch| maximum_match_bytes(branch, bytes_mode))
            .collect::<Option<Vec<_>>>()
            .and_then(|lengths| lengths.into_iter().max()),
        _ => None,
    }
}

pub(super) fn end_anchored_max_match_bytes(node: &Node, bytes_mode: bool) -> Option<usize> {
    maximum_match_bytes(node, bytes_mode)?.checked_add(end_anchor_slack(node)?)
}

/// The maximum UTF-8 (or raw) byte length of a start-anchored prefix of `root`
/// guaranteed to cover a subexpression satisfying `complete`, or `None` if no
/// bounded leading prefix satisfies `complete`.
pub(super) fn start_anchored_required_max_bytes(
    root: &Node,
    bytes_mode: bool,
    complete: &impl Fn(&Node) -> bool,
) -> Option<usize> {
    fn through(node: &Node, bytes_mode: bool, complete: &impl Fn(&Node) -> bool) -> Option<usize> {
        match node {
            Node::Lookaround { .. } => None,
            Node::Capture { child, .. } | Node::Atomic(child) => {
                through(child, bytes_mode, complete)
            }
            Node::Concatenate(children) => {
                let mut total = 0usize;
                for child in children {
                    if let Some(inner) = through(child, bytes_mode, complete) {
                        return total.checked_add(inner);
                    }
                    total = total.checked_add(maximum_match_bytes(child, bytes_mode)?)?;
                }
                None
            }
            Node::Alternate(branches) => {
                if complete(node)
                    && let Some(max) = maximum_match_bytes(node, bytes_mode)
                {
                    return Some(max);
                }
                if branches.is_empty() {
                    return None;
                }
                let mut max_branch = 0usize;
                for branch in branches {
                    max_branch = max_branch.max(through(branch, bytes_mode, complete)?);
                }
                Some(max_branch)
            }
            _ => complete(node)
                .then(|| maximum_match_bytes(node, bytes_mode))
                .flatten(),
        }
    }

    if !anchored_to_start(root) {
        return None;
    }
    through(root, bytes_mode, complete)
}

pub(super) fn start_anchored_max_match_bytes(root: &Node, bytes_mode: bool) -> Option<usize> {
    anchored_to_start(root)
        .then(|| maximum_match_bytes(root, bytes_mode))
        .flatten()
}

/// Whether `node` unconditionally matches the empty string at EOI (and before
/// a trailing line terminator for `EndZ`), with no context-sensitive anchors,
/// word boundaries, or lookarounds blocking it.
pub(super) fn unconditionally_matches_at_end(node: &Node) -> bool {
    match node {
        Node::Empty
        | Node::Anchor(
            AnchorKind::End
            | AnchorKind::EndZ
            | AnchorKind::Eol
            | AnchorKind::EolCrlf
            | AnchorKind::EolAny { .. },
        )
        | Node::SingleLoop { min: 0, .. }
        | Node::Loop { min: 0, .. } => true,
        Node::Capture { child, .. } | Node::Atomic(child) => unconditionally_matches_at_end(child),
        Node::Concatenate(children) => children.iter().all(unconditionally_matches_at_end),
        Node::Alternate(branches) => branches.iter().any(unconditionally_matches_at_end),
        _ => false,
    }
}

fn has_any_start_anchor(node: &Node) -> bool {
    match node {
        Node::Anchor(
            AnchorKind::Beginning
            | AnchorKind::Start
            | AnchorKind::Bol
            | AnchorKind::BolCrlf
            | AnchorKind::BolAny { .. },
        ) => true,
        Node::Concatenate(children) | Node::Alternate(children) => {
            children.iter().any(has_any_start_anchor)
        }
        Node::Capture { child, .. }
        | Node::Atomic(child)
        | Node::Loop { child, .. }
        | Node::Lookaround { child, .. } => has_any_start_anchor(child),
        Node::BackreferenceConditional { yes, no, .. } => {
            has_any_start_anchor(yes) || has_any_start_anchor(no)
        }
        Node::ExpressionConditional { cond, yes, no, .. } => {
            has_any_start_anchor(cond) || has_any_start_anchor(yes) || has_any_start_anchor(no)
        }
        _ => false,
    }
}

fn single_ascii_from_class(class: &CharClass) -> Option<u8> {
    if class.negated || !class.ops.is_empty() || class.items.len() != 1 {
        return None;
    }
    match class.items[0] {
        crate::char_class::ClassItem::Range(a, b) if a == b && a.is_ascii() => Some(a as u8),
        _ => None,
    }
}

fn single_required_ascii_byte(node: &Node) -> Option<u8> {
    match node {
        Node::One(character) if character.is_ascii() => Some(*character as u8),
        Node::Multi(literal) => literal
            .bytes()
            .filter(u8::is_ascii)
            .min_by_key(|&byte| byte_rank(byte)),
        Node::Set(class) => single_ascii_from_class(class),
        Node::SingleLoop { unit, min, .. } if *min > 0 => match unit {
            SingleUnit::One(character) if character.is_ascii() => Some(*character as u8),
            SingleUnit::Set(class) => single_ascii_from_class(class),
            _ => None,
        },
        Node::Capture { child, .. } | Node::Atomic(child) => single_required_ascii_byte(child),
        Node::Loop { child, min, .. } if *min > 0 => single_required_ascii_byte(child),
        Node::Concatenate(children) => children
            .iter()
            .filter_map(single_required_ascii_byte)
            .min_by_key(|&byte| byte_rank(byte)),
        _ => None,
    }
}

/// For a pattern `prefix (end_alt | non_end_alts)` where `end_alt` is anchored
/// to `$` with a small bounded maximum byte length and every non-end-anchored
/// alternative requires an ASCII byte from a small set `S` (`1..=3` bytes),
/// returns `(max_tail_bytes, S)`. When no byte in `S` occurs anywhere in the
/// haystack, any match must end at `bytes.len()` and therefore start within the
/// final `max_tail_bytes` bytes.
pub(super) fn optional_end_tail_bytes(node: &Node, bytes_mode: bool) -> Option<(usize, Vec<u8>)> {
    fn peel(mut node: &Node) -> &Node {
        while let Node::Capture { child, .. } | Node::Atomic(child) = node {
            node = child;
        }
        node
    }

    if has_any_start_anchor(node) {
        return None;
    }
    let Node::Concatenate(children) = peel(node) else {
        return None;
    };
    let (last, prefix) = children.split_last()?;
    if prefix.is_empty() {
        return None;
    }
    let Node::Alternate(alts) = peel(last) else {
        return None;
    };
    if alts.len() < 2 {
        return None;
    }
    let mut end_max: Option<usize> = None;
    let mut non_end_bytes = Vec::new();
    for alt in alts {
        if end_anchor_kind(alt) == Some(AnchorKind::End) {
            let alt_max = maximum_match_bytes(alt, bytes_mode)?;
            end_max = Some(end_max.map_or(alt_max, |cur| cur.max(alt_max)));
        } else {
            let byte = single_required_ascii_byte(alt)?;
            if !non_end_bytes.contains(&byte) {
                non_end_bytes.push(byte);
                if non_end_bytes.len() > 3 {
                    return None;
                }
            }
        }
    }
    let end_max = end_max?;
    if non_end_bytes.is_empty() {
        return None;
    }
    let prefix_max = prefix.iter().try_fold(0usize, |total, child| {
        total.checked_add(maximum_match_bytes(child, bytes_mode)?)
    })?;
    let max_tail = prefix_max.checked_add(end_max)?;
    (max_tail > 0 && max_tail <= 64).then_some((max_tail, non_end_bytes))
}

pub(super) fn anchored_max_haystack_bytes(node: &Node, bytes_mode: bool) -> Option<usize> {
    anchored_to_start(node)
        .then(|| end_anchored_max_match_bytes(node, bytes_mode))
        .flatten()
}

/// The required leading literal characters, skipping leading zero-width boundaries.
pub(super) fn leading_literal(node: &Node) -> Option<Vec<char>> {
    match node {
        Node::One(c) => Some(vec![*c]),
        Node::Multi(s) => Some(s.chars().collect()),
        Node::Concatenate(v) => {
            let mut out = Vec::new();
            for n in v {
                match n {
                    Node::Boundary(_) if out.is_empty() => continue,
                    Node::One(c) => out.push(*c),
                    Node::Multi(s) => out.extend(s.chars()),
                    _ => break,
                }
            }
            if out.is_empty() { None } else { Some(out) }
        }
        Node::Capture { child, .. } | Node::Atomic(child) => leading_literal(child),
        _ => None,
    }
}

/// A superset of the characters any match could begin with, as an OR of classes.
/// Returns `None` when it cannot be determined.
///
/// **Forward-only.** "First" means first in *forward* execution order, which for
/// a `Concatenate` is the head of the slice. There is no backward counterpart and
/// this must not be read as one: the characters a right-to-left walk would start
/// from are the pattern's *last*, an entirely different set.
///
/// It takes no [`Dir`] because it has no backward behaviour to select, so the
/// direction lives in the name and in
/// [`tests::analysis::first_chars_is_a_forward_only_fact`](super::tests::analysis::first_chars_is_a_forward_only_fact),
/// which fails if a future edit made it read both ends alike. That test is the
/// point: the caller that once reached it from a backward walk was
/// `heuristics::first_set_is_broad`, deleted with the hand-tuned reverse-inner
/// eligibility bar it fed, and a helper silently assuming forward under a
/// backward consumer is the shape that already cost this codebase two years of a
/// half-fixed `try_make_atomic`.
pub(super) fn first_chars(node: &Node) -> Option<Vec<CharClass>> {
    match node {
        Node::One(c) => Some(vec![CharClass::single(*c)]),
        Node::Notone(c) => {
            let mut cc = CharClass::single(*c);
            cc.negated = true;
            Some(vec![cc])
        }
        Node::Set(cc) => Some(vec![cc.clone()]),
        Node::Multi(s) => s.chars().next().map(|c| vec![CharClass::single(c)]),
        Node::SingleLoop { unit, .. } => Some(vec![unit_to_class(unit)]),
        Node::Loop { child, .. } => first_chars(child),
        Node::Capture { child, .. } | Node::Atomic(child) => first_chars(child),
        // Zero-width: contributes nothing, but allows looking past it.
        Node::Anchor(_) | Node::Boundary(_) | Node::Empty | Node::Lookaround { .. } => {
            Some(Vec::new())
        }
        Node::Concatenate(v) => first_chars_sequence(v),
        Node::Alternate(v) => {
            let mut acc = Vec::new();
            for b in v {
                let mut fc = first_chars(b)?;
                acc.append(&mut fc);
            }
            Some(acc)
        }
        _ => None,
    }
}

pub(super) fn first_chars_sequence(nodes: &[Node]) -> Option<Vec<CharClass>> {
    let mut acc = Vec::new();
    for node in nodes {
        acc.extend(first_chars(node)?);
        if !node_nullable(node) {
            break;
        }
    }
    Some(acc)
}

pub(super) fn last_chars(node: &Node) -> Option<Vec<CharClass>> {
    match node {
        Node::One(_) | Node::Notone(_) | Node::Set(_) | Node::SingleLoop { .. } => {
            first_chars(node)
        }
        Node::Multi(text) => text
            .chars()
            .next_back()
            .map(|last| vec![CharClass::single(last)]),
        Node::Loop { child, .. } | Node::Capture { child, .. } | Node::Atomic(child) => {
            last_chars(child)
        }
        Node::Anchor(_) | Node::Boundary(_) | Node::Empty | Node::Lookaround { .. } => {
            Some(Vec::new())
        }
        Node::Concatenate(children) => last_chars_sequence(children),
        Node::Alternate(branches) => {
            let mut classes = Vec::new();
            for branch in branches {
                classes.extend(last_chars(branch)?);
            }
            Some(classes)
        }
        _ => None,
    }
}

fn last_chars_sequence(nodes: &[Node]) -> Option<Vec<CharClass>> {
    let mut classes = Vec::new();
    for node in nodes.iter().rev() {
        classes.extend(last_chars(node)?);
        if !node_nullable(node) {
            break;
        }
    }
    Some(classes)
}

/// A consumed edge set for presence guards, including alternatives and repeats.
pub(super) fn conservative_adjacent_set_nodes(nodes: &[Node], dir: Dir) -> FirstSet {
    let original = adjacent_required_set_nodes(nodes, dir);
    if !matches!(original, FirstSet::Unknown) {
        return original;
    }
    let combined = || {
        if nodes.iter().all(node_nullable) {
            return None;
        }
        let classes = match dir {
            Dir::Forward => first_chars_sequence(nodes),
            Dir::Backward => last_chars_sequence(nodes),
        }?;
        let mut classes = classes.into_iter();
        let mut class = classes.next()?;
        if class.negated || class.has_ops() {
            return None;
        }
        for other in classes {
            if other.negated || other.has_ops() {
                return None;
            }
            class.union_with(other);
        }
        Some(class)
    };
    combined().map_or(FirstSet::Unknown, |class| FirstSet::Required(Some(class)))
}

/// A superset of the characters at the second position of any match, as an OR
/// of classes. Returns `None` when a match can be shorter than two characters,
/// or when a construct before the second position cannot be seen through.
///
/// Forward-only, like [`first_chars`].
pub(super) fn second_chars(node: &Node) -> Option<Vec<CharClass>> {
    let mut second = Vec::new();
    let mut budget = SECOND_CHARS_BUDGET;
    let exits = second_position(node, AT_START, &mut second, &mut budget)?;
    (exits == PAST_SECOND).then_some(second)
}

fn consumed_ascii_class_mask(class: &CharClass) -> Option<u128> {
    let (ranges, high) = class_run_ranges(class)?;
    if high {
        return None;
    }
    let mask = ranges
        .iter()
        .flat_map(|&(low, high)| low..=high.min(0x7F))
        .fold(0u128, |mask, byte| mask | 1 << byte);
    (mask != 0).then_some(mask)
}

/// An ASCII class pair that every match consumes at a mandatory concatenation cut.
pub(super) fn required_ascii_class_pair(node: &Node) -> Option<(u128, u128)> {
    required_ascii_class_pairs(node).into_iter().next()
}

/// Up to two selective ASCII class pairs consumed at mandatory concatenation cuts.
pub(super) fn required_ascii_class_pairs(node: &Node) -> Vec<(u128, u128)> {
    fn score((left, right): (u128, u128)) -> (u32, u32) {
        let left = left.count_ones();
        let right = right.count_ones();
        (left * right, left.min(right))
    }

    fn visit(node: &Node, remaining: &mut usize, best: &mut Vec<(u128, u128)>) {
        if *remaining == 0 {
            return;
        }
        *remaining -= 1;
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => visit(child, remaining, best),
            Node::Concatenate(children) => {
                for cut in 1..children.len() {
                    if *remaining == 0 {
                        return;
                    }
                    *remaining -= 1;
                    let FirstSet::Required(Some(left)) =
                        conservative_adjacent_set_nodes(&children[..cut], Dir::Backward)
                    else {
                        continue;
                    };
                    let FirstSet::Required(Some(right)) =
                        conservative_adjacent_set_nodes(&children[cut..], Dir::Forward)
                    else {
                        continue;
                    };
                    let Some(pair) =
                        consumed_ascii_class_mask(&left).zip(consumed_ascii_class_mask(&right))
                    else {
                        continue;
                    };
                    if pair.0.count_ones().min(pair.1.count_ones()) <= 16
                        && pair.0.count_ones().max(pair.1.count_ones()) <= 64
                        && !best.contains(&pair)
                    {
                        best.push(pair);
                        best.sort_by_key(|&pair| score(pair));
                        best.truncate(2);
                    }
                }
                for child in children {
                    visit(child, remaining, best);
                }
            }
            Node::Alternate(branches) if !branches.is_empty() && branches.len() <= 8 => {
                let mut left = 0u128;
                let mut right = 0u128;
                for branch in branches {
                    let mut sub = Vec::new();
                    visit(branch, remaining, &mut sub);
                    let Some(&(branch_left, branch_right)) = sub.first() else {
                        return;
                    };
                    left |= branch_left;
                    right |= branch_right;
                }
                let pair = (left, right);
                if pair.0.count_ones().min(pair.1.count_ones()) <= 16
                    && pair.0.count_ones().max(pair.1.count_ones()) <= 64
                    && !best.contains(&pair)
                {
                    best.push(pair);
                    best.sort_by_key(|&pair| score(pair));
                    best.truncate(2);
                }
            }
            _ => {}
        }
    }

    let mut best = Vec::new();
    visit(node, &mut 64, &mut best);
    best
}

/// A required ASCII class and a bound on one witness's byte offset in every match.
pub(super) fn bounded_required_ascii_class(node: &Node) -> Option<(u128, usize)> {
    fn supported(node: &Node, remaining: &mut usize) -> bool {
        if *remaining == 0 {
            return false;
        }
        *remaining -= 1;
        match node {
            Node::Empty
            | Node::Nothing
            | Node::One(_)
            | Node::Notone(_)
            | Node::Set(_)
            | Node::Multi(_)
            | Node::SingleLoop { .. }
            | Node::Anchor(
                AnchorKind::Beginning | AnchorKind::End | AnchorKind::EndZ | AnchorKind::EndZAny(_),
            ) => true,
            Node::Capture { child, .. } | Node::Atomic(child) | Node::Loop { child, .. } => {
                supported(child, remaining)
            }
            Node::Concatenate(children) | Node::Alternate(children) => {
                children.iter().all(|child| supported(child, remaining))
            }
            _ => false,
        }
    }

    fn witness(node: &Node, target: u128, remaining: &mut usize) -> Option<usize> {
        if *remaining == 0 {
            return None;
        }
        *remaining -= 1;
        let member =
            |character: char| character.is_ascii() && (target >> character as u32) & 1 != 0;
        match node {
            Node::One(character) if member(*character) => Some(0),
            Node::Multi(text) => text
                .char_indices()
                .find(|&(_, character)| member(character))
                .map(|(offset, _)| offset),
            Node::Set(class) => consumed_ascii_class_mask(class)
                .filter(|mask| mask & !target == 0)
                .map(|_| 0),
            Node::SingleLoop { unit, min, .. } if *min > 0 => {
                consumed_ascii_class_mask(&unit_to_class(unit))
                    .filter(|mask| mask & !target == 0)
                    .map(|_| 0)
            }
            Node::Capture { child, .. } | Node::Atomic(child) => witness(child, target, remaining),
            Node::Loop { child, min, .. } if *min > 0 => witness(child, target, remaining),
            Node::Concatenate(children) => {
                let mut prefix = 0usize;
                for child in children {
                    if let Some(offset) = witness(child, target, remaining) {
                        return prefix.checked_add(offset);
                    }
                    prefix = prefix.checked_add(maximum_match_bytes(child, false)?)?;
                }
                None
            }
            Node::Alternate(branches) => branches
                .iter()
                .map(|branch| witness(branch, target, remaining))
                .collect::<Option<Vec<_>>>()?
                .into_iter()
                .max(),
            _ => None,
        }
    }

    // Suffix guards preserve the end and can only weaken Beginning. Boundaries and lookarounds
    // can instead change a successful match's required context.
    if !supported(node, &mut 64) {
        return None;
    }
    required_character_classes(node)
        .iter()
        .filter_map(|class| {
            let mask = consumed_ascii_class_mask(class)?;
            if !(2..=16).contains(&mask.count_ones())
                || required_class_run_minimum(node, class) >= 3
            {
                return None;
            }
            let bound = witness(node, mask, &mut 64)?;
            (1..=12).contains(&bound).then_some((mask, bound))
        })
        .min_by_key(|&(mask, bound)| {
            let rank = (0..128u8)
                .filter(|&byte| (mask >> byte) & 1 != 0)
                .map(byte_rank)
                .min()
                .unwrap_or(u16::MAX);
            (rank, bound, mask.count_ones())
        })
}

/// ASCII bytes that every match holds directly followed by a character of the
/// paired class, each byte once.
///
/// A haystack can hold such a byte only before other characters, such as the
/// `.` that ends each sentence of prose before a space or newline. A search for
/// the pair then proves no match exists where a search for the byte cannot.
pub(super) fn required_byte_successors(node: &Node) -> Vec<(u8, CharClass)> {
    required_byte_successor_bounds(node)
        .into_iter()
        .map(|(byte, class, _)| (byte, class))
        .collect()
}

/// Required successor pairs and the greatest byte offset of their first byte.
///
/// Each bound belongs to its pair witness, not to an arbitrary occurrence of
/// the same byte. An unbounded prefix leaves the pair necessary but unbounded.
pub(super) fn required_byte_successor_bounds(node: &Node) -> Vec<(u8, CharClass, Option<usize>)> {
    match node {
        Node::Capture { child, .. } | Node::Atomic(child) => required_byte_successor_bounds(child),
        Node::Loop { child, min, .. } if *min > 0 => required_byte_successor_bounds(child),
        Node::Concatenate(nodes) => {
            let mut pairs = Vec::new();
            let mut prefix = Some(0usize);
            for (at, child) in nodes.iter().enumerate() {
                let length = maximum_match_bytes(child, false);
                let mut found = required_byte_successor_bounds(child)
                    .into_iter()
                    .map(|(byte, class, bound)| {
                        (
                            byte,
                            class,
                            prefix.and_then(|prefix| prefix.checked_add(bound?)),
                        )
                    })
                    .collect::<Vec<_>>();
                if let FirstSet::Required(Some(last)) =
                    conservative_adjacent_set_nodes(core::slice::from_ref(child), Dir::Backward)
                    && let Some(byte) = last.as_single_char().filter(char::is_ascii)
                    && let FirstSet::Required(Some(next)) =
                        conservative_adjacent_set_nodes(&nodes[at + 1..], Dir::Forward)
                {
                    let bound =
                        prefix.and_then(|prefix| prefix.checked_add(length?.checked_sub(1)?));
                    found.push((byte as u8, next, bound));
                }
                for (byte, class, bound) in found {
                    if pairs.iter().all(|(seen, _, _)| *seen != byte) {
                        pairs.push((byte, class, bound));
                    }
                }
                prefix = prefix.and_then(|prefix| prefix.checked_add(length?));
            }
            pairs
        }
        Node::Alternate(branches) => {
            let Some((first, rest)) = branches.split_first() else {
                return Vec::new();
            };
            let rest = rest
                .iter()
                .map(required_byte_successor_bounds)
                .collect::<Vec<_>>();
            required_byte_successor_bounds(first)
                .into_iter()
                .filter_map(|(byte, mut class, mut bound)| {
                    for pairs in &rest {
                        let (_, other, other_bound) =
                            pairs.iter().find(|(seen, _, _)| *seen == byte)?;
                        if class.negated || class.has_ops() || other.negated || other.has_ops() {
                            return None;
                        }
                        class.union_with(other.clone());
                        bound = bound.zip(*other_bound).map(|(left, right)| left.max(right));
                    }
                    Some((byte, class, bound))
                })
                .collect()
        }
        _ => Vec::new(),
    }
}

/// Node visits [`second_chars`] spends before it gives up, which bounds nested
/// loops that each walk their child several times.
const SECOND_CHARS_BUDGET: u32 = 4096;

/// A set of character offsets into a match, one bit each: none consumed, one
/// consumed, and two or more consumed.
type Offsets = u8;
const AT_START: Offsets = 0b001;
const AT_SECOND: Offsets = 0b010;
const PAST_SECOND: Offsets = 0b100;

/// `offsets` after `count` more characters.
fn advance_offsets(offsets: Offsets, count: usize) -> Offsets {
    (0..3)
        .filter(|offset| offsets & (1 << offset) != 0)
        .fold(0, |out, offset| out | 1 << (offset + count).min(2))
}

/// The offsets after `node`, entered at `entry`, while adding to `second` each
/// class `node` can match at the second position.
fn second_position(
    node: &Node,
    entry: Offsets,
    second: &mut Vec<CharClass>,
    budget: &mut u32,
) -> Option<Offsets> {
    if entry & (AT_START | AT_SECOND) == 0 {
        return Some(entry);
    }
    *budget = budget.checked_sub(1)?;
    match node {
        Node::Empty | Node::Anchor(_) | Node::Boundary(_) | Node::Lookaround { .. } => Some(entry),
        Node::Nothing => Some(0),
        Node::One(_) | Node::Notone(_) | Node::Set(_) => {
            if entry & AT_SECOND != 0 {
                second.extend(first_chars(node)?);
            }
            Some(advance_offsets(entry, 1))
        }
        Node::Multi(text) => {
            let mut chars = text.chars();
            let Some(first) = chars.next() else {
                return Some(entry);
            };
            if entry & AT_SECOND != 0 {
                second.push(CharClass::single(first));
            }
            if entry & AT_START != 0
                && let Some(next) = chars.next()
            {
                second.push(CharClass::single(next));
            }
            Some(advance_offsets(entry, text.chars().count()))
        }
        Node::SingleLoop { unit, min, max, .. } => {
            if (entry & AT_SECOND != 0 && *max >= 1) || (entry & AT_START != 0 && *max >= 2) {
                second.push(unit_to_class(unit));
            }
            let most = (*max).min(2).max(*min);
            Some((*min..=most).fold(0, |out, count| out | advance_offsets(entry, count as usize)))
        }
        Node::Concatenate(children) => children.iter().try_fold(entry, |at, child| {
            second_position(child, at, second, budget)
        }),
        Node::Alternate(branches) => branches.iter().try_fold(0, |exits, branch| {
            Some(exits | second_position(branch, entry, second, budget)?)
        }),
        Node::Capture { child, .. } | Node::Atomic(child) => {
            second_position(child, entry, second, budget)
        }
        Node::Loop {
            child, min, max, ..
        } => {
            // The offsets after each iteration repeat within eight iterations,
            // since there are only eight sets of three offsets. From the first
            // repeat on, every later iteration ends in one of the sets seen
            // since its first occurrence.
            let mut seen = [None::<u32>; 8];
            let mut at = entry;
            let mut exits = if *min == 0 { entry } else { 0 };
            seen[usize::from(entry)] = Some(0);
            for iteration in 1..=*max {
                at = second_position(child, at, second, budget)?;
                if let Some(first) = seen[usize::from(at)] {
                    exits |= (0..8u8)
                        .filter(|&offsets| seen[usize::from(offsets)].is_some_and(|i| i >= first))
                        .fold(0, |out, offsets| out | offsets);
                    break;
                }
                seen[usize::from(at)] = Some(iteration);
                if iteration >= *min {
                    exits |= at;
                }
            }
            Some(exits)
        }
        Node::Backreference { .. }
        | Node::SubroutineCall { .. }
        | Node::MatchStartReset
        | Node::BackreferenceConditional { .. }
        | Node::ExpressionConditional { .. } => None,
    }
}

pub(super) fn unit_to_class(unit: &SingleUnit) -> CharClass {
    match unit {
        SingleUnit::One(c) => CharClass::single(*c),
        SingleUnit::Notone(c) => {
            let mut cc = CharClass::single(*c);
            cc.negated = true;
            cc
        }
        SingleUnit::Set(cc) => cc.clone(),
    }
}

/// Whether a loop over `unit` is ambiguous against everything that follows it.
///
/// A greedy loop only ever backtracks into text the following construct could
/// also have matched. If the two cannot match the same character, the loop's
/// first attempt is its only one and there is no choice to memoize — which is
/// what keeps `\S+ ` and `[^"]*"` out of the memo machinery even though they are
/// unbounded and not atomic.
///
/// "Follows" has to mean the whole continuation and not just the rest of the
/// immediately enclosing concatenation. `c+` at the end of an alternation branch
/// has nothing after it *in that branch*, but whatever follows the alternation
/// can still take its text back. Reading only the branch answered "unambiguous"
/// and left `(?:0c|c+?c+)\B(...)` — found by the growth sweep — at `O(n^3)`,
/// 426 ms on 512 bytes of `c` against 0.9 ms once memoized.
///
/// Undecidable cases answer "ambiguous". Being wrong that way costs a memo point
/// and nothing else; being wrong the other way would drop the guard on a pattern
/// that needs it.
fn loop_is_ambiguous(unit: &SingleUnit, follow: Option<&Follow<'_>>) -> bool {
    let cls = unit_to_class(unit);
    // A class built from set operators is not something `contains` can answer.
    if cls.has_ops() {
        return true;
    }
    follow_is_ambiguous(&cls, follow)
}

/// Walks the follow chain outwards until it finds something definite.
fn follow_is_ambiguous(cls: &CharClass, follow: Option<&Follow<'_>>) -> bool {
    // The end of the pattern: nothing anywhere can take the loop's text back.
    let Some(f) = follow else { return false };
    match first_chars_sequence(f.local()) {
        // Nothing definite is known about what comes next.
        None => true,
        // Nothing more in *this* concatenation, so the question passes outwards.
        Some(fc) if fc.is_empty() => follow_is_ambiguous(cls, f.outer()),
        Some(fc) => fc.iter().any(|c| {
            c.as_single_char()
                .is_none_or(|ch| cls.contains(ch) || c.negated)
        }),
    }
}

/// The exponent of the polynomial an unmemoized backtracker can be driven to.
///
/// This is the quantity the memoization threshold actually needs, and it is not
/// the one [`collect_memo_points`] produces.
///
/// `MEMO_THRESHOLD` rests on the argument that `k` chained ambiguity points cost
/// at most `2^k` attempts, so a dozen is a few thousand steps and invisible.
/// That argument holds only while each point offers a *constant* number of ways
/// to carry on. An ambiguous loop with no upper bound does not: the split
/// between it and what follows is free at every position it covers, so it offers
/// `O(n)` ways, and `k` of them in sequence cost `O(n^k)` rather than `2^k`.
/// Counting them against a threshold of twelve is therefore measuring the wrong
/// quantity — the same mistake, in the same place, that unbounded *general*
/// loops are already exempted from by [`has_ambiguous_general_loop`].
///
/// The cost is polynomial rather than exponential, which is why this shape
/// survived a search for exponential blowup, and it is fatal all the same:
/// `[abc]+(b*?b+|c*c+_)` from the fuzz pattern recorded against COR1 reaches
/// exponent two and runs in `O(n^4)` once the unanchored walk over start
/// positions is included — 63 seconds on 640 bytes of `b`, against 1.6 ms once
/// memoized.
///
/// The combining rules are the exponent algebra, not a headcount. Points in
/// sequence compose, so a concatenation **sums** its children; branches of an
/// alternation are alternatives rather than stages, so only one of them runs and
/// an alternation takes the **maximum**. Summing an alternation instead is what
/// makes `S[a-z]+e|H[a-z]+e|W[a-z]+e|B[a-z]+e` look like a quartic when each
/// branch is merely linear, and it costs every such pattern the memo machinery
/// for nothing — measured at +7.4% on `alt/distinct-first-byte` and +11.7% on
/// `alt/shared-wide`.
///
/// Exponent one is left alone deliberately. A single unbounded ambiguous loop
/// costs `O(n)` per starting position, which is exactly the `O(n^2)` an
/// unanchored search already costs by walking every start; memoizing it buys
/// nothing and `.*foo` is far too common to burden. Two is where the exponent
/// starts to climb above that floor, so two is the line.
pub(super) fn unbounded_ambiguity_exponent(node: &Node) -> usize {
    exponent(node, None)
}

fn exponent(node: &Node, follow: Option<&Follow<'_>>) -> usize {
    match node {
        Node::Concatenate(v) => v
            .iter()
            .enumerate()
            .map(|(i, child)| {
                let f = match follow {
                    Some(outer) => Follow::nested(&v[i + 1..], outer),
                    None => Follow::new(&v[i + 1..]),
                };
                let ambiguous = is_unbounded_ambiguous_single_loop(child, Some(&f));
                usize::from(ambiguous)
                    + usize::from(ambiguous && rescans_given_back_text(child, &v[i + 1..]))
                    + exponent(child, Some(&f))
            })
            .sum(),
        // Branches share the parent's continuation: only one of them runs, and
        // all of them lead to the same place afterwards.
        Node::Alternate(v) => v.iter().map(|c| exponent(c, follow)).max().unwrap_or(0),
        // A general loop's body is where `memo_point` refuses to place anything,
        // because a point under a loop that can re-enter at the same position is
        // unsound. Points in there are real cost but not cost this bypass can buy
        // off, so counting them only turns the machinery on for a pattern it
        // cannot help -- as `(?:(?=([ab]*[bc]?){12}))*q` does, where all twelve
        // are parked inside a lookahead inside such a loop.
        Node::Loop { .. } => 0,
        Node::Capture { child, .. } | Node::Atomic(child) | Node::Lookaround { child, .. } => {
            exponent(child, follow)
        }
        Node::BackreferenceConditional { yes, no, .. } => {
            exponent(yes, follow).max(exponent(no, follow))
        }
        Node::ExpressionConditional { cond, yes, no } => {
            exponent(cond, follow) + exponent(yes, follow).max(exponent(no, follow))
        }
        _ => 0,
    }
}

/// Whether an uncounted unbounded loop after the ambiguous `lp` rescans its splits.
///
/// Atomic and unambiguous loops offer no split of their own, but one that can
/// start at any split of `lp` and match the text `lp` gave back still costs
/// `O(n)` per split. `\s*[:#]?\s*\d` is the shape: the reducer proves the second
/// `\s*` atomic against `\d`, and every give-back of the first one rescans it.
fn rescans_given_back_text(lp: &Node, rest: &[Node]) -> bool {
    let Node::SingleLoop { unit, .. } = lp else {
        return false;
    };
    let cls = unit_to_class(unit);
    for node in rest {
        if let Node::SingleLoop {
            unit: next, max, ..
        } = node
            && *max == INFINITE
            && !classes_disjoint(&cls, &unit_to_class(next))
        {
            return true;
        }
        if !node_nullable(node) {
            return false;
        }
    }
    false
}

/// Whether `node` is an unbounded ambiguous single loop given what follows it.
///
/// Atomic loops cannot give ground once taken, and a loop whose bounds are equal
/// has no choice to make, so neither offers a split to memoize.
fn is_unbounded_ambiguous_single_loop(node: &Node, follow: Option<&Follow<'_>>) -> bool {
    matches!(
        node,
        Node::SingleLoop { unit, min, max, kind, .. }
            if *max == INFINITE
                && min != max
                && !matches!(kind, LoopKind::Atomic)
                && loop_is_ambiguous(unit, follow)
    )
}

/// Whether the tree holds an unbounded general loop whose per-iteration
/// behaviour is *not* proven unambiguous.
///
/// [`has_ambiguous_general_loop`] answers a narrower question -- can the loop
/// re-enter itself at a different input *position* -- which is what decides
/// memoization. A loop whose body has a fixed width answers "no" to that and
/// can still be catastrophic: `(?:(a.)|(.a))+` consumes exactly two bytes an
/// iteration, so every iteration lands on the same position either way, while
/// `aa` matches both branches and each iteration doubles the number of paths
/// (and of capture histories) a backtracker has to try. A static work bound
/// must therefore refuse to name a polynomial degree for it.
///
/// Proof, not detection: the loop is accepted only when its body has a fixed
/// width *and* [`has_choice_point`] proves the body offers at most one answer
/// per position, so that iteration count is the only freedom left -- which is
/// exactly what the baseline degree already prices. Everything else, including
/// every shape this analysis does not understand, is refused.
pub(super) fn has_unproven_general_loop(node: &Node) -> bool {
    if let Node::Loop {
        child, max, kind, ..
    } = node
        && *max == INFINITE
        && !matches!(kind, LoopKind::Atomic)
    {
        let (lo, hi) = child.width();
        if lo != hi || has_choice_point(child, Dir::Forward) {
            return true;
        }
    }
    match node {
        Node::Concatenate(v) | Node::Alternate(v) => v.iter().any(has_unproven_general_loop),
        Node::Loop { child, .. }
        | Node::Capture { child, .. }
        | Node::Atomic(child)
        | Node::Lookaround { child, .. } => has_unproven_general_loop(child),
        Node::BackreferenceConditional { yes, no, .. } => {
            has_unproven_general_loop(yes) || has_unproven_general_loop(no)
        }
        Node::ExpressionConditional { cond, yes, no } => {
            has_unproven_general_loop(cond)
                || has_unproven_general_loop(yes)
                || has_unproven_general_loop(no)
        }
        _ => false,
    }
}

/// Whether the tree holds a general loop that can re-enter itself at more than
/// one position.
///
/// This is the ambiguity that repeats with the input rather than with the
/// pattern, so one of them is enough to want memoization; see the threshold
/// discussion where it is consulted.
pub(super) fn has_ambiguous_general_loop(node: &Node) -> bool {
    if let Node::Loop {
        child, max, kind, ..
    } = node
        && *max == INFINITE
        && !matches!(kind, LoopKind::Atomic)
    {
        let (lo, hi) = child.width();
        if lo != hi {
            return true;
        }
    }
    match node {
        Node::Concatenate(v) | Node::Alternate(v) => v.iter().any(has_ambiguous_general_loop),
        Node::Loop { child, .. }
        | Node::Capture { child, .. }
        | Node::Atomic(child)
        | Node::Lookaround { child, .. } => has_ambiguous_general_loop(child),
        Node::BackreferenceConditional { yes, no, .. } => {
            has_ambiguous_general_loop(yes) || has_ambiguous_general_loop(no)
        }
        Node::ExpressionConditional { cond, yes, no } => {
            has_ambiguous_general_loop(cond)
                || has_ambiguous_general_loop(yes)
                || has_ambiguous_general_loop(no)
        }
        _ => false,
    }
}

/// Whether a finite general loop can partition the same text in combinatorially
/// many ways.
///
/// A start prefilter does not help after it finds a candidate: a body such as
/// `a|aa`, `[a-z]{1,8}`, or `a*` can reach the same outer iteration boundary
/// through many paths. Repeating that body at least four times is already enough
/// for the table engine to beat generated backtracking, and unlike an unbounded
/// loop the input length does not reveal the danger to the memo threshold.
pub(super) fn has_bounded_partition_ambiguity(node: &Node) -> bool {
    if let Node::Loop {
        child, max, kind, ..
    } = node
        && *max != INFINITE
        && *max >= 4
        && !matches!(kind, LoopKind::Atomic)
    {
        let (lo, hi) = child.width();
        if lo != hi && has_choice_point(child, Dir::Forward) {
            return true;
        }
    }
    match node {
        Node::Concatenate(children) | Node::Alternate(children) => {
            children.iter().any(has_bounded_partition_ambiguity)
        }
        Node::Loop { child, .. }
        | Node::Capture { child, .. }
        | Node::Atomic(child)
        | Node::Lookaround { child, .. } => has_bounded_partition_ambiguity(child),
        Node::BackreferenceConditional { yes, no, .. } => {
            has_bounded_partition_ambiguity(yes) || has_bounded_partition_ambiguity(no)
        }
        Node::ExpressionConditional { cond, yes, no } => {
            has_bounded_partition_ambiguity(cond)
                || has_bounded_partition_ambiguity(yes)
                || has_bounded_partition_ambiguity(no)
        }
        _ => false,
    }
}

/// Whether the tree holds a *finite* general loop whose fixed-width body
/// offers more than one way to match the same text (P14).
///
/// [`has_unproven_general_loop`] already refuses this exact shape --
/// `(?:(a.)|(.a))+` -- for an *unbounded* loop, because every iteration
/// re-enters at the same position and doubles the path (and capture-history)
/// count regardless of where the loop's own width bound sits.
/// [`has_bounded_partition_ambiguity`] separately prices a *finite* loop
/// whose body varies in width, such as `[a-z]{1,8}` repeated four times or
/// more, because a start prefilter cannot help once a candidate has been
/// found and the body can reach the same outer boundary through many paths.
///
/// Neither one covers a *finite* loop with a *fixed*-width, choice-bearing
/// body: `(?:(a.)|(.a)){4,8}` cannot repeat unboundedly, so
/// [`has_unproven_general_loop`]'s `max == INFINITE` guard excludes it, and
/// its body's width does not vary, so [`has_bounded_partition_ambiguity`]'s
/// `lo != hi` guard excludes it too. Repeating a fixed-width body that offers
/// more than one way to match still doubles the path count every iteration,
/// so four or more repeats already carry the same `2^max` explosion its
/// unbounded cousin does -- this is that shape's uncovered residual, not a
/// new hazard. A nullable body whose only choice is between two zero-width
/// ways of matching empty (`(?:(?=a)|(?=b)){4,8}`) is exactly the `lo == hi
/// == 0` instance of it, so this also closes the ambiguity a purely
/// width-based test cannot see for a body that never consumes at all.
pub(super) fn has_unproven_bounded_loop(node: &Node) -> bool {
    if let Node::Loop {
        child, max, kind, ..
    } = node
        && *max != INFINITE
        && *max >= 4
        && !matches!(kind, LoopKind::Atomic)
    {
        let (lo, hi) = child.width();
        if lo == hi && has_choice_point(child, Dir::Forward) {
            return true;
        }
    }
    match node {
        Node::Concatenate(v) | Node::Alternate(v) => v.iter().any(has_unproven_bounded_loop),
        Node::Loop { child, .. }
        | Node::Capture { child, .. }
        | Node::Atomic(child)
        | Node::Lookaround { child, .. } => has_unproven_bounded_loop(child),
        Node::BackreferenceConditional { yes, no, .. } => {
            has_unproven_bounded_loop(yes) || has_unproven_bounded_loop(no)
        }
        Node::ExpressionConditional { cond, yes, no } => {
            has_unproven_bounded_loop(cond)
                || has_unproven_bounded_loop(yes)
                || has_unproven_bounded_loop(no)
        }
        _ => false,
    }
}

/// Whether candidate verification contains a long variable run before more work.
///
/// A standalone class run is already handled by a SIMD scanner. With a suffix,
/// however, every candidate selected from the run's broad first set can replay
/// the full range before discovering that the suffix fails. Twelve variable
/// positions is also where ordinary emission stops unrolling; beyond it the
/// static DFA is cheaper when no stronger reverse prefilter exists.
pub(super) fn has_long_bounded_run_with_continuation(node: &Node) -> bool {
    if let Node::Concatenate(children) = node {
        for child in &children[..children.len().saturating_sub(1)] {
            if let Node::SingleLoop { min, max, .. } = child
                && *max != INFINITE
                && max.saturating_sub(*min) >= 12
            {
                return true;
            }
        }
    }
    match node {
        Node::Concatenate(children) | Node::Alternate(children) => {
            children.iter().any(has_long_bounded_run_with_continuation)
        }
        Node::Loop { child, .. }
        | Node::Capture { child, .. }
        | Node::Atomic(child)
        | Node::Lookaround { child, .. } => has_long_bounded_run_with_continuation(child),
        Node::BackreferenceConditional { yes, no, .. } => {
            has_long_bounded_run_with_continuation(yes)
                || has_long_bounded_run_with_continuation(no)
        }
        Node::ExpressionConditional { cond, yes, no } => {
            has_long_bounded_run_with_continuation(cond)
                || has_long_bounded_run_with_continuation(yes)
                || has_long_bounded_run_with_continuation(no)
        }
        _ => false,
    }
}

/// Whether a finite general loop exceeds the optional unrolling limit.
pub(super) fn has_large_bounded_general_loop(node: &Node) -> bool {
    match node {
        Node::Loop {
            child, min, max, ..
        } => {
            (*max != INFINITE && max.saturating_sub(*min) > MAX_UNROLL)
                || has_large_bounded_general_loop(child)
        }
        Node::Concatenate(children) | Node::Alternate(children) => {
            children.iter().any(has_large_bounded_general_loop)
        }
        Node::Capture { child, .. } | Node::Atomic(child) | Node::Lookaround { child, .. } => {
            has_large_bounded_general_loop(child)
        }
        Node::BackreferenceConditional { yes, no, .. } => {
            has_large_bounded_general_loop(yes) || has_large_bounded_general_loop(no)
        }
        Node::ExpressionConditional { cond, yes, no } => {
            has_large_bounded_general_loop(cond)
                || has_large_bounded_general_loop(yes)
                || has_large_bounded_general_loop(no)
        }
        _ => false,
    }
}

/// Whether a long required leading class run is followed by required input.
///
/// The class-run scanner cheaply rejects short runs, but a long run that does
/// pass it can still produce a candidate at every interior position. A required
/// suffix then makes those candidates expensive to verify. The corpus cases
/// that exposed this use minima of eight or more; standalone runs remain with
/// the fused scanner, which is substantially cheaper than a byte-at-a-time DFA.
pub(super) fn has_long_leading_class_run_with_required_continuation(
    node: &Node,
    bytes: bool,
) -> bool {
    let StartOpt::ClassRun { min, .. } = compute_start_opt(node, bytes) else {
        return false;
    };
    if min < 8 {
        return false;
    }
    let Some((_, _, max)) = leading_class_run(node) else {
        return false;
    };
    crate::reduce::min_length(node) > max
}

/// Whether one unbounded dot-like loop can replay a continuation across the
/// haystack.
///
/// A lazy loop tests the continuation at every expansion point. A greedy loop
/// walks to its end first, then tests the continuation at every position while
/// giving input back. Put either behind a broad start set and an unanchored
/// search can repeat that linear walk at nearly every byte. When an eager DFA is
/// available it performs the same leftmost-first search in one pass.
pub(super) fn unbounded_wildcards(node: &Node) -> usize {
    match node {
        Node::SingleLoop {
            unit: SingleUnit::Notone('\n'),
            max: INFINITE,
            ..
        } => 1,
        Node::SingleLoop {
            unit: SingleUnit::Set(class),
            max: INFINITE,
            ..
        } if class_is_any(class) => 1,
        Node::Loop { child, .. } => unbounded_wildcards(child),
        Node::Concatenate(children) | Node::Alternate(children) => {
            children.iter().map(unbounded_wildcards).sum()
        }
        Node::Capture { child, .. } | Node::Atomic(child) | Node::Lookaround { child, .. } => {
            unbounded_wildcards(child)
        }
        Node::BackreferenceConditional { yes, no, .. } => {
            unbounded_wildcards(yes) + unbounded_wildcards(no)
        }
        Node::ExpressionConditional { cond, yes, no } => {
            unbounded_wildcards(cond) + unbounded_wildcards(yes) + unbounded_wildcards(no)
        }
        _ => 0,
    }
}

pub(super) fn unbounded_repetitions(node: &Node) -> usize {
    match node {
        Node::SingleLoop { max: INFINITE, .. } => 1,
        Node::Loop { child, max, .. } => {
            usize::from(*max == INFINITE) + unbounded_repetitions(child)
        }
        Node::Concatenate(children) | Node::Alternate(children) => {
            children.iter().map(unbounded_repetitions).sum()
        }
        Node::Capture { child, .. } | Node::Atomic(child) | Node::Lookaround { child, .. } => {
            unbounded_repetitions(child)
        }
        Node::BackreferenceConditional { yes, no, .. } => {
            unbounded_repetitions(yes) + unbounded_repetitions(no)
        }
        Node::ExpressionConditional { cond, yes, no } => {
            unbounded_repetitions(cond) + unbounded_repetitions(yes) + unbounded_repetitions(no)
        }
        _ => 0,
    }
}

pub(super) fn has_unbounded_wildcard_with_continuation(node: &Node) -> bool {
    // Adjacent wildcards such as `.*.*=.*` already use the memoized ambiguity
    // path. A DFA is much slower on the short successful workload that shape is
    // used for, and this predicate is for the repeated verification of one run.
    if unbounded_wildcards(node) != 1 {
        return false;
    }

    if let Node::Concatenate(children) = node {
        for (i, child) in children[..children.len().saturating_sub(1)]
            .iter()
            .enumerate()
        {
            if unbounded_wildcards(child) == 0 {
                continue;
            }
            // A consuming prefix already narrows where this loop can run. In
            // particular, `a[a-z]*e` reaches the loop only after a literal
            // scanner found `a`; replacing that with a byte-at-a-time table is
            // almost twice as expensive on the deterministic feature corpus.
            if children[..i]
                .iter()
                .any(|prefix| crate::reduce::min_length(prefix) > 0)
            {
                continue;
            }
            // A lone terminal character is cheaper as the loop's existing
            // scanner/continuation pair. The costly corpus shapes either have
            // a longer literal or more structure after the loop.
            if matches!(
                &children[i + 1..],
                [Node::One(_) | Node::Notone(_) | Node::Set(_)]
            ) {
                continue;
            }
            return true;
        }
    }
    match node {
        Node::Concatenate(children) | Node::Alternate(children) => children
            .iter()
            .any(has_unbounded_wildcard_with_continuation),
        // Captures and atomic wrappers preserve the surrounding flow. Do not
        // descend through another loop: an unbounded loop inside a repeated
        // body does not make the outer, terminal loop an unanchored candidate
        // retry (and doing so would replace efficient run scanners).
        Node::Capture { child, .. } | Node::Atomic(child) => {
            has_unbounded_wildcard_with_continuation(child)
        }
        Node::BackreferenceConditional { yes, no, .. } => {
            has_unbounded_wildcard_with_continuation(yes)
                || has_unbounded_wildcard_with_continuation(no)
        }
        Node::ExpressionConditional { cond, yes, no } => {
            has_unbounded_wildcard_with_continuation(cond)
                || has_unbounded_wildcard_with_continuation(yes)
                || has_unbounded_wildcard_with_continuation(no)
        }
        _ => false,
    }
}

/// Collect the loops whose continuation is worth memoizing.
///
/// Identified by address: emission walks this same tree, so a node marked here
/// is recognised there by pointer. A node that somehow fails to match simply
/// does not get memoized, which costs speed rather than correctness.
pub(super) fn collect_memo_points(node: &Node, out: &mut FastHashSet<*const Node>) {
    if let Node::Concatenate(v) = node {
        for (i, child) in v.iter().enumerate() {
            if let Node::SingleLoop {
                unit,
                min,
                max,
                kind,
                ..
            } = child
                && min != max
                && !matches!(kind, LoopKind::Atomic)
                // Deliberately local: `outer: None` asks only about the rest of
                // this concatenation, which is what this function has always
                // asked. Widening it to the full continuation would change the
                // count `MEMO_THRESHOLD` is compared against, and this is a
                // question about where a point *goes*, not about how expensive
                // the pattern is -- that is `unbounded_ambiguity_exponent`, and
                // it is the one that needed the wider view.
                && loop_is_ambiguous(unit, Some(&Follow::new(&v[i + 1..])))
            {
                out.insert(ptr::from_ref(child));
            }
        }
    }
    // A general loop whose body can match several widths hands its own re-entry
    // more than one position, so the number of ways to reach a given position is
    // the number of ways to partition the text before it -- exponential, and
    // entirely separate from the chained-single-loop shape above. `(?:\w+\s*)+$`
    // is the everyday spelling of it.
    if let Node::Loop { child, kind, .. } = node
        && !matches!(kind, LoopKind::Atomic)
    {
        let (lo, hi) = child.width();
        if lo != hi {
            out.insert(ptr::from_ref(node));
        }
    }
    match node {
        Node::Concatenate(v) | Node::Alternate(v) => {
            for n in v {
                collect_memo_points(n, out);
            }
        }
        Node::Loop { child, .. }
        | Node::Capture { child, .. }
        | Node::Atomic(child)
        | Node::Lookaround { child, .. } => collect_memo_points(child, out),
        Node::BackreferenceConditional { yes, no, .. } => {
            collect_memo_points(yes, out);
            collect_memo_points(no, out);
        }
        Node::ExpressionConditional { cond, yes, no } => {
            collect_memo_points(cond, out);
            collect_memo_points(yes, out);
            collect_memo_points(no, out);
        }
        _ => {}
    }
}

/// Every group number a backreference anywhere in this subexpression reads.
fn backref_reads(node: &Node, out: &mut FastHashSet<u32>) {
    match node {
        Node::Backreference { index, .. } => {
            out.insert(*index);
        }
        Node::BackreferenceConditional { index, yes, no } => {
            out.insert(*index);
            backref_reads(yes, out);
            backref_reads(no, out);
        }
        Node::Concatenate(v) | Node::Alternate(v) => {
            for n in v {
                backref_reads(n, out);
            }
        }
        Node::Loop { child, .. }
        | Node::Capture { child, .. }
        | Node::Atomic(child)
        | Node::Lookaround { child, .. } => backref_reads(child, out),
        Node::ExpressionConditional { cond, yes, no } => {
            backref_reads(cond, out);
            backref_reads(yes, out);
            backref_reads(no, out);
        }
        _ => {}
    }
}

/// The capture slots that are **live** on entry to this subexpression: those a
/// backreference downstream can read before anything overwrites them.
///
/// A classic backward liveness dataflow, and the direction is free — emission is
/// CPS, so a continuation is always compiled before the thing that jumps to it.
/// `live_out` is the set live at this subexpression's continuation, and the
/// result is the set live at its entry. Over-approximating is safe: a slot
/// wrongly called live only costs a memo point.
///
/// A `Capture` is the one construct that *kills*: its close writes the slot, and
/// it sits downstream of everything in the child, so a reader past the group
/// cannot see whatever the slot held before. That single rule is what makes
/// `(?:([ab]+)\1)+c` memoizable — the body writes group 1 before reading it, so
/// nothing is live at the loop's re-entry even though a backreference is in
/// plain sight.
///
/// A lookaround does not kill, because dialects disagree on whether its inner
/// captures survive it, and a loop is unrolled once rather than solved for a
/// fixpoint: the body's transfer is applied to `live_out` widened by everything
/// the body reads, which is an upper bound for the true fixpoint and so lands
/// above it.
fn backref_live_in(node: &Node, live_out: &FastHashSet<u32>) -> FastHashSet<u32> {
    match node {
        Node::Backreference { index, .. } => {
            let mut live = live_out.clone();
            live.insert(*index);
            live
        }
        Node::BackreferenceConditional { index, yes, no } => {
            let mut live = backref_live_in(yes, live_out);
            live.extend(backref_live_in(no, live_out));
            live.insert(*index);
            live
        }
        Node::Concatenate(v) => {
            let mut live = live_out.clone();
            for n in v.iter().rev() {
                live = backref_live_in(n, &live);
            }
            live
        }
        Node::Alternate(v) if !v.is_empty() => {
            let mut live = FastHashSet::default();
            for n in v {
                live.extend(backref_live_in(n, live_out));
            }
            live
        }
        // Only the outside of the group sees the close's write as a kill; see
        // `collect_memo_unsound` for why the inside does not.
        Node::Capture { number, child, .. } => {
            let mut after = live_out.clone();
            after.remove(number);
            backref_live_in(child, &after)
        }
        Node::Loop { child, .. } => {
            let mut upper = live_out.clone();
            backref_reads(child, &mut upper);
            let mut live = backref_live_in(child, &upper);
            live.extend(live_out.iter().copied());
            live
        }
        Node::Atomic(child) => backref_live_in(child, live_out),
        Node::Lookaround { child, .. } => {
            let mut live = live_out.clone();
            backref_reads(child, &mut live);
            live
        }
        Node::ExpressionConditional { cond, yes, no } => {
            let mut live = backref_live_in(yes, live_out);
            live.extend(backref_live_in(no, live_out));
            backref_reads(cond, &mut live);
            live
        }
        _ => live_out.clone(),
    }
}

/// Collect the nodes whose memo point would be **unsound**, by address.
///
/// A memo point records that a matcher function failed at a position and trusts
/// that answer forever. That is a lie the moment the function's result depends
/// on more than the position — and the capture slots are the only such state, so
/// the question is exactly whether a live slot reaches the point. Most patterns
/// have no backreference at all and every node comes back sound, which is why
/// the caller only runs this when [`Node::memo_safe`] has already said otherwise.
///
/// Two kinds of node need different questions asked:
///
/// * A general loop's point stands at the loop's own re-entry, upstream of the
///   body, so it must account for what the body reads: that is `live_in`.
/// * Everything else wraps its own continuation, so `live_out` is the answer.
///
/// Recursion into a `Capture`'s child deliberately does **not** apply the kill
/// that [`backref_live_in`] applies. The close writes `(start, pos)`, and
/// `start` comes from the open, which is *upstream* of every vertex inside the
/// child: two visits to such a vertex at the same position can have begun the
/// group in different places and so write different text. The kill is only real
/// for a vertex that has the open ahead of it too.
pub(super) fn collect_memo_unsound(
    node: &Node,
    live_out: &FastHashSet<u32>,
    out: &mut FastHashSet<*const Node>,
) {
    let unsound = match node {
        Node::Loop { .. } => !backref_live_in(node, live_out).is_empty(),
        _ => !live_out.is_empty(),
    };
    if unsound {
        out.insert(ptr::from_ref(node));
    }
    match node {
        Node::Concatenate(v) => {
            let mut live = live_out.clone();
            for n in v.iter().rev() {
                collect_memo_unsound(n, &live, out);
                live = backref_live_in(n, &live);
            }
        }
        Node::Alternate(v) => {
            for n in v {
                collect_memo_unsound(n, live_out, out);
            }
        }
        Node::Capture { child, .. } | Node::Atomic(child) => {
            collect_memo_unsound(child, live_out, out);
        }
        Node::Loop { child, .. } | Node::Lookaround { child, .. } => {
            collect_memo_unsound(child, &backref_live_in(node, live_out), out);
        }
        Node::BackreferenceConditional { yes, no, .. } => {
            collect_memo_unsound(yes, live_out, out);
            collect_memo_unsound(no, live_out, out);
        }
        Node::ExpressionConditional { cond, yes, no } => {
            collect_memo_unsound(yes, live_out, out);
            collect_memo_unsound(no, live_out, out);
            collect_memo_unsound(cond, &backref_live_in(node, live_out), out);
        }
        _ => {}
    }
}

/// Whether a subtree can answer differently when it is re-entered after a
/// success.
///
/// This is the question that decides whether a loop over it can be driven by
/// iteration. The generated matcher uses the native stack as its backtrack
/// stack: a body function calls the loop's continuation, so the frame has to
/// survive in case that continuation fails and the body has another answer to
/// offer. A body with no second answer has nothing to keep the frame for, and
/// the loop can be a `while` instead of a recursion.
///
/// An alternation is the usual reason a body has a second answer, but it only
/// really has one if two branches can match at the same position. When the
/// branches' edge characters are pairwise disjoint the haystack itself picks
/// the branch, so re-entry has nothing left to try. `dir` is which edge
/// that is — the first character going forward, the last going backward —
/// because it is the character the matcher reads first, and it is the only one
/// disjointness gets to rule on.
///
/// Conservative in the safe direction: anything not understood is assumed to
/// have a choice point, which costs the iterative form and never correctness.
pub(super) fn has_choice_point(node: &Node, dir: Dir) -> bool {
    match node {
        // A fixed sequence of characters matches one way or not at all, and a
        // zero-width test answers yes or no.
        Node::Empty
        | Node::Nothing
        | Node::One(_)
        | Node::Notone(_)
        | Node::Set(_)
        | Node::Multi(_)
        | Node::Anchor(_)
        | Node::Boundary(_) => false,
        // Both produce at most one answer by construction -- that is what they
        // are for -- whatever is inside them.
        Node::Atomic(_) => false,
        // Capture-free assertions offer one answer, even when their bodies branch.
        Node::Lookaround { child, .. } => !capture_slot_numbers(child).is_empty(),
        // Reading a group is deterministic, but the value read is state this
        // analysis does not track. A subroutine call consults its own recursion
        // guard, which is more of the same.
        Node::Backreference { .. } | Node::SubroutineCall { .. } => true,
        // `\K` writes one slot and offers exactly one answer.
        Node::MatchStartReset => false,
        Node::Concatenate(v) => v.iter().enumerate().any(|(i, n)| {
            // A single-unit loop immediately followed (in `dir`) by a required
            // character class disjoint from the loop unit has at most one valid
            // split point — zero choice points.
            let mut inner = n;
            while let Node::Capture { child, .. } = inner {
                inner = child;
            }
            if let Node::SingleLoop { unit, .. } = inner {
                let next = match dir {
                    Dir::Forward => v.get(i + 1),
                    Dir::Backward => i.checked_sub(1).map(|j| &v[j]),
                };
                if let Some(next) = next
                    && let FirstSet::Required(Some(set)) = adjacent_required_set(next, dir)
                    && classes_disjoint(&unit_to_class(unit), &set)
                {
                    return false;
                }
            }
            has_choice_point(n, dir)
        }),
        Node::Alternate(v) => {
            // An alternation offers its later branches on re-entry unless the
            // branches are mutually exclusive, in which case at most one of
            // them was ever available at this position.
            (v.len() > 1 && !branches_mutually_exclusive(v, dir))
                || v.iter().any(|n| has_choice_point(n, dir))
        }
        Node::Capture { child, .. } => has_choice_point(child, dir),
        Node::SingleLoop { min, max, kind, .. } | Node::Loop { min, max, kind, .. }
            if *kind == LoopKind::Atomic =>
        {
            let _ = (min, max);
            false
        }
        // An exact count has one way to run only if its body does; any other
        // bound can give back an iteration.
        Node::SingleLoop { min, max, .. } => min != max,
        Node::Loop {
            child, min, max, ..
        } => min != max || has_choice_point(child, dir),
        Node::BackreferenceConditional { yes, no, .. } => {
            has_choice_point(yes, dir) || has_choice_point(no, dir)
        }
        Node::ExpressionConditional { cond, yes, no } => {
            has_choice_point(cond, dir) || has_choice_point(yes, dir) || has_choice_point(no, dir)
        }
    }
}

/// Whether no two branches of an alternation can match at the same position,
/// which is what makes trying a later branch on re-entry pointless.
///
/// Decided on the branches' edge characters alone: every branch must consume at
/// least one character, must present a known set at the edge the matcher reads
/// first, and those sets must be pairwise disjoint. A nullable branch matches
/// everywhere and so is never exclusive of anything, and an `Unknown` edge — an
/// anchor, a boundary, a backreference — is not a set this can compare.
///
/// The edge has to be the direction-appropriate one. Two branches of different
/// lengths, `ab` and `b`, have disjoint *first* sets, and going forward that
/// settles it. Going backward both are tried against the same end position and
/// both can succeed, giving the two answers this function exists to rule out;
/// their last sets are equal, so asking about the correct edge rejects them.
fn branches_mutually_exclusive(branches: &[Node], dir: Dir) -> bool {
    let mut sets = Vec::with_capacity(branches.len());
    for branch in branches {
        match adjacent_required_set(branch, dir) {
            FirstSet::Required(Some(set)) => sets.push(set),
            _ => return false,
        }
    }
    sets.iter()
        .enumerate()
        .all(|(i, a)| sets[i + 1..].iter().all(|b| classes_disjoint(a, b)))
}

/// The number of haystack *bytes* a subtree always consumes, if it is the same
/// every time.
///
/// A loop whose body has a fixed byte width does not have to remember where its
/// iterations started: the k-th one began `k * width` back, so unwinding a
/// greedy loop is arithmetic rather than a stack. `bytes_mode` is whether the
/// matcher reads raw bytes, in which case every unit is one byte; otherwise a
/// character's width is its UTF-8 length and a class only has one if all of its
/// members share it.
///
/// `None` means "not known to be fixed", which is always a safe answer.
pub(super) fn fixed_byte_width(node: &Node, bytes_mode: bool) -> Option<u32> {
    match node {
        Node::Empty | Node::Anchor(_) | Node::Boundary(_) => Some(0),
        Node::One(c) | Node::Notone(c) => {
            // `Notone` consumes one unit of whatever it *did* match, which in
            // character mode can be any width at all.
            if bytes_mode {
                Some(1)
            } else if matches!(node, Node::One(_)) {
                u32::try_from(c.len_utf8()).ok()
            } else {
                None
            }
        }
        // In byte mode a literal is one byte per character (`literal_needle`
        // maps each `char` to a `u8`), so its width is the character count, not
        // the UTF-8 encoding's length.
        Node::Multi(s) => u32::try_from(if bytes_mode {
            s.chars().count()
        } else {
            s.len()
        })
        .ok(),
        Node::Set(cc) => {
            if bytes_mode {
                Some(1)
            } else {
                class_fixed_utf8_width(cc)
            }
        }
        Node::Concatenate(v) => v.iter().try_fold(0u32, |acc, n| {
            acc.checked_add(fixed_byte_width(n, bytes_mode)?)
        }),
        Node::Alternate(v) => {
            let mut it = v.iter().map(|n| fixed_byte_width(n, bytes_mode));
            let first = it.next()??;
            for w in it {
                if w? != first {
                    return None;
                }
            }
            Some(first)
        }
        Node::Capture { child, .. } | Node::Atomic(child) => fixed_byte_width(child, bytes_mode),
        Node::Lookaround { .. } => Some(0),
        Node::SingleLoop { unit, min, max, .. } if min == max => {
            let per = match unit {
                SingleUnit::One(c) if !bytes_mode => u32::try_from(c.len_utf8()).ok()?,
                SingleUnit::One(_) => 1,
                SingleUnit::Set(cc) if !bytes_mode => class_fixed_utf8_width(cc)?,
                _ => {
                    if bytes_mode {
                        1
                    } else {
                        return None;
                    }
                }
            };
            per.checked_mul(*min)
        }
        Node::Loop {
            child, min, max, ..
        } if min == max => fixed_byte_width(child, bytes_mode)?.checked_mul(*min),
        _ => None,
    }
}

/// Whether removing bytes after a confirmed match preserves capture verification.
pub(super) fn capture_verification_can_truncate(node: &Node) -> bool {
    match node {
        Node::Empty
        | Node::Nothing
        | Node::One(_)
        | Node::Notone(_)
        | Node::Set(_)
        | Node::Multi(_) => true,
        Node::SingleLoop { kind, .. } => *kind != LoopKind::Atomic,
        Node::Concatenate(nodes) | Node::Alternate(nodes) => {
            nodes.iter().all(capture_verification_can_truncate)
        }
        Node::Capture { child, .. } => capture_verification_can_truncate(child),
        Node::Loop { child, kind, .. } => {
            *kind != LoopKind::Atomic && capture_verification_can_truncate(child)
        }
        Node::Anchor(_)
        | Node::Boundary(_)
        | Node::Atomic(_)
        | Node::Lookaround { .. }
        | Node::Backreference { .. }
        | Node::BackreferenceConditional { .. }
        | Node::ExpressionConditional { .. }
        | Node::SubroutineCall { .. }
        | Node::MatchStartReset => false,
    }
}

/// The UTF-8 length shared by every character a class accepts, if there is one.
fn class_fixed_utf8_width(cc: &CharClass) -> Option<u32> {
    // A negated class accepts almost everything, so it has no shared width.
    if cc.negated || !cc.ops.is_empty() {
        return None;
    }
    let mut width: Option<u32> = None;
    for item in &cc.items {
        let (lo, hi) = match item {
            ClassItem::Range(lo, hi) => (*lo, *hi),
            _ => return None,
        };
        let w = u32::try_from(lo.len_utf8()).ok()?;
        if u32::try_from(hi.len_utf8()).ok()? != w {
            return None;
        }
        match width {
            None => width = Some(w),
            Some(prev) if prev == w => {}
            Some(_) => return None,
        }
    }
    width
}
