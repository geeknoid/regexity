//! Word-record, template, delimited-field, and command-context count detectors.

use super::*;

pub(super) fn end_captured_word_record(root: &Node) -> Option<EndCapturedWordRecord> {
    let Node::Concatenate(nodes) = root else {
        return None;
    };
    let [
        capture,
        marker,
        optional,
        Node::Anchor(end @ (AnchorKind::End | AnchorKind::EndZ)),
    ] = nodes.as_slice()
    else {
        return None;
    };
    let Node::Capture {
        number: 1,
        name: None,
        child,
    } = capture
    else {
        return None;
    };
    let Node::SingleLoop {
        unit: SingleUnit::Set(first),
        min: 1,
        max: INFINITE,
        kind: LoopKind::Greedy,
    } = child.as_ref()
    else {
        return None;
    };
    let Node::Loop {
        child,
        min: 0,
        max: 1,
        kind: LoopKind::Greedy,
    } = optional
    else {
        return None;
    };
    let Node::Concatenate(parts) = child.as_ref() else {
        return None;
    };
    let [delimiter, second, suffix] = parts.as_slice() else {
        return None;
    };
    let Node::SingleLoop {
        unit: SingleUnit::Set(second),
        min: 1,
        max: INFINITE,
        kind: LoopKind::Greedy,
    } = second
    else {
        return None;
    };
    let (marker, false) = pure_literal(marker)? else {
        return None;
    };
    let (delimiter, false) = pure_literal(delimiter)? else {
        return None;
    };
    let (suffix, false) = pure_literal(suffix)? else {
        return None;
    };
    let is_word = |class: &CharClass| {
        !class.negated
            && !class.has_ops()
            && matches!(class.items.as_slice(), [ClassItem::Builtin(Builtin::Word)])
    };
    if !is_word(first)
        || !is_word(second)
        || marker.is_empty()
        || suffix.is_empty()
        || delimiter.is_empty()
        || !marker
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        || !suffix
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        || !delimiter
            .bytes()
            .all(|byte| byte.is_ascii() && !byte.is_ascii_alphanumeric() && byte != b'_')
        || marker.ends_with(&suffix)
    {
        return None;
    }
    Some(EndCapturedWordRecord {
        first: first.clone(),
        marker,
        delimiter,
        second: second.clone(),
        suffix,
        end: *end,
    })
}

pub(super) fn end_description_record(root: &Node) -> Option<EndDescriptionRecord> {
    let Node::Concatenate(nodes) = root else {
        return None;
    };
    let [
        cap_lead,
        cap_word,
        cap_sep,
        cap_desc,
        Node::Anchor(AnchorKind::End | AnchorKind::EndZ),
    ] = nodes.as_slice()
    else {
        return None;
    };
    let Node::Capture {
        number: 1,
        child: lead,
        ..
    } = cap_lead
    else {
        return None;
    };
    let Node::Capture {
        number: 2,
        child: word,
        ..
    } = cap_word
    else {
        return None;
    };
    let Node::Capture {
        number: 3,
        child: sep,
        ..
    } = cap_sep
    else {
        return None;
    };
    let Node::Capture {
        number: 4,
        child: desc,
        ..
    } = cap_desc
    else {
        return None;
    };
    let Node::SingleLoop {
        unit: SingleUnit::Set(lead_space),
        min: 0,
        max: INFINITE,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = lead.as_ref()
    else {
        return None;
    };
    let Node::SingleLoop {
        unit: SingleUnit::Set(word_class),
        min: 1,
        max: INFINITE,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = word.as_ref()
    else {
        return None;
    };
    let Node::SingleLoop {
        unit: SingleUnit::Set(sep_space),
        min: 1,
        max: INFINITE,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = sep.as_ref()
    else {
        return None;
    };
    let Node::SingleLoop {
        unit: SingleUnit::Set(desc_class),
        min: 0,
        max: INFINITE,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = desc.as_ref()
    else {
        return None;
    };
    let is_space = |class: &CharClass| {
        !class.negated
            && !class.has_ops()
            && matches!(
                class.items.as_slice(),
                [ClassItem::Builtin(Builtin::Space | Builtin::AsciiSpace)]
            )
    };
    let is_word = |class: &CharClass| {
        !class.negated
            && !class.has_ops()
            && matches!(
                class.items.as_slice(),
                [ClassItem::Builtin(Builtin::Word | Builtin::AsciiWord)]
            )
    };
    if lead_space != sep_space
        || !is_space(lead_space)
        || !is_word(word_class)
        || !class_is_any(desc_class)
    {
        return None;
    }
    Some(EndDescriptionRecord {
        space: lead_space.clone(),
        word: word_class.clone(),
    })
}

pub(super) fn optional_path(root: &Node) -> Option<OptionalPath> {
    let Node::Concatenate(nodes) = root else {
        return None;
    };
    let [optional_prefix, Node::Set(sep), tail] = nodes.as_slice() else {
        return None;
    };
    let Node::Loop {
        child: cap_prefix,
        min: 0,
        max: 1,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = optional_prefix
    else {
        return None;
    };
    let Node::Capture {
        number: 1,
        child: alt_prefix,
        ..
    } = cap_prefix.as_ref()
    else {
        return None;
    };
    let Node::Alternate(branches) = alt_prefix.as_ref() else {
        return None;
    };
    let [tilde, drive_branch, word_branch] = branches.as_slice() else {
        return None;
    };
    if !matches!(tilde, Node::One('~')) {
        return None;
    }
    let Node::Concatenate(drive_parts) = drive_branch else {
        return None;
    };
    let [
        Node::Boundary(BoundaryKind::Boundary),
        Node::Set(drive),
        Node::One(':'),
    ] = drive_parts.as_slice()
    else {
        return None;
    };
    if drive.negated || drive.has_ops() || drive.items.is_empty() {
        return None;
    }
    // Every drive character must be a Unicode word character (e.g. `[a-z]`,
    // `(?i)[a-z]` including `'ſ'`/`'K'`), so `\b` before it reduces to
    // `!prev_is_word`.
    let drive_ok = drive.ops.is_empty()
        && !drive.items.is_empty()
        && drive.items.iter().all(|item| match item {
            ClassItem::Range(lo, hi) => {
                (*lo..=*hi).all(|c| c.is_ascii_alphabetic() || matches!(c, '\u{017f}' | '\u{212a}'))
            }
            ClassItem::Builtin(_) => false,
        });
    if !drive_ok {
        return None;
    }
    let Node::SingleLoop {
        unit: SingleUnit::Set(prefix_word),
        min: 1,
        max: INFINITE,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = word_branch
    else {
        return None;
    };
    let Node::SingleLoop {
        unit: SingleUnit::Set(tail_class),
        min: 0,
        max: INFINITE,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = tail
    else {
        return None;
    };
    let exact_chars =
        |class: &CharClass, expected: &[char], expect_word: bool| -> Option<Builtin> {
            if class.negated || class.has_ops() {
                return None;
            }
            let mut word_builtin = None;
            let mut seen = Vec::new();
            for item in &class.items {
                match item {
                    ClassItem::Builtin(b @ (Builtin::Word | Builtin::AsciiWord)) if expect_word => {
                        if word_builtin.is_some() {
                            return None;
                        }
                        word_builtin = Some(b.clone());
                    }
                    ClassItem::Range(lo, hi) if lo == hi => {
                        if !expected.contains(lo) || seen.contains(lo) {
                            return None;
                        }
                        seen.push(*lo);
                    }
                    _ => return None,
                }
            }
            if seen.len() != expected.len() {
                return None;
            }
            if expect_word {
                word_builtin
            } else {
                Some(Builtin::Word)
            }
        };
    exact_chars(sep, &['/', '\\'], false)?;
    let prefix_builtin = exact_chars(prefix_word, &['.', '*', '-'], true)?;
    let tail_builtin = exact_chars(tail_class, &['/', '\\', '.', '*', '-'], true)?;
    if prefix_builtin != tail_builtin {
        return None;
    }
    Some(OptionalPath {
        drive: drive.clone(),
        word: CharClass {
            negated: false,
            items: vec![ClassItem::Builtin(prefix_builtin)],
            ops: Vec::new(),
        },
    })
}

pub(super) fn word_space_literal(root: &Node) -> Option<WordSpaceLiteral> {
    let Node::Concatenate(nodes) = root else {
        return None;
    };
    let (prefix, trailing_word) = match nodes.as_slice() {
        [_, _, _] => (nodes.as_slice(), false),
        [
            _,
            _,
            _,
            Node::SingleLoop {
                unit: SingleUnit::Set(right_space),
                min: 1,
                max: INFINITE,
                kind: LoopKind::Greedy | LoopKind::Atomic,
            },
            Node::SingleLoop {
                unit: SingleUnit::Set(right_word),
                min: 1,
                max: INFINITE,
                kind: LoopKind::Greedy | LoopKind::Atomic,
            },
        ] => {
            let [
                Node::SingleLoop {
                    unit: SingleUnit::Set(word),
                    ..
                },
                Node::SingleLoop {
                    unit: SingleUnit::Set(space),
                    ..
                },
                _,
            ] = &nodes[..3]
            else {
                return None;
            };
            if right_space != space || right_word != word {
                return None;
            }
            (&nodes[..3], true)
        }
        _ => return None,
    };
    let [
        Node::SingleLoop {
            unit: SingleUnit::Set(word),
            min: 1,
            max: INFINITE,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        },
        Node::SingleLoop {
            unit: SingleUnit::Set(space),
            min: 1,
            max: INFINITE,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        },
        suffix,
    ] = prefix
    else {
        return None;
    };
    let (literal, false) = pure_literal(suffix)? else {
        return None;
    };
    if word.negated
        || word.has_ops()
        || !matches!(word.items.as_slice(), [ClassItem::Builtin(Builtin::Word)])
        || space.negated
        || space.has_ops()
        || !matches!(space.items.as_slice(), [ClassItem::Builtin(Builtin::Space)])
        || !literal.is_ascii()
        || literal.len() < 2
        || space.contains(literal.as_bytes()[0] as char)
    {
        return None;
    }
    Some(WordSpaceLiteral {
        word: word.clone(),
        space: space.clone(),
        literal,
        trailing_word,
    })
}

pub(super) fn template_placeholder(root: &Node) -> Option<TemplatePlaceholder> {
    let Node::Concatenate(nodes) = root else {
        return None;
    };
    let [
        opener,
        Node::SingleLoop {
            unit: SingleUnit::Set(left_space),
            min: 0,
            max: INFINITE,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        },
        Node::Capture {
            number: 1,
            name: None,
            child,
        },
        Node::SingleLoop {
            unit: SingleUnit::Set(right_space),
            min: 0,
            max: INFINITE,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        },
        suffix,
    ] = nodes.as_slice()
    else {
        return None;
    };
    let Node::SingleLoop {
        unit: SingleUnit::Set(word),
        min: 1,
        max: INFINITE,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = child.as_ref()
    else {
        return None;
    };
    let (opener, false) = pure_literal(opener)? else {
        return None;
    };
    let (suffix, false) = pure_literal(suffix)? else {
        return None;
    };
    if left_space != right_space
        || word.negated
        || word.has_ops()
        || !matches!(word.items.as_slice(), [ClassItem::Builtin(Builtin::Word)])
        || left_space.negated
        || left_space.has_ops()
        || !matches!(
            left_space.items.as_slice(),
            [ClassItem::Builtin(Builtin::Space)]
        )
        || !opener.is_ascii()
        || opener.len() < 2
        || !suffix.is_ascii()
        || suffix.len() < 2
    {
        return None;
    }
    Some(TemplatePlaceholder {
        opener,
        suffix,
        word: word.clone(),
        space: left_space.clone(),
    })
}

pub(super) fn greedy_class_segment_count(root: &Node) -> Option<GreedyClassSegmentCount> {
    fn unit(node: &Node) -> Option<SingleUnit> {
        match node {
            Node::One(character) => Some(SingleUnit::One(*character)),
            Node::Set(class) => Some(SingleUnit::Set(class.clone())),
            _ => None,
        }
    }

    fn within(unit: &SingleUnit, prefix: &CharClass) -> bool {
        let class = crate::reduce::unit_to_class(unit);
        !class.negated
            && !class.has_ops()
            && class.items.iter().all(|item| {
                prefix.items.contains(item)
                    || match item {
                        ClassItem::Range(lo, hi) if hi.is_ascii() => {
                            (*lo as u8..=*hi as u8).all(|byte| prefix.contains(char::from(byte)))
                        }
                        ClassItem::Range(lo, hi) => prefix.items.iter().any(|outer| {
                            matches!(outer, ClassItem::Range(start, end)
                                if start <= lo && hi <= end)
                        }),
                        ClassItem::Builtin(_) => false,
                    }
            })
    }

    let Node::Concatenate(nodes) = root else {
        return None;
    };
    let [
        Node::SingleLoop {
            unit: SingleUnit::Set(prefix),
            min: 0,
            max: INFINITE,
            kind: LoopKind::Greedy,
        },
        Node::SingleLoop {
            unit: required,
            min,
            max,
            kind,
        },
        suffix @ ..,
    ] = nodes.as_slice()
    else {
        return None;
    };
    let (marker, first, tail) = match suffix {
        [Node::One(marker), first, tail @ ..] => (*marker, unit(first)?, tail),
        [Node::Multi(literal), tail @ ..] => {
            let mut chars = literal.chars();
            let marker = chars.next()?;
            let first = SingleUnit::One(chars.next()?);
            if chars.next().is_some() {
                return None;
            }
            (marker, first, tail)
        }
        _ => return None,
    };
    if *min == 0
        || min > max
        || prefix.negated
        || prefix.has_ops()
        || prefix
            .items
            .iter()
            .any(|item| matches!(item, ClassItem::Builtin(Builtin::CaseFolded { .. })))
        || !prefix.contains(marker)
        || !within(required, prefix)
        || !within(&first, prefix)
        || (*kind == LoopKind::Atomic && crate::reduce::unit_to_class(required).contains(marker))
        || !tail.iter().all(|node| {
            matches!(node, Node::SingleLoop { unit, min: 0, .. }
                if within(unit, prefix))
        })
    {
        return None;
    }
    // Greedy P* chooses the last eligible suffix in a P-run. Everything
    // consumed by that suffix stays in P, leaving no second match in the run.
    Some(GreedyClassSegmentCount {
        prefix: prefix.clone(),
        required: required.clone(),
        min: *min,
        marker,
        first,
    })
}

pub(super) fn class_run_suffix(root: &Node) -> Option<ClassRunSuffix> {
    let Node::Concatenate(nodes) = root else {
        return None;
    };
    let [
        Node::SingleLoop {
            unit,
            min,
            max,
            kind,
        },
        suffix,
    ] = nodes.as_slice()
    else {
        return None;
    };
    let (suffix, false) = pure_literal(suffix)? else {
        return None;
    };
    let class = crate::reduce::unit_to_class(unit);
    if min <= max
        && *max != INFINITE
        && class_matches_no_non_ascii(&class)
        && suffix.is_ascii()
        && suffix.chars().next().is_some_and(|character| {
            !class.contains(character) || (suffix.len() == 1 && *kind != LoopKind::Atomic)
        })
    {
        // Earlier suffixes have nondecreasing earliest starts. Overlapping
        // single-byte suffixes additionally need a bounded greedy endpoint scan.
        return Some(ClassRunSuffix {
            class,
            suffix,
            bounds: Some((*min, *max, *kind)),
        });
    }
    if *min != 1
        || *max != INFINITE
        || *kind != LoopKind::Greedy
        || class.negated
        || class.has_ops()
        || !suffix.is_ascii()
        || suffix.len() < 2
        || !suffix.chars().all(|character| class.contains(character))
    {
        return None;
    }
    Some(ClassRunSuffix {
        class,
        suffix,
        bounds: None,
    })
}

pub(super) fn delimited_punctuation(root: &Node) -> Option<DelimitedPunctuation> {
    let Node::Concatenate(nodes) = root else {
        return None;
    };
    let [
        Node::Set(open),
        Node::SingleLoop {
            unit: SingleUnit::Set(body),
            min,
            max,
            kind: LoopKind::Greedy,
        },
        Node::Set(punctuation),
        Node::Set(close),
    ] = nodes.as_slice()
    else {
        return None;
    };
    if open.negated
        || open.has_ops()
        || open != close
        || !body.negated
        || body.has_ops()
        || body.items != open.items
        || punctuation.negated
        || punctuation.has_ops()
        || punctuation.items.is_empty()
        || *max > 256
        || min > max
        || !punctuation
            .items
            .iter()
            .all(|item| matches!(item, ClassItem::Range(lo, hi) if lo.is_ascii() && hi.is_ascii()))
    {
        return None;
    }
    let mut delimiters = open
        .items
        .iter()
        .map(|item| match item {
            ClassItem::Range(lo, hi) if lo == hi && lo.is_ascii() => Some(*lo as u8),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()?;
    delimiters.sort_unstable();
    delimiters.dedup();
    if !(1..=3).contains(&delimiters.len())
        || delimiters
            .iter()
            .any(|byte| punctuation.contains(*byte as char))
    {
        return None;
    }
    Some(DelimitedPunctuation {
        delimiters,
        punctuation: punctuation.clone(),
        min: *min,
        max: *max,
    })
}

pub(super) fn word_ending_literal(root: &Node) -> Option<WordEndingLiteral> {
    let Node::Concatenate(nodes) = root else {
        return None;
    };
    let [
        Node::Boundary(BoundaryKind::Boundary),
        Node::SingleLoop {
            unit: SingleUnit::Set(word),
            min: 1,
            max: INFINITE,
            kind: LoopKind::Greedy,
        },
        Node::One(suffix),
        Node::Boundary(BoundaryKind::Boundary),
    ] = nodes.as_slice()
    else {
        return None;
    };
    if word.negated
        || word.has_ops()
        || !matches!(word.items.as_slice(), [ClassItem::Builtin(Builtin::Word)])
        || !suffix.is_ascii()
        || !((*suffix as u8).is_ascii_alphanumeric() || *suffix == '_')
    {
        return None;
    }
    Some(WordEndingLiteral {
        suffix: *suffix as u8,
    })
}

pub(super) fn greedy_any(root: &Node) -> Option<GreedyAny> {
    let Node::SingleLoop {
        unit,
        min: 0,
        max: INFINITE,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = root
    else {
        return None;
    };
    match unit {
        SingleUnit::Notone('\n') => Some(GreedyAny {
            terminator: Some(b'\n'),
        }),
        SingleUnit::Set(class)
            if !class.negated
                && !class.has_ops()
                && matches!(
                    class.items.as_slice(),
                    [ClassItem::Range('\0', '\u{10ffff}')]
                ) =>
        {
            Some(GreedyAny { terminator: None })
        }
        _ => None,
    }
}

pub(super) fn whitespace_delimiter(root: &Node) -> Option<WhitespaceDelimiter> {
    fn is_whitespace_loop(node: &Node) -> bool {
        matches!(
            node,
            Node::SingleLoop {
                unit: SingleUnit::Set(class),
                min: 0,
                max: INFINITE,
                kind: LoopKind::Greedy | LoopKind::Atomic,
            } if !class.negated
                && !class.has_ops()
                && matches!(class.items.as_slice(), [ClassItem::Builtin(Builtin::Space)])
        )
    }

    let Node::Concatenate(parts) = root else {
        return None;
    };
    let [leading, Node::One(delimiter), trailing] = parts.as_slice() else {
        return None;
    };
    (delimiter.is_ascii()
        && is_whitespace_loop(leading)
        && is_whitespace_loop(trailing)
        && !delimiter.is_whitespace())
    .then_some(WhitespaceDelimiter {
        delimiter: *delimiter as u8,
    })
}

pub(super) fn greedy_any_literal_line(root: &Node, terminator: u8) -> Option<GreedyAnyLiteralLine> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn is_dot(node: &Node, terminator: u8) -> bool {
        matches!(
            peel(node),
            Node::SingleLoop {
                unit: SingleUnit::Notone(character),
                min: 0,
                max: INFINITE,
                kind: LoopKind::Greedy | LoopKind::Atomic,
            } if *character as u32 == u32::from(terminator)
        )
    }

    let Node::Concatenate(parts) = peel(root) else {
        return None;
    };
    let [prefix, literal, suffix] = parts.as_slice() else {
        return None;
    };
    let Node::One(literal) = peel(literal) else {
        return None;
    };
    (is_dot(prefix, terminator)
        && is_dot(suffix, terminator)
        && literal.is_ascii()
        && *literal as u8 != terminator)
        .then_some(GreedyAnyLiteralLine {
            literal: *literal as u8,
            terminator,
        })
}

pub(super) fn folded_prefix(root: &Node) -> Option<FoldedPrefix> {
    fn literal(parts: &[Node]) -> Option<FoldedPrefixPlan> {
        let prefix = parts
            .iter()
            .map(|part| match part {
                Node::Set(class) => set_as_case_fold(class).filter(char::is_ascii),
                Node::One(character)
                    if character.is_ascii() && !character.is_ascii_alphabetic() =>
                {
                    Some(*character)
                }
                _ => None,
            })
            .collect::<Option<String>>()?;
        if prefix.len() < 3 {
            return None;
        }
        let mut best = (0, 0);
        let mut start = 0;
        for (index, character) in prefix.chars().enumerate() {
            if case_variants(character).all(|variant| variant.is_ascii()) {
                if index + 1 - start > best.1 - best.0 {
                    best = (start, index + 1);
                }
            } else {
                start = index + 1;
            }
        }
        (best.1 - best.0 >= 2).then(|| {
            let mut unicode_leads = Vec::new();
            for character in prefix.chars() {
                for variant in case_variants(character) {
                    if !variant.is_ascii() {
                        let mut bytes = [0; 4];
                        let lead = variant.encode_utf8(&mut bytes).as_bytes()[0];
                        if !unicode_leads.contains(&lead) {
                            unicode_leads.push(lead);
                        }
                    }
                }
            }
            FoldedPrefixPlan {
                anchor: prefix[best.0..best.1].to_string(),
                leading_chars: best.0,
                literal: prefix,
                unicode_leads,
            }
        })
    }

    if let Node::Concatenate(parts) = root
        && let Some(prefix) = literal(parts)
    {
        return Some(FoldedPrefix {
            prefixes: vec![prefix],
            tail: None,
        });
    }
    let Node::Alternate(branches) = root else {
        return None;
    };
    let mut prefixes = Vec::new();
    let mut common_tail = None;
    let mut first_bytes = FastHashSet::default();
    for branch in branches {
        let Node::Concatenate(parts) = branch else {
            return None;
        };
        let (prefix_parts, tail) = match parts.split_last()? {
            (
                Node::SingleLoop {
                    unit: SingleUnit::Set(tail),
                    min: 1,
                    max: INFINITE,
                    kind: LoopKind::Greedy | LoopKind::Atomic,
                },
                prefix_parts,
            ) => (prefix_parts, Some(tail)),
            _ => (parts.as_slice(), None),
        };
        if tail.is_some_and(|tail| tail.negated || tail.has_ops())
            || (!prefixes.is_empty()
                && (tail.is_some() != common_tail.is_some()
                    || tail.is_some_and(|tail| common_tail.as_ref() != Some(tail))))
        {
            return None;
        }
        let prefix = literal(prefix_parts)?;
        if !first_bytes.insert(prefix.literal.as_bytes()[0].to_ascii_lowercase()) {
            return None;
        }
        common_tail = tail.cloned();
        prefixes.push(prefix);
    }
    (prefixes.len() >= 2).then_some(FoldedPrefix {
        prefixes,
        tail: common_tail,
    })
}

pub(super) fn literal_run(root: &Node) -> Option<LiteralRun> {
    fn literal(node: &Node) -> Option<String> {
        let (text, folded) = pure_literal(node)?;
        (!folded && text.len() >= 3 && text.is_ascii()).then_some(text)
    }

    if let Node::Concatenate(parts) = root
        && let [
            prefix,
            Node::SingleLoop {
                unit: SingleUnit::Set(class),
                min: 1,
                max: INFINITE,
                kind: LoopKind::Greedy | LoopKind::Atomic,
            },
            suffix,
        ] = parts.as_slice()
        && !class.negated
        && !class.has_ops()
        && let (Some(prefix), Some(suffix)) = (literal(prefix), literal(suffix))
        && !class.contains(suffix.chars().next()?)
    {
        return Some(LiteralRun {
            prefixes: vec![prefix],
            class: Some(class.clone()),
            suffix: Some(suffix),
        });
    }
    let Node::Alternate(branches) = root else {
        return None;
    };
    if !(2..=3).contains(&branches.len()) {
        return None;
    }
    let mut prefixes = Vec::new();
    let mut common_class = None;
    let mut first_bytes = Vec::new();
    for branch in branches {
        let (prefix, class) = if let Node::Concatenate(parts) = branch
            && let Some((
                Node::SingleLoop {
                    unit: SingleUnit::Set(class),
                    min: 1,
                    max: INFINITE,
                    kind: LoopKind::Greedy | LoopKind::Atomic,
                },
                prefix,
            )) = parts.split_last()
        {
            if class.negated || class.has_ops() {
                return None;
            }
            (literal(&Node::Concatenate(prefix.to_vec()))?, Some(class))
        } else {
            (literal(branch)?, None)
        };
        if !prefixes.is_empty()
            && (class.is_some() != common_class.is_some()
                || class.is_some_and(|class| common_class.as_ref() != Some(class)))
        {
            return None;
        }
        let first = prefix.as_bytes()[0];
        if first_bytes.contains(&first) {
            return None;
        }
        first_bytes.push(first);
        prefixes.push(prefix);
        common_class = class.cloned();
    }
    Some(LiteralRun {
        prefixes,
        class: common_class,
        suffix: None,
    })
}

pub(super) fn required_ascii_pair(root: &Node) -> Option<[u8; 2]> {
    let Node::Concatenate(nodes) = root else {
        return None;
    };
    nodes.iter().find_map(|node| {
        let Node::Set(class) = node else {
            return None;
        };
        if class.negated || class.has_ops() {
            return None;
        }
        let [
            ClassItem::Range(first, first_end),
            ClassItem::Range(second, second_end),
        ] = class.items.as_slice()
        else {
            return None;
        };
        (*first == *first_end && *second == *second_end && first.is_ascii() && second.is_ascii())
            .then_some([*first as u8, *second as u8])
    })
}

pub(super) fn anchored_prefix_word(root: &Node) -> Option<AnchoredPrefixWord> {
    let Node::Concatenate(nodes) = root else {
        return None;
    };
    let [
        Node::Anchor(AnchorKind::Beginning),
        Node::Loop {
            child,
            min: 0,
            max: INFINITE,
            kind: LoopKind::Greedy,
        },
        Node::Capture {
            number: 1,
            name: None,
            child: field,
        },
    ] = nodes.as_slice()
    else {
        return None;
    };
    let Node::SingleLoop {
        unit: SingleUnit::Set(word),
        min: 1,
        max: INFINITE,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = field.as_ref()
    else {
        return None;
    };
    let (prefixes, false) = as_pure_literal_set(child)?.into_parts() else {
        return None;
    };
    if word.negated
        || word.has_ops()
        || !matches!(word.items.as_slice(), [ClassItem::Builtin(Builtin::Word)])
        || !(2..=8).contains(&prefixes.len())
    {
        return None;
    }
    let mut first_bytes = Vec::new();
    for prefix in &prefixes {
        let bytes = prefix.as_bytes();
        if bytes.len() <= 1
            || bytes.last() != Some(&b' ')
            || !bytes[..bytes.len() - 1]
                .iter()
                .all(|byte| byte.is_ascii_alphanumeric() || *byte == b'_')
            || first_bytes.contains(&bytes[0])
        {
            return None;
        }
        first_bytes.push(bytes[0]);
    }
    Some(AnchoredPrefixWord {
        prefixes,
        word: word.clone(),
    })
}

pub(super) fn word_punctuation_runs(root: &Node) -> Option<WordPunctuationRuns> {
    fn class_run(node: &Node) -> Option<&CharClass> {
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min: 1,
            max: INFINITE,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        } = node
        else {
            return None;
        };
        Some(class)
    }

    let Node::Alternate(branches) = root else {
        return None;
    };
    let [word, punctuation] = branches.as_slice() else {
        return None;
    };
    let word = class_run(word)?;
    let punctuation = class_run(punctuation)?;
    if word.negated
        || word.has_ops()
        || !matches!(word.items.as_slice(), [ClassItem::Builtin(Builtin::Word)])
        || !punctuation.negated
        || punctuation.has_ops()
        || punctuation.items.len() != 2
        || !punctuation
            .items
            .iter()
            .any(|item| matches!(item, ClassItem::Builtin(Builtin::Word)))
        || !punctuation
            .items
            .iter()
            .any(|item| matches!(item, ClassItem::Builtin(Builtin::Space)))
    {
        return None;
    }
    Some(WordPunctuationRuns {
        word: word.clone(),
        punctuation: punctuation.clone(),
    })
}

pub(super) fn anchored_segmented_word(root: &Node) -> Option<AnchoredSegmentedWord> {
    let Node::Concatenate(nodes) = root else {
        return None;
    };
    let [
        Node::Anchor(AnchorKind::Beginning),
        Node::Set(first),
        Node::SingleLoop {
            unit: SingleUnit::Set(tail),
            min: 0,
            max: INFINITE,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        },
        Node::Loop {
            child,
            min: 0,
            max: INFINITE,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        },
        Node::Anchor(AnchorKind::End),
    ] = nodes.as_slice()
    else {
        return None;
    };
    let Node::Concatenate(parts) = child.as_ref() else {
        return None;
    };
    let [
        separator,
        Node::Set(repeated_first),
        Node::SingleLoop {
            unit: SingleUnit::Set(repeated_tail),
            min: 0,
            max: INFINITE,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        },
    ] = parts.as_slice()
    else {
        return None;
    };
    let (separator, false) = pure_literal(separator)? else {
        return None;
    };
    if first != repeated_first
        || tail != repeated_tail
        || first.negated
        || first.has_ops()
        || !class_matches_no_non_ascii(first)
        || !(0u8..=127).any(|byte| first.contains(byte as char))
        || (0u8..=127).any(|byte| {
            first.contains(byte as char) && !(byte.is_ascii_alphanumeric() || byte == b'_')
        })
        || tail.negated
        || tail.has_ops()
        || !matches!(tail.items.as_slice(), [ClassItem::Builtin(Builtin::Word)])
        || separator.is_empty()
        || !separator
            .bytes()
            .all(|byte| byte.is_ascii() && !byte.is_ascii_alphanumeric() && byte != b'_')
    {
        return None;
    }
    Some(AnchoredSegmentedWord {
        first: first.clone(),
        tail: tail.clone(),
        separator,
    })
}

pub(super) fn exclusive_end_prefix(root: &Node) -> Option<ExclusiveEndPrefix> {
    fn excludes(node: &Node, byte: u8) -> bool {
        let character = byte as char;
        match node {
            Node::One(value) => *value != character,
            Node::Multi(value) => !value.as_bytes().contains(&byte),
            Node::Set(class) => !class.negated && !class.has_ops() && !class.contains(character),
            Node::SingleLoop { unit, .. } => match unit {
                SingleUnit::One(value) => *value != character,
                SingleUnit::Set(class) => {
                    !class.negated && !class.has_ops() && !class.contains(character)
                }
                SingleUnit::Notone(_) => false,
            },
            Node::Capture { child, .. } | Node::Atomic(child) | Node::Loop { child, .. } => {
                excludes(child, byte)
            }
            Node::Concatenate(children) | Node::Alternate(children) => {
                children.iter().all(|child| excludes(child, byte))
            }
            _ => false,
        }
    }
    fn required_punctuation(node: &Node) -> Option<u8> {
        match node {
            Node::One(character) if character.is_ascii_punctuation() => Some(*character as u8),
            Node::Multi(value) => value
                .as_bytes()
                .iter()
                .copied()
                .find(u8::is_ascii_punctuation),
            Node::SingleLoop {
                unit: SingleUnit::One(character),
                min,
                ..
            } if *min > 0 && character.is_ascii_punctuation() => Some(*character as u8),
            Node::Capture { child, .. } | Node::Atomic(child) => required_punctuation(child),
            Node::Loop { child, min, .. } if *min > 0 => required_punctuation(child),
            Node::Concatenate(children) => children.iter().find_map(required_punctuation),
            _ => None,
        }
    }
    fn ends_with_word(node: &Node) -> bool {
        match node {
            Node::Concatenate(children) => children.last().is_some_and(ends_with_word),
            Node::Capture { child, .. } | Node::Atomic(child) => ends_with_word(child),
            Node::Loop { child, min, .. } if *min > 0 => ends_with_word(child),
            Node::SingleLoop {
                unit: SingleUnit::Set(class),
                min,
                ..
            } if *min > 0 => {
                !class.negated
                    && !class.has_ops()
                    && matches!(class.items.as_slice(), [ClassItem::Builtin(Builtin::Word)])
            }
            _ => false,
        }
    }

    let Node::Concatenate(nodes) = root else {
        return None;
    };
    let [
        prefix,
        middle @ ..,
        Node::Anchor(end @ (AnchorKind::End | AnchorKind::EndZ)),
    ] = nodes.as_slice()
    else {
        return None;
    };
    let (literal, false) = pure_literal(prefix)? else {
        return None;
    };
    let [byte] = literal.as_bytes() else {
        return None;
    };
    (!middle.is_empty() && middle.iter().all(|node| excludes(node, *byte))).then(|| {
        ExclusiveEndPrefix {
            marker: *byte,
            required: middle.iter().find_map(required_punctuation),
            final_word: middle.last().is_some_and(ends_with_word),
            end_z: matches!(end, AnchorKind::EndZ),
        }
    })
}

pub(super) fn folded_boundary_class_token_count(
    root: &Node,
) -> Option<FoldedBoundaryClassTokenCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    let Node::Concatenate(nodes) = peel(root) else {
        return None;
    };
    let [
        Node::Boundary(start_boundary),
        first,
        second,
        Node::Boundary(end_boundary),
    ] = nodes.as_slice()
    else {
        return None;
    };
    let Node::Set(first) = peel(first) else {
        return None;
    };
    let Node::Set(second) = peel(second) else {
        return None;
    };
    let first_bytes = (0u8..=127)
        .filter(|byte| first.contains(*byte as char))
        .collect::<Vec<_>>();
    if first.negated
        || first.has_ops()
        || !class_matches_no_non_ascii(first)
        || first_bytes.len() < 2
        || first_bytes.len() > 4
        || first_bytes.iter().any(|byte| !byte.is_ascii_alphabetic())
        || second.negated
        || second.has_ops()
        || !class_matches_no_non_ascii(second)
    {
        return None;
    }
    Some(FoldedBoundaryClassTokenCount {
        first: first.clone(),
        second: second.clone(),
        start_boundary: *start_boundary,
        end_boundary: *end_boundary,
    })
}

pub(super) fn boundary_class_run_count(
    root: &Node,
    for_count: bool,
) -> Option<BoundaryClassRunCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn single_ascii_word_class(node: &Node) -> Option<CharClass> {
        let class = match peel(node) {
            Node::One(ch) if ch.is_ascii() => CharClass::single(*ch),
            Node::Set(class) if !class.negated && !class.has_ops() => class.clone(),
            Node::SingleLoop {
                unit: SingleUnit::Set(class),
                min: 1,
                max: 1,
                ..
            } if !class.negated && !class.has_ops() => class.clone(),
            _ => return None,
        };
        if !class_ascii_membership_exact(&class) || !class_matches_no_non_ascii(&class) {
            return None;
        }
        let mut any = false;
        for byte in 0u8..=127 {
            if class.contains(byte as char) {
                if !(byte.is_ascii_alphanumeric() || byte == b'_') {
                    return None;
                }
                any = true;
            }
        }
        any.then_some(class)
    }

    let Node::Concatenate(nodes) = peel(root) else {
        return None;
    };
    if for_count {
        match nodes.as_slice() {
            [first, Node::Boundary(end)]
                if matches!(
                    end,
                    crate::ast::BoundaryKind::Boundary
                        | crate::ast::BoundaryKind::WordEnd
                        | crate::ast::BoundaryKind::EcmaBoundary
                        | crate::ast::BoundaryKind::AsciiWordEnd
                ) =>
            {
                if let Some(class) = single_ascii_word_class(first) {
                    return Some(BoundaryClassRunCount {
                        first: class.clone(),
                        tail: class,
                        tail_all_word: false,
                        tail_contains_all_word: false,
                        ascii_word_min: None,
                        ascii_class_min: None,
                        unicode_word_min: None,
                        single_ascii_word_boundary: Some(true),
                        start_boundary: *end,
                        end_boundary: *end,
                    });
                }
            }
            [Node::Boundary(start), first]
                if matches!(
                    start,
                    crate::ast::BoundaryKind::Boundary
                        | crate::ast::BoundaryKind::WordStart
                        | crate::ast::BoundaryKind::EcmaBoundary
                        | crate::ast::BoundaryKind::AsciiWordStart
                ) =>
            {
                if let Some(class) = single_ascii_word_class(first) {
                    return Some(BoundaryClassRunCount {
                        first: class.clone(),
                        tail: class,
                        tail_all_word: false,
                        tail_contains_all_word: false,
                        ascii_word_min: None,
                        ascii_class_min: None,
                        unicode_word_min: None,
                        single_ascii_word_boundary: Some(false),
                        start_boundary: *start,
                        end_boundary: *start,
                    });
                }
            }
            _ => {}
        }
    }
    let (start_boundary, first, tail, end_boundary) = match nodes.as_slice() {
        [Node::Boundary(start), first, tail, Node::Boundary(end)] => (start, first, tail, end),
        [
            Node::Boundary(start),
            Node::SingleLoop {
                unit: SingleUnit::Set(class),
                min,
                max: INFINITE,
                kind,
            },
            Node::Boundary(end),
        ] if *min > 0 && matches!(kind, LoopKind::Greedy | LoopKind::Atomic) => {
            if class.negated || class.has_ops() {
                return None;
            }
            let ascii_word_min = (class_matches_no_non_ascii(class)
                && (0u8..=127).all(|byte| {
                    class.contains(byte as char) == (byte.is_ascii_alphanumeric() || byte == b'_')
                }))
            .then_some(*min);
            let unicode_word_min =
                (matches!(
                    (start, end),
                    (
                        crate::ast::BoundaryKind::Boundary,
                        crate::ast::BoundaryKind::Boundary
                    )
                ) && matches!(class.items.as_slice(), [ClassItem::Builtin(Builtin::Word)])
                    && !class_matches_no_non_ascii(class))
                .then_some(*min);
            let ascii_class_min = (for_count
                && *min > 1
                && ascii_word_min.is_none()
                && matches!(kind, LoopKind::Greedy)
                && class_matches_no_non_ascii(class))
            .then_some(*min);
            if unicode_word_min.is_none()
                && ascii_word_min.is_none()
                && ascii_class_min.is_none()
                && (*min != 1 || !class_matches_no_non_ascii(class))
            {
                return None;
            }
            let tail_all_word =
                matches!(class.items.as_slice(), [ClassItem::Builtin(Builtin::Word)]);
            return Some(BoundaryClassRunCount {
                first: class.clone(),
                tail: class.clone(),
                tail_all_word,
                tail_contains_all_word: class
                    .items
                    .iter()
                    .any(|item| matches!(item, ClassItem::Builtin(Builtin::Word))),
                ascii_word_min,
                ascii_class_min,
                unicode_word_min,
                single_ascii_word_boundary: None,
                start_boundary: *start,
                end_boundary: *end,
            });
        }
        [Node::Boundary(start), body, Node::Boundary(end)] => {
            let Node::Concatenate(body) = peel(body) else {
                return None;
            };
            let [first, tail] = body.as_slice() else {
                return None;
            };
            (start, first, tail, end)
        }
        _ => return None,
    };
    let Node::Set(first) = peel(first) else {
        return None;
    };
    let Node::SingleLoop {
        unit: SingleUnit::Set(tail),
        min: 0,
        max: INFINITE,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = peel(tail)
    else {
        return None;
    };
    if !matches!(
        (start_boundary, end_boundary),
        (
            crate::ast::BoundaryKind::Boundary,
            crate::ast::BoundaryKind::Boundary
        )
    ) || first.negated
        || first.has_ops()
        || !class_matches_no_non_ascii(first)
        || (0u8..=127).any(|byte| {
            first.contains(byte as char) && !(byte.is_ascii_alphanumeric() || byte == b'_')
        })
        || tail.negated
        || tail.has_ops()
    {
        return None;
    }
    let tail_all_word = matches!(tail.items.as_slice(), [ClassItem::Builtin(Builtin::Word)]);
    let tail_contains_all_word = tail
        .items
        .iter()
        .any(|item| matches!(item, ClassItem::Builtin(Builtin::Word)));
    Some(BoundaryClassRunCount {
        first: first.clone(),
        tail: tail.clone(),
        tail_all_word,
        tail_contains_all_word,
        ascii_word_min: None,
        ascii_class_min: None,
        unicode_word_min: None,
        single_ascii_word_boundary: None,
        start_boundary: *start_boundary,
        end_boundary: *end_boundary,
    })
}

pub(super) fn class_run_count(root: &Node) -> Option<ClassRunCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn is_trailing_word_boundary(kind: BoundaryKind) -> bool {
        matches!(
            kind,
            BoundaryKind::Boundary
                | BoundaryKind::EcmaBoundary
                | BoundaryKind::PythonBoundary
                | BoundaryKind::DotNetBoundary
                | BoundaryKind::JavaBoundary
                | BoundaryKind::WordEnd
                | BoundaryKind::AsciiWordEnd
        )
    }

    fn ascii_word_mask() -> u128 {
        (0u8..=127).fold(0u128, |mask, byte| {
            if byte.is_ascii_alphanumeric() || byte == b'_' {
                mask | (1u128 << byte)
            } else {
                mask
            }
        })
    }

    fn is_exact_ascii_word(class: &CharClass) -> bool {
        !class.has_ops()
            && !class_can_match_non_ascii(class)
            && ascii_class_mask(class) == Some(ascii_word_mask())
    }

    fn is_ascii_word_subset(class: &CharClass) -> bool {
        !class.has_ops()
            && !class_can_match_non_ascii(class)
            && ascii_class_mask(class)
                .is_some_and(|mask| mask != 0 && (mask & !ascii_word_mask()) == 0)
    }

    let root = peel(root);
    if let Node::SingleLoop {
        unit: SingleUnit::Set(class),
        min: 1,
        max: INFINITE,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = root
        && !class.has_ops()
    {
        return Some(ClassRunCount {
            first: class.clone(),
            tail: class.clone(),
            tail_min: 0,
            trailing_boundary: None,
        });
    }
    let Node::Concatenate(nodes) = root else {
        return None;
    };
    match nodes.as_slice() {
        [first, tail] => {
            if let Node::SingleLoop {
                unit: SingleUnit::Set(class),
                min: 1,
                max: INFINITE,
                kind: LoopKind::Greedy | LoopKind::Atomic,
            } = peel(first)
                && let Node::Boundary(boundary) = peel(tail)
                && is_trailing_word_boundary(*boundary)
                && is_exact_ascii_word(class)
            {
                return Some(ClassRunCount {
                    first: class.clone(),
                    tail: class.clone(),
                    tail_min: 0,
                    trailing_boundary: Some(*boundary),
                });
            }
            let Node::Set(first) = peel(first) else {
                return None;
            };
            let Node::SingleLoop {
                unit: SingleUnit::Set(tail),
                min: 0,
                max: INFINITE,
                kind: LoopKind::Greedy | LoopKind::Atomic,
            } = peel(tail)
            else {
                return None;
            };
            (!first.has_ops() && !tail.has_ops()).then(|| ClassRunCount {
                first: first.clone(),
                tail: tail.clone(),
                tail_min: 0,
                trailing_boundary: None,
            })
        }
        [first, tail, boundary] => {
            let Node::Set(first) = peel(first) else {
                return None;
            };
            let Node::SingleLoop {
                unit: SingleUnit::Set(tail),
                min: 0,
                max: INFINITE,
                kind: LoopKind::Greedy | LoopKind::Atomic,
            } = peel(tail)
            else {
                return None;
            };
            let Node::Boundary(boundary) = peel(boundary) else {
                return None;
            };
            (is_trailing_word_boundary(*boundary)
                && is_exact_ascii_word(tail)
                && is_ascii_word_subset(first))
            .then(|| ClassRunCount {
                first: first.clone(),
                tail: tail.clone(),
                tail_min: 0,
                trailing_boundary: Some(*boundary),
            })
        }
        _ => None,
    }
}

pub(super) fn required_class_run_count(root: &Node) -> Option<ClassRunCount> {
    let Node::Concatenate(nodes) = root else {
        return None;
    };
    let [
        Node::Set(first),
        Node::SingleLoop {
            unit: SingleUnit::Set(tail),
            min,
            max: INFINITE,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        },
    ] = nodes.as_slice()
    else {
        return None;
    };
    (*min > 0 && *min != INFINITE && !first.has_ops() && !tail.has_ops()).then(|| ClassRunCount {
        first: first.clone(),
        tail: tail.clone(),
        tail_min: *min,
        trailing_boundary: None,
    })
}

pub(super) fn repeated_class_pairs(root: &Node) -> Option<ClassSegmentsCount> {
    fn run(node: &Node) -> Option<&CharClass> {
        match node {
            Node::SingleLoop {
                unit: SingleUnit::Set(class),
                min: 1,
                max: INFINITE,
                kind: LoopKind::Greedy | LoopKind::Atomic,
            } => Some(class),
            _ => None,
        }
    }

    let Node::Loop {
        child,
        min: 1,
        max: INFINITE,
        kind: LoopKind::Greedy,
    } = root
    else {
        return None;
    };
    let Node::Alternate(branches) = child.as_ref() else {
        return None;
    };
    let [Node::Concatenate(parts), Node::Set(class)] = branches.as_slice() else {
        return None;
    };
    let [first, delimiter, last] = parts.as_slice() else {
        return None;
    };
    if class.has_ops()
        || !class_ascii_membership_exact(class)
        || run(first) != Some(class)
        || run(last) != Some(class)
    {
        return None;
    }
    let separator = match delimiter {
        Node::One(character) if !class.contains(*character) => CharClass::single(*character),
        Node::Set(separator)
            if !separator.has_ops() && crate::reduce::classes_disjoint(class, separator) =>
        {
            separator.clone()
        }
        _ => return None,
    };
    // The first alternative greedily consumes both entire runs. The next
    // iteration cannot begin at another delimiter: only one join is consumed.
    Some(ClassSegmentsCount {
        class: class.clone(),
        separator,
        paired: true,
        require_bridge: false,
    })
}

pub(super) fn class_segments_count(root: &Node) -> Option<ClassSegmentsCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn nonempty_run(node: &Node) -> Option<&CharClass> {
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min,
            max: INFINITE,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        } = peel(node)
        else {
            return None;
        };
        (*min > 0).then_some(class)
    }

    if let Some(plan) = repeated_class_pairs(root) {
        return Some(plan);
    }
    let Node::Concatenate(nodes) = peel(root) else {
        return None;
    };
    let [first, repeated] = nodes.as_slice() else {
        return None;
    };
    let class = nonempty_run(first)?;
    let Node::Loop {
        child,
        min: 0,
        max: INFINITE,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = peel(repeated)
    else {
        return None;
    };
    let Node::Concatenate(segment) = peel(child) else {
        return None;
    };
    let [separator, run] = segment.as_slice() else {
        return None;
    };
    if nonempty_run(run) != Some(class) {
        return None;
    }
    let separator = match peel(separator) {
        Node::One(character) => crate::reduce::unit_to_class(&SingleUnit::One(*character)),
        Node::Set(separator) => separator.clone(),
        _ => return None,
    };
    if class.has_ops()
        || separator.has_ops()
        || (0u8..=127).any(|byte| class.contains(byte as char) && separator.contains(byte as char))
    {
        return None;
    }
    Some(ClassSegmentsCount {
        class: class.clone(),
        separator,
        paired: false,
        require_bridge: false,
    })
}

pub(super) fn bridged_class_segments_count(root: &Node) -> Option<ClassSegmentsCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } => peel(child),
            _ => node,
        }
    }

    fn run(node: &Node) -> Option<(CharClass, LoopKind)> {
        let Node::SingleLoop {
            unit,
            min: 1,
            max: INFINITE,
            kind: kind @ (LoopKind::Greedy | LoopKind::Atomic),
        } = peel(node)
        else {
            return None;
        };
        Some((crate::reduce::unit_to_class(unit), *kind))
    }

    let Node::Concatenate(nodes) = peel(root) else {
        return None;
    };
    let [first, repeated] = nodes.as_slice() else {
        return None;
    };
    let (class, first_kind) = run(first)?;
    let (ranges, high) = class_run_ranges(&class)?;
    if high
        || ranges
            .iter()
            .map(|&(lo, hi)| usize::from(hi - lo) + 1)
            .sum::<usize>()
            > 3
    {
        return None;
    }
    let Node::Loop {
        child,
        min: 1,
        max: INFINITE,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = peel(repeated)
    else {
        return None;
    };
    let Node::Concatenate(segment) = peel(child) else {
        return None;
    };
    let [separator, tail] = segment.as_slice() else {
        return None;
    };
    let (tail_class, _) = run(tail)?;
    if class != tail_class {
        return None;
    }
    let separator = match peel(separator) {
        Node::One(character) => CharClass::single(*character),
        Node::Notone(character) => crate::reduce::unit_to_class(&SingleUnit::Notone(*character)),
        Node::Set(class) => class.clone(),
        _ => return None,
    };
    if !class_ascii_membership_exact(&class) || !class_membership_exact(&separator) {
        return None;
    }
    let mut overlap = None;
    for byte in (0u8..=127).filter(|&byte| class.contains(char::from(byte))) {
        let found = separator.contains(char::from(byte));
        if overlap.is_some_and(|previous| previous != found) {
            return None;
        }
        overlap = Some(found);
    }
    if overlap == Some(true) && first_kind != LoopKind::Greedy {
        return None;
    }
    Some(ClassSegmentsCount {
        class,
        separator,
        paired: false,
        require_bridge: true,
    })
}

pub(super) fn alternate_prefix_class_run_count(
    root: &Node,
) -> Option<AlternatePrefixClassRunCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    let Node::Alternate(branches) = peel(root) else {
        return None;
    };
    if branches.len() < 2 || branches.len() > 4 {
        return None;
    }
    let mut prefixes = Vec::new();
    let mut common_class = None;
    for branch in branches {
        let Node::Concatenate(nodes) = peel(branch) else {
            return None;
        };
        let [prefix, field] = nodes.as_slice() else {
            return None;
        };
        let (prefix, false) = pure_literal(peel(prefix))? else {
            return None;
        };
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min: 1,
            max: INFINITE,
            ..
        } = peel(field)
        else {
            return None;
        };
        if prefix.is_empty()
            || !prefix.is_ascii()
            || class.negated
            || class.has_ops()
            || !class_matches_no_non_ascii(class)
            || common_class
                .as_ref()
                .is_some_and(|common: &CharClass| common != class)
        {
            return None;
        }
        common_class = Some(class.clone());
        prefixes.push(prefix);
    }
    let mut first_bytes = prefixes
        .iter()
        .map(|prefix| prefix.as_bytes()[0])
        .collect::<Vec<_>>();
    first_bytes.sort_unstable();
    first_bytes.dedup();
    (first_bytes.len() == prefixes.len()).then_some(AlternatePrefixClassRunCount {
        prefixes,
        class: common_class?,
    })
}

pub(super) fn whitespace_numeric_trailer_count(
    root: &Node,
) -> Option<WhitespaceNumericTrailerCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    let Node::Concatenate(nodes) = peel(root) else {
        return None;
    };
    let [prefix, whitespace, digits, trailer] = nodes.as_slice() else {
        return None;
    };
    let (prefix, false) = pure_literal(peel(prefix))? else {
        return None;
    };
    let [prefix] = prefix.as_bytes() else {
        return None;
    };
    let Node::SingleLoop {
        unit: SingleUnit::Set(whitespace),
        min,
        max: INFINITE,
        ..
    } = peel(whitespace)
    else {
        return None;
    };
    if *min == 0 {
        return None;
    }
    let Node::SingleLoop {
        unit: SingleUnit::Set(digits),
        min,
        max: INFINITE,
        ..
    } = peel(digits)
    else {
        return None;
    };
    if *min == 0
        || digits.negated
        || digits.has_ops()
        || !(0u8..=127).all(|byte| digits.contains(byte as char) == (byte as char).is_ascii_digit())
        || !class_matches_no_non_ascii(digits)
    {
        return None;
    }
    let Node::Alternate(alternatives) = peel(trailer) else {
        return None;
    };
    if alternatives.len() != 2
        || !alternatives
            .iter()
            .any(|node| matches!(peel(node), Node::Anchor(AnchorKind::End | AnchorKind::EndZ)))
    {
        return None;
    }
    let class = alternatives.iter().find_map(|node| match peel(node) {
        Node::Set(class) => Some(class),
        _ => None,
    })?;
    if !class.negated
        || class.has_ops()
        || !(0u8..=127).all(|byte| class.contains(byte as char) != (byte as char).is_ascii_digit())
    {
        return None;
    }
    Some(WhitespaceNumericTrailerCount {
        prefix: *prefix,
        whitespace: whitespace.clone(),
    })
}

pub(super) fn folded_labeled_numeric_token_count(
    root: &Node,
) -> Option<FoldedLabeledNumericTokenCount> {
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

    fn folded_literal(nodes: &[Node]) -> Option<String> {
        let node = Node::Concatenate(nodes.to_vec());
        let (literals, true) = as_pure_literal_set(&node)?.into_parts() else {
            return None;
        };
        let literals = compact_folded_literals(&literals);
        let [literal] = literals.as_slice() else {
            return None;
        };
        (literal.is_ascii() && !literal.is_empty()).then(|| literal.clone())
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
    let head_end = body
        .iter()
        .position(|node| whitespace(node, 1, INFINITE).is_some())?;
    let head = folded_literal(&body[..head_end])?;
    let whitespace_class = whitespace(&body[head_end], 1, INFINITE)?.clone();
    let Node::Loop {
        child,
        min: 0,
        max: 1,
        ..
    } = peel(body.get(head_end + 1)?)
    else {
        return None;
    };
    let Node::Concatenate(optional) = peel(child) else {
        return None;
    };
    let optional_whitespace = optional.last()?;
    if whitespace(optional_whitespace, 1, INFINITE)? != &whitespace_class {
        return None;
    }
    let optional_label = folded_literal(&optional[..optional.len() - 1])?;
    let tail_start = head_end + 2;
    let tail_end = body[tail_start..]
        .iter()
        .position(|node| whitespace(node, 0, INFINITE).is_some())?
        + tail_start;
    let tail_label = folded_literal(&body[tail_start..tail_end])?;
    if whitespace(body.get(tail_end)?, 0, INFINITE)? != &whitespace_class {
        return None;
    }
    let punctuation = {
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min: 0,
            max: 1,
            ..
        } = peel(body.get(tail_end + 1)?)
        else {
            return None;
        };
        let bytes = (0u8..=127)
            .filter(|byte| class.contains(*byte as char))
            .collect::<Vec<_>>();
        (!class.negated
            && !class.has_ops()
            && !bytes.is_empty()
            && bytes.len() <= 4
            && bytes.iter().all(u8::is_ascii_punctuation))
        .then_some(bytes)?
    };
    if whitespace(body.get(tail_end + 2)?, 0, INFINITE)? != &whitespace_class {
        return None;
    }
    let Node::SingleLoop {
        unit: SingleUnit::Set(digit),
        min: digit_width,
        max,
        ..
    } = peel(body.get(tail_end + 3)?)
    else {
        return None;
    };
    if digit_width != max
        || *digit_width == 0
        || !matches!(
            digit.items.as_slice(),
            [ClassItem::Builtin(Builtin::Digit | Builtin::AsciiDigit)]
        )
    {
        return None;
    }
    let Node::Set(final_class) = peel(body.get(tail_end + 4)?) else {
        return None;
    };
    if tail_end + 5 != body.len() || final_class.negated || final_class.has_ops() {
        return None;
    }
    Some(FoldedLabeledNumericTokenCount {
        head,
        optional_label,
        tail_label,
        whitespace: whitespace_class,
        punctuation,
        digit_width: *digit_width,
        final_class: final_class.clone(),
        start_boundary: *start_boundary,
        end_boundary: *end_boundary,
    })
}

pub(super) fn anchored_folded_marker_count(root: &Node) -> Option<AnchoredFoldedMarkerCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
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
        Some((class.clone(), *min))
    }

    let Node::Concatenate(parts) = peel(root) else {
        return None;
    };
    let [
        start,
        markers,
        required_space,
        keywords,
        trailing_space,
        end,
    ] = parts.as_slice()
    else {
        return None;
    };
    if !matches!(peel(start), Node::Anchor(AnchorKind::Beginning)) {
        return None;
    }
    let Node::Anchor(end) = peel(end) else {
        return None;
    };
    if !matches!(end, AnchorKind::End | AnchorKind::EndZ) {
        return None;
    }
    let Node::SingleLoop {
        unit: SingleUnit::One(marker),
        min: marker_min,
        max: marker_max,
        ..
    } = peel(markers)
    else {
        return None;
    };
    if !marker.is_ascii() || *marker_min == 0 || *marker_max == INFINITE {
        return None;
    }
    let (whitespace, required_min) = whitespace_run(required_space)?;
    let (trailing_whitespace, trailing_min) = whitespace_run(trailing_space)?;
    if required_min == 0 || trailing_min != 0 || whitespace != trailing_whitespace {
        return None;
    }
    let variants = extract_lit_variants(peel(keywords))?;
    let mut keywords = Vec::with_capacity(variants.len());
    for (characters, folded) in variants {
        let mut keyword = characters.into_iter().collect::<String>();
        if !folded
            || keyword.is_empty()
            || !keyword.is_ascii()
            || keyword
                .bytes()
                .any(|byte| whitespace.contains(byte as char))
        {
            return None;
        }
        keyword.make_ascii_lowercase();
        keywords.push(keyword);
    }
    if !(2..=8).contains(&keywords.len()) {
        return None;
    }
    if whitespace.contains(*marker) {
        return None;
    }
    Some(AnchoredFoldedMarkerCount {
        marker: *marker as u8,
        marker_min: *marker_min,
        marker_max: *marker_max,
        whitespace,
        whitespace_min: required_min,
        keywords,
        end: *end,
    })
}

pub(super) fn two_excluded_field_count(root: &Node) -> Option<TwoExcludedFieldCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn literal(node: &Node) -> Option<Vec<u8>> {
        let (literal, false) = pure_literal(peel(node))? else {
            return None;
        };
        (!literal.is_empty() && literal.is_ascii()).then(|| literal.into_bytes())
    }

    fn excluded(node: &Node) -> Option<(u8, u32)> {
        let Node::SingleLoop {
            unit: SingleUnit::Notone(excluded),
            min,
            max: INFINITE,
            ..
        } = peel(node)
        else {
            return None;
        };
        (excluded.is_ascii() && *min > 0).then_some((*excluded as u8, *min))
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
    let (first_excluded, first_min) = excluded(first)?;
    let (second_excluded, second_min) = excluded(second)?;
    if opener.len() < 2
        || middle.first() != Some(&first_excluded)
        || suffix.first() != Some(&second_excluded)
    {
        return None;
    }
    Some(TwoExcludedFieldCount {
        opener,
        first_excluded,
        first_min,
        middle,
        second_excluded,
        second_min,
        suffix,
    })
}

pub(super) fn fixed_word_record_count(root: &Node) -> Option<FixedWordRecordCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn literal(node: &Node) -> Option<Vec<u8>> {
        let (literal, false) = pure_literal(peel(node))? else {
            return None;
        };
        (!literal.is_empty() && literal.is_ascii()).then(|| literal.into_bytes())
    }

    fn run(node: &Node) -> Option<CharClass> {
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min: 1,
            max: INFINITE,
            ..
        } = peel(node)
        else {
            return None;
        };
        Some(class.clone())
    }

    fn builtin(class: &CharClass, expected: &[Builtin]) -> bool {
        !class.negated
            && !class.has_ops()
            && matches!(class.items.as_slice(), [ClassItem::Builtin(found)] if expected.contains(found))
    }

    let Node::Concatenate(parts) = peel(root) else {
        return None;
    };
    let [
        opener,
        whitespace0,
        first_field,
        whitespace1,
        middle,
        second_word,
    ] = parts.as_slice()
    else {
        return None;
    };
    let Node::Concatenate(first_field) = peel(first_field) else {
        return None;
    };
    let [first_prefix, first_word] = first_field.as_slice() else {
        return None;
    };
    let whitespace = run(whitespace0)?;
    if run(whitespace1)? != whitespace {
        return None;
    }
    let word = run(first_word)?;
    if run(second_word)? != word
        || !builtin(
            &whitespace,
            &[Builtin::Space, Builtin::AsciiSpace, Builtin::PythonSpace],
        )
        || !builtin(&word, &[Builtin::Word, Builtin::AsciiWord])
    {
        return None;
    }
    let opener = literal(opener)?;
    let first_prefix = literal(first_prefix)?;
    let middle = literal(middle)?;
    if opener.len() < 3 || first_prefix.is_empty() || middle.len() < 3 {
        return None;
    }
    Some(FixedWordRecordCount {
        opener,
        first_prefix,
        middle,
        whitespace,
        word,
    })
}

pub(super) fn placeholder_count(root: &Node) -> Option<PlaceholderCount> {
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

    fn positive_ascii_class(node: &Node) -> Option<(u128, u32, u32)> {
        match peel(node) {
            Node::Set(class) if !class.negated => Some((ascii_bitmap(class)?, 1, 1)),
            Node::SingleLoop {
                unit: SingleUnit::Set(class),
                min,
                max,
                ..
            } if *min > 0 && !class.negated => Some((ascii_bitmap(class)?, *min, *max)),
            _ => None,
        }
    }

    fn optional_ascii_class(node: &Node) -> Option<(u128, u32, u32)> {
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min,
            max,
            ..
        } = peel(node)
        else {
            return None;
        };
        if class.negated || *min != 0 {
            return None;
        }
        Some((ascii_bitmap(class)?, *min, *max))
    }

    let Node::Alternate(raw_branches) = peel(root) else {
        return None;
    };
    if !(3..=16).contains(&raw_branches.len()) {
        return None;
    }
    let mut branches = Vec::with_capacity(raw_branches.len());
    let mut has_excluded = false;
    let mut has_class = false;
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

        let tail = if let Node::SingleLoop {
            unit: SingleUnit::Notone(excluded),
            min: 0,
            max: INFINITE,
            ..
        } = peel(&nodes[index])
        {
            if !excluded.is_ascii() {
                return None;
            }
            index += 1;
            let mut terminator = Vec::new();
            while index < nodes.len() && append_literal(&nodes[index], &mut terminator) {
                index += 1;
            }
            if terminator.is_empty() || terminator[0] != *excluded as u8 {
                return None;
            }
            has_excluded = true;
            PlaceholderTailPlan::Excluded {
                excluded: *excluded as u8,
                terminator,
            }
        } else {
            let (first_mask, min, max) = positive_ascii_class(&nodes[index])?;
            index += 1;
            let (rest_mask, rest_min, rest_max) = if min > 1 || max > 1 {
                (
                    first_mask,
                    min - 1,
                    if max == INFINITE { INFINITE } else { max - 1 },
                )
            } else if index < nodes.len() {
                optional_ascii_class(&nodes[index]).map_or((0, 0, 0), |rest| {
                    index += 1;
                    rest
                })
            } else {
                (0, 0, 0)
            };
            let mut terminator = Vec::new();
            while index < nodes.len() && append_literal(&nodes[index], &mut terminator) {
                index += 1;
            }
            if rest_max == INFINITE && terminator.is_empty() && rest_mask == 0 {
                return None;
            }
            has_class = true;
            PlaceholderTailPlan::Class {
                first_mask,
                rest_mask,
                rest_min,
                rest_max,
                terminator,
            }
        };
        if index != nodes.len() {
            return None;
        }
        branches.push(PlaceholderBranchPlan { prefix, tail });
    }
    if !has_excluded || !has_class {
        return None;
    }
    branches.sort_by_key(|branch| branch.prefix[0]);
    let mut first_bytes = branches
        .iter()
        .map(|branch| branch.prefix[0])
        .collect::<Vec<_>>();
    first_bytes.sort_unstable();
    first_bytes.dedup();
    if first_bytes.len() > 8 {
        return None;
    }
    Some(PlaceholderCount {
        branches,
        first_bytes,
    })
}

pub(super) fn whitespace_separated_delimited_fields(
    root: &Node,
) -> Option<WhitespaceSeparatedDelimitedFieldsPlan> {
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

    fn excluded_plus(node: &Node, excluded: u8) -> bool {
        matches!(
            peel(node),
            Node::SingleLoop {
                unit: SingleUnit::Notone(character),
                min: 1,
                max: INFINITE,
                kind: LoopKind::Greedy | LoopKind::Atomic,
            } if *character == excluded as char
        )
    }

    fn whitespace_star(node: &Node) -> Option<CharClass> {
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min: 0,
            max: INFINITE,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        } = peel(node)
        else {
            return None;
        };
        (!class.negated && !class.has_ops()).then(|| class.clone())
    }

    let Node::Concatenate(parts) = peel(root) else {
        return None;
    };
    let [
        opener,
        first,
        first_closer,
        whitespace_before,
        required_whitespace,
        whitespace_after,
        second_opener,
        second,
        second_closer,
    ] = parts.as_slice()
    else {
        return None;
    };
    let opener = byte(opener)?;
    let first_closer = byte(first_closer)?;
    let required_whitespace = byte(required_whitespace)?;
    let second_opener = byte(second_opener)?;
    let second_closer = byte(second_closer)?;
    let whitespace = whitespace_star(whitespace_before)?;
    if whitespace_star(whitespace_after)? != whitespace
        || !whitespace.contains(required_whitespace as char)
        || !excluded_plus(first, first_closer)
        || !excluded_plus(second, second_closer)
    {
        return None;
    }
    Some(WhitespaceSeparatedDelimitedFieldsPlan {
        opener,
        first_closer,
        second_opener,
        second_closer,
        required_whitespace,
        whitespace,
    })
}

pub(in crate::emit) fn quoted_delimited_count(root: &Node) -> Option<QuotedDelimitedCountPlan> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    let Node::Concatenate(parts) = peel(root) else {
        return None;
    };
    let [open, body, close] = parts.as_slice() else {
        return None;
    };
    let Node::One(delimiter) = peel(open) else {
        return None;
    };
    if !delimiter.is_ascii()
        || !matches!(peel(close), Node::One(character) if character == delimiter)
    {
        return None;
    }
    if let Node::Concatenate(parts) = peel(body)
        && let [plain, repeated] = parts.as_slice()
        && let Node::SingleLoop {
            unit: SingleUnit::Set(plain_class),
            min: 0,
            max: INFINITE,
            ..
        } = peel(plain)
        && let Node::Loop {
            child,
            min: 0,
            max: INFINITE,
            ..
        } = peel(repeated)
        && let Node::Concatenate(escaped) = peel(child)
        && let [escape, escaped_character, repeated_plain] = escaped.as_slice()
        && let Node::One(escape) = peel(escape)
        && escape.is_ascii()
        && escape != delimiter
        && matches!(peel(escaped_character), Node::Notone('\n'))
        && let Node::SingleLoop {
            unit: SingleUnit::Set(repeated_plain_class),
            min: 0,
            max: INFINITE,
            ..
        } = peel(repeated_plain)
        && plain_class.negated
        && !plain_class.has_ops()
        && plain_class.items.len() == 2
        && plain_class.items.iter().all(|item| {
            matches!(
                item,
                ClassItem::Range(start, end)
                    if start == end && (*start == *delimiter || *start == *escape)
            )
        })
        && repeated_plain_class.negated
        && !repeated_plain_class.has_ops()
        && repeated_plain_class.items == plain_class.items
    {
        return Some(QuotedDelimitedCountPlan {
            delimiter: *delimiter as u8,
            terminator: b'\n',
            escape: Some(*escape as u8),
            escape_active: true,
            plain_allows_terminator: true,
        });
    }
    let Node::Loop {
        child,
        min: 0,
        max: INFINITE,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = peel(body)
    else {
        return None;
    };
    let Node::Alternate(branches) = peel(child) else {
        return None;
    };
    let [plain, escaped] = branches.as_slice() else {
        return None;
    };
    let Node::Set(plain) = peel(plain) else {
        return None;
    };
    let terminator = b'\n';
    if plain.contains(*delimiter)
        || plain.contains(terminator as char)
        || !(0u8..0x80)
            .filter(|byte| *byte != *delimiter as u8 && *byte != terminator)
            .all(|byte| plain.contains(byte as char))
        || !plain.contains('é')
    {
        return None;
    }
    let Node::Concatenate(escaped) = peel(escaped) else {
        return None;
    };
    let [escape, escaped_character] = escaped.as_slice() else {
        return None;
    };
    let Node::One(escape) = peel(escape) else {
        return None;
    };
    if !escape.is_ascii()
        || escape == delimiter
        || !matches!(peel(escaped_character), Node::Notone(character) if *character == terminator as char)
    {
        return None;
    }
    Some(QuotedDelimitedCountPlan {
        delimiter: *delimiter as u8,
        terminator,
        escape: Some(*escape as u8),
        escape_active: !plain.contains(*escape),
        plain_allows_terminator: false,
    })
}

pub(in crate::emit) fn nested_delimited_count(root: &Node) -> Option<NestedDelimitedCountPlan> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn loop_unit(node: &Node, expected_min: u32) -> Option<&SingleUnit> {
        let Node::SingleLoop {
            unit,
            min,
            max: INFINITE,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        } = peel(node)
        else {
            return None;
        };
        (*min == expected_min).then_some(unit)
    }

    let Node::Concatenate(parts) = peel(root) else {
        return None;
    };
    let [open, body, close] = parts.as_slice() else {
        return None;
    };
    let Node::One(opener) = peel(open) else {
        return None;
    };
    let Node::One(closer) = peel(close) else {
        return None;
    };
    if !opener.is_ascii() || !closer.is_ascii() || opener == closer {
        return None;
    }
    let Node::Alternate(branches) = peel(body) else {
        return None;
    };
    let [nested, fallback] = branches.as_slice() else {
        return None;
    };
    let fallback = loop_unit(fallback, 1)?;
    let Node::Concatenate(nested) = peel(nested) else {
        return None;
    };
    let [nested_open, nested_body, nested_close] = nested.as_slice() else {
        return None;
    };
    if !matches!(peel(nested_open), Node::One(character) if character == opener)
        || !matches!(peel(nested_close), Node::One(character) if character == closer)
        || loop_unit(nested_body, 0)? != fallback
        || !matches!(fallback, SingleUnit::Notone('\n'))
    {
        return None;
    }
    Some(NestedDelimitedCountPlan {
        opener: *opener as u8,
        closer: *closer as u8,
    })
}

pub(super) fn delimited_word_list_count(root: &Node) -> Option<DelimitedWordListCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    let Node::Concatenate(parts) = peel(root) else {
        return None;
    };
    let [opener, repeated, final_word, closer] = parts.as_slice() else {
        return None;
    };
    let Node::One(opener) = peel(opener) else {
        return None;
    };
    let Node::Loop {
        child,
        min: 1,
        max: INFINITE,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = peel(repeated)
    else {
        return None;
    };
    let Node::Concatenate(repeated_parts) = peel(child) else {
        return None;
    };
    let [repeated_word, separator] = repeated_parts.as_slice() else {
        return None;
    };
    let Node::SingleLoop {
        unit: SingleUnit::Set(word),
        min: 1,
        max: INFINITE,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = peel(repeated_word)
    else {
        return None;
    };
    let Node::One(separator) = peel(separator) else {
        return None;
    };
    let Node::SingleLoop {
        unit: SingleUnit::Set(final_class),
        min: 1,
        max: INFINITE,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = peel(final_word)
    else {
        return None;
    };
    let Node::One(closer) = peel(closer) else {
        return None;
    };
    if word != final_class
        || word.negated
        || word.has_ops()
        || !opener.is_ascii()
        || !separator.is_ascii()
        || !closer.is_ascii()
        || opener == separator
        || separator == closer
    {
        return None;
    }
    Some(DelimitedWordListCount {
        opener: *opener as u8,
        separator: *separator as u8,
        closer: *closer as u8,
        word: word.clone(),
    })
}

pub(in crate::emit) fn delimited_field_count(root: &Node) -> Option<DelimitedFieldCountPlan> {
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

    fn field(node: &Node) -> Option<DelimitedFieldPlan> {
        match peel(node) {
            Node::Set(class) => Some(DelimitedFieldPlan {
                unit: SingleUnit::Set(class.clone()),
                min: 1,
                max: 1,
            }),
            Node::Notone(character) => Some(DelimitedFieldPlan {
                unit: SingleUnit::Notone(*character),
                min: 1,
                max: 1,
            }),
            Node::SingleLoop {
                unit,
                min,
                max,
                kind: LoopKind::Greedy | LoopKind::Atomic,
            } => Some(DelimitedFieldPlan {
                unit: unit.clone(),
                min: *min,
                max: *max,
            }),
            _ => None,
        }
    }

    fn contains(unit: &SingleUnit, character: char) -> bool {
        match unit {
            SingleUnit::One(expected) => *expected == character,
            SingleUnit::Notone(excluded) => *excluded != character,
            SingleUnit::Set(class) => class.contains(character),
        }
    }

    let Node::Concatenate(parts) = peel(root) else {
        return None;
    };
    let mut opener = String::new();
    let mut index = 0usize;
    while let Some(part) = parts.get(index)
        && let Some(piece) = literal(part)
    {
        opener.push_str(&piece);
        index += 1;
    }
    if opener.is_empty() || index == parts.len() {
        return None;
    }
    let mut fields = Vec::new();
    let mut separators = Vec::new();
    while index < parts.len() {
        fields.push(field(&parts[index])?);
        index += 1;
        let mut separator = String::new();
        while let Some(part) = parts.get(index)
            && let Some(piece) = literal(part)
        {
            separator.push_str(&piece);
            index += 1;
        }
        separators.push(separator);
    }
    let delimiter_literal = |text: &str| {
        !text.is_empty()
            && text
                .chars()
                .all(|character| character.is_ascii_punctuation() && character != '_')
    };
    let opened_quote = matches!(opener.as_str(), "'" | "\"" | "`");
    if !delimiter_literal(&opener)
        || !separators.last().is_some_and(|separator| {
            delimiter_literal(separator) || (opened_quote && separator.is_empty())
        })
    {
        return None;
    }
    for (index, (field, separator)) in fields.iter().zip(&separators).enumerate() {
        if separator.is_empty() {
            if index + 1 < fields.len() && field.max == INFINITE {
                return None;
            }
        } else if index + 1 < fields.len()
            && separator
                .chars()
                .next()
                .is_some_and(|character| contains(&field.unit, character))
        {
            return None;
        }
    }
    Some(DelimitedFieldCountPlan {
        opener,
        fields,
        separators,
    })
}

pub(super) fn delimited_span_count(root: &Node) -> Option<DelimitedSpanCountPlan> {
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

    fn excluded_pair(class: &CharClass, first: u8, second: u8) -> bool {
        if !class.negated || class.has_ops() {
            return false;
        }
        let mut excluded = class
            .items
            .iter()
            .filter_map(|item| match item {
                ClassItem::Range(lo, hi) if lo == hi && lo.is_ascii() => Some(*lo as u8),
                _ => None,
            })
            .collect::<Vec<_>>();
        excluded.sort_unstable();
        excluded.dedup();
        let mut expected = vec![first, second];
        expected.sort_unstable();
        expected.dedup();
        excluded == expected
    }

    let Node::Alternate(raw_branches) = peel(root) else {
        return None;
    };
    if !(2..=8).contains(&raw_branches.len()) {
        return None;
    }
    let mut branches = Vec::with_capacity(raw_branches.len());
    for raw_branch in raw_branches {
        let Node::Concatenate(nodes) = peel(raw_branch) else {
            return None;
        };
        let opener = literal(nodes.first()?)?;
        if opener.len() < 2 {
            return None;
        }
        let remainder = &nodes[1..];
        let (closer_byte, closer_suffix) = match remainder {
            [
                Node::SingleLoop {
                    unit: SingleUnit::Notone(excluded),
                    min: 0,
                    max: INFINITE,
                    ..
                },
                closing,
            ] if excluded.is_ascii() => {
                let closing = literal(closing)?;
                if closing.first() != Some(&(*excluded as u8)) {
                    return None;
                }
                (*excluded as u8, closing[1..].to_vec())
            }
            [body, closing_run, suffix] => {
                let Node::SingleLoop {
                    unit: SingleUnit::One(closer),
                    min,
                    max: INFINITE,
                    ..
                } = peel(closing_run)
                else {
                    return None;
                };
                if *min == 0 || !closer.is_ascii() {
                    return None;
                }
                let suffix = literal(suffix)?;
                let suffix_first = *suffix.first()?;
                let Node::Loop {
                    child,
                    min: 0,
                    max: INFINITE,
                    ..
                } = peel(body)
                else {
                    return None;
                };
                let Node::Alternate(alternatives) = peel(child) else {
                    return None;
                };
                if alternatives.len() != 2 {
                    return None;
                }
                let mut saw_non_closer = false;
                let mut saw_guarded_run = false;
                for alternative in alternatives {
                    match peel(alternative) {
                        Node::Notone(excluded) if excluded == closer => saw_non_closer = true,
                        Node::Concatenate(parts) if parts.len() == 2 => {
                            let Node::SingleLoop {
                                unit: SingleUnit::One(repeated),
                                min,
                                max: INFINITE,
                                ..
                            } = peel(&parts[0])
                            else {
                                return None;
                            };
                            let Node::Set(class) = peel(&parts[1]) else {
                                return None;
                            };
                            if repeated != closer
                                || *min == 0
                                || !excluded_pair(class, *closer as u8, suffix_first)
                            {
                                return None;
                            }
                            saw_guarded_run = true;
                        }
                        _ => return None,
                    }
                }
                if !saw_non_closer || !saw_guarded_run {
                    return None;
                }
                (*closer as u8, suffix)
            }
            _ => return None,
        };
        branches.push(DelimitedSpanBranchPlan {
            opener,
            closer_byte,
            closer_suffix,
        });
    }
    Some(DelimitedSpanCountPlan { branches })
}

pub(super) fn deterministic_delimited_count(
    root: &Node,
) -> Option<DeterministicDelimitedCountPlan> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn fixed_piece(node: &Node) -> Option<(Vec<u8>, bool)> {
        match peel(node) {
            Node::One(character) if character.is_ascii() => Some((vec![*character as u8], false)),
            Node::Multi(text) if text.is_ascii() && !text.is_empty() => {
                Some((text.as_bytes().to_vec(), false))
            }
            Node::Set(class) if !class.negated && !class.has_ops() => {
                let mut bytes = class
                    .items
                    .iter()
                    .filter_map(|item| match item {
                        ClassItem::Range(lo, hi) if lo == hi && lo.is_ascii() => Some(*lo as u8),
                        _ => None,
                    })
                    .collect::<Vec<_>>();
                bytes.sort_unstable();
                bytes.dedup();
                match bytes.as_slice() {
                    [byte] => Some((vec![*byte], false)),
                    [first, second]
                        if first.is_ascii_alphabetic() && first.eq_ignore_ascii_case(second) =>
                    {
                        Some((vec![first.to_ascii_lowercase()], true))
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }

    fn push_literal(atoms: &mut Vec<DeterministicDelimitedAtomPlan>, bytes: Vec<u8>, folded: bool) {
        if let Some(DeterministicDelimitedAtomPlan::Literal {
            bytes: previous,
            folded: previous_folded,
        }) = atoms.last_mut()
            && *previous_folded == folded
        {
            previous.extend(bytes);
        } else {
            atoms.push(DeterministicDelimitedAtomPlan::Literal { bytes, folded });
        }
    }

    fn first_mask(atom: &DeterministicDelimitedAtomPlan) -> Option<u128> {
        match atom {
            DeterministicDelimitedAtomPlan::Literal { bytes, folded } => {
                let byte = *bytes.first()?;
                let mut mask = 1u128 << byte;
                if *folded && byte.is_ascii_alphabetic() {
                    mask |= 1u128 << byte.to_ascii_uppercase();
                }
                Some(mask)
            }
            DeterministicDelimitedAtomPlan::ByteRun { byte, .. } => Some(1u128 << byte),
            DeterministicDelimitedAtomPlan::ClassRun { mask, .. } => Some(*mask),
            DeterministicDelimitedAtomPlan::ExcludedRun { .. } => None,
        }
    }

    let Node::Alternate(raw_branches) = peel(root) else {
        return None;
    };
    if !(2..=8).contains(&raw_branches.len()) {
        return None;
    }
    let mut branches = Vec::with_capacity(raw_branches.len());
    let mut case_insensitive = false;
    for raw_branch in raw_branches {
        let Node::Concatenate(nodes) = peel(raw_branch) else {
            return None;
        };
        let mut index = 0;
        let mut opener = Vec::new();
        let mut folded_opener = false;
        while index < nodes.len() {
            let Some((bytes, folded)) = fixed_piece(&nodes[index]) else {
                break;
            };
            if folded {
                folded_opener = true;
            }
            opener.extend(bytes);
            index += 1;
        }
        if opener.len() < 2 || index == nodes.len() {
            return None;
        }
        if folded_opener && opener.iter().any(u8::is_ascii_alphabetic) {
            case_insensitive = true;
        }
        let mut atoms = Vec::new();
        let mut has_excluded = false;
        while index < nodes.len() {
            if let Some((bytes, folded)) = fixed_piece(&nodes[index]) {
                push_literal(&mut atoms, bytes, folded);
                index += 1;
                continue;
            }
            let Node::SingleLoop { unit, min, max, .. } = peel(&nodes[index]) else {
                return None;
            };
            match unit {
                SingleUnit::One(character) if character.is_ascii() => {
                    atoms.push(DeterministicDelimitedAtomPlan::ByteRun {
                        byte: *character as u8,
                        min: *min,
                        max: *max,
                    });
                }
                SingleUnit::Set(class) if !class.negated => {
                    atoms.push(DeterministicDelimitedAtomPlan::ClassRun {
                        mask: ascii_bitmap(class)?,
                        min: *min,
                        max: *max,
                    });
                }
                SingleUnit::Notone(excluded)
                    if excluded.is_ascii() && *min == 0 && *max == INFINITE =>
                {
                    has_excluded = true;
                    atoms.push(DeterministicDelimitedAtomPlan::ExcludedRun {
                        excluded: *excluded as u8,
                    });
                }
                _ => return None,
            }
            index += 1;
        }
        if !has_excluded {
            return None;
        }
        for pair in atoms.windows(2) {
            match &pair[0] {
                DeterministicDelimitedAtomPlan::ByteRun { byte, .. } => {
                    let safe = match &pair[1] {
                        DeterministicDelimitedAtomPlan::ExcludedRun { excluded } => {
                            byte != excluded
                        }
                        next => first_mask(next).is_some_and(|mask| mask & (1u128 << byte) == 0),
                    };
                    if !safe {
                        return None;
                    }
                }
                DeterministicDelimitedAtomPlan::ClassRun { mask, .. } => {
                    let safe = match &pair[1] {
                        DeterministicDelimitedAtomPlan::ExcludedRun { excluded } => {
                            mask & (1u128 << excluded) == 0
                        }
                        next => first_mask(next).is_some_and(|next| next & mask == 0),
                    };
                    if !safe {
                        return None;
                    }
                }
                DeterministicDelimitedAtomPlan::ExcludedRun { excluded } => {
                    if first_mask(&pair[1]) != Some(1u128 << excluded) {
                        return None;
                    }
                }
                DeterministicDelimitedAtomPlan::Literal { .. } => {}
            }
        }
        branches.push(DeterministicDelimitedBranchPlan {
            opener,
            folded_opener,
            atoms,
        });
    }
    if case_insensitive
        && branches.iter().any(|branch| {
            !branch.folded_opener && branch.opener.iter().any(u8::is_ascii_alphabetic)
        })
    {
        return None;
    }
    Some(DeterministicDelimitedCountPlan {
        branches,
        case_insensitive,
    })
}

pub(super) fn token_alternation_count(root: &Node) -> Option<TokenAlternationCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn newline_singles(node: &Node) -> bool {
        let Node::Set(class) = peel(node) else {
            return false;
        };
        !class.negated
            && !class.has_ops()
            && (0u8..=127)
                .filter(|byte| class.contains(*byte as char))
                .eq([b'\n', b'\r'])
    }

    fn newline_prefix(branches: &[Node]) -> Option<usize> {
        if branches.len() >= 2
            && matches!(peel(&branches[0]), Node::Multi(text) if text == "\r\n")
            && newline_singles(&branches[1])
        {
            return Some(2);
        }
        let Node::Alternate(newlines) = peel(branches.first()?) else {
            return None;
        };
        (newlines.len() == 2
            && matches!(peel(&newlines[0]), Node::Multi(text) if text == "\r\n")
            && newline_singles(&newlines[1]))
        .then_some(1)
    }

    fn quote_branch(node: &Node) -> Option<(u8, u8, u8)> {
        let Node::Concatenate(parts) = peel(node) else {
            return None;
        };
        let [open, body, close] = parts.as_slice() else {
            return None;
        };
        let Node::One(delimiter) = peel(open) else {
            return None;
        };
        if !delimiter.is_ascii() || !matches!(peel(close), Node::One(ch) if ch == delimiter) {
            return None;
        }
        let mut body = body;
        let mut atomic_body = false;
        while let Node::Capture { child, .. } | Node::Atomic(child) = body {
            atomic_body |= matches!(body, Node::Atomic(_));
            body = child;
        }
        let Node::Loop {
            child,
            min: 0,
            max: INFINITE,
            kind,
        } = body
        else {
            return None;
        };
        // An enclosing atomic group commits a lazy loop's empty match before
        // the closing delimiter can drive expansion, even through captures.
        if atomic_body && *kind == LoopKind::Lazy {
            return None;
        }
        let Node::Alternate(units) = peel(child) else {
            return None;
        };
        let [plain, escaped] = units.as_slice() else {
            return None;
        };
        let Node::Set(plain) = peel(plain) else {
            return None;
        };
        let excluded = excluded_ascii(plain)?;
        let Node::Concatenate(escaped) = peel(escaped) else {
            return None;
        };
        let [escape, escaped_character] = escaped.as_slice() else {
            return None;
        };
        let Node::One(escape) = peel(escape) else {
            return None;
        };
        let Node::Notone(escaped_forbidden) = peel(escaped_character) else {
            return None;
        };
        let mut expected_excluded = [*delimiter as u8, *escape as u8];
        expected_excluded.sort_unstable();
        if !escape.is_ascii() || !escaped_forbidden.is_ascii() || excluded != expected_excluded {
            return None;
        }
        // Disjoint body units cannot consume an unescaped closing delimiter.
        // Greedy and atomic loops (even in atomic groups), and lazy loops
        // without an enclosing atomic group, reach the same closing delimiter.
        Some((*delimiter as u8, *escape as u8, *escaped_forbidden as u8))
    }

    let Node::Alternate(branches) = peel(root) else {
        return None;
    };
    let run_index = newline_prefix(branches)?;
    if branches.len() < run_index + 3 {
        return None;
    }
    let Node::SingleLoop {
        unit: SingleUnit::Set(run),
        min: 1,
        max: INFINITE,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = peel(&branches[run_index])
    else {
        return None;
    };
    let run_excluded = excluded_ascii(run)?;
    let mut quote_delimiters = Vec::new();
    let mut escape = None;
    let mut escaped_forbidden = None;
    for branch in &branches[run_index + 1..] {
        let (delimiter, branch_escape, branch_forbidden) = quote_branch(branch)?;
        if escape.is_some_and(|escape| escape != branch_escape)
            || escaped_forbidden.is_some_and(|forbidden| forbidden != branch_forbidden)
        {
            return None;
        }
        quote_delimiters.push(delimiter);
        escape = Some(branch_escape);
        escaped_forbidden = Some(branch_forbidden);
    }
    quote_delimiters.sort_unstable();
    quote_delimiters.dedup();
    if quote_delimiters.is_empty() || quote_delimiters.len() > 4 {
        return None;
    }
    let mut expected_excluded = quote_delimiters.clone();
    expected_excluded.extend([b'\n', b'\r']);
    expected_excluded.sort_unstable();
    if run_excluded != expected_excluded {
        return None;
    }
    Some(TokenAlternationCount {
        run_excluded,
        quote_delimiters,
        escape: escape?,
        escaped_forbidden: escaped_forbidden?,
    })
}

pub(super) fn command_context_count(root: &Node) -> Option<CommandContextCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn literal(node: &Node) -> Option<String> {
        match peel(node) {
            Node::One(character) => Some(character.to_string()),
            Node::Multi(text) => Some(text.clone()),
            _ => None,
        }
    }

    fn whitespace_loop(node: &Node, min: u32) -> Option<&CharClass> {
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min: actual_min,
            max: INFINITE,
            ..
        } = peel(node)
        else {
            return None;
        };
        (*actual_min == min).then_some(class)
    }

    let Node::Concatenate(parts) = peel(root) else {
        return None;
    };
    let [
        context,
        outer_whitespace,
        command,
        required_whitespace,
        action,
        trailing,
    ] = parts.as_slice()
    else {
        return None;
    };
    let Node::Alternate(contexts) = peel(context) else {
        return None;
    };
    let [beginning, separated, newline] = contexts.as_slice() else {
        return None;
    };
    if !matches!(peel(beginning), Node::Anchor(AnchorKind::Beginning))
        || !matches!(peel(newline), Node::One('\n'))
    {
        return None;
    }
    let Node::Concatenate(separated) = peel(separated) else {
        return None;
    };
    let [separators, inner_whitespace] = separated.as_slice() else {
        return None;
    };
    let Node::Set(separators) = peel(separators) else {
        return None;
    };
    if separators.negated
        || separators.has_ops()
        || separators.items.is_empty()
        || separators.items.len() > 8
        || separators
            .items
            .iter()
            .any(|item| !matches!(item, ClassItem::Range(lo, hi) if lo.is_ascii() && hi.is_ascii()))
    {
        return None;
    }
    let inner_whitespace = whitespace_loop(inner_whitespace, 0)?;
    let outer_whitespace = whitespace_loop(outer_whitespace, 0)?;
    let required_whitespace = whitespace_loop(required_whitespace, 1)?;
    if inner_whitespace != outer_whitespace || outer_whitespace != required_whitespace {
        return None;
    }
    let Node::Alternate(trailing) = peel(trailing) else {
        return None;
    };
    let [trailing_whitespace, end_anchor] = trailing.as_slice() else {
        return None;
    };
    let Node::Set(trailing_whitespace) = peel(trailing_whitespace) else {
        return None;
    };
    if trailing_whitespace != outer_whitespace {
        return None;
    }
    let Node::Anchor(end_anchor) = peel(end_anchor) else {
        return None;
    };
    if !matches!(
        end_anchor,
        AnchorKind::End | AnchorKind::EndZ | AnchorKind::EndZAny(_)
    ) {
        return None;
    }
    let command = literal(command)?;
    let action = literal(action)?;
    if command.len() < 2
        || action.len() < 3
        || !command.is_ascii()
        || !action.is_ascii()
        || command.bytes().any(|byte| byte.is_ascii_whitespace())
        || action.bytes().any(|byte| byte.is_ascii_whitespace())
    {
        return None;
    }
    Some(CommandContextCount {
        separators: separators.clone(),
        whitespace: outer_whitespace.clone(),
        command,
        action,
        end_anchor: *end_anchor,
    })
}

pub(super) fn boundary_test(
    kind: crate::ast::BoundaryKind,
    bytes: &TokenStream,
    pos: &TokenStream,
    rt: &TokenStream,
) -> TokenStream {
    match kind {
        BoundaryKind::Boundary => quote! { #rt::is_boundary(#bytes, #pos) },
        BoundaryKind::NonBoundary => quote! { !#rt::is_boundary(#bytes, #pos) },
        BoundaryKind::EcmaBoundary => quote! { #rt::is_boundary_ascii(#bytes, #pos) },
        BoundaryKind::NonEcmaBoundary => quote! { !#rt::is_boundary_ascii(#bytes, #pos) },
        BoundaryKind::PythonBoundary => quote! { #rt::is_boundary_python(#bytes, #pos) },
        BoundaryKind::NonPythonBoundary => {
            quote! { !(#bytes).is_empty() && !#rt::is_boundary_python(#bytes, #pos) }
        }
        BoundaryKind::NonPythonAsciiBoundary => {
            quote! { !(#bytes).is_empty() && !#rt::is_boundary_ascii(#bytes, #pos) }
        }
        BoundaryKind::DotNetBoundary => quote! { #rt::is_boundary_dotnet(#bytes, #pos) },
        BoundaryKind::NonDotNetBoundary => quote! { !#rt::is_boundary_dotnet(#bytes, #pos) },
        BoundaryKind::JavaBoundary => quote! { #rt::is_boundary_java(#bytes, #pos) },
        BoundaryKind::NonJavaBoundary => quote! { !#rt::is_boundary_java(#bytes, #pos) },
        BoundaryKind::WordStart => quote! { #rt::is_word_start(#bytes, #pos) },
        BoundaryKind::WordEnd => quote! { #rt::is_word_end(#bytes, #pos) },
        BoundaryKind::AsciiWordStart => quote! { #rt::is_word_start_ascii(#bytes, #pos) },
        BoundaryKind::AsciiWordEnd => quote! { #rt::is_word_end_ascii(#bytes, #pos) },
    }
}

/// `classes` without each pure-ASCII class that contains another one in the
/// list: every byte the narrower guard finds also satisfies the wider guard, so
/// the wider one can never fail after it.
/// The ASCII members of `class` as a bit mask, when it holds no other byte.
pub(super) fn ascii_class_mask(class: &CharClass) -> Option<u128> {
    class_run_ranges(class)
        .filter(|(_, include_high)| !include_high)
        .map(|(ranges, _)| {
            ranges.iter().fold(0_u128, |bits, &(low, high)| {
                (low..=high).fold(bits, |bits, byte| bits | 1 << byte)
            })
        })
}

pub(super) fn without_implied_ascii_classes<'a>(
    root: &Node,
    classes: Vec<&'a CharClass>,
) -> Vec<&'a CharClass> {
    let minima = classes
        .iter()
        .map(
            |class| match required_class_run_minimum(root, class).min(32) {
                minimum @ 3.. => minimum,
                _ => 1,
            },
        )
        .collect::<Vec<_>>();
    let members = classes
        .iter()
        .map(|class| {
            class_run_ranges(class)
                .filter(|(_, include_high)| !include_high)
                .map(|(ranges, _)| {
                    ranges.iter().fold(0_u128, |bits, &(low, high)| {
                        (low..=high).fold(bits, |bits, byte| bits | 1 << byte)
                    })
                })
        })
        .collect::<Vec<_>>();
    classes
        .iter()
        .enumerate()
        .filter(|&(index, class)| {
            if classes[..index].contains(class) {
                return false;
            }
            let Some(mine) = members[index] else {
                return true;
            };
            !members.iter().enumerate().any(|(other, theirs)| {
                other != index
                    && minima[other] >= minima[index]
                    && theirs.is_some_and(|theirs| {
                        theirs & !mine == 0
                            && (theirs != mine || minima[other] > minima[index] || other < index)
                    })
            })
        })
        .map(|(_, class)| *class)
        .collect()
}

/// Whether every match of `node` asserts, at its own start, a boundary that
/// fails strictly inside a run of ASCII word bytes.
pub(super) fn starts_with_word_run_boundary(node: &Node) -> bool {
    match node {
        Node::Boundary(kind) => boundary_rejects_word_runs(*kind),
        Node::Capture { child, .. } | Node::Atomic(child) => starts_with_word_run_boundary(child),
        Node::Alternate(branches) => branches.iter().all(starts_with_word_run_boundary),
        Node::Concatenate(nodes) => {
            for node in nodes {
                if starts_with_word_run_boundary(node) {
                    return true;
                }
                if !matches!(
                    node,
                    Node::Anchor(_) | Node::Boundary(_) | Node::Empty | Node::Lookaround { .. }
                ) {
                    return false;
                }
            }
            false
        }
        _ => false,
    }
}

/// Whether `kind` fails strictly inside a run of ASCII word bytes, so a search
/// whose start failed it may resume at the end of that run.
pub(super) fn boundary_rejects_word_runs(kind: crate::ast::BoundaryKind) -> bool {
    matches!(
        kind,
        BoundaryKind::Boundary
            | BoundaryKind::EcmaBoundary
            | BoundaryKind::PythonBoundary
            | BoundaryKind::DotNetBoundary
            | BoundaryKind::JavaBoundary
            | BoundaryKind::WordStart
            | BoundaryKind::WordEnd
            | BoundaryKind::AsciiWordStart
            | BoundaryKind::AsciiWordEnd
    )
}

pub(super) fn boundary_word_test(
    kind: crate::ast::BoundaryKind,
    character: &TokenStream,
    rt: &TokenStream,
) -> Option<TokenStream> {
    match kind {
        BoundaryKind::Boundary => Some(quote! { #rt::is_word_char(#character) }),
        BoundaryKind::PythonBoundary => Some(quote! { #rt::is_word_char_python(#character) }),
        BoundaryKind::DotNetBoundary => Some(quote! { #rt::is_word_char_dotnet(#character) }),
        BoundaryKind::EcmaBoundary => Some(quote! {
            #character.is_ascii_alphanumeric() || #character == '_'
        }),
        _ => None,
    }
}

#[expect(
    clippy::type_complexity,
    reason = "this private tuple bundles the dependent components of one generated plan or scanner"
)]
/// Emit a pure-literal-alternation matcher backed by `LiteralSet`; search results
/// are exact, so no separate verification is needed.
pub(super) fn common_prefix_class_suffix_literals(
    literals: &[String],
) -> Option<(Vec<u8>, Vec<(u8, Vec<u8>)>)> {
    if !(4..=32).contains(&literals.len()) || literals.iter().any(|literal| !literal.is_ascii()) {
        return None;
    }
    let first = literals.first()?.as_bytes();
    let prefix_len = (0..first.len())
        .take_while(|&index| {
            literals
                .iter()
                .all(|literal| literal.as_bytes().get(index) == Some(&first[index]))
        })
        .count();
    if prefix_len < 2 {
        return None;
    }
    let mut separators = Vec::new();
    let mut suffixes = Vec::new();
    let mut branches = Vec::with_capacity(literals.len());
    for literal in literals {
        let rest = literal.as_bytes().get(prefix_len..)?;
        let (&separator, suffix) = rest.split_first()?;
        if suffix.is_empty() {
            return None;
        }
        if !separators.contains(&separator) {
            separators.push(separator);
        }
        if !suffixes.iter().any(|existing: &Vec<u8>| existing == suffix) {
            suffixes.push(suffix.to_vec());
        }
        branches.push((separator, suffix.to_vec()));
    }
    if !(2..=3).contains(&separators.len())
        || !(2..=16).contains(&suffixes.len())
        || separators.len() * suffixes.len() != branches.len()
        || separators.iter().any(|separator| {
            suffixes.iter().any(|suffix| {
                !branches
                    .iter()
                    .any(|branch| branch == &(*separator, suffix.clone()))
            })
        })
    {
        return None;
    }
    Some((first[..prefix_len].to_vec(), branches))
}

/// The folded literals that differ only by an optional prefix, and the shared
/// punctuated suffix a scan can anchor on. Neither prefix holds a suffix
/// byte, so matches occur in suffix order and each suffix ends at most one.
pub(super) struct OptionalPrefixLiteralsCount {
    pub(super) suffix: Vec<u8>,
    pub(super) bare: Vec<String>,
}
