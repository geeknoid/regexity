//! Boundary numeric, fixed-class, reverse end-word, compact alternation, and path-opener detectors.

use super::*;

pub(in crate::emit) fn bounded_numeric_suffix_count(
    root: &Node,
) -> Option<BoundedNumericSuffixCount> {
    fn unwrap(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => unwrap(child),
            _ => node,
        }
    }

    fn class_loop(node: &Node, min: u32, max: u32) -> Option<&CharClass> {
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min: actual_min,
            max: actual_max,
            ..
        } = unwrap(node)
        else {
            return None;
        };
        (*actual_min == min && *actual_max == max).then_some(class)
    }

    let Node::Concatenate(children) = unwrap(root) else {
        return None;
    };
    let [
        Node::Boundary(boundary),
        first,
        separator,
        second,
        whitespace,
        suffix,
    ] = children.as_slice()
    else {
        return None;
    };
    let first = class_loop(first, 1, 2)?;
    let second = class_loop(second, 2, 2)?;
    if (0u8..0x80).any(|byte| {
        first.contains(byte as char) != byte.is_ascii_digit()
            || second.contains(byte as char) != byte.is_ascii_digit()
    }) {
        return None;
    }
    let separator = single_match_class(separator)?;
    let separators = (0u8..0x80)
        .filter(|&byte| separator.contains(byte as char))
        .collect::<Vec<_>>();
    if separators.is_empty() || separators.len() > 3 {
        return None;
    }
    let whitespace = class_loop(whitespace, 0, INFINITE)?;
    if whitespace.negated || whitespace.has_ops() {
        return None;
    }
    let relaxed_suffix = relax_prefilter_atomicity(suffix);
    let (suffixes, case_insensitive) = as_pure_literal_set(&relaxed_suffix)?.into_parts();
    if !case_insensitive
        || suffixes.len() < 2
        || suffixes.len() > 16
        || suffixes
            .iter()
            .any(|suffix| suffix.len() < 2 || !suffix.is_ascii())
    {
        return None;
    }
    Some(BoundedNumericSuffixCount {
        boundary: *boundary,
        first_digit: first.clone(),
        second_digit: second.clone(),
        separators,
        whitespace: whitespace.clone(),
        suffixes,
    })
}

pub(in crate::emit) fn boundary_numeric_fields_count(
    root: &Node,
) -> Option<BoundaryNumericFieldsCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn digit_field(node: &Node, allow_zero_min: bool) -> Option<BoundedDigitField> {
        let Node::SingleLoop {
            unit,
            min,
            max,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        } = peel(node)
        else {
            return None;
        };
        if (*min == 0 && !allow_zero_min) || min > max || *max == 0 {
            return None;
        }
        let SingleUnit::Set(class) = unit else {
            return None;
        };
        if class.negated
            || class.has_ops()
            || !(matches!(
                class.items.as_slice(),
                [ClassItem::Builtin(Builtin::Digit | Builtin::AsciiDigit)]
            ) || ((0u8..0x80)
                .all(|byte| class.contains(byte as char) == byte.is_ascii_digit())
                && !class
                    .items
                    .iter()
                    .any(|item| !matches!(item, ClassItem::Range(_, end) if end.is_ascii()))))
        {
            return None;
        }
        Some(BoundedDigitField {
            digit: unit.clone(),
            min: *min,
            max: *max,
        })
    }

    fn ascii_bytes_from_node(node: &Node, max_len: usize) -> Option<Vec<u8>> {
        let class = single_match_class(peel(node))?;
        if class.negated || class.has_ops() {
            return None;
        }
        if class.items.iter().any(|item| match item {
            ClassItem::Range(_, end) => !end.is_ascii(),
            _ => true,
        }) {
            return None;
        }
        let bytes = (0u8..0x80)
            .filter(|&byte| class.contains(byte as char))
            .collect::<Vec<_>>();
        if bytes.is_empty() || bytes.len() > max_len {
            return None;
        }
        Some(bytes)
    }

    fn optional_exponent_field(node: &Node) -> Option<OptionalNumericExponent> {
        let inner = match peel(node) {
            Node::Loop {
                child,
                min: 0,
                max: 1,
                kind: LoopKind::Greedy | LoopKind::Atomic,
            } => peel(child),
            _ => return None,
        };
        let Node::Concatenate(parts) = inner else {
            return None;
        };
        let (marker_node, sign_node, digit_node) = match parts.as_slice() {
            [marker, digits] => (marker, None, digits),
            [marker, sign, digits] => (marker, Some(sign), digits),
            _ => return None,
        };
        let markers = ascii_bytes_from_node(marker_node, 2)?;
        if markers.iter().any(u8::is_ascii_digit) {
            return None;
        }
        let signs = match sign_node {
            Some(sign) => {
                let sign_bytes = match peel(sign) {
                    Node::SingleLoop {
                        unit: SingleUnit::Set(class),
                        min: 0,
                        max: 1,
                        kind: LoopKind::Greedy | LoopKind::Atomic,
                    } if !class.negated
                        && !class.has_ops()
                        && class.items.iter().all(
                            |item| matches!(item, ClassItem::Range(_, end) if end.is_ascii()),
                        ) =>
                    {
                        (0u8..0x80)
                            .filter(|&byte| class.contains(byte as char))
                            .collect::<Vec<_>>()
                    }
                    Node::Loop {
                        child,
                        min: 0,
                        max: 1,
                        kind: LoopKind::Greedy | LoopKind::Atomic,
                    } => ascii_bytes_from_node(child, 2)?,
                    _ => return None,
                };
                if sign_bytes.is_empty()
                    || sign_bytes.len() > 2
                    || sign_bytes.iter().any(u8::is_ascii_digit)
                {
                    return None;
                }
                sign_bytes
            }
            None => Vec::new(),
        };
        let digits = digit_field(digit_node, false)?;
        Some(OptionalNumericExponent {
            markers,
            signs,
            digit: digits.digit,
            min: digits.min,
            max: digits.max,
        })
    }

    let Node::Concatenate(children) = peel(root) else {
        return None;
    };
    let (Node::Boundary(start_boundary), body) = children.split_first()? else {
        return None;
    };
    let (Node::Boundary(end_boundary), body) = body.split_last()? else {
        return None;
    };
    let (body, optional_exponent) = if body.len() >= 4 && body.len() % 2 == 0 {
        let (last, rest) = body.split_last()?;
        (rest, Some(optional_exponent_field(last)?))
    } else {
        (body, None)
    };
    if !(3..=15).contains(&body.len()) || body.len() % 2 == 0 {
        return None;
    }

    let allow_zero_first = matches!(
        start_boundary,
        crate::ast::BoundaryKind::Boundary | crate::ast::BoundaryKind::EcmaBoundary
    );
    let mut fields = Vec::with_capacity(body.len().div_ceil(2));
    let mut separators = None;
    for (index, node) in body.iter().enumerate() {
        if index % 2 == 0 {
            fields.push(digit_field(node, index == 0 && allow_zero_first)?);
            continue;
        }
        let separator = single_match_class(peel(node))?;
        let bytes = (0u8..0x80)
            .filter(|&byte| separator.contains(byte as char))
            .collect::<Vec<_>>();
        if bytes.is_empty() || bytes.len() > 3 || separator.negated || separator.has_ops() {
            return None;
        }
        match &separators {
            Some(previous) if previous != &bytes => return None,
            Some(_) => {}
            None => separators = Some(bytes),
        }
    }
    if fields.len() < 2 || fields.len() > 8 {
        return None;
    }
    Some(BoundaryNumericFieldsCount {
        start_boundary: *start_boundary,
        end_boundary: *end_boundary,
        fields,
        separators: separators?,
        optional_exponent,
    })
}

pub(super) fn labeled_numeric_identifier_count(
    root: &Node,
) -> Option<LabeledNumericIdentifierCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn whitespace_loop(node: &Node) -> Option<CharClass> {
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min: 0,
            max: INFINITE,
            ..
        } = peel(node)
        else {
            return None;
        };
        (!class.negated
            && !class.has_ops()
            && matches!(
                class.items.as_slice(),
                [ClassItem::Builtin(
                    Builtin::Space | Builtin::AsciiSpace | Builtin::PythonSpace
                )]
            ))
        .then(|| class.clone())
    }

    fn optional_punctuation(node: &Node) -> Option<Vec<u8>> {
        let unit = match peel(node) {
            Node::SingleLoop {
                unit,
                min: 0,
                max: 1,
                ..
            } => unit.clone(),
            Node::Loop {
                child,
                min: 0,
                max: 1,
                ..
            } => match peel(child) {
                Node::One(character) => SingleUnit::One(*character),
                Node::Set(class) => SingleUnit::Set(class.clone()),
                Node::Notone(character) => SingleUnit::Notone(*character),
                _ => return None,
            },
            _ => return None,
        };
        let class = match unit {
            SingleUnit::One(character) => {
                if !character.is_ascii() {
                    return None;
                }
                return Some(vec![character as u8]);
            }
            SingleUnit::Set(class) => class,
            SingleUnit::Notone(_) => return None,
        };
        if class.negated || class.has_ops() {
            return None;
        }
        let bytes = (0u8..0x80)
            .filter(|&byte| class.contains(byte as char))
            .collect::<Vec<_>>();
        (!bytes.is_empty() && bytes.len() <= 3 && bytes.iter().all(u8::is_ascii_punctuation))
            .then_some(bytes)
    }

    fn bounded_field(node: &Node) -> Option<BoundedIdentifierField> {
        let (class, min, max) = match peel(node) {
            Node::Set(class) => (class, 1, 1),
            Node::SingleLoop {
                unit: SingleUnit::Set(class),
                min,
                max,
                ..
            } => (class, *min, *max),
            _ => return None,
        };
        if min == 0 || max == INFINITE || min > max || max > 32 {
            return None;
        }
        let mut has_digit = false;
        for item in &class.items {
            match item {
                ClassItem::Builtin(Builtin::Digit | Builtin::AsciiDigit) => has_digit = true,
                ClassItem::Range(start, end)
                    if (*start == '/' && *end == '/')
                        || (start.is_ascii_digit() && end.is_ascii_digit()) =>
                {
                    has_digit |= start.is_ascii_digit();
                }
                _ => return None,
            }
        }
        (has_digit && !class.negated && !class.has_ops()).then(|| BoundedIdentifierField {
            class: class.clone(),
            min,
            max,
        })
    }

    fn exact_label_variants(nodes: &[Node]) -> Option<Vec<String>> {
        fn optional_ascii_bytes(node: &Node) -> Option<Vec<u8>> {
            let unit = match peel(node) {
                Node::SingleLoop {
                    unit,
                    min: 0,
                    max: 1,
                    ..
                } => unit,
                _ => return None,
            };
            let bytes = match unit {
                SingleUnit::One(character) if character.is_ascii() => vec![*character as u8],
                SingleUnit::Set(class) if !class.negated && !class.has_ops() => (0u8..0x80)
                    .filter(|&byte| class.contains(byte as char))
                    .collect(),
                _ => return None,
            };
            (!bytes.is_empty()
                && bytes.len() <= 3
                && bytes
                    .iter()
                    .all(|byte| byte.is_ascii_punctuation() || *byte == b' '))
            .then_some(bytes)
        }

        let mut variants = vec![String::new()];
        for node in nodes {
            if let Some((pieces, false)) =
                as_pure_literal_set(peel(node)).map(RequiredLiteralSet::into_parts)
            {
                if pieces.is_empty() || variants.len().saturating_mul(pieces.len()) > 8 {
                    return None;
                }
                variants = variants
                    .into_iter()
                    .flat_map(|prefix| {
                        pieces.iter().map(move |piece| {
                            let mut variant = prefix.clone();
                            variant.push_str(piece);
                            variant
                        })
                    })
                    .collect();
                continue;
            }
            let punctuation = optional_ascii_bytes(node)?;
            if variants.len().saturating_mul(punctuation.len() + 1) > 8 {
                return None;
            }
            variants = variants
                .into_iter()
                .flat_map(|prefix| {
                    punctuation
                        .iter()
                        .map({
                            let prefix = prefix.clone();
                            move |byte| {
                                let mut variant = prefix.clone();
                                variant.push(*byte as char);
                                variant
                            }
                        })
                        .chain(iter::once(prefix))
                })
                .collect();
        }
        Some(variants)
    }

    let Node::Concatenate(children) = peel(root) else {
        return None;
    };
    let mut body = children.as_slice();
    let start_boundary = match body.first() {
        Some(Node::Boundary(boundary)) => {
            body = &body[1..];
            Some(*boundary)
        }
        _ => None,
    };
    let end_boundary = match body.last() {
        Some(Node::Boundary(boundary)) => {
            body = &body[..body.len() - 1];
            Some(*boundary)
        }
        _ => None,
    };
    let whitespace_index = body
        .iter()
        .position(|node| whitespace_loop(node).is_some())?;
    if whitespace_index == 0 || whitespace_index + 3 > body.len() {
        return None;
    }
    let label_nodes = &body[..whitespace_index];
    let label_node = Node::Concatenate(label_nodes.to_vec());
    let (label_variants, case_insensitive) = if let Some(literals) =
        as_pure_literal_set(&label_node).map(RequiredLiteralSet::into_parts)
    {
        literals
    } else {
        (exact_label_variants(label_nodes)?, false)
    };
    let labels = if case_insensitive {
        compact_folded_literals(&label_variants)
    } else {
        label_variants
    };
    if labels.is_empty()
        || labels.len() > 8
        || labels.iter().any(|label| label.chars().count() < 3)
        || (case_insensitive && labels.len() != 1)
        || (!case_insensitive
            && labels.len() > 1
            && (0..labels[0].len())
                .take_while(|&index| {
                    labels
                        .iter()
                        .all(|label| label.as_bytes().get(index) == labels[0].as_bytes().get(index))
                })
                .count()
                < 2)
    {
        return None;
    }
    let label = &labels[0];
    let (probe_char_index, probe_variants) = if case_insensitive {
        let characters = label.chars().collect::<Vec<_>>();
        let label_has_non_ascii = characters.iter().any(|character| !character.is_ascii());
        let mut probes = Vec::new();
        for (index, &character) in characters.iter().enumerate() {
            let variants = case_variants(character);
            if variants.clone().count() <= 4 {
                let category = if !character.is_ascii() {
                    1
                } else if !character.is_ascii_alphabetic() {
                    2
                } else {
                    3
                };
                let frequency = if character.is_ascii() {
                    u32::from(byte_rank(character.to_ascii_lowercase() as u8))
                } else {
                    Default::default()
                };
                probes.push((
                    (category, frequency, index),
                    index,
                    variants
                        .into_iter()
                        .map(|variant| variant.to_string())
                        .collect::<Vec<_>>(),
                ));
            }
            let Some(&next) = characters.get(index + 1) else {
                continue;
            };
            if label_has_non_ascii && (character.is_ascii() || next.is_ascii()) {
                continue;
            }
            let first_variants = case_variants(character);
            let second_variants = case_variants(next);
            let max_pair_variants = if label_has_non_ascii { 6 } else { 4 };
            if first_variants.clone().count() * second_variants.clone().count() <= max_pair_variants
            {
                let mut variants = Vec::new();
                for first in first_variants {
                    for second in second_variants.clone() {
                        variants.push(format!("{first}{second}"));
                    }
                }
                // Widened: the product of two calibrated byte ranks exceeds `u16`.
                let frequency = [character, next]
                    .into_iter()
                    .filter(char::is_ascii)
                    .map(|character| u32::from(byte_rank(character.to_ascii_lowercase() as u8)))
                    .product();
                let category = if character.is_ascii() == next.is_ascii() {
                    0
                } else {
                    2
                };
                probes.push(((category, frequency, index), index, variants));
            }
        }
        probes
            .into_iter()
            .min_by_key(|(score, _, _)| *score)
            .map(|(_, index, variants)| (index, variants))?
    } else {
        (0, labels.clone())
    };
    let leading_whitespace = whitespace_loop(&body[whitespace_index])?;
    let punctuation = optional_punctuation(&body[whitespace_index + 1])?;
    let trailing_whitespace = whitespace_loop(&body[whitespace_index + 2])?;
    let mut numeric = &body[whitespace_index + 3..];
    let numeric_prefix = if numeric.len() >= 2
        && let Some((prefix, false)) = pure_literal(peel(&numeric[0]))
        && !prefix.is_empty()
        && prefix.len() <= 4
    {
        numeric = &numeric[1..];
        prefix
    } else {
        String::new()
    };
    if numeric.is_empty() || numeric.len() % 2 == 0 {
        return None;
    }
    let mut fields = Vec::with_capacity(numeric.len().div_ceil(2));
    let mut separators = Vec::with_capacity(numeric.len() / 2);
    for (index, node) in numeric.iter().enumerate() {
        if index % 2 == 0 {
            fields.push(bounded_field(node)?);
        } else {
            let (separator, false) = pure_literal(peel(node))? else {
                return None;
            };
            if separator.is_empty() || separator.len() > 3 || !separator.is_ascii() {
                return None;
            }
            let preceding = fields.last()?;
            if separator
                .chars()
                .any(|character| preceding.class.contains(character))
            {
                return None;
            }
            separators.push(separator);
        }
    }
    if fields.len() > 4 {
        return None;
    }
    if punctuation
        .iter()
        .any(|byte| fields[0].class.contains(*byte as char))
    {
        return None;
    }
    Some(LabeledNumericIdentifierCount {
        labels,
        case_insensitive,
        probe_char_index,
        probe_variants,
        start_boundary,
        end_boundary,
        leading_whitespace,
        trailing_whitespace,
        punctuation,
        numeric_prefix,
        fields,
        separators,
    })
}

pub(super) fn lower_folded_boundary_suffix(
    literals: &[String],
    cx: &RegexCountContext<'_>,
) -> Option<TokenStream> {
    let literal = boundary_count_suffix_literal(literals)?;
    if literal.len() > 32 {
        return None;
    }
    let (probe_offset, probe) = literal
        .chars()
        .enumerate()
        .filter(|(offset, _)| offset + 1 < literal.len())
        .filter(|(_, character)| case_variants(*character).all(|variant| variant.is_ascii()))
        .min_by_key(|(_, character)| rarest_byte_rank(&[character.to_ascii_lowercase() as u8]))?;
    let mask = case_variants(probe).fold(0u128, |mask, variant| mask | (1 << variant as u32));
    let mask = Literal::u128_suffixed(mask);
    let next = literal
        .chars()
        .nth(probe_offset + 1)
        .expect("following character");
    let high_next = case_variants(next).any(|variant| !variant.is_ascii());
    let mut next_values = [next as u8; 3];
    for (slot, variant) in next_values
        .iter_mut()
        .zip(case_variants(next).filter(char::is_ascii))
    {
        *slot = variant as u8;
    }
    let next_values = next_values.map(Literal::u8_unsuffixed);
    let min_len = Literal::usize_unsuffixed(literal.len());
    let mut expanded = vec![String::new()];
    for character in literal.chars() {
        let variants = std::iter::once(character)
            .chain(case_variants(character).filter(|variant| !variant.is_ascii()))
            .collect::<Vec<_>>();
        if expanded.len().checked_mul(variants.len())? > 32 {
            return None;
        }
        expanded = expanded
            .iter()
            .flat_map(|prefix| {
                variants.iter().map(move |variant| {
                    let mut literal = prefix.clone();
                    literal.push(*variant);
                    literal
                })
            })
            .collect();
    }
    let rt = &cx.opts.runtime_path;
    let candidates = expanded.iter().map(|literal| {
        let offset = literal.char_indices().nth(probe_offset).expect("probe").0;
        let offset = Literal::usize_unsuffixed(offset);
        let length = Literal::usize_unsuffixed(literal.len());
        let needle = Literal::byte_string(literal.as_bytes());
        quote! {
            .or_else(|| {
                let start = probe_at.checked_sub(#offset)?;
                if start < from {
                    return None;
                }
                let rest = &bytes[start..];
                if rest.len() < #length
                    || !rest[..#length].eq_ignore_ascii_case(#needle)
                {
                    return None;
                }
                let end = start + #length;
                (#rt::is_boundary(bytes, start) && #rt::is_boundary(bytes, end))
                    .then_some(end)
            })
        }
    });
    // Adjacent probe members cannot begin distinct boundary-delimited words.
    Some(quote! {
        #[inline(never)]
        fn count_folded_suffix_nonempty(bytes: &[u8]) -> usize {
            const FOLDED_SUFFIX_PROBE: #rt::ByteClass = #rt::ByteClass::new(#mask, 0);
            static FOLDED_SUFFIX_FALLBACK: #rt::OnceLock<#rt::FoldedBoundaryLiteralSet> =
                #rt::OnceLock::new();
            let mut count = 0usize;
            let mut from = 0usize;
            let mut end = 0usize;
            let mut misses = 0usize;
            let mut fallback = false;
            while FOLDED_SUFFIX_PROBE.find_pairs_where::<true, #high_next>(
                bytes,
                from,
                [#(#next_values),*],
                |probe_at| {
                    if let Some(found) = ::core::option::Option::<usize>::None #(#candidates)* {
                        end = found;
                        true
                    } else {
                        misses += 1;
                        fallback = misses == 4;
                        if fallback {
                            end = #rt::ascii_word_run_end(bytes, probe_at + 1);
                            while end < bytes.len() && !#rt::is_boundary(bytes, end) {
                                end += #rt::decode_char(bytes, end).1;
                            }
                        }
                        fallback
                    }
                },
            ).is_some() {
                if fallback {
                    let set = FOLDED_SUFFIX_FALLBACK.get_or_init(|| {
                        #rt::FoldedBoundaryLiteralSet::new(&[#(#literals),*])
                    });
                    return count + #rt::count_stable_folded_boundary_literals(
                        &bytes[end..],
                        set,
                        #rt::is_boundary,
                        true,
                        #rt::is_boundary,
                        true,
                    );
                }
                count += 1;
                from = end;
                misses = 0;
            }
            count
        }

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            if bytes.len() < #min_len {
                0
            } else {
                count_folded_suffix_nonempty(bytes)
            }
        }
    })
}

pub(super) fn boundary_count_suffix_literal(literals: &[String]) -> Option<&str> {
    let [first, second] = literals else {
        return None;
    };
    let (shorter, longer) = if first.len() < second.len() {
        (first, second)
    } else {
        (second, first)
    };
    let is_word = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'_';
    if shorter.is_empty()
        || !shorter.bytes().all(is_word)
        || !longer.is_ascii()
        || longer.len() <= shorter.len()
    {
        return None;
    }
    let (prefix, suffix) = longer.split_at(longer.len() - shorter.len());
    let (&separator, word) = prefix.as_bytes().split_last()?;
    if !suffix.eq_ignore_ascii_case(shorter)
        || is_word(separator)
        || word.is_empty()
        || !word.iter().copied().all(is_word)
        || word.eq_ignore_ascii_case(shorter.as_bytes())
    {
        return None;
    }
    // Both alternatives consume one suffix word. The optional prefix is a
    // different complete word, so dropping it cannot expose another match.
    Some(shorter)
}

pub(super) fn stable_ci_teddy(literals: &[String]) -> bool {
    if literals.iter().any(|literal| literal.len() < 3) {
        return false;
    }
    if literals.len() <= 8 {
        return true;
    }
    let mut fingerprints = Vec::new();
    for literal in literals {
        let bytes = literal.as_bytes();
        let fingerprint = [bytes[0] | 0x20, bytes[1] | 0x20, bytes[2] | 0x20];
        if !fingerprints.contains(&fingerprint) {
            fingerprints.push(fingerprint);
            if fingerprints.len() > 8 {
                return false;
            }
        }
    }
    true
}

pub(super) fn boundary_wrapped_literal_count(root: &Node) -> Option<BoundaryLiteralCount> {
    let Node::Concatenate(children) = root else {
        return None;
    };
    if let [inner, Node::Boundary(end)] = children.as_slice()
        && let Some((literals, false)) =
            as_pure_literal_set(inner).map(RequiredLiteralSet::into_parts)
        && (2..=3).contains(&literals.len())
        && matches!(
            end,
            crate::ast::BoundaryKind::Boundary
                | crate::ast::BoundaryKind::EcmaBoundary
                | crate::ast::BoundaryKind::PythonBoundary
                | crate::ast::BoundaryKind::DotNetBoundary
                | crate::ast::BoundaryKind::JavaBoundary
                | crate::ast::BoundaryKind::WordEnd
                | crate::ast::BoundaryKind::AsciiWordEnd
        )
        && literals.iter().all(|literal| {
            literal.len() >= 3
                && literal
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        })
    {
        return Some(BoundaryLiteralCount::EndOnly {
            end: *end,
            literals,
        });
    }
    let [Node::Boundary(start), inner @ .., Node::Boundary(end)] = children.as_slice() else {
        return None;
    };
    if inner.is_empty() {
        return None;
    }
    let relaxed = relax_prefilter_atomicity(&Node::Concatenate(inner.to_vec()));
    if let Some((mut literals, ci)) =
        as_pure_literal_set(&relaxed).map(RequiredLiteralSet::into_parts)
    {
        if ci {
            let compact = compact_folded_literals(&literals);
            if !compact.is_empty() && compact.len() < literals.len() {
                literals = compact;
            }
        }
        let short_folded =
            ci && literals.len() == 1 && literals[0].len() == 2 && literals[0].is_ascii();
        if children.len() != 3 && !short_folded {
            return None;
        }
        if ci && !short_folded && !stable_ci_teddy(&literals) {
            return None;
        }
        return (literals.len() <= 32 && (ci || literals.len() <= 4 || literals.len() >= 8))
            .then_some(BoundaryLiteralCount::Exact {
                start: *start,
                end: *end,
                literals,
                ci,
            });
    }
    if children.len() != 3 {
        return None;
    }
    leading_literal_set(&relaxed)
        .and_then(|(literals, ci)| RequiredLiteralSet::inexact(literals, ci))
        .map(|literals| BoundaryLiteralCount::Verified {
            start: *start,
            literals: literals.sequence.minimized,
            ci: literals.case_insensitive,
        })
}

pub(in crate::emit) fn boundary_fixed_class_count(root: &Node) -> Option<BoundaryFixedClassCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn expand(node: &Node) -> Option<Vec<Vec<SingleUnit>>> {
        match peel(node) {
            Node::One(ch) if ch.is_ascii() => Some(vec![vec![SingleUnit::One(*ch)]]),
            Node::Multi(text) if text.is_ascii() => {
                Some(vec![text.chars().map(SingleUnit::One).collect()])
            }
            Node::Set(class) if !class.negated && ascii_bitmap(class).is_some() => {
                Some(vec![vec![SingleUnit::Set(class.clone())]])
            }
            Node::SingleLoop { unit, min, max, .. } if min == max && *max <= 8 => match unit {
                SingleUnit::One(ch) if ch.is_ascii() => {
                    Some(vec![vec![SingleUnit::One(*ch); *max as usize]])
                }
                SingleUnit::Set(class) if !class.negated && ascii_bitmap(class).is_some() => {
                    Some(vec![vec![SingleUnit::Set(class.clone()); *max as usize]])
                }
                _ => None,
            },
            Node::Alternate(branches) => {
                let mut expanded = Vec::new();
                for branch in branches {
                    expanded.extend(expand(branch)?);
                    if expanded.len() > 8 {
                        return None;
                    }
                }
                Some(expanded)
            }
            Node::Concatenate(children) => {
                let mut expanded = vec![Vec::new()];
                for child in children {
                    let suffixes = expand(child)?;
                    let mut combined = Vec::new();
                    for prefix in &expanded {
                        for suffix in &suffixes {
                            let mut branch = prefix.clone();
                            branch.extend(suffix.iter().cloned());
                            if branch.len() > 16 {
                                return None;
                            }
                            combined.push(branch);
                            if combined.len() > 8 {
                                return None;
                            }
                        }
                    }
                    expanded = combined;
                }
                Some(expanded)
            }
            _ => None,
        }
    }

    let Node::Concatenate(children) = peel(root) else {
        return None;
    };
    let (Some(Node::Boundary(start)), Some(Node::Boundary(end))) =
        (children.first(), children.last())
    else {
        return None;
    };
    if children.len() < 3 {
        return None;
    }
    let body = Node::Concatenate(children[1..children.len() - 1].to_vec());
    let expanded = expand(&body)?;
    let width = expanded.first()?.len();
    if width == 0 || expanded.iter().any(|branch| branch.len() != width) {
        return None;
    }
    let mut branches = Vec::with_capacity(expanded.len());
    for branch in expanded {
        let prefix_len = branch
            .iter()
            .take_while(|unit| matches!(unit, SingleUnit::One(ch) if ch.is_ascii()))
            .count();
        if prefix_len < 2 || prefix_len == branch.len() {
            return None;
        }
        let prefix = branch[..prefix_len]
            .iter()
            .map(|unit| match unit {
                SingleUnit::One(ch) => *ch as u8,
                _ => unreachable!("prefix consists only of ASCII literals"),
            })
            .collect();
        branches.push(BoundaryFixedClassBranch {
            prefix,
            suffix: branch[prefix_len..].to_vec(),
        });
    }
    Some(BoundaryFixedClassCount {
        start: *start,
        end: *end,
        branches,
        width,
    })
}

pub(in crate::emit) fn boundary_class_suffix_count(
    root: &Node,
) -> Option<BoundaryClassSuffixCount> {
    boundary_class_suffix_plan(root, 8)
}

pub(super) fn boundary_class_suffix_plan(
    root: &Node,
    max_limit: u32,
) -> Option<BoundaryClassSuffixCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    let Node::Concatenate(children) = peel(root) else {
        return None;
    };
    let (Some(start), Some(end)) = (children.first(), children.last()) else {
        return None;
    };
    let Node::Boundary(start) = peel(start) else {
        return None;
    };
    let Node::Boundary(end) = peel(end) else {
        return None;
    };
    let body = if children.len() == 3 {
        let Node::Concatenate(body) = peel(&children[1]) else {
            return None;
        };
        body.iter().collect::<Vec<_>>()
    } else {
        children[1..children.len() - 1].iter().collect::<Vec<_>>()
    };
    let [run, suffix] = body.as_slice() else {
        return None;
    };
    let Node::SingleLoop {
        unit: SingleUnit::Set(class),
        min,
        max,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = peel(run)
    else {
        return None;
    };
    if *min == 0 || *min > *max || *max > max_limit {
        return None;
    }
    let suffix = match peel(suffix) {
        Node::One(character) if character.is_ascii() => character.to_string(),
        Node::Multi(text) if text.is_ascii() => text.clone(),
        _ => return None,
    };
    if suffix.is_empty() || suffix.len() > 16 {
        return None;
    }
    Some(BoundaryClassSuffixCount {
        start: *start,
        end: *end,
        class: class.clone(),
        ascii_mask: (!class.negated && !class.has_ops())
            .then(|| ascii_bitmap(class))
            .flatten(),
        min: *min,
        max: *max,
        suffix,
    })
}

pub(in crate::emit) fn boundary_word_suffix_count(root: &Node) -> Option<BoundaryWordSuffixCount> {
    const ASCII_WORD_MASK: u128 = {
        let mut mask = 0u128;
        let mut b = 0u8;
        while b < 128 {
            if b.is_ascii_alphanumeric() || b == b'_' {
                mask |= 1u128 << b;
            }
            b += 1;
        }
        mask
    };

    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn append_literal(node: &Node, output: &mut String) -> bool {
        match peel(node) {
            Node::One(character) if character.is_ascii() => {
                output.push(*character);
                true
            }
            Node::Multi(text) if text.is_ascii() => {
                output.push_str(text);
                true
            }
            _ => false,
        }
    }

    let Node::Concatenate(children) = peel(root) else {
        return None;
    };
    if children.len() < 4 {
        return None;
    }
    let Node::Boundary(boundary) = peel(&children[0]) else {
        return None;
    };
    let unicode_word = match boundary {
        crate::ast::BoundaryKind::Boundary | crate::ast::BoundaryKind::WordStart => true,
        crate::ast::BoundaryKind::EcmaBoundary | crate::ast::BoundaryKind::AsciiWordStart => false,
        _ => return None,
    };
    let first_mask = match peel(&children[1]) {
        Node::One(ch) if ch.is_ascii() => 1u128 << (*ch as u8),
        Node::Set(class)
            if !class.negated
                && !class.has_ops()
                && class_ascii_membership_exact(class)
                && class_matches_no_non_ascii(class) =>
        {
            (0u8..128).fold(0u128, |mask, byte| {
                mask | (u128::from(class.contains(byte as char)) << byte)
            })
        }
        Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min: 1,
            max: 1,
            ..
        } if !class.negated
            && !class.has_ops()
            && class_ascii_membership_exact(class)
            && class_matches_no_non_ascii(class) =>
        {
            (0u8..128).fold(0u128, |mask, byte| {
                mask | (u128::from(class.contains(byte as char)) << byte)
            })
        }
        _ => return None,
    };
    if first_mask == 0 || (first_mask & !ASCII_WORD_MASK) != 0 {
        return None;
    }
    let Node::SingleLoop {
        unit: SingleUnit::Set(run_class),
        min,
        max: INFINITE,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = peel(&children[2])
    else {
        return None;
    };
    let expected_builtin = if unicode_word {
        Builtin::Word
    } else {
        Builtin::AsciiWord
    };
    if run_class.negated
        || run_class.has_ops()
        || run_class.items.as_slice() != [ClassItem::Builtin(expected_builtin)]
    {
        return None;
    }
    let mut suffix = String::new();
    if !children[3..]
        .iter()
        .all(|node| append_literal(node, &mut suffix))
        || suffix.is_empty()
        || suffix.len() > 16
    {
        return None;
    }
    let first_byte = suffix.as_bytes()[0];
    let last_byte = *suffix.as_bytes().last()?;
    if ((ASCII_WORD_MASK >> first_byte) & 1 != 0) || ((ASCII_WORD_MASK >> last_byte) & 1 != 0) {
        return None;
    }
    Some(BoundaryWordSuffixCount {
        unicode_word,
        first_mask,
        min: *min,
        suffix,
    })
}

pub(super) fn boundary_prefixed_class_tail_count(
    root: &Node,
) -> Option<BoundaryPrefixedClassTailCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn append_literal(node: &Node, output: &mut Vec<u8>) -> bool {
        match peel(node) {
            Node::One(character) if character.is_ascii() => {
                output.push(*character as u8);
                true
            }
            Node::Multi(text) if text.is_ascii() => {
                output.extend_from_slice(text.as_bytes());
                true
            }
            _ => false,
        }
    }

    let Node::Concatenate(children) = peel(root) else {
        return None;
    };
    if children.len() < 3 {
        return None;
    }
    let (Some(Node::Boundary(start)), Some(Node::Boundary(end))) =
        (children.first().map(peel), children.last().map(peel))
    else {
        return None;
    };
    let middle = &children[1..children.len() - 1];
    let nodes = if let [inner] = middle
        && let Node::Concatenate(nodes) = peel(inner)
    {
        nodes.as_slice()
    } else {
        middle
    };
    let (tail, prefix_nodes) = nodes.split_last()?;
    let Node::SingleLoop {
        unit: SingleUnit::Set(class),
        min,
        max: INFINITE,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = peel(tail)
    else {
        return None;
    };
    if *min == 0
        || class.negated
        || !class_ascii_membership_exact(class)
        || !class_matches_no_non_ascii(class)
    {
        return None;
    }
    let mut prefix = Vec::new();
    if !prefix_nodes
        .iter()
        .all(|node| append_literal(node, &mut prefix))
        || prefix.len() < 2
    {
        return None;
    }
    let (candidate_offset, &candidate) = prefix
        .iter()
        .enumerate()
        .min_by_key(|(_, byte)| byte_rank(**byte))?;
    Some(BoundaryPrefixedClassTailCount {
        start: *start,
        end: *end,
        candidate,
        candidate_offset,
        prefix,
        class: class.clone(),
        class_mask: ascii_bitmap(class)?,
        min: *min,
    })
}

pub(super) fn suffix_decimal_field_count(root: &Node) -> Option<SuffixDecimalFieldCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn flatten(node: &Node, output: &mut Vec<Node>) {
        match peel(node) {
            Node::Concatenate(nodes) => {
                for node in nodes {
                    flatten(node, output);
                }
            }
            node => output.push(node.clone()),
        }
    }

    fn unbounded_run(node: &Node, min: u32) -> Option<SingleUnit> {
        let Node::SingleLoop {
            unit,
            min: actual_min,
            max: INFINITE,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        } = peel(node)
        else {
            return None;
        };
        (*actual_min == min).then(|| unit.clone())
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

    let mut parts = Vec::new();
    flatten(root, &mut parts);
    let [Node::Boundary(boundary), digits, decimal, rest @ ..] = parts.as_slice() else {
        return None;
    };
    let digits = unbounded_run(digits, 1)?;
    let Node::Loop {
        child,
        min: 0,
        max: 1,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = peel(decimal)
    else {
        return None;
    };
    let Node::Concatenate(decimal_parts) = peel(child) else {
        return None;
    };
    let [separator, fraction] = decimal_parts.as_slice() else {
        return None;
    };
    let Node::One(separator) = peel(separator) else {
        return None;
    };
    if !separator.is_ascii() || unbounded_run(fraction, 1)? != digits {
        return None;
    }

    let (gap, rest) = match rest {
        [gap, rest @ ..] if unbounded_run(gap, 0).is_some_and(|unit| is_whitespace(&unit)) => {
            (unbounded_run(gap, 0), rest)
        }
        rest => (None, rest),
    };
    let [marker, tail @ ..] = rest else {
        return None;
    };
    let Node::One(marker) = peel(marker) else {
        return None;
    };
    if !marker.is_ascii() {
        return None;
    }
    let tail = match tail {
        [] => None,
        [tail, anchor] => {
            let tail = unbounded_run(tail, 0)?;
            let Node::Anchor(anchor @ (AnchorKind::End | AnchorKind::EndZ)) = peel(anchor) else {
                return None;
            };
            Some((tail, *anchor))
        }
        _ => return None,
    };
    Some(SuffixDecimalFieldCount {
        boundary: *boundary,
        digits,
        decimal_separator: *separator as u8,
        gap,
        marker: *marker as u8,
        tail,
    })
}

pub(super) fn reverse_units_disjoint(left: &SingleUnit, right: &SingleUnit) -> bool {
    if crate::reduce::classes_disjoint(
        &crate::reduce::unit_to_class(left),
        &crate::reduce::unit_to_class(right),
    ) {
        return true;
    }
    let category = |unit: &SingleUnit| {
        let SingleUnit::Set(class) = unit else {
            return None;
        };
        let [ClassItem::Builtin(builtin)] = class.items.as_slice() else {
            return None;
        };
        if class.negated || class.has_ops() {
            return None;
        }
        match builtin {
            Builtin::Digit | Builtin::AsciiDigit => Some(0),
            Builtin::Space | Builtin::AsciiSpace | Builtin::PythonSpace => Some(1),
            _ => None,
        }
    };
    if matches!(
        (category(left), category(right)),
        (Some(0), Some(1)) | (Some(1), Some(0))
    ) {
        return true;
    }
    let finite_disjoint = |finite: &SingleUnit, category: &SingleUnit| {
        let SingleUnit::Set(category) = category else {
            return false;
        };
        if category.negated || category.has_ops() {
            return false;
        }
        let [ClassItem::Builtin(builtin)] = category.items.as_slice() else {
            return false;
        };
        let class = crate::reduce::unit_to_class(finite);
        if class.negated || class.has_ops() {
            return false;
        }
        class.items.iter().all(|item| {
            let ClassItem::Range(start, end) = item else {
                return false;
            };
            let count = u32::from(*end) - u32::from(*start) + 1;
            count <= 32
                && (*start..=*end).all(|ch| !crate::char_class::builtin_contains(builtin, ch))
        })
    };
    finite_disjoint(left, right) || finite_disjoint(right, left)
}

pub(super) fn reverse_numeric_field_count(root: &Node) -> Option<ReverseNumericFieldCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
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

    fn piece(node: &Node) -> Option<ReverseNumericPiece> {
        match peel(node) {
            Node::SingleLoop { unit, min, max, .. } => Some(ReverseNumericPiece {
                unit: unit.clone(),
                min: *min,
                max: *max,
            }),
            node => Some(ReverseNumericPiece {
                unit: unit(node)?,
                min: 1,
                max: 1,
            }),
        }
    }

    fn disjoint(left: &SingleUnit, right: &SingleUnit) -> bool {
        reverse_units_disjoint(left, right)
    }

    fn deterministic(pieces: &[ReverseNumericPiece]) -> bool {
        pieces.windows(2).all(|pair| {
            let current = &pair[0];
            let next = &pair[1];
            current.min == current.max || disjoint(&current.unit, &next.unit)
        })
    }
    let Node::Concatenate(children) = peel(root) else {
        return None;
    };
    let (last, body) = children.split_last()?;
    let Node::Anchor(anchor) = peel(last) else {
        return None;
    };
    if !matches!(
        anchor,
        AnchorKind::End | AnchorKind::EndZ | AnchorKind::EndZAny(_)
    ) {
        return None;
    }

    if body.len() == 5 {
        let leading = piece(&body[0])?;
        let marker = piece(&body[1])?;
        let gap = piece(&body[2])?;
        let digits = piece(&body[3])?;
        let trailing = piece(&body[4])?;
        if leading.min == 0
            && leading.max == INFINITE
            && marker.min == 1
            && marker.max == 1
            && gap.min == 0
            && gap.max <= 1
            && digits.min > 0
            && digits.max == INFINITE
            && trailing.min == 0
            && trailing.max == INFINITE
        {
            let pieces = vec![trailing, digits, gap, marker];
            if deterministic(&pieces) {
                return Some(ReverseNumericFieldCount {
                    anchor: *anchor,
                    pieces,
                    prefix: ReverseNumericPrefix::Any,
                });
            }
        }
    }

    if body.len() == 7 {
        let Node::Alternate(prefixes) = peel(&body[0]) else {
            return None;
        };
        let boundary_unit = prefixes.iter().find_map(unit)?;
        if !prefixes
            .iter()
            .any(|branch| matches!(peel(branch), Node::Anchor(AnchorKind::Beginning)))
        {
            return None;
        }
        let optional_prefix = piece(&body[1])?;
        let integer = piece(&body[2])?;
        let separator = piece(&body[3])?;
        let fraction = piece(&body[4])?;
        let optional_suffix = piece(&body[5])?;
        let trailing = piece(&body[6])?;
        if optional_prefix.min == 0
            && optional_prefix.max <= 1
            && integer.min > 0
            && integer.max == INFINITE
            && separator.min == 1
            && separator.max == 1
            && fraction.min == fraction.max
            && (1..=8).contains(&fraction.min)
            && optional_suffix.min == 0
            && optional_suffix.max <= 1
            && trailing.min == 0
            && trailing.max == INFINITE
        {
            let pieces = vec![
                trailing,
                optional_suffix,
                fraction,
                separator,
                integer,
                optional_prefix,
            ];
            if deterministic(&pieces) {
                return Some(ReverseNumericFieldCount {
                    anchor: *anchor,
                    pieces,
                    prefix: ReverseNumericPrefix::BeginningOrUnit(boundary_unit),
                });
            }
        }
    }
    None
}

pub(super) fn reverse_end_finite_count(root: &Node) -> Option<ReverseEndFiniteCount> {
    const MAX_BRANCHES: usize = 32;
    const MAX_PIECES: usize = 16;

    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn append(
        left: Vec<Vec<ReverseEndFinitePiece>>,
        right: Vec<Vec<ReverseEndFinitePiece>>,
    ) -> Option<Vec<Vec<ReverseEndFinitePiece>>> {
        if left.len().checked_mul(right.len())? > MAX_BRANCHES {
            return None;
        }
        let mut product = Vec::with_capacity(left.len() * right.len());
        for left in &left {
            for right in &right {
                if left.len().checked_add(right.len())? > MAX_PIECES {
                    return None;
                }
                let mut branch = Vec::with_capacity(left.len() + right.len());
                for piece in left {
                    branch.push(match piece {
                        ReverseEndFinitePiece::Literal(text) => {
                            ReverseEndFinitePiece::Literal(text.clone())
                        }
                        ReverseEndFinitePiece::ExactRun(unit, width) => {
                            ReverseEndFinitePiece::ExactRun(unit.clone(), *width)
                        }
                    });
                }
                for piece in right {
                    branch.push(match piece {
                        ReverseEndFinitePiece::Literal(text) => {
                            ReverseEndFinitePiece::Literal(text.clone())
                        }
                        ReverseEndFinitePiece::ExactRun(unit, width) => {
                            ReverseEndFinitePiece::ExactRun(unit.clone(), *width)
                        }
                    });
                }
                product.push(branch);
            }
        }
        Some(product)
    }

    fn expand(node: &Node) -> Option<Vec<Vec<ReverseEndFinitePiece>>> {
        if let Some((literal, false)) = pure_literal(peel(node))
            && !literal.is_empty()
        {
            return Some(vec![vec![ReverseEndFinitePiece::Literal(literal)]]);
        }
        match peel(node) {
            Node::One(character) => Some(vec![vec![ReverseEndFinitePiece::Literal(
                character.to_string(),
            )]]),
            Node::Set(class) => Some(vec![vec![ReverseEndFinitePiece::ExactRun(
                SingleUnit::Set(class.clone()),
                1,
            )]]),
            Node::SingleLoop { unit, min, max, .. } if min == max && (1..=16).contains(min) => {
                Some(vec![vec![ReverseEndFinitePiece::ExactRun(
                    unit.clone(),
                    *min,
                )]])
            }
            Node::Concatenate(children) => {
                let mut branches = vec![Vec::new()];
                for child in children {
                    branches = append(branches, expand(child)?)?;
                }
                Some(branches)
            }
            Node::Alternate(alternatives) => {
                let mut branches = Vec::new();
                for alternative in alternatives {
                    branches.extend(expand(alternative)?);
                    if branches.len() > MAX_BRANCHES {
                        return None;
                    }
                }
                Some(branches)
            }
            Node::Loop {
                child,
                min: 0,
                max: 1,
                kind,
            } => {
                let expanded = expand(child)?;
                if expanded.len() + 1 > MAX_BRANCHES {
                    return None;
                }
                if *kind == LoopKind::Lazy {
                    let mut branches = vec![Vec::new()];
                    branches.extend(expanded);
                    Some(branches)
                } else {
                    let mut branches = expanded;
                    branches.push(Vec::new());
                    Some(branches)
                }
            }
            _ => None,
        }
    }

    let Node::Concatenate(children) = peel(root) else {
        return None;
    };
    let (last, body) = children.split_last()?;
    let Node::Anchor(anchor) = peel(last) else {
        return None;
    };
    // Returning one Boolean result is sound only when every match shares one end.
    if *anchor != AnchorKind::End || body.is_empty() {
        return None;
    }
    let body = if let [body] = body {
        body.clone()
    } else {
        Node::Concatenate(body.to_vec())
    };
    if let Some((literals, case_insensitive)) =
        as_pure_literal_set(&body).map(RequiredLiteralSet::into_parts)
        && literals.len() <= MAX_BRANCHES
    {
        return Some(ReverseEndFiniteCount {
            anchor: *anchor,
            branches: literals
                .into_iter()
                .map(|literal| vec![ReverseEndFinitePiece::Literal(literal)])
                .collect(),
            case_insensitive,
        });
    }
    let branches = expand(&body)?;
    (!branches.is_empty()).then_some(ReverseEndFiniteCount {
        anchor: *anchor,
        branches,
        case_insensitive: false,
    })
}

pub(super) fn independent_end_literal_count(root: &Node) -> Option<IndependentEndLiteralCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    let Node::Alternate(alternatives) = peel(root) else {
        return None;
    };
    if alternatives.len() < 2 || alternatives.len() > 16 {
        return None;
    }
    let mut branches = Vec::new();
    let mut sensitivity = None;
    let mut saw_start_anchor = false;
    let mut saw_unanchored_start = false;
    for alternative in alternatives {
        let Node::Concatenate(children) = peel(alternative) else {
            return None;
        };
        let (last, mut body) = children.split_last()?;
        let Node::Anchor(
            end_anchor @ (AnchorKind::End | AnchorKind::EndZ | AnchorKind::EndZAny(_)),
        ) = peel(last)
        else {
            return None;
        };
        let start_anchored = matches!(
            body.first().map(peel),
            Some(Node::Anchor(AnchorKind::Beginning))
        );
        if start_anchored {
            body = &body[1..];
            saw_start_anchor = true;
        } else {
            saw_unanchored_start = true;
        }
        if body.is_empty() {
            return None;
        }
        let body = if let [body] = body {
            (*body).clone()
        } else {
            Node::Concatenate(body.to_vec())
        };
        let (literals, ci) = as_pure_literal_set(&body)?.into_parts();
        if literals.is_empty() || literals.iter().any(String::is_empty) {
            return None;
        }
        match sensitivity {
            Some(previous) if previous != ci => return None,
            Some(_) => {}
            None => sensitivity = Some(ci),
        }
        for literal in literals {
            branches.push(IndependentEndLiteralBranch {
                literal,
                start_anchored,
                end_anchor: *end_anchor,
            });
            if branches.len() > 32 {
                return None;
            }
        }
    }
    (saw_start_anchor && saw_unanchored_start).then_some(IndependentEndLiteralCount {
        branches,
        case_insensitive: sensitivity.unwrap_or(false),
    })
}

pub(super) fn reverse_field_chains(root: &Node) -> Option<Vec<(Vec<ReverseFieldPiece>, usize)>> {
    fn capture_child(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } => capture_child(child),
            _ => node,
        }
    }

    fn expand(node: &Node) -> Option<Vec<Vec<Node>>> {
        match capture_child(node) {
            Node::Concatenate(children) => {
                let mut branches = vec![Vec::new()];
                for child in children {
                    let tails = expand(child)?;
                    if branches.len() * tails.len() > 16 {
                        return None;
                    }
                    branches = branches
                        .iter()
                        .flat_map(|prefix| {
                            tails.iter().map(|tail| {
                                let mut branch = prefix.clone();
                                branch.extend(tail.iter().cloned());
                                branch
                            })
                        })
                        .collect();
                }
                Some(branches)
            }
            Node::Alternate(children) => {
                let mut branches = Vec::new();
                for child in children {
                    branches.extend(expand(child)?);
                    if branches.len() > 16 {
                        return None;
                    }
                }
                Some(branches)
            }
            node => Some(vec![vec![node.clone()]]),
        }
    }

    fn disjoint(left: &SingleUnit, right: &SingleUnit) -> bool {
        let negated_builtin = |unit: &SingleUnit| {
            let class = crate::reduce::unit_to_class(unit);
            class.negated && matches!(class.items.as_slice(), [ClassItem::Builtin(_)])
        };
        if !negated_builtin(left) && !negated_builtin(right) && reverse_units_disjoint(left, right)
        {
            return true;
        }
        let excludes = |negative: &SingleUnit, positive: &SingleUnit| {
            let (SingleUnit::Set(negative), SingleUnit::Set(positive)) = (negative, positive)
            else {
                return false;
            };
            negative.negated
                && !negative.has_ops()
                && !positive.negated
                && !positive.has_ops()
                && positive
                    .items
                    .iter()
                    .all(|item| negative.items.contains(item))
        };
        excludes(left, right) || excludes(right, left)
    }

    let raw = expand(root)?;
    if !(2..=16).contains(&raw.len()) {
        return None;
    }
    let mut branches = Vec::new();
    for nodes in raw {
        let (last, body) = nodes.split_last()?;
        if !matches!(last, Node::Anchor(AnchorKind::End)) {
            return None;
        }
        let mut pieces = Vec::new();
        let mut runs = 0;
        for node in body {
            if let Node::SingleLoop {
                unit,
                min: min @ (0 | 1),
                max: INFINITE,
                ..
            } = node
            {
                let class = crate::reduce::unit_to_class(unit);
                if class.has_ops()
                    || class
                        .items
                        .iter()
                        .any(|item| matches!(item, ClassItem::Builtin(Builtin::CaseFolded { .. })))
                {
                    return None;
                }
                pieces.push(ReverseFieldPiece::Run {
                    unit: unit.clone(),
                    min: *min,
                });
                runs += 1;
            } else if let Node::Set(class) = node {
                if class.has_ops()
                    || class
                        .items
                        .iter()
                        .any(|item| matches!(item, ClassItem::Builtin(Builtin::CaseFolded { .. })))
                {
                    return None;
                }
                pieces.push(ReverseFieldPiece::Unit(SingleUnit::Set(class.clone())));
            } else {
                let (literals, false) = as_pure_literal_set(node)?.into_parts() else {
                    return None;
                };
                let [literal] = literals.as_slice() else {
                    return None;
                };
                if literal.is_empty() {
                    return None;
                }
                if let Some(ReverseFieldPiece::Literal(previous)) = pieces.last_mut() {
                    previous.push_str(literal);
                } else {
                    pieces.push(ReverseFieldPiece::Literal(literal.clone()));
                }
            }
        }
        if runs < 2
            || pieces.len() > 16
            || !matches!(pieces.first(), Some(ReverseFieldPiece::Literal(_)))
            || !matches!(pieces.last(), Some(ReverseFieldPiece::Run { min: 0, .. }))
            || !pieces
                .iter()
                .any(|piece| matches!(piece, ReverseFieldPiece::Run { min: 1, .. }))
        {
            return None;
        }
        let mut overlaps = 0;
        for pair in pieces.windows(2) {
            let proven = match (&pair[0], &pair[1]) {
                (
                    ReverseFieldPiece::Run { unit: left, .. },
                    ReverseFieldPiece::Run { unit: right, .. },
                ) => disjoint(left, right),
                (ReverseFieldPiece::Unit(left), ReverseFieldPiece::Run { unit: right, .. })
                | (ReverseFieldPiece::Run { unit: left, .. }, ReverseFieldPiece::Unit(right)) => {
                    disjoint(left, right)
                }
                (ReverseFieldPiece::Literal(literal), ReverseFieldPiece::Run { unit, .. }) => {
                    if crate::reduce::unit_to_class(unit).contains(literal.chars().next_back()?) {
                        if !matches!(pair[1], ReverseFieldPiece::Run { min: 1, .. }) {
                            return None;
                        }
                        overlaps += 1;
                    }
                    true
                }
                (ReverseFieldPiece::Run { unit, .. }, ReverseFieldPiece::Literal(literal)) => {
                    !crate::reduce::unit_to_class(unit).contains(literal.chars().next()?)
                }
                _ => true,
            };
            if !proven {
                return None;
            }
        }
        if overlaps != 1 {
            return None;
        }
        let overlap = pieces.windows(2).position(|pair| matches!(
            pair,
            [ReverseFieldPiece::Literal(text), ReverseFieldPiece::Run { unit, min: 1 }]
                if crate::reduce::unit_to_class(unit).contains(text.chars().next_back().unwrap())
        ))?;
        let ReverseFieldPiece::Run { unit: field, .. } = &pieces[overlap + 1] else {
            return None;
        };
        let ReverseFieldPiece::Literal(literal) = &pieces[overlap] else {
            return None;
        };
        if literal.len() < 2 {
            return None;
        }
        // Prefix retries cannot rescan the field: their runs exclude every field scalar.
        if pieces[..overlap].iter().any(|piece| {
            matches!(
                piece, ReverseFieldPiece::Run { unit, .. } if !disjoint(unit, field)
            )
        }) {
            return None;
        }
        branches.push((pieces, overlap));
    }
    Some(branches)
}

pub(super) fn reverse_end_word_count(root: &Node) -> Option<ReverseEndWordCount> {
    fn capture_child(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } => capture_child(child),
            _ => node,
        }
    }
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }
    fn unit(node: &Node) -> Option<SingleUnit> {
        match peel(node) {
            Node::One(character) => Some(SingleUnit::One(*character)),
            Node::Set(class) => Some(SingleUnit::Set(class.clone())),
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
        matches!(
            builtin(unit),
            Some(Builtin::Word | Builtin::AsciiWord | Builtin::PythonWord | Builtin::DotNetWord)
        )
    }
    fn unbounded_loop(node: &Node, min: u32) -> Option<SingleUnit> {
        let Node::SingleLoop {
            unit,
            min: actual_min,
            max: INFINITE,
            ..
        } = peel(node)
        else {
            return None;
        };
        (*actual_min == min).then(|| unit.clone())
    }
    fn literal(node: &Node) -> Option<String> {
        match peel(node) {
            Node::One(character) => Some(character.to_string()),
            Node::Multi(text) if !text.is_empty() => Some(text.clone()),
            Node::Concatenate(children) => {
                let mut text = String::new();
                for child in children {
                    text.push_str(&literal(child)?);
                }
                (!text.is_empty()).then_some(text)
            }
            _ => None,
        }
    }
    fn prefix_first_bytes(unit: &SingleUnit) -> Vec<u8> {
        let class = crate::reduce::unit_to_class(unit);
        if class.negated || class.has_ops() {
            return Vec::new();
        }
        let mut bytes = Vec::new();
        for item in &class.items {
            let ClassItem::Range(start, end) = item else {
                return Vec::new();
            };
            if !start.is_ascii() || !end.is_ascii() {
                return Vec::new();
            }
            let count = u32::from(*end) - u32::from(*start) + 1;
            if count > 8 {
                return Vec::new();
            }
            bytes.extend((*start as u8)..=(*end as u8));
        }
        bytes.sort_unstable();
        bytes.dedup();
        bytes
    }
    fn finite_disjoint_from(unit: &SingleUnit, category: &SingleUnit) -> bool {
        let Some(builtin) = builtin(category) else {
            return false;
        };
        let class = crate::reduce::unit_to_class(unit);
        if class.negated || class.has_ops() {
            return false;
        }
        class.items.iter().all(|item| {
            let ClassItem::Range(start, end) = item else {
                return false;
            };
            let count = u32::from(*end) - u32::from(*start) + 1;
            count <= 32
                && (*start..=*end).all(|ch| !crate::char_class::builtin_contains(builtin, ch))
        })
    }

    if let Some(branches) = reverse_field_chains(root) {
        return Some(ReverseEndWordCount::FieldChains(branches));
    }

    let Node::Concatenate(children) = peel(root) else {
        return None;
    };
    let (last, body) = children.split_last()?;
    let Node::Anchor(anchor) = peel(last) else {
        return None;
    };
    if !matches!(
        anchor,
        AnchorKind::End | AnchorKind::EndZ | AnchorKind::EndZAny(_)
    ) {
        return None;
    }

    if matches!(anchor, AnchorKind::End)
        && matches!(capture_child(root), Node::Concatenate(_))
        && let [opener, marker, digits, segments, release] = body
        && let Some(opener) = unit(capture_child(opener))
        && let Node::SingleLoop {
            unit: SingleUnit::One(marker),
            min: 0,
            max: 1,
            ..
        } = capture_child(marker)
        && marker.is_ascii()
        && matches!(capture_child(digits), Node::SingleLoop { .. })
        && let Some(digits) = unbounded_loop(capture_child(digits), 1)
        && let Node::Loop {
            child: segment,
            min: 0,
            max: INFINITE,
            kind: LoopKind::Greedy | LoopKind::Lazy,
        } = capture_child(segments)
        && let Node::Concatenate(segment) = capture_child(segment)
        && let [separator, segment_digits] = segment.as_slice()
        && let Node::One(separator) = capture_child(separator)
        && separator.is_ascii()
        && matches!(capture_child(segment_digits), Node::SingleLoop { .. })
        && unbounded_loop(capture_child(segment_digits), 1).as_ref() == Some(&digits)
        && let Node::Loop {
            child: release,
            min: 0,
            max: 1,
            kind: LoopKind::Greedy | LoopKind::Lazy,
        } = capture_child(release)
        && let Node::Concatenate(release) = capture_child(release)
        && let [delimiter, release_unit, optional] = release.as_slice()
        && let Node::One(delimiter) = capture_child(delimiter)
        && delimiter.is_ascii()
        && matches!(capture_child(release_unit), Node::SingleLoop { .. })
        && let Some(release_unit) = unbounded_loop(capture_child(release_unit), 1)
        && let Node::Loop {
            child: optional,
            min: 0,
            max: 1,
            kind: LoopKind::Greedy | LoopKind::Lazy,
        } = capture_child(optional)
        && let Node::Concatenate(optional) = capture_child(optional)
        && let [optional_separator, optional_digits] = optional.as_slice()
        && matches!(capture_child(optional_separator), Node::One(byte) if byte == separator)
        && matches!(capture_child(optional_digits), Node::SingleLoop { .. })
        && unbounded_loop(capture_child(optional_digits), 1).as_ref() == Some(&digits)
    {
        let openers = prefix_first_bytes(&opener);
        let release_class = crate::reduce::unit_to_class(&release_unit);
        let digits_class = crate::reduce::unit_to_class(&digits);
        let ascii_ranges = |class: &CharClass| {
            !class.negated
                && !class.has_ops()
                && class.items.iter().all(|item| {
                    matches!(item,
                    ClassItem::Range(_, last) if last.is_ascii())
                })
        };
        if (1..=8).contains(&openers.len())
            && marker != separator
            && delimiter != separator
            && openers
                .iter()
                .all(|byte| *byte != *marker as u8 && *byte != *separator as u8)
            && ascii_ranges(&release_class)
            && (matches!(builtin(&digits), Some(Builtin::Digit | Builtin::AsciiDigit))
                || ascii_ranges(&digits_class))
            && !digits_class.contains(*marker)
            && !digits_class.contains(*separator)
            && !digits_class.contains(*delimiter)
            && !release_class.contains(*separator)
            && !release_class.contains(*delimiter)
            && openers
                .iter()
                .all(|byte| !digits_class.contains(*byte as char))
        {
            return Some(ReverseEndWordCount::SegmentedSuffix {
                openers,
                marker: *marker as u8,
                separator: *separator as u8,
                digits,
                release: release_unit,
                release_delimiter: *delimiter as u8,
            });
        }
    }

    if matches!(anchor, AnchorKind::End)
        && let [sign, first, optional, last] = body
        && let Some(sign) = unit(capture_child(sign))
        && let Node::SingleLoop {
            unit: digits,
            min: 1,
            max: INFINITE,
            kind: LoopKind::Greedy | LoopKind::Lazy,
        } = capture_child(first)
        && let Node::SingleLoop {
            unit: last_digits,
            min: 1,
            max: INFINITE,
            ..
        } = capture_child(last)
        && digits == last_digits
        && let Node::SingleLoop {
            unit: SingleUnit::One(separator),
            min: 0,
            max: 1,
            ..
        } = capture_child(optional)
        && separator.is_ascii()
        && matches!(capture_child(root), Node::Concatenate(_))
        && (matches!(builtin(digits), Some(Builtin::Digit | Builtin::AsciiDigit))
            || matches!(digits, SingleUnit::Set(class)
                if !class.negated && !class.has_ops()
                    && class.items.iter().all(|item| matches!(item, ClassItem::Range(_, last) if last.is_ascii()))))
    {
        let signs = prefix_first_bytes(&sign);
        if (1..=8).contains(&signs.len())
            && reverse_units_disjoint(&sign, digits)
            && reverse_units_disjoint(&SingleUnit::One(*separator), digits)
        {
            return Some(ReverseEndWordCount::OptionalSeparatorPair {
                signs,
                digits: digits.clone(),
                separator: *separator as u8,
            });
        }
    }

    if matches!(anchor, AnchorKind::End)
        && let [repeat] = body
        && let Node::Loop {
            child,
            min: 1,
            max: INFINITE,
            kind: LoopKind::Greedy | LoopKind::Lazy,
        } = capture_child(repeat)
        && let Node::Concatenate(parts) = capture_child(child)
        && let [delimiter, tail] = parts.as_slice()
        && let Some(delimiter) = unit(capture_child(delimiter))
        && let Node::SingleLoop {
            unit: tail,
            min: 0,
            max: INFINITE,
            kind: LoopKind::Greedy | LoopKind::Lazy | LoopKind::Atomic,
        } = capture_child(tail)
    {
        let class = crate::reduce::unit_to_class(&delimiter);
        if !class.negated && !class.has_ops() {
            let mut delimiters = Vec::new();
            for item in &class.items {
                let ClassItem::Range(first, last) = item else {
                    return None;
                };
                if !first.is_ascii() || !last.is_ascii() {
                    return None;
                }
                delimiters.extend((*first as u8)..=(*last as u8));
            }
            delimiters.sort_unstable();
            delimiters.dedup();
            let tail_class = crate::reduce::unit_to_class(tail);
            if (1..=8).contains(&delimiters.len())
                && delimiters
                    .iter()
                    .all(|&byte| !tail_class.contains(byte as char))
            {
                return Some(ReverseEndWordCount::RepeatedTail {
                    delimiters,
                    tail: tail.clone(),
                });
            }
        }
    }

    if matches!(anchor, AnchorKind::End)
        && let [leading, keywords, separator, digits, marker] = body
        && let Some(leading) = unbounded_loop(leading, 1)
        && let Some(separator) = unbounded_loop(separator, 1)
        && let Some(digits) = unbounded_loop(digits, 1)
        && let Node::SingleLoop {
            unit: SingleUnit::One(marker),
            min: 0,
            max: 1,
            ..
        } = peel(marker)
        && marker.is_ascii()
        && let Some(literals) = as_pure_literal_set(keywords)
    {
        let (literals, folded) = literals.into_parts();
        if !folded
            && literals.iter().all(|literal| {
                !literal.is_empty()
                    && reverse_units_disjoint(
                        &leading,
                        &SingleUnit::One(literal.chars().next().unwrap()),
                    )
                    && reverse_units_disjoint(
                        &separator,
                        &SingleUnit::One(literal.chars().next_back().unwrap()),
                    )
            })
            && reverse_units_disjoint(&separator, &digits)
            && reverse_units_disjoint(&digits, &SingleUnit::One(*marker))
        {
            return Some(ReverseEndWordCount::NumericSuffix {
                leading,
                literals,
                separator,
                digits,
                marker: *marker as u8,
            });
        }
    }

    if let [Node::Boundary(boundary), alternatives, trailing] = body {
        let Node::Alternate(branches) = peel(alternatives) else {
            return None;
        };
        let literals = branches.iter().map(literal).collect::<Option<Vec<_>>>()?;
        let whitespace = unbounded_loop(trailing, 0)?;
        if (2..=32).contains(&literals.len())
            && literals.iter().all(|text| text.len() <= 32)
            && is_whitespace(&whitespace)
        {
            return Some(ReverseEndWordCount::Keywords {
                anchor: *anchor,
                boundary: *boundary,
                literals,
                whitespace,
            });
        }
    }

    if body.len() >= 4 {
        let (prefix, tail) = body.split_at(body.len() - 3);
        let separator = unbounded_loop(&tail[0], 1)?;
        let word = unbounded_loop(&tail[1], 1)?;
        let trailing = unbounded_loop(&tail[2], 0)?;
        if separator == trailing
            && is_whitespace(&separator)
            && is_word(&word)
            && (2..=32).contains(&prefix.len())
        {
            let prefix = prefix.iter().map(unit).collect::<Option<Vec<_>>>()?;
            if !finite_disjoint_from(prefix.last()?, &separator) {
                return None;
            }
            let prefix_first_bytes = prefix_first_bytes(prefix.first()?);
            return Some(ReverseEndWordCount::FixedWord {
                anchor: *anchor,
                prefix,
                prefix_first_bytes,
                whitespace: separator,
                word,
            });
        }
    }
    None
}

pub(in crate::emit) fn boundary_digit_marker_suffix_count(
    root: &Node,
) -> Option<BoundaryDigitMarkerSuffixCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn unit(node: &Node) -> Option<SingleUnit> {
        match peel(node) {
            Node::One(character) => Some(SingleUnit::One(*character)),
            Node::Set(class) => Some(SingleUnit::Set(class.clone())),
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

    fn is_digit(unit: &SingleUnit) -> bool {
        matches!(builtin(unit), Some(Builtin::Digit | Builtin::AsciiDigit))
    }

    fn is_whitespace(unit: &SingleUnit) -> bool {
        matches!(
            builtin(unit),
            Some(Builtin::Space | Builtin::AsciiSpace | Builtin::PythonSpace)
        )
    }

    fn finite_unit(unit: &SingleUnit) -> bool {
        let class = crate::reduce::unit_to_class(unit);
        !class.negated
            && !class.has_ops()
            && class.items.iter().all(|item| {
                matches!(
                    item,
                    ClassItem::Range(start, end)
                        if u32::from(*end) - u32::from(*start) < 32
                )
            })
    }

    fn finite_disjoint_from(unit: &SingleUnit, category: &SingleUnit) -> bool {
        let Some(builtin) = builtin(category) else {
            return false;
        };
        let class = crate::reduce::unit_to_class(unit);
        !class.negated
            && !class.has_ops()
            && class.items.iter().all(|item| {
                let ClassItem::Range(start, end) = item else {
                    return false;
                };
                let count = u32::from(*end) - u32::from(*start) + 1;
                count <= 32
                    && (*start..=*end)
                        .all(|character| !crate::char_class::builtin_contains(builtin, character))
            })
    }

    fn branch_units(node: &Node) -> Option<Vec<SingleUnit>> {
        match peel(node) {
            Node::Concatenate(children) => children.iter().map(unit).collect(),
            node => Some(vec![unit(node)?]),
        }
    }

    fn first_bytes(unit: &SingleUnit) -> Vec<u8> {
        let class = crate::reduce::unit_to_class(unit);
        if class.negated || class.has_ops() {
            return Vec::new();
        }
        let mut bytes = Vec::new();
        for item in &class.items {
            let ClassItem::Range(start, end) = item else {
                return Vec::new();
            };
            let count = u32::from(*end) - u32::from(*start) + 1;
            if count > 32 {
                return Vec::new();
            }
            for character in *start..=*end {
                let mut encoded = [0u8; 4];
                bytes.push(character.encode_utf8(&mut encoded).as_bytes()[0]);
            }
        }
        bytes.sort_unstable();
        bytes.dedup();
        bytes
    }

    let Node::Concatenate(children) = peel(root) else {
        return None;
    };
    let [
        Node::Boundary(start),
        digits,
        marker,
        whitespace,
        suffixes,
        Node::Boundary(end),
    ] = children.as_slice()
    else {
        return None;
    };
    let Node::SingleLoop {
        unit: digit_unit,
        min: digit_min,
        max: INFINITE,
        ..
    } = peel(digits)
    else {
        return None;
    };
    let Node::SingleLoop {
        unit: whitespace_unit,
        min: 0,
        max: INFINITE,
        ..
    } = peel(whitespace)
    else {
        return None;
    };
    let Node::Alternate(branches) = peel(suffixes) else {
        return None;
    };
    let marker = unit(marker)?;
    if *digit_min == 0
        || !is_digit(digit_unit)
        || !is_whitespace(whitespace_unit)
        || !finite_unit(&marker)
        || !(2..=16).contains(&branches.len())
    {
        return None;
    }
    let suffixes = branches
        .iter()
        .map(branch_units)
        .collect::<Option<Vec<_>>>()?;
    if suffixes
        .iter()
        .any(|branch| branch.is_empty() || branch.len() > 32 || !branch.iter().all(finite_unit))
        || !finite_disjoint_from(&marker, whitespace_unit)
        || suffixes
            .iter()
            .any(|branch| !finite_disjoint_from(&branch[0], whitespace_unit))
    {
        return None;
    }
    let first_bytes = first_bytes(&marker);
    (!first_bytes.is_empty()).then_some(BoundaryDigitMarkerSuffixCount {
        start: *start,
        end: *end,
        digits: digit_unit.clone(),
        marker,
        whitespace: whitespace_unit.clone(),
        suffixes,
        first_bytes,
    })
}

pub(super) fn reverse_alternative_run_count(root: &Node) -> Option<ReverseAlternativeRunCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn unit(node: &Node) -> Option<SingleUnit> {
        match peel(node) {
            Node::One(character) => Some(SingleUnit::One(*character)),
            Node::Set(class) => Some(SingleUnit::Set(class.clone())),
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

    fn disjoint_from_whitespace(unit: &SingleUnit, whitespace: &SingleUnit) -> bool {
        if matches!(
            builtin(unit),
            Some(
                Builtin::Digit
                    | Builtin::AsciiDigit
                    | Builtin::Word
                    | Builtin::AsciiWord
                    | Builtin::PythonWord
                    | Builtin::DotNetWord
            )
        ) {
            return true;
        }
        let Some(space) = builtin(whitespace) else {
            return false;
        };
        let class = crate::reduce::unit_to_class(unit);
        !class.negated
            && !class.has_ops()
            && class.items.iter().all(|item| {
                let ClassItem::Range(start, end) = item else {
                    return false;
                };
                let count = u32::from(*end) - u32::from(*start) + 1;
                count <= 32
                    && (*start..=*end)
                        .all(|character| !crate::char_class::builtin_contains(space, character))
            })
    }

    let Node::Concatenate(children) = peel(root) else {
        return None;
    };
    let [prefix, alternatives, trailing, anchor] = children.as_slice() else {
        return None;
    };
    let Node::Alternate(prefixes) = peel(prefix) else {
        return None;
    };
    if !prefixes
        .iter()
        .any(|branch| matches!(peel(branch), Node::Anchor(AnchorKind::Beginning)))
    {
        return None;
    }
    let prefix = prefixes.iter().find_map(unit)?;
    let Node::Alternate(branches) = peel(alternatives) else {
        return None;
    };
    let Node::SingleLoop {
        unit: trailing,
        min: 0,
        max: INFINITE,
        ..
    } = peel(trailing)
    else {
        return None;
    };
    let Node::Anchor(anchor) = peel(anchor) else {
        return None;
    };
    if !matches!(
        anchor,
        AnchorKind::End | AnchorKind::EndZ | AnchorKind::EndZAny(_)
    ) || prefix != *trailing
        || !is_whitespace(trailing)
        || !(2..=8).contains(&branches.len())
    {
        return None;
    }
    let branches = branches
        .iter()
        .map(|branch| {
            let Node::SingleLoop { unit, min, max, .. } = peel(branch) else {
                return None;
            };
            (*min > 0 && (*max == INFINITE || *max <= 8)).then(|| ReverseAlternativeRunBranch {
                unit: unit.clone(),
                min: *min,
                max: *max,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    if !branches.iter().any(|branch| branch.max == INFINITE)
        || !branches.iter().any(|branch| branch.max != INFINITE)
        || !branches
            .iter()
            .all(|branch| disjoint_from_whitespace(&branch.unit, trailing))
    {
        return None;
    }
    Some(ReverseAlternativeRunCount {
        anchor: *anchor,
        prefix,
        trailing: trailing.clone(),
        branches,
    })
}

pub(super) fn reverse_end_class_field_count(root: &Node) -> Option<ReverseEndClassFieldCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn unit(node: &Node) -> Option<SingleUnit> {
        match peel(node) {
            Node::One(character) => Some(SingleUnit::One(*character)),
            Node::Set(class) => Some(SingleUnit::Set(class.clone())),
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

    fn disjoint(left: &SingleUnit, right: &SingleUnit) -> bool {
        if crate::reduce::classes_disjoint(
            &crate::reduce::unit_to_class(left),
            &crate::reduce::unit_to_class(right),
        ) {
            return true;
        }
        let Some(builtin) = builtin(right) else {
            return false;
        };
        let class = crate::reduce::unit_to_class(left);
        !class.negated
            && !class.has_ops()
            && class.items.iter().all(|item| {
                let ClassItem::Range(start, end) = item else {
                    return false;
                };
                let count = u32::from(*end) - u32::from(*start) + 1;
                count <= 32
                    && (*start..=*end)
                        .all(|character| !crate::char_class::builtin_contains(builtin, character))
            })
    }

    let Node::Concatenate(children) = peel(root) else {
        return None;
    };
    let (last, body) = children.split_last()?;
    let Node::Anchor(anchor) = peel(last) else {
        return None;
    };
    if !matches!(
        anchor,
        AnchorKind::End | AnchorKind::EndZ | AnchorKind::EndZAny(_)
    ) {
        return None;
    }

    if let [prefix, leading, field, trailing] = body {
        let Node::Alternate(prefixes) = peel(prefix) else {
            return None;
        };
        if !prefixes
            .iter()
            .any(|branch| matches!(peel(branch), Node::Anchor(AnchorKind::Beginning)))
        {
            return None;
        }
        let delimiter = prefixes.iter().find_map(unit)?;
        let Node::SingleLoop {
            unit: leading,
            min: 0,
            max: INFINITE,
            ..
        } = peel(leading)
        else {
            return None;
        };
        let Node::SingleLoop {
            unit: field,
            min,
            max,
            ..
        } = peel(field)
        else {
            return None;
        };
        let Node::SingleLoop {
            unit: trailing,
            min: 0,
            max: INFINITE,
            ..
        } = peel(trailing)
        else {
            return None;
        };
        if leading == trailing
            && is_whitespace(leading)
            && min == max
            && (1..=8).contains(min)
            && disjoint(field, trailing)
        {
            return Some(ReverseEndClassFieldCount::Bounded {
                anchor: *anchor,
                delimiter,
                whitespace: leading.clone(),
                field: field.clone(),
                width: *min,
            });
        }
    }

    if let [prefix, suffix] = body {
        if let Some(prefix) = unit(prefix)
            && let Node::SingleLoop {
                unit: tail,
                min: tail_min,
                max: INFINITE,
                ..
            } = peel(suffix)
            && disjoint(&prefix, tail)
        {
            return Some(ReverseEndClassFieldCount::PrefixTail {
                anchor: *anchor,
                prefix,
                tail: tail.clone(),
                tail_min: *tail_min,
            });
        }
        let Node::SingleLoop {
            unit: prefix,
            min: prefix_min,
            max: INFINITE,
            ..
        } = peel(prefix)
        else {
            return None;
        };
        let Node::SingleLoop {
            unit: suffix,
            min: suffix_min,
            max: INFINITE,
            ..
        } = peel(suffix)
        else {
            return None;
        };
        if *prefix_min > 0 && *suffix_min > 0 && disjoint(prefix, suffix) {
            return Some(ReverseEndClassFieldCount::Adjacent {
                anchor: *anchor,
                prefix: prefix.clone(),
                prefix_min: *prefix_min,
                suffix: suffix.clone(),
                suffix_min: *suffix_min,
            });
        }
    }
    None
}

pub(in crate::emit) fn reverse_identifier_param_count(
    root: &Node,
) -> Option<ReverseIdentifierParamCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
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

    fn loop_unit(node: &Node, min: u32, max: u32) -> Option<SingleUnit> {
        let Node::SingleLoop {
            unit,
            min: actual_min,
            max: actual_max,
            kind: LoopKind::Greedy,
        } = peel(node)
        else {
            return None;
        };
        (*actual_min == min && *actual_max == max).then(|| unit.clone())
    }

    fn is_word(unit: &SingleUnit) -> bool {
        let SingleUnit::Set(class) = unit else {
            return false;
        };
        !class.negated
            && !class.has_ops()
            && matches!(
                class.items.as_slice(),
                [ClassItem::Builtin(
                    Builtin::Word | Builtin::AsciiWord | Builtin::PythonWord | Builtin::DotNetWord
                )]
            )
    }

    let Node::Concatenate(children) = peel(root) else {
        return None;
    };
    let (last, body) = children.split_last()?;
    let Node::Anchor(anchor) = peel(last) else {
        return None;
    };
    if !matches!(
        anchor,
        AnchorKind::End | AnchorKind::EndZ | AnchorKind::EndZAny(_)
    ) {
        return None;
    }
    let (identifier_first, identifier_rest, trailing_separator, optional_parameter) = match body {
        [identifier, trailing_separator, optional_parameter] => {
            let Node::Concatenate(identifier) = peel(identifier) else {
                return None;
            };
            let [identifier_first, identifier_rest] = identifier.as_slice() else {
                return None;
            };
            (
                identifier_first,
                identifier_rest,
                trailing_separator,
                optional_parameter,
            )
        }
        [
            identifier_first,
            identifier_rest,
            trailing_separator,
            optional_parameter,
        ] => (
            identifier_first,
            identifier_rest,
            trailing_separator,
            optional_parameter,
        ),
        _ => return None,
    };
    let identifier_first = unit(identifier_first)?;
    let SingleUnit::Set(first_class) = &identifier_first else {
        return None;
    };
    if class_run_ranges(first_class).is_none_or(|(_, include_high)| include_high) {
        return None;
    }
    let identifier_rest = loop_unit(identifier_rest, 0, INFINITE)?;
    if !is_word(&identifier_rest) {
        return None;
    }
    let separator = loop_unit(trailing_separator, 0, INFINITE)?;
    let rest_class = crate::reduce::unit_to_class(&identifier_rest);
    let separator_class = crate::reduce::unit_to_class(&separator);
    let (separator_ranges, separator_high) = class_run_ranges(&separator_class)?;
    if separator_high {
        return None;
    }
    if (0u8..0x80)
        .any(|byte| first_class.contains(byte as char) && !rest_class.contains(byte as char))
        || separator_ranges
            .iter()
            .any(|(start, end)| (*start..=*end).any(|byte| rest_class.contains(byte as char)))
    {
        return None;
    }

    let Node::Loop {
        child,
        min: 0,
        max: 1,
        kind: LoopKind::Greedy,
    } = peel(optional_parameter)
    else {
        return None;
    };
    let Node::Concatenate(parameter) = peel(child) else {
        return None;
    };
    let (required_separator, parameter_first, parameter_rest) = match parameter.as_slice() {
        [required_separator, parameter] => {
            let Node::Concatenate(parameter) = peel(parameter) else {
                return None;
            };
            let [parameter_first, parameter_rest] = parameter.as_slice() else {
                return None;
            };
            (required_separator, parameter_first, parameter_rest)
        }
        [required_separator, parameter_first, parameter_rest] => {
            (required_separator, parameter_first, parameter_rest)
        }
        _ => return None,
    };
    if loop_unit(required_separator, 1, INFINITE)? != separator {
        return None;
    }
    let parameter_first = unit(parameter_first)?;
    let parameter_first_class = crate::reduce::unit_to_class(&parameter_first);
    if separator_ranges.iter().any(|(start, end)| {
        (*start..=*end).any(|byte| parameter_first_class.contains(byte as char))
    }) {
        return None;
    }
    let parameter_rest = loop_unit(parameter_rest, 0, INFINITE)?;

    Some(ReverseIdentifierParamCount {
        anchor: *anchor,
        identifier_first,
        identifier_rest,
        separator,
        parameter_first,
        parameter_rest,
    })
}

pub(super) fn edge_pair_alternation_count(root: &Node) -> Option<EdgePairAlternationCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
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

    fn high_leads(class: &CharClass) -> Option<Vec<u8>> {
        if class.negated || class.has_ops() {
            return None;
        }
        let mut leads = Vec::new();
        for item in &class.items {
            match item {
                ClassItem::Range(start, end) => {
                    if u32::from(*end) - u32::from(*start) > 256 {
                        return None;
                    }
                    for character in *start..=*end {
                        if character.is_ascii() {
                            continue;
                        }
                        let mut encoded = [0u8; 4];
                        let lead = character.encode_utf8(&mut encoded).as_bytes()[0];
                        if !leads.contains(&lead) {
                            leads.push(lead);
                        }
                    }
                }
                ClassItem::Builtin(Builtin::AsciiSpace) => {}
                ClassItem::Builtin(Builtin::Space) => {
                    for lead in [0xc2, 0xe1, 0xe2, 0xe3] {
                        if !leads.contains(&lead) {
                            leads.push(lead);
                        }
                    }
                }
                _ => return None,
            }
        }
        leads.sort_unstable();
        Some(leads)
    }

    let pairs: Vec<(&Node, &Node)> = match peel(root) {
        Node::Alternate(alternatives) => {
            if !(2..=16).contains(&alternatives.len()) {
                return None;
            }
            let mut out = Vec::with_capacity(alternatives.len());
            for alternative in alternatives {
                let Node::Concatenate(parts) = peel(alternative) else {
                    return None;
                };
                let [first, second] = parts.as_slice() else {
                    return None;
                };
                out.push((first, second));
            }
            out
        }
        Node::Concatenate(parts) => {
            let [first, second] = parts.as_slice() else {
                return None;
            };
            match (peel(first), peel(second)) {
                (Node::Alternate(lhs_alts), _) if (2..=16).contains(&lhs_alts.len()) => {
                    lhs_alts.iter().map(|lhs| (lhs, second)).collect()
                }
                (_, Node::Alternate(rhs_alts)) if (2..=16).contains(&rhs_alts.len()) => {
                    rhs_alts.iter().map(|rhs| (first, rhs)).collect()
                }
                _ => return None,
            }
        }
        _ => return None,
    };

    let mut branches = Vec::with_capacity(pairs.len());
    let mut candidate_ascii = [false; 128];
    let mut include_high = false;
    let mut candidate_high_leads = Some(Vec::new());
    let mut pair_count = 0usize;
    for (first, second) in pairs {
        match (peel(first), peel(second)) {
            (Node::Anchor(AnchorKind::Beginning), second) => {
                branches.push(EdgePairBranch::Start(unit(second)?));
            }
            (first, Node::Anchor(anchor))
                if matches!(
                    anchor,
                    AnchorKind::End | AnchorKind::EndZ | AnchorKind::EndZAny(_)
                ) =>
            {
                branches.push(EdgePairBranch::End {
                    unit: unit(first)?,
                    anchor: *anchor,
                });
            }
            _ => {
                let first = unit(first)?;
                let second = unit(second)?;
                let class = crate::reduce::unit_to_class(&first);
                if !class_ascii_membership_exact(&class) {
                    return None;
                }
                let has_high = !class_matches_no_non_ascii(&class);
                include_high |= has_high;
                if has_high {
                    candidate_high_leads = match (candidate_high_leads, high_leads(&class)) {
                        (Some(mut combined), Some(leads)) => {
                            for lead in leads {
                                if !combined.contains(&lead) {
                                    combined.push(lead);
                                }
                            }
                            Some(combined)
                        }
                        _ => None,
                    };
                }
                for byte in 0u8..0x80 {
                    candidate_ascii[byte as usize] |= class.contains(byte as char);
                }
                pair_count += 1;
                branches.push(EdgePairBranch::Pair { first, second });
            }
        }
    }
    if pair_count == 0 || candidate_ascii.iter().filter(|&&member| member).count() > 32 {
        return None;
    }

    for branch in &branches {
        let EdgePairBranch::End { unit, .. } = branch else {
            continue;
        };
        let class = crate::reduce::unit_to_class(unit);
        if !class_ascii_membership_exact(&class)
            || (!class_matches_no_non_ascii(&class) && !include_high)
            || (0u8..0x80)
                .any(|byte| class.contains(byte as char) && !candidate_ascii[byte as usize])
        {
            return None;
        }
        if !class_matches_no_non_ascii(&class)
            && let Some(candidate_leads) = &candidate_high_leads
        {
            let end_leads = high_leads(&class)?;
            if end_leads.iter().any(|lead| !candidate_leads.contains(lead)) {
                return None;
            }
        }
    }

    let mut candidate_ranges: Vec<(u8, u8)> = Vec::new();
    let mut byte = 0usize;
    while byte < 128 {
        if !candidate_ascii[byte] {
            byte += 1;
            continue;
        }
        let start = byte;
        while byte < 127 && candidate_ascii[byte + 1] {
            byte += 1;
        }
        candidate_ranges.push((start as u8, byte as u8));
        byte += 1;
    }
    Some(EdgePairAlternationCount {
        branches,
        candidate_ranges,
        include_high,
        high_leads: candidate_high_leads,
    })
}

pub(super) fn shared_anchored_prefix_count(root: &Node) -> Option<SharedAnchoredPrefixCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn loop_piece(node: &Node) -> Option<(SingleUnit, u32, u32, LoopKind)> {
        match peel(node) {
            Node::SingleLoop {
                unit,
                min,
                max,
                kind,
            } => Some((unit.clone(), *min, *max, *kind)),
            Node::Loop {
                child,
                min,
                max,
                kind,
            } => match peel(child) {
                Node::One(character) => Some((SingleUnit::One(*character), *min, *max, *kind)),
                Node::Notone(character) => {
                    Some((SingleUnit::Notone(*character), *min, *max, *kind))
                }
                Node::Set(class) => Some((SingleUnit::Set(class.clone()), *min, *max, *kind)),
                _ => None,
            },
            _ => None,
        }
    }

    fn end_anchor(node: &Node) -> Option<AnchorKind> {
        match peel(node) {
            Node::Anchor(
                anchor @ (AnchorKind::End | AnchorKind::EndZ | AnchorKind::EndZAny(_)),
            ) => Some(*anchor),
            _ => None,
        }
    }

    let (alternatives, shared_beginning) = match peel(root) {
        Node::Alternate(alternatives) => (alternatives.as_slice(), false),
        Node::Concatenate(parts)
            if matches!(
                parts.as_slice(),
                [Node::Anchor(AnchorKind::Beginning), Node::Alternate(_)]
            ) =>
        {
            let Node::Alternate(alternatives) = &parts[1] else {
                unreachable!("shape checked above")
            };
            (alternatives.as_slice(), true)
        }
        _ => return None,
    };
    if !(3..=16).contains(&alternatives.len()) {
        return None;
    }

    let mut shared_run = None;
    let mut shared_min = None;
    let mut shared_delimiter = None;
    let mut suffixes = Vec::new();
    let mut empty_anchor = None;
    for alternative in alternatives {
        if shared_beginning && let Some(anchor) = end_anchor(alternative) {
            if empty_anchor.replace(anchor).is_some() {
                return None;
            }
            continue;
        }
        let Node::Concatenate(parts) = peel(alternative) else {
            return None;
        };
        if !shared_beginning
            && let [Node::Anchor(AnchorKind::Beginning), end] = parts.as_slice()
            && let Some(anchor) = end_anchor(end)
        {
            if empty_anchor.replace(anchor).is_some() {
                return None;
            }
            continue;
        }
        let (run, delimiter, rest) = if shared_beginning {
            let [run, delimiter, rest @ ..] = parts.as_slice() else {
                return None;
            };
            (run, delimiter, rest)
        } else {
            let [
                Node::Anchor(AnchorKind::Beginning),
                run,
                delimiter,
                rest @ ..,
            ] = parts.as_slice()
            else {
                return None;
            };
            (run, delimiter, rest)
        };
        if rest.is_empty() {
            return None;
        }
        let (run, min, max, _) = loop_piece(run)?;
        if min == 0 || max != INFINITE {
            return None;
        }
        let (delimiter, false) = pure_literal(delimiter)? else {
            return None;
        };
        if delimiter.is_empty() || !delimiter.is_ascii() {
            return None;
        }
        if shared_run.as_ref().is_some_and(|previous| previous != &run)
            || shared_min.is_some_and(|previous| previous != min)
            || shared_delimiter
                .as_ref()
                .is_some_and(|previous| previous != &delimiter)
        {
            return None;
        }
        shared_run = Some(run);
        shared_min = Some(min);
        shared_delimiter = Some(delimiter);

        if let [end] = rest
            && let Some(anchor) = end_anchor(end)
        {
            suffixes.push(AnchoredPrefixSuffix::End(anchor));
            continue;
        }
        let mut pieces = Vec::with_capacity(rest.len());
        for node in rest {
            if let Some((unit, min, max, LoopKind::Atomic)) = loop_piece(node) {
                pieces.push(AnchoredPrefixPiece::Run { unit, min, max });
                continue;
            }
            let (literal, false) = pure_literal(node)? else {
                return None;
            };
            if literal.is_empty() || !literal.is_ascii() {
                return None;
            }
            pieces.push(AnchoredPrefixPiece::Literal(literal));
        }
        suffixes.push(AnchoredPrefixSuffix::Fixed(pieces));
    }

    Some(SharedAnchoredPrefixCount {
        run: shared_run?,
        run_min: shared_min?,
        delimiter: shared_delimiter?,
        suffixes: (suffixes.len() >= 2).then_some(suffixes)?,
        empty_anchor: empty_anchor?,
    })
}

pub(super) fn heterogeneous_literal_alternation_count(
    root: &Node,
) -> Option<HeterogeneousLiteralAlternationCount> {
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
        (!literal.is_empty()).then_some(literal)
    }

    fn end_anchor(node: &Node) -> Option<AnchorKind> {
        match peel(node) {
            Node::Anchor(
                anchor @ (AnchorKind::End | AnchorKind::EndZ | AnchorKind::EndZAny(_)),
            ) => Some(*anchor),
            _ => None,
        }
    }

    fn star(node: &Node) -> Option<SingleUnit> {
        match peel(node) {
            Node::SingleLoop {
                unit,
                min: 0,
                max: INFINITE,
                kind: LoopKind::Greedy | LoopKind::Atomic,
            } => Some(unit.clone()),
            Node::Loop {
                child,
                min: 0,
                max: INFINITE,
                kind: LoopKind::Greedy | LoopKind::Atomic,
            } => match peel(child) {
                Node::One(character) => Some(SingleUnit::One(*character)),
                Node::Notone(character) => Some(SingleUnit::Notone(*character)),
                Node::Set(class) => Some(SingleUnit::Set(class.clone())),
                _ => None,
            },
            _ => None,
        }
    }

    let Node::Alternate(alternatives) = peel(root) else {
        return None;
    };
    if !(4..=32).contains(&alternatives.len()) {
        return None;
    }
    let mut branches = Vec::with_capacity(alternatives.len());
    let mut exact = 0usize;
    let mut end = 0usize;
    let mut anchored_tail = 0usize;
    let mut repeated_final = 0usize;
    for alternative in alternatives {
        if let Some(literal) = literal(alternative) {
            exact += 1;
            branches.push(HeterogeneousLiteralBranch::Exact(literal));
            continue;
        }
        let Node::Concatenate(parts) = peel(alternative) else {
            return None;
        };
        match parts.as_slice() {
            [literal_node, anchor_node] => {
                if let (Some(literal), Some(anchor)) =
                    (literal(literal_node), end_anchor(anchor_node))
                {
                    end += 1;
                    branches.push(HeterogeneousLiteralBranch::End { literal, anchor });
                    continue;
                }
                let prefix = literal(literal_node)?;
                let Some(SingleUnit::One(repeated)) = star(anchor_node) else {
                    return None;
                };
                if !repeated.is_ascii() {
                    return None;
                }
                repeated_final += 1;
                branches.push(HeterogeneousLiteralBranch::RepeatedFinal { prefix, repeated });
            }
            [
                Node::Anchor(AnchorKind::Beginning),
                prefix_node,
                tail_node,
                suffix_node,
                anchor_node,
            ] => {
                let prefix = literal(prefix_node)?;
                let tail = star(tail_node)?;
                let suffix = literal(suffix_node)?;
                let anchor = end_anchor(anchor_node)?;
                anchored_tail += 1;
                branches.push(HeterogeneousLiteralBranch::AnchoredTail {
                    prefix,
                    tail,
                    suffix,
                    anchor,
                });
            }
            _ => return None,
        }
    }
    (exact >= 1 && end >= 1 && anchored_tail >= 1 && repeated_final >= 1)
        .then_some(HeterogeneousLiteralAlternationCount { branches })
}

pub(super) fn anchored_alternative_count(root: &Node) -> Option<AnchoredAlternativeCount> {
    let Node::Alternate(branches) = peel_capture(root) else {
        return None;
    };
    let [prefix, suffix] = branches.as_slice() else {
        return None;
    };
    let Node::Concatenate(prefix) = peel_capture(prefix) else {
        return None;
    };
    let Node::Concatenate(suffix) = peel_capture(suffix) else {
        return None;
    };
    let [Node::Anchor(AnchorKind::Beginning), prefix @ ..] = prefix.as_slice() else {
        return None;
    };
    let [suffix @ .., Node::Anchor(AnchorKind::End)] = suffix.as_slice() else {
        return None;
    };
    let literals = |nodes: &[Node]| {
        let set = as_pure_literal_set(&Node::concat(nodes.to_vec()))?;
        (!set.case_insensitive
            && (1..=16).contains(&set.sequence.original.len())
            && set
                .sequence
                .original
                .iter()
                .all(|s| (1..=32).contains(&s.len())))
        .then_some(set.sequence.original)
    };
    if let (Some(prefixes), Some(suffixes)) = (literals(prefix), literals(suffix)) {
        return prefixes
            .iter()
            .chain(&suffixes)
            .any(|s| s.chars().nth(1).is_some())
            .then_some(AnchoredAlternativeCount::Literals { prefixes, suffixes });
    }
    let [
        Node::SingleLoop {
            unit: head,
            min: 0,
            max: INFINITE,
            kind: LoopKind::Greedy,
        },
        Node::One(prefix),
    ] = prefix
    else {
        return None;
    };
    let [
        Node::One(suffix),
        Node::SingleLoop {
            unit: SingleUnit::Set(tail),
            min: 0,
            max: INFINITE,
            kind: LoopKind::Greedy,
        },
    ] = suffix
    else {
        return None;
    };
    if !prefix.is_ascii()
        || !suffix.is_ascii()
        || *prefix == '\n'
        || prefix == suffix
        || unit_to_class(head)
            != (CharClass {
                negated: true,
                items: vec![ClassItem::Range('\n', '\n')],
                ops: Vec::new(),
            })
        || !tail.negated
        || tail.has_ops()
        || tail.items.is_empty()
        || !tail.items.iter().all(|item| {
            matches!(item, ClassItem::Range(lo, hi)
                if (*lo == *prefix || *lo == *suffix)
                    && (*hi == *prefix || *hi == *suffix)
                    && lo <= hi
                    && u32::from(*hi) - u32::from(*lo) <= 1)
        })
        || tail.contains(*prefix)
        || tail.contains(*suffix)
    {
        return None;
    }
    Some(AnchoredAlternativeCount::Delimiters {
        prefix: *prefix as u8,
        suffix: *suffix as u8,
    })
}

pub(super) fn prefix_suffix_class_alternation_count(
    root: &Node,
) -> Option<PrefixSuffixClassAlternationCount> {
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
        (!literal.is_empty()).then_some(literal)
    }

    fn unit(node: &Node) -> Option<SingleUnit> {
        match peel(node) {
            Node::One(character) if character.is_ascii() => Some(SingleUnit::One(*character)),
            Node::Set(class)
                if class_ascii_membership_exact(class) && class_matches_no_non_ascii(class) =>
            {
                Some(SingleUnit::Set(class.clone()))
            }
            _ => None,
        }
    }

    fn optional_literals(node: &Node) -> Option<Vec<String>> {
        let child = match peel(node) {
            Node::Loop {
                child,
                min: 0,
                max: 1,
                kind: LoopKind::Greedy | LoopKind::Atomic,
            } => child.as_ref(),
            _ => return None,
        };
        let (mut suffixes, false) = as_pure_literal_set(peel(child))?.into_parts() else {
            return None;
        };
        if suffixes.is_empty() || suffixes.iter().any(String::is_empty) {
            return None;
        }
        suffixes.push(String::new());
        Some(suffixes)
    }

    let (common_prefix, alternatives) = match peel(root) {
        Node::Alternate(alternatives) => (String::new(), alternatives.as_slice()),
        Node::Concatenate(parts) => {
            let (last, common) = parts.split_last()?;
            let Node::Alternate(alternatives) = peel(last) else {
                return None;
            };
            let common = literal(&Node::concat(common.to_vec()))?;
            (common, alternatives.as_slice())
        }
        _ => return None,
    };
    if !(2..=16).contains(&alternatives.len()) {
        return None;
    }
    let mut branches = Vec::with_capacity(alternatives.len());
    let mut has_optional = false;
    for alternative in alternatives {
        let Node::Concatenate(parts) = peel(alternative) else {
            return None;
        };
        let (branch_prefix, suffixes, final_unit) = match parts.as_slice() {
            [prefix, optional, final_unit] => {
                has_optional = true;
                (
                    literal(prefix)?,
                    optional_literals(optional)?,
                    unit(final_unit)?,
                )
            }
            [prefix, final_unit] => (literal(prefix)?, vec![String::new()], unit(final_unit)?),
            _ => return None,
        };
        let mut prefix = common_prefix.clone();
        prefix.push_str(&branch_prefix);
        branches.push(PrefixSuffixClassBranch {
            prefix,
            suffixes,
            final_unit,
        });
    }
    if has_optional && branches.iter().any(|branch| branch.prefix.len() < 2) {
        return None;
    }
    let mut candidate_bytes = branches
        .iter()
        .map(|branch| branch.prefix.as_bytes()[0])
        .collect::<Vec<_>>();
    if candidate_bytes.iter().any(|byte| !byte.is_ascii()) {
        return None;
    }
    candidate_bytes.sort_unstable();
    candidate_bytes.dedup();
    (candidate_bytes.len() <= 3).then_some(PrefixSuffixClassAlternationCount {
        branches,
        candidate_offset: 0,
        candidate_bytes,
    })
}

pub(super) fn mixed_opener_atom_count(root: &Node) -> Option<MixedOpenerAtomCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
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

    let Node::Concatenate(parts) = peel(root) else {
        return None;
    };
    let [opener, follower] = parts.as_slice() else {
        return None;
    };
    let Node::Set(opener) = peel(opener) else {
        return None;
    };
    if opener.negated || opener.has_ops() {
        return None;
    }
    let mut characters = Vec::new();
    for item in &opener.items {
        let ClassItem::Range(start, end) = item else {
            return None;
        };
        if u32::from(*end).saturating_sub(u32::from(*start)) > 8 {
            return None;
        }
        for character in *start..=*end {
            characters.push(character);
            if characters.len() > 8 {
                return None;
            }
        }
    }
    let mut ascii = characters
        .iter()
        .filter(|character| character.is_ascii())
        .map(|character| *character as u8)
        .collect::<Vec<_>>();
    let unicode = characters
        .iter()
        .filter(|character| !character.is_ascii())
        .map(char::to_string)
        .collect::<Vec<_>>();
    if ascii.is_empty() || unicode.is_empty() {
        return None;
    }
    ascii.sort_unstable();
    ascii.dedup();
    let mut unicode_leads = Vec::new();
    for literal in &unicode {
        let lead = literal.as_bytes()[0];
        if !unicode_leads.contains(&lead) {
            unicode_leads.push(lead);
        }
    }
    unicode_leads.sort_unstable();
    if ascii.len() > 3 || unicode_leads.len() > 3 {
        return None;
    }
    Some(MixedOpenerAtomCount {
        ascii,
        unicode,
        unicode_leads,
        follower: unit(follower)?,
    })
}

pub(super) fn escaped_delimited_class_count(root: &Node) -> Option<EscapedDelimitedClassCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn excluded(class: &CharClass) -> Option<Vec<u8>> {
        if !class.negated || class.has_ops() {
            return None;
        }
        let mut bytes = class
            .items
            .iter()
            .map(|item| match item {
                ClassItem::Range(start, end) if start == end && start.is_ascii() => {
                    Some(*start as u8)
                }
                _ => None,
            })
            .collect::<Option<Vec<_>>>()?;
        bytes.sort_unstable();
        bytes.dedup();
        Some(bytes)
    }

    fn escaped(node: &Node) -> Option<(u8, u8)> {
        let Node::Concatenate(parts) = peel(node) else {
            return None;
        };
        let [Node::One(escape), escaped] = parts.as_slice() else {
            return None;
        };
        let Node::Notone(forbidden) = peel(escaped) else {
            return None;
        };
        (escape.is_ascii() && forbidden.is_ascii()).then_some((*escape as u8, *forbidden as u8))
    }

    let Node::Concatenate(parts) = peel(root) else {
        return None;
    };
    let [Node::One(open), body, Node::One(close), tail] = parts.as_slice() else {
        return None;
    };
    if open != close || !open.is_ascii() {
        return None;
    }
    let Node::Loop {
        child,
        min: 1,
        max: INFINITE,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = peel(body)
    else {
        return None;
    };
    let Node::Alternate(body_branches) = peel(child) else {
        return None;
    };
    if body_branches.len() != 3 {
        return None;
    }

    let mut outer_forbidden = None;
    let mut escape = None;
    let mut escaped_forbidden = None;
    let mut bracket = None;
    for branch in body_branches {
        if let Node::Set(class) = peel(branch) {
            outer_forbidden = Some(excluded(class)?);
            continue;
        }
        if let Some((branch_escape, forbidden)) = escaped(branch) {
            escape = Some(branch_escape);
            escaped_forbidden = Some(forbidden);
            continue;
        }
        let Node::Concatenate(parts) = peel(branch) else {
            return None;
        };
        let [Node::One(bracket_open), inner, Node::One(bracket_close)] = parts.as_slice() else {
            return None;
        };
        if !bracket_open.is_ascii() || !bracket_close.is_ascii() {
            return None;
        }
        let Node::Loop {
            child,
            min: 0,
            max: INFINITE,
            ..
        } = peel(inner)
        else {
            return None;
        };
        let Node::Alternate(inner_branches) = peel(child) else {
            return None;
        };
        let [inner_plain, inner_escaped] = inner_branches.as_slice() else {
            return None;
        };
        let Node::Set(inner_plain) = peel(inner_plain) else {
            return None;
        };
        let inner_forbidden = excluded(inner_plain)?;
        let (inner_escape, inner_escaped_forbidden) = escaped(inner_escaped)?;
        bracket = Some((
            *bracket_open as u8,
            *bracket_close as u8,
            inner_forbidden,
            inner_escape,
            inner_escaped_forbidden,
        ));
    }

    let escape = escape?;
    let escaped_forbidden = escaped_forbidden?;
    let (bracket_open, bracket_close, inner_forbidden, inner_escape, inner_escaped_forbidden) =
        bracket?;
    if escape != inner_escape || escaped_forbidden != inner_escaped_forbidden {
        return None;
    }
    let Node::SingleLoop {
        unit: SingleUnit::Set(tail),
        min: 0,
        max: INFINITE,
        ..
    } = peel(tail)
    else {
        return None;
    };
    if tail.negated || !class_ascii_membership_exact(tail) || !class_matches_no_non_ascii(tail) {
        return None;
    }
    Some(EscapedDelimitedClassCount {
        delimiter: *open as u8,
        escape,
        bracket_open,
        bracket_close,
        outer_forbidden: outer_forbidden?,
        inner_forbidden,
        escaped_forbidden,
        tail_mask: ascii_bitmap(tail)?,
    })
}

pub(in crate::emit) fn compact_literal_alternation_count(
    root: &Node,
) -> Option<CompactLiteralAlternationCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn prefix_node(parts: &[Node]) -> Node {
        match parts {
            [part] => part.clone(),
            _ => Node::Concatenate(parts.to_vec()),
        }
    }

    fn literal(branch: &CompactLiteralBranch) -> &str {
        match branch {
            CompactLiteralBranch::Exact(literal)
            | CompactLiteralBranch::Boundary { literal, .. }
            | CompactLiteralBranch::ClassTail { literal, .. } => literal,
        }
    }

    let Node::Concatenate(parts) = peel(root) else {
        return None;
    };
    let [Node::Boundary(leading_boundary), alternatives] = parts.as_slice() else {
        return None;
    };
    let Node::Alternate(alternatives) = peel(alternatives) else {
        return None;
    };

    let mut branches = Vec::new();
    for alternative in alternatives {
        let relaxed_alternative = relax_prefilter_atomicity(peel(alternative));
        if let Some((literals, false)) =
            as_pure_literal_set(&relaxed_alternative).map(RequiredLiteralSet::into_parts)
        {
            branches.extend(literals.into_iter().map(CompactLiteralBranch::Exact));
            continue;
        }
        let Node::Concatenate(parts) = peel(alternative) else {
            return None;
        };
        let (last, prefix) = parts.split_last()?;
        if let Node::Boundary(boundary) = peel(last) {
            let relaxed = relax_prefilter_atomicity(&prefix_node(prefix));
            let (literals, false) = as_pure_literal_set(&relaxed)?.into_parts() else {
                return None;
            };
            branches.extend(
                literals
                    .into_iter()
                    .map(|literal| CompactLiteralBranch::Boundary {
                        literal,
                        boundary: *boundary,
                    }),
            );
            continue;
        }
        let Node::SingleLoop {
            unit,
            min,
            max: INFINITE,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        } = peel(last)
        else {
            return None;
        };
        if *min == 0 {
            return None;
        }
        let SingleUnit::Set(class) = unit else {
            return None;
        };
        if class_run_ranges(class).is_none_or(|(_, include_high)| include_high) {
            return None;
        }
        let relaxed = relax_prefilter_atomicity(&prefix_node(prefix));
        let (literals, false) = as_pure_literal_set(&relaxed)?.into_parts() else {
            return None;
        };
        branches.extend(
            literals
                .into_iter()
                .map(|literal| CompactLiteralBranch::ClassTail {
                    literal,
                    class: unit.clone(),
                    min: *min,
                }),
        );
    }

    let literal_bytes = branches
        .iter()
        .map(|branch| literal(branch).len())
        .sum::<usize>();
    if branches.len() < 24
        || literal_bytes < 200
        || branches.iter().any(|branch| literal(branch).is_empty())
    {
        return None;
    }
    for (index, branch) in branches.iter().enumerate() {
        if matches!(branch, CompactLiteralBranch::Exact(_)) {
            continue;
        }
        let prefix = literal(branch).as_bytes();
        if branches[index + 1..].iter().any(|later| {
            let later = literal(later).as_bytes();
            prefix.starts_with(later) || later.starts_with(prefix)
        }) {
            return None;
        }
    }

    let first_byte_prefilter = (branches.len() >= 48 && literal_bytes >= 400).then(|| {
        let mut first_bytes = branches
            .iter()
            .map(|branch| literal(branch).as_bytes()[0])
            .collect::<Vec<_>>();
        first_bytes.sort_unstable();
        first_bytes.dedup();
        first_bytes
    });
    Some(CompactLiteralAlternationCount {
        leading_boundary: *leading_boundary,
        branches,
        first_byte_prefilter,
    })
}

pub(super) fn captured_compact_literal_set(root: &Node) -> Option<CapturedCompactLiteralSet> {
    #[derive(Clone)]
    struct Expansion {
        text: String,
        captures: Vec<LiteralCaptureOffset>,
    }

    fn expand(
        node: &Node,
        limit: usize,
        fold_ascii: bool,
        folded: &mut usize,
    ) -> Option<Vec<Expansion>> {
        match node {
            Node::One(character) => {
                if fold_ascii && character.is_ascii_alphabetic() {
                    return None;
                }
                Some(vec![Expansion {
                    text: character.to_string(),
                    captures: Vec::new(),
                }])
            }
            Node::Multi(text) => {
                if fold_ascii && text.bytes().any(|b| b.is_ascii_alphabetic()) {
                    return None;
                }
                Some(vec![Expansion {
                    text: text.clone(),
                    captures: Vec::new(),
                }])
            }
            Node::Set(class) if !class.negated && !class.has_ops() => {
                if fold_ascii {
                    let mut chars = Vec::new();
                    for item in &class.items {
                        let ClassItem::Range(start, end) = item else {
                            return None;
                        };
                        for value in u32::from(*start)..=u32::from(*end) {
                            chars.push(char::from_u32(value)?);
                            if chars.len() > 3 {
                                return None;
                            }
                        }
                    }
                    if chars.len() == 2
                        && chars[0].is_ascii_alphabetic()
                        && chars[1].is_ascii_alphabetic()
                        && chars[0].eq_ignore_ascii_case(&chars[1])
                    {
                        *folded += 1;
                        return Some(vec![Expansion {
                            text: chars[0].to_ascii_lowercase().to_string(),
                            captures: Vec::new(),
                        }]);
                    }
                    if chars.is_empty() || chars.iter().any(char::is_ascii_alphabetic) {
                        return None;
                    }
                    return Some(
                        chars
                            .into_iter()
                            .map(|ch| Expansion {
                                text: ch.to_string(),
                                captures: Vec::new(),
                            })
                            .collect(),
                    );
                }
                let mut out = Vec::new();
                for item in &class.items {
                    let ClassItem::Range(start, end) = item else {
                        return None;
                    };
                    for value in u32::from(*start)..=u32::from(*end) {
                        out.push(Expansion {
                            text: char::from_u32(value)?.to_string(),
                            captures: Vec::new(),
                        });
                        if out.len() > limit || out.len() > 3 {
                            return None;
                        }
                    }
                }
                (!out.is_empty()).then_some(out)
            }
            Node::SingleLoop {
                unit: SingleUnit::One(character),
                min,
                max,
                kind,
            } if *max != INFINITE && *max <= 4 => {
                if fold_ascii && character.is_ascii_alphabetic() {
                    return None;
                }
                let counts: Box<dyn Iterator<Item = u32>> = if *kind == LoopKind::Lazy {
                    Box::new(*min..=*max)
                } else {
                    Box::new((*min..=*max).rev())
                };
                Some(
                    counts
                        .map(|count| Expansion {
                            text: character.to_string().repeat(count as usize),
                            captures: Vec::new(),
                        })
                        .collect(),
                )
            }
            Node::Concatenate(children) => {
                let mut out = vec![Expansion {
                    text: String::new(),
                    captures: Vec::new(),
                }];
                for child in children {
                    let right = expand(child, limit, fold_ascii, folded)?;
                    if out.len().checked_mul(right.len())? > limit {
                        return None;
                    }
                    let mut product = Vec::with_capacity(out.len() * right.len());
                    for left in &out {
                        for right in &right {
                            let offset = left.text.len();
                            let mut captures = left.captures.clone();
                            captures.extend(right.captures.iter().cloned().map(|mut capture| {
                                capture.start += offset;
                                capture.end += offset;
                                capture
                            }));
                            product.push(Expansion {
                                text: format!("{}{}", left.text, right.text),
                                captures,
                            });
                        }
                    }
                    out = product;
                }
                Some(out)
            }
            Node::Alternate(branches) => {
                let mut out = Vec::new();
                for branch in branches {
                    let expanded = expand(branch, limit, fold_ascii, folded)?;
                    if out.len().checked_add(expanded.len())? > limit {
                        return None;
                    }
                    out.extend(expanded);
                }
                Some(out)
            }
            Node::Capture { number, child, .. } => {
                let mut expanded = expand(child, limit, fold_ascii, folded)?;
                for value in &mut expanded {
                    value.captures.push(LiteralCaptureOffset {
                        index: *number,
                        start: 0,
                        end: value.text.len(),
                    });
                }
                Some(expanded)
            }
            Node::Atomic(child) => expand(child, limit, fold_ascii, folded),
            _ => None,
        }
    }

    fn literal(branch: &CompactLiteralBranch) -> &str {
        match branch {
            CompactLiteralBranch::Exact(literal)
            | CompactLiteralBranch::Boundary { literal, .. }
            | CompactLiteralBranch::ClassTail { literal, .. } => literal,
        }
    }

    let Node::Concatenate(parts) = root else {
        return None;
    };
    let [Node::Boundary(leading_boundary), body] = parts.as_slice() else {
        return None;
    };
    let mut whole_captures = Vec::new();
    let mut body = body;
    while let Node::Capture { number, child, .. } = body {
        whole_captures.push(*number);
        body = child;
    }
    let Node::Alternate(alternatives) = body else {
        return None;
    };

    let collect_branches = |fold_ascii: bool| -> Option<(Vec<CapturedCompactBranch>, usize)> {
        let mut folded = 0usize;
        let mut branches = Vec::new();
        for alternative in alternatives {
            if let Some(expanded) = expand(alternative, 4_096, fold_ascii, &mut folded) {
                branches.extend(expanded.into_iter().map(|expanded| CapturedCompactBranch {
                    branch: CompactLiteralBranch::Exact(expanded.text),
                    captures: expanded.captures,
                    whole_captures: whole_captures.clone(),
                }));
                continue;
            }
            let Node::Concatenate(parts) = alternative else {
                return None;
            };
            let (last, prefix) = parts.split_last()?;
            let prefix = Node::Concatenate(prefix.to_vec());
            let expanded = expand(&prefix, 4_096, fold_ascii, &mut folded)?;
            match last {
                Node::Boundary(boundary) => {
                    branches.extend(expanded.into_iter().map(|expanded| CapturedCompactBranch {
                        branch: CompactLiteralBranch::Boundary {
                            literal: expanded.text,
                            boundary: *boundary,
                        },
                        captures: expanded.captures,
                        whole_captures: whole_captures.clone(),
                    }));
                }
                Node::SingleLoop {
                    unit: SingleUnit::Set(class),
                    min,
                    max: INFINITE,
                    kind: LoopKind::Greedy | LoopKind::Atomic,
                } if *min > 0
                    && class_run_ranges(class).is_some_and(|(_, include_high)| !include_high) =>
                {
                    branches.extend(expanded.into_iter().map(|expanded| CapturedCompactBranch {
                        branch: CompactLiteralBranch::ClassTail {
                            literal: expanded.text,
                            class: SingleUnit::Set(class.clone()),
                            min: *min,
                        },
                        captures: expanded.captures,
                        whole_captures: whole_captures.clone(),
                    }));
                }
                _ => return None,
            }
        }
        Some((branches, folded))
    };

    let (branches, case_insensitive) = if let Some((folded_branches, folded)) =
        collect_branches(true)
        && folded > 0
        && folded_branches.len() >= 4
        && folded_branches
            .iter()
            .all(|branch| literal(&branch.branch).is_ascii() && !literal(&branch.branch).is_empty())
    {
        (folded_branches, true)
    } else {
        let (exact_branches, _) = collect_branches(false)?;
        let bytes = exact_branches
            .iter()
            .map(|branch| literal(&branch.branch).len())
            .sum::<usize>();
        if exact_branches.len() < 24 || bytes < 200 {
            return None;
        }
        (exact_branches, false)
    };

    for (index, branch) in branches.iter().enumerate() {
        if matches!(branch.branch, CompactLiteralBranch::Exact(_)) {
            continue;
        }
        let prefix = literal(&branch.branch).as_bytes();
        if branches[index + 1..].iter().any(|later| {
            let later = literal(&later.branch).as_bytes();
            prefix.starts_with(later) || later.starts_with(prefix)
        }) {
            return None;
        }
    }

    let bytes = branches
        .iter()
        .map(|branch| literal(&branch.branch).len())
        .sum::<usize>();
    let prefix_guard = (!case_insensitive
        && branches.len() >= 48
        && bytes >= 400
        && branches
            .iter()
            .all(|branch| literal(&branch.branch).len() >= 3))
    .then(|| {
        let mut prefixes = branches
            .iter()
            .map(|branch| literal(&branch.branch)[..3].to_owned())
            .collect::<Vec<_>>();
        prefixes.sort_unstable();
        prefixes.dedup();
        prefixes
    });
    Some(CapturedCompactLiteralSet {
        leading_boundary: *leading_boundary,
        branches,
        prefix_guard,
        case_insensitive,
    })
}

pub(super) fn numeric_token_alternation(root: &Node) -> Option<NumericTokenAlternation> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn unit(node: &Node) -> Option<SingleUnit> {
        match peel(node) {
            Node::One(character) => Some(SingleUnit::One(*character)),
            Node::Set(class) => Some(SingleUnit::Set(class.clone())),
            _ => None,
        }
    }

    fn loop_unit(node: &Node, min: u32, max: u32) -> Option<SingleUnit> {
        let Node::SingleLoop {
            unit,
            min: actual_min,
            max: actual_max,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        } = peel(node)
        else {
            return None;
        };
        (*actual_min == min && *actual_max == max).then(|| unit.clone())
    }

    fn concat(parts: &[Node]) -> Node {
        match parts {
            [part] => part.clone(),
            _ => Node::Concatenate(parts.to_vec()),
        }
    }

    fn ascii(unit: &SingleUnit) -> bool {
        class_run_ranges(&crate::reduce::unit_to_class(unit))
            .is_some_and(|(_, include_high)| !include_high)
    }

    fn decimal(node: &Node) -> Option<(SingleUnit, SingleUnit)> {
        let Node::Concatenate(parts) = peel(node) else {
            return None;
        };
        let [digits, fraction] = parts.as_slice() else {
            return None;
        };
        let digits = loop_unit(digits, 1, INFINITE)?;
        let Node::Loop {
            child,
            min: 0,
            max: 1,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        } = peel(fraction)
        else {
            return None;
        };
        let Node::Concatenate(fraction) = peel(child) else {
            return None;
        };
        let [point, fraction_digits] = fraction.as_slice() else {
            return None;
        };
        if loop_unit(fraction_digits, 1, INFINITE)? == digits {
            Some((digits, unit(point)?))
        } else {
            None
        }
    }

    let Node::Alternate(alternatives) = peel(root) else {
        return None;
    };
    if !(5..=16).contains(&alternatives.len()) {
        return None;
    }

    let mut branches = Vec::with_capacity(alternatives.len());
    let mut common_digit = None;
    let mut common_point = None;
    let mut prefixed = 0usize;
    let mut repeated = 0usize;
    let mut exponent = 0usize;
    for alternative in alternatives {
        let Node::Concatenate(parts) = peel(alternative) else {
            return None;
        };
        if let [Node::One('0'), marker, body] = parts.as_slice()
            && let Some(marker) = unit(marker)
            && let Some(body) = loop_unit(body, 1, INFINITE)
            && ascii(&marker)
            && ascii(&body)
        {
            prefixed += 1;
            branches.push(NumericTokenBranch::Prefixed { marker, body });
            continue;
        }

        if let Some((tail, prefix)) = parts.split_last()
            && let Node::Loop {
                child,
                min: 1,
                max: INFINITE,
                kind: LoopKind::Greedy | LoopKind::Atomic,
            } = peel(tail)
            && let Some((digit, point)) = decimal(&concat(prefix))
            && let Node::Concatenate(repetition) = peel(child)
            && let Some((separator, repeated_number)) = repetition.split_first()
            && let Some(separator) = unit(separator)
            && ascii(&separator)
            && decimal(&concat(repeated_number)) == Some((digit.clone(), point.clone()))
        {
            if common_digit.as_ref().is_some_and(|common| common != &digit)
                || common_point.as_ref().is_some_and(|common| common != &point)
            {
                return None;
            }
            common_digit.get_or_insert_with(|| digit.clone());
            common_point.get_or_insert_with(|| point.clone());
            repeated += 1;
            branches.push(NumericTokenBranch::Repeated { separator });
            continue;
        }

        let [mantissa, marker, sign, exponent_digits] = parts.as_slice() else {
            return None;
        };
        let Node::Alternate(mantissas) = peel(mantissa) else {
            return None;
        };
        let [decimal_mantissa, leading_point_mantissa] = mantissas.as_slice() else {
            return None;
        };
        let (digit, point) = decimal(decimal_mantissa)?;
        let Node::Concatenate(leading_point) = peel(leading_point_mantissa) else {
            return None;
        };
        let [leading_point, leading_digits] = leading_point.as_slice() else {
            return None;
        };
        if unit(leading_point)? != point
            || loop_unit(leading_digits, 1, INFINITE)? != digit
            || loop_unit(exponent_digits, 1, INFINITE)? != digit
        {
            return None;
        }
        let Node::SingleLoop {
            unit: sign,
            min: 0,
            max: 1,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        } = peel(sign)
        else {
            return None;
        };
        let marker = unit(marker)?;
        if !ascii(&marker) || !ascii(sign) {
            return None;
        }
        if common_digit.as_ref().is_some_and(|common| common != &digit)
            || common_point.as_ref().is_some_and(|common| common != &point)
        {
            return None;
        }
        common_digit.get_or_insert_with(|| digit.clone());
        common_point.get_or_insert_with(|| point.clone());
        exponent += 1;
        branches.push(NumericTokenBranch::Exponent {
            marker,
            sign: sign.clone(),
        });
    }

    if prefixed < 2 || repeated < 2 || exponent == 0 {
        return None;
    }
    let digit = common_digit?;
    let point = common_point?;
    let digit_class = crate::reduce::unit_to_class(&digit);
    let point_class = crate::reduce::unit_to_class(&point);
    let (_, digit_high) = class_run_ranges(&digit_class)?;
    let (_, point_high) = class_run_ranges(&point_class)?;
    if digit_high || point_high {
        return None;
    }
    let mut members = [false; 128];
    for byte in 0u8..0x80 {
        members[byte as usize] =
            digit_class.contains(byte as char) || point_class.contains(byte as char);
    }
    let mut candidate_ranges = Vec::new();
    let mut byte = 0usize;
    while byte < 128 {
        if !members[byte] {
            byte += 1;
            continue;
        }
        let start = byte;
        while byte < 127 && members[byte + 1] {
            byte += 1;
        }
        candidate_ranges.push((start as u8, byte as u8));
        byte += 1;
    }
    Some(NumericTokenAlternation {
        digit,
        point,
        branches,
        candidate_ranges,
    })
}

pub(super) fn path_opener_count(root: &Node) -> Option<PathOpenerCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn fixed_units(node: &Node) -> Option<Vec<SingleUnit>> {
        match peel(node) {
            Node::One(character) => Some(vec![SingleUnit::One(*character)]),
            Node::Multi(text) => Some(text.chars().map(SingleUnit::One).collect()),
            Node::Set(class) => Some(vec![SingleUnit::Set(class.clone())]),
            Node::Concatenate(children) => {
                let mut units = Vec::new();
                for child in children {
                    units.extend(fixed_units(child)?);
                }
                Some(units)
            }
            _ => None,
        }
    }

    fn append_atoms(node: &Node, atoms: &mut Vec<PathAtom>) -> bool {
        match peel(node) {
            Node::Concatenate(children) => children.iter().all(|child| append_atoms(child, atoms)),
            Node::One(character) => {
                atoms.push(PathAtom::Unit(SingleUnit::One(*character)));
                true
            }
            Node::Multi(text) => {
                atoms.extend(
                    text.chars()
                        .map(|character| PathAtom::Unit(SingleUnit::One(character))),
                );
                true
            }
            Node::Set(class) => {
                atoms.push(PathAtom::Unit(SingleUnit::Set(class.clone())));
                true
            }
            Node::SingleLoop {
                unit,
                min,
                max,
                kind,
            } if !matches!(kind, LoopKind::Lazy) && (*max == INFINITE || *max <= 8) => {
                atoms.push(PathAtom::Repeat {
                    unit: unit.clone(),
                    min: *min,
                    max: *max,
                });
                true
            }
            Node::Alternate(branches) if (2..=32).contains(&branches.len()) => {
                let Some(branches) = branches.iter().map(fixed_units).collect::<Option<Vec<_>>>()
                else {
                    return false;
                };
                if branches.iter().any(Vec::is_empty) {
                    return false;
                }
                atoms.push(PathAtom::Alternatives(branches));
                true
            }
            Node::Anchor(anchor @ (AnchorKind::End | AnchorKind::EndZ)) => {
                atoms.push(PathAtom::EndAnchor(*anchor));
                true
            }
            _ => false,
        }
    }

    fn contains(unit: &SingleUnit, character: char) -> bool {
        match unit {
            SingleUnit::One(expected) => *expected == character,
            SingleUnit::Notone(excluded) => *excluded != character,
            SingleUnit::Set(class) => class.contains(character),
        }
    }

    fn disjoint(first: &SingleUnit, second: &SingleUnit) -> bool {
        match (first, second) {
            (SingleUnit::One(character), unit) | (unit, SingleUnit::One(character)) => {
                !contains(unit, *character)
            }
            (SingleUnit::Set(first), SingleUnit::Set(second)) => {
                let finite_disjoint = |finite: &CharClass, other: &CharClass| {
                    if class_run_ranges(finite).is_none_or(|(_, high)| high) {
                        return false;
                    }
                    ascii_bitmap(finite).is_some_and(|mask| {
                        (0u8..0x80)
                            .filter(|byte| mask & (1u128 << byte) != 0)
                            .all(|byte| !other.contains(byte as char))
                    })
                };
                finite_disjoint(first, second) || finite_disjoint(second, first)
            }
            (SingleUnit::Notone(excluded), SingleUnit::Set(class))
            | (SingleUnit::Set(class), SingleUnit::Notone(excluded))
                if excluded.is_ascii()
                    && class_run_ranges(class).is_some_and(|(_, high)| !high) =>
            {
                ascii_bitmap(class) == Some(1u128 << (*excluded as u8))
            }
            _ => false,
        }
    }

    fn deterministic_repeats(atoms: &[PathAtom]) -> bool {
        atoms.iter().enumerate().all(|(index, atom)| {
            let PathAtom::Repeat { unit, min, max } = atom else {
                return true;
            };
            if min == max {
                return true;
            }
            match atoms.get(index + 1) {
                None | Some(PathAtom::EndAnchor(_)) => true,
                Some(PathAtom::Unit(next)) => disjoint(unit, next),
                Some(PathAtom::Alternatives(branches)) => branches
                    .iter()
                    .all(|branch| branch.first().is_some_and(|next| disjoint(unit, next))),
                Some(PathAtom::Repeat {
                    unit: next,
                    min: next_min,
                    ..
                }) => *next_min > 0 && disjoint(unit, next),
            }
        })
    }

    fn candidate_frequency(byte: u8) -> u16 {
        super::byte_rank(byte)
    }

    fn candidate_branch(atoms: Vec<PathAtom>) -> Option<PathOpenerBranch> {
        let mut offset = 0usize;
        let mut best: Option<(u32, Vec<u8>, usize)> = None;
        for atom in &atoms {
            match atom {
                PathAtom::Unit(SingleUnit::One(character)) if character.is_ascii() => {
                    let byte = *character as u8;
                    let score = u32::from(candidate_frequency(byte));
                    if best.as_ref().is_none_or(|current| score < current.0) {
                        best = Some((score, vec![byte], offset));
                    }
                    offset += 1;
                }
                PathAtom::Unit(SingleUnit::Set(class))
                    if class_run_ranges(class).is_some_and(|(_, high)| !high)
                        && ascii_bitmap(class).is_some() =>
                {
                    let mask = ascii_bitmap(class)?;
                    let candidates = (0u8..0x80)
                        .filter(|byte| mask & (1u128 << byte) != 0)
                        .collect::<Vec<_>>();
                    if !candidates.is_empty() && candidates.len() <= 3 {
                        let score = candidates
                            .iter()
                            .map(|byte| u32::from(candidate_frequency(*byte)))
                            .sum();
                        if best.as_ref().is_none_or(|current| score < current.0) {
                            best = Some((score, candidates, offset));
                        }
                    }
                    offset += 1;
                }
                PathAtom::EndAnchor(_) => {}
                _ => break,
            }
        }
        let (_, candidates, candidate_offset) = best?;
        let mut guard_offset = 0usize;
        let mut guard = None;
        for atom in &atoms {
            match atom {
                PathAtom::Unit(SingleUnit::One(character)) if character.is_ascii() => {
                    let byte = *character as u8;
                    if guard_offset != candidate_offset
                        && guard.as_ref().is_none_or(|(_, current)| {
                            candidate_frequency(byte) < candidate_frequency(*current)
                        })
                    {
                        guard = Some((guard_offset, byte));
                    }
                    guard_offset += 1;
                }
                PathAtom::Unit(_) => guard_offset += 1,
                PathAtom::EndAnchor(_) => {}
                _ => break,
            }
        }
        Some(PathOpenerBranch {
            candidates,
            candidate_offset,
            guard,
            atoms,
        })
    }

    fn optional_prefix_candidates(branch: &PathOpenerBranch) -> Option<Vec<PathOpenerBranch>> {
        let mut prefixes = vec![Vec::new()];
        let mut optional_start = None;
        for atom in &branch.atoms {
            match atom {
                PathAtom::Repeat {
                    unit: SingleUnit::One(character),
                    min: 0,
                    max: 1,
                } if character.is_ascii() => {
                    if prefixes.len() > 32 {
                        return None;
                    }
                    optional_start.get_or_insert(prefixes[0].len());
                    let absent = prefixes.clone();
                    for prefix in &mut prefixes {
                        prefix.push(PathAtom::Unit(SingleUnit::One(*character)));
                    }
                    prefixes.extend(absent);
                }
                PathAtom::Unit(SingleUnit::One(character)) if character.is_ascii() => {
                    for prefix in &mut prefixes {
                        prefix.push(atom.clone());
                    }
                }
                PathAtom::Unit(SingleUnit::Set(class))
                    if class_run_ranges(class).is_some_and(|(_, high)| !high)
                        && ascii_bitmap(class).is_some() =>
                {
                    for prefix in &mut prefixes {
                        prefix.push(atom.clone());
                    }
                }
                _ => break,
            }
        }
        let optional_start = optional_start?;
        let mut candidates = Vec::with_capacity(prefixes.len());
        for prefix in prefixes {
            let mut candidate = candidate_branch(prefix)?;
            if candidate.candidate_offset < optional_start {
                return None;
            }
            // Only candidate positions expand; the deterministic verifier keeps its repeats.
            candidate.atoms.clone_from(&branch.atoms);
            candidates.push(candidate);
        }
        Some(candidates)
    }

    fn expand_root(root: &Node) -> Vec<Node> {
        fn expand(node: &Node, limit: usize) -> Option<Vec<Node>> {
            match peel(node) {
                Node::Alternate(branches) => {
                    let mut out = Vec::new();
                    for branch in branches {
                        out.extend(expand(branch, limit)?);
                        if out.len() > limit {
                            return None;
                        }
                    }
                    Some(out)
                }
                Node::Concatenate(children) => {
                    let mut out = vec![Vec::new()];
                    for child in children {
                        let alternatives = expand(child, limit)?;
                        if out.len().checked_mul(alternatives.len())? > limit {
                            return None;
                        }
                        let mut product = Vec::with_capacity(out.len() * alternatives.len());
                        for prefix in &out {
                            for alternative in &alternatives {
                                let mut combined = prefix.clone();
                                match peel(alternative) {
                                    Node::Concatenate(parts) => {
                                        combined.extend(parts.iter().cloned());
                                    }
                                    Node::Empty => {}
                                    node => combined.push(node.clone()),
                                }
                                product.push(combined);
                            }
                        }
                        out = product;
                    }
                    Some(out.into_iter().map(Node::Concatenate).collect())
                }
                node => Some(vec![node.clone()]),
            }
        }
        expand(root, 64).unwrap_or_default()
    }

    let mut branches = Vec::new();
    for branch in expand_root(root) {
        let mut atoms = Vec::new();
        if !append_atoms(&branch, &mut atoms) || atoms.is_empty() {
            return None;
        }
        if atoms.len() >= 2
            && let [
                ..,
                PathAtom::Repeat {
                    unit: optional,
                    min: 0,
                    max: 1,
                },
                PathAtom::Repeat {
                    unit: tail, min, ..
                },
            ] = atoms.as_slice()
            && *min > 0
            && matches!(optional, SingleUnit::One(character) if contains(tail, *character))
        {
            atoms.remove(atoms.len() - 2);
        }
        if !deterministic_repeats(&atoms) {
            return None;
        }
        branches.push(candidate_branch(atoms)?);
    }
    if branches.is_empty() || branches.len() > 64 {
        return None;
    }
    let path_separators = branches
        .iter()
        .flat_map(|branch| branch.atoms.iter())
        .filter(|atom| {
            matches!(
                atom,
                PathAtom::Unit(unit) if contains(unit, '/') || contains(unit, '\\')
            )
        })
        .count();
    if path_separators < 2 {
        return None;
    }
    let mut candidates = branches
        .iter()
        .flat_map(|branch| branch.candidates.iter().copied())
        .collect::<Vec<_>>();
    candidates.sort_unstable();
    candidates.dedup();
    if candidates.len() > 1
        && let Some(PathAtom::Unit(SingleUnit::One(opener))) =
            branches.first().and_then(|branch| branch.atoms.first())
        && opener.is_ascii()
        && let Ok(opener) = u8::try_from(*opener)
        && candidates.contains(&opener)
        && branches.iter().all(|branch| {
            matches!(
                branch.atoms.first(),
                Some(PathAtom::Unit(SingleUnit::One(character)))
                    if u32::from(*character) == u32::from(opener)
            )
        })
    {
        for branch in &mut branches {
            if branch.candidate_offset != 0 {
                branch.guard = match branch.candidates.as_slice() {
                    [byte] => Some((branch.candidate_offset, *byte)),
                    _ => None,
                };
            }
            branch.candidates = vec![opener];
            branch.candidate_offset = 0;
        }
        candidates = vec![opener];
    }
    let probes = shared_prefix_probes(&branches);
    if candidates.len() > 16 {
        return None;
    }
    let original = PathOpenerCount {
        candidates,
        branches,
        probes,
    };
    let Some(groups) = original
        .branches
        .iter()
        .map(optional_prefix_candidates)
        .collect::<Option<Vec<_>>>()
    else {
        return Some(original);
    };
    let branches = groups.into_iter().flatten().collect::<Vec<_>>();
    if branches.len() > 64 {
        return Some(original);
    }
    let mut candidates = branches
        .iter()
        .flat_map(|branch| branch.candidates.iter().copied())
        .collect::<Vec<_>>();
    candidates.sort_unstable();
    candidates.dedup();
    if candidates.len() > 16 {
        return Some(original);
    }
    let probes = shared_prefix_probes(&branches);
    Some(PathOpenerCount {
        candidates,
        branches,
        probes,
    })
}

/// Probes for a literal prefix that every branch starts with, when every
/// branch also anchors on the same byte of it.
///
/// The anchor and the rarest other byte filter, and the byte farthest from
/// both confirms: neighbouring bytes are correlated, so a confirmation from
/// across the prefix rejects the repetitions of a word that an adjacent pair
/// accepts.
pub(super) fn shared_prefix_probes(branches: &[PathOpenerBranch]) -> Option<Vec<(usize, u8)>> {
    let prefix = |branch: &PathOpenerBranch| {
        branch
            .atoms
            .iter()
            .map_while(|atom| match atom {
                PathAtom::Unit(SingleUnit::One(character)) if character.is_ascii() => {
                    Some(*character as u8)
                }
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let (first, rest) = branches.split_first()?;
    let mut shared = prefix(first);
    for branch in rest {
        let other = prefix(branch);
        let common = shared
            .iter()
            .zip(&other)
            .take_while(|(left, right)| left == right)
            .count();
        shared.truncate(common);
    }
    let anchor = first.candidate_offset;
    if shared.len() < 2
        || anchor >= shared.len()
        || first.candidates != [shared[anchor]]
        || rest.iter().any(|branch| {
            branch.candidate_offset != anchor || branch.candidates != first.candidates
        })
    {
        return None;
    }
    let mut chosen = vec![anchor];
    let second = (0..shared.len())
        .filter(|&index| index != anchor)
        .min_by_key(|&index| {
            (
                shared[index] == shared[anchor],
                super::byte_rank(shared[index]),
                index,
            )
        })?;
    chosen.push(second);
    if let Some(third) = (0..shared.len())
        .filter(|index| !chosen.contains(index))
        .max_by_key(|&index| {
            let distance = chosen
                .iter()
                .map(|&probe| probe.abs_diff(index))
                .min()
                .unwrap_or(0);
            (distance, Reverse(super::byte_rank(shared[index])))
        })
    {
        chosen.push(third);
    }
    Some(
        chosen
            .into_iter()
            .map(|index| (index, shared[index]))
            .collect(),
    )
}

pub(super) fn shared_class_path_prefix_pair(
    branches: &[PathOpenerBranch],
) -> Option<(usize, u8, u8)> {
    let (first, rest) = branches.split_first()?;
    if rest.is_empty()
        || !branches.iter().all(|branch| {
            let Some(PathAtom::Unit(SingleUnit::Set(class))) = branch.atoms.first() else {
                return false;
            };
            class_run_ranges(class).is_some_and(|(_, high)| !high)
                && ascii_bitmap(class).is_some_and(|mask| {
                    (2..=3).contains(&mask.count_ones())
                        && mask & (1u128 << b'/') != 0
                        && mask & (1u128 << b'\\') != 0
                })
        })
    {
        return None;
    }
    let prefix = |branch: &PathOpenerBranch| {
        branch
            .atoms
            .iter()
            .skip(1)
            .map_while(|atom| match atom {
                PathAtom::Unit(SingleUnit::One(character)) if character.is_ascii() => {
                    Some(*character as u8)
                }
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let mut shared = prefix(first);
    for branch in rest {
        let other = prefix(branch);
        shared.truncate(
            shared
                .iter()
                .zip(&other)
                .take_while(|(left, right)| left == right)
                .count(),
        );
    }
    if shared.len() < 4 {
        return None;
    }
    let offset = (0..shared.len() - 1).min_by_key(|&index| {
        u32::from(super::byte_rank(shared[index])) + u32::from(super::byte_rank(shared[index + 1]))
    })?;
    Some((offset + 1, shared[offset], shared[offset + 1]))
}

pub(super) fn edge_path_literal_count(root: &Node) -> Option<EdgePathLiteralCount> {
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

    fn ascii_members(node: &Node) -> Option<Vec<u8>> {
        let Node::Set(class) = peel(node) else {
            return None;
        };
        let mask = ascii_bitmap(class)?;
        let members = (0u8..0x80)
            .filter(|byte| mask & (1u128 << byte) != 0)
            .collect::<Vec<_>>();
        (!members.is_empty() && members.len() <= 4).then_some(members)
    }

    fn left_edge(node: &Node) -> Option<Vec<u8>> {
        let Node::Alternate(branches) = peel(node) else {
            return None;
        };
        let mut anchored = false;
        let mut bytes = Vec::new();
        for branch in branches {
            match peel(branch) {
                Node::Anchor(AnchorKind::Beginning) => anchored = true,
                Node::One(character) if character.is_ascii() => bytes.push(*character as u8),
                _ => return None,
            }
        }
        bytes.sort_unstable();
        bytes.dedup();
        (anchored && !bytes.is_empty() && bytes.len() <= 4).then_some(bytes)
    }

    fn right_edge(node: &Node) -> Option<(AnchorKind, Vec<u8>)> {
        let Node::Alternate(branches) = peel(node) else {
            return None;
        };
        let mut anchor = None;
        let mut bytes = Vec::new();
        for branch in branches {
            match peel(branch) {
                Node::Anchor(actual @ (AnchorKind::End | AnchorKind::EndZ)) => {
                    anchor = Some(*actual);
                }
                Node::One(character) if character.is_ascii() => bytes.push(*character as u8),
                Node::Set(class) => {
                    let mask = ascii_bitmap(class)?;
                    bytes.extend((0u8..0x80).filter(|byte| mask & (1u128 << byte) != 0));
                }
                _ => return None,
            }
        }
        bytes.sort_unstable();
        bytes.dedup();
        (anchor.is_some() && !bytes.is_empty() && bytes.len() <= 4)
            .then(|| (anchor.expect("checked"), bytes))
    }

    let Node::Concatenate(nodes) = peel(root) else {
        return None;
    };
    let [left, optional, first, middle, second, right] = nodes.as_slice() else {
        return None;
    };
    let leading = left_edge(left)?;
    let [leading] = leading.as_slice() else {
        return None;
    };
    let Node::SingleLoop {
        unit: SingleUnit::One(optional),
        min: 0,
        max: 1,
        ..
    } = peel(optional)
    else {
        return None;
    };
    if !optional.is_ascii() {
        return None;
    }
    let first = literal(first)?;
    let middle = ascii_members(middle)?;
    let second = literal(second)?;
    let (end_anchor, trailing) = right_edge(right)?;
    if first.len() < 2 || second.is_empty() {
        return None;
    }
    Some(EdgePathLiteralCount {
        leading: *leading,
        optional: *optional as u8,
        first,
        middle,
        second,
        trailing,
        end_anchor,
    })
}

pub(super) fn candidate_path_field_count(root: &Node) -> Option<CandidatePathFieldCount> {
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

    fn repeat(node: &Node, min: u32) -> Option<SingleUnit> {
        let Node::SingleLoop {
            unit,
            min: actual_min,
            max: INFINITE,
            ..
        } = peel(node)
        else {
            return None;
        };
        (*actual_min == min).then(|| unit.clone())
    }

    fn contains(unit: &SingleUnit, character: char) -> bool {
        match unit {
            SingleUnit::One(expected) => *expected == character,
            SingleUnit::Notone(excluded) => *excluded != character,
            SingleUnit::Set(class) => class.contains(character),
        }
    }

    fn ascii_exclusions(unit: &SingleUnit) -> Option<Vec<u8>> {
        let mut excluded = match unit {
            SingleUnit::Notone(character) if character.is_ascii() => vec![*character as u8],
            SingleUnit::Set(class) if class.negated && !class.has_ops() => {
                let mut bytes = Vec::new();
                for item in &class.items {
                    let ClassItem::Range(lo, hi) = item else {
                        return None;
                    };
                    if !lo.is_ascii() || !hi.is_ascii() {
                        return None;
                    }
                    bytes.extend((*lo as u8)..=(*hi as u8));
                    if bytes.len() > 4 {
                        return None;
                    }
                }
                bytes
            }
            _ => return None,
        };
        excluded.sort_unstable();
        excluded.dedup();
        (!excluded.is_empty()).then_some(excluded)
    }

    let Node::Concatenate(nodes) = peel(root) else {
        return None;
    };
    let [opener, prefix, middle, field, suffix] = nodes.as_slice() else {
        return None;
    };
    let Node::One(opener) = peel(opener) else {
        return None;
    };
    if !opener.is_ascii() {
        return None;
    }
    let prefix = repeat(prefix, 0)?;
    let middle = literal(middle)?;
    let field = repeat(field, 1)?;
    let suffix = literal(suffix)?;
    if middle.len() < 4
        || middle.as_bytes().first() != Some(&(*opener as u8))
        || suffix.is_empty()
        || !contains(&prefix, *opener)
        || !middle.chars().all(|character| contains(&prefix, character))
        || contains(&field, *opener)
    {
        return None;
    }
    Some(CandidatePathFieldCount {
        opener: *opener as u8,
        prefix_excluded: ascii_exclusions(&prefix)?,
        middle,
        field_excluded: ascii_exclusions(&field)?,
        suffix,
    })
}
