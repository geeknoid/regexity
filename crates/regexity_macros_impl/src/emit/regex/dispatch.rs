//! Primary portfolio selection, forced-backend emission, and public `emit_regex*` entry points.

use super::*;

/// Emit a complete, self-contained matcher for `root` (already parsed & reduced).
pub(crate) fn emit_regex(root: &Node, opts: &EmitContext) -> TokenStream {
    emit_regex_reporting(root, opts).0
}

/// Leading assertions that can be re-emitted in front of a byte-run's fused
/// loop without changing the position the loop receives.
pub(super) fn leading_assertions_for_run(
    root: &Node,
    run: Option<(*const CharClass, u32)>,
) -> Option<&[Node]> {
    let (cc_ptr, run_min) = run?;
    let Node::Concatenate(children) = root else {
        return None;
    };
    let run_index = children
        .iter()
        .position(|node| !matches!(node, Node::Anchor(_) | Node::Boundary(_)))?;
    match &children[run_index] {
        Node::SingleLoop {
            unit: SingleUnit::Set(cc),
            min,
            ..
        } if ptr::eq(cc_ptr, cc) && run_min == *min => Some(&children[..run_index]),
        _ => None,
    }
}

pub(super) fn lazy_any_suffix(root: &Node) -> Option<(Node, u32)> {
    let Node::Concatenate(children) = root else {
        return None;
    };
    let Some(Node::SingleLoop {
        unit: SingleUnit::Set(cc),
        min: 0,
        max,
        kind: LoopKind::Lazy,
    }) = children.first()
    else {
        return None;
    };
    if children.len() < 2 || !class_is_any(cc) {
        return None;
    }
    Some((Node::concat(children[1..].to_vec()), *max))
}

pub(super) fn prefix_any_end_count(root: &Node) -> Option<PrefixAnyEndCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn tail(node: &Node) -> Option<SingleUnit> {
        match peel(node) {
            Node::SingleLoop {
                unit,
                min: 0,
                max: INFINITE,
                kind: LoopKind::Greedy | LoopKind::Lazy | LoopKind::Atomic,
            } => Some(unit.clone()),
            Node::Loop {
                child,
                min: 0,
                max: INFINITE,
                kind: LoopKind::Greedy | LoopKind::Lazy | LoopKind::Atomic,
            } => match peel(child) {
                Node::One(character) => Some(SingleUnit::One(*character)),
                Node::Notone(character) => Some(SingleUnit::Notone(*character)),
                Node::Set(class) => Some(SingleUnit::Set(class.clone())),
                _ => None,
            },
            _ => None,
        }
    }

    fn run(node: &Node) -> Option<(SingleUnit, u32, u32)> {
        match peel(node) {
            Node::SingleLoop { unit, min, max, .. } => Some((unit.clone(), *min, *max)),
            Node::Loop {
                child, min, max, ..
            } => unit(child).map(|unit| (unit, *min, *max)),
            _ => None,
        }
    }

    fn unit(node: &Node) -> Option<SingleUnit> {
        match peel(node) {
            Node::One(character) => Some(SingleUnit::One(*character)),
            Node::Notone(character) => Some(SingleUnit::Notone(*character)),
            Node::Set(class) => Some(SingleUnit::Set(class.clone())),
            _ => None,
        }
    }

    fn runs_are_disjoint(left: &SingleUnit, right: &SingleUnit) -> bool {
        let left = crate::reduce::unit_to_class(left);
        let right = crate::reduce::unit_to_class(right);
        !(0u8..0x80).any(|byte| left.contains(byte as char) && right.contains(byte as char))
            && (class_matches_no_non_ascii(&left) || class_matches_no_non_ascii(&right))
    }

    let Node::Concatenate(children) = peel(root) else {
        return None;
    };
    let [prefix @ .., tail_node, Node::Anchor(anchor)] = children.as_slice() else {
        return None;
    };
    if prefix.is_empty()
        || !matches!(
            anchor,
            AnchorKind::End | AnchorKind::EndZ | AnchorKind::EndZAny(_)
        )
    {
        return None;
    }
    let (first, false) = pure_literal(&prefix[0])? else {
        return None;
    };
    if first.len() < 2 {
        return None;
    }
    let mut prefix_pieces = Vec::with_capacity(prefix.len().saturating_sub(1));
    for node in &prefix[1..] {
        if let Some(unit) = unit(node) {
            prefix_pieces.push(PrefixAnyPiece::Unit(unit));
            continue;
        }
        if let Some((unit, min, max)) = run(node) {
            prefix_pieces.push(PrefixAnyPiece::Run { unit, min, max });
            continue;
        }
        let (literal, false) = pure_literal(node)? else {
            return None;
        };
        if literal.is_empty() {
            return None;
        }
        prefix_pieces.push(PrefixAnyPiece::Literal(literal));
    }
    for pieces in prefix_pieces.windows(2) {
        let PrefixAnyPiece::Run { unit, .. } = &pieces[0] else {
            continue;
        };
        let disjoint = match &pieces[1] {
            PrefixAnyPiece::Literal(literal) => literal
                .chars()
                .next()
                .is_some_and(|first| !crate::reduce::unit_to_class(unit).contains(first)),
            PrefixAnyPiece::Unit(next) | PrefixAnyPiece::Run { unit: next, .. } => {
                runs_are_disjoint(unit, next)
            }
        };
        if !disjoint {
            return None;
        }
    }
    Some(PrefixAnyEndCount {
        first,
        prefix: prefix_pieces,
        tail: tail(tail_node)?,
        anchor: *anchor,
    })
}

pub(super) fn greedy_any_literal_chain_count(
    root: &Node,
    terminator: u8,
) -> Option<GreedyAnyLiteralChainCount> {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Gap {
        All,
        Line(u8),
    }

    fn parts<'a>(node: &'a Node, out: &mut Vec<&'a Node>) {
        match node {
            Node::Capture { child, .. } => parts(child, out),
            Node::Concatenate(children) => {
                for child in children {
                    parts(child, out);
                }
            }
            Node::Empty => {}
            node => out.push(node),
        }
    }

    fn gap(
        node: &Node,
        terminator: u8,
        allow_nonempty: bool,
        terminal: bool,
    ) -> Option<(Gap, u32, LoopKind)> {
        let (kind, min) = match node {
            Node::SingleLoop { kind, min, .. } | Node::Loop { kind, min, .. } => (*kind, *min),
            _ => return None,
        };
        if min > u32::from(allow_nonempty) || (kind == LoopKind::Atomic && !terminal) {
            return None;
        }
        let mode = match node {
            Node::SingleLoop {
                unit: SingleUnit::Set(class),
                max: INFINITE,
                ..
            } if class_is_universal(class) => Some(Gap::All),
            Node::SingleLoop {
                unit: SingleUnit::Notone(character),
                max: INFINITE,
                ..
            } if terminator.is_ascii() && u32::from(terminator) == *character as u32 => {
                Some(Gap::Line(terminator))
            }
            Node::Loop {
                child,
                max: INFINITE,
                ..
            } => match child.as_ref() {
                Node::Set(class) if class_is_universal(class) => Some(Gap::All),
                Node::Notone(character)
                    if terminator.is_ascii() && u32::from(terminator) == *character as u32 =>
                {
                    Some(Gap::Line(terminator))
                }
                _ => None,
            },
            _ => None,
        }?;
        Some((mode, min, kind))
    }

    let mut nodes = Vec::new();
    parts(root, &mut nodes);
    let (&first, rest) = nodes.split_first()?;
    let (prefix, prefix_min_one, leading, rest) = if gap(first, terminator, false, false).is_some()
    {
        (None, false, Some(first), rest)
    } else {
        let unit_and_min = match first {
            Node::SingleLoop {
                unit,
                min: min @ (0 | 1),
                max: INFINITE,
                kind: LoopKind::Greedy | LoopKind::Lazy,
            } => Some((unit.clone(), *min == 1)),
            Node::Loop {
                child,
                min: min @ (0 | 1),
                max: INFINITE,
                kind: LoopKind::Greedy | LoopKind::Lazy,
            } => match child.as_ref() {
                Node::Set(class) => Some((SingleUnit::Set(class.clone()), *min == 1)),
                Node::One(character) => Some((SingleUnit::One(*character), *min == 1)),
                Node::Notone(character) => Some((SingleUnit::Notone(*character), *min == 1)),
                _ => None,
            },
            _ => None,
        };
        if let Some((unit, min_one)) = unit_and_min {
            if min_one {
                (Some(unit), true, None, rest)
            } else {
                let (&first, rest) = rest.split_first()?;
                (Some(unit), false, Some(first), rest)
            }
        } else {
            (None, false, None, nodes.as_slice())
        }
    };
    let (mode, leading_kind) = if let Some(first) = leading {
        let (mode, _, kind) = gap(first, terminator, false, false)?;
        (mode, kind)
    } else if prefix_min_one {
        // `[prefix+, lit0, Notone(term)[+*], lit1, ...]` stays within one line
        // when `prefix` does not match `terminator` and every internal gap is
        // a greedy line-bounded gap: the last greedy gap consumes up to the
        // final closing literal on the line, so each line contributes at most
        // one match.
        (Gap::Line(terminator), LoopKind::Greedy)
    } else {
        // Count-neutral leading lazy gaps may already be erased. Unanchored
        // literal search supplies their start discovery without consuming bytes.
        let (mode, _, kind) = gap(nodes.last()?, terminator, true, true)?;
        if kind == LoopKind::Lazy {
            return None;
        }
        (mode, LoopKind::Lazy)
    };
    let mut lazy = leading_kind == LoopKind::Lazy;
    let mut greedy_tail = false;
    let mut nonempty_tail = false;
    let mut literals = Vec::new();
    let mut nonempty_gaps = Vec::new();
    let mut literal = String::new();
    for (index, node) in rest.iter().enumerate() {
        let terminal = index + 1 == rest.len();
        if let Some((boundary, min, kind)) = gap(node, terminator, true, terminal) {
            if boundary != mode || literal.is_empty() {
                return None;
            }
            lazy |= kind == LoopKind::Lazy;
            if terminal {
                greedy_tail = kind != LoopKind::Lazy;
                nonempty_tail = min != 0;
            } else {
                nonempty_gaps.push(min != 0);
            }
            literals.push(std::mem::take(&mut literal));
        } else {
            match node {
                Node::One(character) => literal.push(*character),
                Node::Multi(text) => literal.push_str(text),
                _ => return None,
            }
        }
    }
    if !literal.is_empty() {
        literals.push(literal);
    }
    let prefix_unit = if prefix_min_one {
        if lazy {
            return None;
        }
        let unit = prefix?;
        let class = crate::reduce::unit_to_class(&unit);
        if !terminator.is_ascii() || class.contains(terminator as char) {
            return None;
        }
        Some(unit)
    } else {
        if (lazy || prefix.is_some()) && !greedy_tail {
            return None;
        }
        if let Some(unit) = prefix {
            let class = crate::reduce::unit_to_class(&unit);
            // The prefix must not consume a whole successful line before the
            // line-bounded gaps get a chance to match it.
            if literals
                .first()?
                .chars()
                .all(|character| class.contains(character))
            {
                return None;
            }
        }
        None
    };
    let terminator = match mode {
        Gap::All => None,
        Gap::Line(byte) => Some(byte),
    };
    if literals.len() < 2
        || nonempty_gaps.len() + 1 != literals.len()
        || terminator.is_some_and(|byte| literals.iter().any(|s| s.as_bytes().contains(&byte)))
    {
        return None;
    }
    // A greedy leading gap selects the last feasible chain. A greedy tail
    // instead consumes the remainder, so lazy internal gaps also count once.
    Some(GreedyAnyLiteralChainCount {
        literals,
        nonempty_gaps,
        terminator,
        nonempty_tail,
        prefix_unit,
    })
}

pub(super) fn greedy_any_literal_count(root: &Node) -> Option<GreedyAnyLiteralCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn peel_captures(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } => peel_captures(child),
            _ => node,
        }
    }

    let Node::Concatenate(children) = peel(root) else {
        return None;
    };
    let [prefix, suffix @ ..] = children.as_slice() else {
        return None;
    };
    let terminator = match peel_captures(prefix) {
        Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min: 0,
            max: INFINITE,
            kind: LoopKind::Greedy,
        } if class_is_any(class) => None,
        Node::SingleLoop {
            unit: SingleUnit::Notone('\n'),
            min: 0,
            max: INFINITE,
            kind: LoopKind::Greedy,
        } => Some(b'\n'),
        Node::Loop {
            child,
            min: 0,
            max: INFINITE,
            kind: LoopKind::Greedy,
        } => match peel(child) {
            Node::Set(class) if class_is_any(class) => None,
            Node::Notone('\n') => Some(b'\n'),
            _ => return None,
        },
        _ => return None,
    };
    let (literal, case_insensitive) = pure_literal(&Node::concat(suffix.to_vec()))?;
    // A line-crossing suffix can end before another match on its final line;
    // counting whole terminated lines would skip that match.
    if case_insensitive
        || literal.is_empty()
        || terminator.is_some_and(|terminator| literal.as_bytes().contains(&terminator))
    {
        return None;
    }
    Some(GreedyAnyLiteralCount {
        literal,
        terminator,
    })
}

pub(super) fn nullable_greedy_suffix_count(root: &Node) -> Option<NullableGreedySuffixCount> {
    greedy_suffix_segment_count(nullable_greedy_suffix_branch(root)?)
}

pub(super) fn guarded_nullable_greedy_suffix_count(
    root: &Node,
) -> Option<GuardedNullableGreedySuffixCount> {
    let Node::Concatenate(parts) = nullable_greedy_suffix_branch(root)? else {
        return None;
    };
    let [
        Node::Boundary(
            start_boundary @ (BoundaryKind::Boundary
            | BoundaryKind::EcmaBoundary
            | BoundaryKind::NonBoundary
            | BoundaryKind::NonEcmaBoundary),
        ),
        rest @ ..,
    ] = parts.as_slice()
    else {
        return None;
    };
    Some(GuardedNullableGreedySuffixCount {
        segment: unit_fallback_suffix_segment_count(&Node::concat(rest.to_vec()))?,
        start_boundary: *start_boundary,
    })
}

pub(super) fn nullable_greedy_suffix_branch(root: &Node) -> Option<&Node> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } => peel(child),
            _ => node,
        }
    }

    let greedy = match peel(root) {
        Node::Alternate(branches) => {
            let [greedy, fallback] = branches.as_slice() else {
                return None;
            };
            if !matches!(
                peel(fallback),
                Node::Empty
                    | Node::SingleLoop {
                        min: 0,
                        kind: LoopKind::Lazy,
                        ..
                    }
            ) {
                return None;
            }
            greedy
        }
        Node::Loop {
            child,
            min: 0,
            max: 1,
            kind: LoopKind::Greedy,
        } => child,
        _ => return None,
    };
    Some(peel(greedy))
}

pub(super) fn class_nullable_greedy_suffix_count(
    root: &Node,
) -> Option<ClassNullableGreedySuffixCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } => peel(child),
            _ => node,
        }
    }

    fn segment(greedy: &Node) -> Option<(SingleUnit, u8, u32)> {
        if unit_fallback_suffix_segment_count(greedy).is_some() {
            return None;
        }
        class_greedy_suffix_segment_count(greedy)
    }

    let (greedy, atomic_optional) = if let Some(greedy) = nullable_greedy_suffix_branch(root) {
        (greedy, false)
    } else {
        let Node::Loop {
            child,
            min: 0,
            max: 1,
            kind: LoopKind::Atomic,
        } = peel(root)
        else {
            return None;
        };
        (peel(child), true)
    };
    let (start_boundary, segment) = match greedy {
        Node::Concatenate(parts) => match parts.as_slice() {
            [
                Node::Boundary(
                    boundary @ (BoundaryKind::Boundary
                    | BoundaryKind::EcmaBoundary
                    | BoundaryKind::NonBoundary
                    | BoundaryKind::NonEcmaBoundary),
                ),
                rest @ ..,
            ] => (Some(*boundary), segment(&Node::concat(rest.to_vec()))?),
            _ => (None, segment(greedy)?),
        },
        _ => return None,
    };
    let (unit, suffix, min) = segment;
    if atomic_optional && min == 0 {
        return None;
    }
    Some(ClassNullableGreedySuffixCount {
        unit,
        suffix,
        min,
        start_boundary,
    })
}

pub(super) fn unicode_nullable_greedy_suffix_count(
    root: &Node,
) -> Option<UnicodeNullableGreedySuffixCount> {
    unicode_greedy_suffix_segment_count(nullable_greedy_suffix_branch(root)?)
}

pub(super) fn unicode_greedy_suffix_segment_count(
    greedy: &Node,
) -> Option<UnicodeNullableGreedySuffixCount> {
    let Node::Concatenate(parts) = greedy else {
        return None;
    };
    let [prefix, rest @ ..] = parts.as_slice() else {
        return None;
    };
    let Node::SingleLoop {
        unit: SingleUnit::Notone(terminator),
        min: 0,
        max: INFINITE,
        kind: LoopKind::Greedy,
    } = prefix
    else {
        return None;
    };
    if terminator.is_ascii() {
        return None;
    }
    let (literal, folded) = pure_literal(&Node::concat(rest.to_vec()))?;
    let [suffix] = literal.as_bytes() else {
        return None;
    };
    (!folded && suffix.is_ascii()).then_some(UnicodeNullableGreedySuffixCount {
        suffix: *suffix,
        terminator: *terminator,
    })
}

pub(super) fn greedy_suffix_segment_count(greedy: &Node) -> Option<NullableGreedySuffixCount> {
    let Node::Concatenate(parts) = greedy else {
        return None;
    };
    let [prefix, rest @ ..] = parts.as_slice() else {
        return None;
    };
    let Node::SingleLoop {
        unit,
        min: 0,
        max: INFINITE,
        kind: LoopKind::Greedy,
    } = prefix
    else {
        return None;
    };
    let terminator = match unit {
        SingleUnit::Set(class) if class_is_any(class) => None,
        SingleUnit::Notone(excluded) if excluded.is_ascii() => Some(*excluded as u8),
        _ => return None,
    };
    let (literal, folded) = pure_literal(&Node::concat(rest.to_vec()))?;
    let [suffix] = literal.as_bytes() else {
        return None;
    };
    (!folded && suffix.is_ascii() && terminator != Some(*suffix)).then_some(
        NullableGreedySuffixCount {
            suffix: *suffix,
            terminator,
        },
    )
}

pub(super) fn unit_fallback_suffix_segment_count(
    greedy: &Node,
) -> Option<UnitFallbackSuffixSegment> {
    greedy_suffix_segment_count(greedy)
        .map(UnitFallbackSuffixSegment::Ascii)
        .or_else(|| {
            unicode_greedy_suffix_segment_count(greedy).map(UnitFallbackSuffixSegment::Unicode)
        })
}

pub(super) fn unit_greedy_suffix_segment_count(greedy: &Node) -> Option<UnitGreedySuffixSegment> {
    if let Some(segment) = unit_fallback_suffix_segment_count(greedy) {
        return Some(UnitGreedySuffixSegment::Delimited(segment));
    }
    let (unit, suffix, min) = class_greedy_suffix_segment_count(greedy)?;
    Some(UnitGreedySuffixSegment::Class { unit, suffix, min })
}

pub(super) fn class_greedy_suffix_segment_count(greedy: &Node) -> Option<(SingleUnit, u8, u32)> {
    let Node::Concatenate(parts) = greedy else {
        return None;
    };
    let [prefix, rest @ ..] = parts.as_slice() else {
        return None;
    };
    let Node::SingleLoop {
        unit: unit @ (SingleUnit::One(_) | SingleUnit::Set(_)),
        min,
        max: INFINITE,
        kind: kind @ (LoopKind::Greedy | LoopKind::Atomic),
    } = prefix
    else {
        return None;
    };
    let (literal, folded) = pure_literal(&Node::concat(rest.to_vec()))?;
    let [suffix] = literal.as_bytes() else {
        return None;
    };
    if *kind == LoopKind::Atomic
        && !match unit {
            SingleUnit::One(character) => *character != char::from(*suffix),
            SingleUnit::Set(class) => {
                class_ascii_membership_exact(class) && !class.contains(char::from(*suffix))
            }
            SingleUnit::Notone(_) => false,
        }
    {
        return None;
    }
    (!folded && suffix.is_ascii() && *min != INFINITE).then(|| (unit.clone(), *suffix, *min))
}

pub(super) fn unit_fallback_greedy_suffix_count(
    root: &Node,
) -> Option<UnitFallbackGreedySuffixCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } => peel(child),
            _ => node,
        }
    }
    fn unit(node: &Node) -> Option<SingleUnit> {
        match peel(node) {
            Node::One(ch) => Some(SingleUnit::One(*ch)),
            Node::Notone(ch) => Some(SingleUnit::Notone(*ch)),
            Node::Set(class) => Some(SingleUnit::Set(class.clone())),
            _ => None,
        }
    }

    let Node::Alternate(branches) = peel(root) else {
        return None;
    };
    let [greedy, fallback] = branches.as_slice() else {
        return None;
    };
    // A terminal optional unit has no continuation to backtrack into.
    let (fallback, optional) = match peel(fallback) {
        Node::SingleLoop {
            unit,
            min: 0,
            max: 1,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        } => (unit.clone(), true),
        Node::Loop {
            child,
            min: 0,
            max: 1,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        } => (unit(child)?, true),
        node => (unit(node)?, false),
    };
    let (segment, start_boundary) = match peel(greedy) {
        Node::Concatenate(parts)
            if let [
                Node::Boundary(
                    kind @ (BoundaryKind::Boundary
                    | BoundaryKind::EcmaBoundary
                    | BoundaryKind::NonBoundary
                    | BoundaryKind::NonEcmaBoundary),
                ),
                rest @ ..,
            ] = parts.as_slice() =>
        {
            (
                unit_greedy_suffix_segment_count(&Node::concat(rest.to_vec()))?,
                Some(*kind),
            )
        }
        node => (unit_greedy_suffix_segment_count(node)?, None),
    };
    Some(UnitFallbackGreedySuffixCount {
        segment,
        start_boundary,
        fallback,
        optional,
    })
}

pub(super) fn greedy_negated_range_alternation_count(
    root: &Node,
) -> Option<GreedyNegatedRangeAlternationCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    let Node::Alternate(branches) = peel(root) else {
        return None;
    };
    let [greedy_branch, range_branch] = branches.as_slice() else {
        return None;
    };
    let Node::Set(range) = peel(range_branch) else {
        return None;
    };
    let [ClassItem::Range(lo, hi)] = range.items.as_slice() else {
        return None;
    };
    if range.negated || range.has_ops() || !lo.is_ascii() || !hi.is_ascii() {
        return None;
    }
    let Node::Concatenate(parts) = peel(greedy_branch) else {
        return None;
    };
    let [prefix, suffix] = parts.as_slice() else {
        return None;
    };
    let dot = match peel(prefix) {
        Node::SingleLoop {
            unit: SingleUnit::Notone('\n'),
            min: 0,
            max: INFINITE,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        } => true,
        Node::Loop {
            child,
            min: 0,
            max: INFINITE,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        } => matches!(peel(child), Node::Notone('\n')),
        _ => false,
    };
    let Node::Set(negated) = peel(suffix) else {
        return None;
    };
    (dot && negated.negated && !negated.has_ops() && negated.items == range.items).then_some(
        GreedyNegatedRangeAlternationCount {
            lo: *lo as u8,
            hi: *hi as u8,
        },
    )
}

pub(super) fn bounded_ascii_letter_context_count(
    root: &Node,
) -> Option<BoundedAsciiLetterContextCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn fixed_letters(node: &Node) -> Option<u32> {
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min,
            max,
            ..
        } = peel(node)
        else {
            return None;
        };
        (!class.negated
            && !class.has_ops()
            && min == max
            && *min > 0
            && matches!(
                class.items.as_slice(),
                [ClassItem::Range('A', 'Z'), ClassItem::Range('a', 'z')]
            ))
        .then_some(*min)
    }

    fn ascii_whitespace(node: &Node) -> bool {
        matches!(
            peel(node),
            Node::SingleLoop {
                unit: SingleUnit::Set(CharClass {
                    negated: false,
                    items,
                    ops,
                }),
                min: 1,
                max: INFINITE,
                ..
            } if ops.is_empty()
                && matches!(items.as_slice(), [ClassItem::Builtin(Builtin::AsciiSpace)])
        )
    }

    fn bounded_any(node: &Node) -> Option<u32> {
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min: 0,
            max,
            ..
        } = peel(node)
        else {
            return None;
        };
        (!class.negated
            && !class.has_ops()
            && *max != INFINITE
            && matches!(
                class.items.as_slice(),
                [
                    ClassItem::Builtin(Builtin::AsciiSpace),
                    ClassItem::Builtin(Builtin::AsciiNotSpace)
                ]
            ))
        .then_some(*max)
    }

    let Node::Concatenate(nodes) = peel(root) else {
        return None;
    };
    let [
        left_letters,
        left_space,
        left_gap,
        literal,
        right_gap,
        right_space,
        right_letters,
    ] = nodes.as_slice()
    else {
        return None;
    };
    let letters = fixed_letters(left_letters)?;
    let gap_max = bounded_any(left_gap)?;
    let literal = match peel(literal) {
        Node::One(character) if character.is_ascii() => character.to_string(),
        Node::Multi(literal) if literal.is_ascii() && !literal.is_empty() => literal.clone(),
        _ => return None,
    };
    (fixed_letters(right_letters) == Some(letters)
        && ascii_whitespace(left_space)
        && ascii_whitespace(right_space)
        && bounded_any(right_gap) == Some(gap_max))
    .then_some(BoundedAsciiLetterContextCount {
        literal,
        gap_max,
        letters,
    })
}

pub(super) fn end_class_literal_count(root: &Node) -> Option<EndClassLiteralCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    let Node::Concatenate(children) = peel(root) else {
        return None;
    };
    let (last, body) = children.split_last()?;
    if !matches!(peel(last), Node::Anchor(AnchorKind::End)) {
        return None;
    }
    let (first, suffix) = body.split_first()?;
    let Node::SingleLoop {
        unit,
        min: 1,
        max: INFINITE,
        ..
    } = peel(first)
    else {
        return None;
    };
    let class_ascii_positive = |class: &CharClass| {
        !class.negated
            && !class.has_ops()
            && class
                .items
                .iter()
                .all(|item| matches!(item, ClassItem::Range(_, hi) if hi.is_ascii()))
    };
    let ascii_positive = match unit {
        SingleUnit::One(character) => character.is_ascii(),
        SingleUnit::Set(class) => class_ascii_positive(class),
        SingleUnit::Notone(_) => false,
    };
    if !ascii_positive || suffix.is_empty() {
        return None;
    }
    let (literal, case_insensitive) = pure_literal(&Node::concat(suffix.to_vec()))?;
    (!case_insensitive && !literal.is_empty() && literal.is_ascii()).then_some(
        EndClassLiteralCount {
            unit: unit.clone(),
            literal,
        },
    )
}

pub(super) fn emit_lazy_any_suffix(suffix: &Node, max: u32, opts: &EmitContext) -> TokenStream {
    let type_ident = Ident::new(&opts.type_name, Span::call_site());
    let module = Ident::new(
        &format!("__regexity_{}", opts.type_name.to_lowercase()),
        Span::call_site(),
    );
    let suffix_type = format!("{}LazySuffix", opts.type_name);
    let suffix_module = Ident::new(
        &format!("__regexity_{}", suffix_type.to_lowercase()),
        Span::call_site(),
    );
    let required_facts = RequiredFacts::analyze(suffix, opts.bytes, opts.heuristics);
    let immediate_suffix = required_facts
        .pure_literals
        .as_ref()
        .and_then(|set| set.sequence.original.first())
        .map(|literal| literal_needle(opts.bytes, literal))
        .filter(|literal| !literal.is_empty())
        .map(|literal| {
            let needle = Literal::byte_string(&literal);
            let len = Literal::usize_unsuffixed(literal.len());
            quote! {
                if bytes
                    .get(from..from.saturating_add(#len))
                    .is_some_and(|candidate| candidate == #needle)
                {
                    return ::core::option::Option::Some((
                        from,
                        from + #len,
                        [::core::option::Option::None; NCAPS],
                    ));
                }
            }
        })
        .unwrap_or_default();
    let suffix_opts = EmitContext {
        type_name: suffix_type,
        pattern: opts.pattern.clone(),
        visibility: TokenStream::new(),
        attributes: generated_code_attr(),
        runtime_path: opts.runtime_path.clone(),
        public_runtime_path: opts.public_runtime_path.clone(),
        capture_count: 0,
        capture_names: FastHashMap::default(),
        right_to_left: false,
        line_terminator: opts.line_terminator,
        unset_backref: opts.unset_backref,
        bytes: opts.bytes,
        heuristics: opts.heuristics,
        bounded_cps_start_admission: false,
        specialized_count: opts.specialized_count,
        semantic_profile: opts.semantic_profile,
        pattern_facts: PatternFacts::single(suffix, &required_facts),
        required_facts,
        push: None,
        dfa: None,
        dfa_decline: Some(NO_TABLE_COMPILED),
        dfa_floor_rescue: false,
        programs: Rc::new(BackendPrograms::none()),
        forced_backend: None,
        internal_span_fallback: false,
        forced_operation: None,
        cps_bound: OnceCell::new(),
    };
    let suffix_tokens = emit_regex(suffix, &suffix_opts);
    let rt = &opts.runtime_path;
    let vis = &opts.visibility;
    let attrs = &opts.attributes;
    let pattern_lit = &opts.pattern;
    let regex_impl = emit_regex_impl(
        &type_ident,
        rt,
        &module,
        RegexImplShape::Forward,
        opts.bytes,
        false,
    );
    let push_type = emit_push_type(&type_ident, vis, rt, opts.bytes, opts.push);
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(&opts.pattern));
    let gen_attr = generated_code_attr();
    let recover_start = if max == INFINITE {
        quote! { let start = from; }
    } else {
        let max = Literal::u32_unsuffixed(max);
        quote! {
            let mut start = suffix_start;
            for _ in 0..#max {
                if start <= from {
                    start = from;
                    break;
                }
                let previous = #rt::prev_pos(bytes, start, true);
                if previous < from {
                    start = from;
                    break;
                }
                start = previous;
            }
        }
    };
    quote! {
        #suffix_tokens

        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = 1;
            pub const NGROUPS: usize = 1;
            pub const MIN_LEN: usize = 0;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> =
                ::core::option::Option::Some(1);
            pub const PATTERN: &str = #pattern_lit;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] =
                &[::core::option::Option::None];

            #[inline]
            pub fn run_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                #immediate_suffix
                super::#suffix_module::run_from(bytes, from).map(|(suffix_start, end, _)| {
                    #recover_start
                    (start, end, [::core::option::Option::None; NCAPS])
                })
            }
        }

        #regex_impl
        #push_type
    }
}

/// [`emit_regex`], also reporting which codegen decisions were taken.
///
/// The facts come from the sites that make the choices rather than from a second
/// reading of the same predicates, so they cannot drift from the emitted code --
/// which is the whole point of having them. See [`CodegenFacts`].
pub(super) fn reported_plans(opts: &EmitContext, required: RequiredFact) -> OperationPlans {
    super::facts::operation_plans(
        required,
        opts.pattern_facts.requirements(opts.semantic_profile),
        opts.push.is_some(),
    )
}

/// The complete [`CodegenFacts`] for a matcher a selected specialized family
/// lowered.
///
/// `chosen` is the backend that family lowers through and `declines` is every
/// family it outranked, both handed in by [`emit_primary_portfolio`]: this
/// runs *after* selection, so it reports a comparison rather than a single
/// unconditional entry (P7).
pub(super) fn early_codegen_facts(
    opts: &EmitContext,
    root: &Node,
    chosen: PlanBackend,
    declines: &PrimaryDeclines,
    strategy: SearchStrategy,
    count: CountPlanSpec,
) -> CodegenFacts {
    early_codegen_facts_with_required(
        opts,
        root,
        ReportedFind::RequiredCandidate(chosen),
        declines,
        strategy,
        count,
        opts.required_facts.selected.fact(),
    )
}

/// [`early_codegen_facts`] for a family whose emitted matcher *is* its own
/// candidate stream.
///
/// The eager table walks a determinized automaton rather than scanning for
/// the forward candidate the families around it are priced from, so
/// [`reported_plans`] -- which derives every operation from that candidate --
/// describes a matcher this route never emitted. Reporting from the same
/// [`PlanCandidate`] the selection chose is what keeps `CodegenFacts::plans`
/// and the tokens one description instead of two (P7), and is exactly what
/// `force_backend(Dfa)` already does through [`forced_codegen_facts`].
pub(super) fn early_codegen_facts_from_candidate(
    opts: &EmitContext,
    root: &Node,
    declines: &PrimaryDeclines,
    strategy: SearchStrategy,
    candidate: &PlanCandidate,
    count: CountPlanSpec,
) -> CodegenFacts {
    early_codegen_facts_with_required(
        opts,
        root,
        ReportedFind::OwnCandidate(candidate),
        declines,
        strategy,
        count,
        opts.required_facts.selected.fact(),
    )
}

/// Where a selected family's reported `find` plan comes from.
///
/// Most families scan the pattern's authoritative required candidate, so
/// [`reported_plans`] derives every operation from it and the family only has
/// to name the backend it lowers through. A family whose emitted matcher *is*
/// its own candidate stream has no such fact to report from, and reporting
/// the forward one anyway is how `CodegenFacts::plans` came to describe a
/// matcher the route never emitted (P7).
#[derive(Clone, Copy)]
pub(super) enum ReportedFind<'a> {
    RequiredCandidate(PlanBackend),
    OwnCandidate(&'a PlanCandidate),
}

impl ReportedFind<'_> {
    /// The backend the emitted matcher lowers through, which is the key its
    /// attempt is recorded under either way.
    const fn backend(self) -> PlanBackend {
        match self {
            Self::RequiredCandidate(backend) => backend,
            Self::OwnCandidate(candidate) => candidate.plan.backend,
        }
    }
}

pub(super) fn early_codegen_facts_with_required(
    opts: &EmitContext,
    root: &Node,
    find: ReportedFind<'_>,
    declines: &PrimaryDeclines,
    strategy: SearchStrategy,
    spec: CountPlanSpec,
    required: RequiredFact,
) -> CodegenFacts {
    let count = early_count_plan_with_required(opts, spec, required);
    let complexity = spec.complexity_bound(
        (spec.backend() == PlanBackend::Dfa)
            .then(|| bounded_match_bytes(root))
            .flatten(),
    );
    let score = PlanScore {
        capture_cost: 0,
        ..opts.required_facts.selection
    };
    let mut backends = BackendPortfolio::unconditional(count.backend, score);
    backends.set_chosen_complexity(complexity);
    if let Some(forced) = opts
        .forced_for(RegexOperation::Count)
        .or(opts.forced_backend)
        && forced != count.backend
    {
        backends.push(BackendAttempt {
            backend: forced,
            outcome: Err(BackendDecline::Other(
                "no count family for this pattern lowers through this backend",
            )),
            complexity: ComplexityBound::Unspecified,
        });
    }
    early_codegen_facts_with_count(
        opts,
        root,
        find,
        declines,
        strategy,
        count,
        Some((
            backends,
            RegimeDispatch::single(count.backend, complexity),
            PlanCandidate::new(count, complexity, score).work_equation(),
        )),
    )
}

#[expect(
    clippy::large_types_passed_by_value,
    reason = "the owned fixed-size plan is transferred into the selected lowering without heap allocation"
)]
/// [`early_codegen_facts`], also reporting the count operation's own compared
/// portfolio where the route ran one (P11).
pub(super) fn early_codegen_facts_with_count(
    opts: &EmitContext,
    root: &Node,
    find: ReportedFind<'_>,
    declines: &PrimaryDeclines,
    strategy: SearchStrategy,
    count: OperationPlan,
    count_portfolio: Option<(BackendPortfolio, RegimeDispatch, WorkEquation)>,
) -> CodegenFacts {
    let plans = match find {
        ReportedFind::OwnCandidate(candidate) => forced_operation_plans(opts, candidate, count),
        ReportedFind::RequiredCandidate(_) => {
            let mut plans = reported_plans(opts, opts.required_facts.selected.fact());
            plans.count = count;
            plans
        }
    };
    let score = opts.required_facts.selection;
    // Record every competing backend at its own price and each outranked family with its
    // structured decline. Operation-specific eligibility prevents capture-erased alternatives
    // from appearing as valid capture-publishing plans.
    let mut backends = primary_backend_portfolio(opts, root, find.backend(), score);
    declines.record_into(&mut backends);
    let backends = backends;
    CodegenFacts {
        strategy,
        plans,
        memoized: false,
        fused_leading_run: false,
        emitted_funcs: 0,
        alternation_switches: 0,
        score,
        work: super::facts::selected_work(plans.find, backends, score),
        candidates: opts.required_facts.comparison,
        backends,
        operations: super::facts::operation_portfolios(
            plans,
            backends,
            score,
            count_portfolio,
            None,
        ),
    }
}

pub(super) fn early_count_plan(opts: &EmitContext, spec: CountPlanSpec) -> OperationPlan {
    early_count_plan_with_required(opts, spec, opts.required_facts.selected.fact())
}

/// Every operation's plan when one forced backend answers the whole matcher.
///
/// `candidate` is the forced backend's own [`PlanCandidate`] -- the same one
/// [`primary_backend_portfolio`] reports it through -- so the plan named here
/// and the tokens `emit_forced_backend` emitted come from one description
/// rather than two. Each operation then states its own contract over it, in
/// exactly the way `super::facts::operation_plans` does for the unforced
/// decision: `is_match` stops at the first accepting position, `anchored`
/// matches at a position it is handed rather than searching for one, and the
/// capture-erasing operations erase.
///
/// Without this the forced routes reported the *unforced* plans (a prefilter
/// candidate source, a CPS validator, a `Literal` backend) alongside forced
/// tokens, so `CodegenFacts::plans` and `CodegenFacts::operations` described
/// a matcher that was never emitted.
pub(super) fn forced_operation_plans(
    opts: &EmitContext,
    candidate: &PlanCandidate,
    count: OperationPlan,
) -> OperationPlans {
    let requirements = opts.pattern_facts.requirements(opts.semantic_profile);
    let mut plans = OperationPlans::fallback(requirements, opts.push.is_some());
    let search = OperationPlan {
        requirements,
        ..candidate.plan
    };
    plans.is_match = RegexOperation::IsMatch.erase_captures(OperationPlan {
        advance: AdvancePlan::SingleResult,
        ..search
    });
    plans.find = RegexOperation::Find.erase_captures(search);
    plans.count = count;
    plans.split = RegexOperation::Split.erase_captures(search);
    plans.captures = RegexOperation::Captures.erase_captures(search);
    plans.replacement = RegexOperation::Replacement.erase_captures(search);
    plans.anchored = RegexOperation::Anchored.erase_captures(OperationPlan {
        candidate: CandidateSource::SuppliedPosition,
        advance: AdvancePlan::SingleResult,
        anchor: AnchorPlan::SuppliedPosition,
        required: RequiredFact {
            position: RequiredPosition::FixedOffset(0),
            content: RequiredContent::Supplied,
            exactness: RequiredExactness::Superset,
            candidate_advance: CandidateAdvance::Single,
            ..RequiredFact::UNFILTERED
        },
        ..search
    });
    if opts.push.is_some() {
        plans.push_find = RegexOperation::PushFind.erase_captures(OperationPlan {
            advance: AdvancePlan::PushAbsolute,
            ..plans.find
        });
        plans.push_replacement = RegexOperation::PushReplacement.erase_captures(OperationPlan {
            advance: AdvancePlan::PushAbsolute,
            ..plans.replacement
        });
        plans.push_split = RegexOperation::PushSplit.erase_captures(OperationPlan {
            advance: AdvancePlan::PushAbsolute,
            ..plans.split
        });
    }
    plans
}

/// The complete [`CodegenFacts`] for a matcher lowered through exactly one
/// forced backend (P7/T1).
///
/// Every surface agrees with the emitted code: `plans` names the forced
/// backend for every operation it answers, `backends` names it as chosen at
/// the cost its own candidate prices and with the bound that candidate
/// proves, and `operations` re-judges that one attempt through each
/// operation's own eligibility rule -- the same projection the unforced
/// routes use, so a forcing test can assert on the operation records rather
/// than only on `backends.chosen`.
pub(super) fn forced_codegen_facts(
    opts: &EmitContext,
    strategy: SearchStrategy,
    candidate: &PlanCandidate,
    count: OperationPlan,
) -> CodegenFacts {
    let plans = forced_operation_plans(opts, candidate, count);
    // Two different scores, for two different questions, and they were the
    // same value here by mistake. `CodegenFacts::score` is documented as the
    // pattern's own selected-candidate score -- a projection of
    // `candidates.chosen`, reported identically by every route so a caller
    // comparing a forced build against an unforced one is comparing the same
    // analysis. The *portfolio* answers a different question: what this
    // attempt would run at. That is the forced backend's own
    // `PlanCandidate::cost`, exactly as `primary_backend_portfolio` records
    // every non-chosen attempt's `candidate.cost` rather than the pattern's
    // selection score. Reporting the selection score as the chosen backend's
    // attempt made `backends.chosen`'s entry -- and, through
    // `projected_backends`, every operation's chosen entry -- describe a
    // candidate the forced lowering never priced.
    let score = opts.required_facts.selection;
    let mut backends = BackendPortfolio::unconditional(candidate.plan.backend, candidate.cost);
    backends.set_chosen_complexity(candidate.complexity);
    CodegenFacts {
        strategy,
        plans,
        memoized: false,
        fused_leading_run: false,
        emitted_funcs: 0,
        alternation_switches: 0,
        score,
        work: candidate.work_equation(),
        candidates: opts.required_facts.comparison,
        backends,
        operations: super::facts::operation_portfolios(plans, backends, score, None, None),
    }
}

pub(super) fn early_count_plan_with_required(
    opts: &EmitContext,
    spec: CountPlanSpec,
    required: RequiredFact,
) -> OperationPlan {
    // Count plans remain capture-erased regardless of the primary matcher's capture needs.
    RegexOperation::Count.erase_captures(spec.operation_with_required(
        RegexOperation::Count.requirements(opts.pattern_facts.requirements(opts.semantic_profile)),
        required,
    ))
}

pub(super) fn numeric_token_required_fact(plan: &NumericTokenAlternation) -> RequiredFact {
    RequiredFact {
        position: RequiredPosition::Beginning,
        content: RequiredContent::Class {
            ranges: plan.branches.len() as u32,
            run: 1,
        },
        exactness: RequiredExactness::Superset,
        // Price the actual stop bytes with the calibrated candidate model.
        estimated_density: {
            let mut mask = 0u128;
            for &(lo, hi) in &plan.candidate_ranges {
                if lo < 0x80 && lo <= hi {
                    let hi_ascii = hi.min(0x7F);
                    mask |= (u128::MAX << lo) & (u128::MAX >> (127 - hi_ascii));
                }
            }
            class_mask_rank(mask, false)
        },
        verification_cost: plan.branches.len() as u32,
        ..RequiredFact::UNFILTERED
    }
}

pub(super) fn captured_literal_set_required_fact(plan: &CapturedCompactLiteralSet) -> RequiredFact {
    let min_bytes = plan
        .branches
        .iter()
        .map(|branch| match &branch.branch {
            CompactLiteralBranch::Exact(literal)
            | CompactLiteralBranch::Boundary { literal, .. }
            | CompactLiteralBranch::ClassTail { literal, .. } => literal.len(),
        })
        .min()
        .unwrap_or(0) as u32;
    RequiredFact {
        position: RequiredPosition::Beginning,
        content: RequiredContent::LiteralSet {
            alternatives: plan.branches.len() as u32,
            min_bytes,
        },
        exactness: RequiredExactness::Superset,
        // Price the scanned branch literals with the calibrated literal model.
        estimated_density: best_literal_plan(
            &plan
                .branches
                .iter()
                .map(|branch| match &branch.branch {
                    CompactLiteralBranch::Exact(literal)
                    | CompactLiteralBranch::Boundary { literal, .. }
                    | CompactLiteralBranch::ClassTail { literal, .. } => literal.clone(),
                })
                .collect::<Vec<_>>(),
            false,
        )
        .density,
        verification_cost: plan.branches.len() as u32,
        ..RequiredFact::UNFILTERED
    }
}

/// Build the eager DFA tier's `PlanCandidate`: the `find` operation lowered
/// as a table walk that discovers spans as it reads, so its candidate source
/// *is* the automaton and no candidate is ever re-verified.
///
/// Capture-erased, like every other table-based tier here: the direct walk
/// publishes the whole match only, and a captured pattern reaches it through
/// the span-then-replay wrapper the unforced decision builds rather than
/// through this candidate.
pub(super) fn dfa_plan_candidate() -> PlanCandidate {
    let plan = OperationPlan {
        candidate: CandidateSource::Automaton,
        validator: ValidatorPlan::Exact,
        extent: MatchExtent::Candidate,
        advance: AdvancePlan::NonOverlappingForward,
        anchor: AnchorPlan::Unanchored,
        captures: CapturePlan::Erased,
        backend: PlanBackend::Dfa,
        lowering: PlanBackend::Dfa.lowering(),
        required: RequiredFact {
            content: RequiredContent::Automaton,
            ..RequiredFact::UNFILTERED
        },
        fallback: FallbackPlan::None,
        requirements: PlanRequirements::default(),
    };
    PlanCandidate::new(
        plan,
        ComplexityBound::LinearBytes,
        score_default(&RequiredFact::UNFILTERED),
    )
}

/// Build this NFA candidate's `PlanCandidate`: the `find` operation lowered
/// through the Pike-VM floor (P8), whose complexity bound names both the
/// shape (bounded active-thread walk) and the constant factor (the program's
/// own state count) that a table-based bound cannot express.
///
/// Capture-publishing exactly when the program is the tagged form
/// `RegexBuilder::analyze` compiles for a pattern with groups: that form is
/// what makes this floor total across the public API, since an *ambiguous*
/// regular expression has no one-pass machine to publish groups from.
pub(in crate::emit) fn nfa_plan_candidate(program: &PikeProgram) -> PlanCandidate {
    let plan = OperationPlan {
        candidate: CandidateSource::EveryPosition,
        validator: ValidatorPlan::Exact,
        extent: MatchExtent::Candidate,
        advance: AdvancePlan::NonOverlappingForward,
        anchor: AnchorPlan::Unanchored,
        captures: if program.group_count > 0 {
            CapturePlan::Inline
        } else {
            CapturePlan::Erased
        },
        backend: PlanBackend::Nfa,
        lowering: PlanBackend::Nfa.lowering(),
        required: RequiredFact::UNFILTERED,
        fallback: FallbackPlan::None,
        requirements: PlanRequirements::default(),
    };
    let states = u32::try_from(program.insts.len()).unwrap_or(u32::MAX);
    PlanCandidate::new(
        plan,
        ComplexityBound::LinearBytesTimesStates { states },
        score_default(&RequiredFact::UNFILTERED),
    )
}

pub(super) fn nfa_span_count_metadata(
    root: &Node,
    opts: &EmitContext,
    program: &PikeProgram,
    allow_ascii_count: bool,
) -> (BackendPortfolio, RegimeDispatch, WorkEquation) {
    let candidate = nfa_plan_candidate(program);
    let plan = nfa_default_count_plan(root, opts, program, allow_ascii_count);
    let complexity = if matches!(plan.backend, PlanBackend::CountKernel(_)) {
        ComplexityBound::LinearBytes
    } else if anchored_to_start(root) {
        candidate.complexity
    } else {
        bounded_match_bytes(root).map_or(ComplexityBound::PolynomialBytes { degree: 2 }, |max| {
            ComplexityBound::LinearWithRestart {
                max_validation_bytes: Some(max),
                max_candidates: None,
            }
        })
    };
    let mut backends = BackendPortfolio::unconditional(plan.backend, candidate.cost);
    backends.set_chosen_complexity(complexity);
    if let Some(forced) = opts
        .forced_for(RegexOperation::Count)
        .or(opts.forced_backend)
        && forced != plan.backend
    {
        backends.push(BackendAttempt {
            backend: forced,
            outcome: Err(BackendDecline::Other(
                "no count family for this pattern lowers through this backend",
            )),
            complexity: ComplexityBound::Unspecified,
        });
    }
    (
        backends,
        RegimeDispatch::single(plan.backend, complexity),
        PlanCandidate::new(plan, complexity, candidate.cost).work_equation(),
    )
}

pub(super) fn nfa_default_count_plan(
    root: &Node,
    opts: &EmitContext,
    program: &PikeProgram,
    allow_ascii_count: bool,
) -> OperationPlan {
    early_count_plan(
        opts,
        if allow_ascii_count && super::nfa::ascii_count_dfa(root, program, opts).is_some() {
            super::count::segmented_scalar::SegmentedScalarCount::analyze(root, opts)
                .map(|plan| plan.count_plan())
                .or_else(|| {
                    super::count::fixed_scalar::FixedScalarCount::analyze(root, opts)
                        .map(|plan| plan.count_plan())
                })
                .unwrap_or_else(CountPlanSpec::dfa)
        } else {
            CountPlanSpec::span()
        },
    )
}

/// Build this one-pass candidate's `PlanCandidate` (P9): the `find` operation
/// lowered through whichever of the direct or compact walks
/// `emit::onepass::emit_onepass` would choose for this program's size --
/// both are one backend with one cost, since `crate::dfa::onepass::compile`
/// already proved the same disjoint-transition property either lowering
/// exploits.
///
/// A one-pass program is anchored only when the pattern itself proves its
/// start (`anchored_to_start`); every other pattern still gets a candidate,
/// but one whose complexity bound declares the restart factor rather than
/// hiding it, exactly as P9 requires.
pub(super) fn onepass_plan_candidate(
    program: &OnePassProgram,
    root: &Node,
    opts: &EmitContext,
) -> PlanCandidate {
    let anchored = anchored_to_start(root);
    let candidate_start = onepass_uses_candidate_start(root, opts);
    let required = if candidate_start {
        opts.required_facts.selected.fact()
    } else {
        RequiredFact {
            position: if anchored {
                RequiredPosition::Beginning
            } else {
                RequiredPosition::Anywhere
            },
            content: RequiredContent::Automaton,
            exactness: RequiredExactness::Exact,
            candidate_advance: if anchored {
                CandidateAdvance::Single
            } else {
                CandidateAdvance::NextPosition
            },
            estimated_density: if anchored {
                0
            } else {
                RequiredFact::UNFILTERED.estimated_density
            },
            ..RequiredFact::UNFILTERED
        }
    };
    let candidate = if anchored {
        CandidateSource::Beginning
    } else if candidate_start {
        match required.direction {
            RequiredDirection::Reverse => CandidateSource::ReverseRequiredAtom,
            RequiredDirection::Forward => match required.position {
                RequiredPosition::Beginning => CandidateSource::Beginning,
                RequiredPosition::LineStart => CandidateSource::LineStarts,
                _ => match required.content {
                    RequiredContent::Literal { .. } => CandidateSource::Literal,
                    RequiredContent::LiteralSet { .. } | RequiredContent::ShiftAnd => {
                        CandidateSource::LiteralSet
                    }
                    RequiredContent::BranchCandidates { .. } => CandidateSource::BranchCandidates,
                    RequiredContent::Class { .. } | RequiredContent::ClassPair { .. } => {
                        CandidateSource::CharacterClass
                    }
                    RequiredContent::Automaton => CandidateSource::Automaton,
                    RequiredContent::Supplied => CandidateSource::SuppliedPosition,
                    RequiredContent::None => CandidateSource::EveryPosition,
                },
            },
        }
    } else {
        CandidateSource::EveryPosition
    };
    let plan = OperationPlan {
        candidate,
        validator: if candidate_start && required.direction == RequiredDirection::Reverse {
            ValidatorPlan::Bidirectional
        } else {
            ValidatorPlan::Exact
        },
        extent: if candidate_start {
            MatchExtent::Validator
        } else {
            MatchExtent::Candidate
        },
        advance: AdvancePlan::NonOverlappingForward,
        anchor: match required.position {
            RequiredPosition::Beginning => AnchorPlan::Beginning,
            RequiredPosition::LineStart => AnchorPlan::LineStart,
            RequiredPosition::End => AnchorPlan::End,
            RequiredPosition::EndZ => AnchorPlan::EndZ,
            RequiredPosition::Anywhere
            | RequiredPosition::FixedOffset(_)
            | RequiredPosition::VariableOffset
            | RequiredPosition::Suffix => AnchorPlan::Unanchored,
        },
        captures: if program.group_count > 0 {
            CapturePlan::Inline
        } else {
            CapturePlan::Erased
        },
        backend: PlanBackend::OnePass,
        lowering: PlanBackend::OnePass.lowering(),
        required,
        fallback: FallbackPlan::None,
        requirements: PlanRequirements::default(),
    };
    let complexity = if anchored {
        ComplexityBound::LinearBytes
    } else {
        // Unanchored, this program is retried from every position the driver
        // reaches, and each attempt reads forward until the program dies --
        // `candidates × validation distance`, with only the second factor
        // ever statically bounded. An `a*b` miss on an all-`a` haystack is
        // the witness: every start re-reads the whole run, which is `O(n^2)`,
        // not the per-byte linear claim a bare restart factor would suggest.
        ComplexityBound::LinearWithRestart {
            max_validation_bytes: bounded_match_bytes(root),
            max_candidates: None,
        }
    };
    PlanCandidate::new(
        plan,
        complexity,
        if candidate_start {
            opts.required_facts.selection
        } else {
            score_ctx(
                &required,
                &ScoreContext {
                    captures: program.group_count > 0,
                    reverse: false,
                    haystack_max: None,
                },
            )
        },
    )
}

#[derive(Clone, Copy)]
pub(in crate::emit) struct CoreOperationSelections {
    pub(in crate::emit) is_match: OperationSelection,
    pub(in crate::emit) find: OperationSelection,
    pub(in crate::emit) captures: OperationSelection,
}

pub(super) fn dfa_operation_candidate(
    operation: RegexOperation,
    anchored: bool,
    replay: bool,
) -> PlanCandidate {
    let required = RequiredFact {
        position: if anchored {
            RequiredPosition::Beginning
        } else {
            RequiredPosition::Anywhere
        },
        content: RequiredContent::Automaton,
        exactness: if replay {
            RequiredExactness::Superset
        } else {
            RequiredExactness::Exact
        },
        candidate_advance: if anchored {
            CandidateAdvance::Single
        } else {
            CandidateAdvance::NextPosition
        },
        estimated_density: if anchored {
            0
        } else {
            RequiredFact::UNFILTERED.estimated_density
        },
        ..RequiredFact::UNFILTERED
    };
    let backend = if replay {
        PlanBackend::Span
    } else {
        PlanBackend::Dfa
    };
    let plan = OperationPlan {
        candidate: CandidateSource::Automaton,
        validator: if replay {
            ValidatorPlan::SpanThenCaptures
        } else {
            ValidatorPlan::Exact
        },
        extent: if operation == RegexOperation::IsMatch {
            MatchExtent::FirstAccept
        } else {
            MatchExtent::Candidate
        },
        advance: AdvancePlan::SingleResult,
        anchor: if anchored {
            AnchorPlan::Beginning
        } else {
            AnchorPlan::Unanchored
        },
        captures: if replay {
            CapturePlan::RecoverFromSpan
        } else {
            CapturePlan::Erased
        },
        backend,
        lowering: backend.lowering(),
        required,
        fallback: if replay {
            FallbackPlan::CaptureReplay
        } else {
            FallbackPlan::None
        },
        requirements: PlanRequirements::default(),
    };
    PlanCandidate::new(
        operation.erase_captures(plan),
        ComplexityBound::LinearBytes,
        score_ctx(
            &required,
            &ScoreContext {
                captures: replay,
                reverse: false,
                haystack_max: None,
            },
        ),
    )
}

pub(super) fn operation_candidate(
    operation: RegexOperation,
    candidate: PlanCandidate,
) -> PlanCandidate {
    let plan = operation.erase_captures(OperationPlan {
        extent: if operation == RegexOperation::IsMatch {
            MatchExtent::FirstAccept
        } else {
            candidate.plan.extent
        },
        advance: if operation == RegexOperation::IsMatch {
            AdvancePlan::SingleResult
        } else {
            candidate.plan.advance
        },
        ..candidate.plan
    });
    PlanCandidate::new(plan, candidate.complexity, candidate.cost)
}

pub(super) fn select_core_onepass_operations(
    root: &Node,
    opts: &EmitContext,
    program: &OnePassProgram,
) -> Option<CoreOperationSelections> {
    if opts.capture_count == 0
        || opts.pattern_facts.reduced.max_bytes > 64
        || !onepass_supports_operation_portfolio(program)
    {
        return None;
    }
    let dfa_probe = opts.dfa.as_deref().or_else(|| opts.operation_dfa());
    let dfa = dfa_probe.filter(|dfa| !dfa.quit_non_ascii)?;
    let anchored = anchored_to_start(root);
    let onepass = onepass_plan_candidate(program, root, opts);
    let dfa_span = dfa_operation_candidate(RegexOperation::Find, anchored, false);
    let dfa_replay = dfa_operation_candidate(RegexOperation::Captures, anchored, true);

    let dfa_is_match = operation_candidate(RegexOperation::IsMatch, dfa_span);
    let onepass_is_match = operation_candidate(RegexOperation::IsMatch, onepass);
    let dfa_states =
        u32::try_from(dfa.forward.trans.len() / dfa.forward.class_count.max(1)).unwrap_or(u32::MAX);
    let onepass_states = u32::try_from(program.states.len()).unwrap_or(u32::MAX);
    let is_match_candidates = [
        OperationCandidateSpec {
            plan: dfa_is_match.plan,
            complexity: dfa_is_match.complexity,
            cost: dfa_is_match.cost,
            work: core_automaton_work(dfa_is_match, dfa_states, false),
            priority: 0,
        },
        OperationCandidateSpec {
            plan: onepass_is_match.plan,
            complexity: onepass_is_match.complexity,
            cost: onepass_is_match.cost,
            work: core_automaton_work(onepass_is_match, onepass_states, true),
            priority: 1,
        },
    ];

    let onepass_find = operation_candidate(RegexOperation::Find, onepass);
    let dfa_find = operation_candidate(RegexOperation::Find, dfa_span);
    let dfa_find_cost = PlanScore {
        total: dfa_find.cost.total.saturating_add(1),
        ..dfa_find.cost
    };
    let mut onepass_find_work = onepass_find.work_equation();
    onepass_find_work.calibration = WorkCalibration::MeasuredHeldOut;
    let mut dfa_find_work =
        PlanCandidate::new(dfa_find.plan, dfa_find.complexity, dfa_find_cost).work_equation();
    dfa_find_work.calibration = WorkCalibration::MeasuredHeldOut;
    calibrate_sparse_automaton_scan(&mut dfa_find_work);
    retain_probe_winner(&onepass_find_work, &mut dfa_find_work);
    let find_candidates = [
        OperationCandidateSpec {
            plan: onepass_find.plan,
            complexity: onepass_find.complexity,
            cost: onepass_find.cost,
            work: onepass_find_work,
            priority: 0,
        },
        OperationCandidateSpec {
            plan: dfa_find.plan,
            complexity: dfa_find.complexity,
            cost: dfa_find_cost,
            work: dfa_find_work,
            priority: 1,
        },
    ];

    let onepass_captures = operation_candidate(RegexOperation::Captures, onepass);
    let replay = operation_candidate(RegexOperation::Captures, dfa_replay);
    let replay_cost = PlanScore {
        total: replay.cost.total.saturating_add(1),
        ..replay.cost
    };
    let mut onepass_capture_work = onepass_captures.work_equation();
    onepass_capture_work.calibration = WorkCalibration::MeasuredHeldOut;
    let mut replay_work =
        PlanCandidate::new(replay.plan, replay.complexity, replay_cost).work_equation();
    replay_work.calibration = WorkCalibration::MeasuredHeldOut;
    calibrate_sparse_automaton_scan(&mut replay_work);
    retain_probe_winner(&onepass_capture_work, &mut replay_work);
    let capture_candidates = [
        OperationCandidateSpec {
            plan: onepass_captures.plan,
            complexity: onepass_captures.complexity,
            cost: onepass_captures.cost,
            work: onepass_capture_work,
            priority: 0,
        },
        OperationCandidateSpec {
            plan: replay.plan,
            complexity: replay.complexity,
            cost: replay_cost,
            work: replay_work,
            priority: 2,
        },
    ];

    let is_match_selection = select_operation_plan(
        RegexOperation::IsMatch,
        &is_match_candidates,
        opts.forced_for(RegexOperation::IsMatch),
    )?;
    Some(CoreOperationSelections {
        is_match: is_match_selection,
        find: select_operation_plan(
            RegexOperation::Find,
            &find_candidates,
            opts.forced_for(RegexOperation::Find),
        )?,
        captures: select_operation_plan(
            RegexOperation::Captures,
            &capture_candidates,
            opts.forced_for(RegexOperation::Captures),
        )?,
    })
}

pub(super) fn calibrate_sparse_automaton_scan(work: &mut WorkEquation) {
    work.expected_per_byte = 0;
    work.scan_work = 0;
    work.density_scale = 1;
    work.expected_candidates = 1;
    work.adversarial_candidates = 0;
    work.verifier_work = 1;
    work.restart_work = 0;
    work.automaton_width = 0;
    work.expected_matches = 0;
    work.adversarial_matches = 0;
    work.match_publication_cost = 0;
    work.capture_publication_cost = 0;
    work.operation_work = 0;
    work.early_termination_credit = 0;
    work.limit_credit = 0;
}

pub(super) fn retain_probe_winner(winner: &WorkEquation, alternative: &mut WorkEquation) {
    let probe = LONG_BAND_PROBE_LEN;
    let winner_cost = winner.expected_total(probe);
    let alternative_cost = alternative.expected_total(probe);
    if alternative_cost <= winner_cost {
        alternative.comparison_bias = alternative.comparison_bias.saturating_add(
            winner_cost
                .saturating_sub(alternative_cost)
                .saturating_add(1),
        );
    }
}

pub(super) fn core_automaton_work(
    candidate: PlanCandidate,
    states: u32,
    capture_writes: bool,
) -> WorkEquation {
    let mut work = candidate.work_equation();
    work.calibration = WorkCalibration::MeasuredHeldOut;
    work.comparison_bias = 0;
    // The anchored operation touches one candidate regardless of haystack
    // length. Forced eight-group measurements fit these state-size setup
    // curves; two- and four-group programs are the disjoint holdout.
    work.setup_cost = if capture_writes {
        core_work::ONEPASS_SETUP
            .saturating_add(states.saturating_pow(core_work::ONEPASS_STATE_SETUP_POWER))
    } else {
        core_work::DFA_SETUP.saturating_add(states.saturating_mul(core_work::DFA_STATE_SETUP))
    };
    work.expected_per_byte = 0;
    work.scan_work = 0;
    work.density_scale = LONG_BAND_PROBE_LEN as u32;
    work.expected_candidates = 1;
    work.adversarial_candidates = 1;
    work.verifier_work = 0;
    // Both are deterministic walks: the compiled state count contributes to
    // setup/footprint, while execution touches one active state per byte.
    work.automaton_width = 1;
    work.restart_factor = 1;
    work
}

/// Build this reverse candidate's `PlanCandidate` (P10): the `find` operation
/// lowered by walking `plan`'s mirrored automaton backward from the fixed end
/// position its anchor implies, rather than scanning forward from an unknown
/// one.
///
/// Capture-publishing exactly when the plan carries a forward confirmation,
/// which `RegexBuilder::analyze` attaches exactly when the pattern declares
/// groups: reversal finds the span, the confirmation establishes which
/// history produced it, and the pair is one candidate rather than a span
/// candidate plus an unpriced extra. Both halves are priced here -- the
/// confirmation's own traversal in the complexity bound's constant factor and
/// in the score's verification and capture terms -- because a candidate that
/// reported only its backward half would undercut every forward candidate it
/// is compared against by exactly the work it left out.
pub(super) fn reverse_plan_candidate(plan: &ReversePlan, scan_density: u32) -> PlanCandidate {
    let reverse_density = if scan_density >= super::plan::ELIGIBILITY_DENSITY_CEILING {
        super::plan::EXACT_STREAM_DENSITY
    } else {
        scan_density.saturating_add(1)
    };
    let anchor = reverse_anchor_plan(plan.anchor);
    let operation = OperationPlan {
        candidate: CandidateSource::ReverseRequiredAtom,
        validator: if plan.confirm.is_some() {
            // The backward walk proves the span and the forward machine reads
            // it again to publish groups -- the same two-step shape the DFA
            // tier's span-then-captures lowering names.
            ValidatorPlan::SpanThenCaptures
        } else {
            ValidatorPlan::Bidirectional
        },
        extent: MatchExtent::Candidate,
        advance: AdvancePlan::NonOverlappingForward,
        anchor,
        captures: if plan.confirm.is_some() {
            CapturePlan::Inline
        } else {
            CapturePlan::Erased
        },
        backend: PlanBackend::Reverse,
        lowering: PlanBackend::Reverse.lowering(),
        required: RequiredFact::UNFILTERED,
        fallback: FallbackPlan::None,
        requirements: PlanRequirements::default(),
    };
    // Two passes, and the bound has to price both. Every engine reads each
    // byte of the span a bounded number of times and none of them retries
    // from a second start position, so the *shape* is per-byte whichever
    // combination runs; what the pair determines is the constant factor. The
    // backward walk contributes one lookup per byte for a determinized table
    // and its state count for either undeterminized driver; the forward
    // confirmation contributes a second traversal of the same span -- one per
    // byte for a one-pass machine, its state count for the tagged Pike walk --
    // so the two factors *add*. Reporting only the backward factor (which is
    // what this did) described a candidate that publishes captures for free.
    let factor = plan
        .backward_factor()
        .saturating_add(plan.confirm_factor().unwrap_or(0));
    let complexity = match plan.driver() {
        // The cache amortizes the backward half to one lookup per byte; its
        // worst case is the composite factor, exactly as
        // `ComplexityBound::LazyLinearBytes` documents its worst case to be
        // the `LinearBytesTimesStates` one.
        Some(ReverseDriver::LazyDfa) => ComplexityBound::LazyLinearBytes { states: factor },
        _ if factor <= 1 => ComplexityBound::LinearBytes,
        _ => ComplexityBound::LinearBytesTimesStates { states: factor },
    };
    // The candidate stream is a single position the anchor fixes before a
    // byte is read, which is the most selective stream there is -- but the
    // work that position implies is not zero, and the score has to say so.
    // The confirmation is the verifier this candidate feeds, so its traversal
    // factor is the verification cost, and a confirmation that publishes
    // groups makes the candidate a superset rather than the whole answer,
    // which is what charges the capture term in `score_ctx`.
    let confirm_factor = plan.confirm_factor();
    let required = RequiredFact {
        position: reverse_required_position(plan.anchor),
        content: RequiredContent::Automaton,
        exactness: if confirm_factor.is_some() {
            RequiredExactness::Superset
        } else {
            RequiredExactness::Exact
        },
        direction: RequiredDirection::Reverse,
        candidate_advance: CandidateAdvance::NextPosition,
        // The anchor supplies one *start*, but the reverse machine may still
        // traverse the whole span to recover it. Price that traversal at the
        // density of the forward candidate it competes with: a rare literal
        // remains cheaper, while an unfiltered forward scan still loses the
        // anchor credit. Treating this as an exact one-position stream made
        // full-span reverse hits look free.
        estimated_density: reverse_density,
        verification_cost: factor,
        ..RequiredFact::UNFILTERED
    };
    let cost = score_ctx(
        &required,
        &ScoreContext {
            captures: confirm_factor.is_some(),
            reverse: true,
            haystack_max: None,
        },
    );
    PlanCandidate::new(
        OperationPlan {
            required,
            ..operation
        },
        complexity,
        cost,
    )
}

pub(super) fn reverse_competing_density(root: &Node, opts: &EmitContext) -> u32 {
    let mut density = opts.required_facts.selected.fact().estimated_density;
    if let Some(literal) = opts.required_facts.trailing_literal.as_ref() {
        density = density
            .min(rarest_byte_rank(literal.as_bytes()).saturating_div(literal.len().max(1) as u32));
    }
    if let Some((_, class)) = end_byte_class_probe(root, opts) {
        density = density.min(
            class_mask_rank(class.ascii_mask(), false)
                .min(super::plan::ELIGIBILITY_DENSITY_CEILING.saturating_sub(1)),
        );
    }
    density
}

pub(super) fn end_class_probe_candidate(root: &Node, opts: &EmitContext) -> Option<PlanCandidate> {
    let (anchor, class) = end_byte_class_probe(root, opts)?;
    let mask = class.ascii_mask();
    let admits = |byte| (mask >> byte) & 1 != 0;
    let required = RequiredFact {
        position: if matches!(anchor, AnchorKind::End) {
            RequiredPosition::End
        } else {
            RequiredPosition::EndZ
        },
        content: RequiredContent::Class {
            ranges: ascii_member_ranges(admits).len() as u32,
            run: 1,
        },
        folding: RequiredFolding::Exact,
        exactness: RequiredExactness::Superset,
        direction: RequiredDirection::Reverse,
        candidate_advance: CandidateAdvance::Single,
        estimated_density: class_mask_rank(mask, false)
            .min(super::plan::ELIGIBILITY_DENSITY_CEILING.saturating_sub(1)),
        verification_cost: 1,
        ..RequiredFact::UNFILTERED
    };
    let plan = OperationPlan {
        candidate: CandidateSource::CharacterClass,
        validator: ValidatorPlan::Ast,
        extent: MatchExtent::Validator,
        advance: AdvancePlan::SingleResult,
        anchor: reverse_anchor_plan(anchor),
        captures: if opts.capture_count == 0 {
            CapturePlan::Erased
        } else {
            CapturePlan::Semantic
        },
        backend: PlanBackend::Cps,
        lowering: PlanBackend::Cps.lowering(),
        required,
        fallback: FallbackPlan::None,
        requirements: opts.pattern_facts.requirements(opts.semantic_profile),
    };
    Some(PlanCandidate::new(
        plan,
        opts.cps_complexity(root),
        score_ctx(
            &required,
            &ScoreContext {
                captures: opts.capture_count > 0,
                reverse: false,
                haystack_max: None,
            },
        ),
    ))
}

pub(super) fn reverse_anchor_plan(anchor: AnchorKind) -> AnchorPlan {
    if matches!(anchor, AnchorKind::EndZ | AnchorKind::EndZAny(_)) {
        AnchorPlan::EndZ
    } else {
        AnchorPlan::End
    }
}

pub(super) fn reverse_required_position(anchor: AnchorKind) -> RequiredPosition {
    if matches!(anchor, AnchorKind::EndZ | AnchorKind::EndZAny(_)) {
        RequiredPosition::EndZ
    } else {
        RequiredPosition::End
    }
}

/// The capture-erased count candidate for a reverse plan.
///
/// Counting needs only whether the fixed end admits a span, so it pays for
/// the backward walk but not the primary matcher's capture confirmation.
pub(super) fn reverse_count_plan_candidate(plan: &ReversePlan, scan_density: u32) -> PlanCandidate {
    let reverse_density = if scan_density >= super::plan::ELIGIBILITY_DENSITY_CEILING {
        super::plan::EXACT_STREAM_DENSITY
    } else {
        scan_density.saturating_add(1)
    };
    let factor = plan.backward_factor();
    let complexity = match plan.driver() {
        Some(ReverseDriver::LazyDfa) => ComplexityBound::LazyLinearBytes { states: factor },
        _ if factor <= 1 => ComplexityBound::LinearBytes,
        _ => ComplexityBound::LinearBytesTimesStates { states: factor },
    };
    let required = RequiredFact {
        position: reverse_required_position(plan.anchor),
        content: RequiredContent::Automaton,
        exactness: RequiredExactness::Exact,
        direction: RequiredDirection::Reverse,
        candidate_advance: CandidateAdvance::Single,
        estimated_density: reverse_density,
        verification_cost: factor,
        ..RequiredFact::UNFILTERED
    };
    PlanCandidate::new(
        CountPlanSpec::end_reverse(
            CountKernel::ReverseAutomaton,
            reverse_anchor_plan(plan.anchor),
        )
        .operation_with_required(
            RegexOperation::Count.requirements(PlanRequirements::default()),
            required,
        ),
        complexity,
        score_ctx(
            &required,
            &ScoreContext {
                captures: false,
                reverse: true,
                haystack_max: None,
            },
        ),
    )
}

/// Build this bounded lazy DFA candidate's `PlanCandidate` (F2): the `find`
/// operation lowered by determinizing `program`'s forward and reverse
/// Thompson programs on demand, behind the per-search-call cache ceiling
/// `regexity::helpers::lazydfa` enforces.
///
/// Unanchored and capture-erased, like the Pike-VM floor this sits beside;
/// its complexity bound names both the amortized shape the cache exists to
/// deliver and the worst case it degrades to when a haystack visits more
/// distinct states than the cache can hold -- see
/// [`ComplexityBound::LazyLinearBytes`].
pub(super) fn lazydfa_plan_candidate(program: &LazyProgram) -> PlanCandidate {
    let plan = OperationPlan {
        candidate: CandidateSource::EveryPosition,
        validator: ValidatorPlan::Exact,
        extent: MatchExtent::Candidate,
        advance: AdvancePlan::NonOverlappingForward,
        anchor: AnchorPlan::Unanchored,
        captures: CapturePlan::Erased,
        backend: PlanBackend::LazyDfa,
        lowering: PlanBackend::LazyDfa.lowering(),
        required: RequiredFact::UNFILTERED,
        fallback: FallbackPlan::None,
        requirements: PlanRequirements::default(),
    };
    let states = u32::try_from(
        program
            .forward
            .program
            .insts
            .len()
            .max(program.reverse.program.insts.len()),
    )
    .unwrap_or(u32::MAX);
    PlanCandidate::new(
        plan,
        ComplexityBound::LazyLinearBytes { states },
        score_default(&RequiredFact::UNFILTERED),
    )
}

/// Build the primary matcher's backend portfolio: `chosen`, plus every other
/// backend this file can independently attempt (the eager table, the P8
/// Pike-VM floor, the P9 one-pass floor, the P10 reverse backend, and the F2
/// bounded lazy DFA) with its real decline reason when it was not the one
/// selected.
///
/// This is the *cross-backend* half of the record, priced from each
/// backend's own candidate. The other half is the primary family comparison
/// [`emit_primary_portfolio`] ran to reach `chosen` in the first place,
/// whose declines are merged onto this one by the route that lowers the
/// winner. Both together are what `CodegenFacts::backends` reports; see
/// `crate::emit::plan::candidate` and `crate::emit::plan::primary`.
pub(super) fn primary_backend_portfolio(
    opts: &EmitContext,
    root: &Node,
    chosen: PlanBackend,
    score: PlanScore,
) -> BackendPortfolio {
    /// What an alternative backend reports when nothing on this pattern's
    /// route ever asked it for a program.
    ///
    /// Reporting is not demand: each of these tiers costs a whole NFA
    /// construction (two, for the lazy one) and the route that reaches this
    /// function has *already chosen* something else, so compiling three
    /// programs to name their prices would charge every such pattern for
    /// matchers it never emits -- the eager cost `BackendPrograms` exists to
    /// remove. A backend a forced lowering, the bounded floor or the reverse
    /// branch did demand is priced from the program it built; the rest are
    /// named as unattempted, which is what they are.
    const NOT_ATTEMPTED: BackendDecline =
        BackendDecline::Other("not attempted: another backend was selected");
    let mut portfolio = BackendPortfolio::unconditional(chosen, score);
    if matches!(chosen, PlanBackend::Cps) {
        // Derive the CPS complexity bound from ambiguity analysis; see `cps_bound`.
        let bound = opts.cps_bound(root);
        let complexity = bound.complexity_for(root);
        portfolio.set_chosen_complexity(complexity);
    }
    if !matches!(chosen, PlanBackend::Dfa) {
        // Price the existing eager table, or preserve its language, construction, or cost decline;
        // see `EmitContext::dfa_decline`.
        let (outcome, complexity) = match opts.dfa.as_deref() {
            Some(dfa) if !dfa.quit_non_ascii => {
                let candidate = dfa_plan_candidate();
                (Ok(candidate.cost), candidate.complexity)
            }
            Some(_) => (
                Err(BackendDecline::Other("DFA requires a non-ASCII fallback")),
                ComplexityBound::Unspecified,
            ),
            None => (
                Err(opts.dfa_decline.unwrap_or(NOT_ATTEMPTED)),
                ComplexityBound::Unspecified,
            ),
        };
        portfolio.push(BackendAttempt {
            backend: PlanBackend::Dfa,
            outcome,
            complexity,
        });
    }
    if !matches!(chosen, PlanBackend::Nfa) {
        let (outcome, complexity) = match opts.programs.peek_nfa() {
            Some((Some(program), _)) => {
                let candidate = nfa_plan_candidate(program);
                (Ok(candidate.cost), candidate.complexity)
            }
            Some((None, Some(reason))) => (Err(*reason), ComplexityBound::Unspecified),
            Some((None, None)) | None => (Err(NOT_ATTEMPTED), ComplexityBound::Unspecified),
        };
        portfolio.push(BackendAttempt {
            backend: PlanBackend::Nfa,
            outcome,
            complexity,
        });
    }
    if !matches!(chosen, PlanBackend::OnePass) {
        let (outcome, complexity) = match opts.programs.peek_onepass() {
            Some((Some(program), _)) => {
                let candidate = onepass_plan_candidate(program, root, opts);
                (Ok(candidate.cost), candidate.complexity)
            }
            Some((None, Some(reason))) => (Err(*reason), ComplexityBound::Unspecified),
            Some((None, None)) | None => (Err(NOT_ATTEMPTED), ComplexityBound::Unspecified),
        };
        portfolio.push(BackendAttempt {
            backend: PlanBackend::OnePass,
            outcome,
            complexity,
        });
    }
    if !matches!(chosen, PlanBackend::Reverse) {
        let (outcome, complexity) = match opts.programs.peek_reverse() {
            Some((Some(plan), _)) => {
                let candidate = reverse_plan_candidate(plan, reverse_competing_density(root, opts));
                (Ok(candidate.cost), candidate.complexity)
            }
            Some((None, Some(reason))) => (Err(*reason), ComplexityBound::Unspecified),
            Some((None, None)) | None => (Err(NOT_ATTEMPTED), ComplexityBound::Unspecified),
        };
        portfolio.push(BackendAttempt {
            backend: PlanBackend::Reverse,
            outcome,
            complexity,
        });
    }
    if !matches!(chosen, PlanBackend::LazyDfa) {
        let (outcome, complexity) = match opts.programs.peek_lazydfa() {
            Some((Some(program), _)) => {
                let candidate = lazydfa_plan_candidate(program);
                (Ok(candidate.cost), candidate.complexity)
            }
            Some((None, Some(reason))) => (Err(*reason), ComplexityBound::Unspecified),
            Some((None, None)) | None => (Err(NOT_ATTEMPTED), ComplexityBound::Unspecified),
        };
        portfolio.push(BackendAttempt {
            backend: PlanBackend::LazyDfa,
            outcome,
            complexity,
        });
    }
    portfolio
}

pub(super) fn set_density_work(
    work: &mut WorkEquation,
    setup: u32,
    expected_candidates: u32,
    adversarial_candidates: u32,
    scale: u32,
) {
    // These constants follow the lowering's complexity shape, not a measured
    // fit with disjoint held-out validation. LoweringDerived prevents the
    // portfolio from treating them as certified crossover evidence.
    work.calibration = WorkCalibration::LoweringDerived;
    work.comparison_bias = 0;
    work.setup_cost = setup;
    work.expected_per_byte = 0;
    work.scan_work = 0;
    work.density_scale = scale;
    work.expected_candidates = expected_candidates;
    work.adversarial_candidates = adversarial_candidates;
    work.verifier_work = 1;
    work.restart_work = 0;
    work.automaton_width = 0;
    work.expected_matches = 0;
    work.adversarial_matches = 0;
    work.match_publication_cost = 0;
    work.capture_cost = 0;
    work.capture_publication_cost = 0;
    work.operation_work = 0;
    work.early_termination_credit = 0;
    work.limit_credit = 0;
}

/// The most primary families one pattern can be offered.
///
/// Counted from the offers in [`select_primary_family`], which is the only
/// place a family is added: the six specialized recognizers, the two literal
/// scanners, the two bit-parallel shapes, the eager table, the reverse walk
/// the Pike floor, and the general emitter beneath them all. Reserving it up front is what
/// keeps offering a family free of the growth reallocation an unsized
/// `Vec` pays on the way to holding them.
pub(super) const MAX_PRIMARY_FAMILIES: usize = 33;

/// Offer every primary family that applies to `root` and compare the complete
/// set, without lowering anything (P7).
///
/// This is the primary matcher's half of the offer/select/lower shape
/// `crate::emit::count` already gives the count operation. What it replaced
/// is a first-present `if`/`else let` chain whose branches each built their
/// own token body and returned it, so a family's *position* decided the
/// matcher, a losing family's refusal was reported nowhere, and no two
/// complete algorithms were ever compared.
///
/// Three properties are worth stating because they are what the acceptance
/// asks for. Every recognizer runs before anything is selected, so the
/// candidate set is complete rather than truncated at the first hit --
/// candidate *analysis* is therefore paid for every family and only the
/// selected family's *lowering* is, which is precisely the split P7 asks to
/// be budgeted separately. No family builds tokens until it has won: this
/// function returns a descriptor, and [`lower_primary_family`] is the only
/// thing that turns one into tokens. And every family that lost is reported
/// through [`CodegenFacts::backends`](crate::CodegenFacts) with a structured
/// reason rather than being invisible.
pub(super) fn select_primary_family(
    root: &Node,
    opts: &EmitContext,
    retain_general: bool,
) -> PrimarySelectionOutcome {
    fn alternation_contains_captures(node: &Node) -> bool {
        match node {
            Node::Alternate(branches) => branches.iter().any(|branch| {
                let mut captures = Vec::new();
                branch.capture_numbers(&mut captures);
                !captures.is_empty()
            }),
            Node::Concatenate(children) => children.iter().any(alternation_contains_captures),
            Node::Capture { child, .. }
            | Node::Loop { child, .. }
            | Node::Atomic(child)
            | Node::Lookaround { child, .. } => alternation_contains_captures(child),
            Node::BackreferenceConditional { yes, no, .. } => {
                alternation_contains_captures(yes) || alternation_contains_captures(no)
            }
            Node::ExpressionConditional { cond, yes, no } => {
                alternation_contains_captures(cond)
                    || alternation_contains_captures(yes)
                    || alternation_contains_captures(no)
            }
            _ => false,
        }
    }

    let mut portfolio = PrimaryPortfolio::new(opts);
    if super::prefilter::has_positional_class_span(root, opts) {
        portfolio.offer_backend(
            PrimaryBody::PositionalClassSpan,
            PlanBackend::Span,
            ComplexityBound::LinearBytes,
            opts,
        );
    }
    let end_class_probe = end_class_probe_candidate(root, opts);
    let ci_exact_literal = opts.bytes
        && opts.capture_count == 0
        && opts
            .required_facts
            .pure_literals
            .as_ref()
            .is_some_and(|set| {
                set.case_insensitive
                    && matches!(
                        set.sequence.original.as_slice(),
                        [literal]
                            if !literal.is_empty()
                                && literal.is_ascii()
                                && literal.len() <= 256
                    )
            });
    let cps_dominates_specialized_lowering = opts.heuristics
        && !matches!(opts.cps_bound(root), CpsWorkBound::Unbounded)
        && greedy_any_literal_line(root, opts.line_terminator).is_none()
        && !ci_exact_literal
        && (bounded_class_literal_suffix(root)
            || (opts.capture_count == 0 && unbounded_wildcards(root) >= 2));
    // Three offers below ask the same structural question -- whether the
    // pattern is the deterministic numeric sequence its own count family
    // answers -- of the same tree. Asked once, on the first offer that
    // reaches it, rather than re-walked per family.
    let deterministic_numeric_sequence = OnceCell::new();
    let no_deterministic_numeric_sequence = || {
        *deterministic_numeric_sequence
            .get_or_init(|| deterministic_numeric_sequence_count(root).is_none())
    };
    // The measured matrix favors compact CPS over bounded-class and repeated-wildcard
    // re-lowerings throughout these size bands. Do not retain a second whole matcher
    // or a runtime handoff when static structure already identifies the dominated route.
    if cps_dominates_specialized_lowering {
        portfolio.offer_candidate(
            PrimaryBody::StaticCps,
            PlanBackend::Cps,
            opts.cps_complexity(root),
            score_default(&RequiredFact::UNFILTERED),
            opts,
        );
    }
    if opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && let Some(plan) = captured_compact_literal_set(root)
    {
        portfolio.offer(PrimaryBody::CapturedLiteralSet(Box::new(plan)), root, opts);
    }
    if opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && opts.capture_count == 0
        && let Some(plan) = numeric_token_alternation(root)
    {
        portfolio.offer(
            PrimaryBody::NumericTokenAlternation(Box::new(plan)),
            root,
            opts,
        );
    }
    if opts.heuristics
        && !opts.right_to_left
        && opts.capture_count == 0
        && let Some((suffix, max)) = lazy_any_suffix(root)
    {
        portfolio.offer(
            PrimaryBody::LazyAnySuffix(Box::new(suffix), max),
            root,
            opts,
        );
    }
    if opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && opts.line_terminator == b'\n'
        && opts.capture_count == 0
        && let Some((width, separators)) = unicode_word_runs(root)
    {
        portfolio.offer(
            PrimaryBody::UnicodeWordRuns { width, separators },
            root,
            opts,
        );
    }
    if opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && opts.capture_count == 0
        && let Some((pairs, suffix)) = unicode_pair_run(root)
    {
        portfolio.offer(PrimaryBody::UnicodePairRun { pairs, suffix }, root, opts);
    }
    if opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && opts.capture_count == 1
        && let Some(plan) = end_prefixed_captured_class_run(root)
    {
        portfolio.offer_backend(
            PrimaryBody::EndPrefixedCapturedClassRun(Box::new(plan)),
            PlanBackend::Span,
            ComplexityBound::LinearBytes,
            opts,
        );
    }
    if opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && opts.capture_count == 1
        && let Some(plan) = end_captured_word_record(root)
    {
        portfolio.offer_backend(
            PrimaryBody::EndCapturedWordRecord(Box::new(plan)),
            PlanBackend::Span,
            ComplexityBound::LinearBytes,
            opts,
        );
    }
    if opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && opts.capture_count == 4
        && let Some(plan) = end_description_record(root)
    {
        portfolio.offer_backend(
            PrimaryBody::EndDescriptionRecord(Box::new(plan)),
            PlanBackend::Span,
            ComplexityBound::LinearBytes,
            opts,
        );
    }
    if opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && opts.capture_count == 1
        && let Some(plan) = optional_path(root)
    {
        portfolio.offer_backend(
            PrimaryBody::OptionalPath(Box::new(plan)),
            PlanBackend::Span,
            ComplexityBound::LinearBytes,
            opts,
        );
    }
    if opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && opts.capture_count == 1
        && let Some(plan) = anchored_prefix_word(root)
    {
        portfolio.offer_backend(
            PrimaryBody::AnchoredPrefixWord(Box::new(plan)),
            PlanBackend::Span,
            ComplexityBound::LinearBytes,
            opts,
        );
    }
    if opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && opts.capture_count == 0
        && let Some(plan) = anchored_segmented_word(root)
    {
        portfolio.offer_backend(
            PrimaryBody::AnchoredSegmentedWord(Box::new(plan)),
            PlanBackend::CountKernel(CountKernel::Anchored),
            ComplexityBound::LinearBytes,
            opts,
        );
    }
    if opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && opts.capture_count == 0
        && let Some(plan) = folded_prefix(root)
    {
        portfolio.offer_backend(
            PrimaryBody::FoldedPrefix(Box::new(plan)),
            PlanBackend::Span,
            ComplexityBound::LinearBytes,
            opts,
        );
    }
    if opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && opts.capture_count == 0
        && let Some(plan) = literal_run(root)
    {
        portfolio.offer_backend(
            PrimaryBody::LiteralRun(Box::new(plan)),
            PlanBackend::Span,
            ComplexityBound::LinearBytes,
            opts,
        );
    }
    if opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && opts.capture_count == 0
        && let Some(plan) = whitespace_delimiter(root)
    {
        portfolio.offer_backend(
            PrimaryBody::WhitespaceDelimiter(plan),
            PlanBackend::Span,
            ComplexityBound::LinearBytes,
            opts,
        );
    }
    if opts.heuristics
        && !opts.right_to_left
        && opts.capture_count == 0
        && let Some(plan) = greedy_any_literal_line(root, opts.line_terminator)
    {
        let cost = score_default(&RequiredFact {
            content: RequiredContent::Literal { bytes: 1 },
            estimated_density: 3,
            verification_cost: 1,
            ..RequiredFact::UNFILTERED
        });
        portfolio.offer_candidate(
            PrimaryBody::GreedyAnyLiteralLine(plan),
            PlanBackend::Span,
            ComplexityBound::LinearBytes,
            cost,
            opts,
        );
    }
    if opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && opts.capture_count == 0
        && let Some(plan) = greedy_any(root)
    {
        portfolio.offer_backend(
            PrimaryBody::GreedyAny(plan),
            PlanBackend::Span,
            ComplexityBound::LinearBytes,
            opts,
        );
    }
    if opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && opts.capture_count == 0
        && let Some(plan) = word_ending_literal(root)
    {
        portfolio.offer_backend(
            PrimaryBody::WordEndingLiteral(Box::new(plan)),
            PlanBackend::Span,
            ComplexityBound::LinearBytes,
            opts,
        );
    }
    if opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && opts.capture_count == 0
        && let Some(plan) = word_space_literal(root)
    {
        portfolio.offer_backend(
            PrimaryBody::WordSpaceLiteral(Box::new(plan)),
            PlanBackend::Span,
            ComplexityBound::LinearBytes,
            opts,
        );
    }
    if opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && opts.capture_count == 1
        && let Some(plan) = template_placeholder(root)
    {
        portfolio.offer_backend(
            PrimaryBody::TemplatePlaceholder(Box::new(plan)),
            PlanBackend::Span,
            ComplexityBound::LinearBytes,
            opts,
        );
    }
    if opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && opts.capture_count == 0
        && let Some(plan) = class_run_suffix(root)
    {
        portfolio.offer_backend(
            PrimaryBody::ClassRunSuffix(Box::new(plan)),
            PlanBackend::Span,
            ComplexityBound::LinearBytes,
            opts,
        );
    }
    if opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && opts.capture_count == 0
        && let Some(plan) = delimited_punctuation(root)
    {
        portfolio.offer_backend(
            PrimaryBody::DelimitedPunctuation(Box::new(plan)),
            PlanBackend::Span,
            ComplexityBound::LinearBytes,
            opts,
        );
    }
    if opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && opts.capture_count == 0
        && let Some(plan) = word_punctuation_runs(root)
    {
        portfolio.offer_backend(
            PrimaryBody::WordPunctuationRuns(Box::new(plan)),
            PlanBackend::CountKernel(CountKernel::ClassRun),
            ComplexityBound::LinearBytes,
            opts,
        );
    }
    if opts.heuristics
        && !opts.right_to_left
        && opts.capture_count == 0
        && let Some(plan) = boundary_class_run_count(root, false)
        && (!opts.bytes || plan.ascii_word_min.is_some())
    {
        portfolio.offer_backend(
            PrimaryBody::BoundaryClassRun(Box::new(plan)),
            PlanBackend::CountKernel(CountKernel::ClassRun),
            ComplexityBound::LinearBytes,
            opts,
        );
    }
    if opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && opts.capture_count == 0
        && let Some(plan) = class_run_count(root)
        && plan.trailing_boundary.is_none()
    {
        portfolio.offer_backend(
            PrimaryBody::ClassRun(Box::new(plan)),
            PlanBackend::CountKernel(CountKernel::ClassRun),
            ComplexityBound::LinearBytes,
            opts,
        );
    }
    if opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && opts.capture_count == 0
        && let Some(plan) = class_segments_count(root)
    {
        portfolio.offer_backend(
            PrimaryBody::ClassSegments(Box::new(plan)),
            PlanBackend::CountKernel(CountKernel::ClassRun),
            ComplexityBound::LinearBytes,
            opts,
        );
    }
    if opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && opts.capture_count == 0
        && let Some(plan) = anchored_class_segments_count(root)
    {
        portfolio.offer_backend(
            PrimaryBody::AnchoredClassSegments(Box::new(plan)),
            PlanBackend::CountKernel(CountKernel::Anchored),
            ComplexityBound::LinearBytes,
            opts,
        );
    }
    // Pure-literal alternations of two or more literals use direct literal search
    // instead of the CPS engine; single literals use substring scanners.
    if opts.heuristics
        && !opts.right_to_left
        && opts.capture_count == 0
        && let Some(literal_set) = opts.required_facts.pure_literals.as_ref()
        && !literal_set.case_insensitive
        && let literals = &literal_set.sequence.original
        && let [literal] = literals.as_slice()
        && !literal.is_empty()
        && literal_needle(opts.bytes, literal).len() <= 256
    {
        let needle = literal_needle(opts.bytes, literal);
        portfolio.offer(
            PrimaryBody::ExactLiteral(needle.len() == 6 && needle.is_ascii()),
            root,
            opts,
        );
    }
    if opts.heuristics && !opts.right_to_left && ci_exact_literal {
        portfolio.offer(PrimaryBody::CiExactLiteral, root, opts);
    }
    if opts.heuristics
        && !opts.right_to_left
        && opts.capture_count == 0
        && let Some(literal_set) = opts.required_facts.pure_literals.as_ref()
        && let literals = &literal_set.sequence.original
        && literals.len() >= 2
        && literals.iter().all(|literal| !literal.is_empty())
        && literals
            .iter()
            .all(|literal| literal_prefilter_ok(opts.bytes, literal))
        && super::plan::pure_literal_route_applies(literal_set)
    {
        portfolio.offer(
            PrimaryBody::LiteralSet(literal_set.case_insensitive),
            root,
            opts,
        );
    }
    if opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && opts.capture_count == 0
        && longest_mandatory_literal(root).is_none_or(|literal| literal.len() < 2)
        && no_deterministic_numeric_sequence()
        && let Some(shape) = shift_and::line_shape(root, opts.line_terminator)
        && !shape.wide
        && shape.width > 15
    {
        portfolio.offer(PrimaryBody::ShiftAnd(true), root, opts);
    }
    if opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && opts.capture_count == 0
        && opts
            .required_facts
            .leading_literal()
            .is_none_or(|literal| literal.len() < 2)
        && longest_mandatory_literal(root).is_none_or(|literal| literal.len() < 2)
        && no_deterministic_numeric_sequence()
        && let Some(shape) = shift_and::single_shape(root)
        && !shape.wide
        && shape.width > 15
    {
        portfolio.offer(PrimaryBody::ShiftAnd(false), root, opts);
    }
    // The eager table, offered with its own plan and its own proven bound
    // rather than with the pattern's forward candidate: a determinized walk
    // *is* the candidate stream, so nothing it reports comes from the
    // required fact the families above scan with. Its cost comparison is
    // `dfa_beats_the_alternative`, in the offer precondition, exactly where
    // it has always been.
    if opts.capture_count == 0
        && no_deterministic_numeric_sequence()
        && let Some(dfa) = &opts.dfa
        && !dfa.quit_non_ascii
        && !has_long_bounded_run_with_continuation(root)
        && (opts.dfa_floor_rescue
            || dfa_beats_the_alternative(root, opts.bytes, &opts.required_facts))
    {
        let candidate = dfa_plan_candidate();
        portfolio.offer_backend(
            PrimaryBody::EagerDfa,
            candidate.plan.backend,
            candidate.complexity,
            opts,
        );
    }
    // Compare reverse search with the authoritative forward candidate score, including
    // its forward confirmation cost. Selective literal or class scans retain their own
    // candidates; reversal can avoid rescanning wholly end-constrained patterns with
    // no useful forward candidate, such as `[a-z]*\z`.
    // A reverse plan proves structural eligibility. Start-anchored patterns are excluded
    // because forward search already attempts one position and reversal adds no scan saving.
    // Check eligibility before compiling the mirrored automaton or lazy programs.
    if opts.programs.reverse_eligible()
        && !anchored_to_start(root)
        && !has_boundary_assertion(root)
        && let Some(plan) = opts.reverse()
    {
        let candidate = reverse_plan_candidate(plan, reverse_competing_density(root, opts));
        // An attractive expected score must not admit superlinear worst-case work when a
        // bounded candidate is available. Every admitted reverse engine proves a per-byte bound.
        portfolio.offer_candidate(
            PrimaryBody::Reverse,
            candidate.plan.backend,
            candidate.complexity,
            candidate.cost,
            opts,
        );
    }
    // One-pass compilation proves determinism without a syntax whitelist. Restarting
    // programs also need bounded width so expected cost cannot hide quadratic retries.
    let onepass_candidate = if !(!opts.heuristics
        || opts.right_to_left
        || matches!(
            opts.required_facts.selected.fact().position,
            RequiredPosition::End | RequiredPosition::EndZ
        )
        || opts.capture_count > 0 && alternation_contains_captures(root))
        && !(!anchored_to_start(root)
            && opts.required_facts.leading_literal().is_none()
            && opts.required_facts.trailing_literal.is_some())
        && (opts.capture_count > 0
            || (opts.required_facts.pure_literals.is_none()
                && !bounded_class_sequence(root)
                && !opts.programs.reverse_eligible()))
        && let Some(program) = opts.onepass()
    {
        let candidate = onepass_plan_candidate(program, root, opts);
        candidate
            .complexity
            .per_byte_worst_case_is_proven()
            .then(|| {
                let nfa = if opts.capture_count == 0
                    && let Some(nfa) = opts.nfa()
                {
                    let nfa_candidate = nfa_plan_candidate(nfa);
                    Some(nfa_candidate)
                } else {
                    None
                };
                (candidate, nfa)
            })
    } else {
        None
    };
    let mut branch_decline = None;
    if opts.heuristics
        && !opts.right_to_left
        && matches!(root, Node::Alternate(branches) if branches.len() >= 16)
    {
        match AlternationCandidatePlan::analyze(opts.bytes, root) {
            Ok(plan) => {
                let candidate = plan.candidate(
                    opts.pattern_facts.requirements(opts.semantic_profile),
                    opts.capture_count > 0,
                    bounded_match_bytes(root),
                );
                portfolio.offer_candidate(
                    PrimaryBody::General(Some(Box::new(plan))),
                    candidate.plan.backend,
                    candidate.complexity,
                    candidate.cost,
                    opts,
                );
            }
            Err(reason) => branch_decline = Some(reason.backend_decline()),
        }
    }
    if let Some(candidate) = end_class_probe.as_ref() {
        portfolio.offer_candidate(
            PrimaryBody::General(None),
            candidate.plan.backend,
            candidate.complexity,
            candidate.cost,
            opts,
        );
    } else {
        portfolio.offer(PrimaryBody::General(None), root, opts);
    }
    if let Some((candidate, nfa_candidate)) = onepass_candidate {
        portfolio.offer_candidate(
            PrimaryBody::OnePass,
            candidate.plan.backend,
            candidate.complexity,
            candidate.cost,
            opts,
        );
        if let Some(nfa_candidate) = nfa_candidate {
            portfolio.offer_candidate(
                PrimaryBody::Nfa,
                nfa_candidate.plan.backend,
                nfa_candidate.complexity,
                nfa_candidate.cost,
                opts,
            );
        }
    }

    if retain_general
        && let Some(general) = portfolio.bodies[..portfolio.offered]
            .iter()
            .position(|body| matches!(body, Some(PrimaryBody::General(_))))
    {
        for (index, candidate) in portfolio.specs[..portfolio.offered].iter_mut().enumerate() {
            if index != general {
                candidate.work.comparison_bias = u64::MAX;
            }
        }
    } else {
        portfolio.retain_uncalibrated_winner();
    }
    let selection = select_primary_plan(portfolio.offers())
        .expect("the general lowering is offered unconditionally");
    let selected = portfolio.specs[selection.winner];
    let chosen = selected.backend;
    let body = portfolio.bodies[selection.winner]
        .take()
        .expect("selection names an offered family");
    let candidate = matches!(body, PrimaryBody::General(_))
        .then_some(end_class_probe)
        .flatten();
    let mut declines = selection.declines;
    if chosen != PlanBackend::BranchCandidates
        && let Some(reason) = branch_decline
    {
        declines.push_structural(
            PlanBackend::BranchCandidates,
            reason,
            ComplexityBound::Unspecified,
        );
    }
    PrimarySelectionOutcome {
        body,
        chosen,
        complexity: selected.complexity,
        work: selected.work,
        candidate,
        declines,
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit to preserve the specialized calling convention"
)]
/// Turn the winning family's descriptor into the matcher it describes, and
/// into the record of what it beat (P7).
///
/// Separated from [`select_primary_family`] so that the whole comparison runs
/// without a `CodegenFacts` in scope: this is the only function that builds
/// one for a specialized family, and its result is the caller's own return
/// value rather than something threaded back through an intermediate.
/// [`PrimaryBody::General`] never arrives here -- it is
/// [`emit_regex_selected`]'s own body.
pub(super) fn lower_primary_family(
    body: PrimaryBody,
    chosen: PlanBackend,
    complexity: ComplexityBound,
    mut work: WorkEquation,
    declines: PrimaryDeclines,
    root: &Node,
    opts: &EmitContext,
    tables: &DfaTableSource<'_>,
    selected_count: Option<&ReroutableCount>,
    assemble: bool,
) -> (TokenStream, CodegenFacts) {
    macro_rules! render {
        ($emit:expr) => {
            if assemble { $emit } else { TokenStream::new() }
        };
    }
    let (tokens, mut facts) = match body {
        PrimaryBody::General(_) => {
            unreachable!("the general lowering is its caller's own body")
        }
        PrimaryBody::StaticCps => {
            // Selecting CPS does not request the diagnostic, heuristics-disabled
            // backend. Keep the caller's search proofs and independent Count
            // lowering while still emitting no alternate automaton.
            let cps_opts = EmitContext {
                dfa: None,
                dfa_decline: Some(BackendDecline::NotCompetitive),
                programs: Rc::new(BackendPrograms::none()),
                forced_backend: opts.forced_backend,
                ..opts.without_forced_backend()
            };
            let (tokens, mut facts) = emit_regex_selected(
                root,
                &cps_opts,
                tables,
                &mut None,
                true,
                selected_count,
                if assemble {
                    SelectedEmitMode::Assemble
                } else {
                    SelectedEmitMode::FactsOnly
                },
            );
            declines.record_into(&mut facts.backends);
            (tokens, facts)
        }
        PrimaryBody::NumericTokenAlternation(plan) => (
            render!(emit_numeric_token_alternation(&plan, opts)),
            early_codegen_facts_with_required(
                opts,
                root,
                ReportedFind::RequiredCandidate(chosen),
                &declines,
                SearchStrategy::LiteralSet,
                CountPlanSpec::class(CountKernel::NumericToken),
                numeric_token_required_fact(&plan),
            ),
        ),
        PrimaryBody::CapturedLiteralSet(plan) => (
            render!(emit_captured_compact_literal_set(&plan, opts)),
            early_codegen_facts_with_required(
                opts,
                root,
                ReportedFind::RequiredCandidate(chosen),
                &declines,
                SearchStrategy::LiteralSet,
                CountPlanSpec::literal_validated(CountKernel::CapturedLiteralSet, true),
                captured_literal_set_required_fact(&plan),
            ),
        ),
        PrimaryBody::LazyAnySuffix(suffix, max) => (
            render!(emit_lazy_any_suffix(&suffix, max, opts)),
            early_codegen_facts(
                opts,
                root,
                chosen,
                &declines,
                SearchStrategy::LazyAnySuffix,
                // The public @ltr count iterates the outer run_from, not the
                // suffix companion's independently selected count kernel.
                CountPlanSpec::span(),
            ),
        ),
        PrimaryBody::UnicodeWordRuns { width, separators } => (
            render!(emit_unicode_word_runs(width, separators, opts)),
            early_codegen_facts(
                opts,
                root,
                chosen,
                &declines,
                SearchStrategy::UnicodeWordRuns,
                CountPlanSpec::class(CountKernel::UnicodeWordRuns),
            ),
        ),
        PrimaryBody::UnicodePairRun { pairs, suffix } => (
            render!(emit_unicode_pair_run(pairs, suffix, opts)),
            early_codegen_facts(
                opts,
                root,
                chosen,
                &declines,
                SearchStrategy::UnicodePairRun,
                CountPlanSpec::class(CountKernel::UnicodePairRuns),
            ),
        ),
        PrimaryBody::PositionalClassSpan => {
            let (_, _, literal) = super::prefilter::positional_class_literal(root)
                .expect("the selected positional family contains a disjoint literal marker");
            let operation_plan = OperationPlan {
                candidate: CandidateSource::Literal,
                validator: ValidatorPlan::Bidirectional,
                extent: MatchExtent::Candidate,
                captures: CapturePlan::Inline,
                fallback: FallbackPlan::None,
                backend: chosen,
                lowering: chosen.lowering(),
                required: RequiredFact {
                    position: RequiredPosition::VariableOffset,
                    content: RequiredContent::Literal {
                        bytes: literal.len() as u32,
                    },
                    exactness: RequiredExactness::Superset,
                    ..opts.required_facts.selected.fact()
                },
                ..reported_plans(opts, opts.required_facts.selected.fact()).find
            };
            let candidate = PlanCandidate::new(
                operation_plan,
                ComplexityBound::LinearBytes,
                opts.required_facts.selection,
            );
            (
                render!(emit_positional_class_span(root, opts)),
                early_codegen_facts_from_candidate(
                    opts,
                    root,
                    &declines,
                    SearchStrategy::ReverseInner { precheck: false },
                    &candidate,
                    CountPlanSpec::linear_class(CountKernel::ClassRun),
                ),
            )
        }
        PrimaryBody::ClassRun(plan) => {
            let mut operation_plan = reported_plans(opts, opts.required_facts.selected.fact()).find;
            operation_plan.backend = chosen;
            operation_plan.lowering = chosen.lowering();
            let candidate = PlanCandidate::new(
                operation_plan,
                ComplexityBound::LinearBytes,
                opts.required_facts.selection,
            );
            (
                render!(emit_class_run(&plan, opts)),
                early_codegen_facts_from_candidate(
                    opts,
                    root,
                    &declines,
                    SearchStrategy::ClassRun,
                    &candidate,
                    CountPlanSpec::linear_class(CountKernel::ClassRun),
                ),
            )
        }
        PrimaryBody::WordPunctuationRuns(plan) => {
            let mut operation_plan = reported_plans(opts, opts.required_facts.selected.fact()).find;
            operation_plan.backend = chosen;
            operation_plan.lowering = chosen.lowering();
            let candidate = PlanCandidate::new(
                operation_plan,
                ComplexityBound::LinearBytes,
                opts.required_facts.selection,
            );
            (
                render!(emit_word_punctuation_runs(&plan, opts)),
                early_codegen_facts_from_candidate(
                    opts,
                    root,
                    &declines,
                    SearchStrategy::ClassRun,
                    &candidate,
                    CountPlanSpec::linear_class(CountKernel::ClassRun),
                ),
            )
        }
        PrimaryBody::WordSpaceLiteral(plan) => {
            let mut operation_plan = reported_plans(opts, opts.required_facts.selected.fact()).find;
            operation_plan.backend = chosen;
            operation_plan.lowering = chosen.lowering();
            let candidate = PlanCandidate::new(
                operation_plan,
                ComplexityBound::LinearBytes,
                opts.required_facts.selection,
            );
            (
                render!(emit_word_space_literal(&plan, opts)),
                early_codegen_facts_from_candidate(
                    opts,
                    root,
                    &declines,
                    SearchStrategy::Literal,
                    &candidate,
                    CountPlanSpec::span(),
                ),
            )
        }
        PrimaryBody::TemplatePlaceholder(plan) => {
            let mut operation_plan = reported_plans(opts, opts.required_facts.selected.fact()).find;
            operation_plan.backend = chosen;
            operation_plan.lowering = chosen.lowering();
            let candidate = PlanCandidate::new(
                operation_plan,
                ComplexityBound::LinearBytes,
                opts.required_facts.selection,
            );
            (
                render!(emit_template_placeholder(&plan, opts)),
                early_codegen_facts_from_candidate(
                    opts,
                    root,
                    &declines,
                    SearchStrategy::Literal,
                    &candidate,
                    CountPlanSpec::span(),
                ),
            )
        }
        PrimaryBody::ClassRunSuffix(plan) => {
            let mut operation_plan = reported_plans(opts, opts.required_facts.selected.fact()).find;
            operation_plan.backend = chosen;
            operation_plan.lowering = chosen.lowering();
            let candidate = PlanCandidate::new(
                operation_plan,
                ComplexityBound::LinearBytes,
                opts.required_facts.selection,
            );
            (
                render!(emit_class_run_suffix(&plan, opts)),
                early_codegen_facts_from_candidate(
                    opts,
                    root,
                    &declines,
                    SearchStrategy::Literal,
                    &candidate,
                    CountPlanSpec::span(),
                ),
            )
        }
        PrimaryBody::DelimitedPunctuation(plan) => {
            let mut operation_plan = reported_plans(opts, opts.required_facts.selected.fact()).find;
            operation_plan.backend = chosen;
            operation_plan.lowering = chosen.lowering();
            let candidate = PlanCandidate::new(
                operation_plan,
                ComplexityBound::LinearBytes,
                opts.required_facts.selection,
            );
            (
                render!(emit_delimited_punctuation(&plan, opts)),
                early_codegen_facts_from_candidate(
                    opts,
                    root,
                    &declines,
                    SearchStrategy::ClassRun,
                    &candidate,
                    CountPlanSpec::span(),
                ),
            )
        }
        PrimaryBody::WordEndingLiteral(plan) => {
            let mut operation_plan = reported_plans(opts, opts.required_facts.selected.fact()).find;
            operation_plan.backend = chosen;
            operation_plan.lowering = chosen.lowering();
            let candidate = PlanCandidate::new(
                operation_plan,
                ComplexityBound::LinearBytes,
                opts.required_facts.selection,
            );
            (
                render!(emit_word_ending_literal(&plan, opts)),
                early_codegen_facts_from_candidate(
                    opts,
                    root,
                    &declines,
                    SearchStrategy::Literal,
                    &candidate,
                    CountPlanSpec::span(),
                ),
            )
        }
        PrimaryBody::GreedyAny(plan) => {
            let mut operation_plan = reported_plans(opts, opts.required_facts.selected.fact()).find;
            operation_plan.backend = chosen;
            operation_plan.lowering = chosen.lowering();
            let candidate = PlanCandidate::new(
                operation_plan,
                ComplexityBound::LinearBytes,
                opts.required_facts.selection,
            );
            (
                render!(emit_greedy_any(plan, opts)),
                early_codegen_facts_from_candidate(
                    opts,
                    root,
                    &declines,
                    SearchStrategy::ClassRun,
                    &candidate,
                    CountPlanSpec::span(),
                ),
            )
        }
        PrimaryBody::GreedyAnyLiteralLine(plan) => {
            let mut operation_plan = reported_plans(opts, opts.required_facts.selected.fact()).find;
            operation_plan.backend = chosen;
            operation_plan.lowering = chosen.lowering();
            let candidate = PlanCandidate::new(
                operation_plan,
                ComplexityBound::LinearBytes,
                opts.required_facts.selection,
            );
            (
                render!(emit_greedy_any_literal_line(plan, opts)),
                early_codegen_facts_from_candidate(
                    opts,
                    root,
                    &declines,
                    SearchStrategy::Literal,
                    &candidate,
                    CountPlanSpec::span(),
                ),
            )
        }
        PrimaryBody::WhitespaceDelimiter(plan) => {
            let mut operation_plan = reported_plans(opts, opts.required_facts.selected.fact()).find;
            operation_plan.backend = chosen;
            operation_plan.lowering = chosen.lowering();
            let candidate = PlanCandidate::new(
                operation_plan,
                ComplexityBound::LinearBytes,
                opts.required_facts.selection,
            );
            (
                render!(emit_whitespace_delimiter(plan, opts)),
                early_codegen_facts_from_candidate(
                    opts,
                    root,
                    &declines,
                    SearchStrategy::Literal,
                    &candidate,
                    CountPlanSpec::span(),
                ),
            )
        }
        PrimaryBody::FoldedPrefix(plan) => {
            let mut operation_plan = reported_plans(opts, opts.required_facts.selected.fact()).find;
            operation_plan.backend = chosen;
            operation_plan.lowering = chosen.lowering();
            let candidate = PlanCandidate::new(
                operation_plan,
                ComplexityBound::LinearBytes,
                opts.required_facts.selection,
            );
            // `emit_folded_prefix`'s generated `count` is
            // `FoldedPrefixSearcher::count` (`crates/regexity/src/helpers/
            // literal/substring.rs`): a non-overlapping forward scan using the
            // same Teddy/memchr-backed ASCII fast path and Unicode-fold
            // fallback this family matched with, not a generic byte-span
            // walk. Reporting it as `CountPlanSpec::span()` mislabeled a real
            // case-folded literal-set count as the fallback family, the same
            // placeholder bug already fixed for `PrimaryBody::LiteralRun`
            // below.
            (
                render!(emit_folded_prefix(&plan, opts)),
                early_codegen_facts_from_candidate(
                    opts,
                    root,
                    &declines,
                    SearchStrategy::LiteralSet,
                    &candidate,
                    CountPlanSpec::literal_validated(CountKernel::LiteralSet, true),
                ),
            )
        }
        PrimaryBody::LiteralRun(plan) => {
            let mut operation_plan = reported_plans(opts, opts.required_facts.selected.fact()).find;
            operation_plan.backend = chosen;
            operation_plan.lowering = chosen.lowering();
            let candidate = PlanCandidate::new(
                operation_plan,
                ComplexityBound::LinearBytes,
                opts.required_facts.selection,
            );
            // Generated `count` uses `LiteralRunSearcher::count`: a non-overlapping scan over
            // this family's prefixes, class, and suffix. Report its literal-set Count family
            // so operation-scoped forcing can compare the kernel it actually executes.
            let count_spec = if plan.class.is_some() || plan.suffix.is_some() {
                CountPlanSpec::literal_validated(CountKernel::CommonPrefixClassSuffix, true)
            } else {
                CountPlanSpec::literal_validated(CountKernel::LiteralSet, true)
            };
            (
                render!(emit_literal_run(&plan, opts)),
                early_codegen_facts_from_candidate(
                    opts,
                    root,
                    &declines,
                    SearchStrategy::LiteralSet,
                    &candidate,
                    count_spec,
                ),
            )
        }
        PrimaryBody::BoundaryClassRun(plan) => {
            let mut operation_plan = reported_plans(opts, opts.required_facts.selected.fact()).find;
            operation_plan.backend = chosen;
            operation_plan.lowering = chosen.lowering();
            let candidate = PlanCandidate::new(
                operation_plan,
                ComplexityBound::LinearBytes,
                opts.required_facts.selection,
            );
            (
                render!(emit_boundary_class_run(&plan, opts)),
                early_codegen_facts_from_candidate(
                    opts,
                    root,
                    &declines,
                    SearchStrategy::ClassRun,
                    &candidate,
                    CountPlanSpec::linear_class(CountKernel::ClassRun),
                ),
            )
        }
        PrimaryBody::EndPrefixedCapturedClassRun(plan) => {
            let mut operation_plan = reported_plans(opts, opts.required_facts.selected.fact()).find;
            operation_plan.backend = chosen;
            operation_plan.lowering = chosen.lowering();
            let candidate = PlanCandidate::new(
                operation_plan,
                ComplexityBound::LinearBytes,
                opts.required_facts.selection,
            );
            (
                render!(emit_end_prefixed_captured_class_run(&plan, opts)),
                early_codegen_facts_from_candidate(
                    opts,
                    root,
                    &declines,
                    SearchStrategy::Literal,
                    &candidate,
                    CountPlanSpec::span(),
                ),
            )
        }
        PrimaryBody::EndCapturedWordRecord(plan) => {
            let mut operation_plan = reported_plans(opts, opts.required_facts.selected.fact()).find;
            operation_plan.backend = chosen;
            operation_plan.lowering = chosen.lowering();
            let candidate = PlanCandidate::new(
                operation_plan,
                ComplexityBound::LinearBytes,
                opts.required_facts.selection,
            );
            (
                render!(emit_end_captured_word_record(&plan, opts)),
                early_codegen_facts_from_candidate(
                    opts,
                    root,
                    &declines,
                    SearchStrategy::Literal,
                    &candidate,
                    CountPlanSpec::span(),
                ),
            )
        }
        PrimaryBody::EndDescriptionRecord(plan) => {
            let mut operation_plan = reported_plans(opts, opts.required_facts.selected.fact()).find;
            operation_plan.backend = chosen;
            operation_plan.lowering = chosen.lowering();
            let candidate = PlanCandidate::new(
                operation_plan,
                ComplexityBound::LinearBytes,
                opts.required_facts.selection,
            );
            (
                render!(emit_end_description_record(&plan, opts)),
                early_codegen_facts_from_candidate(
                    opts,
                    root,
                    &declines,
                    SearchStrategy::Literal,
                    &candidate,
                    CountPlanSpec::span(),
                ),
            )
        }
        PrimaryBody::OptionalPath(plan) => {
            let mut operation_plan = reported_plans(opts, opts.required_facts.selected.fact()).find;
            operation_plan.backend = chosen;
            operation_plan.lowering = chosen.lowering();
            let candidate = PlanCandidate::new(
                operation_plan,
                ComplexityBound::LinearBytes,
                opts.required_facts.selection,
            );
            (
                render!(emit_optional_path(&plan, opts)),
                early_codegen_facts_from_candidate(
                    opts,
                    root,
                    &declines,
                    SearchStrategy::Literal,
                    &candidate,
                    CountPlanSpec::span(),
                ),
            )
        }
        PrimaryBody::AnchoredPrefixWord(plan) => {
            let mut operation_plan = reported_plans(opts, opts.required_facts.selected.fact()).find;
            operation_plan.backend = chosen;
            operation_plan.lowering = chosen.lowering();
            let candidate = PlanCandidate::new(
                operation_plan,
                ComplexityBound::LinearBytes,
                opts.required_facts.selection,
            );
            (
                render!(emit_anchored_prefix_word(&plan, opts)),
                early_codegen_facts_from_candidate(
                    opts,
                    root,
                    &declines,
                    SearchStrategy::AnchoredStart,
                    &candidate,
                    CountPlanSpec::span(),
                ),
            )
        }
        PrimaryBody::ClassSegments(plan) => {
            let mut operation_plan = reported_plans(opts, opts.required_facts.selected.fact()).find;
            operation_plan.backend = chosen;
            operation_plan.lowering = chosen.lowering();
            let candidate = PlanCandidate::new(
                operation_plan,
                ComplexityBound::LinearBytes,
                opts.required_facts.selection,
            );
            (
                render!(emit_class_segments(&plan, opts)),
                early_codegen_facts_from_candidate(
                    opts,
                    root,
                    &declines,
                    SearchStrategy::ClassRun,
                    &candidate,
                    CountPlanSpec::linear_class(CountKernel::ClassRun),
                ),
            )
        }
        PrimaryBody::AnchoredClassSegments(plan) => {
            let mut operation_plan = reported_plans(opts, opts.required_facts.selected.fact()).find;
            operation_plan.backend = chosen;
            operation_plan.lowering = chosen.lowering();
            let candidate = PlanCandidate::new(
                operation_plan,
                ComplexityBound::LinearBytes,
                opts.required_facts.selection,
            );
            (
                render!(emit_anchored_class_segments(&plan, opts)),
                early_codegen_facts_from_candidate(
                    opts,
                    root,
                    &declines,
                    SearchStrategy::ClassRun,
                    &candidate,
                    CountPlanSpec::anchored(CountKernel::Anchored),
                ),
            )
        }
        PrimaryBody::AnchoredSegmentedWord(plan) => {
            let mut operation_plan = reported_plans(opts, opts.required_facts.selected.fact()).find;
            operation_plan.backend = chosen;
            operation_plan.lowering = chosen.lowering();
            let candidate = PlanCandidate::new(
                operation_plan,
                ComplexityBound::LinearBytes,
                opts.required_facts.selection,
            );
            (
                render!(emit_anchored_segmented_word(&plan, opts)),
                early_codegen_facts_from_candidate(
                    opts,
                    root,
                    &declines,
                    SearchStrategy::ClassRun,
                    &candidate,
                    CountPlanSpec::linear_class(CountKernel::Anchored),
                ),
            )
        }
        PrimaryBody::ExactLiteral(_) => {
            let literal = opts
                .required_facts
                .pure_literals
                .as_ref()
                .and_then(|set| set.sequence.original.first())
                .expect("the exact-literal family is offered only for one pure literal");
            (
                render!(emit_exact_literal(literal, opts)),
                early_codegen_facts(
                    opts,
                    root,
                    chosen,
                    &declines,
                    SearchStrategy::Literal,
                    CountPlanSpec::literal(CountKernel::ExactLiteral, false),
                ),
            )
        }
        PrimaryBody::CiExactLiteral => {
            let literal = opts
                .required_facts
                .pure_literals
                .as_ref()
                .and_then(|set| set.sequence.original.first())
                .expect("the folded exact-literal family is offered only for one pure literal");
            let mut operation_plan = reported_plans(opts, opts.required_facts.selected.fact()).find;
            operation_plan.backend = chosen;
            operation_plan.lowering = chosen.lowering();
            let candidate = PlanCandidate::new(
                operation_plan,
                ComplexityBound::LinearBytes,
                opts.required_facts.selection,
            );
            (
                render!(emit_ci_exact_literal(literal, opts)),
                early_codegen_facts_from_candidate(
                    opts,
                    root,
                    &declines,
                    SearchStrategy::Literal,
                    &candidate,
                    CountPlanSpec::literal(CountKernel::ExactLiteral, false),
                ),
            )
        }
        PrimaryBody::LiteralSet(_) => {
            let literal_set = opts
                .required_facts
                .pure_literals
                .as_ref()
                .expect("the literal-set family is offered only for pure literals");
            let emission = emit_literal_set_planned(
                &literal_set.sequence.original,
                literal_set.case_insensitive,
                opts,
            );
            (
                emission.tokens,
                early_codegen_facts_with_count(
                    opts,
                    root,
                    ReportedFind::RequiredCandidate(chosen),
                    &declines,
                    SearchStrategy::LiteralSet,
                    emission.count,
                    Some((
                        emission.count_backends,
                        emission.count_dispatch,
                        emission.count_work,
                    )),
                ),
            )
        }
        PrimaryBody::ShiftAnd(line_anchored) => {
            let plan = if line_anchored {
                shift_and::plan_line(root, opts.line_terminator)
            } else {
                shift_and::plan_single(root)
            }
            .expect("the bit-parallel family is offered only for a packable shape");
            (
                render!(emit_shift_and(&plan, opts, line_anchored)),
                early_codegen_facts(
                    opts,
                    root,
                    chosen,
                    &declines,
                    SearchStrategy::ShiftAnd,
                    CountPlanSpec::literal(CountKernel::ShiftAnd, true),
                ),
            )
        }
        PrimaryBody::EagerDfa => {
            let dfa = opts
                .dfa
                .as_deref()
                .expect("the eager table is offered only where it was compiled");
            let suffix_guard = dfa_end_guard(root, opts);
            let required_byte = suffix_guard
                .is_empty()
                .then(|| {
                    opts.required_facts
                        .trailing_literal
                        .as_ref()
                        .and_then(|literal| {
                            literal_needle(opts.bytes, literal)
                                .into_iter()
                                .min_by_key(|&byte| byte_rank(byte))
                        })
                })
                .flatten();
            let kernel_count = selected_count.filter(|count| count.is_portable_kernel());
            // A pure class run counts with one vector compare per sixteen
            // bytes, which no per-byte table walk matches.
            let class_run_count =
                (kernel_count.is_none() && opts.heuristics && !opts.right_to_left && !opts.bytes)
                    .then(|| pure_byte_class_run_count(root, opts))
                    .flatten();
            let chain_count = (kernel_count.is_none() && class_run_count.is_none())
                .then(|| emit_dfa_literal_chain_count(root, opts))
                .flatten();
            let direct_count_plan = if chain_count.is_some() {
                CountPlanSpec::dfa()
            } else {
                CountPlanSpec::linear_literal_validated(CountKernel::Record, false)
            };
            let direct_count = chain_count.or_else(|| {
                (kernel_count.is_none()
                    && class_run_count.is_none()
                    && opts.heuristics
                    && !opts.right_to_left
                    && !opts.bytes)
                    .then(|| greedy_any_literal_count(root))
                    .flatten()
                    .map(|plan| emit_greedy_any_literal_count(plan, opts))
            });
            let mut facts = early_codegen_facts_from_candidate(
                opts,
                root,
                &declines,
                SearchStrategy::Dfa,
                &dfa_plan_candidate(),
                CountPlanSpec::dfa(),
            );
            if let Some(count) = kernel_count {
                facts.plans.count = count.plan;
                facts.operations = super::facts::operation_portfolios(
                    facts.plans,
                    facts.backends,
                    facts.score,
                    Some((count.backends, count.dispatch, count.work)),
                    None,
                );
            } else if direct_count.is_some() || class_run_count.is_some() {
                let plan = if class_run_count.is_some() {
                    CountPlanSpec::linear_class(CountKernel::ClassRun)
                } else {
                    direct_count_plan
                };
                facts.plans.count = early_count_plan(opts, plan);
                facts.operations = super::facts::operation_portfolios(
                    facts.plans,
                    facts.backends,
                    facts.score,
                    None,
                    None,
                );
            }
            let count = kernel_count.map_or_else(
                || {
                    class_run_count
                        .as_ref()
                        .map(DfaCount::CountOnly)
                        .or_else(|| direct_count.as_ref().map(DfaCount::WithIsMatch))
                },
                |count| {
                    Some(if defines_run_is_match(&count.tokens) {
                        DfaCount::WithIsMatch(&count.tokens)
                    } else {
                        DfaCount::CountOnly(&count.tokens)
                    })
                },
            );
            (
                render!(emit_dfa(
                    dfa,
                    root,
                    opts,
                    required_byte,
                    suffix_guard,
                    tables,
                    count,
                )),
                // Use the table candidate this family was scored with, not the forward scan candidate.
                facts,
            )
        }
        PrimaryBody::Reverse => {
            let plan = opts
                .reverse()
                .expect("the reverse walk is offered only where it was planned");
            let candidate = reverse_plan_candidate(plan, reverse_competing_density(root, opts));
            let count_plan = selected_count.map_or_else(
                || early_count_plan(opts, CountPlanSpec::reverse(CountKernel::Reverse)),
                |count| count.plan,
            );
            let count_metadata =
                selected_count.map(|count| (count.backends, count.dispatch, count.work));
            let mut facts = forced_codegen_facts(
                opts,
                SearchStrategy::ReverseAnchored,
                &candidate,
                count_plan,
            );
            // The compared portfolio, not the single unconditional entry
            // `forced_codegen_facts` builds: this backend was chosen over the
            // alternatives, so the record has to name them -- both the other
            // backends, priced from their own candidates, and the specialized
            // families this one outranked.
            let mut backends =
                primary_backend_portfolio(opts, root, PlanBackend::Reverse, candidate.cost);
            backends.set_chosen_complexity(candidate.complexity);
            declines.record_into(&mut backends);
            facts.backends = backends;
            if plan.positional_pike() {
                let cps_complexity = opts.cps_complexity(root);
                let dispatch = RegimeDispatch::measured_density_crossover(
                    PlanBackend::Cps,
                    cps_complexity,
                    PlanBackend::Reverse,
                    candidate.complexity,
                    ASSERTION_REVERSE_MIN_LEN,
                    opts.line_terminator,
                );
                facts.operations = super::facts::operation_portfolios(
                    facts.plans,
                    backends,
                    facts.score,
                    count_metadata,
                    Some(dispatch),
                );
                let forward_type = format!("{}Forward", opts.type_name);
                let forward_module = Ident::new(
                    &format!("__regexity_{}", forward_type.to_lowercase()),
                    Span::call_site(),
                );
                let forward_opts = opts.nested(forward_type, Some(PlanBackend::Cps));
                let forward_tokens = render!({
                    emit_forced_backend(PlanBackend::Cps, root, &forward_opts, tables).0
                });
                let reverse_type = format!("{}Reverse", opts.type_name);
                let reverse_module = Ident::new(
                    &format!("__regexity_{}", reverse_type.to_lowercase()),
                    Span::call_site(),
                );
                let reverse_opts = opts.nested(reverse_type, Some(PlanBackend::Reverse));
                let reverse_tokens = render!(emit_reverse(plan, &reverse_opts, root, None));
                (
                    render!(emit_banded_primary(
                        opts,
                        &forward_module,
                        forward_tokens,
                        &reverse_module,
                        reverse_tokens,
                        &dispatch,
                        selected_count.map(|count| &count.tokens),
                        None,
                        false,
                        BandedLongCount::None,
                        false,
                        false,
                    )),
                    facts,
                )
            } else {
                facts.operations = super::facts::operation_portfolios(
                    facts.plans,
                    backends,
                    facts.score,
                    count_metadata,
                    None,
                );
                (
                    render!(emit_reverse(
                        plan,
                        opts,
                        root,
                        selected_count.map(|count| &count.tokens)
                    )),
                    facts,
                )
            }
        }
        PrimaryBody::OnePass => {
            let selected_count =
                selected_count.filter(|count| !opts.specialized_count || !count.tokens.is_empty());
            let program = opts
                .onepass()
                .expect("the selected one-pass family retains its compiled program");
            let candidate = onepass_plan_candidate(program, root, opts);
            let anchored = anchored_to_start(root);
            let operations = select_core_onepass_operations(root, opts, program);
            let count_plan = selected_count.map_or_else(
                || early_count_plan(opts, CountPlanSpec::span()),
                |count| count.plan,
            );
            let mut facts = forced_codegen_facts(
                opts,
                if anchored {
                    SearchStrategy::AnchoredStart
                } else {
                    SearchStrategy::None
                },
                &candidate,
                count_plan,
            );
            let mut backends =
                primary_backend_portfolio(opts, root, PlanBackend::OnePass, candidate.cost);
            backends.set_chosen_complexity(candidate.complexity);
            declines.record_into(&mut backends);
            facts.backends = backends;
            facts.operations = super::facts::operation_portfolios(
                facts.plans,
                backends,
                facts.score,
                selected_count.map(|count| (count.backends, count.dispatch, count.work)),
                None,
            );
            if let Some(selections) = operations {
                facts.plans.is_match = selections.is_match.plan;
                facts.plans.find = selections.find.plan;
                facts.plans.captures = selections.captures.plan;
                facts
                    .operations
                    .set_independent(RegexOperation::IsMatch, selections.is_match);
                facts
                    .operations
                    .set_independent(RegexOperation::Find, selections.find);
                facts
                    .operations
                    .set_independent(RegexOperation::Captures, selections.captures);
                if opts.push.is_some() {
                    facts.plans.push_find =
                        RegexOperation::PushFind.erase_captures(OperationPlan {
                            advance: AdvancePlan::PushAbsolute,
                            ..selections.find.plan
                        });
                    facts.plans.push_replacement =
                        RegexOperation::PushReplacement.erase_captures(OperationPlan {
                            advance: AdvancePlan::PushAbsolute,
                            ..facts.plans.replacement
                        });
                    facts.plans.push_split =
                        RegexOperation::PushSplit.erase_captures(OperationPlan {
                            advance: AdvancePlan::PushAbsolute,
                            ..facts.plans.split
                        });
                    facts.operations.set_delegated_plan(
                        RegexOperation::PushFind,
                        RegexOperation::Find,
                        facts.plans.push_find,
                    );
                    facts.operations.set_delegated_plan(
                        RegexOperation::PushReplacement,
                        RegexOperation::Replacement,
                        facts.plans.push_replacement,
                    );
                    facts.operations.set_delegated_plan(
                        RegexOperation::PushSplit,
                        RegexOperation::Split,
                        facts.plans.push_split,
                    );
                }
            }
            let operation_dfa = operations
                .filter(|selections| {
                    [
                        selections.is_match.plan.backend,
                        selections.find.plan.backend,
                        selections.captures.plan.backend,
                    ]
                    .iter()
                    .any(|backend| matches!(backend, PlanBackend::Dfa | PlanBackend::Span))
                })
                .and_then(|selections| {
                    opts.dfa
                        .as_deref()
                        .or_else(|| opts.operation_dfa())
                        .map(|dfa| {
                            (
                                dfa,
                                tables,
                                selections.is_match.plan.backend == PlanBackend::Dfa,
                                selections.find.plan.backend == PlanBackend::Dfa,
                                selections.captures.plan.backend == PlanBackend::Span,
                            )
                        })
                });
            (
                render!(emit_onepass(
                    program,
                    root,
                    opts,
                    anchored,
                    operation_dfa,
                    selected_count.map(|count| {
                        if operation_dfa.is_some() {
                            count.shared_dfa_tokens.as_ref().unwrap_or(&count.tokens)
                        } else {
                            &count.tokens
                        }
                    }),
                )),
                facts,
            )
        }
        PrimaryBody::Nfa => {
            let program = opts
                .nfa()
                .expect("the selected Pike family retains its compiled program");
            let candidate = nfa_plan_candidate(program);
            let allow_ascii_count =
                selected_count.is_none_or(|count| count.nfa_count().allows_ascii_count());
            let count_plan = selected_count
                .filter(|count| count.span_guard.is_none())
                .map_or_else(
                    || nfa_default_count_plan(root, opts, program, allow_ascii_count),
                    |count| count.plan,
                );
            let mut facts =
                forced_codegen_facts(opts, SearchStrategy::None, &candidate, count_plan);
            let mut backends =
                primary_backend_portfolio(opts, root, PlanBackend::Nfa, candidate.cost);
            backends.set_chosen_complexity(candidate.complexity);
            declines.record_into(&mut backends);
            facts.backends = backends;
            facts.operations = super::facts::operation_portfolios(
                facts.plans,
                backends,
                facts.score,
                Some(
                    selected_count
                        .filter(|count| count.span_guard.is_none())
                        .map_or_else(
                            || nfa_span_count_metadata(root, opts, program, allow_ascii_count),
                            |count| (count.backends, count.dispatch, count.work),
                        ),
                ),
                None,
            );
            let count_guard = nfa_absent_alternative_count_guard(root, opts);
            let default_count = if count_guard.is_empty() {
                NfaCount::Default
            } else {
                NfaCount::Guarded(&count_guard, None)
            };
            (
                render!(emit_nfa(
                    root,
                    program,
                    opts,
                    best_mandatory_literal_alternation(root, false).as_deref(),
                    selected_count.map_or(default_count, ReroutableCount::nfa_count),
                    exclusive_end_prefix(root),
                    required_ascii_pair(root),
                )),
                facts,
            )
        }
    };
    let eligible = facts
        .backends
        .iter()
        .filter(|attempt| matches!(attempt.outcome, Ok(_) | Err(BackendDecline::NotCompetitive)))
        .count();
    if eligible == 1 {
        work.calibration = WorkCalibration::SoleEligible;
    }
    facts.work = work;
    facts.backends.set_chosen_complexity(complexity);
    facts.operations.set_primary_model(complexity, work);
    (tokens, facts)
}

/// Lower `root` through exactly the backend named by [`EmitContext::forced_backend`],
/// or explain why not.
///
/// This is the P7/T1 forcing boundary: every other route through this file
/// picks a backend by cost and structural eligibility together, and a test
/// that wants to know whether a *specific* backend answers a pattern
/// correctly has no way to make that route take it. Forcing bypasses cost
/// comparison entirely -- a structurally eligible backend is used regardless
/// of whether it would ordinarily win -- but never bypasses a structural
/// refusal: a backend that cannot accept the construct at all still declines,
/// and the matcher still compiles, through whatever the *unforced* decision
/// would have chosen. The decline is reported through
/// `CodegenFacts::backends` rather than as a compile error, so a forcing test
/// can assert on it directly instead of unwrapping a `Result`; see
/// [`BackendPortfolio::decline_reason`].
pub(super) fn emit_forced_backend(
    forced: PlanBackend,
    root: &Node,
    opts: &EmitContext,
    tables: &DfaTableSource<'_>,
) -> (TokenStream, CodegenFacts) {
    emit_forced_backend_with_count(forced, root, opts, tables, None)
}

pub(super) fn emit_forced_backend_with_count(
    forced: PlanBackend,
    root: &Node,
    opts: &EmitContext,
    tables: &DfaTableSource<'_>,
    selected_count: Option<&ReroutableCount>,
) -> (TokenStream, CodegenFacts) {
    match forced {
        PlanBackend::Cps => {
            if matches!(opts.cps_bound(root), CpsWorkBound::Unbounded)
                && !requires_runtime_budget(root)
            {
                return declined_fallback(
                    PlanBackend::Cps,
                    BackendDecline::UnboundedWorstCase,
                    root,
                    opts,
                    tables,
                );
            }
            // Explicit forcing keeps a proven polynomial CPS matcher even
            // when automatic selection would substitute the per-byte floor.
            let lean = EmitContext {
                heuristics: false,
                bounded_cps_start_admission: opts.heuristics,
                specialized_count: false,
                dfa: None,
                dfa_decline: Some(BackendDecline::HeuristicsDisabled),
                programs: Rc::new(BackendPrograms::none()),
                ..opts.without_forced_backend()
            };
            let (tokens, mut facts) =
                emit_regex_reporting_with_count(root, &lean, tables, selected_count);
            let mut backends = BackendPortfolio::unconditional(PlanBackend::Cps, facts.score);
            // Report the same derived CPS work bound as `primary_backend_portfolio`.
            backends.set_chosen_complexity(opts.cps_complexity(root));
            facts.backends = backends;
            if lazy_any_suffix(root).is_some() {
                set_density_work(&mut facts.work, 1_225, 8_200, 0, 1_024);
            } else if unicode_word_runs(root).is_some() {
                set_density_work(&mut facts.work, 1_590, 29_100, 0, 1_024);
            } else if unicode_pair_run(root).is_some() {
                set_density_work(&mut facts.work, 1_400, 24_000, 0, 1_024);
            } else if let Some(literals) = opts.required_facts.pure_literals.as_ref() {
                if literals.sequence.original.len() == 1 {
                    set_density_work(&mut facts.work, 1_280, 9_216, 0, 1_024);
                } else if literals.sequence.original.len() >= 2 {
                    set_density_work(&mut facts.work, 1_220, 7_680, 0, 1_024);
                }
            } else if shift_and::single_shape(root).is_some() {
                set_density_work(&mut facts.work, 1_720, 120, 0, 1_024);
            }
            (tokens, facts)
        }
        PlanBackend::Dfa => {
            if opts.capture_count > 0 {
                // The direct table walk publishes only the whole match; a
                // captured pattern needs the span-then-replay wrapper the
                // ordinary (unforced) decision builds around it, not this
                // module on its own. Declining, rather than emitting a module
                // whose `NCAPS`/`NGROUPS` disagree with the pattern's real
                // group count, keeps forcing honest about that.
                declined_fallback(
                    PlanBackend::Dfa,
                    BackendDecline::CapturesUnsupported,
                    root,
                    opts,
                    tables,
                )
            } else if let Some(dfa) = opts.dfa.as_deref()
                && !dfa.quit_non_ascii
            {
                let suffix_guard = dfa_end_guard(root, opts);
                let count = emit_dfa_literal_chain_count(root, opts);
                let tokens = emit_dfa(
                    dfa,
                    root,
                    opts,
                    None,
                    suffix_guard,
                    tables,
                    count.as_ref().map(DfaCount::WithIsMatch),
                );
                let candidate = dfa_plan_candidate();
                let count_spec = CountPlanSpec::dfa();
                let count = early_count_plan(opts, count_spec);
                let complexity = count_spec.complexity_bound(bounded_match_bytes(root));
                let count_score = PlanScore {
                    capture_cost: 0,
                    ..candidate.cost
                };
                let mut count_backends =
                    BackendPortfolio::unconditional(count.backend, count_score);
                count_backends.set_chosen_complexity(complexity);
                let mut facts = forced_codegen_facts(opts, SearchStrategy::Dfa, &candidate, count);
                facts.operations = super::facts::operation_portfolios(
                    facts.plans,
                    facts.backends,
                    facts.score,
                    Some((
                        count_backends,
                        RegimeDispatch::single(count.backend, complexity),
                        PlanCandidate::new(count, complexity, count_score).work_equation(),
                    )),
                    None,
                );
                (tokens, facts)
            } else if opts.dfa.as_deref().is_some_and(|dfa| dfa.quit_non_ascii) {
                // The standalone DFA module has no continuation-passing
                // matcher to resume when an ASCII table encounters Unicode.
                // The ordinary hybrid route does; forcing this direct route
                // must therefore decline rather than emit a table that can
                // reach `DfaSpanOutcome::Quit` without a fallback.
                declined_fallback(
                    PlanBackend::Dfa,
                    BackendDecline::Other("DFA requires a non-ASCII fallback"),
                    root,
                    opts,
                    tables,
                )
            } else {
                // Preserve the table's language, construction, or size refusal. `NotCompetitive`
                // means the table was eligible but another candidate was cheaper; see `dfa_decline`.
                declined_fallback(
                    PlanBackend::Dfa,
                    opts.dfa_decline.unwrap_or(BackendDecline::NotCompetitive),
                    root,
                    opts,
                    tables,
                )
            }
        }
        PlanBackend::Nfa => {
            if !opts.heuristics {
                declined_fallback(
                    PlanBackend::Nfa,
                    BackendDecline::HeuristicsDisabled,
                    root,
                    opts,
                    tables,
                )
            } else if let Some(program) = opts.nfa() {
                let count_guard = nfa_absent_alternative_count_guard(root, opts);
                let tokens = emit_nfa(
                    root,
                    program,
                    opts,
                    None,
                    NfaCount::Guarded(&count_guard, None),
                    exclusive_end_prefix(root),
                    required_ascii_pair(root),
                );
                let mut facts = forced_codegen_facts(
                    opts,
                    SearchStrategy::None,
                    &nfa_plan_candidate(program),
                    early_count_plan(opts, CountPlanSpec::span()),
                );
                facts.operations = super::facts::operation_portfolios(
                    facts.plans,
                    facts.backends,
                    facts.score,
                    Some(nfa_span_count_metadata(root, opts, program, true)),
                    None,
                );
                (tokens, facts)
            } else {
                let reason = opts
                    .programs
                    .nfa_decline()
                    .unwrap_or(BackendDecline::Other("not structurally eligible"));
                declined_fallback(PlanBackend::Nfa, reason, root, opts, tables)
            }
        }
        PlanBackend::OnePass => {
            if let Some(program) = opts.onepass() {
                let anchored = anchored_to_start(root);
                let tokens = emit_onepass(program, root, opts, anchored, None, None);
                let facts = forced_codegen_facts(
                    opts,
                    if anchored {
                        SearchStrategy::AnchoredStart
                    } else {
                        SearchStrategy::None
                    },
                    &onepass_plan_candidate(program, root, opts),
                    early_count_plan(opts, CountPlanSpec::span()),
                );
                (tokens, facts)
            } else {
                let reason = opts
                    .programs
                    .onepass_decline()
                    .unwrap_or(BackendDecline::Other("not structurally eligible"));
                declined_fallback(PlanBackend::OnePass, reason, root, opts, tables)
            }
        }
        PlanBackend::Reverse => {
            if let Some(plan) = opts.reverse() {
                let tokens = emit_reverse(plan, opts, root, None);
                let facts = forced_codegen_facts(
                    opts,
                    SearchStrategy::ReverseAnchored,
                    &reverse_plan_candidate(plan, reverse_competing_density(root, opts)),
                    early_count_plan(opts, CountPlanSpec::reverse(CountKernel::Reverse)),
                );
                (tokens, facts)
            } else {
                let reason = opts
                    .programs
                    .reverse_decline(opts.dfa.as_ref())
                    .unwrap_or(BackendDecline::Other("not structurally eligible"));
                declined_fallback(PlanBackend::Reverse, reason, root, opts, tables)
            }
        }
        PlanBackend::LazyDfa => {
            if opts.capture_count > 0 {
                // Capture-erased, like the DFA and Pike-VM tiers this shares
                // its eligibility rule with -- see `crate::dfa::lazy`'s module
                // docs for exactly what a tagged variant still needs.
                declined_fallback(
                    PlanBackend::LazyDfa,
                    BackendDecline::CapturesUnsupported,
                    root,
                    opts,
                    tables,
                )
            } else if let Some(program) = opts.lazydfa() {
                let tokens = emit_lazydfa(program, opts);
                let facts = forced_codegen_facts(
                    opts,
                    SearchStrategy::None,
                    &lazydfa_plan_candidate(program),
                    early_count_plan(opts, CountPlanSpec::span()),
                );
                (tokens, facts)
            } else {
                let reason = opts
                    .programs
                    .lazydfa_decline()
                    .unwrap_or(BackendDecline::Other("not structurally eligible"));
                declined_fallback(PlanBackend::LazyDfa, reason, root, opts, tables)
            }
        }
        // These primary families have no alternative token shape to construct:
        // forcing succeeds exactly when the ordinary structural selector chose
        // that family, and otherwise declines. Re-entering without forcing is
        // still necessary to discover that fact without recursing.
        PlanBackend::Literal | PlanBackend::ShiftAnd | PlanBackend::BranchCandidates => {
            let unforced = opts.without_forced_backend();
            let selected = emit_regex_reporting_with(root, &unforced, tables);
            if selected.1.backends.chosen == forced {
                selected
            } else {
                declined_fallback(
                    forced,
                    BackendDecline::OperationLoweringUnavailable,
                    root,
                    opts,
                    tables,
                )
            }
        }
        // A count family never reaches here -- `emit_regex_reporting_with`
        // routes it to the count operation's own portfolio instead. The
        // remaining backends have no independent forcing path.
        other => declined_fallback(
            other,
            BackendDecline::OperationLoweringUnavailable,
            root,
            opts,
            tables,
        ),
    }
}

/// The matcher the *unforced* decision would produce, with `requested`
/// recorded as declined for `reason` in the reported portfolio.
pub(super) fn declined_fallback(
    requested: PlanBackend,
    reason: BackendDecline,
    root: &Node,
    opts: &EmitContext,
    tables: &DfaTableSource<'_>,
) -> (TokenStream, CodegenFacts) {
    let (tokens, mut facts) =
        emit_regex_reporting_with(root, &opts.without_forced_backend(), tables);
    let mut backends = facts.backends;
    // Replacing rather than appending: the unforced portfolio this fallback
    // came back with already names `requested` -- as an eligible alternative
    // it did not take, or as a decline of its own -- and the forced refusal
    // is the more specific answer, since it is the reason the backend the
    // caller actually asked for was not the one that ran.
    backends.replace_or_push(BackendAttempt {
        backend: requested,
        outcome: Err(reason),
        complexity: ComplexityBound::Unspecified,
    });
    facts.backends = backends;
    // Rejudge each operation against the corrected backend record. Preserve independent
    // Count selection, any bounded primary size-band dispatch, and the anchored record;
    // these are also the exemptions retained by `bounded_floor`.
    let unforced = facts.operations;
    let unforced_find = unforced.find();
    let unforced_count = unforced.count();
    let primary_dispatch = unforced_find
        .dispatch
        .banded
        .then_some(unforced_find.dispatch);
    facts.operations = super::facts::operation_portfolios(
        facts.plans,
        backends,
        facts.score,
        Some((
            unforced_count.backends,
            unforced_count.dispatch,
            unforced_count.work,
        )),
        primary_dispatch,
    );
    facts.operations.set_anchored(&unforced.anchored());
    (tokens, facts)
}

pub(crate) fn emit_regex_reporting(root: &Node, opts: &EmitContext) -> (TokenStream, CodegenFacts) {
    emit_regex_reporting_with(root, opts, &DfaTableSource::Inline)
}

pub(crate) fn emit_regex_facts(root: &Node, opts: &EmitContext) -> CodegenFacts {
    emit_regex_reporting_demand(root, opts, &DfaTableSource::Inline, None, false).1
}

/// [`emit_regex_reporting`], with the matcher's DFA tables supplied from
/// somewhere other than its own module.
///
/// The wrapper above is the only shape any single-pattern caller needs, and the
/// table source reaches exactly the two sites that emit tables -- the whole-
/// matcher table walk and the hybrid span finder -- so nothing else in this file
/// has to know a batch exists.
///
/// Two stages: the selection in [`emit_regex_selected`], then
/// [`bounded_floor`], which is the one thing allowed to overrule it and does
/// so for exactly one reason -- an unbounded continuation-passing search where
/// a bounded generated program exists.
pub(crate) fn emit_regex_reporting_with(
    root: &Node,
    opts: &EmitContext,
    tables: &DfaTableSource<'_>,
) -> (TokenStream, CodegenFacts) {
    emit_regex_reporting_with_count(root, opts, tables, None)
}

pub(super) fn emit_regex_reporting_with_count(
    root: &Node,
    opts: &EmitContext,
    tables: &DfaTableSource<'_>,
    selected_count: Option<&ReroutableCount>,
) -> (TokenStream, CodegenFacts) {
    emit_regex_reporting_demand(root, opts, tables, selected_count, true)
}

pub(super) fn emit_nothing(opts: &EmitContext) -> TokenStream {
    let type_ident = Ident::new(&opts.type_name, Span::call_site());
    let module = Ident::new(
        &format!("__regexity_{}", opts.type_name.to_lowercase()),
        Span::call_site(),
    );
    let vis = &opts.visibility;
    let attrs = &opts.attributes;
    let rt = &opts.runtime_path;
    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(&opts.pattern));
    let name_index_fn = emit_name_index(&opts.capture_names);
    let regex_impl = emit_regex_impl(
        &type_ident,
        rt,
        &module,
        RegexImplShape::ForwardMemo,
        opts.bytes,
        !opts.capture_names.is_empty(),
    );
    let push_type = emit_push_type(&type_ident, vis, rt, opts.bytes, opts.push);
    let pattern_lit = &opts.pattern;
    let capture_names = capture_names_array(opts.capture_count, &opts.capture_names);
    let ncaps = Literal::u32_unsuffixed(opts.capture_count + 1);
    let static_ngroups = if let Some(n) = opts.pattern_facts.parsed.static_capture_count {
        let n = Literal::usize_unsuffixed(n as usize + 1);
        quote! { ::core::option::Option::Some(#n) }
    } else {
        quote! { ::core::option::Option::None }
    };
    quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = #ncaps as usize;
            pub const NGROUPS: usize = NCAPS;
            pub const MIN_LEN: usize = 0usize;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> = #static_ngroups;
            pub const PATTERN: &str = #pattern_lit;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] = #capture_names;

            #name_index_fn

            #[inline]
            pub fn run_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                assert!(from <= bytes.len(), "search start past the end of the haystack");
                ::core::option::Option::None
            }

            #[inline]
            pub fn count(_bytes: &[u8]) -> usize {
                0
            }
        }

        #regex_impl
        #push_type
    }
}

pub(super) fn emit_regex_reporting_demand(
    root: &Node,
    opts: &EmitContext,
    tables: &DfaTableSource<'_>,
    selected_count: Option<&ReroutableCount>,
    assemble: bool,
) -> (TokenStream, CodegenFacts) {
    if matches!(peel_capture(root), Node::Nothing)
        && opts.forced_backend.is_none()
        && opts.forced_operation.is_none()
        && !opts.right_to_left
        && opts.push.is_none()
    {
        let mut count_fn = None;
        let selected = emit_regex_selected(
            peel_capture(root),
            opts,
            tables,
            &mut count_fn,
            false,
            selected_count,
            SelectedEmitMode::FloorCandidate { assemble: false },
        );
        let (_, facts) = floor_or_dfa_rescue(
            peel_capture(root),
            opts,
            tables,
            selected,
            count_fn.as_ref(),
            selected_count,
            false,
        );
        return (
            if assemble {
                emit_nothing(opts)
            } else {
                TokenStream::new()
            },
            facts,
        );
    }
    if opts.forced_backend.is_none()
        && opts.forced_operation.is_none()
        && !has_match_start_reset(root)
        && let Some((class, _)) = class_run_alternative(root, opts)
    {
        let inner_opts = opts.nested(format!("{}ClassRunFallback", opts.type_name), None);
        let inner_module = format_ident!("__regexity_{}", inner_opts.type_name.to_lowercase());
        let mut count_fn = None;
        let selected = emit_regex_selected(
            root,
            &inner_opts,
            tables,
            &mut count_fn,
            false,
            None,
            SelectedEmitMode::FloorCandidate { assemble },
        );
        let (tokens, facts) = floor_or_dfa_rescue(
            root,
            &inner_opts,
            tables,
            selected,
            count_fn.as_ref(),
            None,
            assemble,
        );
        return (
            if assemble {
                emit_class_run_is_match(class, opts, tokens, &inner_module)
            } else {
                TokenStream::new()
            },
            facts,
        );
    }
    let mut count_fn = None;
    let selected = emit_regex_selected(
        root,
        opts,
        tables,
        &mut count_fn,
        false,
        selected_count,
        SelectedEmitMode::FloorCandidate { assemble },
    );
    floor_or_dfa_rescue(
        root,
        opts,
        tables,
        selected,
        count_fn.as_ref(),
        selected_count,
        assemble,
    )
}

/// [`bounded_floor`], preceded by one attempt to answer the pattern with the
/// eager table instead of the Pike program.
///
/// The table's cost gate (`dfa_beats_the_alternative`) compares it against the
/// continuation-passing search. When that search has no proven bound and the
/// floor would replace it with the Pike walk, the gate compared against the
/// wrong alternative: a table walk is linear and far cheaper per byte than the
/// Pike program. Only a cost refusal is reconsidered; a table the mode or the
/// language cannot express stays refused.
///
/// The retry replaces the floor only when its primary keeps the floor's
/// guarantee. The retry reports the table as its backend even where the
/// generated code is the refused search, so the table is checked here: a
/// table that quits on non-ASCII bytes answers those haystacks, and every
/// capture search, with the unanchored search, and a capture replay is one
/// anchored attempt per match, linear only when that attempt is and stays
/// inside its match. Count needs no groups and no fallback position, so the
/// floor still takes the retry's table-backed count when that count is
/// self-contained and not the refused search.
pub(super) fn floor_or_dfa_rescue(
    root: &Node,
    opts: &EmitContext,
    tables: &DfaTableSource<'_>,
    selected: (TokenStream, CodegenFacts),
    count_fn: Option<&ReroutableCount>,
    selected_count: Option<&ReroutableCount>,
    assemble: bool,
) -> (TokenStream, CodegenFacts) {
    let Some(floor_check) = bounded_floor_needed(root, opts, &selected.1) else {
        return selected;
    };
    if opts.dfa.is_some()
        || opts.dfa_decline != Some(BackendDecline::NotCompetitive)
        || !opts.heuristics
        || opts.forced_operation.is_some()
        || !matches!(tables, DfaTableSource::Inline)
    {
        return emit_bounded_floor(root, opts, &selected.1, count_fn, floor_check, assemble);
    }
    let Some(dfa) = opts.programs.eager_dfa() else {
        return emit_bounded_floor(root, opts, &selected.1, count_fn, floor_check, assemble);
    };
    // The floor can lower its own linear count kernel from the Pike program's
    // ASCII table. Determine its count facts without assembling the full floor
    // tokens so we never emit a floor that a DFA retry will discard, nor emit
    // the floor twice when adopting a rescued count.
    let (_, floor_facts) =
        emit_bounded_floor(root, opts, &selected.1, count_fn, floor_check, false);
    let floor_count = floor_facts.operations.count();
    let floor_kernel = matches!(floor_count.backends.chosen, PlanBackend::CountKernel(_))
        && chosen_complexity(&floor_count.backends) == ComplexityBound::LinearBytes;
    let quits_non_ascii = dfa.quit_non_ascii;
    let replay_is_linear = opts.capture_count == 0
        || (capture_verification_can_truncate(root)
            && opts.cps_bound(root).with_candidate_bound(root, true)
                == CpsWorkBound::Polynomial { degree: 1 });
    let can_return_retry = !quits_non_ascii && replay_is_linear;
    if !can_return_retry && floor_kernel {
        return emit_bounded_floor(root, opts, &selected.1, count_fn, floor_check, assemble);
    }
    let rescued = EmitContext {
        dfa: Some(dfa),
        dfa_decline: None,
        dfa_floor_rescue: true,
        ..opts.without_forced_backend()
    };
    // A specialized count the floor would have kept outranks the table's
    // generic count: it was selected against that count already.
    let kernel_count = count_fn
        .filter(|count| count.is_portable_kernel())
        .or(selected_count);
    let mut rescued_count = None;
    let retry = emit_regex_selected(
        root,
        &rescued,
        tables,
        &mut rescued_count,
        false,
        kernel_count,
        if !can_return_retry {
            SelectedEmitMode::CountOnly
        } else if assemble {
            SelectedEmitMode::Assemble
        } else {
            SelectedEmitMode::FactsOnly
        },
    );
    if can_return_retry {
        if floor_kernel && retry.1.operations.count().backends.chosen != floor_count.backends.chosen
        {
            return emit_bounded_floor(root, opts, &selected.1, count_fn, floor_check, assemble);
        }
        let keeps_floor_guarantee = |complexity: ComplexityBound| {
            complexity.per_byte_worst_case_is_proven()
                || matches!(complexity, ComplexityBound::LinearWithRestart { .. })
        };
        if keeps_floor_guarantee(chosen_complexity(&retry.1.backends))
            && bounded_floor_needed(root, &rescued, &retry.1).is_none()
        {
            return retry;
        }
    }
    let adopted_count = rescued_count.as_ref().filter(|count| {
        !floor_kernel
            && count.portable
            && count.span_guard.is_none()
            && count.backends.chosen != PlanBackend::Cps
            && chosen_complexity(&count.backends).worst_case_is_proven()
    });
    emit_bounded_floor(
        root,
        opts,
        &selected.1,
        adopted_count.or(count_fn),
        floor_check,
        assemble,
    )
}

/// Whether the item list `tokens` defines its own `run_is_match`, which a
/// carried count kernel does when its search answers existence too.
pub(super) fn defines_run_is_match(tokens: &TokenStream) -> bool {
    let mut previous_is_fn = false;
    tokens.clone().into_iter().any(|token| {
        let TokenTree::Ident(ident) = token else {
            previous_is_fn = false;
            return false;
        };
        let found = previous_is_fn && ident == "run_is_match";
        previous_is_fn = ident == "fn";
        found
    })
}

#[derive(Clone)]
pub(super) struct ReroutableCount {
    pub(super) tokens: TokenStream,
    /// The same body borrowing tables another operation already owns.
    pub(super) shared_dfa_tokens: Option<TokenStream>,
    pub(super) plan: OperationPlan,
    pub(super) backends: BackendPortfolio,
    pub(super) dispatch: RegimeDispatch,
    pub(super) work: WorkEquation,
    /// Whether the count body and any packaged support definitions are
    /// self-contained inside a replacement primary backend module.
    pub(super) portable: bool,
    /// A generic route-local span counter, not an independently lowered kernel.
    pub(super) span_guard: Option<TokenStream>,
    pub(super) span_guard_without_entry_literal: Option<TokenStream>,
    pub(super) span_entry_count: Option<TokenStream>,
}

pub(super) struct CountDfaSupport {
    pub(super) dedicated: TokenStream,
    pub(super) shared: TokenStream,
}

impl CountDfaSupport {
    pub(super) fn new(
        dfa: &CompiledDfa,
        root: &Node,
        opts: &EmitContext,
        tables: &DfaTableSource<'_>,
        length_gate: &TokenStream,
        end_suffix_guard: &TokenStream,
        anchored_prefix_guard: &TokenStream,
    ) -> Self {
        let rt = &opts.runtime_path;
        let span_search = emit_span_search(
            root,
            opts,
            quote!(count_f_find_end),
            quote!(count_r_tables()),
            quote!(COUNT_TERMINATOR),
        );
        let dedicated_tables = match tables {
            DfaTableSource::Inline => {
                let fwd = emit_table(
                    &dfa.forward,
                    "COUNT_F",
                    dfa.quit_non_ascii,
                    dfa.start_literals.as_ref(),
                    rt,
                    &quote! {},
                );
                let rev = emit_table(
                    &dfa.reverse,
                    "COUNT_R",
                    dfa.quit_non_ascii,
                    None,
                    rt,
                    &quote! {},
                );
                let terminator = Literal::u8_suffixed(dfa.terminator);
                quote! {
                    const COUNT_TERMINATOR: u8 = #terminator;
                    #fwd
                    #rev
                }
            }
            DfaTableSource::Shared { module, used } => {
                used.set(true);
                quote! {
                    use super::#module::{
                        TERMINATOR as COUNT_TERMINATOR,
                        f_tables as count_f_tables,
                        f_find_end as count_f_find_end,
                        f_find_end_ascii as count_f_find_end_ascii,
                        r_tables as count_r_tables,
                    };
                }
            }
        };
        let span = quote! {
            #[inline]
            fn count_run_span_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize)> {
                #length_gate
                #end_suffix_guard
                #anchored_prefix_guard
                match #span_search {
                    #rt::DfaSpanOutcome::Found(start, end) => {
                        ::core::option::Option::Some((start, end))
                    }
                    #rt::DfaSpanOutcome::NoMatch => ::core::option::Option::None,
                    #rt::DfaSpanOutcome::Quit => {
                        run_from(bytes, from).map(|(start, end, _)| (start, end))
                    }
                }
            }
        };
        Self {
            dedicated: quote! {
                #dedicated_tables
                #span
            },
            shared: quote! {
                use self::{
                    TERMINATOR as COUNT_TERMINATOR,
                    f_tables as count_f_tables,
                    f_find_end as count_f_find_end,
                    f_find_end_ascii as count_f_find_end_ascii,
                    r_tables as count_r_tables,
                };
                #span
            },
        }
    }
}

impl ReroutableCount {
    /// A self-contained count kernel with a proven bound, which any primary
    /// module can carry in place of its own generic count.
    fn is_portable_kernel(&self) -> bool {
        self.portable
            && self.span_guard.is_none()
            && self.span_entry_count.is_none()
            && !self.tokens.is_empty()
            && matches!(self.backends.chosen, PlanBackend::CountKernel(_))
            && chosen_complexity(&self.backends).worst_case_is_proven()
    }

    fn nfa_count(&self) -> NfaCount<'_> {
        if let Some(count) = &self.span_entry_count {
            return NfaCount::SpanSelected(count);
        }
        self.span_guard
            .as_ref()
            .map_or(NfaCount::Selected(&self.tokens), |guard| {
                NfaCount::Guarded(guard, self.span_guard_without_entry_literal.as_ref())
            })
    }
}

/// Re-lower `root` through the bounded Pike-VM floor when the ordinary
/// decision reached a continuation-passing search with no proven work bound
/// (P8/P14), or `None` to keep that decision.
///
/// This is the safety floor, and it is deliberately the *last* word rather
/// than a candidate inside the primary portfolio: that portfolio's whole job
/// is to find something better than the floor, so it has to be allowed to
/// finish before the floor asks whether it did -- and its own admissions (a
/// memo table, a bounded match width, or a haystack-size band) are not visible
/// from a candidate's declared bound alone. A content prefilter is
/// deliberately not an admission: unless it proves a constant candidate
/// ceiling it can still propose O(n) starts. What the portfolio reports as
/// `backends.chosen` is the
/// answer to exactly that question -- a table walk, a literal scanner, a
/// bit-parallel automaton, or the continuation-passing matcher, which is what
/// "nothing better applied" is spelled as.
///
/// For the ambiguity shape [`CpsWorkBound::Unbounded`] names -- a general loop
/// whose body can re-enter itself at one position -- that matcher has *no*
/// polynomial ceiling at all, so a haystack can drive it arbitrarily. That is
/// precisely the "failed optimization falls into an unbounded search" outcome
/// P8's acceptance forbids for a regular AST, and the Pike program's
/// `O(bytes × states)` walk is the bound that replaces it.
///
/// A bare [`CpsWorkBound::Polynomial`] fires the floor too, unless it is
/// [`CpsWorkBound`]'s own linear baseline (degree one -- see that type's
/// docs), a memo table already protects it (P14), or a bounded haystack-size
/// band admits it (P13, see [`banded_primary_dispatch`]). The primary
/// matcher's operations (`is_match`/`find`/`captures`, and every other
/// operation that shares their route) answer through exactly the same
/// [`ComplexityFloor::ProvenPerByte`](super::operation::ComplexityFloor::ProvenPerByte)
/// floor the count operation already refuses a bare polynomial degree under
/// -- [`ComplexityBound::PolynomialBytes`] never satisfies it, at *any*
/// degree, so this asks nothing gentler of the primary matcher than count has
/// always been held to; a genuinely linear candidate is never given that
/// tag at all (see [`CpsWorkBound::complexity`]), so degree one is admitted by
/// the shared floor rather than by a CPS-specific exception. `Anchored`
/// alone is exempt: its own operation plan and portfolio are restored from
/// the pre-reroute `facts` immediately after every reroute or band admission
/// below overwrites them (`forced_operation_plans`, reused for the forced
/// shape both produce, rebuilds *every* operation's plan from whichever
/// backend this floor forced, and `Anchored` is not that route -- see
/// `bounded_floor`'s and `banded_primary_dispatch`'s own
/// `lowered.plans.anchored`/`lowered.operations.anchored` restores), and it
/// may keep [`ComplexityFloor::ProvenPolynomial`] precisely because it
/// attempts one caller-supplied position rather than searching for one --
/// `RegexOperation::complexity_floor`'s own docs give the reasoning. Its plan
/// is reporting-only today (no public surface dispatches on
/// `plans.anchored.backend` yet), but the restore keeps that record honest
/// regardless: a caller comparing `facts.operations.anchored` before and
/// after this floor ran must see the same answer either way.
///
/// What still admits a polynomial degree above one is `facts.memoized`
/// (emission only ever sets that once the placement pass below has actually
/// placed a point proven sound for the ambiguity driving the degree; see
/// [`emit_regex_selected`]'s `wanted`/`useless` retry), or a
/// [`banded_primary_dispatch`] admission: a haystack-size band the pattern's
/// own [`CpsWorkBound::work_bound`] proves no worse, at that band's maximum
/// length, than the Pike floor's own worst case there. [`CpsWorkBound::Unbounded`]
/// is let through by neither: a general loop's body is exactly where the
/// memo pass refuses to place a point at all, and [`CpsWorkBound::work_bound`]
/// itself returns no ceiling for it at any length, so no band can admit it.
///
/// `backends.chosen` rather than `plans.find.backend`: this floor asks which
/// *algorithm* the emitted matcher runs, and a plan describes the contract an
/// operation answers under -- a capture-erasing operation reports an erased
/// plan over the very same tokens. The two agree about the eager table now
/// that it reports from its own candidate rather than from the forward one
/// the families around it are priced from, and the chosen backend is still
/// the direct answer to the question being asked.
///
/// The floor applies only to a pattern the Pike tier accepts, which is the
/// same thing as "regular": a backreference or lookaround compiles no program
/// here and keeps a CPS matcher only when its ambiguity analysis publishes a
/// polynomial bound; the emitted non-regular matcher additionally carries the
/// fixed runtime step/frame budget. Explicit forcing is excluded here:
/// [`emit_forced_backend`] refuses regular CPS without a polynomial proof, but
/// permits a proven polynomial matcher even without a per-byte bound.
/// Disabling optional search heuristics alone does not disable this floor.
///
/// It also applies only where a *forward, left-to-right* program can be
/// lowered, because that is the only program the tier builds. A right-to-left
/// or `push` matcher reports no program at all (see
/// `RegexBuilder::analyze`'s `nfa_decline`), which would leave exactly the
/// unbounded search this floor exists to prevent -- so those two
/// configurations are refused before emission instead, by
/// `RegexBuilder::refuse_unbounded_without_a_floor`, under the identical
/// conditions. Between the two, a
/// regular AST classified [`ComplexityBound::Backtracking`] either runs the
/// bounded floor or does not compile.
#[derive(Clone, Copy)]
struct BoundedFloorCheck<'a> {
    routed_bound: CpsWorkBound,
    complexity: ComplexityBound,
    program: &'a PikeProgram,
}

fn bounded_floor_needed<'a>(
    root: &Node,
    opts: &'a EmitContext,
    facts: &CodegenFacts,
) -> Option<BoundedFloorCheck<'a>> {
    if opts.forced_backend.is_some() {
        return None;
    }
    if !matches!(facts.backends.chosen, PlanBackend::Cps) {
        return None;
    }
    if chosen_complexity(&facts.backends).per_byte_worst_case_is_proven() {
        return None;
    }
    let bound = opts.cps_bound(root);
    let single_candidate = matches!(
        facts.plans.find.required.candidate_advance,
        CandidateAdvance::Single
    ) || (opts.required_facts.trailing_literal.is_some()
        && matches!(end_anchor_kind(root), Some(AnchorKind::End)));
    let unbounded_end_count = end_anchor_kind(root).is_some()
        && opts.required_facts.trailing_literal.is_none()
        && !final_atom_is_single_character(root)
        && !chosen_complexity(&facts.operations.count().backends).per_byte_worst_case_is_proven();
    let routed_bound = bound.with_candidate_bound(root, single_candidate && !unbounded_end_count);
    // A finite maximum match width bounds every polynomial CPS attempt by a
    // pattern-derived constant, so trying at most one attempt per haystack
    // position is linear in the untrusted input. Re-lowering these patterns
    // is both unnecessary and actively harmful for large counted repeats:
    // the CPS emitter keeps `{min,max}` compact, while the Pike program
    // represents the finite repetition in proportion to `max`. An
    // `Unbounded` classification is deliberately not exempt: finite
    // partition ambiguity can still create exponentially many paths.
    if matches!(bound, CpsWorkBound::Polynomial { .. }) && bounded_match_bytes(root).is_some() {
        return None;
    }
    let complexity = match bound {
        // A memo table must actually be placed and sound for this ambiguity degree before
        // it proves bounded work. See `emit_regex_selected`'s wanted/useless placement retry.
        CpsWorkBound::Polynomial { .. } if facts.memoized => {
            return None;
        }
        _ => routed_bound.complexity_for(root),
    };
    if RegexOperation::Find.complexity_floor().admits(complexity) {
        return None;
    }
    let program = opts.nfa()?;
    Some(BoundedFloorCheck {
        routed_bound,
        complexity,
        program,
    })
}

#[expect(
    dead_code,
    reason = "kept as the documented entry point for bounded-floor doc links"
)]
pub(super) fn bounded_floor(
    root: &Node,
    opts: &EmitContext,
    facts: &CodegenFacts,
    selected_count: Option<&ReroutableCount>,
) -> Option<(TokenStream, CodegenFacts)> {
    let check = bounded_floor_needed(root, opts, facts)?;
    Some(emit_bounded_floor(
        root,
        opts,
        facts,
        selected_count,
        check,
        true,
    ))
}

fn emit_bounded_floor(
    root: &Node,
    opts: &EmitContext,
    facts: &CodegenFacts,
    selected_count: Option<&ReroutableCount>,
    check: BoundedFloorCheck<'_>,
    assemble: bool,
) -> (TokenStream, CodegenFacts) {
    let BoundedFloorCheck {
        routed_bound,
        complexity,
        program,
    } = check;
    let nfa_candidate = nfa_plan_candidate(program);
    // Count selects independently of the primary route, but a few lowered
    // bodies call entry points emitted only beside that route. Keep every
    // self-contained body and reject only those, read off the tokens the
    // winner actually lowered to rather than declared per family:
    // `PlanBackend` cannot express it (safe and coupled anchored bodies
    // intentionally share one count-family tag) and neither can the family,
    // since several choose between a self-contained scan and a confirmation
    // that re-enters the route depending on the plan they were lowered from.
    let selected_count = selected_count.filter(|count| count.portable);
    let allow_ascii_count =
        selected_count.is_none_or(|count| count.nfa_count().allows_ascii_count());
    let count_plan = selected_count
        .filter(|count| count.span_guard.is_none())
        .map_or_else(
            || nfa_default_count_plan(root, opts, program, allow_ascii_count),
            |count| count.plan,
        );
    let rt = &opts.runtime_path;
    let utf8 = !opts.bytes;
    let guard_literals = best_mandatory_literal_alternation(root, false)
        .or_else(|| {
            longest_mandatory_literal(root)
                .filter(|literal| literal.len() >= 2 && (!opts.bytes || literal.is_ascii()))
                .map(|literal| vec![literal])
        })
        .or_else(|| {
            opts.required_facts
                .trailing_literal
                .as_ref()
                .filter(|literal| literal.len() >= 2 && (!opts.bytes || literal.is_ascii()))
                .cloned()
                .map(|literal| vec![literal])
        });
    let generic_count_guard = guard_literals
        .as_ref()
        .map(|literals| {
            emit_contextual_required_literal_guard(
                root,
                opts,
                literals,
                &quote! { 0 },
                &quote! { return 0; },
                true,
            )
        })
        .unwrap_or_default();
    // A byte in every gate literal is present once the gate passes.
    let gate_bytes = guard_literals
        .as_ref()
        .filter(|_| !generic_count_guard.is_empty())
        .and_then(|literals| {
            let (first, rest) = literals.split_first()?;
            Some(
                first
                    .bytes()
                    .filter(|byte| rest.iter().all(|literal| literal.as_bytes().contains(byte)))
                    .collect::<Vec<_>>(),
            )
        })
        .unwrap_or_default();
    let span_entry_count = selected_count.and_then(|count| count.span_entry_count.as_ref());
    let capture_free_count = opts.capture_count > 0
        && (span_entry_count.is_some()
            || selected_count.is_none_or(|count| count.span_guard.is_some()));
    let absent_alternative_guard =
        nfa_absent_alternative_count_guard_after(root, opts, &gate_bytes);
    let absent_alternative_guard_without_literals =
        nfa_absent_alternative_count_guard_without_literals(root, opts, &gate_bytes);
    let guard_is_entry_literals = guard_literals.as_ref().is_some_and(|guard| {
        leading_literal_set(root).is_some_and(|(lead, ci)| {
            !ci && lead.len() == guard.len() && lead.iter().all(|lit| guard.contains(lit))
        })
    });
    let fallback_guard_without_entry = if guard_is_entry_literals {
        absent_alternative_guard_without_literals
    } else {
        quote! {
            #absent_alternative_guard_without_literals
            #generic_count_guard
        }
    };
    let generic_count_guard = selected_count
        .and_then(|count| count.span_guard.as_ref())
        .cloned()
        .unwrap_or_else(|| {
            quote! {
                #absent_alternative_guard
                #generic_count_guard
            }
        });
    let generic_span_count = if capture_free_count {
        quote! { count_span_from(bytes) }
    } else {
        quote! {
            #rt::count_spans(bytes, #utf8, MIN_LEN, |bytes, from| {
                run_from(bytes, from).map(|(start, end, _)| (start, end))
            })
        }
    };
    let generic_count = quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #generic_count_guard
            #generic_span_count
        }
    };
    let emitted_count = if let Some(count) = span_entry_count {
        Some(count)
    } else if capture_free_count {
        Some(&generic_count)
    } else {
        selected_count
            .map(|count| &count.tokens)
            .or(Some(&generic_count))
    };
    let count_metadata =
        if let Some(count) = selected_count.filter(|count| count.span_guard.is_none()) {
            if count.plan.backend == PlanBackend::CountKernel(CountKernel::EndAnchored) {
                let mut backends = count.backends;
                backends.set_chosen_complexity(nfa_candidate.complexity);
                (
                    backends,
                    RegimeDispatch::single(count.plan.backend, nfa_candidate.complexity),
                    PlanCandidate::new(count.plan, nfa_candidate.complexity, nfa_candidate.cost)
                        .work_equation(),
                )
            } else {
                (count.backends, count.dispatch, count.work)
            }
        } else {
            nfa_span_count_metadata(root, opts, program, allow_ascii_count)
        };
    // A polynomial CPS route may survive within a size band only if its maximum work
    // is bounded by the Pike floor there. `CpsWorkBound::Unbounded` has no such ceiling
    // and must fall through to the complete reroute.
    if let CpsWorkBound::Polynomial { degree } = routed_bound
        && let Some(banded) = banded_primary_dispatch(
            root,
            opts,
            facts,
            degree,
            program,
            &nfa_candidate,
            count_plan,
            emitted_count,
            selected_count
                .and_then(|count| count.span_guard_without_entry_literal.as_ref())
                .or_else(|| {
                    selected_count
                        .is_none()
                        .then_some(&fallback_guard_without_entry)
                }),
            count_metadata,
            capture_free_count,
            selected_count.is_none() && generic_count_guard.is_empty(),
            selected_count.is_none_or(|count| count.span_guard.is_some()),
            assemble,
        )
    {
        return banded;
    }
    let mut lowered = forced_codegen_facts(opts, SearchStrategy::None, &nfa_candidate, count_plan);
    // Rerouting is still a selection: retain every backend's own price and the displaced
    // search's structured decline, not just an unconditional forced entry.
    let mut backends = primary_backend_portfolio(opts, root, PlanBackend::Nfa, nfa_candidate.cost);
    backends.set_chosen_complexity(nfa_candidate.complexity);
    backends.replace_or_push(BackendAttempt {
        backend: PlanBackend::Cps,
        outcome: Err(BackendDecline::UnboundedWorstCase),
        complexity,
    });
    lowered.backends = backends;
    // `Anchored` attempts one caller-supplied position and is not the primary route.
    // `forced_operation_plans` rebuilds every record from the forced NFA candidate,
    // so restore both anchored records from the original selection.
    lowered.plans.anchored = facts.plans.anchored;
    // Count selects independently. Preserve its complete judged portfolio rather than
    // projecting the primary backend's attempts into it.
    lowered.operations = super::facts::operation_portfolios(
        lowered.plans,
        backends,
        lowered.score,
        Some(count_metadata),
        None,
    );
    lowered
        .operations
        .set_anchored(&facts.operations.anchored());
    if !assemble {
        return (TokenStream::new(), lowered);
    }
    let required_literals = (opts.capture_count > 0 || (opts.heuristics && anchored_to_line(root)))
        .then(|| best_mandatory_literal_alternation(root, false))
        .flatten();
    (
        emit_nfa(
            root,
            program,
            opts,
            required_literals.as_deref(),
            selected_count.map_or(
                NfaCount::Guarded(&generic_count_guard, None),
                ReroutableCount::nfa_count,
            ),
            exclusive_end_prefix(root),
            required_ascii_pair(root),
        ),
        lowered,
    )
}

#[expect(
    clippy::large_types_passed_by_value,
    reason = "the owned fixed-size plan is transferred into the selected lowering without heap allocation"
)]
/// Attempt to admit a bounded-polynomial continuation-passing candidate into
/// a haystack-size band alongside [`bounded_floor`]'s Pike-VM alternative,
/// rather than flooring every haystack length to the Pike program (P13/P14).
///
/// Mirrors [`select_count_plan`]'s use of [`plan_regimes`]: the CPS route is
/// offered as a [`BandCandidate`] carrying its own [`CpsWorkBound`], and the
/// Nfa alternative as one [`ComplexityFloor::ProvenPerByte`] -- the floor
/// every primary-matcher operation shares -- already admits unconditionally.
/// [`plan_regimes`] decides whether the crossing between their cost curves is
/// worth a generated branch, exactly as it does for the count operation; this
/// returns `None` whenever it is not (no admissible band, or the branch would
/// not pay for itself), so the caller falls back to [`bounded_floor`]'s
/// ordinary full reroute.
///
/// When it is worth it, both bodies are lowered whole -- the CPS route forced
/// through [`EmitContext::nested`] so its own `struct`/`impl Regex` cannot
/// collide with the outer matcher's, the Nfa floor the same way -- and
/// [`emit_banded_primary`] turns them into a single compile-time length
/// compare, the same shape [`super::count::portfolio::emit_banded_count`] already
/// generates for the count operation.
#[expect(
    clippy::too_many_arguments,
    clippy::fn_params_excessive_bools,
    reason = "banded dispatch carries precomputed count plans and guards from bounded_floor"
)]
pub(super) fn banded_primary_dispatch(
    root: &Node,
    opts: &EmitContext,
    facts: &CodegenFacts,
    degree: u32,
    program: &PikeProgram,
    nfa_candidate: &PlanCandidate,
    count_plan: OperationPlan,
    selected_count: Option<&TokenStream>,
    span_guard_without_entry_literal: Option<&TokenStream>,
    count_metadata: (BackendPortfolio, RegimeDispatch, WorkEquation),
    capture_free_count: bool,
    default_count: bool,
    generic_span_count: bool,
    assemble: bool,
) -> Option<(TokenStream, CodegenFacts)> {
    let cps_bound = CpsWorkBound::Polynomial { degree };
    let cps_complexity = ComplexityBound::PolynomialBytes { degree };
    // `PlanCandidate::work_equation` reads only `complexity` and `cost`, so
    // the plan carried alongside them does not have to be a plan this
    // candidate would actually lower through; `facts.plans.find` is reused
    // rather than constructed fresh for that reason alone.
    let cps_candidate = PlanCandidate::new(facts.plans.find, cps_complexity, facts.score);
    let band_candidates = [
        BandCandidate {
            backend: PlanBackend::Cps,
            complexity: cps_complexity,
            work: cps_candidate.work_equation(),
            size: cps_candidate.size,
            density_probe: None,
            priority: 0,
            cps_bound: Some(cps_bound),
        },
        BandCandidate {
            backend: PlanBackend::Nfa,
            complexity: nfa_candidate.complexity,
            work: nfa_candidate.work_equation(),
            size: nfa_candidate.size,
            density_probe: None,
            priority: 1,
            cps_bound: None,
        },
    ];
    let plan = plan_regimes(&band_candidates, ComplexityFloor::ProvenPerByte)?;
    // Worth a branch, and Cps actually wins the shortest band -- otherwise
    // the ordinary full reroute below already answers every length at least
    // as well as any dispatch this would generate.
    if !plan.dispatch.banded || plan.winners[0] != 0 {
        return None;
    }
    let long_type = format!("{}Long", opts.type_name);
    let long_opts = opts.nested(long_type.clone(), None);
    let long_ascii_count =
        if assemble || (!default_count && generic_span_count && !capture_free_count) {
            super::nfa::ascii_count_dfa(root, program, &long_opts)
        } else {
            None
        };
    let long_has_eager_ascii_count = long_ascii_count.is_some();
    let has_long_entry_literal_in_run_from =
        super::nfa::has_literal_entry_scan(root, program, &long_opts);
    // Only route a banded generic span count to an un-prefiltered lazy ASCII
    // DFA when the long NFA has no literal entry scan; otherwise the existing
    // entry-literal prefiltered `count_spans` skips non-matching text faster.
    let long_has_lazy_ascii_count = !long_has_eager_ascii_count
        && !has_long_entry_literal_in_run_from
        && (assemble || (!default_count && generic_span_count && !capture_free_count))
        && super::nfa::ascii_lazy_count_program(root, program, &long_opts).is_some();
    let long_has_ascii_count = long_has_eager_ascii_count || long_has_lazy_ascii_count;
    let use_banded_long_count =
        default_count || (generic_span_count && !capture_free_count && long_has_ascii_count);
    let (count_plan, count_metadata) = if use_banded_long_count {
        (
            nfa_default_count_plan(root, opts, program, !capture_free_count),
            nfa_span_count_metadata(root, opts, program, !capture_free_count),
        )
    } else if generic_span_count {
        (
            nfa_default_count_plan(root, opts, program, false),
            nfa_span_count_metadata(root, opts, program, false),
        )
    } else {
        (count_plan, count_metadata)
    };
    let mut lowered = forced_codegen_facts(opts, SearchStrategy::None, nfa_candidate, count_plan);
    // The complete comparison rather than the single unconditional entry
    // `forced_codegen_facts` builds, exactly as the plain reroute below
    // reports it.
    let mut backends = primary_backend_portfolio(opts, root, PlanBackend::Nfa, nfa_candidate.cost);
    backends.set_chosen_complexity(nfa_candidate.complexity);
    // Reported identically to the plain, unbanded reroute below: the
    // decision `select_count_plan` already establishes is that a raw
    // polynomial complexity is refused whenever a per-byte family applies
    // *regardless* of whether it also won a bounded band -- the band is a
    // separate fact, carried by `dispatch`, not a softer decline reason.
    backends.replace_or_push(BackendAttempt {
        backend: PlanBackend::Cps,
        outcome: Err(BackendDecline::UnboundedWorstCase),
        complexity: cps_complexity,
    });
    lowered.backends = backends;
    // Restored from the pre-band `facts` for the identical reason as the
    // plain, unbanded reroute above: `forced_operation_plans` rebuilds
    // `anchored` from the forced `nfa_candidate` too, and a banded admission
    // must not make `Anchored` inherit either arm's plan.
    lowered.plans.anchored = facts.plans.anchored;
    // Preserve selected Count metadata if its body survives the band reroute;
    // otherwise report the replacement span counter's metadata.
    lowered.operations = super::facts::operation_portfolios(
        lowered.plans,
        backends,
        lowered.score,
        Some(count_metadata),
        Some(plan.dispatch),
    );
    lowered
        .operations
        .set_anchored(&facts.operations.anchored());
    if !assemble {
        return Some((TokenStream::new(), lowered));
    }
    let long_module = Ident::new(
        &format!("__regexity_{}", long_type.to_lowercase()),
        Span::call_site(),
    );
    let outline_short_count = long_ascii_count.as_ref().is_some_and(|dfa| {
        super::count::acceleration::CountAcceleration::analyze(&dfa.forward).is_none()
            && super::nfa::long_boundary_count_prefix(root, program, &long_opts).is_some()
    });
    let short_type = format!("{}Short", opts.type_name);
    let short_module = Ident::new(
        &format!("__regexity_{}", short_type.to_lowercase()),
        Span::call_site(),
    );
    let short_opts = opts.nested(short_type, Some(PlanBackend::Cps));
    let (short_tokens, _short_facts) = emit_regex_reporting(root, &short_opts);

    let required_literals = (opts.capture_count > 0 || (opts.heuristics && anchored_to_line(root)))
        .then(|| best_mandatory_literal_alternation(root, false))
        .flatten();
    // The outer dispatcher below attaches `selected_count` once, so the inner
    // "Long" arm needs no specialized count of its own -- see
    // [`emit_banded_primary`]'s docs.
    let empty_count = TokenStream::new();
    let long_count_guard = nfa_absent_alternative_count_guard(root, &long_opts);
    let long_count_guard_without_literals =
        nfa_absent_alternative_count_guard_without_literals(root, &long_opts, &[]);
    let long_count = if capture_free_count {
        NfaCount::SpanSelected(&empty_count)
    } else {
        NfaCount::Guarded(&long_count_guard, Some(&long_count_guard_without_literals))
    };
    let lazy_short_guard = long_has_lazy_ascii_count
        && !capture_free_count
        && !matches!(opts.cps_bound(root), CpsWorkBound::Unbounded);
    let banded_long_count = if capture_free_count {
        if long_has_ascii_count {
            BandedLongCount::AsciiTables {
                min_len: if lazy_short_guard { 128 } else { 0 },
            }
        } else {
            BandedLongCount::None
        }
    } else if long_has_ascii_count {
        BandedLongCount::AsciiTables {
            min_len: if lazy_short_guard { 128 } else { 0 },
        }
    } else {
        BandedLongCount::Whole
    };
    let long_tokens = emit_nfa(
        root,
        program,
        &long_opts,
        required_literals.as_deref(),
        long_count,
        exclusive_end_prefix(root),
        required_ascii_pair(root),
    );
    let has_long_entry_literal = !long_has_ascii_count && has_long_entry_literal_in_run_from;
    let trimmed_banded_count = if capture_free_count && has_long_entry_literal {
        span_guard_without_entry_literal.map(|guard| {
            quote! {
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    #guard
                    count_span_from(bytes)
                }
            }
        })
    } else if !capture_free_count
        && generic_span_count
        && !use_banded_long_count
        && has_long_entry_literal_in_run_from
        && best_mandatory_literal_alternation(root, false).is_some_and(|lits| lits.len() >= 2)
    {
        let rt = &opts.runtime_path;
        let utf8 = !opts.bytes;
        span_guard_without_entry_literal.map(|guard| {
            quote! {
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    #guard
                    #rt::count_spans(bytes, #utf8, MIN_LEN, |bytes, from| {
                        run_from(bytes, from).map(|(start, end, _)| (start, end))
                    })
                }
            }
        })
    } else {
        None
    };
    let drop_zero_capture_entry_guard = !capture_free_count
        && generic_span_count
        && has_long_entry_literal
        && banded_long_count != BandedLongCount::None
        && span_guard_without_entry_literal.is_some_and(TokenStream::is_empty);
    let banded_specialized_count = if drop_zero_capture_entry_guard {
        None
    } else {
        trimmed_banded_count
            .as_ref()
            .or_else(|| selected_count.filter(|_| !use_banded_long_count || capture_free_count))
    };
    Some((
        emit_banded_primary(
            opts,
            &short_module,
            short_tokens,
            &long_module,
            long_tokens,
            &plan.dispatch,
            banded_specialized_count,
            required_ascii_pair(root),
            capture_free_count,
            banded_long_count,
            capture_free_count && long_has_ascii_count,
            outline_short_count,
        ),
        lowered,
    ))
}

/// What the long arm of a banded primary offers Count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum BandedLongCount {
    /// No module-level `count`; Count repeats the banded `run_from`.
    None,
    /// A module-level `count` worth calling once for a long haystack.
    Whole,
    /// A module-level `count` that walks ASCII tables, worth calling for any
    /// ASCII haystack of at least `min_len` bytes.
    AsciiTables { min_len: usize },
}

/// Emit the length-banded `run_from` a [`banded_primary_dispatch`] admission
/// produces.
///
/// Two complete matcher modules -- `short_tokens` (forced continuation-passing,
/// under `short_module`) and `long_tokens` (the Pike-VM floor, under
/// `long_module`) -- are nested inside the outer module. Keeping the private
/// arms there makes macro expansion valid both at module scope and inside a
/// function, where a nested module cannot address sibling local items through
/// `super::`. The public
/// `run_from` branches on `bytes.len()` against the compile-time
/// `threshold` [`banded_primary_dispatch`] computed and otherwise defers
/// completely. Generic captured Count can use a separate `run_span_from`:
/// its short arm retains the same CPS search, while its long arm avoids
/// capture histories through the guarded NFA span entry. Count dispatches
/// once and uses the long arm's whole-call counter to retain its workspace.
///
/// Every other public function this matcher needs (`is_match`, `find`,
/// `captures`, ...) still comes from the ordinary [`RegexImplShape::Forward`]
/// macro built over *this* module, unchanged: it already derives every one of
/// them from `run_from` alone (or, for `count` with no `specialized_count`
/// supplied, from repeated calls to it -- see `regexity::count_matches`), so
/// dispatching only `run_from` dispatches the whole matcher without
/// duplicating that derivation for each operation. When `specialized_count`
/// is supplied (the pattern's own count portfolio already chose a kernel
/// independent of which band wins, see [`banded_primary_dispatch`]), it is
/// spliced in and [`RegexImplShape::ForwardMemo`] used instead, exactly as
/// [`emit_nfa`] does for its own unbanded reroute. Otherwise, when
/// `long_count` says the long arm defines a module-level `count`, Count
/// branches once and hands a long haystack to that counter whole, so it keeps
/// its own workspace and any table-driven kernel.
#[expect(
    clippy::too_many_arguments,
    reason = "one call per banded primary shape"
)]
pub(super) fn emit_banded_primary(
    opts: &EmitContext,
    short_module: &Ident,
    short_tokens: TokenStream,
    long_module: &Ident,
    long_tokens: TokenStream,
    dispatch: &RegimeDispatch,
    specialized_count: Option<&TokenStream>,
    required_pair: Option<[u8; 2]>,
    capture_free_count: bool,
    long_count: BandedLongCount,
    span_ascii_count: bool,
    outline_short_count: bool,
) -> TokenStream {
    let type_ident = Ident::new(&opts.type_name, Span::call_site());
    let module = Ident::new(
        &format!("__regexity_{}", opts.type_name.to_lowercase()),
        Span::call_site(),
    );
    let vis = &opts.visibility;
    let attrs = &opts.attributes;
    let rt = &opts.runtime_path;
    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(&opts.pattern));
    let specialized_count = specialized_count.filter(|tokens| !tokens.is_empty());
    let long_count = if specialized_count.is_some() {
        BandedLongCount::None
    } else {
        long_count
    };
    let name_index_fn = emit_name_index(&opts.capture_names);
    let regex_impl = emit_regex_impl(
        &type_ident,
        rt,
        &module,
        if specialized_count.is_some() || long_count != BandedLongCount::None {
            RegexImplShape::ForwardMemo
        } else {
            RegexImplShape::Forward
        },
        opts.bytes,
        !opts.capture_names.is_empty(),
    );
    let push_type = emit_push_type(&type_ident, vis, rt, opts.bytes, opts.push);
    let pattern_lit = &opts.pattern;
    let capture_names = capture_names_array(opts.capture_count, &opts.capture_names);
    let ncaps = Literal::u32_unsuffixed(opts.capture_count + 1);
    let static_ngroups = if let Some(n) = opts.pattern_facts.parsed.static_capture_count {
        let n = Literal::usize_unsuffixed(n as usize + 1);
        quote! { ::core::option::Option::Some(#n) }
    } else {
        quote! { ::core::option::Option::None }
    };
    let max = Literal::u64_unsuffixed(
        dispatch
            .thresholds()
            .next()
            .expect("a banded primary dispatch has a threshold"),
    );
    let dense = dispatch.density_probe.map_or_else(
        || quote! { false },
        |probe| {
            assertion_density_probe(
                probe,
                opts.required_facts
                    .trailing_literal
                    .as_ref()
                    .map(String::len),
            )
        },
    );
    let required_pair_guard = required_pair.map_or_else(TokenStream::new, |[first, second]| {
        let first = Literal::u8_unsuffixed(first);
        let second = Literal::u8_unsuffixed(second);
        quote! {
            if #rt::scan_to(bytes, from, &[#first, #second]) == bytes.len() {
                return ::core::option::Option::None;
            }
        }
    });
    let span_runner = capture_free_count.then(|| {
        let utf8 = !opts.bytes;
        let span_ascii_dispatch = span_ascii_count.then(|| {
            quote! {
                if !bytes.is_empty() && #rt::is_ascii(bytes) {
                    return #long_module::count(bytes);
                }
            }
        });
        quote! {
            #[inline]
            pub fn run_span_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize)> {
                #required_pair_guard
                if bytes.len() <= #max || #dense {
                    #short_module::run_from(bytes, from)
                        .map(|(start, end, _)| (start, end))
                } else {
                    #long_module::run_span_from(bytes, from)
                }
            }

            #[inline]
            pub fn count_span_from(bytes: &[u8]) -> usize {
                #span_ascii_dispatch
                #rt::count_spans(bytes, #utf8, MIN_LEN, run_span_from)
            }
        }
    });
    let banded_count = (long_count != BandedLongCount::None).then(|| {
        let utf8 = !opts.bytes;
        if let BandedLongCount::AsciiTables { min_len } = long_count {
            let short_cond = if min_len == 0 {
                quote! { bytes.is_empty() || !#rt::is_ascii(bytes) }
            } else {
                let min_len_lit = Literal::usize_unsuffixed(min_len);
                quote! { bytes.len() < #min_len_lit || !#rt::is_ascii(bytes) }
            };
            if outline_short_count {
                return quote! {
                    #[inline(never)]
                    fn count_short_or_ascii(bytes: &[u8]) -> usize {
                        if #short_cond {
                            #rt::count_matches::<NCAPS, _>(bytes, #utf8, MIN_LEN, run_from, true)
                        } else {
                            #long_module::count_baseline(bytes)
                        }
                    }
                    pub fn count(bytes: &[u8]) -> usize {
                        if bytes.len() <= #max || #dense {
                            count_short_or_ascii(bytes)
                        } else {
                            #long_module::count(bytes)
                        }
                    }
                };
            }
            return quote! {
                pub fn count(bytes: &[u8]) -> usize {
                    if bytes.len() <= #max || #dense {
                        if #short_cond {
                            #rt::count_matches::<NCAPS, _>(bytes, #utf8, MIN_LEN, run_from, true)
                        } else {
                            #long_module::count_known_ascii(bytes)
                        }
                    } else {
                        #long_module::count(bytes)
                    }
                }
            };
        }
        quote! {
            pub fn count(bytes: &[u8]) -> usize {
                if bytes.len() <= #max || #dense {
                    #rt::count_matches::<NCAPS, _>(bytes, #utf8, MIN_LEN, run_from, true)
                } else {
                    #long_module::count(bytes)
                }
            }
        }
    });
    quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            #short_tokens
            #long_tokens

            pub const NCAPS: usize = #ncaps as usize;
            pub const NGROUPS: usize = NCAPS;
            pub const MIN_LEN: usize = #short_module::MIN_LEN;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> = #static_ngroups;
            pub const PATTERN: &str = #pattern_lit;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] = #capture_names;

            #name_index_fn

            /// Dispatch between the two full matchers above by haystack
            /// length (P13/P14): below the compile-time threshold the
            /// bounded continuation-passing candidate proved no worse than
            /// the Pike floor at, above it the floor itself, unconditionally.
            #[inline]
            pub fn run_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                #required_pair_guard
                if bytes.len() <= #max || #dense {
                    #short_module::run_from(bytes, from)
                        .map(|(start, end, caps)| {
                            // Each arm owns its scratch layout; only public captures cross this boundary.
                            (start, end, ::core::array::from_fn(|index| caps[index]))
                        })
                } else {
                    #long_module::run_from(bytes, from)
                        .map(|(start, end, caps)| {
                            (start, end, ::core::array::from_fn(|index| caps[index]))
                        })
                }
            }

            #span_runner
            #specialized_count
            #banded_count
        }

        #regex_impl
        #push_type
    }
}
