//! Identifier, fixed-opener, fixed-route, keyword-phrase, and anchored-field detectors.

use super::*;

fn single_unit_contains(unit: &SingleUnit, ch: char) -> bool {
    match unit {
        SingleUnit::One(other) => *other == ch,
        SingleUnit::Notone(excluded) => *excluded != ch,
        SingleUnit::Set(class) => class.contains(ch),
    }
}

fn single_unit_is_subset(sub: &SingleUnit, sup: &SingleUnit) -> bool {
    match sup {
        SingleUnit::Notone(excluded) => !single_unit_contains(sub, *excluded),
        SingleUnit::Set(class) if class.negated && class.ops.is_empty() => {
            let mut excluded_count = 0u32;
            for item in &class.items {
                let ClassItem::Range(lo, hi) = *item else {
                    return false;
                };
                let span = (hi as u32).saturating_sub(lo as u32).saturating_add(1);
                excluded_count = excluded_count.saturating_add(span);
                if excluded_count > 64 {
                    return false;
                }
                for ch in lo..=hi {
                    if single_unit_contains(sub, ch) {
                        return false;
                    }
                }
            }
            true
        }
        _ => false,
    }
}

pub(super) fn deterministic_identifier_field_count(
    root: &Node,
) -> Option<DeterministicIdentifierFieldCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn literal(node: &Node) -> Option<String> {
        let (literal, false) = pure_literal(peel(node))? else {
            return None;
        };
        (!literal.is_empty() && literal.is_ascii()).then_some(literal)
    }

    fn byte(node: &Node) -> Option<u8> {
        let literal = literal(node)?;
        let [byte] = literal.as_bytes() else {
            return None;
        };
        Some(*byte)
    }

    fn run(node: &Node) -> Option<(SingleUnit, u32, u32)> {
        match peel(node) {
            Node::SingleLoop { unit, min, max, .. } => Some((unit.clone(), *min, *max)),
            Node::Loop {
                child, min, max, ..
            } => match peel(child) {
                Node::One(character) => Some((SingleUnit::One(*character), *min, *max)),
                Node::Notone(character) => Some((SingleUnit::Notone(*character), *min, *max)),
                Node::Set(class) => Some((SingleUnit::Set(class.clone()), *min, *max)),
                _ => None,
            },
            _ => None,
        }
    }

    fn builtin(unit: &SingleUnit) -> Option<&Builtin> {
        let SingleUnit::Set(class) = unit else {
            return None;
        };
        let [ClassItem::Builtin(builtin)] = class.items.as_slice() else {
            return None;
        };
        (!class.negated && !class.has_ops()).then_some(builtin)
    }

    fn is_whitespace(unit: &SingleUnit) -> bool {
        matches!(
            builtin(unit),
            Some(Builtin::Space | Builtin::AsciiSpace | Builtin::PythonSpace)
        )
    }

    fn is_word(unit: &SingleUnit) -> bool {
        matches!(builtin(unit), Some(Builtin::Word | Builtin::AsciiWord))
    }

    let Node::Concatenate(parts) = peel(root) else {
        return None;
    };
    if let [
        line_start,
        whitespace0,
        prefix,
        whitespace1,
        word,
        whitespace2,
        keyword,
        whitespace3,
        suffix,
    ] = parts.as_slice()
        && matches!(peel(line_start), Node::Anchor(AnchorKind::Bol))
    {
        let (whitespace, 0, INFINITE) = run(whitespace0)? else {
            return None;
        };
        for node in [whitespace1, whitespace2] {
            let (found, 1, INFINITE) = run(node)? else {
                return None;
            };
            if found != whitespace {
                return None;
            }
        }
        let (trailing, 0, INFINITE) = run(whitespace3)? else {
            return None;
        };
        let (word, 1, INFINITE) = run(word)? else {
            return None;
        };
        let prefix = literal(prefix)?;
        let keyword = literal(keyword)?;
        let suffix = literal(suffix)?;
        if trailing == whitespace
            && is_whitespace(&whitespace)
            && is_word(&word)
            && prefix.len() >= 2
            && keyword.len() >= 2
        {
            return Some(DeterministicIdentifierFieldCount::Line {
                prefix,
                keyword,
                suffix,
                whitespace,
                word,
            });
        }
    }

    if let [word0, whitespace, marker, word1, open, body, close] = parts.as_slice() {
        let (word0, 1, INFINITE) = run(word0)? else {
            return None;
        };
        let (whitespace, 1, INFINITE) = run(whitespace)? else {
            return None;
        };
        let (word1, 1, INFINITE) = run(word1)? else {
            return None;
        };
        let (SingleUnit::Notone(excluded), 0, INFINITE) = run(body)? else {
            return None;
        };
        let open = byte(open)?;
        let close = byte(close)?;
        let marker = literal(marker)?;
        if word0 == word1
            && is_word(&word0)
            && is_whitespace(&whitespace)
            && marker.len() >= 2
            && excluded == close as char
            && open != close
        {
            return Some(DeterministicIdentifierFieldCount::Parenthesized {
                marker,
                whitespace,
                word: word0,
                open,
                close,
            });
        }
    }
    None
}

pub(super) fn whitespace_delimited_suffix_count(
    root: &Node,
) -> Option<WhitespaceDelimitedSuffixCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn is_whitespace(unit: &SingleUnit) -> bool {
        let SingleUnit::Set(class) = unit else {
            return false;
        };
        matches!(
            class.items.as_slice(),
            [ClassItem::Builtin(
                Builtin::Space | Builtin::AsciiSpace | Builtin::PythonSpace
            )]
        ) && !class.negated
            && !class.has_ops()
    }

    let Node::Concatenate(parts) = peel(root) else {
        return None;
    };
    let [whitespace, delimiter, body, suffix @ ..] = parts.as_slice() else {
        return None;
    };
    let Node::SingleLoop {
        unit: whitespace,
        min: 1,
        max: INFINITE,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = peel(whitespace)
    else {
        return None;
    };
    if !is_whitespace(whitespace) {
        return None;
    }
    let Node::One(delimiter) = peel(delimiter) else {
        return None;
    };
    let Node::SingleLoop {
        unit: SingleUnit::Notone(body_excluded),
        min: 0,
        max: INFINITE,
        kind: LoopKind::Lazy,
    } = peel(body)
    else {
        return None;
    };
    if !delimiter.is_ascii() || !body_excluded.is_ascii() {
        return None;
    }
    let suffix = suffix.iter().try_fold(String::new(), |mut text, node| {
        let (literal, false) = pure_literal(peel(node))? else {
            return None;
        };
        text.push_str(&literal);
        Some(text)
    })?;
    if suffix.len() < 3
        || !suffix.is_ascii()
        || suffix.as_bytes()[0] != *delimiter as u8
        || suffix.as_bytes().last() != Some(&(*body_excluded as u8))
        || suffix.as_bytes()[1..].contains(&(*delimiter as u8))
    {
        return None;
    }
    let (suffix_anchor_offset, suffix_anchor) = suffix
        .bytes()
        .enumerate()
        .skip(1)
        .min_by_key(|(_, byte)| byte_rank(*byte))?;
    Some(WhitespaceDelimitedSuffixCount {
        whitespace: whitespace.clone(),
        delimiter: *delimiter as u8,
        body_excluded: *body_excluded as u8,
        suffix,
        suffix_anchor,
        suffix_anchor_offset,
    })
}

pub(super) fn fixed_terminal_alternatives(branches: &[FixedFieldBranchPlan]) -> bool {
    let Some(opener) = branches
        .iter()
        .filter_map(|branch| match branch.pieces.first()? {
            FixedFieldPiecePlan::Literal(literal) => Some(literal),
            FixedFieldPiecePlan::Run { .. } => None,
        })
        .min_by_key(|literal| literal.len())
    else {
        return false;
    };
    opener.len() >= 2
        && branches.len() > 1
        && branches
            .iter()
            .any(|branch| matches!(branch.pieces.last(), Some(FixedFieldPiecePlan::Run { .. })))
        && branches.iter().all(|branch| {
            branch.anchor_piece == 0
                && matches!(
                    branch.pieces.first(),
                    Some(FixedFieldPiecePlan::Literal(literal)) if literal.starts_with(opener)
                )
                && branch.pieces.iter().all(|piece| match piece {
                    FixedFieldPiecePlan::Literal(_) => true,
                    FixedFieldPiecePlan::Run { min, max, .. } => min == max,
                })
        })
}

pub(super) fn fixed_opener_field_count(
    root: &Node,
    allow_class_prefix: bool,
) -> Option<FixedOpenerFieldCount> {
    const MAX_BRANCHES: usize = 32;

    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } => peel(child),
            _ => node,
        }
    }

    fn append_literal(node: &Node, output: &mut Vec<u8>) -> bool {
        let Some((literal, false)) = pure_literal(peel(node)) else {
            return false;
        };
        if literal.is_empty() {
            return false;
        }
        output.extend_from_slice(literal.as_bytes());
        true
    }

    fn run(node: &Node) -> Option<(SingleUnit, u128, bool, u32, u32)> {
        let (unit, min, max) = match peel(node) {
            Node::Set(class) => (SingleUnit::Set(class.clone()), 1, 1),
            Node::Notone(character) => (SingleUnit::Notone(*character), 1, 1),
            Node::SingleLoop {
                unit,
                min,
                max,
                kind: LoopKind::Greedy | LoopKind::Atomic,
            } => (unit.clone(), *min, *max),
            _ => return None,
        };
        let ascii_mask = (0u8..=127).fold(0u128, |mask, byte| {
            let character = byte as char;
            let matches = match &unit {
                SingleUnit::One(expected) => character == *expected,
                SingleUnit::Notone(excluded) => character != *excluded,
                SingleUnit::Set(class) => class.contains(character),
            };
            mask | (u128::from(matches) << byte)
        });
        let ascii_only = match &unit {
            SingleUnit::One(character) => character.is_ascii(),
            SingleUnit::Notone(_) => false,
            SingleUnit::Set(class) => class_matches_no_non_ascii(class),
        };
        Some((unit, ascii_mask, ascii_only, min, max))
    }

    fn run_matches_ascii(piece: &FixedFieldPiecePlan, byte: u8) -> bool {
        match piece {
            FixedFieldPiecePlan::Run { ascii_mask, .. } => (ascii_mask >> byte) & 1 != 0,
            FixedFieldPiecePlan::Literal(_) => false,
        }
    }

    fn run_can_backtrack(node: &Node, unit: &SingleUnit, rest: &[Node]) -> bool {
        if !matches!(
            peel(node),
            Node::SingleLoop {
                kind: LoopKind::Atomic,
                ..
            }
        ) {
            return true;
        }
        // Retreating an atomic run is harmless only when its continuation
        // cannot start with any character the run consumed. Optional runs
        // disjoint from it are skipped to reach the continuation's first
        // required piece.
        let consumed = crate::reduce::unit_to_class(unit);
        for next in rest.iter().map(peel) {
            if let Some((literal, false)) = pure_literal(next) {
                return literal
                    .chars()
                    .next()
                    .is_some_and(|first| !consumed.contains(first));
            }
            let (class, min) = match next {
                Node::Set(class) => (class.clone(), 1),
                Node::Notone(character) => (
                    crate::reduce::unit_to_class(&SingleUnit::Notone(*character)),
                    1,
                ),
                Node::SingleLoop { unit, min, .. } => (crate::reduce::unit_to_class(unit), *min),
                _ => return false,
            };
            if !crate::reduce::classes_disjoint(&consumed, &class) {
                return false;
            }
            if min >= 1 {
                return true;
            }
        }
        false
    }

    fn bounded_suffix_fields(root: &Node) -> Option<FixedOpenerFieldCount> {
        fn captures(node: &Node) -> &Node {
            match node {
                Node::Capture { child, .. } => captures(child),
                _ => node,
            }
        }
        let Node::Concatenate(nodes) = captures(root) else {
            return None;
        };
        let (suffix, prefix) = nodes.split_last()?;
        let Node::Alternate(alternatives) = captures(suffix) else {
            return None;
        };
        let suffixes = alternatives
            .iter()
            .map(|node| {
                let (literal, false) = pure_literal(captures(node))? else {
                    return None;
                };
                (!literal.is_empty()).then(|| literal.into_bytes())
            })
            .collect::<Option<Vec<_>>>()?;
        let mut pieces = Vec::new();
        let mut literal = Vec::new();
        for (index, node) in prefix.iter().enumerate() {
            let node = captures(node);
            if append_literal(node, &mut literal) {
                continue;
            }
            if !matches!(
                node,
                Node::SingleLoop {
                    kind: LoopKind::Greedy | LoopKind::Atomic,
                    max,
                    ..
                } if *max != INFINITE
            ) {
                return None;
            }
            if !literal.is_empty() {
                pieces.push(FixedFieldPiecePlan::Literal(mem::take(&mut literal)));
            }
            let (unit, ascii_mask, ascii_only, min, max) = run(node)?;
            if !run_can_backtrack(node, &unit, &prefix[index + 1..]) {
                return None;
            }
            pieces.push(FixedFieldPiecePlan::Run {
                unit,
                ascii_mask,
                ascii_only,
                min,
                max,
            });
        }
        if !literal.is_empty() || !matches!(pieces.last(), Some(FixedFieldPiecePlan::Run { .. })) {
            return None;
        }
        let FixedFieldPiecePlan::Literal(opener) = pieces.first()? else {
            return None;
        };
        // Keep alternatives inside the greedy field's continuation. Expanding
        // them into whole branches would try a shorter first suffix before a
        // longer field that ends with a later suffix.
        Some(FixedOpenerFieldCount {
            anchors: vec![opener.clone()],
            branches: vec![FixedFieldBranchPlan {
                pieces,
                anchor_piece: 0,
            }],
            late_suffixes: Some(suffixes),
        })
    }

    fn expand_branches(node: &Node, branches: &mut Vec<Vec<Node>>) -> Option<()> {
        fn expand_sequence(
            nodes: &[Node],
            branches: &mut Vec<Vec<Node>>,
            prefix: Vec<Node>,
        ) -> Option<()> {
            let Some((first, rest)) = nodes.split_first() else {
                branches.push(prefix);
                return (branches.len() <= MAX_BRANCHES).then_some(());
            };
            let mut first_branches = Vec::new();
            expand_branches(first, &mut first_branches)?;
            for expanded in first_branches {
                let mut combined = prefix.clone();
                combined.extend(expanded);
                expand_sequence(rest, branches, combined)?;
            }
            Some(())
        }

        match peel(node) {
            Node::Alternate(alternatives) => {
                for alternative in alternatives {
                    expand_branches(alternative, branches)?;
                }
                Some(())
            }
            Node::Concatenate(nodes) => expand_sequence(nodes, branches, Vec::new()),
            node => {
                branches.push(vec![node.clone()]);
                (branches.len() <= MAX_BRANCHES).then_some(())
            }
        }
    }

    if let Some(plan) = bounded_suffix_fields(root) {
        return Some(plan);
    }

    let root_is_alternate = matches!(peel(root), Node::Alternate(_));
    let mut raw_branches = Vec::new();
    expand_branches(root, &mut raw_branches)?;
    if raw_branches.is_empty() || raw_branches.len() > MAX_BRANCHES {
        return None;
    }
    let expanded_nested_alternation = !root_is_alternate && raw_branches.len() > 1;
    let mut branches = Vec::with_capacity(raw_branches.len());
    let mut anchors = Vec::new();
    let mut has_run = false;
    let mut run_count = 0usize;
    for nodes in &raw_branches {
        let mut pieces = Vec::new();
        let mut literal = Vec::new();
        for (index, node) in nodes.iter().enumerate() {
            if append_literal(node, &mut literal) {
                continue;
            }
            if !literal.is_empty() {
                pieces.push(FixedFieldPiecePlan::Literal(mem::take(&mut literal)));
            }
            let (unit, ascii_mask, ascii_only, min, max) = run(node)?;
            let fixed_alternative = raw_branches.len() > 1 && min == max;
            if !fixed_alternative && !run_can_backtrack(node, &unit, &nodes[index + 1..]) {
                return None;
            }
            if max != INFINITE && max > 1_024 {
                return None;
            }
            has_run = true;
            run_count += 1;
            pieces.push(FixedFieldPiecePlan::Run {
                unit,
                ascii_mask,
                ascii_only,
                min,
                max,
            });
        }
        if !literal.is_empty() {
            pieces.push(FixedFieldPiecePlan::Literal(literal));
        }
        let anchor_piece = match pieces.as_slice() {
            [FixedFieldPiecePlan::Literal(_), ..] => 0,
            [
                FixedFieldPiecePlan::Run { min: 1, max: 1, .. },
                FixedFieldPiecePlan::Literal(opener),
                field @ FixedFieldPiecePlan::Run { max: INFINITE, .. },
                FixedFieldPiecePlan::Literal(suffix),
            ] if allow_class_prefix
                && raw_branches.len() == 1
                && opener.is_ascii()
                // Failed field scans must stop within the next anchor.
                && opener.iter().any(|&byte| !run_matches_ascii(field, byte))
                && matches!(suffix.as_slice(), [byte] if byte.is_ascii()
                    && !run_matches_ascii(field, *byte)) =>
            {
                1
            }
            _ => return None,
        };
        let FixedFieldPiecePlan::Literal(opener) = &pieces[anchor_piece] else {
            unreachable!()
        };
        if pieces.len() > 16 || opener.is_empty() {
            return None;
        }
        for pair in pieces.windows(2) {
            if let [
                FixedFieldPiecePlan::Run {
                    unit: SingleUnit::Notone(excluded),
                    min,
                    max,
                    ..
                },
                FixedFieldPiecePlan::Literal(literal),
            ] = pair
                && min != max
            {
                let mut encoded = [0; 4];
                if !literal.starts_with(excluded.encode_utf8(&mut encoded).as_bytes()) {
                    return None;
                }
            }
            if matches!(
                pieces.last(),
                Some(FixedFieldPiecePlan::Run {
                    unit: SingleUnit::Notone(_),
                    min,
                    max,
                    ..
                }) if min != max || raw_branches.len() <= 16
            ) {
                return None;
            }
            if let [
                run @ FixedFieldPiecePlan::Run { .. },
                FixedFieldPiecePlan::Literal(literal),
            ] = pair
                && literal.len() == 1
                && run_matches_ascii(run, literal[0])
            {
                return None;
            }
        }
        branches.push(FixedFieldBranchPlan {
            pieces,
            anchor_piece,
        });
    }
    if expanded_nested_alternation && !fixed_terminal_alternatives(&branches) {
        let final_literals = branches
            .iter()
            .map(|branch| match branch.pieces.last()? {
                FixedFieldPiecePlan::Literal(literal) => Some(literal.as_slice()),
                FixedFieldPiecePlan::Run { .. } => None,
            })
            .collect::<Option<Vec<_>>>()?;
        let first = *final_literals.first()?;
        let common_len = (1..=first.len())
            .rev()
            .find(|&len| {
                let suffix = &first[first.len() - len..];
                str::from_utf8(suffix).is_ok()
                    && final_literals
                        .iter()
                        .all(|literal| literal.ends_with(suffix))
            })
            .unwrap_or(0);
        let stable_common_opener = branches
            .first()
            .and_then(|branch| branch.pieces.first())
            .is_some_and(|first| {
                let FixedFieldPiecePlan::Literal(opener) = first else {
                    return false;
                };
                opener.len() >= 8
                    && branches.iter().all(|branch| {
                        matches!(
                            branch.pieces.first(),
                            Some(FixedFieldPiecePlan::Literal(other)) if other == opener
                        )
                    })
            });
        // A suffix that also occurs inside the shared opener fires at every
        // opener too, so it can never be the more selective anchor.
        let suffix_inside_opener = stable_common_opener
            && common_len > 0
            && matches!(
                branches.first().and_then(|branch| branch.pieces.first()),
                Some(FixedFieldPiecePlan::Literal(opener))
                    if opener
                        .windows(common_len)
                        .any(|window| window == &first[first.len() - common_len..])
            );
        let common_suffix_selective = common_len > 0
            && literal_joint_density(&first[first.len() - common_len..]) * 64
                <= u64::from(RANK_SCALE);
        if common_len > 0
            && common_suffix_selective
            && !(stable_common_opener && (common_len == 1 || suffix_inside_opener))
        {
            let common_suffix = first[first.len() - common_len..].to_vec();
            for branch in &mut branches {
                let Some(FixedFieldPiecePlan::Literal(literal)) = branch.pieces.pop() else {
                    unreachable!()
                };
                let prefix_len = literal.len() - common_len;
                if prefix_len > 0 {
                    branch
                        .pieces
                        .push(FixedFieldPiecePlan::Literal(literal[..prefix_len].to_vec()));
                }
                branch
                    .pieces
                    .push(FixedFieldPiecePlan::Literal(common_suffix.clone()));
                branch.anchor_piece = branch.pieces.len() - 1;
            }
        }
    }
    // Coalesce adjacent Run pieces whose languages merge cleanly (e.g.
    // `[A-Za-z0-9_.\-]*[A-Za-z0-9_.\-+]*` -> `[A-Za-z0-9_.\-+]*`) so the
    // backtracking piece matcher does not explore O(n^2) splits across
    // overlapping adjacent runs.
    for branch in &mut branches {
        let mut i = 0;
        while i + 1 < branch.pieces.len() {
            let merged = match (&branch.pieces[i], &branch.pieces[i + 1]) {
                (
                    FixedFieldPiecePlan::Run {
                        unit: u1,
                        ascii_mask: m1,
                        ascii_only: a1,
                        min: min1,
                        max: max1,
                    },
                    FixedFieldPiecePlan::Run {
                        unit: u2,
                        ascii_mask: m2,
                        ascii_only: a2,
                        min: min2,
                        max: max2,
                    },
                ) => {
                    if u1 == u2 {
                        let min = min1.saturating_add(*min2);
                        let max = if *max1 == INFINITE || *max2 == INFINITE {
                            INFINITE
                        } else {
                            max1.saturating_add(*max2)
                        };
                        Some(FixedFieldPiecePlan::Run {
                            unit: u1.clone(),
                            ascii_mask: *m1,
                            ascii_only: *a1,
                            min,
                            max,
                        })
                    } else if *a1 && (*m1 & !*m2) == 0 && *min1 == 0 && *max2 == INFINITE {
                        Some(FixedFieldPiecePlan::Run {
                            unit: u2.clone(),
                            ascii_mask: *m2,
                            ascii_only: *a2,
                            min: *min2,
                            max: INFINITE,
                        })
                    } else if *a2 && (*m2 & !*m1) == 0 && *min2 == 0 && *max1 == INFINITE {
                        Some(FixedFieldPiecePlan::Run {
                            unit: u1.clone(),
                            ascii_mask: *m1,
                            ascii_only: *a1,
                            min: *min1,
                            max: INFINITE,
                        })
                    } else if single_unit_is_subset(u1, u2) && *min1 == 0 && *max2 == INFINITE {
                        Some(FixedFieldPiecePlan::Run {
                            unit: u2.clone(),
                            ascii_mask: *m2,
                            ascii_only: *a2,
                            min: *min2,
                            max: INFINITE,
                        })
                    } else if single_unit_is_subset(u2, u1) && *min2 == 0 && *max1 == INFINITE {
                        Some(FixedFieldPiecePlan::Run {
                            unit: u1.clone(),
                            ascii_mask: *m1,
                            ascii_only: *a1,
                            min: *min1,
                            max: INFINITE,
                        })
                    } else {
                        None
                    }
                }
                _ => None,
            };
            if let Some(piece) = merged {
                branch.pieces[i] = piece;
                branch.pieces.remove(i + 1);
                if branch.anchor_piece > i {
                    branch.anchor_piece -= 1;
                }
            } else {
                i += 1;
            }
        }
    }
    for branch in &branches {
        let FixedFieldPiecePlan::Literal(anchor) = &branch.pieces[branch.anchor_piece] else {
            unreachable!()
        };
        if !anchors.contains(anchor) {
            anchors.push(anchor.clone());
        }
    }
    let unicode_terminal_run = matches!(
        branches.as_slice(),
        [FixedFieldBranchPlan { pieces, .. }]
            if matches!(
                pieces.as_slice(),
                [
                    FixedFieldPiecePlan::Literal(_),
                    FixedFieldPiecePlan::Run {
                        ascii_only: false,
                        min: 1..,
                        ..
                    }
                ]
            )
    );
    if !has_run
        || (raw_branches.len() == 1
            && run_count < 2
            && !branches[0]
                .pieces
                .iter()
                .skip(2)
                .any(|piece| matches!(piece, FixedFieldPiecePlan::Literal(_)))
            && !unicode_terminal_run)
    {
        return None;
    }
    if raw_branches.len() > 16 && !fixed_scalar_alternatives_eligible(&branches) {
        return None;
    }
    (anchors.len() <= MAX_BRANCHES).then_some(FixedOpenerFieldCount {
        branches,
        anchors,
        late_suffixes: None,
    })
}

pub(super) fn prefixed_class_tail_count(root: &Node) -> Option<PrefixedClassTailCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn append_literal(node: &Node, output: &mut Vec<u8>) -> bool {
        match peel(node) {
            Node::One(ch) if ch.is_ascii() => {
                output.push(*ch as u8);
                true
            }
            Node::Multi(text) if text.is_ascii() => {
                output.extend_from_slice(text.as_bytes());
                true
            }
            _ => false,
        }
    }

    fn class_unit(node: &Node) -> Option<(SingleUnit, u128, u32, u32)> {
        match peel(node) {
            Node::Set(class) if !class.negated && ascii_bitmap(class).is_some() => {
                Some((SingleUnit::Set(class.clone()), ascii_bitmap(class)?, 1, 1))
            }
            Node::SingleLoop {
                unit: SingleUnit::Set(class),
                min,
                max,
                ..
            } if !class.negated && ascii_bitmap(class).is_some() => Some((
                SingleUnit::Set(class.clone()),
                ascii_bitmap(class)?,
                *min,
                *max,
            )),
            _ => None,
        }
    }

    let Node::Alternate(raw_branches) = peel(root) else {
        return None;
    };
    if !(2..=16).contains(&raw_branches.len()) {
        return None;
    }
    let mut branches = Vec::with_capacity(raw_branches.len());
    let mut has_bounded = false;
    for raw_branch in raw_branches {
        let nodes = match peel(raw_branch) {
            Node::Concatenate(nodes) => nodes.as_slice(),
            node => slice::from_ref(node),
        };
        let mut prefix = Vec::new();
        let mut index = 0;
        while index < nodes.len() && append_literal(&nodes[index], &mut prefix) {
            index += 1;
        }
        if prefix.is_empty() || index == nodes.len() {
            return None;
        }
        let (_, class_mask, min, max) = class_unit(&nodes[index])?;
        if max != INFINITE && max > 64 {
            return None;
        }
        index += 1;
        let mut terminator = Vec::new();
        while index < nodes.len() && append_literal(&nodes[index], &mut terminator) {
            index += 1;
        }
        if index != nodes.len() {
            return None;
        }
        if max == INFINITE && terminator.is_empty() {
            return None;
        }
        has_bounded |= max != INFINITE;
        branches.push(PrefixedClassTailBranch {
            prefix,
            class_mask,
            min,
            max,
            terminator,
        });
    }
    if !has_bounded {
        return None;
    }
    branches.sort_by_key(|branch| branch.prefix[0]);
    let mut first_bytes = branches
        .iter()
        .map(|branch| branch.prefix[0])
        .collect::<Vec<_>>();
    first_bytes.sort_unstable();
    first_bytes.dedup();
    Some(PrefixedClassTailCount {
        branches,
        first_bytes,
    })
}

pub(in crate::emit) fn fixed_route_count(root: &Node) -> Option<FixedRouteCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn literal(node: &Node) -> Option<String> {
        let (literal, false) = pure_literal(peel(node))? else {
            return None;
        };
        Some(literal)
    }

    fn ending(node: &Node) -> Option<FixedRouteEnding> {
        match peel(node) {
            Node::Anchor(AnchorKind::End) => Some(FixedRouteEnding::End),
            Node::Anchor(AnchorKind::EndZ) => Some(FixedRouteEnding::EndZ),
            node => Some(FixedRouteEnding::Literal(literal(node)?)),
        }
    }

    fn optional_literal(node: &Node) -> Option<String> {
        match peel(node) {
            Node::SingleLoop {
                unit: SingleUnit::One(character),
                min: 0,
                max: 1,
                kind: LoopKind::Greedy | LoopKind::Atomic,
            } if character.is_ascii() => Some(character.to_string()),
            Node::Loop {
                child,
                min: 0,
                max: 1,
                kind: LoopKind::Greedy | LoopKind::Atomic,
            } => literal(child),
            _ => None,
        }
    }

    let Node::Concatenate(parts) = peel(root) else {
        return None;
    };
    let mut prefix = String::new();
    let mut index = 0usize;
    while let Some(part) = parts.get(index)
        && let Some(piece) = literal(part)
    {
        prefix.push_str(&piece);
        index += 1;
    }
    if prefix.len() < 3 || !prefix.as_bytes().contains(&b'/') || index == parts.len() {
        return None;
    }

    if index + 2 == parts.len()
        && let Some(first) = optional_literal(&parts[index])
        && let Some(second) = optional_literal(&parts[index + 1])
        && !first.is_empty()
        && !second.is_empty()
        && first.is_ascii()
        && second.is_ascii()
    {
        return Some(FixedRouteCount {
            expanded: Some(vec![
                format!("{prefix}{first}{second}"),
                format!("{prefix}{first}"),
                format!("{prefix}{second}"),
                prefix.clone(),
            ]),
            prefix,
            optional: None,
            optional_dot_tail: None,
            field: None,
            endings: Vec::new(),
        });
    }

    if index + 2 == parts.len()
        && let Node::Loop {
            child,
            min: 0,
            max: 1,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        } = peel(&parts[index])
        && let Node::Concatenate(optional_parts) = peel(child)
        && let [opener, tail] = optional_parts.as_slice()
        && let Some(opener) = literal(opener)
        && opener.len() == 1
        && opener.is_ascii()
        && let Node::SingleLoop {
            unit,
            min: 0,
            max: INFINITE,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        } = peel(tail)
    {
        let excluded = match unit {
            SingleUnit::Notone(character) if character.is_ascii() => Some(*character as u8),
            SingleUnit::Set(class)
                if class.negated && class.items.is_empty() && !class.has_ops() =>
            {
                None
            }
            _ => return None,
        };
        let ending = ending(&parts[index + 1])?;
        if !matches!(ending, FixedRouteEnding::End | FixedRouteEnding::EndZ) {
            return None;
        }
        return Some(FixedRouteCount {
            prefix,
            expanded: None,
            optional: None,
            optional_dot_tail: Some(FixedRouteOptionalDotTail {
                opener: opener.as_bytes()[0],
                excluded,
            }),
            field: None,
            endings: vec![ending],
        });
    }

    if let Node::SingleLoop {
        unit: SingleUnit::One(optional),
        min: 0,
        max: 1,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = peel(&parts[index])
        && optional.is_ascii()
        && index + 1 == parts.len()
    {
        return Some(FixedRouteCount {
            prefix,
            expanded: None,
            optional: Some(*optional as u8),
            optional_dot_tail: None,
            field: None,
            endings: Vec::new(),
        });
    }

    let Node::SingleLoop {
        unit: SingleUnit::Set(class),
        min: 1,
        max: INFINITE,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = peel(&parts[index])
    else {
        return None;
    };
    index += 1;

    let endings = if index == parts.len() {
        Vec::new()
    } else if index + 1 == parts.len() {
        match peel(&parts[index]) {
            Node::Alternate(branches) => branches.iter().map(ending).collect::<Option<Vec<_>>>()?,
            node => vec![ending(node)?],
        }
    } else {
        let suffix = Node::Concatenate(parts[index..].to_vec());
        vec![ending(&suffix)?]
    };
    if endings.iter().any(|ending| {
        match ending {
            FixedRouteEnding::Literal(suffix) => suffix.chars().next(),
            FixedRouteEnding::End | FixedRouteEnding::EndZ => None,
        }
        .is_some_and(|character| class.contains(character))
    }) {
        return None;
    }
    Some(FixedRouteCount {
        prefix,
        expanded: None,
        optional: None,
        optional_dot_tail: None,
        field: Some(class.clone()),
        endings,
    })
}

pub(super) fn fixed_prefix_tail_count(root: &Node) -> Option<FixedPrefixTailCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn literal(node: &Node) -> Option<String> {
        let (literal, false) = pure_literal(peel(node))? else {
            return None;
        };
        Some(literal)
    }

    fn optional_byte(node: &Node) -> Option<u8> {
        let Node::SingleLoop {
            unit: SingleUnit::One(character),
            min: 0,
            max: 1,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        } = peel(node)
        else {
            return None;
        };
        character.is_ascii().then_some(*character as u8)
    }

    fn tail_stop(node: &Node) -> Option<FixedPrefixTailStop> {
        let Node::SingleLoop {
            unit,
            min: 1,
            max: INFINITE,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        } = peel(node)
        else {
            return None;
        };
        match unit {
            SingleUnit::Notone(character) if character.is_ascii() => {
                Some(FixedPrefixTailStop::Excluded(*character as u8))
            }
            SingleUnit::Set(class)
                if !class.has_ops()
                    && matches!(
                        (class.negated, class.items.as_slice()),
                        (
                            false,
                            [ClassItem::Builtin(
                                Builtin::NotSpace | Builtin::PythonNotSpace
                            )]
                        ) | (
                            true,
                            [ClassItem::Builtin(Builtin::Space | Builtin::PythonSpace)]
                        )
                    ) =>
            {
                let builtin = match class.items.as_slice() {
                    [ClassItem::Builtin(Builtin::PythonNotSpace | Builtin::PythonSpace)] => {
                        Builtin::PythonSpace
                    }
                    _ => Builtin::Space,
                };
                Some(FixedPrefixTailStop::Whitespace(builtin))
            }
            _ => None,
        }
    }

    let Node::Concatenate(parts) = peel(root) else {
        return None;
    };
    let (tail, fixed) = parts.split_last()?;
    let stop = tail_stop(tail)?;
    let optional_index = fixed
        .iter()
        .enumerate()
        .filter_map(|(index, node)| optional_byte(node).map(|byte| (index, byte)))
        .collect::<Vec<_>>();
    let (optional_index, optional) = match optional_index.as_slice() {
        [] => (fixed.len(), None),
        [(index, byte)] => (*index, Some(*byte)),
        _ => return None,
    };
    let prefix = fixed[..optional_index]
        .iter()
        .map(literal)
        .collect::<Option<String>>()?;
    let suffix = fixed[optional_index + usize::from(optional.is_some())..]
        .iter()
        .map(literal)
        .collect::<Option<String>>()?;
    if prefix.len() < 4
        || optional.is_some_and(|byte| suffix.is_empty() || suffix.as_bytes()[0] == byte)
    {
        return None;
    }
    Some(FixedPrefixTailCount {
        prefix,
        optional,
        suffix,
        stop,
    })
}

pub(super) fn fixed_prefix_two_field_count(root: &Node) -> Option<FixedPrefixTwoFieldCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn literal(node: &Node) -> Option<String> {
        let (literal, false) = pure_literal(peel(node))? else {
            return None;
        };
        Some(literal)
    }

    fn field(node: &Node) -> Option<CharClass> {
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min: 1,
            max: INFINITE,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        } = peel(node)
        else {
            return None;
        };
        if class.negated
            || class.has_ops()
            || !class.contains('.')
            || !(0u8..=127)
                .all(|byte| class.contains(byte as char) == (byte.is_ascii_digit() || byte == b'.'))
            || !class
                .items
                .iter()
                .any(|item| matches!(item, ClassItem::Builtin(Builtin::Digit)))
        {
            return None;
        }
        Some(class.clone())
    }

    let Node::Concatenate(parts) = peel(root) else {
        return None;
    };
    let [opener, first, middle, second, suffix] = parts.as_slice() else {
        return None;
    };
    let opener = literal(opener)?;
    let middle = literal(middle)?;
    let suffix = literal(suffix)?;
    let class = field(first)?;
    if field(second)? != class
        || opener.len() < 4
        || middle.is_empty()
        || suffix.is_empty()
        || class.contains(middle.chars().next()?)
        || class.contains(suffix.chars().next()?)
    {
        return None;
    }
    Some(FixedPrefixTwoFieldCount {
        opener,
        middle,
        suffix,
        class,
    })
}

pub(super) fn folded_prefixed_ascii_tail_count(
    root: &Node,
) -> Option<FoldedPrefixedAsciiTailCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn whitespace_loop(node: &Node) -> bool {
        matches!(
            peel(node),
            Node::SingleLoop {
                unit: SingleUnit::Set(class),
                min: 1,
                max: INFINITE,
                ..
            } if !class.negated
                && !class.has_ops()
                && matches!(class.items.as_slice(), [ClassItem::Builtin(Builtin::Space)])
        )
    }

    let single;
    let raw_branches = match peel(root) {
        Node::Alternate(branches) => branches.as_slice(),
        node => {
            single = [node.clone()];
            &single
        }
    };
    let mut branches = Vec::new();
    for raw_branch in raw_branches {
        let nodes = match peel(raw_branch) {
            Node::Concatenate(nodes) => nodes.as_slice(),
            node => slice::from_ref(node),
        };
        let (tail, prefix_nodes) = nodes.split_last()?;
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min,
            max: INFINITE,
            ..
        } = peel(tail)
        else {
            return None;
        };
        if *min == 0 {
            return None;
        }
        let (prefix_nodes, whitespace) = prefix_nodes
            .split_last()
            .filter(|(last, _)| whitespace_loop(last))
            .map_or((prefix_nodes, false), |(_, prefix)| (prefix, true));
        if prefix_nodes.is_empty() {
            return None;
        }
        let mut prefixes = vec![(String::new(), false)];
        for node in prefix_nodes {
            let (variants, variants_folded) = as_pure_literal_set(peel(node))?.into_parts();
            let mut expanded = Vec::with_capacity(prefixes.len() * variants.len());
            for (prefix, prefix_folded) in prefixes {
                for variant in &variants {
                    let mut value = prefix.clone();
                    value.push_str(variant);
                    expanded.push((value, prefix_folded || variants_folded));
                }
            }
            prefixes = expanded;
        }
        let class_mask = (0u8..=127).fold(0u128, |mask, byte| {
            mask | (u128::from(class.contains(byte as char)) << byte)
        });
        let non_ascii_tail = if class.negated
            && class.ops.is_empty()
            && class.items.iter().all(|item| {
                matches!(item, ClassItem::Range(start, end) if start == end && start.is_ascii())
                    || matches!(item, ClassItem::Builtin(Builtin::Space))
            })
        {
            if class
                .items
                .iter()
                .any(|item| matches!(item, ClassItem::Builtin(Builtin::Space)))
            {
                1
            } else {
                2
            }
        } else if !class.negated
            && class.ops.is_empty()
            && class.items.iter().all(
                |item| matches!(item, ClassItem::Range(start, end) if start.is_ascii() && end.is_ascii()),
            )
        {
            0
        } else {
            3
        };
        for (mut prefix, folded) in prefixes {
            if !prefix.is_ascii() {
                continue;
            }
            if prefix.len() < 3
                || (!folded && prefix.bytes().any(|byte| byte.is_ascii_alphabetic()))
            {
                return None;
            }
            prefix.make_ascii_lowercase();
            branches.push(FoldedPrefixedAsciiTailBranch {
                prefix,
                whitespace,
                class_mask,
                non_ascii_tail,
                min: *min,
            });
        }
    }
    branches.sort_by(|left, right| left.prefix.cmp(&right.prefix));
    branches.dedup_by(|left, right| {
        left.prefix == right.prefix
            && left.whitespace == right.whitespace
            && left.class_mask == right.class_mask
            && left.non_ascii_tail == right.non_ascii_tail
            && left.min == right.min
    });
    if !(2..=8).contains(&branches.len()) {
        return None;
    }
    branches.sort_by_key(|branch| branch.prefix.as_bytes()[0].to_ascii_lowercase());
    Some(FoldedPrefixedAsciiTailCount { branches })
}

pub(super) fn folded_keyword_suffix_count(root: &Node) -> Option<FoldedKeywordSuffixCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn whitespace_loop(node: &Node) -> bool {
        matches!(
            peel(node),
            Node::SingleLoop {
                unit: SingleUnit::Set(class),
                min: 1,
                max: INFINITE,
                ..
            } if !class.negated
                && !class.has_ops()
                && matches!(class.items.as_slice(), [ClassItem::Builtin(Builtin::Space)])
        )
    }

    let Node::Concatenate(nodes) = peel(root) else {
        return None;
    };
    if nodes.len() < 5
        || !whitespace_loop(&nodes[0])
        || !matches!(
            peel(nodes.last()?),
            Node::Boundary(crate::ast::BoundaryKind::Boundary)
        )
    {
        return None;
    }
    let second_whitespace = nodes[1..nodes.len() - 2].iter().position(whitespace_loop)? + 1;
    let keyword_node = Node::Concatenate(nodes[1..second_whitespace].to_vec());
    let (keyword_variants, folded) = extract_lit_variants(&keyword_node)?.into_iter().fold(
        (Vec::new(), false),
        |(mut variants, folded), variant| {
            variants.push(variant.0);
            (variants, folded || variant.1)
        },
    );
    if !folded || keyword_variants.len() != 1 {
        return None;
    }
    let mut keyword = keyword_variants
        .into_iter()
        .next()?
        .into_iter()
        .collect::<String>();
    if !keyword.is_ascii() || keyword.len() < 3 {
        return None;
    }
    keyword.make_ascii_lowercase();

    let suffix_nodes = &nodes[second_whitespace + 1..nodes.len() - 1];
    let suffix_node = if let [node] = suffix_nodes {
        node.clone()
    } else {
        Node::Concatenate(suffix_nodes.to_vec())
    };
    let (suffixes, suffixes_folded) = as_pure_literal_set(&suffix_node)?.into_parts();
    if !suffixes_folded {
        return None;
    }
    let mut suffixes = suffixes
        .into_iter()
        .filter(|suffix| suffix.is_ascii() && !suffix.is_empty())
        .map(|mut suffix| {
            suffix.make_ascii_lowercase();
            suffix
        })
        .collect::<Vec<_>>();
    suffixes.dedup();
    if !(2..=32).contains(&suffixes.len()) {
        return None;
    }
    Some(FoldedKeywordSuffixCount { keyword, suffixes })
}

pub(super) fn folded_keyword_delimited_count(root: &Node) -> Option<FoldedKeywordDelimitedCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn whitespace_loop(node: &Node, min: u32) -> Option<Builtin> {
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min: found_min,
            max: INFINITE,
            ..
        } = peel(node)
        else {
            return None;
        };
        if *found_min != min || class.negated || class.has_ops() {
            return None;
        }
        let [
            ClassItem::Builtin(
                builtin @ (Builtin::Space | Builtin::AsciiSpace | Builtin::PythonSpace),
            ),
        ] = class.items.as_slice()
        else {
            return None;
        };
        Some(builtin.clone())
    }

    let Node::Concatenate(nodes) = peel(root) else {
        return None;
    };
    if nodes.len() < 6 {
        return None;
    }
    let leading_whitespace = whitespace_loop(&nodes[0], 1)?;
    let trailing_at = nodes.len() - 4;
    let trailing_whitespace = whitespace_loop(&nodes[trailing_at], 0)?;
    let Node::One(opener) = peel(&nodes[trailing_at + 1]) else {
        return None;
    };
    let Node::SingleLoop {
        unit: SingleUnit::Notone(excluded),
        min: 0,
        max: INFINITE,
        ..
    } = peel(&nodes[trailing_at + 2])
    else {
        return None;
    };
    let Node::One(closer) = peel(&nodes[trailing_at + 3]) else {
        return None;
    };
    if excluded != closer || !opener.is_ascii() || !closer.is_ascii() {
        return None;
    }

    let keyword_node = if trailing_at == 2 {
        nodes[1].clone()
    } else {
        Node::Concatenate(nodes[1..trailing_at].to_vec())
    };
    let variants = extract_lit_variants(&keyword_node)?;
    let [(characters, true)] = variants.as_slice() else {
        return None;
    };
    let mut keyword = characters.iter().collect::<String>();
    if keyword.len() < 3 || !keyword.is_ascii() {
        return None;
    }
    keyword.make_ascii_lowercase();
    Some(FoldedKeywordDelimitedCount {
        keyword,
        leading_whitespace,
        trailing_whitespace,
        opener: *opener as u8,
        closer: *closer as u8,
    })
}

pub(super) fn finite_keyword_phrase_count(root: &Node) -> Option<FiniteKeywordPhraseCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn whitespace(node: &Node) -> Option<Builtin> {
        match peel(node) {
            Node::SingleLoop {
                unit: SingleUnit::Set(class),
                min: 1,
                max: INFINITE,
                ..
            } if !class.negated
                && !class.has_ops()
                && matches!(
                    class.items.as_slice(),
                    [ClassItem::Builtin(
                        Builtin::Space | Builtin::AsciiSpace | Builtin::PythonSpace
                    )]
                ) =>
            {
                let [ClassItem::Builtin(builtin)] = class.items.as_slice() else {
                    unreachable!()
                };
                Some(builtin.clone())
            }
            _ => None,
        }
    }

    fn literals(node: &Node) -> Option<Vec<String>> {
        let (mut literals, false) = as_pure_literal_set(peel(node))?.into_parts() else {
            return None;
        };
        if !(1..=16).contains(&literals.len())
            || literals
                .iter()
                .any(|literal| literal.len() < 2 || !literal.is_ascii())
        {
            return None;
        }
        literals.dedup();
        Some(literals)
    }

    let Node::Concatenate(nodes) = peel(root) else {
        return None;
    };
    let mut at = 0;
    let boundary = match nodes.first().map(peel) {
        Some(Node::Boundary(kind)) => {
            at += 1;
            Some(*kind)
        }
        _ => None,
    };
    let first = literals(nodes.get(at)?)?;
    if first.len() < 2 {
        return None;
    }
    at += 1;
    let whitespace_kind = whitespace(nodes.get(at)?)?;
    at += 1;

    let mut optional = Vec::new();
    if let Some(Node::Loop {
        child,
        min: 0,
        max: 1,
        ..
    }) = nodes.get(at).map(peel)
    {
        let Node::Concatenate(optional_nodes) = peel(child) else {
            return None;
        };
        let [keywords, separator] = optional_nodes.as_slice() else {
            return None;
        };
        optional = literals(keywords)?;
        if whitespace(separator) != Some(whitespace_kind.clone()) {
            return None;
        }
        at += 1;
    }

    let mut middle = Vec::new();
    if nodes.len().saturating_sub(at) == 3
        && whitespace(&nodes[at + 1]) == Some(whitespace_kind.clone())
    {
        middle = literals(&nodes[at])?;
        at += 2;
    }
    if nodes.len().saturating_sub(at) != 1 {
        return None;
    }
    if !optional.is_empty() && optional.iter().any(|value| middle.contains(value)) {
        return None;
    }
    if !optional.is_empty() && middle.is_empty() {
        return None;
    }
    let final_atom = match peel(&nodes[at]) {
        Node::One(character) if character.is_ascii() => {
            FiniteKeywordPhraseFinal::Literal(character.to_string())
        }
        Node::Multi(literal) if literal.is_ascii() && !literal.is_empty() => {
            FiniteKeywordPhraseFinal::Literal(literal.clone())
        }
        Node::Set(class) if !class.negated && !class.has_ops() => {
            let mask = (0u8..=127).fold(0u128, |mask, byte| {
                mask | (u128::from(class.contains(char::from(byte))) << byte)
            });
            if mask == 0 {
                return None;
            }
            FiniteKeywordPhraseFinal::AsciiClass(mask)
        }
        _ => return None,
    };
    Some(FiniteKeywordPhraseCount {
        boundary,
        whitespace: whitespace_kind,
        first,
        optional,
        middle,
        final_atom,
    })
}

pub(super) fn branch_keyword_phrase_count(root: &Node) -> Option<BranchKeywordPhraseCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } => peel(child),
            _ => node,
        }
    }

    fn merge(
        left: Vec<Vec<KeywordPhrasePiecePlan>>,
        right: Vec<Vec<KeywordPhrasePiecePlan>>,
    ) -> Option<Vec<Vec<KeywordPhrasePiecePlan>>> {
        if left.len().checked_mul(right.len())? > 16 {
            return None;
        }
        let mut merged = Vec::with_capacity(left.len() * right.len());
        for prefix in left {
            for suffix in &right {
                let mut branch = Vec::with_capacity(prefix.len() + suffix.len());
                branch.extend(prefix.iter().map(Clone::clone));
                let suffix_at = if let (
                    Some(KeywordPhrasePiecePlan::Literals {
                        values: left,
                        case_insensitive: left_ci,
                    }),
                    Some(KeywordPhrasePiecePlan::Literals {
                        values: right,
                        case_insensitive: right_ci,
                    }),
                ) = (branch.last_mut(), suffix.first())
                    && left_ci == right_ci
                    && !left.iter().any(String::is_empty)
                    && !right.iter().any(String::is_empty)
                {
                    if left.len().checked_mul(right.len())? > 16 {
                        return None;
                    }
                    let mut combined = Vec::with_capacity(left.len() * right.len());
                    for left in left.iter() {
                        for right in right {
                            combined.push(format!("{left}{right}"));
                        }
                    }
                    *left = combined;
                    1
                } else {
                    0
                };
                branch.extend(suffix[suffix_at..].iter().map(Clone::clone));
                if branch.len() > 12 {
                    return None;
                }
                merged.push(branch);
            }
        }
        Some(merged)
    }

    fn unicode_folding_is_exact(node: &Node) -> bool {
        fn class_is_closed(class: &CharClass) -> bool {
            let Some(character) = set_as_case_fold(class) else {
                return true;
            };
            case_variants(character).all(|variant| {
                class.items.iter().any(|item| {
                    matches!(item, ClassItem::Range(lo, hi) if *lo <= variant && variant <= *hi)
                })
            })
        }
        match node {
            Node::Set(class)
            | Node::SingleLoop {
                unit: SingleUnit::Set(class),
                ..
            } => class_is_closed(class),
            Node::Capture { child, .. } | Node::Atomic(child) | Node::Loop { child, .. } => {
                unicode_folding_is_exact(child)
            }
            Node::Concatenate(children) | Node::Alternate(children) => {
                children.iter().all(unicode_folding_is_exact)
            }
            _ => true,
        }
    }

    fn phrase_literals(node: &Node) -> Option<(Vec<String>, bool)> {
        if let Some((literals, ci)) = as_pure_literal_set(node).map(RequiredLiteralSet::into_parts)
            && (!ci || unicode_folding_is_exact(node))
        {
            return Some((
                if ci {
                    compact_folded_literals(&literals)
                } else {
                    literals
                },
                ci,
            ));
        }
        match node {
            Node::Capture { child, .. } => phrase_literals(child),
            // An ASCII pair such as [Ss] is not the whole Unicode fold orbit.
            // Keep its exact spellings instead of widening the phrase scanner.
            Node::Set(class) if set_as_case_pair(class).is_some() => Some((
                class
                    .items
                    .iter()
                    .map(|item| match item {
                        ClassItem::Range(character, _) => character.to_string(),
                        _ => unreachable!("a case pair consists of singleton ranges"),
                    })
                    .collect(),
                false,
            )),
            Node::Alternate(branches) => {
                let mut literals = Vec::new();
                let mut sensitivity = None;
                for branch in branches {
                    let (branch_literals, ci) = phrase_literals(branch)?;
                    match sensitivity {
                        Some(found) if found != ci => return None,
                        None => sensitivity = Some(ci),
                        _ => {}
                    }
                    literals.extend(branch_literals);
                    if literals.len() > 16 {
                        return None;
                    }
                }
                Some((literals, sensitivity.unwrap_or(false)))
            }
            Node::Concatenate(children) => {
                let mut combined = vec![String::new()];
                let mut sensitivity = None;
                for child in children {
                    let (parts, ci) = phrase_literals(child)?;
                    match sensitivity {
                        Some(found) if found != ci => return None,
                        None => sensitivity = Some(ci),
                        _ => {}
                    }
                    if combined.len().checked_mul(parts.len())? > 16 {
                        return None;
                    }
                    let mut next = Vec::with_capacity(combined.len() * parts.len());
                    for prefix in &combined {
                        for suffix in &parts {
                            next.push(format!("{prefix}{suffix}"));
                        }
                    }
                    combined = next;
                }
                if sensitivity == Some(true) {
                    combined = compact_folded_literals(&combined);
                }
                Some((combined, sensitivity.unwrap_or(false)))
            }
            Node::Loop {
                child,
                min: 0,
                max: 1,
                kind: LoopKind::Greedy | LoopKind::Atomic,
            } => {
                let (mut literals, ci) = phrase_literals(peel(child))?;
                literals.push(String::new());
                Some((literals, ci))
            }
            Node::SingleLoop {
                unit,
                min: 0,
                max: 1,
                kind: LoopKind::Greedy | LoopKind::Atomic,
            } => {
                let unit = match unit {
                    SingleUnit::One(character) => Node::One(*character),
                    SingleUnit::Set(class) => Node::Set(class.clone()),
                    SingleUnit::Notone(_) => return None,
                };
                let (mut literals, ci) = phrase_literals(&unit)?;
                literals.push(String::new());
                Some((literals, ci))
            }
            _ => None,
        }
    }

    fn contains_optional_literal_loop(node: &Node) -> bool {
        match peel(node) {
            Node::Loop {
                child,
                min: 0,
                max: 1,
                kind: LoopKind::Greedy | LoopKind::Atomic,
            } => phrase_literals(peel(child)).is_some(),
            Node::SingleLoop {
                min: 0,
                max: 1,
                kind: LoopKind::Greedy | LoopKind::Atomic,
                ..
            } => true,
            Node::Concatenate(children) | Node::Alternate(children) => {
                children.iter().any(contains_optional_literal_loop)
            }
            _ => false,
        }
    }

    fn expand(
        node: &Node,
        whitespace: &mut Option<Builtin>,
        class: &mut Option<SingleUnit>,
        structured: &mut bool,
    ) -> Option<Vec<Vec<KeywordPhrasePiecePlan>>> {
        let node = peel(node);
        *structured |= contains_optional_literal_loop(node);
        if let Some((mut literals, ci)) = phrase_literals(node)
            && (1..=16).contains(&literals.len())
            && literals
                .iter()
                .all(|literal| !literal.is_empty() && (!ci || literal.is_ascii()))
        {
            literals.dedup();
            return Some(vec![vec![KeywordPhrasePiecePlan::Literals {
                values: literals,
                case_insensitive: ci,
            }]]);
        }
        if let Node::SingleLoop {
            unit,
            min: 0,
            max: 1,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        } = node
        {
            let unit = match unit {
                SingleUnit::One(character) => Node::One(*character),
                SingleUnit::Set(class) => Node::Set(class.clone()),
                SingleUnit::Notone(_) => return None,
            };
            if let Some((mut literals, ci)) = phrase_literals(&unit) {
                literals.push(String::new());
                return Some(vec![vec![KeywordPhrasePiecePlan::Literals {
                    values: literals,
                    case_insensitive: ci,
                }]]);
            }
        }
        if let Node::Loop {
            child,
            min: 0,
            max: 1,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        } = node
            && let Some((mut literals, ci)) = phrase_literals(peel(child))
        {
            literals.push(String::new());
            *structured = true;
            return Some(vec![vec![KeywordPhrasePiecePlan::Literals {
                values: literals,
                case_insensitive: ci,
            }]]);
        }
        match node {
            Node::Concatenate(children) => {
                let mut branches = vec![Vec::new()];
                for child in children {
                    let expanded = expand(child, whitespace, class, structured)?;
                    branches = merge(branches, expanded)?;
                }
                Some(branches)
            }
            Node::Alternate(children) => {
                let mut branches = Vec::new();
                for child in children {
                    let expanded = expand(child, whitespace, class, structured)?;
                    branches.extend(expanded);
                    if branches.len() > 16 {
                        return None;
                    }
                }
                Some(branches)
            }
            Node::SingleLoop {
                unit: SingleUnit::Set(found),
                min,
                max: INFINITE,
                ..
            } if *min <= 1
                && !found.negated
                && !found.has_ops()
                && matches!(
                    found.items.as_slice(),
                    [ClassItem::Builtin(
                        Builtin::Space | Builtin::AsciiSpace | Builtin::PythonSpace
                    )]
                ) =>
            {
                let [ClassItem::Builtin(found)] = found.items.as_slice() else {
                    unreachable!()
                };
                match whitespace {
                    Some(existing) if existing != found => return None,
                    None => *whitespace = Some(found.clone()),
                    _ => {}
                }
                *structured = true;
                Some(vec![vec![KeywordPhrasePiecePlan::Whitespace { min: *min }]])
            }
            Node::SingleLoop { unit, min, max, .. } if *min > 0 => {
                let SingleUnit::Set(found) = unit else {
                    return None;
                };
                if found.negated
                    || found.has_ops()
                    || !matches!(
                        found.items.as_slice(),
                        [ClassItem::Builtin(Builtin::Digit | Builtin::AsciiDigit)]
                    )
                {
                    return None;
                }
                match class {
                    Some(existing) if existing != unit => return None,
                    None => *class = Some(unit.clone()),
                    _ => {}
                }
                *structured = true;
                Some(vec![vec![KeywordPhrasePiecePlan::ClassRun {
                    min: *min,
                    max: *max,
                }]])
            }
            _ => None,
        }
    }

    let (body, start_boundary) = match peel(root) {
        Node::Concatenate(children)
            if matches!(children.first().map(peel), Some(Node::Boundary(_))) =>
        {
            let Node::Boundary(boundary) = peel(children.first()?) else {
                unreachable!()
            };
            let body = if children.len() == 2 {
                children[1].clone()
            } else {
                Node::Concatenate(children[1..].to_vec())
            };
            (body, Some(*boundary))
        }
        node => (node.clone(), None),
    };
    let (body, end_boundary) = match peel(&body) {
        Node::Concatenate(children)
            if matches!(children.last().map(peel), Some(Node::Boundary(_))) =>
        {
            let Node::Boundary(boundary) = peel(children.last()?) else {
                unreachable!()
            };
            (
                Node::Concatenate(children[..children.len() - 1].to_vec()),
                Some(*boundary),
            )
        }
        Node::Alternate(children) => {
            let mut stripped = Vec::with_capacity(children.len());
            let mut common = None;
            let mut valid = true;
            for child in children {
                let Node::Concatenate(parts) = peel(child) else {
                    valid = false;
                    break;
                };
                let Some(Node::Boundary(boundary)) = parts.last().map(peel) else {
                    valid = false;
                    break;
                };
                if common.is_some_and(|found| found != *boundary) {
                    valid = false;
                    break;
                }
                common = Some(*boundary);
                stripped.push(Node::Concatenate(parts[..parts.len() - 1].to_vec()));
            }
            if valid {
                (Node::Alternate(stripped), common)
            } else {
                (Node::Alternate(children.clone()), None)
            }
        }
        node => (node.clone(), None),
    };
    let mut whitespace = None;
    let mut class = None;
    let mut structured = false;
    let branches = expand(&body, &mut whitespace, &mut class, &mut structured)?;
    let branches = branches
        .into_iter()
        .map(|pieces| {
            matches!(
                pieces.first(),
                Some(KeywordPhrasePiecePlan::Literals { .. })
            )
            .then_some(KeywordPhraseBranchPlan { pieces })
        })
        .collect::<Option<Vec<_>>>()?;
    let mut first = Vec::new();
    let mut first_case_insensitive = None;
    for branch in &branches {
        let KeywordPhrasePiecePlan::Literals {
            values: literals,
            case_insensitive,
        } = &branch.pieces[0]
        else {
            unreachable!()
        };
        if first_case_insensitive.is_some_and(|found| found != *case_insensitive) {
            return None;
        }
        first_case_insensitive = Some(*case_insensitive);
        for literal in literals {
            if literal.is_empty() {
                return None;
            }
            if !first.contains(literal) {
                first.push(literal.clone());
            }
        }
        if structured {
            if branches.len() < 2 && first.len() < 2 {
                return None;
            }
        } else {
            let exact_boundary_literals = first_case_insensitive == Some(false)
                && start_boundary.is_some()
                && end_boundary.is_some()
                && first.len() >= 2;
            let folded_boundary_phrases = first_case_insensitive == Some(true)
                && start_boundary.is_some()
                && end_boundary.is_some()
                && first.len() >= 2
                && first.iter().any(|literal| literal.contains(' '));
            if !exact_boundary_literals && !folded_boundary_phrases {
                return None;
            }
        }
    }
    if first.iter().any(|literal| literal.len() == 1) {
        let short_pair = match branches.as_slice() {
            [branch] if start_boundary.is_none() && end_boundary.is_none() => {
                match branch.pieces.as_slice() {
                    [
                        KeywordPhrasePiecePlan::Literals { .. },
                        KeywordPhrasePiecePlan::Whitespace { min: 0 | 1 },
                        KeywordPhrasePiecePlan::Literals {
                            values,
                            case_insensitive: false,
                        },
                    ] => {
                        values.iter().all(|literal| {
                            !literal.is_empty()
                                && literal
                                    .bytes()
                                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
                        }) && !values.iter().enumerate().any(|(index, literal)| {
                            values[index + 1..].iter().any(|other| {
                                literal.starts_with(other.as_str())
                                    || other.starts_with(literal.as_str())
                            })
                        })
                    }
                    _ => false,
                }
            }
            _ => false,
        };
        if !short_pair
            || first_case_insensitive == Some(true)
            || first.iter().any(|literal| {
                literal.len() > 2
                    || !literal
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
            })
            || first.iter().enumerate().any(|(index, literal)| {
                first[index + 1..].iter().any(|other| {
                    literal.starts_with(other.as_str()) || other.starts_with(literal.as_str())
                })
            })
        {
            return None;
        }
    }
    Some(BranchKeywordPhraseCount {
        branches,
        first,
        first_case_insensitive: first_case_insensitive.unwrap_or(false),
        whitespace,
        class,
        start_boundary,
        end_boundary,
    })
}

pub(in crate::emit) fn repeated_delimited_core_count(
    root: &Node,
) -> Option<RepeatedDelimitedCoreCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn class_run(node: &Node) -> Option<(CharClass, u32, u32)> {
        match peel(node) {
            Node::SingleLoop {
                unit: SingleUnit::Set(class),
                min,
                max,
                kind: LoopKind::Greedy | LoopKind::Atomic,
            } => Some((class.clone(), *min, *max)),
            Node::Loop {
                child,
                min,
                max,
                kind: LoopKind::Greedy | LoopKind::Atomic,
                ..
            } => match peel(child) {
                Node::Set(class) => Some((class.clone(), *min, *max)),
                _ => None,
            },
            _ => None,
        }
    }

    fn ascii_mask(class: &CharClass) -> Option<u128> {
        if !class_ascii_membership_exact(class) {
            return None;
        }
        Some((0u8..128).fold(0u128, |mask, byte| {
            mask | (u128::from(class.contains(byte as char)) << byte)
        }))
    }

    let Node::Concatenate(parts) = peel(root) else {
        return None;
    };
    if parts.len() < 7 || (parts.len() + 1) % 4 != 0 {
        return None;
    }
    let segments = (parts.len() + 1) / 4;
    let Node::One(sep_ch) = peel(&parts[0]) else {
        return None;
    };
    if !sep_ch.is_ascii() {
        return None;
    }
    let sep = *sep_ch as u8;
    let (prefix, 0, INFINITE) = class_run(&parts[1])? else {
        return None;
    };
    let (core, core_min, INFINITE) = class_run(&parts[2])? else {
        return None;
    };
    if core_min == 0 {
        return None;
    }
    let (gap, 0, INFINITE) = class_run(&parts[3])? else {
        return None;
    };
    for segment in 1..segments {
        let base = segment * 4;
        if !matches!(peel(&parts[base]), Node::One(ch) if *ch == *sep_ch) {
            return None;
        }
        let (p, 0, INFINITE) = class_run(&parts[base + 1])? else {
            return None;
        };
        let (c, c_min, INFINITE) = class_run(&parts[base + 2])? else {
            return None;
        };
        if p != prefix || c != core || c_min != core_min {
            return None;
        }
        if segment + 1 < segments {
            let (g, 0, INFINITE) = class_run(&parts[base + 3])? else {
                return None;
            };
            if g != gap {
                return None;
            }
        }
    }
    let prefix_mask = ascii_mask(&prefix)?;
    let core_mask = ascii_mask(&core)?;
    let gap_mask = ascii_mask(&gap)?;
    if (core_mask >> sep) & 1 != 0 {
        return None;
    }
    if !crate::reduce::classes_disjoint(&prefix, &core)
        || !crate::reduce::classes_disjoint(&gap, &core)
    {
        return None;
    }
    Some(RepeatedDelimitedCoreCount {
        segments,
        sep,
        prefix_ascii_only: class_matches_no_non_ascii(&prefix),
        prefix,
        prefix_mask,
        core_ascii_only: class_matches_no_non_ascii(&core),
        core,
        core_mask,
        core_min,
        gap_ascii_only: class_matches_no_non_ascii(&gap),
        gap,
        gap_mask,
    })
}

pub(super) fn newline_candidate_count(root: &Node) -> Option<NewlineCandidateCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn literal(node: &Node) -> Option<String> {
        match peel(node) {
            Node::One(character) if character.is_ascii() => Some(character.to_string()),
            Node::Multi(literal) if literal.is_ascii() && !literal.is_empty() => {
                Some(literal.clone())
            }
            _ => None,
        }
    }

    fn builtin(node: &Node, accepted: &[Builtin]) -> Option<Builtin> {
        let Node::Set(class) = peel(node) else {
            return None;
        };
        let [ClassItem::Builtin(builtin)] = class.items.as_slice() else {
            return None;
        };
        (!class.negated && !class.has_ops() && accepted.contains(builtin)).then(|| builtin.clone())
    }

    let Node::Concatenate(nodes) = peel(root) else {
        return None;
    };
    if let [newline, repeated, class] = nodes.as_slice()
        && literal(newline).as_deref() == Some("\n")
        && let Node::SingleLoop {
            unit: SingleUnit::One(repeated),
            min,
            max,
            ..
        } = peel(repeated)
        && *min >= 1
        && *max != INFINITE
        && *max <= 32
        && repeated.is_ascii()
    {
        let class = builtin(
            class,
            &[Builtin::Space, Builtin::AsciiSpace, Builtin::PythonSpace],
        )?;
        let repeated_is_class = matches!(*repeated, ' ' | '\t' | '\n' | '\r' | '\u{0B}' | '\u{0C}');
        if repeated_is_class {
            return None;
        }
        return Some(NewlineCandidateCount::BoundedClass {
            repeated: *repeated as u8,
            min: *min,
            max: *max,
            class,
        });
    }
    let [
        Node::Anchor(crate::ast::AnchorKind::Bol),
        prefix,
        digits,
        suffix,
    ] = nodes.as_slice()
    else {
        return None;
    };
    let Node::SingleLoop {
        unit: SingleUnit::Set(class),
        min,
        max: INFINITE,
        ..
    } = peel(digits)
    else {
        return None;
    };
    if *min != 1 {
        return None;
    }
    let [ClassItem::Builtin(digits)] = class.items.as_slice() else {
        return None;
    };
    if class.negated || class.has_ops() || !matches!(digits, Builtin::Digit | Builtin::AsciiDigit) {
        return None;
    }
    let prefix = literal(prefix)?;
    let suffix = literal(suffix)?;
    if prefix.len() < 3
        || !suffix.ends_with('\n')
        || suffix.chars().next().is_some_and(|character| match digits {
            Builtin::Digit => character.is_numeric(),
            Builtin::AsciiDigit => character.is_ascii_digit(),
            _ => false,
        })
    {
        return None;
    }
    Some(NewlineCandidateCount::LinePrefixDigits {
        prefix,
        digits: digits.clone(),
        suffix,
    })
}

pub(super) fn anchored_segmented_path_count(root: &Node) -> Option<AnchoredSegmentedPathCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    let Node::Concatenate(parts) = peel(root) else {
        return None;
    };
    if !matches!(
        parts.first().map(peel),
        Some(Node::Anchor(AnchorKind::Beginning))
    ) {
        return None;
    }
    let end = match parts.last().map(peel)? {
        Node::Anchor(end @ (AnchorKind::End | AnchorKind::EndZ)) => *end,
        _ => return None,
    };

    let mut at = 1;
    let leading_separator = if let Some(Node::SingleLoop {
        unit: SingleUnit::One(separator),
        min: 0,
        max: 1,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    }) = parts.get(at).map(peel)
    {
        if !separator.is_ascii() {
            return None;
        }
        at += 1;
        Some(*separator as u8)
    } else {
        None
    };

    let Node::Loop {
        child,
        min: 0,
        max: INFINITE,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = parts.get(at).map(peel)?
    else {
        return None;
    };
    let Node::Concatenate(segment) = peel(child) else {
        return None;
    };
    let [run, separator] = segment.as_slice() else {
        return None;
    };
    let Node::SingleLoop {
        unit: SingleUnit::Set(segment_class),
        min: 1,
        max: INFINITE,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = peel(run)
    else {
        return None;
    };
    if segment_class.negated || segment_class.has_ops() {
        return None;
    }
    let Node::One(segment_separator) = peel(separator) else {
        return None;
    };
    if !segment_separator.is_ascii()
        || leading_separator.is_some_and(|leading| leading != *segment_separator as u8)
    {
        return None;
    }
    at += 1;

    if at + 1 != parts.len() - 1 {
        return None;
    }
    let (mut terminals, false) = as_pure_literal_set(peel(&parts[at]))?.into_parts() else {
        return None;
    };
    if !(2..=16).contains(&terminals.len())
        || terminals
            .iter()
            .any(|terminal| terminal.is_empty() || !terminal.is_ascii())
    {
        return None;
    }
    terminals.dedup();
    Some(AnchoredSegmentedPathCount {
        leading_separator,
        segment_separator: *segment_separator as u8,
        segment_class: segment_class.clone(),
        terminals,
        end,
    })
}

pub(super) fn anchored_greedy_path_count(root: &Node) -> Option<AnchoredGreedyPathCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn literal(node: &Node) -> Option<String> {
        let (literal, false) = pure_literal(peel(node))? else {
            return None;
        };
        (!literal.is_empty() && literal.is_ascii()).then_some(literal)
    }

    fn dot_star(node: &Node) -> bool {
        matches!(
            peel(node),
            Node::SingleLoop {
                unit: SingleUnit::Notone('\n'),
                min: 0,
                max: INFINITE,
                kind: LoopKind::Greedy | LoopKind::Atomic,
            }
        )
    }

    fn optional_byte(node: &Node) -> Option<u8> {
        let Node::SingleLoop {
            unit: SingleUnit::One(character),
            min: 0,
            max: 1,
            ..
        } = peel(node)
        else {
            return None;
        };
        character.is_ascii().then_some(*character as u8)
    }

    fn optional_tail(node: &Node) -> Option<u8> {
        let Node::Loop {
            child,
            min: 0,
            max: 1,
            ..
        } = peel(node)
        else {
            return None;
        };
        let Node::Concatenate(parts) = peel(child) else {
            return None;
        };
        let [marker, tail] = parts.as_slice() else {
            return None;
        };
        let marker = literal(marker)?;
        let [marker] = marker.as_bytes() else {
            return None;
        };
        dot_star(tail).then_some(*marker)
    }

    fn literal_nodes(nodes: &[Node]) -> Option<String> {
        let mut result = String::new();
        for node in nodes {
            result.push_str(&literal(node)?);
        }
        Some(result)
    }

    fn fixed_line_pattern(nodes: &[Node]) -> Option<(Vec<i16>, String)> {
        let mut pattern = Vec::new();
        let mut probe = String::new();
        let mut collecting_probe = true;
        for node in nodes {
            match peel(node) {
                Node::One(character) if character.is_ascii() => {
                    pattern.push(*character as i16);
                    if collecting_probe {
                        probe.push(*character);
                    }
                }
                Node::Multi(text) if text.is_ascii() => {
                    pattern.extend(text.bytes().map(i16::from));
                    if collecting_probe {
                        probe.push_str(text);
                    }
                }
                Node::Notone('\n') => {
                    pattern.push(-1);
                    collecting_probe = false;
                }
                _ => return None,
            }
        }
        (!pattern.is_empty() && probe.len() >= 3).then_some((pattern, probe))
    }

    let Node::Concatenate(nodes) = peel(root) else {
        return None;
    };
    if let [
        prefix,
        middle,
        tail,
        Node::Anchor(end @ (AnchorKind::End | AnchorKind::EndZ)),
    ] = nodes.as_slice()
        && let Node::Concatenate(prefix) = peel(prefix)
        && let Some(greedy_at) = prefix.iter().position(dot_star)
        && !prefix[greedy_at + 1..].iter().any(dot_star)
        && dot_star(tail)
    {
        let (opener, opener_probe) = fixed_line_pattern(&prefix[..greedy_at])?;
        let suffix = literal_nodes(&prefix[greedy_at + 1..])?;
        return Some(AnchoredGreedyPathCount {
            opener,
            opener_probe,
            middle: format!("{suffix}{}", literal(middle)?),
            optional_byte: None,
            optional_tail_marker: None,
            trailing_any: true,
            end: *end,
        });
    }
    if let [
        prefix,
        middle,
        optional,
        query,
        Node::Anchor(end @ (AnchorKind::End | AnchorKind::EndZ)),
    ] = nodes.as_slice()
        && dot_star(prefix)
    {
        return Some(AnchoredGreedyPathCount {
            opener: Vec::new(),
            opener_probe: String::new(),
            middle: literal(middle)?,
            optional_byte: Some(optional_byte(optional)?),
            optional_tail_marker: Some(optional_tail(query)?),
            trailing_any: false,
            end: *end,
        });
    }
    None
}

pub(super) fn anchored_field_validator_count(root: &Node) -> Option<AnchoredFieldValidatorCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn literal(node: &Node) -> Option<String> {
        match peel(node) {
            Node::One(character) if character.is_ascii() => Some(character.to_string()),
            Node::Multi(literal) if literal.is_ascii() && !literal.is_empty() => {
                Some(literal.clone())
            }
            _ => None,
        }
    }

    fn class(node: &Node) -> Option<CharClass> {
        let Node::Set(class) = peel(node) else {
            return None;
        };
        (!class.negated && !class.has_ops()).then(|| class.clone())
    }

    fn class_loop(node: &Node, min: u32, max: u32) -> Option<CharClass> {
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min: actual_min,
            max: actual_max,
            ..
        } = peel(node)
        else {
            return None;
        };
        (*actual_min == min && *actual_max == max && !class.negated && !class.has_ops())
            .then(|| class.clone())
    }

    fn any_class_loop(node: &Node, min: u32, max: u32) -> Option<CharClass> {
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min: actual_min,
            max: actual_max,
            ..
        } = peel(node)
        else {
            return None;
        };
        (*actual_min == min && *actual_max == max && !class.has_ops()).then(|| class.clone())
    }

    fn dot_loop(node: &Node, min: u32) -> bool {
        matches!(
            peel(node),
            Node::SingleLoop {
                unit: SingleUnit::Notone('\n'),
                min: actual_min,
                max: INFINITE,
                ..
            } if *actual_min == min
        )
    }

    fn optional_class(node: &Node) -> Option<CharClass> {
        class_loop(node, 0, 1)
    }

    fn builtin(class: &CharClass) -> Option<&Builtin> {
        let [ClassItem::Builtin(builtin)] = class.items.as_slice() else {
            return None;
        };
        (!class.negated && !class.has_ops()).then_some(builtin)
    }

    fn disjoint(left: &CharClass, right: &CharClass) -> bool {
        crate::reduce::classes_disjoint(left, right)
            || matches!(
                (builtin(left), builtin(right)),
                (
                    Some(
                        Builtin::Word
                            | Builtin::PythonWord
                            | Builtin::DotNetWord
                            | Builtin::NotSpace
                            | Builtin::PythonNotSpace
                            | Builtin::AsciiNotSpace
                            | Builtin::Digit
                            | Builtin::AsciiDigit
                    ),
                    Some(Builtin::Space | Builtin::PythonSpace | Builtin::AsciiSpace)
                ) | (
                    Some(Builtin::Space | Builtin::PythonSpace | Builtin::AsciiSpace),
                    Some(Builtin::Word | Builtin::PythonWord | Builtin::DotNetWord)
                )
            )
    }

    fn field_disjoint(field: &CharClass, whitespace: &CharClass) -> bool {
        disjoint(field, whitespace)
            || (field.negated
                && !whitespace.negated
                && !field.has_ops()
                && !whitespace.has_ops()
                && field.items == whitespace.items)
            || (!field.negated
                && !field.has_ops()
                && field.items.iter().all(|item| match item {
                    ClassItem::Builtin(
                        Builtin::Digit
                        | Builtin::AsciiDigit
                        | Builtin::Word
                        | Builtin::AsciiWord
                        | Builtin::PythonWord
                        | Builtin::DotNetWord,
                    ) => true,
                    ClassItem::Builtin(
                        Builtin::NotSpace | Builtin::AsciiNotSpace | Builtin::PythonNotSpace,
                    ) => true,
                    ClassItem::Range(lo, hi) if lo.is_ascii() && hi.is_ascii() => {
                        (*lo as u8..=*hi as u8).all(|byte| !whitespace.contains(byte as char))
                    }
                    _ => false,
                }))
    }

    fn literals(node: &Node, output: &mut Vec<String>) -> Option<()> {
        match peel(node) {
            Node::One(character) if character.is_ascii() => {
                output.push(character.to_string());
            }
            Node::Multi(literal) if literal.is_ascii() && !literal.is_empty() => {
                output.push(literal.clone());
            }
            Node::Set(class) if !class.negated && !class.has_ops() => {
                for item in &class.items {
                    let ClassItem::Range(lo, hi) = item else {
                        return None;
                    };
                    if !lo.is_ascii() || !hi.is_ascii() {
                        return None;
                    }
                    for byte in (*lo as u8)..=(*hi as u8) {
                        output.push((byte as char).to_string());
                    }
                }
            }
            Node::Alternate(branches) => {
                for branch in branches {
                    literals(branch, output)?;
                }
            }
            _ => return None,
        }
        (output.len() <= 16).then_some(())
    }

    let Node::Concatenate(nodes) = peel(root) else {
        return None;
    };

    if nodes.len() >= 5
        && matches!(nodes.first(), Some(Node::Anchor(AnchorKind::Beginning)))
        && let Some(Node::Anchor(end_anchor @ (AnchorKind::End | AnchorKind::EndZ))) = nodes.last()
        && let Some(whitespace) = any_class_loop(&nodes[1], 0, INFINITE)
        && matches!(
            builtin(&whitespace),
            Some(Builtin::Space | Builtin::PythonSpace | Builtin::AsciiSpace)
        )
    {
        let mut at = 2;
        let mut greedy_prefix = false;
        if matches!(
            peel(&nodes[at]),
            Node::SingleLoop {
                unit: SingleUnit::Notone('\n'),
                min: 0,
                max: INFINITE,
                ..
            }
        ) && nodes
            .get(at + 1)
            .and_then(|node| any_class_loop(node, 1, INFINITE))
            .as_ref()
            == Some(&whitespace)
        {
            greedy_prefix = true;
            at += 2;
        }

        let mut fields_end = nodes.len() - 1;
        let trailing_whitespace = fields_end > at
            && any_class_loop(&nodes[fields_end - 1], 0, INFINITE).as_ref() == Some(&whitespace);
        if trailing_whitespace {
            fields_end -= 1;
        }

        let mut fields = Vec::new();
        let mut valid = at < fields_end;
        while valid && at < fields_end {
            let field = if let Some(literal) = literal(&nodes[at]) {
                literal
                    .chars()
                    .all(|character| !whitespace.contains(character))
                    .then_some(AnchoredWhitespaceFieldPlan::Literal(literal))
            } else if let Some(class) = any_class_loop(&nodes[at], 1, INFINITE) {
                field_disjoint(&class, &whitespace)
                    .then_some(AnchoredWhitespaceFieldPlan::Run(class))
            } else if let Node::SingleLoop {
                unit: SingleUnit::Notone(excluded),
                min: 1,
                max: INFINITE,
                ..
            } = peel(&nodes[at])
            {
                excluded
                    .is_ascii()
                    .then_some(AnchoredWhitespaceFieldPlan::DotTail(*excluded as u8))
            } else {
                None
            };
            let Some(field) = field else {
                valid = false;
                break;
            };
            fields.push(field);
            at += 1;
            if at < fields_end {
                if any_class_loop(&nodes[at], 1, INFINITE).as_ref() != Some(&whitespace) {
                    valid = false;
                    break;
                }
                at += 1;
            }
        }
        if valid
            && at == fields_end
            && fields.len() >= 2
            && fields[..fields.len().saturating_sub(1)]
                .iter()
                .all(|field| !matches!(field, AnchoredWhitespaceFieldPlan::DotTail(_)))
            && (!greedy_prefix
                || fields
                    .iter()
                    .all(|field| !matches!(field, AnchoredWhitespaceFieldPlan::DotTail(_))))
        {
            return Some(AnchoredFieldValidatorCount::WhitespaceRecord {
                whitespace,
                fields,
                greedy_prefix,
                trailing_whitespace,
                end_anchor: *end_anchor,
            });
        }
    }

    if let [
        Node::Anchor(AnchorKind::Beginning),
        identifiers,
        whitespace0,
        keyword,
        whitespace1,
        tail,
        Node::Anchor(end_anchor @ (AnchorKind::End | AnchorKind::EndZ)),
    ] = nodes.as_slice()
    {
        let Node::Concatenate(identifier_parts) = peel(identifiers) else {
            return None;
        };
        let [first, rest, additional] = identifier_parts.as_slice() else {
            return None;
        };
        let first = class(first)?;
        let rest = class_loop(rest, 0, INFINITE)?;
        let Node::Loop {
            child: additional,
            min: 0,
            max: INFINITE,
            ..
        } = peel(additional)
        else {
            return None;
        };
        let Node::Concatenate(additional) = peel(additional) else {
            return None;
        };
        let [list_ws0, separator, list_ws1, list_first, list_rest] = additional.as_slice() else {
            return None;
        };
        let whitespace = class_loop(whitespace0, 1, INFINITE)?;
        if class_loop(whitespace1, 1, INFINITE)? != whitespace
            || class_loop(list_ws0, 0, INFINITE)? != whitespace
            || class_loop(list_ws1, 0, INFINITE)? != whitespace
            || class(list_first)? != first
            || class_loop(list_rest, 0, INFINITE)? != rest
            || !dot_loop(tail, 1)
        {
            return None;
        }
        let separator = literal(separator)?;
        let [separator] = separator.as_bytes() else {
            return None;
        };
        let keyword = literal(keyword)?;
        if keyword.len() < 2
            || !disjoint(&first, &whitespace)
            || !disjoint(&rest, &whitespace)
            || rest.contains(*separator as char)
            || whitespace.contains(*separator as char)
            || keyword
                .chars()
                .any(|character| whitespace.contains(character))
        {
            return None;
        }
        return Some(AnchoredFieldValidatorCount::IdentifierList {
            first,
            rest,
            whitespace,
            separator: *separator,
            keyword,
            end_anchor: *end_anchor,
        });
    }

    let [
        Node::Anchor(AnchorKind::Beginning),
        leading_ws,
        optional_prefix,
        open_quote,
        identifier,
        close_quote,
        separator_ws,
        separators,
        tail_ws,
        tail,
        Node::Anchor(end_anchor @ (AnchorKind::End | AnchorKind::EndZ)),
    ] = nodes.as_slice()
    else {
        return None;
    };
    let whitespace = class_loop(leading_ws, 0, INFINITE)?;
    if class_loop(separator_ws, 0, INFINITE)? != whitespace
        || class_loop(tail_ws, 0, INFINITE)? != whitespace
        || !dot_loop(tail, 0)
    {
        return None;
    }
    let Node::Loop {
        child: optional_prefix,
        min: 0,
        max: 1,
        ..
    } = peel(optional_prefix)
    else {
        return None;
    };
    let Node::Concatenate(optional_parts) = peel(optional_prefix) else {
        return None;
    };
    let [prefix, prefix_ws, marker, marker_ws] = optional_parts.as_slice() else {
        return None;
    };
    if class_loop(prefix_ws, 0, INFINITE)? != whitespace
        || class_loop(marker_ws, 0, INFINITE)? != whitespace
    {
        return None;
    }
    let optional_prefix = literal(prefix)?;
    let optional_marker = literal(marker)?;

    let open_quote = optional_class(open_quote)?;
    let close_quote = optional_class(close_quote)?;
    if open_quote != close_quote {
        return None;
    }
    let quote_mask = ascii_bitmap(&open_quote)?;
    let quotes: Vec<u8> = (0..128)
        .filter(|byte| quote_mask & (1u128 << byte) != 0)
        .collect();
    if quotes.is_empty() || quotes.len() > 4 {
        return None;
    }

    let Node::Concatenate(identifier) = peel(identifier) else {
        return None;
    };
    let [first, rest] = identifier.as_slice() else {
        return None;
    };
    let first = class(first)?;
    let rest = class_loop(rest, 0, INFINITE)?;
    let mut separators_out = Vec::new();
    literals(separators, &mut separators_out)?;
    if separators_out.len() < 2
        || separators_out
            .iter()
            .any(|separator| separator.is_empty() || separator.len() > 4)
        || !disjoint(&first, &whitespace)
        || !disjoint(&rest, &whitespace)
        || quotes.iter().any(|quote| {
            first.contains(*quote as char)
                || rest.contains(*quote as char)
                || whitespace.contains(*quote as char)
        })
        || separators_out.iter().any(|separator| {
            let lead = separator.as_bytes()[0] as char;
            rest.contains(lead) || whitespace.contains(lead)
        })
    {
        return None;
    }
    Some(AnchoredFieldValidatorCount::OptionalAssignment {
        whitespace,
        optional_prefix,
        optional_marker,
        quotes,
        first,
        rest,
        separators: separators_out,
        end_anchor: *end_anchor,
    })
}

pub(super) fn paired_block_delimiter_count(root: &Node) -> Option<PairedBlockDelimiterCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn folded_literal(nodes: &[Node]) -> Option<String> {
        fn folded_character(class: &CharClass) -> Option<char> {
            if class.negated || class.has_ops() {
                return None;
            }
            let mut actual = Vec::new();
            for item in &class.items {
                let ClassItem::Range(lo, hi) = item else {
                    return None;
                };
                if lo != hi {
                    return None;
                }
                actual.push(*lo);
            }
            actual.sort_unstable();
            for lower in 'a'..='z' {
                let mut expected = vec![lower, lower.to_ascii_uppercase()];
                if lower == 's' {
                    expected.push('ſ');
                } else if lower == 'k' {
                    expected.push('\u{212a}');
                }
                expected.sort_unstable();
                if actual == expected {
                    return Some(lower);
                }
            }
            None
        }

        let mut literal = String::new();
        let mut folded = false;
        for node in nodes {
            match peel(node) {
                Node::One(character)
                    if character.is_ascii() && !character.is_ascii_alphabetic() =>
                {
                    literal.push(*character);
                }
                Node::Multi(part)
                    if part.is_ascii() && !part.bytes().any(|byte| byte.is_ascii_alphabetic()) =>
                {
                    literal.push_str(part);
                }
                Node::Set(class) => {
                    literal.push(folded_character(class)?);
                    folded = true;
                }
                _ => return None,
            }
        }
        (folded && !literal.is_empty()).then_some(literal)
    }

    fn marker(prefix: &str) -> Option<Vec<u8>> {
        let marker: Vec<u8> = prefix
            .bytes()
            .take_while(|byte| byte.is_ascii() && !byte.is_ascii_alphabetic())
            .collect();
        (marker.len() >= 2).then_some(marker)
    }

    fn label_loop(node: &Node) -> Option<CharClass> {
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min: 0,
            max: INFINITE,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        } = peel(node)
        else {
            return None;
        };
        (!class.has_ops()).then(|| class.clone())
    }

    fn any_lazy_loop(node: &Node) -> bool {
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min: 0,
            max: INFINITE,
            kind: LoopKind::Lazy,
        } = peel(node)
        else {
            return false;
        };
        !class.negated
            && !class.has_ops()
            && matches!(
                class.items.as_slice(),
                [ClassItem::Range('\0', '\u{10ffff}')]
                    | [
                        ClassItem::Range('\0', '\u{d7ff}'),
                        ClassItem::Range('\u{e000}', '\u{10ffff}')
                    ]
            )
    }

    let Node::Concatenate(nodes) = peel(root) else {
        return None;
    };
    let loops: Vec<usize> = nodes
        .iter()
        .enumerate()
        .filter_map(|(index, node)| matches!(peel(node), Node::SingleLoop { .. }).then_some(index))
        .collect();
    let [begin_label, body, end_label] = loops.as_slice() else {
        return None;
    };
    let begin_class = label_loop(&nodes[*begin_label])?;
    let end_class = label_loop(&nodes[*end_label])?;
    if begin_class != end_class || !any_lazy_loop(&nodes[*body]) {
        return None;
    }
    let begin_prefix = folded_literal(&nodes[..*begin_label])?;
    let begin_suffix = folded_literal(&nodes[*begin_label + 1..*body])?;
    let end_prefix = folded_literal(&nodes[*body + 1..*end_label])?;
    let end_suffix = folded_literal(&nodes[*end_label + 1..])?;
    if begin_prefix.len() < 4
        || begin_suffix.len() < 4
        || end_prefix.len() < 4
        || end_suffix.len() < 4
    {
        return None;
    }
    Some(PairedBlockDelimiterCount {
        begin_marker: marker(&begin_prefix)?,
        end_marker: marker(&end_prefix)?,
        begin_prefix,
        begin_suffix,
        end_prefix,
        end_suffix,
        label: begin_class,
    })
}

pub(super) fn paired_tag_count(root: &Node) -> Option<PairedTagCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn literal(node: &Node, expected: &[u8]) -> bool {
        match peel(node) {
            Node::One(character) => character.is_ascii() && expected == [*character as u8],
            Node::Multi(text) => text.as_bytes() == expected,
            _ => false,
        }
    }

    fn namespace(node: &Node) -> Option<CharClass> {
        let Node::Loop {
            child,
            min: 0,
            max: 1,
            ..
        } = peel(node)
        else {
            return None;
        };
        let Node::Concatenate(parts) = peel(child) else {
            return None;
        };
        let [run, colon] = parts.as_slice() else {
            return None;
        };
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min: 1,
            max: INFINITE,
            ..
        } = peel(run)
        else {
            return None;
        };
        literal(colon, b":").then(|| class.clone())
    }

    fn attribute_whitespace(node: &Node) -> Option<CharClass> {
        let Node::Loop {
            child,
            min: 0,
            max: 1,
            ..
        } = peel(node)
        else {
            return None;
        };
        let Node::Concatenate(parts) = peel(child) else {
            return None;
        };
        let [space, tail] = parts.as_slice() else {
            return None;
        };
        let Node::Set(whitespace) = peel(space) else {
            return None;
        };
        let Node::SingleLoop {
            unit: SingleUnit::Notone('>'),
            min: 0,
            max: INFINITE,
            ..
        } = peel(tail)
        else {
            return None;
        };
        Some(whitespace.clone())
    }

    fn any_lazy(node: &Node) -> bool {
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min: 0,
            max: INFINITE,
            kind: LoopKind::Lazy,
        } = peel(node)
        else {
            return false;
        };
        class_is_universal(class)
    }

    fn tags(node: &Node, trailing: &[u8]) -> Option<Vec<Vec<u8>>> {
        fn expand(node: &Node) -> Option<Vec<Vec<u8>>> {
            match peel(node) {
                Node::One(character) if character.is_ascii() => Some(vec![vec![*character as u8]]),
                Node::Multi(text) if text.is_ascii() => Some(vec![text.as_bytes().to_vec()]),
                Node::Alternate(branches) => {
                    let mut variants = Vec::new();
                    for branch in branches {
                        variants.extend(expand(branch)?);
                        if variants.len() > 16 {
                            return None;
                        }
                    }
                    Some(variants)
                }
                Node::Concatenate(parts) => {
                    let mut variants = vec![Vec::new()];
                    for part in parts {
                        let suffixes = expand(part)?;
                        let mut combined = Vec::new();
                        for prefix in &variants {
                            for suffix in &suffixes {
                                let mut variant = prefix.clone();
                                variant.extend_from_slice(suffix);
                                combined.push(variant);
                                if combined.len() > 16 {
                                    return None;
                                }
                            }
                        }
                        variants = combined;
                    }
                    Some(variants)
                }
                Node::Loop {
                    child,
                    min: 0,
                    max: 1,
                    kind,
                } => {
                    let mut variants = expand(child)?;
                    if matches!(kind, LoopKind::Lazy) {
                        variants.insert(0, Vec::new());
                    } else {
                        variants.push(Vec::new());
                    }
                    Some(variants)
                }
                _ => None,
            }
        }

        let variants = expand(node)?;
        let mut tags = Vec::with_capacity(variants.len());
        for bytes in variants {
            let tag = bytes.strip_suffix(trailing)?;
            if tag.is_empty() || !tag.is_ascii() {
                return None;
            }
            tags.push(tag.to_vec());
        }
        (tags.len() <= 16).then_some(tags)
    }

    let Node::Concatenate(nodes) = peel(root) else {
        return None;
    };
    let body = nodes.iter().position(any_lazy)?;
    let [open, open_namespace, open_tags, attributes, open_end] = &nodes[..body] else {
        return None;
    };
    if !literal(open, b"<") || !literal(open_end, b">") {
        return None;
    }
    let open_namespace = namespace(open_namespace)?;
    let whitespace = attribute_whitespace(attributes)?;
    let open_tags = tags(open_tags, b"")?;

    let closing = &nodes[body + 1..];
    let [close, close_namespace, close_tail @ ..] = closing else {
        return None;
    };
    if !literal(close, b"</") || close_tail.is_empty() {
        return None;
    }
    let close_namespace = namespace(close_namespace)?;
    let close_tail = if close_tail.len() == 1 {
        close_tail[0].clone()
    } else {
        Node::Concatenate(close_tail.to_vec())
    };
    let close_tags = tags(&close_tail, b">")?;
    if open_namespace.contains(':')
        || close_namespace.contains(':')
        || whitespace.contains('>')
        || open_tags
            .iter()
            .chain(&close_tags)
            .flatten()
            .any(|byte| matches!(byte, b'<' | b'>' | b':') || byte.is_ascii_whitespace())
    {
        return None;
    }
    Some(PairedTagCount {
        open_namespace,
        close_namespace,
        whitespace,
        open_tags,
        close_tags,
    })
}

pub(super) fn markup_lazy_block_count(root: &Node) -> Option<MarkupLazyBlockCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn literal(node: &Node) -> Option<Vec<u8>> {
        match peel(node) {
            Node::One(character) if character.is_ascii() => Some(vec![*character as u8]),
            Node::Multi(text) if text.is_ascii() && !text.is_empty() => {
                Some(text.as_bytes().to_vec())
            }
            _ => None,
        }
    }

    fn whitespace_run(node: &Node) -> Option<(CharClass, u32)> {
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min,
            max: INFINITE,
            ..
        } = peel(node)
        else {
            return None;
        };
        matches!(
            class.items.as_slice(),
            [ClassItem::Builtin(
                Builtin::Space | Builtin::AsciiSpace | Builtin::PythonSpace
            )]
        )
        .then(|| (class.clone(), *min))
    }

    fn any_lazy(node: &Node) -> bool {
        matches!(
            peel(node),
            Node::SingleLoop {
                unit: SingleUnit::Set(class),
                min: 0,
                max: INFINITE,
                kind: LoopKind::Lazy,
            } if class_is_universal(class)
        )
    }

    let Node::Concatenate(nodes) = peel(root) else {
        return None;
    };
    let [
        open,
        alternatives,
        open_end,
        gap,
        inner_open,
        body,
        inner_close,
    ] = nodes.as_slice()
    else {
        return None;
    };
    if literal(open).as_deref() != Some(b"<")
        || literal(open_end).as_deref() != Some(b">")
        || !any_lazy(body)
    {
        return None;
    }
    let (whitespace, gap_min) = whitespace_run(gap)?;
    if gap_min != 0 {
        return None;
    }
    let inner_open = literal(inner_open)?;
    let inner_close = literal(inner_close)?;
    if inner_open.len() < 2 || inner_close.len() < 2 {
        return None;
    }
    let raw_branches = match peel(alternatives) {
        Node::Alternate(branches) => branches.as_slice(),
        branch => slice::from_ref(branch),
    };
    if !(1..=8).contains(&raw_branches.len()) {
        return None;
    }
    let mut branches = Vec::with_capacity(raw_branches.len());
    for branch in raw_branches {
        let parts = match peel(branch) {
            Node::Concatenate(parts) => parts.as_slice(),
            part => slice::from_ref(part),
        };
        let mut pieces = Vec::with_capacity(parts.len());
        for part in parts {
            if let Some(literal) = literal(part) {
                if literal.iter().all(u8::is_ascii_whitespace)
                    || whitespace.contains(literal[0] as char)
                {
                    return None;
                }
                pieces.push(MarkupOpenerPiecePlan::Literal(literal));
            } else {
                let (class, min) = whitespace_run(part)?;
                if class != whitespace {
                    return None;
                }
                pieces.push(MarkupOpenerPiecePlan::Whitespace { min });
            }
        }
        if !matches!(pieces.first(), Some(MarkupOpenerPiecePlan::Literal(_))) {
            return None;
        }
        branches.push(pieces);
    }
    Some(MarkupLazyBlockCount {
        branches,
        whitespace,
        inner_open,
        inner_close,
    })
}

pub(super) fn markup_excluded_fields_count(root: &Node) -> Option<MarkupExcludedFieldsCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn byte(node: &Node) -> Option<u8> {
        let Node::One(character) = peel(node) else {
            return None;
        };
        character.is_ascii().then_some(*character as u8)
    }

    fn whitespace_run(node: &Node) -> Option<CharClass> {
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min: 0,
            max: INFINITE,
            ..
        } = peel(node)
        else {
            return None;
        };
        Some(class.clone())
    }

    fn excluded(node: &Node, kind: LoopKind) -> Option<(Vec<u8>, u32, u32)> {
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min,
            max,
            kind: actual_kind,
        } = peel(node)
        else {
            return None;
        };
        if *actual_kind != kind || !class.negated || class.has_ops() {
            return None;
        }
        let mut excluded = class
            .items
            .iter()
            .map(|item| match item {
                ClassItem::Range(start, end) if start == end && start.is_ascii() => {
                    Some(*start as u8)
                }
                _ => None,
            })
            .collect::<Option<Vec<_>>>()?;
        excluded.sort_unstable();
        excluded.dedup();
        (!excluded.is_empty()).then_some((excluded, *min, *max))
    }

    let Node::Concatenate(nodes) = peel(root) else {
        return None;
    };
    let [
        opener,
        leading_space,
        first,
        separator,
        separator_space,
        inner_open,
        inner_body,
        inner_close,
        second_leading_space,
        second,
        second_trailing_space,
        final_open,
    ] = nodes.as_slice()
    else {
        return None;
    };
    let whitespace = whitespace_run(leading_space)?;
    if whitespace_run(separator_space)? != whitespace
        || whitespace_run(second_leading_space)? != whitespace
        || whitespace_run(second_trailing_space)? != whitespace
    {
        return None;
    }
    let (first_excluded, first_min, first_max) = excluded(first, LoopKind::Greedy)?;
    let (second_excluded, second_min, second_max) = excluded(second, LoopKind::Lazy)?;
    let inner_close = byte(inner_close)?;
    let Node::SingleLoop {
        unit: SingleUnit::Notone(excluded),
        min: 0,
        max: INFINITE,
        ..
    } = peel(inner_body)
    else {
        return None;
    };
    let separator = byte(separator)?;
    let final_open = byte(final_open)?;
    if !excluded.is_ascii()
        || *excluded as u8 != inner_close
        || !first_excluded.contains(&separator)
        || !second_excluded.contains(&final_open)
        || first_min == 0
        || first_max == INFINITE
        || second_min == 0
        || second_max == INFINITE
    {
        return None;
    }
    Some(MarkupExcludedFieldsCount {
        whitespace,
        opener: byte(opener)?,
        first_excluded,
        first_min,
        first_max,
        separator,
        inner_open: byte(inner_open)?,
        inner_close,
        second_excluded,
        second_min,
        second_max,
        final_open,
    })
}

pub(super) fn fixed_whitespace_literal_count(root: &Node) -> Option<FixedWhitespaceLiteralCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn fixed_literal(node: &Node) -> Option<Vec<u8>> {
        let (literal, false) = pure_literal(peel(node))? else {
            return None;
        };
        (!literal.is_empty() && literal.is_ascii()).then(|| literal.into_bytes())
    }

    fn whitespace_run(node: &Node) -> Option<(CharClass, u32)> {
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min,
            max: INFINITE,
            ..
        } = peel(node)
        else {
            return None;
        };
        matches!(
            class.items.as_slice(),
            [ClassItem::Builtin(
                Builtin::Space | Builtin::AsciiSpace | Builtin::PythonSpace
            )]
        )
        .then(|| (class.clone(), *min))
    }

    let Node::Concatenate(parts) = peel(root) else {
        return None;
    };
    let [opener, leading, literal_node, trailing, suffix] = parts.as_slice() else {
        return None;
    };
    let opener = fixed_literal(opener)?;
    let literal = fixed_literal(literal_node)?;
    let suffix = fixed_literal(suffix)?;
    let (whitespace, leading_min) = whitespace_run(leading)?;
    let (trailing_whitespace, trailing_min) = whitespace_run(trailing)?;
    if whitespace != trailing_whitespace
        || literal.len() < 3
        || literal
            .iter()
            .any(|byte| whitespace.contains(*byte as char))
        || suffix
            .first()
            .is_some_and(|byte| whitespace.contains(*byte as char))
    {
        return None;
    }
    Some(FixedWhitespaceLiteralCount {
        opener,
        literal,
        suffix,
        whitespace,
        leading_min,
        trailing_min,
    })
}

pub(super) fn fixed_label_field_count(root: &Node) -> Option<FixedLabelFieldCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    let Node::Concatenate(nodes) = peel(root) else {
        return None;
    };
    let [label, whitespace, field] = nodes.as_slice() else {
        return None;
    };
    let (label, false) = pure_literal(peel(label))? else {
        return None;
    };
    let Node::SingleLoop {
        unit: SingleUnit::Set(whitespace),
        min: 0,
        max: INFINITE,
        ..
    } = peel(whitespace)
    else {
        return None;
    };
    let Node::SingleLoop {
        unit: SingleUnit::Set(field),
        min: 1,
        max: INFINITE,
        ..
    } = peel(field)
    else {
        return None;
    };
    if !label.is_ascii() || label.len() < 4 {
        return None;
    }
    Some(FixedLabelFieldCount {
        label,
        whitespace: whitespace.clone(),
        field: field.clone(),
    })
}

pub(super) fn end_wrapped_numeric_count(
    root: &Node,
    line_terminator: u8,
) -> Option<EndWrappedNumericCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn is_optional_terminator(node: &Node, terminator: char) -> bool {
        match peel(node) {
            Node::SingleLoop {
                unit: SingleUnit::One(ch),
                min: 0,
                max: 1,
                ..
            } => *ch == terminator,
            Node::Loop {
                child,
                min: 0,
                max: 1,
                ..
            } => matches!(peel(child), Node::One(ch) if *ch == terminator),
            _ => false,
        }
    }

    let Node::Concatenate(nodes) = peel(root) else {
        return None;
    };
    let (prefix_node, digits_node, suffix, end) = match nodes.as_slice() {
        [
            prefix,
            digits,
            suffix,
            Node::Anchor(end @ (AnchorKind::End | AnchorKind::EndZ)),
        ] => {
            if matches!(end, AnchorKind::End)
                && is_optional_terminator(suffix, char::from(line_terminator))
            {
                (prefix, digits, String::new(), AnchorKind::EndZ)
            } else {
                let (suffix, false) = pure_literal(peel(suffix))? else {
                    return None;
                };
                if suffix.is_empty() || !suffix.is_ascii() {
                    return None;
                }
                (prefix, digits, suffix, *end)
            }
        }
        [prefix, digits, Node::Anchor(AnchorKind::EndZ)] => {
            (prefix, digits, String::new(), AnchorKind::EndZ)
        }
        _ => return None,
    };
    let (prefix, false) = pure_literal(peel(prefix_node))? else {
        return None;
    };
    let Node::SingleLoop {
        unit: SingleUnit::Set(digit),
        min: 1,
        max: INFINITE,
        ..
    } = peel(digits_node)
    else {
        return None;
    };
    if prefix.is_empty()
        || !prefix.is_ascii()
        || prefix
            .chars()
            .next_back()
            .is_some_and(|character| digit.contains(character))
        || (suffix.is_empty()
            && matches!(end, AnchorKind::EndZ)
            && digit.contains(char::from(line_terminator)))
    {
        return None;
    }
    Some(EndWrappedNumericCount {
        prefix,
        digit: digit.clone(),
        suffix,
        end,
    })
}

pub(super) fn folded_fixed_numeric_record_count(
    root: &Node,
) -> Option<FoldedFixedNumericRecordCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn whitespace(node: &Node, min: u32, max: u32) -> Option<&CharClass> {
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min: actual_min,
            max: actual_max,
            ..
        } = peel(node)
        else {
            return None;
        };
        (*actual_min == min
            && *actual_max == max
            && !class.negated
            && !class.has_ops()
            && matches!(
                class.items.as_slice(),
                [ClassItem::Builtin(
                    Builtin::Space | Builtin::AsciiSpace | Builtin::PythonSpace
                )]
            ))
        .then_some(class)
    }

    fn punctuation(node: &Node) -> Option<Vec<u8>> {
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min: 0,
            max: 1,
            ..
        } = peel(node)
        else {
            return None;
        };
        if class.negated || class.has_ops() {
            return None;
        }
        let bytes = (0u8..=127)
            .filter(|byte| class.contains(*byte as char))
            .collect::<Vec<_>>();
        (!bytes.is_empty() && bytes.len() <= 4 && bytes.iter().all(u8::is_ascii_punctuation))
            .then_some(bytes)
    }

    fn fixed_digits(node: &Node) -> Option<(&CharClass, u32)> {
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min,
            max,
            ..
        } = peel(node)
        else {
            return None;
        };
        (*min == *max
            && *min > 0
            && *min <= 16
            && !class.negated
            && !class.has_ops()
            && matches!(
                class.items.as_slice(),
                [ClassItem::Builtin(Builtin::Digit | Builtin::AsciiDigit)]
            ))
        .then_some((class, *min))
    }

    let Node::Concatenate(nodes) = peel(root) else {
        return None;
    };
    let [
        Node::Boundary(start_boundary),
        body @ ..,
        Node::Boundary(end_boundary),
    ] = nodes.as_slice()
    else {
        return None;
    };
    let first_whitespace = body
        .iter()
        .position(|node| whitespace(node, 0, INFINITE).is_some())?;
    if first_whitespace == 0 || first_whitespace + 4 > body.len() {
        return None;
    }
    let label_node = Node::Concatenate(body[..first_whitespace].to_vec());
    let (labels, true) = as_pure_literal_set(&label_node)?.into_parts() else {
        return None;
    };
    let labels = compact_folded_literals(&labels);
    let [label] = labels.as_slice() else {
        return None;
    };
    if !label.is_ascii() || label.len() < 3 {
        return None;
    }
    let whitespace_class = whitespace(&body[first_whitespace], 0, INFINITE)?.clone();
    let punctuation = punctuation(&body[first_whitespace + 1])?;
    if whitespace(&body[first_whitespace + 2], 0, INFINITE)? != &whitespace_class {
        return None;
    }
    let numeric = &body[first_whitespace + 3..];
    if numeric.is_empty() || numeric.len() % 2 == 0 {
        return None;
    }
    let mut digit = None;
    let mut field_widths = Vec::new();
    for (index, node) in numeric.iter().enumerate() {
        if index % 2 == 0 {
            let (class, width) = fixed_digits(node)?;
            if digit.as_ref().is_some_and(|previous| previous != class) {
                return None;
            }
            digit = Some(class.clone());
            field_widths.push(width);
        } else if whitespace(node, 0, 1)? != &whitespace_class {
            return None;
        }
    }
    if field_widths.len() < 2 || field_widths.len() > 4 {
        return None;
    }
    Some(FoldedFixedNumericRecordCount {
        label: label.clone(),
        whitespace: whitespace_class,
        punctuation,
        digit: digit?,
        field_widths,
        start_boundary: *start_boundary,
        end_boundary: *end_boundary,
    })
}

pub(super) fn suffix_class_field_count(root: &Node) -> Option<SuffixClassFieldCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    let Node::Concatenate(nodes) = peel(root) else {
        return None;
    };
    let [prefix, field, suffix] = nodes.as_slice() else {
        return None;
    };
    let (prefix, false) = pure_literal(peel(prefix))? else {
        return None;
    };
    let Node::SingleLoop {
        unit: SingleUnit::Set(field),
        min: 1,
        max: INFINITE,
        ..
    } = peel(field)
    else {
        return None;
    };
    let (suffix, false) = pure_literal(peel(suffix))? else {
        return None;
    };
    if prefix.is_empty()
        || suffix.len() < 2
        || !prefix.is_ascii()
        || !suffix.is_ascii()
        || prefix
            .chars()
            .next_back()
            .is_some_and(|character| field.contains(character))
        || suffix
            .chars()
            .next()
            .is_some_and(|character| field.contains(character))
    {
        return None;
    }
    Some(SuffixClassFieldCount {
        prefix,
        field: field.clone(),
        suffix,
    })
}

pub(super) fn end_prefixed_captured_class_run(root: &Node) -> Option<EndPrefixedCapturedClassRun> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    let Node::Concatenate(nodes) = peel(root) else {
        return None;
    };
    let [prefix, field, trailing, end] = nodes.as_slice() else {
        return None;
    };
    let Some((prefix, false)) = pure_literal(peel(prefix)) else {
        return None;
    };
    let Node::Capture {
        number: 1, child, ..
    } = peel(field)
    else {
        return None;
    };
    let Node::SingleLoop {
        unit: SingleUnit::Set(field),
        min: 1,
        max: INFINITE,
        ..
    } = peel(child)
    else {
        return None;
    };
    let Node::SingleLoop {
        unit: trailing,
        min: 0,
        max: 1,
        ..
    } = peel(trailing)
    else {
        return None;
    };
    let Node::Anchor(
        AnchorKind::End
        | AnchorKind::EndZ
        | AnchorKind::EndZAny(_)
        | AnchorKind::Eol
        | AnchorKind::EolCrlf
        | AnchorKind::EolAny { .. },
    ) = peel(end)
    else {
        return None;
    };
    let trailing = crate::reduce::unit_to_class(trailing);
    let eligible = !prefix.is_empty()
        && !field.has_ops()
        && !trailing.negated
        && !trailing.has_ops()
        && trailing.items.iter().all(|item| {
            let ClassItem::Range(start, end) = item else {
                return false;
            };
            let count = u32::from(*end) - u32::from(*start) + 1;
            count <= 8 && (*start..=*end).all(|character| !field.contains(character))
        });
    eligible.then(|| EndPrefixedCapturedClassRun {
        prefix,
        field: field.clone(),
        trailing,
        end: match peel(end) {
            Node::Anchor(end) => *end,
            _ => unreachable!(),
        },
    })
}
