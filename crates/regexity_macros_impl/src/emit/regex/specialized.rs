//! Literal-set, numeric-token alternation, Shift-And, end-guard, and DFA cost-gate emitters.

use super::*;

#[cfg(test)]
pub(in crate::emit) fn emit_literal_set(
    literals: &[String],
    ci: bool,
    opts: &EmitContext,
) -> TokenStream {
    emit_literal_set_planned(literals, ci, opts).tokens
}

pub(super) fn literal_pair_can_overlap(left: &[u8], right: &[u8]) -> bool {
    let left_len = isize::try_from(left.len()).expect("literal length fits isize");
    let right_len = isize::try_from(right.len()).expect("literal length fits isize");
    (1 - right_len..left_len).any(|offset| {
        let left_start = (offset.max(0)).cast_unsigned();
        let right_start = ((-offset).max(0)).cast_unsigned();
        let overlap = (left.len() - left_start).min(right.len() - right_start);
        left[left_start..left_start + overlap] == right[right_start..right_start + overlap]
    })
}

pub(super) fn literal_has_border(literal: &[u8]) -> bool {
    (1..literal.len()).any(|offset| literal[offset..] == literal[..literal.len() - offset])
}

pub(super) fn optional_affix_count_literals(literals: &[String]) -> Option<Vec<String>> {
    if !(4..=16).contains(&literals.len())
        || literals
            .iter()
            .any(|literal| !literal.is_ascii() || literal.len() < 3)
    {
        return None;
    }
    let first = literals.first()?.as_bytes();
    let prefix = first.first().copied().filter(u8::is_ascii_punctuation);
    let suffix = first.last().copied().filter(u8::is_ascii_punctuation);
    if prefix.is_none() && suffix.is_none() {
        return None;
    }
    let mut bare = Vec::new();
    for literal in literals {
        let mut text = literal.as_str();
        if let Some(prefix) = prefix {
            text = text.strip_prefix(char::from(prefix)).unwrap_or(text);
        }
        if let Some(suffix) = suffix {
            text = text.strip_suffix(char::from(suffix)).unwrap_or(text);
        }
        if text.len() < 3
            || prefix.is_some_and(|byte| text.as_bytes().contains(&byte))
            || suffix.is_some_and(|byte| text.as_bytes().contains(&byte))
        {
            return None;
        }
        if !bare.iter().any(|literal| literal == text) {
            bare.push(text.to_owned());
        }
    }
    // Every bare word must allow every affix combination. Disjoint affixes
    // change spans, but cannot consume another independent word's start.
    let combinations = (1 + usize::from(prefix.is_some())) * (1 + usize::from(suffix.is_some()));
    if !(2..=4).contains(&bare.len()) || bare.len() * combinations != literals.len() {
        return None;
    }
    for text in &bare {
        for leading in [None, prefix]
            .into_iter()
            .take(1 + usize::from(prefix.is_some()))
        {
            for trailing in [None, suffix]
                .into_iter()
                .take(1 + usize::from(suffix.is_some()))
            {
                let mut expected = String::new();
                if let Some(byte) = leading {
                    expected.push(char::from(byte));
                }
                expected.push_str(text);
                if let Some(byte) = trailing {
                    expected.push(char::from(byte));
                }
                if !literals.contains(&expected) {
                    return None;
                }
            }
        }
    }
    Some(bare)
}

pub(super) fn emit_optional_affix_count_dispatch(
    literals: &[String],
    optimized: TokenStream,
    fallback: TokenStream,
) -> TokenStream {
    let mut starts = literals
        .iter()
        .map(|literal| literal.as_bytes()[0])
        .collect::<Vec<_>>();
    starts.sort_unstable();
    starts.dedup();
    let shared = starts.iter().fold(u8::MAX, |mask, byte| mask & byte);
    let head_bit = shared & shared.wrapping_neg();
    let density_hint = if head_bit != 0 {
        let bit = Literal::u8_unsuffixed(head_bit);
        quote! { bytes.first().is_some_and(|&byte| byte & #bit != 0) }
    } else {
        let starts = starts.into_iter().map(Literal::u8_unsuffixed);
        quote! { bytes.first().is_some_and(|&byte| matches!(byte, #(#starts)|*)) }
    };
    let short_max = Literal::u64_unsuffixed(SHORT_BAND_MAX_LEN);
    // A shared head bit is only a density hint; both counters are exact.
    quote! {
        if bytes.len() <= #short_max || #density_hint {
            #optimized
        } else {
            #fallback
        }
    }
}

pub(super) fn independent_literal_count(
    literals: &[String],
    allow_unreduced: bool,
) -> Option<Vec<String>> {
    let mut retained = optional_affix_count_literals(literals).unwrap_or_else(|| literals.to_vec());
    if !(2..=8).contains(&retained.len())
        || literals
            .iter()
            .any(|literal| !literal.is_ascii() || literal.len() < 3)
    {
        return None;
    }
    loop {
        let removable = retained.iter().enumerate().position(|(index, literal)| {
            retained.iter().enumerate().any(|(other, suffix)| {
                index != other
                    && literal.len() > suffix.len()
                    && literal.strip_suffix(suffix).is_some_and(|prefix| {
                        // No competing match can start in the prefix that count discards.
                        prefix.bytes().all(|byte| {
                            retained.iter().enumerate().all(|(candidate, text)| {
                                candidate == index || text.as_bytes()[0] != byte
                            })
                        })
                    })
            })
        });
        let Some(index) = removable else {
            break;
        };
        retained.remove(index);
    }
    let reduced = retained.len() < literals.len();
    if !(2..=4).contains(&retained.len())
        || (!reduced
            && (!allow_unreduced
                || retained.len() != 3
                || retained.iter().any(|literal| literal.len() > 32)
                || terminal_literal_count(&retained).is_some()
                || independent_literal_probe(&retained).is_none()))
    {
        return None;
    }
    for (index, literal) in retained.iter().enumerate() {
        if retained[index + 1..].iter().any(|other| {
            (!reduced && literal.as_bytes()[..2] == other.as_bytes()[..2])
                || literal_pair_can_overlap(literal.as_bytes(), other.as_bytes())
        }) {
            return None;
        }
    }
    Some(retained)
}

pub(super) fn independent_literal_probe(literals: &[String]) -> Option<(usize, Vec<u8>)> {
    let min_len = literals.iter().map(String::len).min()?;
    (0..min_len)
        .map(|offset| {
            let mut bytes = literals
                .iter()
                .map(|literal| literal.as_bytes()[offset])
                .collect::<Vec<_>>();
            bytes.sort_unstable();
            bytes.dedup();
            (offset, bytes)
        })
        .filter(|(_, bytes)| bytes.len() <= 2)
        .min_by_key(|(_, bytes)| {
            bytes
                .iter()
                .map(|&byte| u32::from(byte_rank(byte)))
                .sum::<u32>()
        })
}

pub(super) fn emit_prefixed_literal_triple_count(
    literals: &[String],
    rt: &TokenStream,
) -> Option<TokenStream> {
    if !(4..=16).contains(&literals.len()) {
        return None;
    }
    let prefix = *literals.first()?.as_bytes().first()?;
    if !prefix.is_ascii_punctuation()
        || literals.iter().any(|literal| {
            let bytes = literal.as_bytes();
            bytes.len() != 3
                || bytes[0] != prefix
                || !bytes[1..].iter().all(u8::is_ascii_alphanumeric)
        })
    {
        return None;
    }
    let prefix = Literal::u8_unsuffixed(prefix);
    let pairs = literals.iter().map(|literal| {
        let bytes = literal.as_bytes();
        let first = Literal::u8_unsuffixed(bytes[1]);
        let second = Literal::u8_unsuffixed(bytes[2]);
        quote! { (#first, #second) }
    });
    Some(quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #[inline(never)]
            fn count_prefixed_triples(bytes: &[u8]) -> usize {
                let mut count = 0;
                let mut from = 0;
                while let Some(start) = #rt::find_byte_set(bytes, from, &[#prefix]) {
                    if let [first, second, ..] = &bytes[start + 1..]
                        && matches!((*first, *second), #(#pairs)|*)
                    {
                        count += 1;
                        from = start + 3;
                    } else {
                        from = start + 1;
                    }
                }
                count
            }
            count_prefixed_triples(bytes)
        }
    })
}

pub(super) fn emit_disjoint_field_literal_count(
    first: &[u8],
    second: &[u8],
    rt: &TokenStream,
) -> Option<TokenStream> {
    fn probe(literal: &[u8], other: &[u8]) -> Option<(usize, u8)> {
        if literal.len() < 4
            || !literal[0].is_ascii_whitespace()
            || !literal[literal.len() - 1].is_ascii_punctuation()
            || !literal[1..literal.len() - 1]
                .iter()
                .all(u8::is_ascii_uppercase)
        {
            return None;
        }
        literal
            .iter()
            .copied()
            .enumerate()
            .skip(1)
            .take(literal.len() - 2)
            .filter(|&(_, byte)| {
                !other.contains(&byte)
                    && literal.iter().position(|&candidate| candidate == byte)
                        == literal.iter().rposition(|&candidate| candidate == byte)
            })
            .min_by_key(|&(_, byte)| byte_rank(byte))
    }
    if first.first() != second.first() || first.last() != second.last() {
        return None;
    }
    let (first_at, first_byte) = probe(first, second)?;
    let (second_at, second_byte) = probe(second, first)?;
    let suffix = Literal::u8_unsuffixed(*first.last()?);
    let first = Literal::byte_string(first);
    let second = Literal::byte_string(second);
    let first_at = Literal::usize_unsuffixed(first_at);
    let second_at = Literal::usize_unsuffixed(second_at);
    let first_byte = Literal::u8_unsuffixed(first_byte);
    let second_byte = Literal::u8_unsuffixed(second_byte);
    Some(quote! {
        #[inline(never)]
        fn count_field_body_probes(bytes: &[u8]) -> usize {
            if !#rt::contains_byte(bytes, 0, #suffix) {
                return 0;
            }
            count_present(bytes)
        }
        #[inline(never)]
        fn count_present(bytes: &[u8]) -> usize {
            let mut total = 0;
            let mut from = 0;
            while let Some(hit) = #rt::find_byte_set(bytes, from, &[#first_byte, #second_byte]) {
                let (offset, literal): (usize, &[u8]) = if bytes[hit] == #first_byte {
                    (#first_at, #first)
                } else {
                    (#second_at, #second)
                };
                if let Some(start) = hit.checked_sub(offset)
                    && bytes[start..].starts_with(literal)
                {
                    total += 1;
                }
                from = hit + 1;
            }
            total
        }
        if bytes.len() > 256 {
            return count_field_body_probes(bytes);
        }
    })
}

pub(super) fn emit_independent_literal_count(literals: &[String], rt: &TokenStream) -> TokenStream {
    let min_len = literals
        .iter()
        .map(String::len)
        .min()
        .expect("nonempty literal set");
    let guard = (literals.len() == 3)
        .then(|| independent_literal_probe(literals))
        .flatten()
        .map(|(offset, bytes)| {
            let pair_guard = (offset > 0).then(|| {
                let mut previous = literals
                    .iter()
                    .map(|literal| literal.as_bytes()[offset - 1])
                    .collect::<Vec<_>>();
                previous.sort_unstable();
                previous.dedup();
                let members = previous.iter().map(|&byte| {
                    let byte = Literal::u8_unsuffixed(byte);
                    quote! { bytes[found - 1] == #byte }
                });
                let first = previous.iter().map(|&byte| {
                    let byte = Literal::u8_unsuffixed(byte);
                    quote! { (#byte, #byte) }
                });
                let second = bytes.iter().map(|&byte| {
                    let byte = Literal::u8_unsuffixed(byte);
                    quote! { (#byte, #byte) }
                });
                quote! {
                    let found = if found > 0 && (#(#members)||*) {
                        found
                    } else {
                        static FIRST: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                        static SECOND: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                        let ::core::option::Option::Some(pair) = FIRST
                            .get_or_init(|| #rt::RangeScanner::new(&[#(#first),*], false))
                            .find_pair(
                                SECOND.get_or_init(|| #rt::RangeScanner::new(&[#(#second),*], false)),
                                bytes,
                                found.saturating_sub(1),
                            )
                        else {
                            return 0;
                        };
                        pair + 1
                    };
                }
            });
            let tail_guard = literals[0]
                .bytes()
                .filter(|&byte| {
                    literals
                        .iter()
                        .all(|literal| literal.as_bytes().contains(&byte))
                })
                .min_by_key(|&byte| byte_rank(byte))
                .map(|byte| {
                    let suffix = literals
                        .iter()
                        .map(|literal| {
                            literal.len()
                                - literal
                                    .as_bytes()
                                    .iter()
                                    .position(|&candidate| candidate == byte)
                                    .expect("shared literal byte")
                        })
                        .max()
                        .expect("nonempty literal set");
                    let suffix = Literal::usize_unsuffixed(suffix);
                    let needle = Literal::byte_string(&[byte]);
                    let offset = Literal::usize_unsuffixed(offset);
                    quote! {
                        static LAST: #rt::OnceLock<#rt::SubstringRev> = #rt::OnceLock::new();
                        let ::core::option::Option::Some(last) = LAST
                            .get_or_init(|| #rt::SubstringRev::new(#needle))
                            .rfind(bytes, found.saturating_sub(#offset), end)
                        else {
                            return 0;
                        };
                        let end = end.min(last.saturating_add(#suffix));
                    }
                });
            let offset = Literal::usize_unsuffixed(offset);
            let bytes = bytes.into_iter().map(Literal::u8_unsuffixed);
            quote! {
                let ::core::option::Option::Some(found) =
                    #rt::find_byte_set(bytes, 0, &[#(#bytes),*])
                else {
                    return 0;
                };
                let (found, end) = if bytes.len() > 256 {
                    #pair_guard
                    let end = bytes.len();
                    #tail_guard
                    (found, end)
                } else {
                    (found, bytes.len())
                };
                let bytes = &bytes[found.saturating_sub(#offset)..end];
            }
        });
    let guard = guard.or_else(|| {
        literals[0]
            .bytes()
            .filter(|&byte| {
                literals
                    .iter()
                    .all(|literal| literal.as_bytes().contains(&byte))
            })
            .min_by_key(|&byte| byte_rank(byte))
            .map(|byte| {
                let offset = literals
                    .iter()
                    .map(|literal| {
                        literal
                            .as_bytes()
                            .iter()
                            .position(|&candidate| candidate == byte)
                            .expect("shared literal byte")
                    })
                    .max()
                    .expect("nonempty literal set");
                let offset = Literal::usize_unsuffixed(offset);
                let byte = Literal::u8_unsuffixed(byte);
                quote! {
                    let ::core::option::Option::Some(found) =
                        #rt::find_byte_set(bytes, 0, &[#byte])
                    else {
                        return 0;
                    };
                    let bytes = &bytes[found.saturating_sub(#offset)..];
                }
            })
    });
    let mut definitions = Vec::new();
    let mut counts = Vec::new();
    for (index, literal) in literals.iter().enumerate() {
        let finder = format_ident!("INDEPENDENT_LITERAL_{index}");
        let needle = Literal::byte_string(literal.as_bytes());
        definitions.push(quote! {
            static #finder: #rt::OnceLock<#rt::Substring> = #rt::OnceLock::new();
        });
        let count = exact_literal_count_body(
            literal.as_bytes(),
            rt,
            &quote! { #finder.get_or_init(|| #rt::Substring::new(#needle)) },
        );
        counts.push(quote! { { #count } });
    }
    quote! {
        #(#definitions)*

        #[inline(never)]
        pub fn count(bytes: &[u8]) -> usize {
            if bytes.len() < #min_len {
                return 0;
            }
            #guard
            (#(#counts)+*)
        }
    }
}

pub(super) fn leading_literal_count(literals: &[String]) -> Option<(Vec<u8>, Vec<u8>)> {
    if !(2..=8).contains(&literals.len())
        || literals
            .iter()
            .any(|literal| !literal.is_ascii() || !(3..=32).contains(&literal.len()))
    {
        return None;
    }
    let mut starts = literals
        .iter()
        .map(|literal| literal.as_bytes()[0])
        .collect::<Vec<_>>();
    starts.sort_unstable();
    starts.dedup();
    if !(2..=3).contains(&starts.len())
        || starts.len() == literals.len()
        || literals.iter().any(|literal| {
            literal.as_bytes()[1..]
                .iter()
                .any(|byte| starts.contains(byte))
        })
    {
        return None;
    }
    let mut continuations = literals
        .iter()
        .map(|literal| literal.as_bytes()[1])
        .collect::<Vec<_>>();
    continuations.sort_unstable();
    continuations.dedup();
    (continuations.len() <= 3).then_some((starts, continuations))
}

pub(super) fn emit_leading_literal_count(
    literals: &[String],
    starts: &[u8],
    continuations: &[u8],
    rt: &TokenStream,
) -> TokenStream {
    let min_len = literals
        .iter()
        .map(String::len)
        .min()
        .expect("nonempty literal set");
    let starts = starts.iter().copied().map(Literal::u8_unsuffixed);
    let continuations = continuations.iter().copied().map(Literal::u8_unsuffixed);
    let comparisons = literals.iter().map(|literal| {
        let literal = Literal::byte_string(literal.as_bytes());
        quote! { rest.starts_with(#literal) }
    });
    quote! {
        {
            #[inline(never)]
            fn count_leading_literals(bytes: &[u8]) -> usize {
                if #rt::find_byte_set(bytes, 0, &[#(#continuations),*]).is_none() {
                    return 0;
                }
                let mut remaining = bytes;
                let mut count = 0usize;
                while remaining.len() >= #min_len {
                    let ::core::option::Option::Some(start) =
                        #rt::find_byte_set(remaining, 0, &[#(#starts),*])
                    else {
                        break;
                    };
                    let rest = &remaining[start..];
                    if false #(|| (#comparisons))* {
                        count += 1;
                    }
                    remaining = &rest[1..];
                }
                count
            }
            count_leading_literals(bytes)
        }
    }
}

pub(super) fn terminal_literal_count(literals: &[String]) -> Option<u8> {
    if !(2..=8).contains(&literals.len())
        || literals
            .iter()
            .any(|literal| !literal.is_ascii() || !(3..=32).contains(&literal.len()))
    {
        return None;
    }
    let terminal = *literals[0].as_bytes().last()?;
    literals
        .iter()
        .all(|literal| {
            let bytes = literal.as_bytes();
            bytes.last() == Some(&terminal) && !bytes[..bytes.len() - 1].contains(&terminal)
        })
        .then_some(terminal)
}

pub(super) fn terminal_class_literal_count(literals: &[String]) -> Option<(Vec<u8>, Vec<String>)> {
    if !(2..=32).contains(&literals.len())
        || literals
            .iter()
            .any(|literal| !literal.is_ascii() || !(4..=32).contains(&literal.len()))
    {
        return None;
    }
    let mut terminals = literals
        .iter()
        .map(|literal| *literal.as_bytes().last().expect("nonempty literal"))
        .collect::<Vec<_>>();
    terminals.sort_unstable();
    terminals.dedup();
    if !(2..=3).contains(&terminals.len()) {
        return None;
    }
    let mut prefixes = literals
        .iter()
        .map(|literal| literal[..literal.len() - 1].to_owned())
        .collect::<Vec<_>>();
    prefixes.sort_unstable();
    prefixes.dedup();
    if prefixes.iter().any(|prefix| {
        prefix.bytes().any(|byte| terminals.contains(&byte))
            || terminals.iter().any(|&terminal| {
                !literals.iter().any(|literal| {
                    literal.len() == prefix.len() + 1
                        && literal.starts_with(prefix)
                        && literal.as_bytes().last() == Some(&terminal)
                })
            })
    }) {
        return None;
    }
    // No match contains another terminal, so only suffix-minimal prefixes matter.
    let prefixes = prefixes
        .iter()
        .filter(|prefix| {
            !prefixes
                .iter()
                .any(|other| other.len() < prefix.len() && prefix.ends_with(other.as_str()))
        })
        .cloned()
        .collect::<Vec<_>>();
    (prefixes.len() <= 4).then_some((terminals, prefixes))
}

pub(super) fn emit_terminal_class_literal_count(
    terminals: &[u8],
    prefixes: &[String],
    rt: &TokenStream,
) -> TokenStream {
    let from = prefixes
        .iter()
        .map(String::len)
        .min()
        .expect("nonempty prefixes");
    let mut previous = prefixes
        .iter()
        .map(|prefix| *prefix.as_bytes().last().expect("nonempty prefix"))
        .collect::<Vec<_>>();
    previous.sort_unstable();
    previous.dedup();
    let first = previous.iter().map(|&byte| {
        let byte = Literal::u8_unsuffixed(byte);
        quote! { (#byte, #byte) }
    });
    let second = terminals.iter().map(|&byte| {
        let byte = Literal::u8_unsuffixed(byte);
        quote! { (#byte, #byte) }
    });
    let comparisons = prefixes.iter().map(|prefix| {
        let length = Literal::usize_unsuffixed(prefix.len());
        let prefix = Literal::byte_string(prefix.as_bytes());
        quote! { end >= #length && &bytes[end - #length..end] == #prefix }
    });
    quote! {
        {
            #[inline(never)]
            fn count_terminal_classes(bytes: &[u8]) -> usize {
                static FIRST: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                static SECOND: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                let first = FIRST.get_or_init(|| #rt::RangeScanner::new(&[#(#first),*], false));
                let second = SECOND.get_or_init(|| #rt::RangeScanner::new(&[#(#second),*], false));
                let mut from = #from;
                let mut count = 0usize;
                while let ::core::option::Option::Some(pair) =
                    first.find_pair(second, bytes, from - 1)
                {
                    let end = pair + 1;
                    if false #(|| (#comparisons))* {
                        count += 1;
                    }
                    from = end + 1;
                }
                count
            }
            count_terminal_classes(bytes)
        }
    }
}

pub(super) fn emit_terminal_literal_count(
    literals: &[String],
    terminal: u8,
    rt: &TokenStream,
) -> TokenStream {
    let terminal = Literal::u8_unsuffixed(terminal);
    let min_len = literals
        .iter()
        .map(String::len)
        .min()
        .expect("nonempty literal set");
    let comparisons = literals.iter().map(|literal| {
        let length = Literal::usize_unsuffixed(literal.len() - 1);
        let prefix = Literal::byte_string(&literal.as_bytes()[..literal.len() - 1]);
        quote! { end >= #length && &bytes[end - #length..end] == #prefix }
    });
    quote! {
        {
            #[inline(never)]
            fn count_terminal_literals(bytes: &[u8]) -> usize {
                let mut from = #min_len - 1;
                let mut count = 0usize;
                while let ::core::option::Option::Some(end) =
                    #rt::find_byte_set(bytes, from, &[#terminal])
                {
                    if false #(|| (#comparisons))* {
                        count += 1;
                    }
                    from = end + 1;
                }
                count
            }
            count_terminal_literals(bytes)
        }
    }
}

pub(super) fn emit_literal_set_planned(
    literals: &[String],
    ci: bool,
    opts: &EmitContext,
) -> EarlyEmission {
    let type_ident = Ident::new(&opts.type_name, Span::call_site());
    let module = Ident::new(
        &format!("__regexity_{}", opts.type_name.to_lowercase()),
        Span::call_site(),
    );
    let vis = &opts.visibility;
    let attrs = &opts.attributes;
    let rt = &opts.runtime_path;
    let literal_set_required = opts.required_facts.selected.fact();
    let common_prefix_class_suffix = (!ci)
        .then(|| common_prefix_class_suffix_literals(literals))
        .flatten();
    let heterogeneous_pair = (!ci)
        .then(|| {
            let [first, second] = literals else {
                return None;
            };
            (first.len().min(second.len()) <= 2
                && first.len().max(second.len()) >= 4
                && first.as_bytes().first() != second.as_bytes().first()
                && !literal_pair_can_overlap(first.as_bytes(), second.as_bytes())
                && !literal_has_border(first.as_bytes())
                && !literal_has_border(second.as_bytes()))
            .then(|| (first.as_bytes().to_vec(), second.as_bytes().to_vec()))
        })
        .flatten();
    let merged_unicode_literals =
        merged_unicode_literal_set(literals, ci, opts.bytes).then_some(literals);
    let paired_class = (!ci
        && opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && opts.forced_backend.is_none()
        && opts.forced_operation.is_none())
    .then(|| paired_class_literals(literals))
    .flatten();
    let disjoint_class = (!ci
        && opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && opts.forced_backend.is_none()
        && opts.forced_operation.is_none())
    .then(|| disjoint_class_literal_set(literals, true))
    .flatten();
    let disjoint_class_short_only = disjoint_class
        .as_ref()
        .is_some_and(|(class, literals)| disjoint_class_literal_prefers_grouped(class, literals));
    let leading_literals = (!ci
        && opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && opts.forced_backend.is_none()
        && opts.forced_operation.is_none())
    .then(|| leading_literal_count(literals))
    .flatten();
    let independent_literals = (!ci
        && opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && opts.forced_backend.is_none()
        && opts.forced_operation.is_none())
    .then(|| independent_literal_count(literals, true))
    .flatten();
    let terminal_literal = (!ci
        && opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && opts.forced_backend.is_none()
        && opts.forced_operation.is_none())
    .then(|| terminal_literal_count(literals))
    .flatten();
    let compact_literals = if ci && !opts.bytes {
        compact_folded_literals(literals)
    } else {
        Vec::new()
    };
    let expanded_literals = literals;
    let use_compact_folds = ci
        && !compact_literals.is_empty()
        && compact_literals.len() < literals.len()
        && compact_literals.len() <= 32;
    let literals = if use_compact_folds {
        compact_literals.as_slice()
    } else {
        literals
    };
    let folded_count_probe = use_compact_folds
        .then(|| folded_punctuation_probe(literals))
        .flatten();
    let lits = literals.iter().map(|s| Literal::string(s));
    // Case-sensitive sets use Aho-Corasick/Teddy. Case-insensitive sets prefer
    // ci-Teddy when eligible, otherwise case-variant Teddy plus inline verification.
    let ci_teddy_ok = ci
        && (literals.len() >= 3 && (literals.len() <= 8 || use_compact_folds))
        && literals.iter().all(|s| s.len() >= 3)
        && (literals.len() >= 5 || literals.iter().map(String::len).sum::<usize>() >= 24);
    let use_aho = !ci
        && literals.iter().any(|literal| !literal.is_ascii())
        && (!(2..=128).contains(&literals.len()) || literals.iter().any(String::is_empty));
    let min_len = if ci {
        0
    } else {
        literals
            .iter()
            .map(|literal| literal_needle(opts.bytes, literal).len())
            .min()
            .unwrap_or(0)
    };
    let lits2 = literals.iter().map(|s| Literal::string(s));
    let lits3 = literals.iter().map(|s| Literal::string(s));
    let fallback_lits = expanded_literals.iter().map(|s| Literal::string(s));
    let short_literal_checks = (!ci).then(|| {
        literals
            .iter()
            .map(|literal| {
                let needle = Literal::byte_string(&literal_needle(opts.bytes, literal));
                let len = Literal::usize_unsuffixed(literal_needle(opts.bytes, literal).len());
                quote! {
                    if bytes[start..].starts_with(#needle) {
                        return ::core::option::Option::Some((
                            start,
                            start + #len,
                            [::core::option::Option::None; NCAPS],
                        ));
                    }
                }
            })
            .collect::<Vec<_>>()
    });
    let short_literal_probes = (!ci).then(|| {
        literals
            .iter()
            .filter_map(|literal| literal_needle(opts.bytes, literal).first().copied())
            .map(Literal::u8_unsuffixed)
            .collect::<Vec<_>>()
    });
    let short_find = short_literal_checks
        .zip(short_literal_probes)
        .filter(|(checks, probes)| checks.len() <= 8 && !probes.is_empty())
        .map(|(checks, probes)| {
            quote! {
                let start = from;
                #(#checks)*
                if bytes.len().saturating_sub(from) <= 512 {
                    let mut search = from;
                    while let ::core::option::Option::Some(start) =
                        #rt::find_byte_set(bytes, search, &[#(#probes),*])
                    {
                        #(#checks)*
                        search = start + 1;
                    }
                    return ::core::option::Option::None;
                }
            }
        })
        .unwrap_or_default();
    let (set_ty, set_new) = if use_compact_folds {
        (
            quote! { #rt::CiFoldedLiteralSet },
            quote! {
                #rt::CiFoldedLiteralSet::new_with_fallback(
                    &[ #( #lits3 ),* ],
                    &[ #( #fallback_lits ),* ],
                    #ci_teddy_ok,
                )
            },
        )
    } else if ci_teddy_ok {
        (
            quote! { #rt::CiTeddy },
            quote! { #rt::CiTeddy::new(&[ #( #lits ),* ]).expect("ci-teddy buildable") },
        )
    } else if ci {
        (
            quote! { #rt::CiLiteralSet },
            quote! { #rt::CiLiteralSet::new(&[ #( #lits2 ),* ]) },
        )
    } else if use_aho {
        (
            quote! { #rt::AhoLiteralSet },
            quote! { #rt::AhoLiteralSet::new(&[ #( #lits2 ),* ]) },
        )
    } else {
        (
            quote! { #rt::LiteralSet },
            quote! { #rt::LiteralSet::new(&[ #( #lits2 ),* ], false) },
        )
    };
    let optional_prefix_bases = (use_compact_folds && literals.len() % 2 == 0).then(|| {
        let (prefixed, bare) = literals.split_at(literals.len() / 2);
        let prefix = prefixed.first()?.strip_suffix(bare.first()?)?;
        (!prefix.is_empty()
            && prefixed
                .iter()
                .zip(bare)
                .all(|(prefixed, bare)| prefixed.strip_suffix(bare) == Some(prefix)))
        .then_some((prefix, bare))
    });
    let optional_prefix_count = optional_prefix_bases.flatten().and_then(|(prefix, bare)| {
        let suffix = bare.first().and_then(|first| {
            (2..=first.len()).rev().find_map(|length| {
                let suffix = &first.as_bytes()[first.len() - length..];
                (suffix.iter().all(u8::is_ascii_punctuation)
                    && bare
                        .iter()
                        .all(|literal| literal.as_bytes().ends_with(suffix)))
                .then(|| suffix.to_vec())
            })
        })?;
        let holds_suffix_byte = |text: &[u8]| text.iter().any(|byte| suffix.contains(byte));
        let prefix_free = !holds_suffix_byte(prefix.as_bytes())
            && bare.iter().all(|literal| {
                !holds_suffix_byte(&literal.as_bytes()[..literal.len() - suffix.len()])
            });
        prefix_free.then(|| OptionalPrefixLiteralsCount {
            suffix,
            bare: bare.to_vec(),
        })
    });
    let has_folded_count_probe = folded_count_probe.is_some();
    let merged_literal_defs = merged_unicode_literals.map_or_else(TokenStream::new, |_| {
        quote! {
            static MERGED_COUNT_SET: #rt::OnceLock<#rt::MergedLiteralSet> =
                #rt::OnceLock::new();
        }
    });
    let has_merged_literal_count = merged_unicode_literals.is_some();
    let has_ascii_pair_count = !ci
        && literals
            .iter()
            .all(|literal| literal.is_ascii() && literal.len() == 2);
    let common_prefix_class_suffix_defs =
        common_prefix_class_suffix
            .as_ref()
            .map_or_else(TokenStream::new, |_| {
                quote! {
                    static PREFIX_FINDER: #rt::OnceLock<#rt::Substring> =
                        #rt::OnceLock::new();
                }
            });
    // Compare the three specialized literal-set Count kernels with ordinary set counting.
    // Descriptors defer token construction until selection, so losing kernels emit nothing.
    let mut count_portfolio: CountPortfolio<LiteralSetCountBody> = CountPortfolio::new(
        opts.pattern_facts.requirements(opts.semantic_profile),
        literal_set_required,
        opts.required_facts.selection,
        opts.forced_for(RegexOperation::Count)
            .or(opts.forced_backend),
        // Every candidate on this route is one of a fixed set of literals, so
        // a validated attempt reads at most the longest of them -- times
        // UTF-8's longest encoding, which case folding cannot exceed.
        literals
            .iter()
            .map(|literal| u32::try_from(literal.chars().count()).unwrap_or(INFINITE))
            .max()
            .filter(|&chars| chars != INFINITE)
            .map(|chars| chars.saturating_mul(4).max(1)),
    );
    let literal_set_max_validation = literals
        .iter()
        .map(|literal| u32::try_from(literal.chars().count()).unwrap_or(INFINITE))
        .max()
        .filter(|&chars| chars != INFINITE)
        .map(|chars| chars.saturating_mul(4).max(1));
    let common_prefix_spec =
        CountPlanSpec::literal_validated(CountKernel::CommonPrefixClassSuffix, true);
    let has_common_prefix_family = common_prefix_class_suffix.is_some();
    if let Some((prefix, branches)) = common_prefix_class_suffix {
        let complexity = common_prefix_spec.complexity_bound(literal_set_max_validation);
        count_portfolio.offer_work_deferred(
            common_prefix_spec,
            complexity,
            literal_set_work_equation(
                CountKernel::CommonPrefixClassSuffix,
                literal_set_required,
                rarest_byte_rank(&prefix),
                complexity,
            ),
            prefix.first().copied(),
            LiteralSetCountBody::CommonPrefixClassSuffix(prefix, branches),
        );
    }
    count_portfolio.offer_optional_deferred(
        CountPlanSpec::literal_validated(CountKernel::DisjointSuffixLiterals, true),
        heterogeneous_pair
            .map(|(first, second)| LiteralSetCountBody::DisjointSuffixLiterals(first, second)),
    );
    count_portfolio.offer_optional_deferred(
        CountPlanSpec::literal_validated(CountKernel::OptionalPrefixLiterals, true),
        optional_prefix_count
            .map(Box::new)
            .map(LiteralSetCountBody::OptionalPrefixLiterals),
    );
    let ordinary_kernel = if has_folded_count_probe {
        CountKernel::FoldedLiteralProbe
    } else {
        CountKernel::LiteralSet
    };
    let ordinary_spec = CountPlanSpec::literal_validated(ordinary_kernel, true);
    if has_common_prefix_family {
        let ordinary_complexity = ordinary_spec.complexity_bound(literal_set_max_validation);
        count_portfolio.offer_work_deferred(
            ordinary_spec,
            ordinary_complexity,
            literal_set_work_equation(
                ordinary_kernel,
                literal_set_required,
                literal_set_required.estimated_density,
                ordinary_complexity,
            ),
            None,
            LiteralSetCountBody::Ordinary,
        );
    } else {
        count_portfolio.offer_deferred(ordinary_spec, LiteralSetCountBody::Ordinary);
    }
    let has_paired_class_count = paired_class.is_some();
    let has_disjoint_class_count = disjoint_class.is_some();
    let has_leading_literal_count = leading_literals.is_some();
    let has_independent_literal_count = independent_literals.is_some();
    let has_terminal_literal_count = terminal_literal.is_some();
    let mut literal_set_count_context = LiteralSetCountContext {
        rt,
        opts,
        paired_class,
        disjoint_class,
        disjoint_class_short_only,
        leading_literals,
        independent_literals,
        terminal_literal,
        literals,
        ascii_pair: has_ascii_pair_count,
        merged_unicode: merged_unicode_literals,
        folded_probe: folded_count_probe,
    };
    count_portfolio.retain_uncalibrated_winner();
    let selected_count = count_portfolio
        .lower(&mut literal_set_count_context)
        .expect("the ordinary literal-set count is offered unconditionally");
    let count_dispatch = selected_count.dispatch;
    let has_specialized_count = has_ascii_pair_count
        || has_paired_class_count
        || has_disjoint_class_count
        || has_leading_literal_count
        || has_independent_literal_count
        || has_terminal_literal_count
        || has_merged_literal_count
        || count_dispatch.banded
        || !matches!(
            selected_count.plan.backend,
            PlanBackend::CountKernel(CountKernel::LiteralSet)
        );
    let count_backends = selected_count.backends;
    let mut count_plan = selected_count.plan;
    count_plan.backend = count_backends.chosen;
    count_plan.lowering = count_backends.chosen.lowering();
    let count_body = selected_count.tokens;

    let regex_impl = emit_regex_impl(
        &type_ident,
        rt,
        &module,
        if has_specialized_count {
            RegexImplShape::ForwardMemo
        } else {
            RegexImplShape::LiteralSet
        },
        opts.bytes,
        false,
    );
    let push_type = emit_push_type(&type_ident, vis, rt, opts.bytes, opts.push);
    let pattern_lit = &opts.pattern;
    let capture_names = capture_names_array(opts.capture_count, &opts.capture_names);
    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(&opts.pattern));
    EarlyEmission {
        count: count_plan,
        count_backends,
        count_dispatch,
        count_work: selected_count.work,
        tokens: quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = 1;
            pub const NGROUPS: usize = 1;
            pub const MIN_LEN: usize = #min_len;
            // A pure literal alternation has no capture groups, so only the
            // whole-match group ever participates.
            pub const STATIC_NGROUPS: ::core::option::Option<usize> =
                ::core::option::Option::Some(1);
            pub const PATTERN: &str = #pattern_lit;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] = #capture_names;

            #common_prefix_class_suffix_defs
            #merged_literal_defs
            static SET: #rt::OnceLock<#set_ty> = #rt::OnceLock::new();
            #[inline]
            pub fn set() -> &'static #set_ty {
                SET.get_or_init(|| #set_new)
            }

            pub fn run_from(bytes: &[u8], from: usize) -> ::core::option::Option<(usize, usize, Caps)> {
                #short_find
                set().find(bytes, from).map(|(s, e)| (s, e, [::core::option::Option::None; NCAPS]))
            }

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                if bytes.len() < MIN_LEN {
                    return 0;
                }
                #count_body
            }
        }

        #regex_impl
        #push_type
        },
    }
}

pub(super) fn emit_captured_compact_literal_set(
    plan: &CapturedCompactLiteralSet,
    opts: &EmitContext,
) -> TokenStream {
    let type_ident = Ident::new(&opts.type_name, Span::call_site());
    let module = Ident::new(
        &format!("__regexity_{}", opts.type_name.to_lowercase()),
        Span::call_site(),
    );
    let vis = &opts.visibility;
    let attrs = &opts.attributes;
    let rt = &opts.runtime_path;
    let literals = plan
        .branches
        .iter()
        .map(|branch| {
            let literal = match &branch.branch {
                CompactLiteralBranch::Exact(literal)
                | CompactLiteralBranch::Boundary { literal, .. }
                | CompactLiteralBranch::ClassTail { literal, .. } => literal,
            };
            Literal::string(literal)
        })
        .collect::<Vec<_>>();
    let leading_boundary = boundary_test(
        plan.leading_boundary,
        &quote! { bytes },
        &quote! { start },
        rt,
    );
    let skip_word_runs = matches!(
        plan.leading_boundary,
        BoundaryKind::Boundary
            | BoundaryKind::EcmaBoundary
            | BoundaryKind::PythonBoundary
            | BoundaryKind::DotNetBoundary
            | BoundaryKind::JavaBoundary
            | BoundaryKind::WordStart
            | BoundaryKind::AsciiWordStart
    );
    let utf8 = !opts.bytes;
    let (word_runs_init, advance_on_miss) = if skip_word_runs {
        (
            quote! { let mut word_runs = #rt::WordRunSkip::new(true, #utf8, true); },
            quote! { from = word_runs.next(bytes, start); },
        )
    } else {
        (TokenStream::new(), quote! { from = start + 1; })
    };
    let mut emitter = Emitter::new(
        opts.runtime_path.clone(),
        Dir::Forward,
        opts.capture_count as usize + 1,
    );
    emitter.line_terminator = opts.line_terminator;
    emitter.bytes = opts.bytes;
    let capture_layout = CaptureLayout::new(opts.capture_count as usize + 1);
    let set_new = if plan.case_insensitive {
        quote! { #rt::LiteralSet::new(&[#(#literals),*], true) }
    } else {
        quote! { #rt::LiteralSet::new_filtered(&[#(#literals),*]) }
    };
    let validators = plan.branches.iter().enumerate().map(|(index, branch)| {
        let index = Literal::usize_unsuffixed(index);
        let end = match &branch.branch {
            CompactLiteralBranch::Exact(_) => {
                quote! { ::core::option::Option::Some(literal_end) }
            }
            CompactLiteralBranch::Boundary { boundary, .. } => {
                let boundary =
                    boundary_test(*boundary, &quote! { bytes }, &quote! { literal_end }, rt);
                quote! { (#boundary).then_some(literal_end) }
            }
            CompactLiteralBranch::ClassTail { class, min, .. } => {
                let class = emitter.unit_test(class, &quote! { ch });
                let min = Literal::u32_unsuffixed(*min);
                quote! {
                    {
                        let mut end = literal_end;
                        let mut consumed = 0u32;
                        while end < bytes.len() {
                            let ch = bytes[end] as char;
                            if !(#class) {
                                break;
                            }
                            end += 1;
                            consumed += 1;
                        }
                        (consumed >= #min).then_some(end)
                    }
                }
            }
        };
        let captures = branch.captures.iter().map(|capture| {
            let index = capture_layout
                .user_slot(capture.index)
                .expect("captured literal plans use allocated capture slots");
            let start_offset = Literal::usize_unsuffixed(capture.start);
            let end_offset = Literal::usize_unsuffixed(capture.end);
            quote! {
                caps[#index] =
                    ::core::option::Option::Some((start + #start_offset, start + #end_offset));
            }
        });
        let whole_captures = branch.whole_captures.iter().map(|index| {
            let index = capture_layout
                .user_slot(*index)
                .expect("captured literal plans use allocated capture slots");
            quote! {
                caps[#index] = ::core::option::Option::Some((start, end));
            }
        });
        quote! {
            #index => {
                let end = (#end)?;
                #(#captures)*
                #(#whole_captures)*
                ::core::option::Option::Some((end, caps))
            }
        }
    });
    let (prefilter_decl, prefilter_prep, prefilter_guard) = plan.prefix_guard.as_ref().map_or_else(
        || {
            (
                TokenStream::new(),
                TokenStream::new(),
                quote! { let initial_from = 0usize; },
            )
        },
        |prefixes| {
            let prefixes = prefixes.iter().map(|prefix| Literal::string(prefix));
            (
                quote! {
                    static CAPTURED_COMPACT_LITERAL_PREFIXES:
                        #rt::OnceLock<#rt::LiteralSet> = #rt::OnceLock::new();
                },
                quote! {
                    let prefix_guard = CAPTURED_COMPACT_LITERAL_PREFIXES.get_or_init(|| {
                        #rt::LiteralSet::new_filtered(&[#(#prefixes),*])
                    });
                },
                quote! {
                    let initial_from = match prefix_guard.find(bytes, 0) {
                        ::core::option::Option::Some((start, _)) => start,
                        ::core::option::Option::None => return 0,
                    };
                },
            )
        },
    );
    let regex_impl = emit_regex_impl(
        &type_ident,
        rt,
        &module,
        RegexImplShape::ForwardMemo,
        opts.bytes,
        false,
    );
    let push_type = emit_push_type(&type_ident, vis, rt, opts.bytes, opts.push);
    let pattern = &opts.pattern;
    let capture_names = capture_names_array(opts.capture_count, &opts.capture_names);
    let ncaps = Literal::usize_unsuffixed(opts.capture_count as usize + 1);
    let static_ngroups = if let Some(n) = opts.pattern_facts.parsed.static_capture_count {
        let n = Literal::usize_unsuffixed(n as usize + 1);
        quote! { ::core::option::Option::Some(#n) }
    } else {
        quote! { ::core::option::Option::None }
    };
    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(&opts.pattern));
    quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = #ncaps;
            pub const NGROUPS: usize = #ncaps;
            pub const MIN_LEN: usize = 1;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> = #static_ngroups;
            pub const PATTERN: &str = #pattern;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] = #capture_names;

            static CAPTURED_COMPACT_LITERAL_SET: #rt::OnceLock<#rt::LiteralSet> =
                #rt::OnceLock::new();
            #prefilter_decl

            #[inline]
            fn set() -> &'static #rt::LiteralSet {
                CAPTURED_COMPACT_LITERAL_SET
                    .get_or_init(|| #set_new)
            }

            #[inline]
            fn validate(
                bytes: &[u8],
                start: usize,
                literal_end: usize,
                pattern: usize,
            ) -> ::core::option::Option<(usize, Caps)> {
                let mut caps: Caps = [::core::option::Option::None; NCAPS];
                match pattern {
                    #(#validators,)*
                    _ => ::core::unreachable!(),
                }
            }

            pub fn run_from(
                bytes: &[u8],
                mut from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                #word_runs_init
                while let ::core::option::Option::Some((start, literal_end, pattern)) =
                    set().find_pattern(bytes, from)
                {
                    if #leading_boundary {
                        if let ::core::option::Option::Some((end, caps)) =
                            validate(bytes, start, literal_end, pattern)
                        {
                            return ::core::option::Option::Some((start, end, caps));
                        }
                    }
                    #advance_on_miss
                }
                ::core::option::Option::None
            }

            pub fn run_span_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize)> {
                run_from(bytes, from).map(|(start, end, _)| (start, end))
            }

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #prefilter_prep
                #prefilter_guard
                #word_runs_init
                let mut count = 0usize;
                let mut from = initial_from;
                while let ::core::option::Option::Some((start, literal_end, pattern)) =
                    set().find_pattern(bytes, from)
                {
                    if #leading_boundary {
                        if let ::core::option::Option::Some((end, _)) =
                            validate(bytes, start, literal_end, pattern)
                        {
                            count += 1;
                            from = end;
                            continue;
                        }
                    }
                    #advance_on_miss
                }
                count
            }
        }

        #regex_impl
        #push_type
    }
}

pub(super) fn emit_numeric_token_alternation(
    plan: &NumericTokenAlternation,
    opts: &EmitContext,
) -> TokenStream {
    let type_ident = Ident::new(&opts.type_name, Span::call_site());
    let module = Ident::new(
        &format!("__regexity_{}", opts.type_name.to_lowercase()),
        Span::call_site(),
    );
    let vis = &opts.visibility;
    let attrs = &opts.attributes;
    let rt = &opts.runtime_path;
    let mut emitter = Emitter::new(opts.runtime_path.clone(), Dir::Forward, 1);
    emitter.line_terminator = opts.line_terminator;
    let digit = emitter.unit_test(&plan.digit, &quote! { ch });
    let point = emitter.unit_test(&plan.point, &quote! { ch });
    let digit_class = crate::reduce::unit_to_class(&plan.digit);
    let (digit_ranges, _) =
        class_run_ranges(&digit_class).expect("numeric token admission requires ASCII digits");
    let digit_ranges = digit_ranges
        .iter()
        .map(|(start, end)| {
            let start = Literal::u8_unsuffixed(*start);
            let end = Literal::u8_unsuffixed(*end);
            quote! { (#start, #end) }
        })
        .collect::<Vec<_>>();
    let disjoint_prefix_markers = plan.branches.iter().all(|branch| match branch {
        NumericTokenBranch::Prefixed { marker, .. } => {
            let marker = crate::reduce::unit_to_class(marker);
            (0u8..128)
                .all(|byte| !digit_class.contains(byte as char) || !marker.contains(byte as char))
        }
        _ => true,
    });
    let ranges = plan.candidate_ranges.iter().map(|(start, end)| {
        let start = Literal::u8_unsuffixed(*start);
        let end = Literal::u8_unsuffixed(*end);
        quote! { (#start, #end) }
    });
    let prefix_markers = plan
        .branches
        .iter()
        .filter_map(|branch| {
            let NumericTokenBranch::Prefixed { marker, .. } = branch else {
                return None;
            };
            Some(emitter.unit_test(marker, &quote! { marker }))
        })
        .collect::<Vec<_>>();
    let skip_digits = if disjoint_prefix_markers {
        quote! {
            let mut next = NUMERIC_DIGIT_SCANNER
                .get_or_init(|| #rt::RangeScanner::new(&[#(#digit_ranges),*], false))
                .find_complement(bytes, start + 1)
                .unwrap_or(bytes.len());
            // With disjoint markers, an embedded prefixed token can only start
            // at the final zero immediately before the digit run ends.
            if next > start + 1 && next < bytes.len() && bytes[next - 1] == b'0' {
                let marker = bytes[next] as char;
                if #(#prefix_markers)||* {
                    next -= 1;
                }
            }
            from = next;
        }
    } else {
        quote! {
            let mut next = start + 1;
            while next < bytes.len() {
                let ch = bytes[next] as char;
                if !(#digit) {
                    break;
                }
                if bytes[next] == b'0' && next + 1 < bytes.len() {
                    let marker = bytes[next + 1] as char;
                    if #(#prefix_markers)||* {
                        break;
                    }
                }
                next += 1;
            }
            from = next;
        }
    };
    let digit_scan_ranges = &digit_ranges;
    let branches = plan.branches.iter().map(|branch| match branch {
        NumericTokenBranch::Prefixed { marker, body } => {
            let marker = emitter.unit_test(marker, &quote! { marker });
            let body = emitter.unit_test(body, &quote! { ch });
            quote! {
                if matched_end.is_none() && bytes[start] == b'0' && start + 1 < bytes.len() {
                    let marker = bytes[start + 1] as char;
                    if #marker {
                        let mut end = start + 2;
                        let body_start = end;
                        while end < bytes.len() {
                            let ch = bytes[end] as char;
                            if !(#body) {
                                break;
                            }
                            end += 1;
                        }
                        if end > body_start {
                            matched_end = ::core::option::Option::Some(end);
                        }
                    }
                }
            }
        }
        NumericTokenBranch::Repeated { separator } => {
            let separator = emitter.unit_test(separator, &quote! { ch });
            quote! {
                if matched_end.is_none() {
                    if let ::core::option::Option::Some(mut end) =
                        *decimal_end.get_or_insert_with(|| parse_decimal(bytes, start))
                    {
                        let mut last_good = ::core::option::Option::None;
                        loop {
                            if end == bytes.len() {
                                break;
                            }
                            let ch = bytes[end] as char;
                            if !(#separator) {
                                break;
                            }
                            let ::core::option::Option::Some(next) =
                                parse_decimal(bytes, end + 1)
                            else {
                                break;
                            };
                            end = next;
                            last_good = ::core::option::Option::Some(end);
                        }
                        matched_end = last_good;
                    }
                }
            }
        }
        NumericTokenBranch::Exponent { marker, sign } => {
            let marker = emitter.unit_test(marker, &quote! { ch });
            let sign = emitter.unit_test(sign, &quote! { ch });
            quote! {
                if matched_end.is_none() {
                    let mantissa_end = if {
                        let ch = bytes[start] as char;
                        #point
                    } {
                        parse_digits(bytes, start + 1)
                    } else {
                        *decimal_end.get_or_insert_with(|| parse_decimal(bytes, start))
                    };
                    if let ::core::option::Option::Some(mut end) = mantissa_end {
                        if end < bytes.len() {
                            let ch = bytes[end] as char;
                            if #marker {
                                end += 1;
                                if end < bytes.len() {
                                    let ch = bytes[end] as char;
                                    if #sign {
                                        end += 1;
                                    }
                                }
                                matched_end = parse_digits(bytes, end);
                            }
                        }
                    }
                }
            }
        }
    });
    let regex_impl = emit_regex_impl(
        &type_ident,
        rt,
        &module,
        RegexImplShape::ForwardMemo,
        opts.bytes,
        false,
    );
    let push_type = emit_push_type(&type_ident, vis, rt, opts.bytes, opts.push);
    let pattern = &opts.pattern;
    let capture_names = capture_names_array(opts.capture_count, &opts.capture_names);
    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(&opts.pattern));
    quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = 1;
            pub const NGROUPS: usize = 1;
            pub const MIN_LEN: usize = 2;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> =
                ::core::option::Option::Some(1);
            pub const PATTERN: &str = #pattern;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] = #capture_names;

            static NUMERIC_TOKEN_SCANNER: #rt::OnceLock<#rt::RangeScanner> =
                #rt::OnceLock::new();
            static NUMERIC_DIGIT_SCANNER: #rt::OnceLock<#rt::RangeScanner> =
                #rt::OnceLock::new();

            #[inline]
            fn parse_digits(bytes: &[u8], at: usize) -> ::core::option::Option<usize> {
                let ch = *bytes.get(at)? as char;
                if !(#digit) {
                    return ::core::option::Option::None;
                }
                ::core::option::Option::Some(
                    NUMERIC_DIGIT_SCANNER
                        .get_or_init(|| #rt::RangeScanner::new(&[#(#digit_scan_ranges),*], false))
                        .find_complement(bytes, at + 1)
                        .unwrap_or(bytes.len())
                )
            }

            #[inline]
            fn parse_decimal(bytes: &[u8], at: usize) -> ::core::option::Option<usize> {
                let mut end = parse_digits(bytes, at)?;
                if end < bytes.len() {
                    let ch = bytes[end] as char;
                    if #point {
                        if let ::core::option::Option::Some(fraction_end) =
                            parse_digits(bytes, end + 1)
                        {
                            end = fraction_end;
                        }
                    }
                }
                ::core::option::Option::Some(end)
            }

            #[inline]
            fn match_at(bytes: &[u8], start: usize) -> ::core::option::Option<usize> {
                let mut matched_end = ::core::option::Option::None;
                let mut decimal_end = ::core::option::Option::None;
                #(#branches)*
                matched_end
            }

            pub fn run_from(
                bytes: &[u8],
                mut from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                let scanner = NUMERIC_TOKEN_SCANNER.get_or_init(|| {
                    #rt::RangeScanner::new(&[#(#ranges),*], false)
                });
                while let ::core::option::Option::Some(start) = scanner.find(bytes, from) {
                    if let ::core::option::Option::Some(end) = match_at(bytes, start) {
                        return ::core::option::Option::Some((
                            start,
                            end,
                            [::core::option::Option::None; NCAPS],
                        ));
                    }
                    let ch = bytes[start] as char;
                    if #digit {
                        #skip_digits
                    } else {
                        from = start + 1;
                    }
                }
                ::core::option::Option::None
            }

            pub fn run_span_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize)> {
                run_from(bytes, from).map(|(start, end, _)| (start, end))
            }

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                let mut count = 0usize;
                let mut from = 0usize;
                while let ::core::option::Option::Some((_, end, _)) = run_from(bytes, from) {
                    count += 1;
                    from = end;
                }
                count
            }
        }

        #regex_impl
        #push_type
    }
}

/// Rank a needle byte for SIMD probe selection. ASCII bytes use the calibrated
/// `byte_rank` table; non-ASCII UTF-8 bytes are ordered by encoding structure
/// so high-frequency script lead bytes (`0xD0..=0xD1` Cyrillic, `0xE4..=0xE9`
/// CJK, `0xCE..=0xCF` Greek, `0xD8..=0xD9` Arabic) lose to continuation bytes
/// (`0x80..=0xBF`, 64-way spread) and rare multibyte lead bytes (`0xC2`, etc.).
fn exact_probe_rank(byte: u8) -> u16 {
    if byte < 0x80 {
        return byte_rank(byte);
    }
    let base = byte_rank(byte);
    match byte {
        0xCE..=0xCF | 0xD0..=0xD1 | 0xD8..=0xD9 | 0xE4..=0xE9 => base.saturating_add(200),
        0x80..=0xBF => base,
        _ => base.saturating_sub(100),
    }
}

/// Three `(offset, byte)` probes for a needle of at least two bytes: the two
/// rarest bytes filter, and the byte farthest from both confirms, because
/// neighbouring bytes of a repeated word pass together.
pub(super) fn exact_literal_probes(needle: &[u8]) -> Vec<(usize, u8)> {
    let first = (0..needle.len())
        .min_by_key(|&index| (exact_probe_rank(needle[index]), index))
        .expect("nonempty literal");
    let mut chosen = vec![first];
    if let Some(second) = (0..needle.len())
        .filter(|&index| index != first)
        .min_by_key(|&index| {
            (
                needle[index] == needle[first],
                exact_probe_rank(needle[index]),
                index,
            )
        })
    {
        chosen.push(second);
    }
    if let Some(third) = (0..needle.len())
        .filter(|index| !chosen.contains(index))
        .max_by_key(|&index| {
            let distance = chosen.iter().map(|&probe| probe.abs_diff(index)).min();
            (distance, Reverse(exact_probe_rank(needle[index])))
        })
    {
        chosen.push(third);
    }
    chosen
        .into_iter()
        .map(|index| (index, needle[index]))
        .collect()
}

/// The body of `count` for a non-empty exact literal whose `Substring`
/// finder is the value of `finder`.
pub(super) fn exact_literal_count_body(
    needle_bytes: &[u8],
    rt: &TokenStream,
    finder: &TokenStream,
) -> TokenStream {
    let len = Literal::usize_unsuffixed(needle_bytes.len());
    let initial_probe_count = || {
        let (offset, probe) = needle_bytes
            .iter()
            .copied()
            .enumerate()
            .min_by_key(|(_, byte)| byte_rank(*byte))
            .expect("nonempty literal");
        let probe = Literal::u8_suffixed(probe);
        let offset = Literal::usize_unsuffixed(offset);
        quote! {
            match #rt::find_byte_set(bytes, 0, &[#probe]) {
                ::core::option::Option::None => 0,
                ::core::option::Option::Some(found) => {
                    let remaining = &bytes[found.saturating_sub(#offset)..];
                    #finder.count(remaining, #len)
                }
            }
        }
    };
    if let [byte] = needle_bytes {
        let byte = Literal::u8_suffixed(*byte);
        quote! { #rt::count_byte(bytes, #byte) }
    } else if needle_bytes.len() <= 3 {
        initial_probe_count()
    } else if needle_bytes.len() >= 3
        && matches!(
            (needle_bytes[0], needle_bytes[needle_bytes.len() - 1]),
            (b'[', b']')
                | (b'{', b'}')
                | (b'(', b')')
                | (b'<', b'>')
                | (b'\'', b'\'')
                | (b'"', b'"')
                | (b'`', b'`')
        )
    {
        let (probe_offset, probe) = needle_bytes
            .iter()
            .copied()
            .enumerate()
            .min_by_key(|(_, byte)| byte_rank(*byte))
            .expect("nonempty literal");
        let probe = Literal::u8_unsuffixed(probe);
        let probe_offset = Literal::usize_unsuffixed(probe_offset);
        quote! { #finder.count_with_byte_probe(bytes, #len, #probe, #probe_offset) }
    } else if needle_bytes.len() >= 16 {
        let probes = exact_literal_probes(needle_bytes)
            .into_iter()
            .map(|(offset, byte)| {
                let offset = Literal::usize_unsuffixed(offset);
                let byte = Literal::u8_unsuffixed(byte);
                quote! { (#offset, #byte) }
            });
        quote! {
            static PROBES: #rt::ProbeScanner = #rt::ProbeScanner::new(&[#(#probes),*]);
            #finder.count_with_probe_scanner(bytes, #len, &PROBES)
        }
    } else {
        initial_probe_count()
    }
}

/// Emit a case-sensitive literal matcher whose substring hit is the complete
/// match, so the generated engine does not verify the same bytes a second time.
pub(super) fn emit_exact_literal(literal: &str, opts: &EmitContext) -> TokenStream {
    let type_ident = Ident::new(&opts.type_name, Span::call_site());
    let module = Ident::new(
        &format!("__regexity_{}", opts.type_name.to_lowercase()),
        Span::call_site(),
    );
    let vis = &opts.visibility;
    let attrs = &opts.attributes;
    let rt = &opts.runtime_path;
    let needle_bytes = literal_needle(opts.bytes, literal);
    let needle = Literal::byte_string(&needle_bytes);
    let len = Literal::usize_unsuffixed(needle_bytes.len());
    let regex_impl = emit_regex_impl(
        &type_ident,
        rt,
        &module,
        RegexImplShape::ForwardSpanMemo,
        opts.bytes,
        false,
    );
    let push_type = emit_push_type(&type_ident, vis, rt, opts.bytes, opts.push);
    let pattern_lit = &opts.pattern;
    let capture_names = capture_names_array(opts.capture_count, &opts.capture_names);
    let count_body = exact_literal_count_body(&needle_bytes, rt, &quote!(finder()));
    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(&opts.pattern));

    quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = 1;
            pub const NGROUPS: usize = 1;
            pub const MIN_LEN: usize = #len;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> =
                ::core::option::Option::Some(1);
            pub const PATTERN: &str = #pattern_lit;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] = #capture_names;

            static FINDER: #rt::OnceLock<#rt::Substring> = #rt::OnceLock::new();

            #[inline]
            fn finder() -> &'static #rt::Substring {
                FINDER.get_or_init(|| #rt::Substring::new(#needle))
            }

            #[inline]
            pub fn run_span_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize)> {
                if bytes
                    .get(from..from.saturating_add(#len))
                    .is_some_and(|candidate| candidate == #needle)
                {
                    return ::core::option::Option::Some((from, from + #len));
                }
                finder().find(bytes, from).map(|start| (start, start + #len))
            }

            #[inline]
            pub fn run_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                run_span_from(bytes, from)
                    .map(|(start, end)| (start, end, [::core::option::Option::None; NCAPS]))
            }

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #count_body
            }
        }

        #regex_impl
        #push_type
    }
}

pub(super) fn emit_ci_exact_literal(literal: &str, opts: &EmitContext) -> TokenStream {
    let type_ident = Ident::new(&opts.type_name, Span::call_site());
    let module = Ident::new(
        &format!("__regexity_{}", opts.type_name.to_lowercase()),
        Span::call_site(),
    );
    let vis = &opts.visibility;
    let attrs = &opts.attributes;
    let rt = &opts.runtime_path;
    let needle = Literal::string(literal);
    let needle_bytes = Literal::byte_string(literal.as_bytes());
    let len = Literal::usize_unsuffixed(literal.len());
    let regex_impl = emit_regex_impl(
        &type_ident,
        rt,
        &module,
        RegexImplShape::ForwardSpanMemo,
        opts.bytes,
        false,
    );
    let push_type = emit_push_type(&type_ident, vis, rt, opts.bytes, opts.push);
    let pattern_lit = &opts.pattern;
    let capture_names = capture_names_array(opts.capture_count, &opts.capture_names);
    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(&opts.pattern));

    quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = 1;
            pub const NGROUPS: usize = 1;
            pub const MIN_LEN: usize = #len;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> =
                ::core::option::Option::Some(1);
            pub const PATTERN: &str = #pattern_lit;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] = #capture_names;

            static FINDER: #rt::OnceLock<#rt::CiSubstring> = #rt::OnceLock::new();

            #[inline]
            fn finder() -> &'static #rt::CiSubstring {
                FINDER.get_or_init(|| #rt::CiSubstring::new(#needle))
            }

            #[inline]
            pub fn run_span_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize)> {
                if bytes
                    .get(from..from.saturating_add(#len))
                    .is_some_and(|candidate| candidate.eq_ignore_ascii_case(#needle_bytes))
                {
                    return ::core::option::Option::Some((from, from + #len));
                }
                finder().find(bytes, from).map(|start| (start, start + #len))
            }

            #[inline]
            pub fn run_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                run_span_from(bytes, from)
                    .map(|(start, end)| (start, end, [::core::option::Option::None; NCAPS]))
            }

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                let finder = finder();
                let mut count = 0;
                let mut from = 0;
                while let ::core::option::Option::Some(start) = finder.find(bytes, from) {
                    count += 1;
                    from = start + #len;
                }
                count
            }
        }

        #regex_impl
        #push_type
    }
}

pub(super) fn unicode_pair_run(root: &Node) -> Option<(u32, u8)> {
    let Node::Concatenate(nodes) = root else {
        return None;
    };
    let [
        Node::Loop {
            child, min, max, ..
        },
        Node::One(suffix),
    ] = nodes.as_slice()
    else {
        return None;
    };
    if min != max || *min == 0 || !suffix.is_ascii() {
        return None;
    }
    let Node::Concatenate(pair) = child.as_ref() else {
        return None;
    };
    let [Node::Set(letter), Node::Set(number)] = pair.as_slice() else {
        return None;
    };
    let category_mask = |class: &CharClass| {
        if class.negated || !class.ops.is_empty() {
            return None;
        }
        let [
            crate::char_class::ClassItem::Builtin(crate::char_class::Builtin::UnicodeCategory(
                name,
            )),
        ] = class.items.as_slice()
        else {
            return None;
        };
        crate::unicode::categories::category_mask(name)
    };
    (category_mask(letter) == Some(0x1F) && category_mask(number) == Some(0x700))
        .then_some((*min, *suffix as u8))
}

pub(super) fn unicode_word_runs(root: &Node) -> Option<(u32, u32)> {
    let Node::Concatenate(nodes) = root else {
        return None;
    };
    let [
        Node::Boundary(crate::ast::BoundaryKind::Boundary),
        Node::Loop {
            child,
            min: separators,
            max,
            ..
        },
        Node::SingleLoop {
            unit: final_word,
            min: final_min,
            max: final_max,
            ..
        },
        Node::Boundary(crate::ast::BoundaryKind::Boundary),
    ] = nodes.as_slice()
    else {
        return None;
    };
    if separators != max || *separators == 0 || final_min != final_max || *final_min == 0 {
        return None;
    }
    let Node::Concatenate(group) = child.as_ref() else {
        return None;
    };
    let [
        Node::SingleLoop {
            unit: word,
            min: width,
            max: word_max,
            ..
        },
        Node::Set(non_word),
    ] = group.as_slice()
    else {
        return None;
    };
    let builtin = |class: &CharClass, expected: crate::char_class::Builtin| {
        !class.negated
            && class.ops.is_empty()
            && class.items.as_slice() == [crate::char_class::ClassItem::Builtin(expected)]
    };
    let crate::ast::SingleUnit::Set(word) = word else {
        return None;
    };
    let crate::ast::SingleUnit::Set(final_word) = final_word else {
        return None;
    };
    if width != word_max
        || width != final_min
        || !builtin(word, crate::char_class::Builtin::Word)
        || !builtin(final_word, crate::char_class::Builtin::Word)
        || !builtin(non_word, crate::char_class::Builtin::NotWord)
    {
        return None;
    }
    Some((*width, *separators))
}

pub(super) fn emit_unicode_word_runs(
    width: u32,
    separators: u32,
    opts: &EmitContext,
) -> TokenStream {
    let type_ident = Ident::new(&opts.type_name, Span::call_site());
    let module = Ident::new(
        &format!("__regexity_{}", opts.type_name.to_lowercase()),
        Span::call_site(),
    );
    let vis = &opts.visibility;
    let attrs = &opts.attributes;
    let rt = &opts.runtime_path;
    let width = Literal::usize_unsuffixed(width as usize);
    let separators = Literal::usize_unsuffixed(separators as usize);
    let regex_impl = emit_regex_impl(
        &type_ident,
        rt,
        &module,
        RegexImplShape::Forward,
        false,
        false,
    );
    let push_type = emit_push_type(&type_ident, vis, rt, false, opts.push);
    let pattern_lit = &opts.pattern;
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(&opts.pattern));
    let gen_attr = generated_code_attr();
    quote! {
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
                #rt::find_word_runs(bytes, from, #width, #separators)
                    .map(|(start, end)| {
                        (start, end, [::core::option::Option::None; NCAPS])
                    })
            }
        }

        #regex_impl
        #push_type
    }
}

pub(super) fn emit_unicode_pair_run(pairs: u32, suffix: u8, opts: &EmitContext) -> TokenStream {
    let type_ident = Ident::new(&opts.type_name, Span::call_site());
    let module = Ident::new(
        &format!("__regexity_{}", opts.type_name.to_lowercase()),
        Span::call_site(),
    );
    let vis = &opts.visibility;
    let attrs = &opts.attributes;
    let rt = &opts.runtime_path;
    let pairs = Literal::usize_unsuffixed(pairs as usize);
    let suffix = Literal::u8_suffixed(suffix);
    let regex_impl = emit_regex_impl(
        &type_ident,
        rt,
        &module,
        RegexImplShape::Forward,
        false,
        false,
    );
    let push_type = emit_push_type(&type_ident, vis, rt, false, opts.push);
    let pattern_lit = &opts.pattern;
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(&opts.pattern));
    let gen_attr = generated_code_attr();
    quote! {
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
                #rt::find_letter_number_pairs(bytes, from, #pairs, #suffix)
                    .map(|(start, end)| {
                        (start, end, [::core::option::Option::None; NCAPS])
                    })
            }
        }

        #regex_impl
        #push_type
    }
}

pub(super) fn emit_shift_and(
    plan: &shift_and::ShiftAndPlan,
    opts: &EmitContext,
    line_anchored: bool,
) -> TokenStream {
    let type_ident = Ident::new(&opts.type_name, Span::call_site());
    let module = Ident::new(
        &format!("__regexity_{}", opts.type_name.to_lowercase()),
        Span::call_site(),
    );
    let vis = &opts.visibility;
    let attrs = &opts.attributes;
    let rt = &opts.runtime_path;
    let entries = plan.table.iter().map(|mask| Literal::u64_suffixed(*mask));
    let first_bytes = plan
        .table
        .iter()
        .enumerate()
        .filter(|&(_, mask)| mask & plan.init != 0)
        .map(|(byte, _)| u8::try_from(byte).expect("byte table index"))
        .collect::<Vec<_>>();
    let init = Literal::u64_suffixed(plan.init);
    let end_bit = plan.patterns[0].end_bit;
    let end = Literal::u64_suffixed(1u64 << end_bit);
    let byte_width = usize::try_from(end_bit).expect("packed width fits usize") + 1;
    let width = Literal::usize_unsuffixed(byte_width);
    let terminator = Literal::u8_unsuffixed(opts.line_terminator);
    let full_mask = if end_bit == 63 {
        u64::MAX
    } else {
        (1u64 << (end_bit + 1)) - 1
    };
    let fixed_run_ranges = (!line_anchored
        && plan.patterns.len() == 1
        && plan.init == 1
        && plan.wide.is_empty()
        && plan
            .table
            .iter()
            .all(|mask| *mask == 0 || *mask == full_mask))
    .then(|| {
        let mut ranges = Vec::new();
        let mut members = plan
            .table
            .iter()
            .enumerate()
            .filter_map(|(byte, mask)| (*mask == full_mask).then_some(byte as u8));
        let mut lo = members.next()?;
        let mut hi = lo;
        for byte in members {
            if byte == hi + 1 {
                hi = byte;
            } else {
                ranges.push((lo, hi));
                lo = byte;
                hi = byte;
            }
        }
        ranges.push((lo, hi));
        Some(ranges)
    })
    .flatten();
    let find = if let Some(ranges) = &fixed_run_ranges {
        let ranges = ranges.iter().map(|(lo, hi)| {
            let lo = Literal::u8_unsuffixed(*lo);
            let hi = Literal::u8_unsuffixed(*hi);
            quote! { (#lo, #hi) }
        });
        let run_find = if byte_width == 1 {
            quote! {
                run.find(bytes, from)
                    .map(|start| (start, start + #width))
            }
        } else {
            quote! {
                run.find_run(bytes, from, #width)
                    .map(|start| (start, start + #width))
            }
        };
        quote! {
            {
                static RUN: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                let run = RUN.get_or_init(|| #rt::RangeScanner::new(&[#(#ranges),*], false));
                #run_find
            }
        }
    } else if line_anchored {
        quote! {
            #rt::shift_and_find_line(
                bytes, from, &B, #init, #end, #width, #terminator
            )
        }
    } else {
        let first_bytes = first_bytes.iter().copied().map(Literal::u8_unsuffixed);
        quote! {
            #rt::shift_and_find_prefiltered(
                bytes, from, &B, #init, #end, #width, &[#(#first_bytes),*]
            )
        }
    };
    let suffix_field = (!line_anchored
        && plan.patterns.len() == 1
        && plan.init == 1
        && plan.wide.is_empty()
        && plan.table.iter().skip(128).all(|mask| *mask == 0))
    .then(|| {
        let masks = (0..=end_bit)
            .map(|bit| {
                plan.table
                    .iter()
                    .take(128)
                    .enumerate()
                    .filter(|(_, positions)| **positions & (1u64 << bit) != 0)
                    .fold(0u128, |mask, (byte, _)| mask | (1u128 << byte))
            })
            .collect::<Vec<_>>();
        let (&mask, remaining) = masks.split_first()?;
        if mask.count_ones() < 2 {
            return None;
        }
        let field_len = 1 + remaining.iter().take_while(|&&next| next == mask).count();
        let suffix = masks
            .get(field_len..)?
            .iter()
            .map(|mask| {
                mask.is_power_of_two()
                    .then(|| u8::try_from(mask.trailing_zeros()).expect("ASCII suffix byte"))
            })
            .collect::<Option<Vec<_>>>()?;
        suffix
            .iter()
            .any(|byte| mask & (1u128 << byte) == 0)
            .then_some((mask, field_len, suffix))
    })
    .flatten();
    let count_ranges = (!line_anchored
        && plan.patterns.len() == 1
        && plan.wide.is_empty()
        && end_bit >= 31
        && plan.table.iter().filter(|&&mask| mask != 0).count() <= 32)
        .then(|| {
            let mut ranges: Vec<(u8, u8)> = Vec::new();
            for (byte, mask) in plan.table.iter().enumerate() {
                if *mask == 0 {
                    continue;
                }
                let byte = u8::try_from(byte).expect("byte table index");
                if let Some((_, hi)) = ranges.last_mut()
                    && hi.checked_add(1) == Some(byte)
                {
                    *hi = byte;
                } else {
                    ranges.push((byte, byte));
                }
            }
            ranges
        });
    let range_count = |on_short_run: TokenStream| {
        count_ranges.as_ref().map(|ranges| {
            let ranges = ranges.iter().map(|&(lo, hi)| {
                let lo = Literal::u8_unsuffixed(lo);
                let hi = Literal::u8_unsuffixed(hi);
                quote! { (#lo, #hi) }
            });
            quote! {
                {
                    static RUN: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                    let run = RUN.get_or_init(|| #rt::RangeScanner::new(&[#(#ranges),*], false));
                    let mut count = 0;
                    let mut at = 0;
                    while let ::core::option::Option::Some(start) = run.find(bytes, at) {
                        let end = run.find_complement(bytes, start).unwrap_or(bytes.len());
                        if end - start >= #width {
                            count += #rt::shift_and_count(&bytes[start..end], &B, #init, #end);
                        }
                        #on_short_run
                        at = end + 1;
                    }
                    count
                }
            }
        })
    };
    let rare_position_probe = (!line_anchored
        && plan.patterns.len() == 1
        && plan.init == 1
        && plan.wide.is_empty()
        && byte_width >= 2
        && fixed_run_ranges.is_none()
        && suffix_field.is_none())
    .then(|| {
        let mut positions: Vec<(usize, Vec<u8>)> = (0..byte_width)
            .map(|bit| {
                let members: Vec<u8> = plan
                    .table
                    .iter()
                    .enumerate()
                    .filter_map(|(byte, &mask)| ((mask & (1u64 << bit)) != 0).then_some(byte as u8))
                    .collect();
                (bit, members)
            })
            .collect();
        let has_wide_position = positions.iter().any(|(_, members)| members.len() >= 4);
        if !has_wide_position {
            return None;
        }
        positions.sort_by_key(|(bit, members)| {
            let weight: u32 = members
                .iter()
                .map(|&byte| u32::from(super::byte_rank(byte)))
                .sum();
            (members.len(), weight, *bit)
        });
        let (probe_bit, probe_bytes) = positions.first()?.clone();
        if !(1..=3).contains(&probe_bytes.len()) {
            return None;
        }
        let verify_first = positions
            .get(1)
            .map(|(bit, _)| *bit)
            .filter(|&bit| bit != probe_bit);
        Some((probe_bit, probe_bytes, verify_first))
    })
    .flatten();
    let count = if line_anchored {
        quote! {
            #rt::shift_and_count_lines(bytes, &B, #init, #end, #width, #terminator)
        }
    } else if let Some(ranges) = fixed_run_ranges
        .filter(|ranges| (2..=32).contains(&byte_width) && ranges.iter().all(|&(_, hi)| hi < 128))
    {
        let short_count = range_count(TokenStream::new())
            .unwrap_or_else(|| quote! { #rt::shift_and_count(bytes, &B, #init, #end) });
        // Sparse short runs are cheaper to skip than to search for a full run.
        let long_count = range_count(quote! {
            else {
                remaining -= 1;
                if remaining == 0 && end < bytes.len() {
                    return count + count_runs(&bytes[end + 1..]);
                }
            }
        })
        .map_or_else(
            || quote! { count_runs(bytes) },
            |sample| {
                quote! {
                    let mut remaining = 4usize;
                    #sample
                }
            },
        );
        let ranges = ranges.into_iter().map(|(lo, hi)| {
            let lo = Literal::u8_unsuffixed(lo);
            let hi = Literal::u8_unsuffixed(hi);
            quote! { (#lo, #hi) }
        });
        quote! {
            if bytes.len() <= 256 {
                return #short_count;
            }
            #[inline(never)]
            fn count_runs(bytes: &[u8]) -> usize {
                static FIXED_RUN: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                let run = FIXED_RUN.get_or_init(|| #rt::RangeScanner::new(&[#(#ranges),*], false));
                let mut count = 0usize;
                let mut from = 0usize;
                while let ::core::option::Option::Some(start) = run.find_run(bytes, from, #width) {
                    let end = run.find_complement(bytes, start + #width).unwrap_or(bytes.len());
                    count += (end - start) / #width;
                    from = end + 1;
                }
                count
            }
            #long_count
        }
    } else if let Some((mask, field_len, suffix)) = suffix_field {
        let mask = Literal::u128_suffixed(mask);
        let field_len = Literal::usize_unsuffixed(field_len);
        let suffix = Literal::byte_string(&suffix);
        quote! {
            if bytes.len() < #width {
                return 0;
            }
            static SUFFIX: #rt::OnceLock<#rt::Substring> = #rt::OnceLock::new();
            #rt::count_fixed_single_fields_reverse(
                bytes,
                b"",
                #suffix,
                #mask,
                true,
                #field_len,
                #field_len,
                |ch| ch.is_ascii() && (#mask >> u32::from(ch)) & 1 != 0,
                &SUFFIX,
            )
        }
    } else if let Some((probe_bit, probe_bytes, verify_first)) = rare_position_probe {
        let probe_bit_lit = Literal::usize_unsuffixed(probe_bit);
        let probe_byte_lits = probe_bytes.iter().copied().map(Literal::u8_unsuffixed);
        let precheck = verify_first.map(|bit| {
            let bit_lit = Literal::usize_unsuffixed(bit);
            let mask_lit = Literal::u64_suffixed(1u64 << bit);
            quote! {
                if (B[bytes[start + #bit_lit] as usize] & #mask_lit) == 0 {
                    from = start + 1;
                    continue;
                }
            }
        });
        quote! {
            if bytes.len() < #width {
                return 0;
            }
            let mut count = 0usize;
            let mut from = 0usize;
            while from + #width <= bytes.len() {
                let ::core::option::Option::Some(hit) =
                    #rt::find_byte_set(bytes, from + #probe_bit_lit, &[#(#probe_byte_lits),*])
                else {
                    break;
                };
                let start = hit - #probe_bit_lit;
                if start + #width > bytes.len() {
                    break;
                }
                #precheck
                let mut ok = true;
                let mut i = 0usize;
                while i < #width {
                    if (B[bytes[start + i] as usize] & (1u64 << i)) == 0 {
                        ok = false;
                        break;
                    }
                    i += 1;
                }
                if ok {
                    count += 1;
                    from = start + #width;
                } else {
                    from = start + 1;
                }
            }
            count
        }
    } else if let Some(count) = range_count(TokenStream::new()) {
        count
    } else {
        quote! { #rt::shift_and_count(bytes, &B, #init, #end) }
    };
    let regex_impl = emit_regex_impl(
        &type_ident,
        rt,
        &module,
        RegexImplShape::ForwardMemo,
        false,
        false,
    );
    let push_type = emit_push_type(&type_ident, vis, rt, false, opts.push);
    let pattern_lit = &opts.pattern;
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(&opts.pattern));
    let gen_attr = generated_code_attr();
    quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = 1;
            pub const NGROUPS: usize = 1;
            pub const MIN_LEN: usize = #width;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> =
                ::core::option::Option::Some(1);
            pub const PATTERN: &str = #pattern_lit;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] =
                &[::core::option::Option::None];
            const B: [u64; 256] = [ #( #entries ),* ];

            #[inline]
            pub fn run_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                #find
                    .map(|(start, end)| {
                        (start, end, [::core::option::Option::None; NCAPS])
                    })
            }

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #count
            }
        }

        #regex_impl
        #push_type
    }
}

/// How many alternatives the backtracker would try at one position.
///
/// The tier's whole claim is that reading each byte once beats attempting the
/// pattern once per position, and the size of that win is the number of
/// attempts a position costs. An alternation is where that number comes from:
/// the branches are tried in order, so a 990-branch alternation is 990 attempts
/// where a two-branch one is two.
///
/// Branches are summed across nesting rather than maxed, because an alternation
/// inside an alternation multiplies the attempts rather than replacing them,
/// and a sum is the cheap under-estimate of a product that never over-claims.
pub(super) fn alternation_width(node: &Node) -> usize {
    match node {
        Node::Alternate(v) => v.len() + v.iter().map(alternation_width).sum::<usize>(),
        Node::Concatenate(v) => v.iter().map(alternation_width).sum(),
        Node::Loop { child, .. }
        | Node::Capture { child, .. }
        | Node::Atomic(child)
        | Node::Lookaround { child, .. } => alternation_width(child),
        _ => 0,
    }
}

/// A cheap, sound near-end rejection: when the pattern's required trailing
/// literal (or the anchor's own class-shaped analysis for a class tail; see
/// callers) is absent from the haystack's last few bytes, the pattern cannot
/// match at all, so `on_miss` runs before either a forward scan or a reverse
/// automaton walk reads the haystack byte by byte.
///
/// Used by both the forward end-anchored bodies below and, for P10, the
/// reverse backend's own `run_from` (see `crate::emit::reverse::emit_reverse`
/// and its doc's "no reverse literal probe" gap) -- the check is a property
/// of the haystack's tail alone, independent of where a search starts or
/// which automaton walks it.
pub(super) fn dfa_end_guard(root: &Node, opts: &EmitContext) -> TokenStream {
    dfa_end_guard_with(root, opts, quote! { return ::core::option::Option::None; })
}

pub(in crate::emit) fn dfa_end_guard_with(
    root: &Node,
    opts: &EmitContext,
    on_miss: TokenStream,
) -> TokenStream {
    let literal = end_literal_guard(root, opts, on_miss.clone());
    if !literal.is_empty() {
        return literal;
    }
    let emitter = Emitter::new(opts.runtime_path.clone(), Dir::Forward, 1);
    let class = end_class_guard(root, opts, &emitter, on_miss.clone());
    if !class.is_empty() {
        return class;
    }
    let terminal = end_terminal_class_guard(root, opts, on_miss.clone());
    if terminal.is_empty() {
        return terminal;
    }
    let min_len = Literal::u32_unsuffixed(crate::reduce::min_length(root));
    quote! {
        if bytes.len() < #min_len {
            #on_miss
        }
        #terminal
    }
}

pub(in crate::emit) fn end_literal_guard(
    root: &Node,
    opts: &EmitContext,
    on_miss: TokenStream,
) -> TokenStream {
    if !opts.heuristics {
        return TokenStream::new();
    }
    let Some(anchor) = end_anchor_kind(root) else {
        return TokenStream::new();
    };
    let Some(literal) = opts.required_facts.trailing_literal.as_ref() else {
        return TokenStream::new();
    };
    let needle = literal_needle(opts.bytes, literal);
    if needle.len() < 2 {
        return TokenStream::new();
    }
    let rt = &opts.runtime_path;
    if anchor == AnchorKind::End {
        let (offset, byte) = needle
            .iter()
            .copied()
            .enumerate()
            .min_by_key(|&(_, byte)| byte_rank(byte))
            .expect("a required trailing literal is non-empty");
        let len = Literal::usize_unsuffixed(needle.len());
        let offset = Literal::usize_unsuffixed(offset);
        let byte = Literal::u8_unsuffixed(byte);
        let literal = Literal::byte_string(&needle);
        // The rare byte rejects most haystacks with one load; the full
        // comparison settles the rest before any matcher starts.
        return quote! {
            {
                let literal_end = bytes.len();
                let ::core::option::Option::Some(literal_start) =
                    literal_end.checked_sub(#len)
                else {
                    #on_miss
                };
                if bytes[literal_start + #offset] != #byte
                    || bytes[literal_start..] != *#literal
                {
                    #on_miss
                }
            }
        };
    }
    let literal = Literal::byte_string(&needle);
    let anchor_test = match anchor {
        AnchorKind::EndZ => {
            let terminator = Literal::u8_unsuffixed(opts.line_terminator);
            quote! { #rt::is_end_z(bytes, suffix_end, #terminator) }
        }
        AnchorKind::EndZAny(set) => {
            let set = char_slice(set);
            quote! { #rt::is_end_z_any(bytes, suffix_end, #set) }
        }
        AnchorKind::End => unreachable!(),
        _ => unreachable!(),
    };
    quote! {
        {
            let suffix: &[u8] = #literal;
            let mut suffix_end = bytes.len().saturating_sub(4);
            let mut suffix_found = false;
            loop {
                if suffix_end >= suffix.len()
                    && &bytes[suffix_end - suffix.len()..suffix_end] == suffix
                    && #anchor_test
                {
                    suffix_found = true;
                    break;
                }
                if suffix_end == bytes.len() {
                    break;
                }
                suffix_end += 1;
            }
            if !suffix_found {
                #on_miss
            }
        }
    }
}

pub(super) fn end_byte_class_probe(
    root: &Node,
    opts: &EmitContext,
) -> Option<(AnchorKind, CharClass)> {
    if !opts.heuristics {
        return None;
    }
    if opts.reverse().is_some_and(ReversePlan::positional_pike) {
        return None;
    }
    if anchored_to_start(root) {
        return None;
    }
    if opts
        .required_facts
        .trailing_literal
        .as_ref()
        .is_some_and(|literal| literal_needle(opts.bytes, literal).len() >= 2)
    {
        return None;
    }
    let anchor = end_anchor_kind(root)?;
    let class = end_required_class(root)?;
    if !opts.bytes && class_can_match_non_ascii(&class) {
        return None;
    }
    if !class_ascii_membership_reliable(&class) {
        return None;
    }
    let density = class_mask_rank(class.ascii_mask(), false);
    if !class.negated && density >= opts.required_facts.forward.fact().estimated_density {
        return None;
    }
    Some((anchor, class))
}

pub(in crate::emit) fn end_class_guard(
    root: &Node,
    opts: &EmitContext,
    em: &Emitter,
    on_miss: TokenStream,
) -> TokenStream {
    let Some((anchor, class)) = end_byte_class_probe(root, opts) else {
        return TokenStream::new();
    };
    let matches_at = |at: TokenStream| {
        let byte = quote! { bytes[#at - 1] as char };
        let test = em.unit_test(&SingleUnit::Set(class.clone()), &byte);
        quote! { #at > 0 && (#test) }
    };
    let exact = matches_at(quote! { bytes.len() });
    let possible = match anchor {
        AnchorKind::End => exact,
        AnchorKind::EndZ => {
            let terminator = Literal::u8_unsuffixed(opts.line_terminator);
            let before = matches_at(quote! { bytes.len() - 1 });
            quote! {
                (#exact)
                    || (bytes.last() == ::core::option::Option::Some(&#terminator)
                        && (#before))
            }
        }
        AnchorKind::EndZAny(set) => {
            let candidates = set.iter().map(|terminator| {
                let encoded = terminator.to_string();
                let encoded = Literal::byte_string(encoded.as_bytes());
                let width = Literal::usize_unsuffixed(terminator.len_utf8());
                let test = matches_at(quote! { bytes.len() - #width });
                quote! {
                    || (bytes.len() > #width && bytes.ends_with(#encoded) && (#test))
                }
            });
            let crlf = if set.contains(&'\r') {
                let test = matches_at(quote! { bytes.len() - 2 });
                quote! {
                    || (bytes.len() > 2 && bytes.ends_with(b"\r\n") && (#test))
                }
            } else {
                TokenStream::new()
            };
            quote! { (#exact) #(#candidates)* #crlf }
        }
        _ => return TokenStream::new(),
    };
    quote! {
        if !(#possible) {
            #on_miss
        }
    }
}

pub(super) fn final_atom_is_single_character(node: &Node) -> bool {
    match node {
        Node::One(_) | Node::Notone(_) | Node::Set(_) => true,
        Node::Multi(literal) => literal.chars().count() == 1,
        Node::Capture { child, .. } | Node::Atomic(child) => final_atom_is_single_character(child),
        Node::Concatenate(children) => children
            .iter()
            .rev()
            .find(|child| !matches!(child, Node::Empty | Node::Anchor(_)))
            .is_some_and(final_atom_is_single_character),
        Node::Alternate(branches) => {
            !branches.is_empty() && branches.iter().all(final_atom_is_single_character)
        }
        _ => false,
    }
}

pub(in crate::emit) fn erase_captures(node: &Node) -> Node {
    match node {
        Node::Capture { child, .. } => erase_captures(child),
        Node::Concatenate(children) => {
            Node::Concatenate(children.iter().map(erase_captures).collect())
        }
        Node::Alternate(branches) => Node::Alternate(branches.iter().map(erase_captures).collect()),
        Node::Loop {
            child,
            min,
            max,
            kind,
        } => Node::Loop {
            child: Box::new(erase_captures(child)),
            min: *min,
            max: *max,
            kind: *kind,
        },
        Node::Atomic(child) => Node::Atomic(Box::new(erase_captures(child))),
        Node::Lookaround {
            negative,
            behind,
            child,
        } => Node::Lookaround {
            negative: *negative,
            behind: *behind,
            child: Box::new(erase_captures(child)),
        },
        Node::ExpressionConditional { cond, yes, no } => Node::ExpressionConditional {
            cond: Box::new(erase_captures(cond)),
            yes: Box::new(erase_captures(yes)),
            no: Box::new(erase_captures(no)),
        },
        _ => node.clone(),
    }
}

pub(super) fn flatten_erased(node: Node) -> Node {
    match node {
        Node::Concatenate(children) => {
            let mut flattened = Vec::with_capacity(children.len());
            for child in children {
                match flatten_erased(child) {
                    Node::Concatenate(nested) => flattened.extend(nested),
                    child => flattened.push(child),
                }
            }
            Node::Concatenate(flattened)
        }
        Node::Alternate(branches) => {
            let mut flattened = Vec::with_capacity(branches.len());
            for branch in branches {
                match flatten_erased(branch) {
                    Node::Alternate(nested) => flattened.extend(nested),
                    branch => flattened.push(branch),
                }
            }
            Node::Alternate(flattened)
        }
        Node::Loop {
            child,
            min,
            max,
            kind,
        } => Node::Loop {
            child: Box::new(flatten_erased(*child)),
            min,
            max,
            kind,
        },
        Node::Atomic(child) => Node::Atomic(Box::new(flatten_erased(*child))),
        node => node,
    }
}

/// The narrowest alternation worth a table.
///
/// Measured, not reasoned: with the tier selected on "no literal to scan for"
/// alone, `benches/icount` moved 36 cases the wrong way -- `class/dense` by 39x
/// -- because a byte-set start is not the absence of a prefilter but a *SIMD*
/// one, and one table lookup per byte is far more work than one vector compare
/// per sixteen. The tier only recovers that when the alternative is to try the
/// pattern many times over at every one of those bytes.
///
/// Sixteen is where the emitted first-byte dispatch stops being the cheaper
/// answer to a wide alternation; below it the backtracker jumps straight to the
/// branches that can match and the table has nothing to win back.
pub(super) const MIN_ALTERNATION_FOR_DFA: usize = 16;

/// Calibrated first-character density (see `ascii_classes_density`) at which
/// a start-set prefilter stops paying for itself. Measured first sets split
/// cleanly: those that lost to the DFA scored 120 to 780, and those that won
/// scored 2,404 to 6,750.
pub(super) const DFA_DENSE_FIRST_SET: u32 = 2_000;

/// Does the forward start filter stop so often that the DFA's single pass is
/// cheaper than verifying each candidate?
///
/// Only an unanchored, multi-character pattern whose search can start at a
/// dense first set qualifies. A required ASCII byte or a required literal of
/// three or more characters gives the other plans a selective scan, so either
/// one keeps them.
pub(super) fn start_filter_is_too_dense(root: &Node, required: &RequiredFacts) -> bool {
    !anchored_to_start(root)
        && crate::reduce::min_length(root) >= 2
        && matches!(
            &required.selected,
            RequiredCandidate::Forward {
                start: StartOpt::FirstSet(_) | StartOpt::None,
                ..
            } | RequiredCandidate::Unfiltered(_)
        )
        && required.ascii_bytes.is_empty()
        && !requires_selective_literal(root)
        && first_chars(root)
            .filter(|classes| !classes.is_empty())
            .is_some_and(|classes| ascii_classes_density(&classes) >= DFA_DENSE_FIRST_SET)
}

/// Is a table walk better than what the emitter would otherwise produce?
///
/// The DFA reads every byte, and so does nothing else. Every alternative the
/// emitter has -- a `memmem` scan for a literal, a Teddy scan for a set of them,
/// a vectorized byte-set scan for a first set -- reads a fraction of the bytes
/// and skips the rest, and no per-byte table lookup competes with that on the
/// bytes they skip. So the tier is *not* the best strategy wherever it applies;
/// it is the best strategy where the per-position work it replaces is large
/// enough to pay for reading every byte.
///
/// Two conditions, and both were established by measurement rather than by
/// argument. There must be no start optimisation at all -- see
/// [`MIN_ALTERNATION_FOR_DFA`] for what happened when `FirstSet` was admitted --
/// and the pattern must be a wide alternation, which is the only shape whose
/// per-position cost grows without bound.
///
/// The normalized required-candidate set includes the backward-walking
/// prefilters, so DFA admission consumes the same alternatives and priority
/// policy as `emit_next_start`. It reads the *selected* candidate rather than
/// the enumeration: since the analyzer offers every structurally sound
/// alternative for the cost model to rank, "some reverse candidate exists" no
/// longer means "a reverse prefilter will be emitted", and asking the
/// enumeration would decline the tier for a pattern whose chosen plan is a
/// forward literal scan.
///
/// This is a threshold, and thresholds are wrong until measured. It is reported
/// in `CodegenFacts` so a test can pin it, and it is the first thing to revisit
/// when a rebar case moves the wrong way.
pub(crate) fn dfa_beats_the_alternative(
    root: &Node,
    bytes: bool,
    required: &RequiredFacts,
) -> bool {
    fn lazy_loops(node: &Node) -> usize {
        match node {
            Node::SingleLoop {
                kind: LoopKind::Lazy,
                ..
            } => 1,
            Node::Loop { child, kind, .. } => {
                usize::from(*kind == LoopKind::Lazy) + lazy_loops(child)
            }
            Node::Capture { child, .. } | Node::Atomic(child) | Node::Lookaround { child, .. } => {
                lazy_loops(child)
            }
            Node::Concatenate(children) | Node::Alternate(children) => {
                children.iter().map(lazy_loops).sum()
            }
            _ => 0,
        }
    }

    if pure_literal(root).is_some() {
        return false;
    }
    if start_filter_is_too_dense(root, required) {
        return true;
    }
    if anchored_to_start(root) && end_anchor_kind(root).is_some() && lazy_loops(root) >= 2 {
        return true;
    }
    if has_bounded_partition_ambiguity(root) {
        return true;
    }
    if has_long_leading_class_run_with_required_continuation(root, bytes) {
        return true;
    }
    if has_unbounded_wildcard_with_continuation(root) {
        return true;
    }
    if required.selected.fact().direction == RequiredDirection::Reverse {
        return false;
    }
    if has_long_bounded_run_with_continuation(root) {
        return true;
    }
    if alternation_width(root) < MIN_ALTERNATION_FOR_DFA {
        return false;
    }
    matches!(
        &required.selected,
        RequiredCandidate::Forward {
            start: StartOpt::FirstSet(_) | StartOpt::None,
            ..
        } | RequiredCandidate::Unfiltered(_)
    )
}

/// Does every match contain one of a finite set of literals of at least three
/// characters? A literal search then skips most of the haystack on its own.
pub(super) fn requires_selective_literal(node: &Node) -> bool {
    const SELECTIVE_LITERAL_CHARS: usize = 3;
    match node {
        Node::Multi(literal) => literal.chars().count() >= SELECTIVE_LITERAL_CHARS,
        Node::Concatenate(children) => {
            let mut run = 0usize;
            children.iter().any(|child| {
                run = match child {
                    Node::One(_) => run + 1,
                    Node::Multi(literal) => run + literal.chars().count(),
                    _ => 0,
                };
                run >= SELECTIVE_LITERAL_CHARS || requires_selective_literal(child)
            })
        }
        Node::Alternate(branches) => {
            !branches.is_empty() && branches.iter().all(requires_selective_literal)
        }
        Node::Loop { child, min, .. } if *min > 0 => requires_selective_literal(child),
        Node::Capture { child, .. } | Node::Atomic(child) => requires_selective_literal(child),
        _ => false,
    }
}

pub(super) fn bounded_class_sequence(root: &Node) -> bool {
    fn class_atom(node: &Node) -> bool {
        match node {
            Node::Set(_) => true,
            Node::SingleLoop { max, .. } => *max != INFINITE,
            Node::Loop { child, max, .. } => *max != INFINITE && class_atom(child),
            Node::Capture { child, .. } | Node::Atomic(child) => class_atom(child),
            _ => false,
        }
    }

    matches!(
        root,
        Node::Concatenate(children)
            if children.len() >= 6 && children.iter().all(class_atom)
    )
}

pub(super) fn bounded_class_literal_suffix(root: &Node) -> bool {
    let Node::Concatenate(children) = root else {
        return false;
    };
    let [
        Node::SingleLoop {
            unit: SingleUnit::Set(_),
            min,
            max,
            ..
        },
        suffix @ ..,
    ] = children.as_slice()
    else {
        return false;
    };
    *max != INFINITE
        && max.saturating_sub(*min) >= 12
        && suffix.iter().all(|node| match node {
            Node::One(_) => true,
            Node::Multi(literal) => !literal.is_empty(),
            _ => false,
        })
        && suffix
            .iter()
            .map(|node| match node {
                Node::One(_) => 1,
                Node::Multi(literal) => literal.len(),
                _ => 0,
            })
            .sum::<usize>()
            >= 2
}
