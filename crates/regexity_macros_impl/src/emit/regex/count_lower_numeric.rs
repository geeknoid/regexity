//! Deterministic numeric sequence, delimited field, and fixed-prefix count lowerers.

use super::*;

pub(super) fn lower_deterministic_numeric_sequence(
    plan: DeterministicNumericSequenceCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let opts = cx.opts;
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    match plan {
        DeterministicNumericSequenceCount::AnchoredFixed {
            digit,
            widths,
            separators,
            suffix,
            end_anchor,
        } => {
            let literal_len = separators.iter().map(String::len).sum::<usize>() + suffix.len();
            let field_width = widths.iter().map(|width| *width as usize).sum::<usize>();
            let min_len = Literal::usize_unsuffixed(literal_len + field_width);
            let max_character_width = if class_matches_no_non_ascii(&digit) {
                1
            } else {
                4
            };
            let final_terminator = usize::from(end_anchor == AnchorKind::EndZ);
            let max_len = Literal::usize_unsuffixed(
                literal_len + field_width * max_character_width + final_terminator,
            );
            let digit = em.class_test(&digit, &quote! { ch });
            let widths = widths
                .iter()
                .map(|width| Literal::usize_unsuffixed(*width as usize));
            let separators = separators.iter().map(|separator| {
                let separator = Literal::byte_string(separator.as_bytes());
                quote! { #separator as &[u8] }
            });
            let suffix = Literal::byte_string(suffix.as_bytes());
            let anchor = match end_anchor {
                AnchorKind::End => 1,
                AnchorKind::EndZ => 2,
                _ => unreachable!(),
            };
            let anchor = Literal::u8_unsuffixed(anchor);
            let terminator = Literal::u8_unsuffixed(opts.line_terminator);
            quote! {
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    if bytes.len() < #min_len || bytes.len() > #max_len {
                        return 0;
                    }
                    let content_end = if #anchor == 2
                        && bytes.last().copied() == ::core::option::Option::Some(#terminator)
                    {
                        bytes.len() - 1
                    } else {
                        bytes.len()
                    };
                    if !bytes[..content_end].ends_with(#suffix) {
                        return 0;
                    }
                    #rt::count_anchored_fixed_numeric_sequence(
                        bytes,
                        &[#(#widths),*],
                        &[#(#separators),*],
                        #suffix,
                        #anchor,
                        #terminator,
                        |ch| #digit,
                    )
                }
            }
        }
        DeterministicNumericSequenceCount::Fixed {
            digit,
            widths,
            separators,
            suffix,
            end_anchor,
        } => {
            let digit = em.class_test(&digit, &quote! { ch });
            let widths = widths
                .iter()
                .map(|width| Literal::usize_unsuffixed(*width as usize));
            let separators = separators.iter().map(|separator| {
                let separator = Literal::byte_string(separator.as_bytes());
                quote! { #separator as &[u8] }
            });
            let suffix = Literal::byte_string(suffix.as_bytes());
            let anchor = match end_anchor {
                None => 0u8,
                Some(AnchorKind::End) => 1,
                Some(AnchorKind::EndZ) => 2,
                _ => unreachable!(),
            };
            let anchor = Literal::u8_unsuffixed(anchor);
            let terminator = Literal::u8_unsuffixed(opts.line_terminator);
            quote! {
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    #rt::count_fixed_numeric_field_sequences(
                        bytes,
                        &[#(#widths),*],
                        &[#(#separators),*],
                        #suffix,
                        #anchor,
                        #terminator,
                        |ch| #digit,
                    )
                }
            }
        }
        DeterministicNumericSequenceCount::CenteredFixed {
            digit,
            widths,
            separators,
            optional_prefix,
            optional_suffix,
            probe,
        } => {
            let run_guard = widths
                .iter()
                .copied()
                .max()
                .filter(|&minimum| opts.heuristics && minimum >= 8)
                .and_then(|minimum| {
                    let (ranges, false) = class_run_ranges(&digit)? else {
                        return None;
                    };
                    let minimum = Literal::usize_unsuffixed(minimum.min(32) as usize);
                    let ranges = ranges.iter().map(|&(low, high)| {
                        let low = Literal::u8_suffixed(low);
                        let high = Literal::u8_suffixed(high);
                        quote! { (#low, #high) }
                    });
                    let separator = emit_required_literal_guard_with(
                        slice::from_ref(&separators[probe]),
                        rt,
                        &quote! { 0 },
                        &quote! { return 0; },
                    );
                    Some(quote! {
                        #separator
                        static REQUIRED_NUMERIC_RUN: #rt::OnceLock<#rt::RangeScanner> =
                            #rt::OnceLock::new();
                        if REQUIRED_NUMERIC_RUN
                            .get_or_init(|| #rt::RangeScanner::new(&[#(#ranges),*], false))
                            .find_run(bytes, 0, #minimum)
                            .is_none()
                        {
                            return 0;
                        }
                    })
                })
                .unwrap_or_default();
            let ascii_mask = (0u8..0x80).fold(0u128, |mask, byte| {
                mask | (u128::from(digit.contains(byte as char)) << byte)
            });
            let ascii_mask = Literal::u128_suffixed(ascii_mask);
            let digit = em.class_test(&digit, &quote! { ch });
            let widths = widths
                .iter()
                .map(|width| Literal::usize_unsuffixed(*width as usize));
            let separators = separators.iter().map(|separator| {
                let separator = Literal::byte_string(separator.as_bytes());
                quote! { #separator as &[u8] }
            });
            let optional_prefix = Literal::byte_string(optional_prefix.as_bytes());
            let optional_suffix = Literal::byte_string(optional_suffix.as_bytes());
            let probe = Literal::usize_unsuffixed(probe);
            quote! {
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    #run_guard
                    #rt::count_centered_fixed_numeric_sequences(
                        bytes,
                        &[#(#widths),*],
                        &[#(#separators),*],
                        #optional_prefix,
                        #optional_suffix,
                        #probe,
                        #ascii_mask,
                        |ch| #digit,
                    )
                }
            }
        }
        DeterministicNumericSequenceCount::AnchoredPrefixedFixed {
            multiline,
            bracket_open,
            bracket_close,
            bracket_suffix,
            label,
            label_suffix,
            digit,
            widths,
            separators,
            suffix,
        } => {
            let bracket_open = Literal::byte_string(bracket_open.as_bytes());
            let bracket_close = Literal::byte_string(bracket_close.as_bytes());
            let bracket_suffix = Literal::byte_string(bracket_suffix.as_bytes());
            let label_suffix = Literal::byte_string(label_suffix.as_bytes());
            let label_ascii_mask = (0u8..0x80).fold(0u128, |mask, byte| {
                mask | (u128::from(label.contains(byte as char)) << byte)
            });
            let label_ascii_mask = Literal::u128_suffixed(label_ascii_mask);
            let label = em.class_test(&label, &quote! { ch });
            let digit_ascii_mask = (0u8..0x80).fold(0u128, |mask, byte| {
                mask | (u128::from(digit.contains(byte as char)) << byte)
            });
            let digit_ascii_mask = Literal::u128_suffixed(digit_ascii_mask);
            let digit = em.class_test(&digit, &quote! { ch });
            let widths = widths
                .iter()
                .map(|width| Literal::usize_unsuffixed(*width as usize));
            let separators = separators.iter().map(|separator| {
                let separator = Literal::byte_string(separator.as_bytes());
                quote! { #separator as &[u8] }
            });
            let suffix = Literal::byte_string(suffix.as_bytes());
            let terminator = Literal::u8_unsuffixed(opts.line_terminator);
            quote! {
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    #rt::count_anchored_prefixed_fixed_sequences(
                        bytes,
                        #multiline,
                        #terminator,
                        #bracket_open,
                        #bracket_close,
                        #bracket_suffix,
                        #label_ascii_mask,
                        (|ch| #label) as fn(char) -> bool,
                        #label_suffix,
                        #digit_ascii_mask,
                        (|ch| #digit) as fn(char) -> bool,
                        &[#(#widths),*],
                        &[#(#separators),*],
                        #suffix,
                    )
                }
            }
        }
        DeterministicNumericSequenceCount::OptionalRange {
            digit,
            prefix,
            field_separator,
            range_separators,
            end_anchor,
        } => {
            let digit = em.class_test(&digit, &quote! { ch });
            let prefix = Literal::byte_string(prefix.as_bytes());
            let field_separator = Literal::byte_string(field_separator.as_bytes());
            let range_separators = range_separators.iter().map(|separator| {
                let separator = Literal::byte_string(separator.as_bytes());
                quote! { #separator as &[u8] }
            });
            let anchor = match end_anchor {
                None => 0u8,
                Some(AnchorKind::End) => 1,
                Some(AnchorKind::EndZ) => 2,
                _ => unreachable!(),
            };
            let anchor = Literal::u8_unsuffixed(anchor);
            let terminator = Literal::u8_unsuffixed(opts.line_terminator);
            quote! {
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    #rt::count_optional_numeric_field_sequences(
                        bytes,
                        #prefix,
                        #field_separator,
                        &[#(#range_separators),*],
                        #anchor,
                        #terminator,
                        |ch| #digit,
                    )
                }
            }
        }
        DeterministicNumericSequenceCount::Token {
            prefix,
            optional_prefix,
            fields,
            tail,
            suffix,
            end_anchor,
            probe_required_context,
        } => {
            // Longer prefixes already have a selective substring probe.
            let weak_prefix = prefix.len() <= 1;
            let cache_suffix = suffix.len() >= 4 && suffix.is_ascii();
            let guards_enabled = opts.heuristics
                && !opts.bytes
                && !opts.right_to_left
                && opts.forced_backend.is_none()
                && opts.forced_operation.is_none()
                && !probe_required_context;
            let short_literal_prefix_guard = (guards_enabled
                && opts.semantic_profile.dialect == Dialect::Rust
                && optional_prefix.is_empty()
                && tail.is_none()
                && end_anchor.is_none()
                && fields.len() == 1
                && fields[0].min == 1
                && fields[0].max == INFINITE
                && fields[0].separator.is_empty()
                && !fields[0].group_optional
                && !fields[0].separator_optional
                && !fields[0].field_optional
                && (4..=64).contains(&prefix.len())
                && prefix.as_bytes()[0].is_ascii_punctuation()
                && prefix.as_bytes().last() == prefix.as_bytes().first()
                && prefix.as_bytes()[1..prefix.len() - 1]
                    .iter()
                    .all(u8::is_ascii_alphabetic)
                && suffix.len() == 1
                && suffix.as_bytes().first() == prefix.as_bytes().first())
            .then(|| {
                let width = Literal::usize_unsuffixed(prefix.len());
                let prefix = Literal::byte_string(prefix.as_bytes());
                quote! {
                    #[inline(always)]
                    fn short_numeric_literal_prefix_present(bytes: &[u8]) -> bool {
                        bytes.windows(#width).any(|part| part == #prefix)
                    }
                    if (#width..=64).contains(&bytes.len())
                        && !short_numeric_literal_prefix_present(bytes)
                    {
                        return 0;
                    }
                }
            });
            let context_guard = probe_required_context.then(|| {
                let field = &fields[1];
                let mask = (0u8..0x80).fold(0u128, |mask, byte| {
                    mask | (u128::from(field.class.contains(byte as char)) << byte)
                });
                let present = required_pair_mask_present(
                    rt,
                    &quote! { 0 },
                    field.separator.as_bytes()[0],
                    mask,
                    !class_matches_no_non_ascii(&field.class),
                    &[],
                );
                (Literal::u8_suffixed(prefix.as_bytes()[0]), present)
            });
            let record_context = if !weak_prefix
                && optional_prefix.is_empty()
                && guards_enabled
                && opts.semantic_profile.dialect == Dialect::Rust
            {
                fields.first().and_then(|first| {
                    if first.min == 0
                        || first.group_optional
                        || first.separator_optional
                        || first.field_optional
                        || !first.separator.is_empty()
                    {
                        return None;
                    }
                    let byte = *prefix.as_bytes().last()?;
                    if !byte.is_ascii() {
                        return None;
                    }
                    let separator = fields.iter().find(|field| {
                        field.min > 0
                            && !field.group_optional
                            && !field.separator_optional
                            && !field.field_optional
                            && field.separator.len() >= 3
                            && field.separator.is_ascii()
                    })?;
                    Some((
                        required_pair_present(
                            rt,
                            &quote! { 0 },
                            byte,
                            &first.class,
                            &[],
                            &quote! { true },
                        )?,
                        Literal::u8_suffixed(separator.separator.as_bytes()[0]),
                        Literal::u8_suffixed(prefix.as_bytes()[0]),
                    ))
                })
            } else {
                None
            };
            let prefix = Literal::byte_string(prefix.as_bytes());
            let optional_prefix = Literal::byte_string(optional_prefix.as_bytes());
            let suffix = Literal::byte_string(suffix.as_bytes());
            let mut long_guard = if (weak_prefix || cache_suffix) && guards_enabled {
                fields
                    .iter()
                    .find_map(|field| {
                        if field.min == 0
                            || field.group_optional
                            || field.separator_optional
                            || field.field_optional
                        {
                            return None;
                        }
                        let [separator] = field.separator.as_bytes() else {
                            return None;
                        };
                        if !separator.is_ascii_punctuation() {
                            return None;
                        }
                        if weak_prefix {
                            required_pair_present(
                                rt,
                                &quote! { 0 },
                                *separator,
                                &field.class,
                                &[],
                                &quote! { true },
                            )
                            .map(|present| {
                                quote! {
                                    if bytes.len() > 256 && !(#present) {
                                        return 0;
                                    }
                                }
                            })
                        } else {
                            let (_, false) = class_run_ranges(&field.class)? else {
                                return None;
                            };
                            let separator = Literal::u8_suffixed(*separator);
                            Some(quote! {
                                if bytes.len() > 256 {
                                    if #rt::scan_to(bytes, 0, &[#separator]) == bytes.len() {
                                        return 0;
                                    }
                                    static NUMERIC_SUFFIX_FINDER: #rt::OnceLock<#rt::Substring> =
                                        #rt::OnceLock::new();
                                    if !NUMERIC_SUFFIX_FINDER
                                        .get_or_init(|| #rt::Substring::new(#suffix))
                                        .contains(bytes, 0)
                                    {
                                        return 0;
                                    }
                                }
                            })
                        }
                    })
                    .unwrap_or_default()
            } else {
                TokenStream::new()
            };
            let short_guard = if long_guard.is_empty()
                && let Some((present, separator, initial)) = record_context
            {
                long_guard = quote! {
                    if bytes.len() > 256
                        && (#rt::scan_to(bytes, 0, &[#separator]) == bytes.len()
                            || #rt::scan_to(bytes, 0, &[#initial]) == bytes.len())
                    {
                        return 0;
                    }
                };
                quote! {
                    if bytes.len() <= 256 && !(#present) {
                        return 0;
                    }
                }
            } else {
                TokenStream::new()
            };
            if long_guard.is_empty()
                && guards_enabled
                && !weak_prefix
                && fields.len() == 2
                && opts.semantic_profile.dialect == Dialect::Rust
                && let Some(separator) = fields.iter().find_map(|field| {
                    if field.min == 0
                        || field.group_optional
                        || field.separator_optional
                        || field.field_optional
                    {
                        return None;
                    }
                    field
                        .separator
                        .bytes()
                        .filter(u8::is_ascii_punctuation)
                        .min_by_key(|&byte| super::byte_rank(byte))
                })
            {
                let separator = Literal::u8_suffixed(separator);
                long_guard = quote! {
                    if #rt::scan_to(bytes, 0, &[#separator]) == bytes.len()
                        || !PREFIX_FINDER
                            .get_or_init(|| #rt::Substring::new_count_prefix(#prefix))
                            .contains(bytes, 0)
                    {
                        return 0;
                    }
                };
            }
            let short_field_mask = if short_guard.is_empty()
                && long_guard.is_empty()
                && guards_enabled
                && !weak_prefix
                && fields.len() >= 3
                && opts.semantic_profile.dialect == Dialect::Rust
                && fields.iter().any(|field| {
                    field.min > 0
                        && !field.group_optional
                        && !field.separator_optional
                        && !field.field_optional
                        && field
                            .separator
                            .bytes()
                            .any(|byte| byte.is_ascii_punctuation())
                })
                && let Some(mask) = fields
                    .first()
                    .filter(|field| {
                        field.min > 0
                            && !field.group_optional
                            && !field.separator_optional
                            && !field.field_optional
                    })
                    .map(|field| {
                        (0u8..0x80).fold(0u128, |mask, byte| {
                            mask | (u128::from(field.class.contains(byte as char)) << byte)
                        })
                    })
                    .filter(|mask| mask.count_ones() <= 16)
            {
                Some(Literal::u128_suffixed(mask))
            } else {
                None
            };
            let fields = fields.iter().map(|field| {
                let separator = Literal::byte_string(field.separator.as_bytes());
                let min = Literal::usize_unsuffixed(field.min as usize);
                let max = if field.max == INFINITE {
                    quote! { usize::MAX }
                } else {
                    let max = Literal::usize_unsuffixed(field.max as usize);
                    quote! { #max }
                };
                let group_optional = field.group_optional;
                let separator_optional = field.separator_optional;
                let field_optional = field.field_optional;
                let predicate = em.class_test(&field.class, &quote! { ch });
                quote! {
                    #rt::NumericTokenField {
                        separator: #separator,
                        min: #min,
                        max: #max,
                        group_optional: #group_optional,
                        separator_optional: #separator_optional,
                        field_optional: #field_optional,
                        predicate: (|ch| #predicate) as fn(char) -> bool,
                    }
                }
            });
            let tail = tail.map_or_else(
                || quote! { None },
                |tail| {
                    let separator = Literal::byte_string(tail.separator.as_bytes());
                    let predicate = em.class_test(&tail.class, &quote! { ch });
                    quote! {
                        Some(#rt::NumericTokenTail {
                            separator: #separator,
                            predicate: (|ch| #predicate) as fn(char) -> bool,
                        })
                    }
                },
            );
            let anchor = match end_anchor {
                None => 0u8,
                Some(AnchorKind::End) => 1,
                Some(AnchorKind::EndZ) => 2,
                _ => unreachable!(),
            };
            let anchor = Literal::u8_unsuffixed(anchor);
            let terminator = Literal::u8_unsuffixed(opts.line_terminator);
            let count = quote! {
                #rt::count_numeric_token_sequences(
                    bytes,
                    #prefix,
                    const { #rt::substring_probe_offset(#prefix) },
                    #optional_prefix,
                    &[#(#fields),*],
                    #tail,
                    #suffix,
                    #anchor,
                    #terminator,
                    &PREFIX_FINDER,
                )
            };
            let short_field_guard = short_field_mask.map(|mask| {
                emit_short_numeric_field_count(
                    rt,
                    &format_ident!("count_short_multifield_numeric"),
                    mask,
                    64,
                    128,
                    &count,
                )
            });
            let short_count = if short_guard.is_empty() {
                count.clone()
            } else {
                quote! {
                    #[inline(never)]
                    fn count_short_numeric_prefix(bytes: &[u8]) -> usize {
                        #short_guard
                        #count
                    }
                    count_short_numeric_prefix(bytes)
                }
            };
            let body = if long_guard.is_empty() {
                count
            } else {
                // Keep the scanner's saved registers off the short-input path.
                quote! {
                    #[inline(never)]
                    fn count_long(bytes: &[u8]) -> usize {
                        #long_guard
                        #count
                    }
                    if bytes.len() > 256 {
                        count_long(bytes)
                    } else {
                        #short_count
                    }
                }
            };
            let body = if let Some((initial, present)) = context_guard {
                quote! {
                    if #rt::scan_to(bytes, 0, &[#initial]) == bytes.len() {
                        return 0;
                    }
                    #[inline(never)]
                    fn count_numeric_context(bytes: &[u8]) -> usize {
                        if !(#present) {
                            return 0;
                        }
                        #body
                    }
                    count_numeric_context(bytes)
                }
            } else {
                body
            };
            quote! {
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    #short_literal_prefix_guard
                    #short_field_guard
                    static PREFIX_FINDER: #rt::OnceLock<#rt::Substring> = #rt::OnceLock::new();
                    #body
                }
            }
        }
        DeterministicNumericSequenceCount::Grouped {
            digit,
            separator,
            first_min,
            first_max,
            repeated_width,
            boundary,
        } => {
            let digit = em.class_test(&digit, &quote! { ch });
            let separator = Literal::u8_unsuffixed(separator);
            let first_min = Literal::usize_unsuffixed(first_min as usize);
            let first_max = Literal::usize_unsuffixed(first_max as usize);
            let repeated_width = Literal::usize_unsuffixed(repeated_width as usize);
            let boundary = boundary_test(
                boundary,
                &quote! { boundary_bytes },
                &quote! { boundary_pos },
                rt,
            );
            quote! {
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    #rt::count_grouped_numeric_fields(
                        bytes,
                        #separator,
                        #first_min,
                        #first_max,
                        #repeated_width,
                        (|ch| #digit) as fn(char) -> bool,
                        (|boundary_bytes, boundary_pos| #boundary)
                            as fn(&[u8], usize) -> bool,
                    )
                }
            }
        }
    }
}

pub(super) fn lower_boundary_numeric_fields(
    plan: BoundaryNumericFieldsCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let separator_len = Literal::usize_unsuffixed(plan.separators.len());
    let separators = plan
        .separators
        .iter()
        .map(|byte| Literal::u8_unsuffixed(*byte));
    let first = &plan.fields[0];
    let first_digit = em.unit_test(&first.digit, &quote! { ch });
    let first_min = Literal::u32_unsuffixed(first.min);
    let first_max_cond = (first.max != INFINITE).then(|| {
        let first_max = Literal::u32_unsuffixed(first.max);
        quote! { field_count < #first_max && }
    });
    let second_digit = em.unit_test(&plan.fields[1].digit, &quote! { ch });
    let start_boundary = boundary_test(
        plan.start_boundary,
        &quote! { bytes },
        &quote! { candidate_start },
        rt,
    );
    let end_boundary = boundary_test(
        plan.end_boundary,
        &quote! { bytes },
        &quote! { candidate_end },
        rt,
    );
    let zero_separator_guard = (first.min > 0).then(|| {
        quote! {
            if first_separator == 0 {
                from = 1;
                continue;
            }
        }
    });
    let start_check = if first.min == 0 {
        quote! {
            if !(#start_boundary) {
                if candidate_start == first_separator {
                    from = first_separator + 1;
                    continue;
                }
                candidate_start = first_separator;
                if !(#start_boundary) {
                    from = first_separator + 1;
                    continue;
                }
            }
        }
    } else {
        quote! {
            if field_count < #first_min || !(#start_boundary) {
                from = first_separator + 1;
                continue;
            }
        }
    };
    let remaining_fields = plan.fields[1..].iter().enumerate().map(|(index, field)| {
        let digit = em.unit_test(&field.digit, &quote! { ch });
        let min = Literal::u32_unsuffixed(field.min);
        let max_cond = (field.max != INFINITE).then(|| {
            let max = Literal::u32_unsuffixed(field.max);
            quote! { field_count < #max && }
        });
        let separator = (index + 2 < plan.fields.len()).then(|| {
            quote! {
                if candidate_end == bytes.len()
                    || !NUMERIC_FIELD_SEPARATORS.contains(&bytes[candidate_end])
                {
                    from = first_separator + 1;
                    continue 'candidates;
                }
                candidate_end += 1;
            }
        });
        quote! {
            let mut field_count = 0u32;
            while #max_cond candidate_end < bytes.len() {
                if bytes[candidate_end] < 0x80 {
                    let ch = bytes[candidate_end] as char;
                    if !(#digit) {
                        break;
                    }
                    candidate_end += 1;
                } else {
                    let (ch, width) = #rt::decode_char(bytes, candidate_end);
                    if !(#digit) {
                        break;
                    }
                    candidate_end += width;
                }
                field_count += 1;
            }
            if field_count < #min {
                from = first_separator + 1;
                continue 'candidates;
            }
            #separator
        }
    });
    let (exponent_statics, exponent_check) = match &plan.optional_exponent {
        Some(exp) => {
            let marker_len = Literal::usize_unsuffixed(exp.markers.len());
            let markers = exp.markers.iter().map(|b| Literal::u8_unsuffixed(*b));
            let sign_static = (!exp.signs.is_empty()).then(|| {
                let sign_len = Literal::usize_unsuffixed(exp.signs.len());
                let signs = exp.signs.iter().map(|b| Literal::u8_unsuffixed(*b));
                quote! {
                    static NUMERIC_EXPONENT_SIGNS: [u8; #sign_len] = [#(#signs),*];
                }
            });
            let sign_consume = (!exp.signs.is_empty()).then(|| {
                quote! {
                    if exp_end < bytes.len() && NUMERIC_EXPONENT_SIGNS.contains(&bytes[exp_end]) {
                        exp_end += 1;
                    }
                }
            });
            let exp_digit = em.unit_test(&exp.digit, &quote! { ch });
            let exp_min = Literal::u32_unsuffixed(exp.min);
            let exp_max_cond = (exp.max != INFINITE).then(|| {
                let exp_max = Literal::u32_unsuffixed(exp.max);
                quote! { exp_count < #exp_max && }
            });
            let statics = quote! {
                static NUMERIC_EXPONENT_MARKERS: [u8; #marker_len] = [#(#markers),*];
                #sign_static
            };
            let check = quote! {
                let base_end = candidate_end;
                let mut matched_with_exponent = false;
                if base_end < bytes.len() && NUMERIC_EXPONENT_MARKERS.contains(&bytes[base_end]) {
                    let mut exp_end = base_end + 1;
                    #sign_consume
                    let mut exp_count = 0u32;
                    while #exp_max_cond exp_end < bytes.len() {
                        if bytes[exp_end] < 0x80 {
                            let ch = bytes[exp_end] as char;
                            if !(#exp_digit) {
                                break;
                            }
                            exp_end += 1;
                        } else {
                            let (ch, width) = #rt::decode_char(bytes, exp_end);
                            if !(#exp_digit) {
                                break;
                            }
                            exp_end += width;
                        }
                        exp_count += 1;
                    }
                    if exp_count >= #exp_min {
                        candidate_end = exp_end;
                        if #end_boundary {
                            matched_with_exponent = true;
                        } else {
                            candidate_end = base_end;
                        }
                    }
                }
                if !matched_with_exponent && !(#end_boundary) {
                    from = first_separator + 1;
                    continue;
                }
            };
            (statics, check)
        }
        None => (
            TokenStream::new(),
            quote! {
                if !(#end_boundary) {
                    from = first_separator + 1;
                    continue;
                }
            },
        ),
    };
    quote! {
        static NUMERIC_FIELD_SEPARATORS: [u8; #separator_len] = [#(#separators),*];
        #exponent_statics

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            let mut count = 0usize;
            let mut from = 0usize;
            'candidates: while let ::core::option::Option::Some(first_separator) =
                #rt::find_byte_set(bytes, from, &NUMERIC_FIELD_SEPARATORS)
            {
                let next_pos = first_separator + 1;
                if next_pos == bytes.len() {
                    break;
                }
                let next_byte = bytes[next_pos];
                if next_byte < 0x80 {
                    let ch = next_byte as char;
                    if !(#second_digit) {
                        from = next_pos;
                        continue;
                    }
                }
                #zero_separator_guard
                let mut candidate_start = first_separator;
                let mut field_count = 0u32;
                while #first_max_cond candidate_start > from {
                    let prev_byte = bytes[candidate_start - 1];
                    if prev_byte < 0x80 {
                        let ch = prev_byte as char;
                        if !(#first_digit) {
                            break;
                        }
                        candidate_start -= 1;
                    } else {
                        let previous = #rt::prev_char_boundary(bytes, candidate_start);
                        let (ch, _) = #rt::decode_char(bytes, previous);
                        if !(#first_digit) {
                            break;
                        }
                        candidate_start = previous;
                    }
                    field_count += 1;
                }
                #start_check

                let mut candidate_end = next_pos;
                #(#remaining_fields)*
                #exponent_check
                count += 1;
                from = candidate_end;
            }
            count
        }
    }
}

pub(super) fn lower_edge_pair_alternation(
    plan: EdgePairAlternationCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let opts = cx.opts;
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let ascii_eligible = plan.branches.iter().all(|branch| {
        !matches!(
            branch,
            EdgePairBranch::End {
                anchor: AnchorKind::EndZAny(_),
                ..
            }
        )
    });
    let ascii_mask = |unit: &SingleUnit| {
        let class = crate::reduce::unit_to_class(unit);
        (0u8..=127).fold(0u128, |mask, byte| {
            mask | (u128::from(class.contains(byte as char)) << byte)
        })
    };
    let ascii_branches = ascii_eligible.then(|| {
        let branch_tokens = |branch: &EdgePairBranch| {
            let (first, second, kind) = match branch {
                EdgePairBranch::Start(first) => (first, 0, 0u8),
                EdgePairBranch::Pair { first, second } => (first, ascii_mask(second), 1),
                EdgePairBranch::End {
                    unit,
                    anchor: AnchorKind::End,
                } => (unit, 0, 2),
                EdgePairBranch::End {
                    unit,
                    anchor: AnchorKind::EndZ,
                } => (unit, 0, 3),
                EdgePairBranch::End { .. } => {
                    unreachable!("ASCII route excludes unsupported anchors")
                }
            };
            let first = Literal::u128_suffixed(ascii_mask(first));
            let second = Literal::u128_suffixed(second);
            let kind = Literal::u8_unsuffixed(kind);
            quote! {
                #rt::AsciiEdgePairAlternative {
                    first_mask: #first,
                    second_mask: #second,
                    kind: #kind,
                }
            }
        };
        let all = plan.branches.iter().map(branch_tokens).collect::<Vec<_>>();
        let pairs = plan
            .branches
            .iter()
            .filter(|branch| matches!(branch, EdgePairBranch::Pair { .. }))
            .map(branch_tokens)
            .collect::<Vec<_>>();
        (all, pairs)
    });
    let (ascii_defs, ascii_fast) = ascii_branches.map_or_else(
        || (TokenStream::new(), TokenStream::new()),
        |(branches, pairs)| {
            let branch_count = Literal::usize_unsuffixed(branches.len());
            let pair_count = Literal::usize_unsuffixed(pairs.len());
            let ranges = plan.candidate_ranges.iter().map(|(start, end)| {
                let start = Literal::u8_unsuffixed(*start);
                let end = Literal::u8_unsuffixed(*end);
                quote! { (#start, #end) }
            });
            let terminator = Literal::u8_unsuffixed(opts.line_terminator);
            let all_branches_ascii_only = !plan.include_high
                && plan.branches.iter().all(|branch| match branch {
                    EdgePairBranch::Start(unit) | EdgePairBranch::End { unit, .. } => {
                        class_matches_no_non_ascii(&crate::reduce::unit_to_class(unit))
                    }
                    EdgePairBranch::Pair { first, second } => {
                        class_matches_no_non_ascii(&crate::reduce::unit_to_class(first))
                            && class_matches_no_non_ascii(&crate::reduce::unit_to_class(second))
                    }
                });
            let fast_call = quote! {
                return #rt::count_ascii_edge_pairs(
                    bytes,
                    ASCII_EDGE_PAIR_SCANNER.get_or_init(|| {
                        #rt::RangeScanner::new(&[#(#ranges),*], false)
                    }),
                    &ASCII_EDGE_PAIR_BRANCHES,
                    ASCII_EDGE_PAIR_TABLE.get_or_init(|| {
                        #rt::AsciiEdgePairTable::new(&ASCII_EDGE_PAIR_PAIRS)
                    }),
                    #terminator,
                );
            };
            (
                quote! {
                    static ASCII_EDGE_PAIR_SCANNER: #rt::OnceLock<#rt::RangeScanner> =
                        #rt::OnceLock::new();
                    static ASCII_EDGE_PAIR_BRANCHES:
                        [#rt::AsciiEdgePairAlternative; #branch_count] =
                        [#(#branches),*];
                    static ASCII_EDGE_PAIR_PAIRS:
                        [#rt::AsciiEdgePairAlternative; #pair_count] =
                        [#(#pairs),*];
                    static ASCII_EDGE_PAIR_TABLE:
                        #rt::OnceLock<#rt::AsciiEdgePairTable> =
                        #rt::OnceLock::new();
                },
                if all_branches_ascii_only {
                    fast_call
                } else {
                    quote! {
                        if #rt::is_ascii(bytes) {
                            #fast_call
                        }
                    }
                },
            )
        },
    );
    let candidate_tests = plan.candidate_ranges.iter().map(|(start, end)| {
        let start = Literal::u8_unsuffixed(*start);
        let end = Literal::u8_unsuffixed(*end);
        quote! { (byte >= #start && byte <= #end) }
    });
    let include_high = plan.include_high;
    let high_lead_test = if !include_high {
        quote! { false }
    } else if let Some(leads) = &plan.high_leads {
        let leads = leads.iter().map(|lead| Literal::u8_unsuffixed(*lead));
        quote! { ::core::matches!(byte, #(#leads)|*) }
    } else {
        quote! { true }
    };
    let candidate_char_tests = plan.branches.iter().filter_map(|branch| {
        let EdgePairBranch::Pair { first, .. } = branch else {
            return None;
        };
        Some(em.unit_test(first, &quote! { first_ch }))
    });
    let branches = plan.branches.iter().map(|branch| match branch {
        EdgePairBranch::Start(unit) => {
            let unit = em.unit_test(unit, &quote! { first_ch });
            quote! {
                if matched_end.is_none() && start == 0 && #unit {
                    matched_end = ::core::option::Option::Some(first_end);
                }
            }
        }
        EdgePairBranch::End { unit, anchor } => {
            let unit = em.unit_test(unit, &quote! { first_ch });
            let anchor = match anchor {
                AnchorKind::End => quote! { first_end == bytes.len() },
                AnchorKind::EndZ => {
                    let terminator = Literal::u8_unsuffixed(opts.line_terminator);
                    quote! { #rt::is_end_z(bytes, first_end, #terminator) }
                }
                AnchorKind::EndZAny(set) => {
                    let set = char_slice(set);
                    quote! { #rt::is_end_z_any(bytes, first_end, #set) }
                }
                _ => unreachable!("recognizer accepts only end anchors"),
            };
            quote! {
                if matched_end.is_none() && #unit && #anchor {
                    matched_end = ::core::option::Option::Some(first_end);
                }
            }
        }
        EdgePairBranch::Pair { first, second } => {
            let first = em.unit_test(first, &quote! { first_ch });
            let second = em.unit_test(second, &quote! { second_ch });
            quote! {
                if matched_end.is_none() && #first && first_end < bytes.len() {
                    let (second_ch, second_width) = #rt::decode_char(bytes, first_end);
                    if #second {
                        matched_end =
                            ::core::option::Option::Some(first_end + second_width);
                    }
                }
            }
        }
    });
    let non_ascii_scanner = (!include_high && !plan.candidate_ranges.is_empty()).then(|| {
        let ranges = plan.candidate_ranges.iter().map(|(start, end)| {
            let start = Literal::u8_unsuffixed(*start);
            let end = Literal::u8_unsuffixed(*end);
            quote! { (#start, #end) }
        });
        quote! {
            static NON_ASCII_EDGE_SCANNER: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
            let non_ascii_scanner = NON_ASCII_EDGE_SCANNER
                .get_or_init(|| #rt::RangeScanner::new(&[#(#ranges),*], false));
        }
    });
    let non_ascii_next_start = if non_ascii_scanner.is_some() {
        quote! {
            let start = if from == 0 {
                0
            } else if let ::core::option::Option::Some(at) = non_ascii_scanner.find(bytes, from) {
                at
            } else {
                break;
            };
        }
    } else {
        quote! {
            let start = from;
        }
    };
    quote! {
        #ascii_defs

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #ascii_fast
            if bytes.is_empty() {
                return 0;
            }
            #non_ascii_scanner
            let mut count = 0usize;
            let mut from = 0usize;
            while from < bytes.len() {
                #non_ascii_next_start
                let byte = bytes[start];
                if start != 0 && byte < 0x80 && !(#(#candidate_tests)||*)
                {
                    from += 1;
                    continue;
                }
                let (first_ch, first_width) = #rt::decode_char(bytes, start);
                let first_end = start + first_width;
                if start != 0 && byte >= 0x80 && !(#high_lead_test) {
                    from = first_end;
                    continue;
                }
                if start != 0 && byte >= 0x80 && !(#(#candidate_char_tests)||*) {
                    from = first_end;
                    continue;
                }
                let mut matched_end = ::core::option::Option::None;
                #(#branches)*
                if let ::core::option::Option::Some(end) = matched_end {
                    count += 1;
                    from = end;
                } else {
                    from = first_end;
                }
                if from >= bytes.len() {
                    break;
                }
            }
            count
        }
    }
}

pub(super) fn lower_literal_span(span_module: &Ident, cx: &RegexCountContext<'_>) -> TokenStream {
    if let Some(body) = lower_terminal_class_literal_span_count(cx) {
        return body;
    }
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #span_module::count(bytes)
        }
    }
}

pub(super) fn structural_continuation_count(
    root: &Node,
    opts: &EmitContext,
) -> Option<(CountPlanSpec, RegexCountBody)> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            Node::Concatenate(children) if children.len() == 1 => peel(&children[0]),
            _ => node,
        }
    }

    if !opts.heuristics || opts.right_to_left {
        return None;
    }
    match peel(root) {
        Node::Anchor(AnchorKind::Bol | AnchorKind::Eol)
            if opts.bytes || opts.line_terminator.is_ascii() =>
        {
            Some((
                CountPlanSpec::linear_forward(CountKernel::Literal),
                RegexCountBody::ZeroWidthLine(opts.line_terminator),
            ))
        }
        Node::Boundary(kind) => Some((
            CountPlanSpec::linear_forward(CountKernel::ClassRun),
            RegexCountBody::ZeroWidthBoundary(*kind),
        )),
        Node::Alternate(branches)
            if matches!(
                branches.first().map(peel),
                Some(Node::Anchor(AnchorKind::Beginning))
            ) =>
        {
            let mut literals = Vec::new();
            for branch in &branches[1..] {
                let (set, insensitive) = as_pure_literal_set(peel(branch))?.into_parts();
                if insensitive || set.iter().any(String::is_empty) {
                    return None;
                }
                literals.extend(set);
            }
            if literals.is_empty()
                || (opts.bytes && literals.iter().any(|literal| !literal.is_ascii()))
            {
                return None;
            }
            Some((
                CountPlanSpec::linear_forward(CountKernel::LiteralSet),
                RegexCountBody::InitialEmptyLiterals(literals),
            ))
        }
        _ => None,
    }
}

pub(super) fn lower_zero_width_boundary(
    kind: BoundaryKind,
    context: &RegexCountContext<'_>,
) -> TokenStream {
    let rt = &context.opts.runtime_path;
    let utf8 = !context.opts.bytes;
    let edges: u8 = match kind {
        BoundaryKind::Boundary
        | BoundaryKind::EcmaBoundary
        | BoundaryKind::PythonBoundary
        | BoundaryKind::DotNetBoundary
        | BoundaryKind::JavaBoundary => 0b0110,
        BoundaryKind::NonBoundary
        | BoundaryKind::NonEcmaBoundary
        | BoundaryKind::NonPythonBoundary
        | BoundaryKind::NonPythonAsciiBoundary
        | BoundaryKind::NonDotNetBoundary
        | BoundaryKind::NonJavaBoundary => 0b1001,
        BoundaryKind::WordStart | BoundaryKind::AsciiWordStart => 0b0010,
        BoundaryKind::WordEnd | BoundaryKind::AsciiWordEnd => 0b0100,
    };
    let edges = Literal::u8_unsuffixed(edges);
    let test = boundary_test(kind, &quote! { bytes }, &quote! { at }, rt);
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            static WORD: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
            let word = WORD.get_or_init(|| {
                #rt::RangeScanner::new(&[(b'0', b'9'), (b'A', b'Z'), (b'_', b'_'), (b'a', b'z')], false)
            });
            #rt::count_word_boundary_positions(
                bytes,
                #utf8,
                word,
                #edges,
                (|bytes, at| #test) as fn(&[u8], usize) -> bool,
            )
        }
    }
}

pub(super) fn lower_initial_empty_literals(
    literals: &[String],
    context: &RegexCountContext<'_>,
) -> TokenStream {
    let rt = &context.opts.runtime_path;
    let utf8 = !context.opts.bytes;
    let literals = literals.iter().map(|literal| Literal::string(literal));
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            if bytes.is_empty() {
                return 1;
            }
            static LITERALS: #rt::OnceLock<#rt::LiteralSet> = #rt::OnceLock::new();
            let from = #rt::onepass_next_start(bytes, 0, #utf8);
            1 + LITERALS
                .get_or_init(|| #rt::LiteralSet::new(&[#(#literals),*], false))
                .count(&bytes[from..])
        }
    }
}

pub(super) fn lower_delimited(
    openings: &[u8],
    closings: &[u8],
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let openings = openings.iter();
    let closings = closings.iter();
    quote! {
        static OPENINGS: &[u8] = &[#(#openings),*];
        static CLOSINGS: &[u8] = &[#(#closings),*];

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_delimited(bytes, OPENINGS, CLOSINGS)
        }
    }
}

pub(super) fn lower_folded_fixed_numeric_record(
    plan: FoldedFixedNumericRecordCount,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let utf8_lit = !cx.opts.bytes;
    let label = Literal::string(&plan.label);
    let label_len = Literal::usize_unsuffixed(plan.label.len());
    let whitespace_mask = (0u8..=127).fold(0u128, |mask, byte| {
        mask | (u128::from(plan.whitespace.contains(byte as char)) << byte)
    });
    let whitespace_mask = Literal::u128_suffixed(whitespace_mask);
    let punctuation = plan
        .punctuation
        .iter()
        .map(|byte| Literal::u8_unsuffixed(*byte));
    let punctuation_len = Literal::usize_unsuffixed(plan.punctuation.len());
    let digit_mask = (0u8..=127).fold(0u128, |mask, byte| {
        mask | (u128::from(plan.digit.contains(byte as char)) << byte)
    });
    let digit_mask = Literal::u128_suffixed(digit_mask);
    let field_widths = plan
        .field_widths
        .iter()
        .map(|width| Literal::usize_unsuffixed(*width as usize));
    let start_boundary = boundary_test(
        plan.start_boundary,
        &quote! { bytes },
        &quote! { start },
        rt,
    );
    let end_boundary = boundary_test(plan.end_boundary, &quote! { bytes }, &quote! { end }, rt);
    quote! {
        static FOLDED_FIXED_NUMERIC_FINDER: #rt::OnceLock<#rt::CiSubstring> =
            #rt::OnceLock::new();
        static FOLDED_FIXED_NUMERIC_PUNCTUATION: [u8; #punctuation_len] =
            [#(#punctuation),*];
        static FOLDED_FIXED_NUMERIC_WIDTHS: &[usize] = &[#(#field_widths),*];

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            if !#rt::is_ascii(bytes) {
                return #rt::count_spans(bytes, #utf8_lit, MIN_LEN, |bytes, from| {
                    run_from(bytes, from).map(|(start, end, _)| (start, end))
                });
            }
            #rt::count_folded_fixed_numeric_record(
                bytes,
                #label_len,
                FOLDED_FIXED_NUMERIC_FINDER.get_or_init(|| #rt::CiSubstring::new(#label)),
                #whitespace_mask,
                &FOLDED_FIXED_NUMERIC_PUNCTUATION,
                #digit_mask,
                FOLDED_FIXED_NUMERIC_WIDTHS,
                (|bytes, start| #start_boundary) as fn(&[u8], usize) -> bool,
                (|bytes, end| #end_boundary) as fn(&[u8], usize) -> bool,
            )
        }
    }
}

pub(super) fn lower_folded_labeled_numeric_token(
    plan: FoldedLabeledNumericTokenCount,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let utf8_lit = !cx.opts.bytes;
    let head = Literal::byte_string(plan.head.as_bytes());
    let optional_label = Literal::byte_string(plan.optional_label.as_bytes());
    let tail_label = Literal::byte_string(plan.tail_label.as_bytes());
    let whitespace_mask = (0u8..=127).fold(0u128, |mask, byte| {
        mask | (u128::from(plan.whitespace.contains(byte as char)) << byte)
    });
    let whitespace_mask = Literal::u128_suffixed(whitespace_mask);
    let punctuation = plan
        .punctuation
        .iter()
        .map(|byte| Literal::u8_unsuffixed(*byte));
    let punctuation_len = Literal::usize_unsuffixed(plan.punctuation.len());
    let digit_width = Literal::usize_unsuffixed(plan.digit_width as usize);
    let final_class_mask = (0u8..=127).fold(0u128, |mask, byte| {
        mask | (u128::from(plan.final_class.contains(byte as char)) << byte)
    });
    let final_class_mask = Literal::u128_suffixed(final_class_mask);
    let start_boundary = boundary_test(
        plan.start_boundary,
        &quote! { bytes },
        &quote! { start },
        rt,
    );
    let end_boundary = boundary_test(plan.end_boundary, &quote! { bytes }, &quote! { end }, rt);
    quote! {
        static FOLDED_LABELED_NUMERIC_PUNCTUATION: [u8; #punctuation_len] =
            [#(#punctuation),*];

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            if !#rt::is_ascii(bytes) {
                return #rt::count_spans(bytes, #utf8_lit, MIN_LEN, |bytes, from| {
                    run_from(bytes, from).map(|(start, end, _)| (start, end))
                });
            }
            #rt::count_folded_labeled_numeric_tokens(
                bytes,
                #head,
                #optional_label,
                #tail_label,
                #whitespace_mask,
                &FOLDED_LABELED_NUMERIC_PUNCTUATION,
                #digit_width,
                #final_class_mask,
                (|bytes, start| #start_boundary) as fn(&[u8], usize) -> bool,
                (|bytes, end| #end_boundary) as fn(&[u8], usize) -> bool,
            )
        }
    }
}

pub(super) fn lower_folded_boundary_class_token(
    plan: FoldedBoundaryClassTokenCount,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let first_bytes = (0u8..=127)
        .filter(|byte| plan.first.contains(*byte as char))
        .map(|byte| {
            let byte = Literal::u8_unsuffixed(byte);
            quote! { #byte }
        });
    let first_mask = (0u8..=127).fold(0u128, |mask, byte| {
        mask | (u128::from(plan.first.contains(byte as char)) << byte)
    });
    let first_mask = Literal::u128_suffixed(first_mask);
    let second_mask = (0u8..=127).fold(0u128, |mask, byte| {
        mask | (u128::from(plan.second.contains(byte as char)) << byte)
    });
    let second_mask = Literal::u128_suffixed(second_mask);
    let start_boundary = boundary_test(
        plan.start_boundary,
        &quote! { bytes },
        &quote! { start },
        rt,
    );
    let end_boundary = boundary_test(plan.end_boundary, &quote! { bytes }, &quote! { end }, rt);
    quote! {
        static FOLDED_BOUNDARY_FIRST: &[u8] = &[#(#first_bytes),*];

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_folded_boundary_class_tokens(
                bytes,
                FOLDED_BOUNDARY_FIRST,
                #first_mask,
                #second_mask,
                (|bytes, start| #start_boundary) as fn(&[u8], usize) -> bool,
                (|bytes, end| #end_boundary) as fn(&[u8], usize) -> bool,
            )
        }
    }
}

/// Byte table for `count_ascii_word_class_runs`, when both classes hold only
/// ASCII word bytes and both edges test a word boundary.
pub(super) fn ascii_word_class_run_table(
    plan: &BoundaryClassRunCount,
    rt: &TokenStream,
) -> Option<TokenStream> {
    let word_start = matches!(
        plan.start_boundary,
        BoundaryKind::Boundary
            | BoundaryKind::EcmaBoundary
            | BoundaryKind::PythonBoundary
            | BoundaryKind::DotNetBoundary
            | BoundaryKind::JavaBoundary
            | BoundaryKind::WordStart
            | BoundaryKind::AsciiWordStart
    );
    let word_end = matches!(
        plan.end_boundary,
        BoundaryKind::Boundary
            | BoundaryKind::EcmaBoundary
            | BoundaryKind::PythonBoundary
            | BoundaryKind::DotNetBoundary
            | BoundaryKind::JavaBoundary
            | BoundaryKind::WordEnd
            | BoundaryKind::AsciiWordEnd
    );
    let word_subset = |class: &CharClass| {
        !class.negated
            && !class.has_ops()
            && class_matches_no_non_ascii(class)
            && (0u8..=127).all(|byte| {
                !class.contains(byte as char) || byte.is_ascii_alphanumeric() || byte == b'_'
            })
    };
    if !word_start || !word_end || !word_subset(&plan.first) || !word_subset(&plan.tail) {
        return None;
    }
    let entries = (0u8..=255).map(|byte| {
        let member = |class: &CharClass| byte.is_ascii() && class.contains(byte as char);
        let flags = u8::from(byte.is_ascii_alphanumeric() || byte == b'_')
            | (u8::from(member(&plan.first)) << 1)
            | (u8::from(member(&plan.tail)) << 2);
        Literal::u8_unsuffixed(flags)
    });
    let ranges = |class: &CharClass| {
        let ranges = ascii_member_ranges(|byte| class.contains(byte as char))
            .into_iter()
            .map(|(lo, hi)| {
                let (lo, hi) = (Literal::u8_unsuffixed(lo), Literal::u8_unsuffixed(hi));
                quote! { (#lo, #hi) }
            });
        quote! { &[#(#ranges),*] }
    };
    let (first, tail) = (ranges(&plan.first), ranges(&plan.tail));
    Some(quote! {
        static WORD_CLASS_RUN_TABLE: [u8; 256] = [#(#entries),*];
        static WORD_SCANNER: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
        static FIRST_SCANNER: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
        static TAIL_SCANNER: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
        let word = WORD_SCANNER.get_or_init(|| {
            #rt::RangeScanner::new(&[(b'0', b'9'), (b'A', b'Z'), (b'_', b'_'), (b'a', b'z')], false)
        });
        let first = FIRST_SCANNER.get_or_init(|| #rt::RangeScanner::new(#first, false));
        let tail = TAIL_SCANNER.get_or_init(|| #rt::RangeScanner::new(#tail, false));
    })
}

pub(super) fn lower_boundary_class_run(
    plan: BoundaryClassRunCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    if let Some(trailing) = plan.single_ascii_word_boundary {
        let first_mask = (0u8..=127).fold(0u128, |mask, byte| {
            mask | (u128::from(plan.first.contains(byte as char)) << byte)
        });
        let ascii_word_mask = (0u8..=127).fold(0u128, |mask, byte| {
            mask | (u128::from(byte.is_ascii_alphanumeric() || byte == b'_') << byte)
        });
        let non_word_mask = !ascii_word_mask;
        let first_mask = Literal::u128_suffixed(first_mask);
        let non_word_mask = Literal::u128_suffixed(non_word_mask);
        if trailing {
            let ascii_only = matches!(
                plan.end_boundary,
                crate::ast::BoundaryKind::EcmaBoundary | crate::ast::BoundaryKind::AsciiWordEnd
            );
            let accept = if ascii_only {
                quote! { |_| true }
            } else {
                let end_boundary =
                    boundary_test(plan.end_boundary, &quote! { bytes }, &quote! { at + 1 }, rt);
                quote! { |at: usize| bytes[at + 1] < 0x80 || (#end_boundary) }
            };
            return quote! {
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    const FIRST: #rt::ByteClass = #rt::ByteClass::new(#first_mask, 0u128);
                    const NEXT: #rt::ByteClass = #rt::ByteClass::new(#non_word_mask, u128::MAX);
                    let mut count = 0usize;
                    let mut from = 0usize;
                    while let ::core::option::Option::Some(at) =
                        FIRST.find_adjacent_where(&NEXT, bytes, from, #accept)
                    {
                        count += 1;
                        from = at + 2;
                    }
                    if let ::core::option::Option::Some(&last) = bytes.last()
                        && last < 0x80
                        && (#first_mask >> last) & 1 != 0
                    {
                        count += 1;
                    }
                    count
                }
            };
        }
        let ascii_only = matches!(
            plan.start_boundary,
            crate::ast::BoundaryKind::EcmaBoundary | crate::ast::BoundaryKind::AsciiWordStart
        );
        let accept = if ascii_only {
            quote! { |_| true }
        } else {
            let start_boundary = boundary_test(
                plan.start_boundary,
                &quote! { bytes },
                &quote! { at + 1 },
                rt,
            );
            quote! { |at: usize| bytes[at] < 0x80 || (#start_boundary) }
        };
        return quote! {
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                const PREV: #rt::ByteClass = #rt::ByteClass::new(#non_word_mask, u128::MAX);
                const FIRST: #rt::ByteClass = #rt::ByteClass::new(#first_mask, 0u128);
                let mut count = usize::from(
                    bytes
                        .first()
                        .is_some_and(|&first| first < 0x80 && (#first_mask >> first) & 1 != 0),
                );
                let mut from = 0usize;
                while let ::core::option::Option::Some(at) =
                    PREV.find_adjacent_where(&FIRST, bytes, from, #accept)
                {
                    count += 1;
                    from = at + 2;
                }
                count
            }
        };
    }
    if let Some(min) = plan.ascii_class_min {
        let min = Literal::usize_unsuffixed(min as usize);
        let ranges = ascii_member_ranges(|byte| plan.first.contains(byte as char))
            .into_iter()
            .map(|(start, end)| quote! { (#start, #end) });
        let start_boundary = boundary_test(
            plan.start_boundary,
            &quote! { bytes },
            &quote! { start },
            rt,
        );
        let end_boundary = boundary_test(plan.end_boundary, &quote! { bytes }, &quote! { end }, rt);
        return quote! {
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                if bytes.len() < #min {
                    return 0;
                }
                static CLASS: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                let class = CLASS.get_or_init(|| #rt::RangeScanner::new(&[#(#ranges),*], false));
                #rt::count_ascii_boundary_class_runs(
                    bytes,
                    class,
                    #min,
                    (|bytes, start| #start_boundary) as fn(&[u8], usize) -> bool,
                    (|bytes, end| #end_boundary) as fn(&[u8], usize) -> bool,
                )
            }
        };
    }
    if plan.unicode_word_min.is_none()
        && plan.ascii_word_min.is_none()
        && let Some(setup) = ascii_word_class_run_table(&plan, rt)
    {
        let start_boundary = boundary_test(
            plan.start_boundary,
            &quote! { bytes },
            &quote! { start },
            rt,
        );
        let end_boundary = boundary_test(plan.end_boundary, &quote! { bytes }, &quote! { end }, rt);
        return quote! {
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #setup
                #rt::count_ascii_word_class_runs(
                    bytes,
                    &WORD_CLASS_RUN_TABLE,
                    [word, first, tail],
                    (|bytes, start| #start_boundary) as fn(&[u8], usize) -> bool,
                    (|bytes, end| #end_boundary) as fn(&[u8], usize) -> bool,
                )
            }
        };
    }
    if let Some(min) = plan.unicode_word_min {
        let min = Literal::usize_unsuffixed(min as usize);
        return quote! {
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #rt::count_unicode_word_runs(bytes, #min)
            }
        };
    }
    if let Some(min) = plan.ascii_word_min {
        let min = Literal::usize_unsuffixed(min as usize);
        let start_boundary = boundary_test(
            plan.start_boundary,
            &quote! { bytes },
            &quote! { start },
            rt,
        );
        let end_boundary = boundary_test(plan.end_boundary, &quote! { bytes }, &quote! { end }, rt);
        return quote! {
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                static FIRST: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                let first = FIRST.get_or_init(|| #rt::RangeScanner::new(
                    &[(b'0', b'9'), (b'A', b'Z'), (b'_', b'_'), (b'a', b'z')],
                    false,
                ));
                #rt::count_ascii_boundary_word_runs(
                    bytes,
                    first,
                    #min,
                    (|bytes, start| #start_boundary) as fn(&[u8], usize) -> bool,
                    (|bytes, end| #end_boundary) as fn(&[u8], usize) -> bool,
                )
            }
        };
    }
    let em = &mut *cx.emitter;
    let first = em.class_test(&plan.first, &quote! { character });
    let tail = em.class_test(&plan.tail, &quote! { character });
    let first_mask = (0u8..=127).fold(0u128, |mask, byte| {
        mask | (u128::from(plan.first.contains(byte as char)) << byte)
    });
    let first_mask = Literal::u128_suffixed(first_mask);
    let tail_mask = (0u8..=127).fold(0u128, |mask, byte| {
        mask | (u128::from(plan.tail.contains(byte as char)) << byte)
    });
    let tail_mask = Literal::u128_suffixed(tail_mask);
    let tail_all_word = plan.tail_all_word;
    let start_boundary = boundary_test(
        plan.start_boundary,
        &quote! { bytes },
        &quote! { start },
        rt,
    );
    let end_boundary = boundary_test(plan.end_boundary, &quote! { bytes }, &quote! { end }, rt);
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_boundary_class_runs(
                bytes,
                #first_mask,
                #tail_mask,
                #tail_all_word,
                (|character| #first) as fn(char) -> bool,
                (|character| #tail) as fn(char) -> bool,
                (|bytes, start| #start_boundary) as fn(&[u8], usize) -> bool,
                (|bytes, end| #end_boundary) as fn(&[u8], usize) -> bool,
            )
        }
    }
}

pub(super) fn lower_whitespace_numeric_trailer(
    plan: WhitespaceNumericTrailerCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let prefix = Literal::u8_unsuffixed(plan.prefix);
    let whitespace_mask = (0u8..=127).fold(0u128, |mask, byte| {
        mask | (u128::from(plan.whitespace.contains(byte as char)) << byte)
    });
    let whitespace_mask = Literal::u128_suffixed(whitespace_mask);
    let whitespace = em.class_test(&plan.whitespace, &quote! { character });
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_whitespace_numeric_trailers(
                bytes,
                #prefix,
                #whitespace_mask,
                |character| #whitespace,
            )
        }
    }
}

pub(super) fn lower_alternate_prefix_class_run(
    plan: AlternatePrefixClassRunCount,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let prefixes = plan
        .prefixes
        .iter()
        .map(|prefix| Literal::byte_string(prefix.as_bytes()));
    let finder_names = plan
        .prefixes
        .iter()
        .enumerate()
        .map(|(index, _)| format_ident!("ALTERNATE_PREFIX_CLASS_FINDER_{index}"))
        .collect::<Vec<_>>();
    let finder_declarations = finder_names.iter().map(|name| {
        quote! {
            static #name: #rt::OnceLock<#rt::Substring> = #rt::OnceLock::new();
        }
    });
    let finder_initializers =
        finder_names
            .iter()
            .zip(plan.prefixes.iter())
            .map(|(name, prefix)| {
                let prefix = Literal::byte_string(prefix.as_bytes());
                quote! { #name.get_or_init(|| #rt::Substring::new(#prefix)) }
            });
    let class_mask = (0u8..=127).fold(0u128, |mask, byte| {
        mask | (u128::from(plan.class.contains(byte as char)) << byte)
    });
    let class_mask = Literal::u128_suffixed(class_mask);
    quote! {
        static ALTERNATE_PREFIX_CLASS_PREFIXES: &[&[u8]] = &[#(#prefixes),*];
        #(#finder_declarations)*

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_alternate_prefix_class_runs(
                bytes,
                ALTERNATE_PREFIX_CLASS_PREFIXES,
                &[#(#finder_initializers),*],
                #class_mask,
            )
        }
    }
}

pub(super) fn lower_suffix_class_field(
    plan: SuffixClassFieldCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let prefix = Literal::byte_string(plan.prefix.as_bytes());
    let suffix = Literal::byte_string(plan.suffix.as_bytes());
    let suffix_finder = if plan
        .suffix
        .as_bytes()
        .windows(2)
        .all(|pair| pair[0] == pair[1])
    {
        quote! { #rt::Substring::new(#suffix) }
    } else {
        quote! { #rt::Substring::new_count_prefix(#suffix) }
    };
    let min_len = plan.prefix.len() + plan.suffix.len() + 1;
    let field_ascii_mask = (0u8..=127).fold(0u128, |mask, byte| {
        mask | (u128::from(plan.field.contains(byte as char)) << byte)
    });
    let ascii_mask = field_ascii_mask;
    let field_ascii_mask = Literal::u128_suffixed(field_ascii_mask);
    let field = em.class_test(&plan.field, &quote! { character });
    let count_body = quote! {
        #rt::count_suffix_class_fields(
            bytes,
            #prefix,
            #suffix,
            SUFFIX_CLASS_FIELD_FINDER.get_or_init(|| #suffix_finder),
            #field_ascii_mask,
            |character| #field,
        )
    };
    let has_prefix_search = plan.prefix.is_ascii() && !plan.prefix.is_empty();
    let short = emit_suffix_class_short_count(&plan, ascii_mask, &count_body, has_prefix_search);
    let prefix_presence = emit_suffix_class_prefix_presence(&plan, rt, short.is_some());
    let (prefix_helper, prefix_guard) = prefix_presence.unwrap_or_default();
    let (short_helper, short_dispatch, short_limit) = short.unwrap_or_default();
    let minimum_guard = (short_limit == 0 || min_len > short_limit).then(|| {
        quote! {
            if bytes.len() < #min_len {
                return 0;
            }
        }
    });
    quote! {
        static SUFFIX_CLASS_FIELD_FINDER: #rt::OnceLock<#rt::Substring> = #rt::OnceLock::new();
        #prefix_helper
        #short_helper

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #minimum_guard
            #short_dispatch
            #prefix_guard
            #count_body
        }
    }
}

pub(super) fn emit_suffix_class_short_count(
    plan: &SuffixClassFieldCount,
    ascii_mask: u128,
    count_body: &TokenStream,
    has_prefix_search: bool,
) -> Option<(TokenStream, TokenStream, usize)> {
    let suffix = Literal::byte_string(plan.suffix.as_bytes());
    let field_ascii_mask = Literal::u128_suffixed(ascii_mask);
    let short_context = (1..=16).contains(&ascii_mask.count_ones()).then(|| {
        quote! {
            if bytes.len() < 64 && !bytes.windows(#suffix.len() + 1).any(|candidate| {
                let byte = candidate[0];
                (byte >= 0x80 || (#field_ascii_mask >> byte) & 1 != 0)
                    && candidate[1..] == #suffix[..]
            }) {
                return 0;
            }
        }
    });
    let short_prefix = (has_prefix_search
        && (plan.prefix.len() >= 16 || (short_context.is_some() && plan.prefix.len() >= 8)))
        .then(|| {
            let prefix = Literal::byte_string(plan.prefix.as_bytes());
            let not_at_start =
                (plan.prefix.len() < 16).then(|| quote! { !bytes.starts_with(#prefix) && });
            quote! {
                if #not_at_start !suffix_class_prefix_present(bytes) {
                    return 0;
                }
            }
        });
    if short_context.is_none() && short_prefix.is_none() {
        return None;
    }
    let short_limit = if short_prefix.is_some() {
        128usize
    } else {
        64usize
    };
    let min_len = plan.prefix.len() + plan.suffix.len() + 1;
    Some((
        quote! {
            #[inline(never)]
            fn count_suffix_class_short(bytes: &[u8]) -> usize {
                if bytes.len() < #min_len {
                    return 0;
                }
                #short_prefix
                #short_context
                #count_body
            }
        },
        quote! {
            if bytes.len() < #short_limit {
                return count_suffix_class_short(bytes);
            }
        },
        short_limit,
    ))
}

pub(super) fn emit_suffix_class_prefix_presence(
    plan: &SuffixClassFieldCount,
    rt: &TokenStream,
    has_short_dispatch: bool,
) -> Option<(TokenStream, TokenStream)> {
    let prefix = Literal::byte_string(plan.prefix.as_bytes());
    let prefix_search = plan.prefix.as_bytes().first().filter(|_| plan.prefix.is_ascii()).map(|&first| {
        if plan.prefix.len() >= 8
            || (plan.prefix.len() >= 2
                && plan.prefix.as_bytes().windows(2).all(|pair| pair[0] == pair[1]))
        {
            quote! {
                static PREFIX: #rt::OnceLock<#rt::Substring> = #rt::OnceLock::new();
                PREFIX.get_or_init(|| #rt::Substring::new_count_prefix(#prefix)).contains(bytes, 0)
            }
        } else {
            quote! { #rt::contains_byte(bytes, 0, #first) }
        }
    })?;
    let prefix_helper = quote! {
        #[inline(never)]
        fn suffix_class_prefix_present(bytes: &[u8]) -> bool {
            #prefix_search
        }
    };
    let unicode =
        if plan.prefix.len() < 8 && plan.prefix.as_bytes().iter().any(u8::is_ascii_whitespace) {
            quote! { false }
        } else {
            quote! { bytes[0] >= 0x80 }
        };
    let long_input = if has_short_dispatch {
        quote! { true }
    } else {
        quote! { bytes.len() >= 64 }
    };
    let orphan = plan
        .prefix
        .as_bytes()
        .first()
        .zip(
            plan.suffix
                .as_bytes()
                .iter()
                .find(|byte| byte.is_ascii_alphanumeric())
                .or_else(|| plan.suffix.as_bytes().first())
                .filter(|byte| **byte > b' '),
        )
        .filter(|(first, last)| first != last)
        .map_or_else(
            || quote! { false },
            |(_, &last)| quote! { bytes[0] == #last },
        );
    let always_prefix_first =
        plan.prefix.len() >= 8 && plan.prefix.len() >= plan.suffix.len().saturating_mul(4);
    let prefix_guard = if always_prefix_first {
        quote! {
            if #long_input && !suffix_class_prefix_present(bytes) {
                return 0;
            }
        }
    } else {
        quote! {
            if #long_input && (#unicode || #orphan)
                && !suffix_class_prefix_present(bytes)
            {
                return 0;
            }
        }
    };
    Some((prefix_helper, prefix_guard))
}

pub(super) fn lower_fixed_label_field(
    plan: FixedLabelFieldCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let label = Literal::byte_string(plan.label.as_bytes());
    let whitespace = em.class_test(&plan.whitespace, &quote! { character });
    let field = em.class_test(&plan.field, &quote! { character });
    let ascii_mask = |cc: &CharClass| -> u128 {
        if !crate::emit::scan::class_ascii_membership_exact(cc) {
            return 0;
        }
        let mut mask = 0u128;
        for b in 0u8..128 {
            if cc.contains(b as char) {
                mask |= 1u128 << b;
            }
        }
        mask
    };
    let ws_ascii = Literal::u128_suffixed(ascii_mask(&plan.whitespace));
    let field_ascii = Literal::u128_suffixed(ascii_mask(&plan.field));
    quote! {
        static FIXED_LABEL_FIELD_FINDER: #rt::OnceLock<#rt::Substring> =
            #rt::OnceLock::new();

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_fixed_label_field(
                bytes,
                #label,
                &FIXED_LABEL_FIELD_FINDER,
                #ws_ascii,
                #field_ascii,
                |character| #whitespace,
                |character| #field,
            )
        }
    }
}

pub(super) fn lower_two_excluded_field(
    plan: TwoExcludedFieldCount,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let opener = Literal::byte_string(&plan.opener);
    let first_excluded = Literal::u8_unsuffixed(plan.first_excluded);
    let first_min = Literal::usize_unsuffixed(plan.first_min as usize);
    let middle = Literal::byte_string(&plan.middle);
    let second_excluded = Literal::u8_unsuffixed(plan.second_excluded);
    let second_min = Literal::usize_unsuffixed(plan.second_min as usize);
    let suffix = Literal::byte_string(&plan.suffix);
    quote! {
        static TWO_EXCLUDED_FIELD_FINDER: #rt::OnceLock<#rt::Substring> =
            #rt::OnceLock::new();

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_two_excluded_fields(
                bytes,
                #opener,
                #first_excluded,
                #first_min,
                #middle,
                #second_excluded,
                #second_min,
                #suffix,
                &TWO_EXCLUDED_FIELD_FINDER,
            )
        }
    }
}

pub(super) fn lower_fixed_word_record(
    plan: FixedWordRecordCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let opener = Literal::byte_string(&plan.opener);
    let first_prefix = Literal::byte_string(&plan.first_prefix);
    let middle = Literal::byte_string(&plan.middle);
    let whitespace = em.class_test(&plan.whitespace, &quote! { ch });
    let word = em.class_test(&plan.word, &quote! { ch });
    quote! {
        static FIXED_WORD_RECORD_FINDER: #rt::OnceLock<#rt::Substring> =
            #rt::OnceLock::new();

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_fixed_word_record(
                bytes,
                #opener,
                #first_prefix,
                #middle,
                &FIXED_WORD_RECORD_FINDER,
                |ch| #whitespace,
                |ch| #word,
            )
        }
    }
}

pub(super) fn lower_whitespace_separated_delimited_fields(
    plan: WhitespaceSeparatedDelimitedFieldsPlan,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let opener = Literal::u8_unsuffixed(plan.opener);
    let first_closer = Literal::u8_unsuffixed(plan.first_closer);
    let second_opener = Literal::u8_unsuffixed(plan.second_opener);
    let second_closer = Literal::u8_unsuffixed(plan.second_closer);
    let required_whitespace = Literal::u8_unsuffixed(plan.required_whitespace);
    let whitespace_ascii_mask = (0u8..0x80).fold(0u128, |mask, byte| {
        mask | (u128::from(plan.whitespace.contains(byte as char)) << byte)
    });
    let whitespace_ascii_mask = Literal::u128_suffixed(whitespace_ascii_mask);
    let whitespace = em.class_test(&plan.whitespace, &quote! { ch });
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_whitespace_separated_delimited_fields(
                bytes,
                #opener,
                #first_closer,
                #second_opener,
                #second_closer,
                #required_whitespace,
                #whitespace_ascii_mask,
                (|ch| #whitespace) as fn(char) -> bool,
            )
        }
    }
}

pub(super) fn lower_quoted_delimited(
    plan: QuotedDelimitedCountPlan,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let delimiter = Literal::u8_unsuffixed(plan.delimiter);
    let terminator = Literal::u8_unsuffixed(plan.terminator);
    let escape = plan.escape.map_or_else(
        || quote! { None },
        |escape| {
            let escape = Literal::u8_unsuffixed(escape);
            quote! { Some(#escape) }
        },
    );
    let escape_active = plan.escape_active;
    let plain_allows_terminator = plan.plain_allows_terminator;
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_quoted_delimited(
                bytes,
                #delimiter,
                #terminator,
                #escape,
                #escape_active,
                #plain_allows_terminator,
            )
        }
    }
}

pub(super) fn lower_fixed_route(
    plan: FixedRouteCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let opts = cx.opts;
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    if let Some(expanded) = &plan.expanded {
        let variants = expanded.iter().map(|variant| Literal::string(variant));
        return quote! {
            static FIXED_ROUTE_LITERALS: #rt::OnceLock<#rt::LiteralSet> =
                #rt::OnceLock::new();

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                FIXED_ROUTE_LITERALS
                    .get_or_init(|| #rt::LiteralSet::new(&[#(#variants),*], false))
                    .count(bytes)
            }
        };
    }
    if let Some(optional) = plan.optional {
        let mut greedy = plan.prefix.clone();
        greedy.push(optional as char);
        let greedy = Literal::string(&greedy);
        let prefix = Literal::string(&plan.prefix);
        let long_count = (optional.is_ascii_punctuation()
            && opts.heuristics
            && opts.semantic_profile.dialect == Dialect::Rust
            && !opts.bytes
            && !opts.right_to_left
            && opts.forced_backend.is_none()
            && opts.forced_operation.is_none())
        .then(|| {
            let needle = Literal::byte_string(plan.prefix.as_bytes());
            let prefix_len = Literal::usize_unsuffixed(plan.prefix.len());
            let optional = Literal::u8_unsuffixed(optional);
            let terminator = Literal::u8_unsuffixed(opts.line_terminator);
            quote! {
                if bytes.len() > 256 {
                    #[inline(never)]
                    fn count_optional_delimiter(bytes: &[u8]) -> usize {
                        static OPTIONAL_DELIMITER_FINDER: #rt::OnceLock<#rt::Substring> =
                            #rt::OnceLock::new();
                        #rt::count_fixed_routes(
                            bytes,
                            OPTIONAL_DELIMITER_FINDER.get_or_init(|| #rt::Substring::new(#needle)),
                            #prefix_len,
                            Some(#optional),
                            None,
                            None,
                            &[],
                            #terminator,
                        )
                    }
                    return count_optional_delimiter(bytes);
                }
            }
        });
        return quote! {
            static FIXED_ROUTE_LITERALS: #rt::OnceLock<#rt::LiteralSet> =
                #rt::OnceLock::new();

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #long_count
                FIXED_ROUTE_LITERALS
                    .get_or_init(|| #rt::LiteralSet::new(&[#greedy, #prefix], false))
                    .count(bytes)
            }
        };
    }
    let prefix = Literal::byte_string(plan.prefix.as_bytes());
    let prefix_len = Literal::usize_unsuffixed(plan.prefix.len());
    let optional_dot_tail = plan.optional_dot_tail.map_or_else(
        || quote! { None },
        |tail| {
            let opener = Literal::u8_unsuffixed(tail.opener);
            let excluded = tail.excluded.map_or_else(
                || quote! { None },
                |excluded| {
                    let excluded = Literal::u8_unsuffixed(excluded);
                    quote! { Some(#excluded) }
                },
            );
            quote! { Some((#opener, #excluded)) }
        },
    );
    let field = plan.field.map_or_else(
        || quote! { None },
        |class| {
            let mask = (0u8..0x80).fold(0u128, |mask, byte| {
                mask | (u128::from(class.contains(byte as char)) << byte)
            });
            let mask = Literal::u128_suffixed(mask);
            let test = em.class_test(&class, &quote! { character });
            quote! {
                Some((
                    #mask,
                    (|character| #test) as fn(char) -> bool,
                ))
            }
        },
    );
    let endings = plan.endings.iter().map(|ending| match ending {
        FixedRouteEnding::Literal(suffix) => {
            let suffix = Literal::byte_string(suffix.as_bytes());
            quote! { (0u8, #suffix as &[u8]) }
        }
        FixedRouteEnding::End => quote! { (1u8, b"" as &[u8]) },
        FixedRouteEnding::EndZ => quote! { (2u8, b"" as &[u8]) },
    });
    let terminator = Literal::u8_unsuffixed(opts.line_terminator);
    quote! {
        static FIXED_ROUTE_FINDER: #rt::OnceLock<#rt::Substring> =
            #rt::OnceLock::new();
        static FIXED_ROUTE_ENDINGS: &[(u8, &[u8])] = &[#(#endings),*];

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            let finder = FIXED_ROUTE_FINDER.get_or_init(|| {
                #rt::Substring::new(#prefix)
            });
            #rt::count_fixed_routes(
                bytes,
                finder,
                #prefix_len,
                None,
                #optional_dot_tail,
                #field,
                FIXED_ROUTE_ENDINGS,
                #terminator,
            )
        }
    }
}

pub(super) fn lower_nested_delimited(
    plan: NestedDelimitedCountPlan,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let opts = cx.opts;
    let rt = &cx.opts.runtime_path;
    let opener = Literal::u8_unsuffixed(plan.opener);
    let closer = Literal::u8_unsuffixed(plan.closer);
    let terminator = Literal::u8_unsuffixed(opts.line_terminator);
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_nested_delimited(bytes, #opener, #closer, #terminator)
        }
    }
}

pub(super) fn lower_delimited_word_list(
    plan: DelimitedWordListCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let opener = Literal::u8_unsuffixed(plan.opener);
    let separator = Literal::u8_unsuffixed(plan.separator);
    let closer = Literal::u8_unsuffixed(plan.closer);
    let ascii_mask = (0u8..=127).fold(0u128, |mask, byte| {
        mask | (u128::from(plan.word.contains(byte as char)) << byte)
    });
    let ascii_mask = Literal::u128_suffixed(ascii_mask);
    let word = em.class_test(&plan.word, &quote! { character });
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_delimited_word_lists(
                bytes,
                #opener,
                #separator,
                #closer,
                #ascii_mask,
                |character| #word,
            )
        }
    }
}

pub(super) fn emit_short_numeric_field_count(
    rt: &TokenStream,
    name: &Ident,
    mask: Literal,
    min: usize,
    max: usize,
    count: &TokenStream,
) -> TokenStream {
    let min = Literal::usize_unsuffixed(min);
    let max = Literal::usize_unsuffixed(max);
    quote! {
        if bytes.len() >= #min && bytes.len() <= #max {
            #[inline(never)]
            fn #name(bytes: &[u8]) -> usize {
                const NUMERIC_FIELD_LEADS: #rt::ByteClass =
                    #rt::ByteClass::new(#mask, u128::MAX);
                if NUMERIC_FIELD_LEADS.find(bytes, 0).is_none() {
                    return 0;
                }
                #count
            }
            return #name(bytes);
        }
    }
}

pub(super) fn emit_short_delimited_pair_probe(name: &Ident, pair: [u8; 2]) -> TokenStream {
    let first = Literal::u8_suffixed(pair[0]);
    let second = Literal::u8_suffixed(pair[1]);
    quote! {
        #[inline(never)]
        fn #name(bytes: &[u8]) -> bool {
            bytes.windows(2).any(|pair| pair[0] == #first && pair[1] == #second)
        }
    }
}

pub(super) fn lower_delimited_field(
    plan: DelimitedFieldCountPlan,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let short_guards = cx.opts.heuristics
        && cx.opts.semantic_profile.dialect == Dialect::Rust
        && !cx.opts.bytes
        && !cx.opts.right_to_left
        && cx.opts.forced_backend.is_none()
        && cx.opts.forced_operation.is_none();
    if cx.opts.heuristics
        && !cx.opts.bytes
        && !cx.opts.right_to_left
        && cx.opts.forced_backend.is_none()
        && cx.opts.forced_operation.is_none()
        && let [field] = plan.fields.as_slice()
        && let [separator] = plan.separators.as_slice()
        && matches!(field.unit, SingleUnit::Notone('\n'))
        && field.min == 0
        && field.max == INFINITE
        && plan.opener.len() == 1
        && plan.opener.as_bytes()[0].is_ascii_punctuation()
        && separator.len() == 1
        && separator.as_bytes()[0].is_ascii_punctuation()
    {
        let opener = Literal::u8_unsuffixed(plan.opener.as_bytes()[0]);
        let closer = Literal::u8_unsuffixed(separator.as_bytes()[0]);
        return quote! {
            #[inline(never)]
            fn count_greedy_line_pairs(bytes: &[u8]) -> usize {
                let mut from = 0usize;
                let mut count = 0usize;
                while let ::core::option::Option::Some(start) =
                    #rt::find_byte_set(bytes, from, &[#opener])
                {
                    let field_start = start + 1;
                    let line_end = #rt::scan_to(bytes, field_start, &[b'\n']);
                    if #rt::contains_byte(&bytes[..line_end], field_start, #closer) {
                        count += 1;
                    }
                    if line_end == bytes.len() {
                        break;
                    }
                    from = line_end + 1;
                }
                count
            }

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                if bytes.len() < 2 {
                    return 0;
                }
                count_greedy_line_pairs(bytes)
            }
        };
    }
    let em = &mut *cx.emitter;
    if let [field] = plan.fields.as_slice()
        && let [separator] = plan.separators.as_slice()
        && let SingleUnit::Notone(excluded) = field.unit
        && excluded.is_ascii()
        && field.min == 1
        && field.max == INFINITE
        && plan.opener.len() == 1
        && separator.len() == 1
        && separator.as_bytes()[0] == excluded as u8
    {
        let opener = Literal::u8_unsuffixed(plan.opener.as_bytes()[0]);
        let closer = Literal::u8_unsuffixed(separator.as_bytes()[0]);
        return quote! {
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #rt::count_nonempty_delimited(bytes, #opener, #closer)
            }
        };
    }
    let field_tokens = |field: &DelimitedFieldPlan| {
        let mask = (0u8..0x80).fold(0u128, |mask, byte| {
            let member = match &field.unit {
                SingleUnit::One(character) => *character == byte as char,
                SingleUnit::Notone(character) => *character != byte as char,
                SingleUnit::Set(class) => class.contains(byte as char),
            };
            mask | (u128::from(member) << byte)
        });
        let mask = Literal::u128_suffixed(mask);
        let min = Literal::usize_unsuffixed(field.min as usize);
        let max = if field.max == INFINITE {
            quote! { usize::MAX }
        } else {
            let max = Literal::usize_unsuffixed(field.max as usize);
            quote! { #max }
        };
        let test = em.unit_test(&field.unit, &quote! { character });
        quote! {
            #rt::DelimitedField {
                ascii_mask: #mask,
                min: #min,
                max: #max,
                predicate: (|character| #test) as fn(char) -> bool,
            }
        }
    };
    if plan.fields.len() == 2
        && plan.fields[0].max == INFINITE
        && plan.separators[0].len() >= 2
        && {
            let first = plan.separators[0].as_bytes()[0] as char;
            !match &plan.fields[0].unit {
                SingleUnit::One(character) => *character == first,
                SingleUnit::Notone(character) => *character != first,
                SingleUnit::Set(class) => class.contains(first),
            }
        }
    {
        let short_middle_pair = (short_guards
            && plan.fields[0].min > 0
            && plan.separators[0]
                .bytes()
                .all(|byte| byte.is_ascii_punctuation()))
        .then(|| {
            let pair = plan.separators[0].as_bytes();
            emit_short_delimited_pair_probe(
                &format_ident!("short_delimited_middle_present"),
                [pair[0], pair[1]],
            )
        });
        let short_middle_guard = short_middle_pair.is_some().then(|| {
            quote! {
                if bytes.len() <= 32 && !short_delimited_middle_present(bytes) {
                    return 0;
                }
            }
        });
        let opener = Literal::byte_string(plan.opener.as_bytes());
        let opener_len = Literal::usize_unsuffixed(plan.opener.len());
        let (probe_offset, probe) = plan
            .opener
            .bytes()
            .enumerate()
            .min_by_key(|(_, byte)| byte_rank(*byte))
            .expect("recognizer requires a nonempty opener");
        let probe = Literal::u8_unsuffixed(probe);
        let probe_offset = Literal::usize_unsuffixed(probe_offset);
        let middle = Literal::byte_string(plan.separators[0].as_bytes());
        let closer = Literal::byte_string(plan.separators[1].as_bytes());
        let first = field_tokens(&plan.fields[0]);
        let second = field_tokens(&plan.fields[1]);
        let min_len = Literal::usize_unsuffixed(
            plan.opener.len()
                + plan.separators.iter().map(String::len).sum::<usize>()
                + plan
                    .fields
                    .iter()
                    .map(|field| field.min as usize)
                    .sum::<usize>(),
        );
        return quote! {
            static DELIMITED_FIELD_FINDER: #rt::OnceLock<#rt::Substring> =
                #rt::OnceLock::new();

            #short_middle_pair

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                if bytes.len() < #min_len {
                    return 0;
                }
                #short_middle_guard
                let finder = DELIMITED_FIELD_FINDER.get_or_init(|| {
                    #rt::Substring::new(#opener)
                });
                #rt::count_two_delimited_fields(
                    bytes,
                    finder,
                    #opener_len,
                    #probe,
                    #probe_offset,
                    #first,
                    #middle,
                    #second,
                    #closer,
                )
            }
        };
    }
    let short_opener_pair = (short_guards
        && plan.fields.len() == 2
        && plan
            .fields
            .iter()
            .all(|field| field.min > 0 && field.max == INFINITE)
        && plan.opener.len() == 2
        && plan.opener.as_bytes()[0] == plan.opener.as_bytes()[1]
        && plan.opener.as_bytes()[0].is_ascii_punctuation())
    .then(|| {
        emit_short_delimited_pair_probe(
            &format_ident!("short_delimited_opener_present"),
            [plan.opener.as_bytes()[0], plan.opener.as_bytes()[1]],
        )
    });
    let short_opener_guard = short_opener_pair.is_some().then(|| {
        quote! {
            if bytes.len() <= 64 && !short_delimited_opener_present(bytes) {
                return 0;
            }
        }
    });
    let short_separator_pair = if short_guards
        && plan.opener.len() == 1
        && plan.opener.as_bytes()[0].is_ascii_punctuation()
        && plan.fields.len() >= 3
        && plan.fields[..2].iter().all(|field| {
            field.min == 1
                && field.max == 1
                && matches!(&field.unit, SingleUnit::Set(class)
                    if set_as_case_fold(class).is_some_and(|character| character.is_ascii_alphabetic()))
        }) {
        plan.separators.iter().find_map(|separator| {
            let [first, second] = separator.as_bytes() else {
                return None;
            };
            (first.is_ascii_punctuation() && second.is_ascii_punctuation()).then(|| {
                emit_short_delimited_pair_probe(
                    &format_ident!("short_delimited_separator_present"),
                    [*first, *second],
                )
            })
        })
    } else {
        None
    };
    let short_separator_guard = short_separator_pair.is_some().then(|| {
        quote! {
            if bytes.len() < 2 {
                return 0;
            }
            if bytes.len() <= 64 && !short_delimited_separator_present(bytes) {
                return 0;
            }
        }
    });
    let short_whitespace_marker = if short_guards
        && plan.fields.len() >= 3
        && plan.opener.len() == 1
        && plan.opener.as_bytes()[0].is_ascii_punctuation()
    {
        plan.fields
            .iter()
            .zip(&plan.separators)
            .find_map(|(field, separator)| {
                let SingleUnit::Set(class) = &field.unit else {
                    return None;
                };
                if field.min == 0
                    || class.negated
                    || class.has_ops()
                    || !matches!(class.items.as_slice(), [ClassItem::Builtin(Builtin::Space)])
                    || separator.len() < 4
                    || !separator.as_bytes()[0].is_ascii_alphabetic()
                    || !separator.as_bytes().last()?.is_ascii_alphabetic()
                    || !separator.contains(' ')
                    || !separator
                        .bytes()
                        .all(|byte| byte.is_ascii_alphabetic() || byte == b' ')
                {
                    return None;
                }
                let width = Literal::usize_unsuffixed(separator.len());
                let minimum = Literal::usize_unsuffixed(separator.len() + 1);
                let marker = Literal::byte_string(separator.as_bytes());
                Some((
                    quote! {
                        #[inline(never)]
                        fn short_whitespace_marker_present(bytes: &[u8]) -> bool {
                            bytes.windows(#width).enumerate().any(|(at, part)| {
                                part == #marker && at > 0 && {
                                    let before = #rt::prev_char_boundary(bytes, at);
                                    #rt::is_space(#rt::decode_char(bytes, before).0)
                                }
                            })
                        }
                    },
                    quote! {
                        if bytes.len() < #minimum {
                            return 0;
                        }
                        if bytes.len() <= 64 && !short_whitespace_marker_present(bytes) {
                            return 0;
                        }
                    },
                ))
            })
    } else {
        None
    };
    let (short_whitespace_probe, short_whitespace_guard) = short_whitespace_marker.unzip();
    let short_numeric_mask = if short_guards && plan.fields.len() >= 3 {
        plan.fields.iter().find_map(|field| {
            if field.min == 0 {
                return None;
            }
            let SingleUnit::Set(class) = &field.unit else {
                return None;
            };
            if class_matches_no_non_ascii(class) {
                return None;
            }
            let mask = (0u8..0x80).fold(0u128, |mask, byte| {
                mask | (u128::from(class.contains(byte as char)) << byte)
            });
            (mask == 0x03ff_u128 << b'0').then(|| Literal::u128_suffixed(mask))
        })
    } else {
        None
    };
    let opener = Literal::byte_string(plan.opener.as_bytes());
    let opener_len = Literal::usize_unsuffixed(plan.opener.len());
    let (probe_offset, probe) = plan
        .opener
        .bytes()
        .enumerate()
        .min_by_key(|(_, byte)| byte_rank(*byte))
        .expect("recognizer requires a nonempty opener");
    let probe = Literal::u8_unsuffixed(probe);
    let probe_offset = Literal::usize_unsuffixed(probe_offset);
    let fields = plan.fields.iter().map(field_tokens);
    let separators = plan.separators.iter().map(|separator| {
        let separator = Literal::byte_string(separator.as_bytes());
        quote! { #separator as &[u8] }
    });
    let count = quote! {
        let finder = DELIMITED_FIELD_FINDER.get_or_init(|| {
            #rt::Substring::new(#opener)
        });
        #rt::count_delimited_fields(
            bytes,
            finder,
            #opener_len,
            #probe,
            #probe_offset,
            DELIMITED_FIELDS,
            DELIMITED_FIELD_SEPARATORS,
        )
    };
    let short_numeric_guard = short_numeric_mask.map(|mask| {
        emit_short_numeric_field_count(
            rt,
            &format_ident!("count_short_delimited_numeric"),
            mask,
            16,
            64,
            &count,
        )
    });
    let min_len = Literal::usize_unsuffixed(
        plan.opener.len()
            + plan.separators.iter().map(String::len).sum::<usize>()
            + plan
                .fields
                .iter()
                .map(|field| field.min as usize)
                .sum::<usize>(),
    );
    quote! {
        static DELIMITED_FIELD_FINDER: #rt::OnceLock<#rt::Substring> =
            #rt::OnceLock::new();
        static DELIMITED_FIELDS: &[#rt::DelimitedField] = &[#(#fields),*];
        static DELIMITED_FIELD_SEPARATORS: &[&[u8]] = &[#(#separators),*];

        #short_opener_pair
        #short_separator_pair
        #short_whitespace_probe

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            if bytes.len() < #min_len {
                return 0;
            }
            #short_opener_guard
            #short_separator_guard
            #short_whitespace_guard
            #short_numeric_guard
            #count
        }
    }
}

pub(super) fn lower_paired_tag(
    plan: PairedTagCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let open_tags = plan.open_tags.iter().map(|tag| Literal::byte_string(tag));
    let close_tags = plan.close_tags.iter().map(|tag| Literal::byte_string(tag));
    let open_namespace = em.class_test(&plan.open_namespace, &quote! { ch });
    let close_namespace = em.class_test(&plan.close_namespace, &quote! { ch });
    let whitespace = em.class_test(&plan.whitespace, &quote! { ch });
    quote! {
        static PAIRED_TAG_OPEN_NAMES: &[&[u8]] = &[#(#open_tags),*];
        static PAIRED_TAG_CLOSE_NAMES: &[&[u8]] = &[#(#close_tags),*];

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_paired_tags(
                bytes,
                PAIRED_TAG_OPEN_NAMES,
                PAIRED_TAG_CLOSE_NAMES,
                |ch| #open_namespace,
                |ch| #close_namespace,
                |ch| #whitespace,
            )
        }
    }
}

pub(super) fn lower_markup_lazy_block(
    plan: MarkupLazyBlockCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let branch_names = (0..plan.branches.len())
        .map(|index| format_ident!("MARKUP_OPENER_BRANCH_{index}"))
        .collect::<Vec<_>>();
    let branches = plan
        .branches
        .iter()
        .zip(&branch_names)
        .map(|(branch, name)| {
            let pieces = branch.iter().map(|piece| match piece {
                MarkupOpenerPiecePlan::Literal(bytes) => {
                    let bytes = Literal::byte_string(bytes);
                    quote! { #rt::MarkupOpenerPiece::Literal(#bytes) }
                }
                MarkupOpenerPiecePlan::Whitespace { min } => {
                    let min = Literal::usize_unsuffixed(*min as usize);
                    quote! { #rt::MarkupOpenerPiece::Whitespace { min: #min } }
                }
            });
            quote! {
                static #name: &[#rt::MarkupOpenerPiece] = &[#(#pieces),*];
            }
        });
    let inner_open = Literal::byte_string(&plan.inner_open);
    let inner_close = Literal::byte_string(&plan.inner_close);
    let whitespace = em.class_test(&plan.whitespace, &quote! { ch });
    quote! {
        #(#branches)*
        static MARKUP_OPENER_BRANCHES: &[&[#rt::MarkupOpenerPiece]] =
            &[#(#branch_names),*];
        static MARKUP_INNER_CLOSE_FINDER: #rt::OnceLock<#rt::Substring> =
            #rt::OnceLock::new();

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_markup_lazy_blocks(
                bytes,
                MARKUP_OPENER_BRANCHES,
                #inner_open,
                #inner_close,
                &MARKUP_INNER_CLOSE_FINDER,
                |ch| #whitespace,
            )
        }
    }
}

pub(super) fn lower_markup_excluded_fields(
    plan: MarkupExcludedFieldsCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let opener = Literal::u8_unsuffixed(plan.opener);
    let first_excluded = Literal::byte_string(&plan.first_excluded);
    let first_min = Literal::usize_unsuffixed(plan.first_min as usize);
    let first_max = Literal::usize_unsuffixed(plan.first_max as usize);
    let separator = Literal::u8_unsuffixed(plan.separator);
    let inner_open = Literal::u8_unsuffixed(plan.inner_open);
    let inner_close = Literal::u8_unsuffixed(plan.inner_close);
    let second_excluded = Literal::byte_string(&plan.second_excluded);
    let second_min = Literal::usize_unsuffixed(plan.second_min as usize);
    let second_max = Literal::usize_unsuffixed(plan.second_max as usize);
    let final_open = Literal::u8_unsuffixed(plan.final_open);
    let whitespace = em.class_test(&plan.whitespace, &quote! { ch });
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_markup_excluded_fields(
                bytes,
                #opener,
                #first_excluded,
                #first_min,
                #first_max,
                #separator,
                #inner_open,
                #inner_close,
                #second_excluded,
                #second_min,
                #second_max,
                #final_open,
                |ch| #whitespace,
            )
        }
    }
}

pub(super) fn lower_folded_tag_attribute(
    plan: FoldedTagAttributeCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let tag_probe = plan.tag.bytes().find(u8::is_ascii_punctuation).map(|byte| {
        let byte = Literal::u8_unsuffixed(byte);
        quote! {
            if !#rt::contains_byte(bytes, 0, #byte) {
                return 0;
            }
        }
    });
    let tag = Literal::string(&plan.tag);
    let attribute = Literal::string(&plan.attribute);
    let terminator = Literal::u8_unsuffixed(plan.terminator);
    let quotes = plan
        .quotes
        .iter()
        .map(|quote| Literal::u8_unsuffixed(*quote));
    let boundary_bytes = quote! { bytes };
    let boundary_position = quote! { position };
    let tag_boundary = boundary_test(plan.tag_boundary, &boundary_bytes, &boundary_position, rt);
    let attribute_boundary = boundary_test(
        plan.attribute_boundary,
        &boundary_bytes,
        &boundary_position,
        rt,
    );
    let whitespace = em.class_test(&plan.whitespace, &quote! { ch });
    let unquoted = em.class_test(&plan.unquoted, &quote! { ch });
    quote! {
        static FOLDED_TAG_FINDER: #rt::OnceLock<#rt::CiFoldedLiteralSet> =
            #rt::OnceLock::new();
        static FOLDED_ATTRIBUTE_FINDER: #rt::OnceLock<#rt::CiFoldedLiteralSet> =
            #rt::OnceLock::new();

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #tag_probe
            #rt::count_folded_tag_attributes(
                bytes,
                FOLDED_TAG_FINDER.get_or_init(|| {
                    #rt::CiFoldedLiteralSet::new(&[#tag], false)
                }),
                FOLDED_ATTRIBUTE_FINDER.get_or_init(|| {
                    #rt::CiFoldedLiteralSet::new(&[#attribute], false)
                }),
                #terminator,
                &[#(#quotes),*],
                |bytes, position| #tag_boundary,
                |bytes, position| #attribute_boundary,
                |ch| #whitespace,
                |ch| #unquoted,
            )
        }
    }
}

pub(super) fn lower_required_inner_field(
    plan: RequiredInnerFieldCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let opener = Literal::byte_string(plan.opener.as_bytes());
    let inner = Literal::byte_string(plan.inner.as_bytes());
    let leading = em.class_test(&plan.leading, &quote! { ch });
    let left_run = em.class_test(&plan.left_run, &quote! { ch });
    let left_required = em.class_test(&plan.left_required, &quote! { ch });
    let right_run = em.class_test(&plan.right_run, &quote! { ch });
    let right_required = em.class_test(&plan.right_required, &quote! { ch });
    quote! {
        static REQUIRED_INNER_FINDER: #rt::OnceLock<#rt::Substring> =
            #rt::OnceLock::new();

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_required_inner_fields(
                bytes,
                #opener,
                #inner,
                &REQUIRED_INNER_FINDER,
                |ch| #leading,
                |ch| #left_run,
                |ch| #left_required,
                |ch| #right_run,
                |ch| #right_required,
            )
        }
    }
}

pub(super) fn lower_inner_assignment(
    plan: InnerAssignmentCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let left = em.unit_test(&plan.left, &quote! { ch });
    let right = em.unit_test(&plan.right, &quote! { ch });
    let unit_contains = |unit: &SingleUnit, character: char| match unit {
        SingleUnit::One(expected) => *expected == character,
        SingleUnit::Notone(excluded) => *excluded != character,
        SingleUnit::Set(class) => class.contains(character),
    };
    let opener_bytes = (0u8..=127)
        .filter(|&byte| plan.opener.contains(byte as char))
        .collect::<Vec<_>>();
    let opener_count = Literal::usize_unsuffixed(opener_bytes.len());
    let opener_bytes = opener_bytes
        .iter()
        .map(|byte| Literal::u8_unsuffixed(*byte));
    let left_ascii = (0u8..=127).fold(0u128, |mask, byte| {
        mask | (u128::from(unit_contains(&plan.left, byte as char)) << byte)
    });
    let right_ascii = (0u8..=127).fold(0u128, |mask, byte| {
        mask | (u128::from(unit_contains(&plan.right, byte as char)) << byte)
    });
    let separator = Literal::u8_unsuffixed(plan.separator);
    quote! {
        const ASSIGNMENT_LEFT: u128 = #left_ascii;
        const ASSIGNMENT_RIGHT: u128 = #right_ascii;
        const ASSIGNMENT_OPENERS: [u8; #opener_count] = [#(#opener_bytes),*];

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            let mut count = 0;
            let mut from = 0;
            while from < bytes.len() {
                let start = #rt::find_byte_set(bytes, from, &ASSIGNMENT_OPENERS)
                    .unwrap_or(bytes.len());
                if start == bytes.len() || start + 1 == bytes.len() {
                    break;
                }

                let mut separator = start + 1;
                let left_start = separator;
                while separator < bytes.len() {
                    let byte = bytes[separator];
                    if byte < 0x80 {
                        if (ASSIGNMENT_LEFT >> byte) & 1 == 0 {
                            break;
                        }
                        separator += 1;
                    } else {
                        let (ch, width) = #rt::decode_char(bytes, separator);
                        if !(#left) {
                            break;
                        }
                        separator += width;
                    }
                }
                if separator == left_start
                    || separator == bytes.len()
                    || bytes[separator] != #separator
                    || separator + 1 == bytes.len()
                {
                    from = start + 1;
                    continue;
                }

                let mut end = separator + 1;
                let body_start = end;
                while end < bytes.len() {
                    let byte = bytes[end];
                    if byte < 0x80 {
                        if (ASSIGNMENT_RIGHT >> byte) & 1 == 0 {
                            break;
                        }
                        end += 1;
                    } else {
                        let (ch, width) = #rt::decode_char(bytes, end);
                        if !(#right) {
                            break;
                        }
                        end += width;
                    }
                }
                if end == body_start {
                    from = start + 1;
                    continue;
                }
                count += 1;
                from = end;
            }
            count
        }
    }
}

pub(super) fn lower_delimiter_line(
    plan: DelimiterLineCount,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let separator = Literal::u8_unsuffixed(plan.separator);
    let terminator = Literal::u8_unsuffixed(plan.terminator);
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_delimiter_lines(bytes, #separator, #terminator)
        }
    }
}

pub(super) fn lower_required_class_delimited(
    plan: RequiredClassDelimitedCount,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let delimiter = Literal::u8_unsuffixed(plan.delimiter);
    let required_leads = plan
        .required_leads
        .iter()
        .map(|byte| Literal::u8_unsuffixed(*byte));
    let ranges = plan.first.items.iter().map(|item| {
        let ClassItem::Range(lo, hi) = item else {
            unreachable!("the recognizer accepts only finite ranges")
        };
        let lo = Literal::character(*lo);
        let hi = Literal::character(*hi);
        quote! { (#lo, #hi) }
    });
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_required_class_delimited(
                bytes,
                #delimiter,
                &[#(#ranges),*],
                &[#(#required_leads),*],
            )
        }
    }
}

pub(super) fn lower_mixed_gap_alternation(
    plan: MixedGapAlternationCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let memo_decl = cx.memo_decl;
    let entry_arg = cx.entry_arg;
    let em = &mut *cx.emitter;
    if let Some(stable_branches) = &plan.stable_branches {
        let anchors = stable_branches.iter().map(|branch| {
            let anchor = if branch.len() > 1 {
                branch.last()
            } else {
                branch.first()
            };
            let Some(MixedGapPrefix::Literal(anchor)) = anchor else {
                unreachable!("stable mixed-gap branches end with a literal")
            };
            Literal::byte_string(anchor.as_bytes())
        });
        let branches = stable_branches.iter().map(|branch| {
            let anchor_piece = Literal::usize_unsuffixed(if branch.len() > 1 {
                branch.len() - 1
            } else {
                0
            });
            let pieces = branch.iter().map(|piece| match piece {
                MixedGapPrefix::Literal(literal) => {
                    let literal = Literal::byte_string(literal.as_bytes());
                    quote! { #rt::FixedFieldPiece::Literal(#literal) }
                }
                MixedGapPrefix::Run(unit) => {
                    let ascii_mask = (0u8..=127).fold(0u128, |mask, byte| {
                        let matches = match unit {
                            SingleUnit::One(expected) => *expected == byte as char,
                            SingleUnit::Notone(excluded) => *excluded != byte as char,
                            SingleUnit::Set(class) => class.contains(byte as char),
                        };
                        mask | (u128::from(matches) << byte)
                    });
                    let ascii_mask = Literal::u128_suffixed(ascii_mask);
                    let test = em.unit_test(unit, &quote! { character });
                    quote! {
                        #rt::FixedFieldPiece::Run {
                            ascii_mask: #ascii_mask,
                            ascii_only: false,
                            min: 0,
                            max: usize::MAX,
                            predicate: (|character| #test) as fn(char) -> bool,
                        }
                    }
                }
            });
            quote! {
                #rt::FixedFieldBranch {
                    pieces: &[#(#pieces),*],
                    anchor_piece: #anchor_piece,
                }
            }
        });
        return quote! {
            static MIXED_GAP_FINDERS: #rt::OnceLock<::std::vec::Vec<#rt::Substring>> =
                #rt::OnceLock::new();
            static MIXED_GAP_BRANCHES: &[#rt::FixedFieldBranch] =
                &[#(#branches),*];

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                let finders = MIXED_GAP_FINDERS.get_or_init(|| {
                    ::std::vec![#(#rt::Substring::new(#anchors)),*]
                });
                #rt::count_merged_fixed_field_sequences(
                    bytes,
                    finders,
                    MIXED_GAP_BRANCHES,
                )
            }
        };
    }
    let needles = plan
        .candidates
        .iter()
        .map(|candidate| Literal::string(&candidate.needle));
    let recover = plan
        .candidates
        .iter()
        .enumerate()
        .map(|(index, candidate)| {
            let index = Literal::usize_unsuffixed(index);
            let steps = candidate.prefix.iter().rev().map(|part| match part {
                MixedGapPrefix::Literal(literal) => {
                    let literal = Literal::byte_string(literal.as_bytes());
                    quote! {
                        if at < #literal.len()
                            || &bytes[at - #literal.len()..at] != #literal
                        {
                            return ::core::option::Option::None;
                        }
                        at -= #literal.len();
                    }
                }
                MixedGapPrefix::Run(unit) => {
                    let test = em.unit_test(unit, &quote! { ch });
                    quote! {
                        while at > from {
                            let previous = #rt::prev_char_boundary(bytes, at);
                            let (ch, _) = #rt::decode_char(bytes, previous);
                            if !(#test) {
                                break;
                            }
                            at = previous;
                        }
                    }
                }
            });
            quote! {
                #index => (|| {
                    let mut at = raw_start;
                    #(#steps)*
                    ::core::option::Option::Some(at)
                })(),
            }
        });
    quote! {
        static MIXED_BRANCH_NEEDLES: #rt::OnceLock<#rt::LiteralSet> =
            #rt::OnceLock::new();

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            let needles = MIXED_BRANCH_NEEDLES.get_or_init(|| {
                #rt::LiteralSet::new(&[#(#needles),*], false)
            });
            #memo_decl
            let mut count = 0;
            let mut from = 0;
            while let ::core::option::Option::Some((raw_start, _, pattern)) =
                needles.find_pattern(bytes, from)
            {
                let candidate_start = match pattern {
                    #(#recover)*
                    _ => ::core::option::Option::None,
                };
                let ::core::option::Option::Some(start) = candidate_start else {
                    from = raw_start + #rt::decode_char(bytes, raw_start).1;
                    continue;
                };
                let mut caps: Caps = [::core::option::Option::None; NCAPS];
                if let ::core::option::Option::Some(end) =
                    (#entry_arg)(bytes, &mut caps, start)
                {
                    count += 1;
                    from = end;
                } else {
                    from = raw_start + #rt::decode_char(bytes, raw_start).1;
                }
            }
            count
        }
    }
}

pub(super) fn lower_modified_keyword(
    plan: ModifiedKeywordCount,
    span_module: Option<&Ident>,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let memo_decl = cx.memo_decl;
    let entry_arg = cx.entry_arg;
    // Confirming a candidate is the one thing this family cannot do itself.
    // A span-only matcher already exposes the span it would report, and
    // without one the confirmation has to re-enter the primary route -- which
    // is exactly why that second shape is not portable across a reroute.
    let modified_keyword_verify = span_module.map_or_else(
        || {
            quote! {{
                #memo_decl
                let mut caps: Caps = [::core::option::Option::None; NCAPS];
                (#entry_arg)(bytes, &mut caps, match_start)
                    .map(|end| (match_start, end))
            }}
        },
        |span_module| quote! { #span_module::run_from(bytes, match_start) },
    );
    let em = &mut *cx.emitter;
    let keyword_values = plan.keywords.iter().map(|keyword| Literal::string(keyword));
    let keyword_bytes = plan.keywords.iter().map(|keyword| {
        let keyword = Literal::byte_string(keyword.as_bytes());
        quote! {
            if keyword_end.is_none() && bytes[start..].starts_with(#keyword) {
                keyword_end = ::core::option::Option::Some(start + #keyword.len());
            }
        }
    });
    let at_modifier_boundary = boundary_test(
        plan.start_boundary,
        &quote! { bytes },
        &quote! { candidate_modifier_start },
        rt,
    );
    let modifiers = plan.modifiers.iter().map(|modifier| {
        let modifier = Literal::byte_string(modifier.as_bytes());
        quote! {
            if modifier_start.is_none()
                && separator_start >= #modifier.len()
                && &bytes[separator_start - #modifier.len()..separator_start] == #modifier
            {
                let candidate_modifier_start = separator_start - #modifier.len();
                if #at_modifier_boundary {
                    modifier_start =
                        ::core::option::Option::Some(candidate_modifier_start);
                }
            }
        }
    });
    let prefix_separator = em.unit_test(&plan.prefix_separator, &quote! { ch });
    let suffix_separator = em.unit_test(&plan.suffix_separator, &quote! { ch });
    let identifier_first = em.class_test(&plan.identifier_first, &quote! { ch });
    let identifier_rest = em.unit_test(&plan.identifier_rest, &quote! { ch });
    let at_keyword_boundary = boundary_test(
        plan.keyword_boundary,
        &quote! { bytes },
        &quote! { start },
        rt,
    );
    let at_start_boundary = boundary_test(
        plan.start_boundary,
        &quote! { bytes },
        &quote! { modifier_start },
        rt,
    );
    quote! {
        static DECLARATION_KEYWORDS: #rt::OnceLock<#rt::LiteralSet> =
            #rt::OnceLock::new();

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            let keywords = DECLARATION_KEYWORDS.get_or_init(|| {
                #rt::LiteralSet::new(&[#(#keyword_values),*], false)
            });
            let mut count = 0;
            let mut from = 0;
            while let ::core::option::Option::Some((start, _, _)) =
                keywords.find_pattern(bytes, from)
            {
                if !(#at_keyword_boundary) {
                    from = start + #rt::decode_char(bytes, start).1;
                    continue;
                }
                let mut keyword_end = ::core::option::Option::None;
                #(#keyword_bytes)*
                let ::core::option::Option::Some(mut pos) = keyword_end else {
                    from = start + #rt::decode_char(bytes, start).1;
                    continue;
                };
                let separator_start = pos;
                while pos < bytes.len() {
                    let (ch, clen) = #rt::decode_char(bytes, pos);
                    if !(#suffix_separator) {
                        break;
                    }
                    pos += clen;
                }
                if pos == separator_start || pos >= bytes.len() {
                    from = start + #rt::decode_char(bytes, start).1;
                    continue;
                }
                let (ch, clen) = #rt::decode_char(bytes, pos);
                if !(#identifier_first) {
                    from = start + #rt::decode_char(bytes, start).1;
                    continue;
                }
                pos += clen;
                while pos < bytes.len() {
                    let (ch, clen) = #rt::decode_char(bytes, pos);
                    if !(#identifier_rest) {
                        break;
                    }
                    pos += clen;
                }

                let mut prefix_end = start;
                let mut leftmost_start = ::core::option::Option::None;
                loop {
                    let modifier_start = prefix_end;
                    if #at_start_boundary {
                        leftmost_start = ::core::option::Option::Some(modifier_start);
                    }
                    let mut separator_start = prefix_end;
                    while separator_start > 0 {
                        let previous = #rt::prev_char_boundary(bytes, separator_start);
                        let (ch, _) = #rt::decode_char(bytes, previous);
                        if !(#prefix_separator) {
                            break;
                        }
                        separator_start = previous;
                    }
                    if separator_start == prefix_end {
                        break;
                    }
                    let mut modifier_start = ::core::option::Option::None;
                    #(#modifiers)*
                    let ::core::option::Option::Some(previous) = modifier_start else {
                        break;
                    };
                    prefix_end = previous;
                }
                let ::core::option::Option::Some(match_start) = leftmost_start else {
                    from = start + #rt::decode_char(bytes, start).1;
                    continue;
                };
                if let ::core::option::Option::Some((exact_start, exact_end)) =
                    #modified_keyword_verify
                    && exact_start == match_start
                {
                    count += 1;
                    from = exact_end;
                } else {
                    from = start + #rt::decode_char(bytes, start).1;
                }
            }
            count
        }
    }
}

pub(super) fn lower_prefix_any_end(
    plan: PrefixAnyEndCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let opts = cx.opts;
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let first = Literal::byte_string(plan.first.as_bytes());
    let first_len = Literal::usize_unsuffixed(plan.first.len());
    let marker = (opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && opts.forced_for(RegexOperation::Count).is_none()
        && matches!(plan.anchor, AnchorKind::End | AnchorKind::EndZ))
    .then(|| {
        plan.prefix.windows(2).find_map(|pieces| {
            let (PrefixAnyPiece::Run { unit, min, .. }, PrefixAnyPiece::Literal(literal)) =
                (&pieces[0], &pieces[1])
            else {
                return None;
            };
            (*min > 0 && literal.is_ascii()).then_some((unit, literal))
        })
    })
    .flatten();
    let (marker_helper, marker_guard) = if let Some((unit, literal)) = marker {
        let unit = em.unit_test(unit, &quote! { marker_ch });
        let first_byte = Literal::u8_unsuffixed(literal.as_bytes()[0]);
        let literal = Literal::byte_string(literal.as_bytes());
        (
            quote! {
                #[inline(never)]
                fn end_marker_possible(bytes: &[u8]) -> bool {
                    let mut from = 0;
                    while let ::core::option::Option::Some(marker) =
                        #rt::find_byte_set(bytes, from, &[#first_byte])
                    {
                        if marker > 0 && bytes[marker..].starts_with(#literal) {
                            let previous = #rt::prev_char_boundary(bytes, marker);
                            let (marker_ch, _) = #rt::decode_char(bytes, previous);
                            if #unit {
                                return true;
                            }
                        }
                        from = marker + 1;
                    }
                    false
                }
            },
            quote! {
                if !end_marker_possible(bytes) {
                    return 0;
                }
            },
        )
    } else {
        (TokenStream::new(), TokenStream::new())
    };
    let prefix = plan
        .prefix
        .iter()
        .map(|piece| match piece {
            PrefixAnyPiece::Literal(literal) => {
                let len = Literal::usize_unsuffixed(literal.len());
                let literal = Literal::byte_string(literal.as_bytes());
                quote! {
                    if valid
                        && bytes
                            .get(prefix_end..)
                            .is_some_and(|tail| tail.starts_with(#literal))
                    {
                        prefix_end += #len;
                    } else {
                        valid = false;
                    }
                }
            }
            PrefixAnyPiece::Unit(unit) => {
                let unit = em.unit_test(unit, &quote! { prefix_ch });
                quote! {
                    if valid && prefix_end < bytes.len() {
                        let (prefix_ch, width) = #rt::decode_char(bytes, prefix_end);
                        if #unit {
                            prefix_end += width;
                        } else {
                            valid = false;
                        }
                    } else {
                        valid = false;
                    }
                }
            }
            PrefixAnyPiece::Run { unit, min, max } => {
                let unit = em.unit_test(unit, &quote! { prefix_ch });
                let min = Literal::u32_unsuffixed(*min);
                let max = Literal::u32_unsuffixed(*max);
                quote! {
                    if valid {
                        let mut consumed = 0u32;
                        while consumed < #max && prefix_end < bytes.len() {
                            let (prefix_ch, width) = #rt::decode_char(bytes, prefix_end);
                            if !(#unit) {
                                break;
                            }
                            prefix_end += width;
                            consumed += 1;
                        }
                        if consumed < #min {
                            valid = false;
                        }
                    }
                }
            }
        })
        .collect::<Vec<_>>();
    let tail = em.unit_test(&plan.tail, &quote! { ch });
    let count = match &plan.anchor {
        AnchorKind::End | AnchorKind::EndZ => {
            let anchor_end = match &plan.anchor {
                AnchorKind::End => quote! { bytes.len() },
                AnchorKind::EndZ => {
                    let terminator = Literal::u8_unsuffixed(opts.line_terminator);
                    quote! {
                        if bytes.last() == ::core::option::Option::Some(&#terminator) {
                            bytes.len() - 1
                        } else {
                            bytes.len()
                        }
                    }
                }
                _ => unreachable!(),
            };
            let tail_floor_init = match &plan.tail {
                SingleUnit::Set(class)
                    if class.negated && class.items.is_empty() && !class.has_ops() =>
                {
                    quote! { let tail_floor = 0usize; }
                }
                SingleUnit::Notone(excluded) if excluded.is_ascii() => {
                    let excluded = Literal::u8_unsuffixed(*excluded as u8);
                    quote! {
                        let tail_floor = #rt::last_byte_from(bytes, 0, #excluded)
                            .filter(|&at| at < anchor_end)
                            .map_or(0, |at| at + 1);
                    }
                }
                _ => quote! {
                    let mut tail_floor = anchor_end;
                    while tail_floor > 0 {
                        let previous = #rt::prev_pos(bytes, tail_floor, true);
                        let (ch, _) = #rt::decode_char(bytes, previous);
                        if !(#tail) {
                            break;
                        }
                        tail_floor = previous;
                    }
                },
            };
            if prefix.is_empty() {
                quote! {
                    let ::core::option::Option::Some(first_start) = finder.find(bytes, 0) else {
                        return 0;
                    };
                    let anchor_end = #anchor_end;
                    #tail_floor_init
                    let first_end = first_start + #first_len;
                    if first_end >= tail_floor && first_end <= anchor_end {
                        return 1;
                    }
                    #rt::count_prefix_any_end_fields(
                        bytes,
                        finder,
                        first_start,
                        #first_len,
                        tail_floor,
                        anchor_end,
                        |_bytes, prefix_end| ::core::option::Option::Some(prefix_end),
                    )
                }
            } else {
                quote! {
                    let ::core::option::Option::Some(first_start) = finder.find(bytes, 0) else {
                        return 0;
                    };
                    let anchor_end = #anchor_end;
                    #tail_floor_init
                    #rt::count_prefix_any_end_fields(
                        bytes,
                        finder,
                        first_start,
                        #first_len,
                        tail_floor,
                        anchor_end,
                        |bytes, mut prefix_end| {
                            let mut valid = true;
                            #(#prefix)*
                            valid.then_some(prefix_end)
                        },
                    )
                }
            }
        }
        AnchorKind::EndZAny(set) => {
            let set = char_slice(set);
            quote! {
                let mut from = 0usize;
                let mut last_end = ::core::option::Option::None;
                while let ::core::option::Option::Some(start) = finder.find(bytes, from) {
                    let mut prefix_end = start + #first_len;
                    let mut valid = true;
                    #(#prefix)*
                    if valid {
                        last_end = ::core::option::Option::Some(prefix_end);
                    }
                    from = start + 1;
                }
                let ::core::option::Option::Some(mut tail_end) = last_end else {
                    return 0;
                };
                while tail_end < bytes.len() {
                    let (ch, width) = #rt::decode_char(bytes, tail_end);
                    if !(#tail) {
                        return usize::from(#rt::is_end_z_any(bytes, tail_end, #set));
                    }
                    tail_end += width;
                }
                usize::from(#rt::is_end_z_any(bytes, tail_end, #set))
            }
        }
        _ => unreachable!("recognizer accepts only end anchors"),
    };
    quote! {
        static PREFIX_ANY_END: #rt::OnceLock<#rt::Substring> = #rt::OnceLock::new();
        #marker_helper

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #marker_guard
            let finder = PREFIX_ANY_END.get_or_init(|| #rt::Substring::new(#first));
            #count
        }
    }
}

pub(super) fn emit_dfa_literal_chain_count(root: &Node, opts: &EmitContext) -> Option<TokenStream> {
    if !opts.heuristics || opts.right_to_left || opts.bytes {
        return None;
    }
    let plan = greedy_any_literal_chain_count(root, opts.line_terminator)?;
    let count = emit_greedy_any_literal_chain_count(plan, opts);
    let rt = &opts.runtime_path;
    Some(quote! {
        #count
        #[inline]
        pub fn run_is_match(bytes: &[u8], from: usize) -> bool {
            #rt::dfa_is_match(&f_tables(), bytes, from, TERMINATOR)
        }
    })
}

pub(super) fn emit_greedy_any_literal_chain_count(
    plan: GreedyAnyLiteralChainCount,
    opts: &EmitContext,
) -> TokenStream {
    let rt = &opts.runtime_path;
    let first_bytes = plan.literals[0].as_bytes();
    let first_len = first_bytes.len();
    let minimum = plan.literals.iter().map(String::len).sum::<usize>()
        + plan.nonempty_gaps.iter().filter(|&&b| b).count()
        + usize::from(plan.nonempty_tail)
        + usize::from(plan.prefix_unit.is_some());
    let prefix_check = plan.prefix_unit.as_ref().map(|unit| {
        let em = Emitter::new(rt.clone(), Dir::Forward, 1);
        let ascii_mask = (0u8..=127).fold(0u128, |mask, byte| {
            let character = byte as char;
            let matches = match unit {
                SingleUnit::One(expected) => character == *expected,
                SingleUnit::Notone(excluded) => character != *excluded,
                SingleUnit::Set(class) => class.contains(character),
            };
            mask | (u128::from(matches) << byte)
        });
        let ascii_mask = Literal::u128_suffixed(ascii_mask);
        let pred = em.unit_test(unit, &quote! { ch });
        quote! {
            if first == 0 {
                from = 1;
                continue;
            }
            let prev_byte = bytes[first - 1];
            let prev_ok = if prev_byte < 0x80 {
                (#ascii_mask >> prev_byte) & 1 != 0
            } else {
                let prev = #rt::prev_char_boundary(bytes, first);
                let (ch, _) = #rt::decode_char(bytes, prev);
                #pred
            };
            if !prev_ok {
                from = first + 1;
                continue;
            }
        }
    });
    let mut multi_needles = Vec::new();
    let mut finder_indices = Vec::with_capacity(plan.literals.len());
    for literal in &plan.literals {
        let bytes = literal.as_bytes();
        if bytes.len() == 1 {
            finder_indices.push(None);
        } else {
            let idx = multi_needles.len();
            multi_needles.push(Literal::byte_string(bytes));
            finder_indices.push(Some(idx));
        }
    }
    let multi_count = multi_needles.len();
    let finders_def = if multi_count > 0 {
        quote! {
            static GREEDY_CHAIN_FINDERS: #rt::OnceLock<[#rt::Substring; #multi_count]> =
                #rt::OnceLock::new();
        }
    } else {
        TokenStream::new()
    };
    let finders_init = if multi_count > 0 {
        quote! {
            let finders = GREEDY_CHAIN_FINDERS.get_or_init(|| [
                #(#rt::Substring::new(#multi_needles)),*
            ]);
        }
    } else {
        TokenStream::new()
    };
    let first_scan = if let Some(idx) = finder_indices[0] {
        quote! { finders[#idx].find(bytes, from) }
    } else {
        let byte = Literal::u8_unsuffixed(first_bytes[0]);
        quote! { #rt::find_byte_set(bytes, from, &[#byte]) }
    };
    let matched = if plan.nonempty_tail {
        quote! { matched && at < line_end }
    } else {
        quote! { matched }
    };
    let line_end = plan.terminator.map_or_else(
        || quote! { bytes.len() },
        |terminator| {
            quote! {
                #rt::find_byte_set(bytes, first, &[#terminator]).unwrap_or(bytes.len())
            }
        },
    );
    let steps = plan.literals[1..]
        .iter()
        .zip(&finder_indices[1..])
        .zip(&plan.nonempty_gaps)
        .map(|((literal, finder_idx), &nonempty)| {
            let gap = if nonempty {
                quote! {
                    if at >= line_end {
                        matched = false;
                        break;
                    }
                    at += #rt::decode_char(bytes, at).1;
                }
            } else {
                TokenStream::new()
            };
            let length = literal.len();
            let search = if let Some(idx) = finder_idx {
                quote! { finders[#idx].find(&bytes[..line_end], at) }
            } else {
                let byte = Literal::u8_unsuffixed(literal.as_bytes()[0]);
                quote! { #rt::find_byte_set(&bytes[..line_end], at, &[#byte]) }
            };
            quote! {
                #gap
                let ::core::option::Option::Some(found) = #search else {
                    matched = false;
                    break;
                };
                at = found + #length;
            }
        });
    quote! {
        #finders_def

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            if bytes.len() < #minimum {
                return 0;
            }
            #finders_init
            let mut count = 0usize;
            let mut from = 0usize;
            while let ::core::option::Option::Some(first) = #first_scan {
                #prefix_check
                let line_end = #line_end;
                let mut at = first + #first_len;
                let mut matched = true;
                loop {
                    #(#steps)*
                    break;
                }
                count += usize::from(#matched);
                if line_end == bytes.len() {
                    break;
                }
                from = line_end + 1;
            }
            count
        }
    }
}

pub(super) fn emit_greedy_any_literal_count(
    plan: GreedyAnyLiteralCount,
    opts: &EmitContext,
) -> TokenStream {
    let rt = &opts.runtime_path;
    let literal = Literal::byte_string(plan.literal.as_bytes());
    let count = if let Some(terminator) = plan.terminator {
        let literal_len = Literal::usize_unsuffixed(plan.literal.len());
        let terminator = Literal::u8_unsuffixed(terminator);
        quote! {
            let mut count = 0usize;
            let mut from = 0usize;
            while let ::core::option::Option::Some(found) = finder.find(bytes, from) {
                count += 1;
                let after = found + #literal_len;
                let ::core::option::Option::Some(line_end) =
                    #rt::find_byte_set(bytes, after, &[#terminator])
                else {
                    break;
                };
                from = line_end + 1;
            }
            count
        }
    } else {
        quote! { usize::from(finder.find(bytes, 0).is_some()) }
    };
    quote! {
        static GREEDY_ANY_LITERAL_FINDER: #rt::OnceLock<#rt::Substring> =
            #rt::OnceLock::new();

        #[inline]
        pub fn run_is_match(bytes: &[u8], from: usize) -> bool {
            if bytes.get(from..).is_some_and(|rest| rest.starts_with(#literal)) {
                return true;
            }
            GREEDY_ANY_LITERAL_FINDER
                .get_or_init(|| #rt::Substring::new(#literal))
                .find(bytes, from)
                .is_some()
        }

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            if bytes.len() < #literal.len() {
                return 0;
            }
            let finder = GREEDY_ANY_LITERAL_FINDER
                .get_or_init(|| #rt::Substring::new(#literal));
            #count
        }
    }
}

pub(super) fn lower_nullable_greedy_suffix(
    plan: NullableGreedySuffixCount,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let suffix = Literal::u8_unsuffixed(plan.suffix);
    let body = if let Some(terminator) = plan.terminator {
        let terminator = Literal::u8_unsuffixed(terminator);
        quote! {
            let mut count = 1usize;
            let mut from = 0usize;
            loop {
                let end = #rt::find_byte_set(bytes, from, &[#terminator])
                    .unwrap_or(bytes.len());
                let tail_start = #rt::last_byte_from(&bytes[..end], from, #suffix)
                    .map_or(from, |last| last + 1);
                count += nullable_tail_chars(&bytes[tail_start..end]);
                if end == bytes.len() {
                    return count;
                }
                count += 1;
                from = end + 1;
            }
        }
    } else {
        quote! {
            let tail_start = #rt::last_byte_from(bytes, 0, #suffix)
                .map_or(0, |last| last + 1);
            nullable_tail_chars(&bytes[tail_start..]) + 1
        }
    };
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            let nullable_tail_chars = |tail: &[u8]| {
                tail.iter().filter(|&&byte| byte & 0xc0 != 0x80).count()
            };
            #body
        }
    }
}

pub(super) fn lower_guarded_nullable_greedy_suffix(
    plan: GuardedNullableGreedySuffixCount,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let suffix = Literal::u8_unsuffixed(match &plan.segment {
        UnitFallbackSuffixSegment::Ascii(segment) => segment.suffix,
        UnitFallbackSuffixSegment::Unicode(segment) => segment.suffix,
    });
    let guard = boundary_test(
        plan.start_boundary,
        &quote! { bytes },
        &quote! { word_guard_start },
        rt,
    );
    let (support, setup, segment_end, separator_width) = match plan.segment {
        UnitFallbackSuffixSegment::Ascii(segment) => {
            let end = if let Some(terminator) = segment.terminator {
                let terminator = Literal::u8_unsuffixed(terminator);
                quote! {
                    #rt::find_byte_set(bytes, from, &[#terminator]).unwrap_or(bytes.len())
                }
            } else {
                quote! { bytes.len() }
            };
            (quote! {}, quote! {}, end, quote! { 1 })
        }
        UnitFallbackSuffixSegment::Unicode(segment) => {
            let terminator = segment.terminator.to_string();
            let width = Literal::usize_unsuffixed(terminator.len());
            let terminator = Literal::byte_string(terminator.as_bytes());
            (
                quote! {
                    static UNICODE_WORD_SUFFIX_SEGMENTS: #rt::OnceLock<#rt::Substring> =
                        #rt::OnceLock::new();
                },
                quote! {
                    let unicode_word_segment_finder = if #rt::is_ascii(bytes) {
                        ::core::option::Option::None
                    } else {
                        ::core::option::Option::Some(
                            UNICODE_WORD_SUFFIX_SEGMENTS
                                .get_or_init(|| #rt::Substring::new(#terminator))
                        )
                    };
                },
                quote! {
                    unicode_word_segment_finder.map_or(bytes.len(), |finder| {
                        finder.find(bytes, from).unwrap_or(bytes.len())
                    })
                },
                quote! { #width },
            )
        }
    };
    quote! {
        #support

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #setup
            let word_nullable_tail_chars = |tail: &[u8]| {
                tail.iter().filter(|&&byte| byte & 0xc0 != 0x80).count()
            };
            let mut count = 1usize;
            let mut from = 0usize;
            loop {
                let word_segment_end = #segment_end;
                let tail_start =
                    #rt::last_byte_from(&bytes[..word_segment_end], from, #suffix)
                        .map_or(from, |last| {
                            let mut word_guard_start = from;
                            while word_guard_start <= last && !(#guard) {
                                word_guard_start +=
                                    #rt::decode_char(bytes, word_guard_start).1;
                            }
                            if word_guard_start <= last {
                                count += word_nullable_tail_chars(
                                    &bytes[from..word_guard_start],
                                );
                                last + 1
                            } else {
                                from
                            }
                        });
                // Each greedy span cancels the empty match at its end.
                count += word_nullable_tail_chars(&bytes[tail_start..word_segment_end]);
                if word_segment_end == bytes.len() {
                    return count;
                }
                count += 1;
                from = word_segment_end + #separator_width;
            }
        }
    }
}

pub(super) fn lower_unicode_nullable_greedy_suffix(
    plan: UnicodeNullableGreedySuffixCount,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let suffix = Literal::u8_unsuffixed(plan.suffix);
    let terminator = plan.terminator.to_string();
    let terminator_len = Literal::usize_unsuffixed(terminator.len());
    let terminator = Literal::byte_string(terminator.as_bytes());
    quote! {
        static UNICODE_SUFFIX_SEGMENTS: #rt::OnceLock<#rt::Substring> =
            #rt::OnceLock::new();

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            if #rt::is_ascii(bytes) {
                let tail_start = #rt::last_byte_from(bytes, 0, #suffix)
                    .map_or(0, |last| last + 1);
                return bytes.len() - tail_start + 1;
            }
            let finder = UNICODE_SUFFIX_SEGMENTS
                .get_or_init(|| #rt::Substring::new(#terminator));
            let unicode_suffix_tail_chars = |tail: &[u8]| {
                tail.iter().filter(|&&byte| byte & 0xc0 != 0x80).count()
            };
            let mut count = 1usize;
            let mut from = 0usize;
            loop {
                let end = finder.find(bytes, from).unwrap_or(bytes.len());
                let tail_start = #rt::last_byte_from(&bytes[..end], from, #suffix)
                    .map_or(from, |last| last + 1);
                count += unicode_suffix_tail_chars(&bytes[tail_start..end]);
                if end == bytes.len() {
                    return count;
                }
                count += 1;
                from = end + #terminator_len;
            }
        }
    }
}

pub(super) fn lower_unit_fallback_greedy_suffix(
    plan: UnitFallbackGreedySuffixCount,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let segment = match plan.segment {
        UnitGreedySuffixSegment::Delimited(segment) => segment,
        UnitGreedySuffixSegment::Class { unit, suffix, min } => {
            return lower_class_greedy_suffix(
                unit,
                suffix,
                min,
                plan.start_boundary,
                Some(plan.fallback),
                plan.optional,
                cx,
            );
        }
    };
    let rt = &cx.opts.runtime_path;
    let suffix = Literal::u8_unsuffixed(match &segment {
        UnitFallbackSuffixSegment::Ascii(segment) => segment.suffix,
        UnitFallbackSuffixSegment::Unicode(segment) => segment.suffix,
    });
    let fallback = cx.emitter.unit_test(&plan.fallback, &quote! { ch });
    let optional = plan.optional;
    let (greedy_jump, guarded_jump) = match plan.start_boundary {
        None => (
            quote! {
                if let ::core::option::Option::Some(last) =
                    #rt::last_byte_from(&bytes[..suffix_segment_end], from, #suffix)
                {
                    count += 1;
                    from = last + 1;
                    suppress_empty = true;
                }
            },
            quote! {},
        ),
        Some(boundary) => {
            let guard = boundary_test(boundary, &quote! { bytes }, &quote! { from }, rt);
            (
                quote! {
                    let guarded_suffix_end =
                        #rt::last_byte_from(&bytes[..suffix_segment_end], from, #suffix)
                            .map(|last| last + 1);
                },
                quote! {
                    if let ::core::option::Option::Some(end) = guarded_suffix_end
                        && from < end
                        && #guard
                    {
                        count += 1;
                        from = end;
                        suppress_empty = true;
                        continue;
                    }
                },
            )
        }
    };
    let (support, setup, segment_end, separator_width, required_guard) = match segment {
        UnitFallbackSuffixSegment::Ascii(segment) => {
            let end = if let Some(terminator) = segment.terminator {
                let terminator = Literal::u8_unsuffixed(terminator);
                quote! {
                    #rt::find_byte_set(bytes, from, &[#terminator]).unwrap_or(bytes.len())
                }
            } else {
                quote! { bytes.len() }
            };
            (
                quote! {},
                quote! {},
                end,
                quote! { usize::from(suffix_segment_end < bytes.len()) },
                if matches!(
                    plan.start_boundary,
                    Some(BoundaryKind::NonBoundary | BoundaryKind::NonEcmaBoundary)
                ) {
                    cx.required_count_guard.clone()
                } else {
                    quote! {}
                },
            )
        }
        UnitFallbackSuffixSegment::Unicode(segment) => {
            let terminator = segment.terminator.to_string();
            let width = Literal::usize_unsuffixed(terminator.len());
            let terminator = Literal::byte_string(terminator.as_bytes());
            (
                quote! {
                    static UNICODE_UNIT_SUFFIX_SEGMENTS: #rt::OnceLock<#rt::Substring> =
                        #rt::OnceLock::new();
                },
                quote! {
                    let unicode_segment_finder = if #rt::is_ascii(bytes) {
                        ::core::option::Option::None
                    } else {
                        ::core::option::Option::Some(
                            UNICODE_UNIT_SUFFIX_SEGMENTS
                                .get_or_init(|| #rt::Substring::new(#terminator))
                        )
                    };
                },
                quote! {
                    unicode_segment_finder.map_or(bytes.len(), |finder| {
                        finder.find(bytes, from).unwrap_or(bytes.len())
                    })
                },
                quote! {
                    if suffix_segment_end < bytes.len() { #width } else { 0 }
                },
                cx.required_count_guard.clone(),
            )
        }
    };
    quote! {
        #support

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #required_guard
            #setup
            let mut count = 0usize;
            let mut from = 0usize;
            let mut suppress_empty = false;
            while from < bytes.len() {
                let suffix_segment_end = #segment_end;
                #greedy_jump
                let tail_end = suffix_segment_end
                    + #separator_width;
                while from < tail_end {
                    #guarded_jump
                    let (ch, width) = #rt::decode_char(bytes, from);
                    if #fallback {
                        count += 1;
                        suppress_empty = true;
                    } else {
                        if #optional && !suppress_empty {
                            count += 1;
                        }
                        suppress_empty = false;
                    }
                    from += width;
                }
            }
            count + usize::from(#optional && !suppress_empty)
        }
    }
}

pub(super) fn lower_greedy_class_segment(
    plan: GreedyClassSegmentCount,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let required_guard = &cx.required_count_guard;
    let read = cx.emitter.read_char(&quote! { class_segment_from });
    let prefix_mask = Literal::u128_suffixed((0u8..=127).fold(0u128, |mask, byte| {
        mask | (u128::from(plan.prefix.contains(char::from(byte))) << byte)
    }));
    let prefix = cx
        .emitter
        .unit_test(&SingleUnit::Set(plan.prefix), &quote! { ch });
    let required = cx.emitter.unit_test(&plan.required, &quote! { ch });
    let first = cx.emitter.unit_test(&plan.first, &quote! { ch });
    let marker = Literal::character(plan.marker);
    let min = Literal::u32_unsuffixed(plan.min);
    if !crate::reduce::unit_to_class(&plan.required).contains(plan.marker) {
        let rt = &cx.opts.runtime_path;
        let marker_width = Literal::usize_unsuffixed(plan.marker.len_utf8());
        let (setup, find_marker) = if plan.marker.is_ascii() {
            let marker = Literal::u8_unsuffixed(plan.marker as u8);
            (quote! {}, quote! { #rt::scan_to(bytes, from, &[#marker]) })
        } else {
            let needle = Literal::byte_string(&literal_needle(false, &plan.marker.to_string()));
            (
                quote! {
                    static SEGMENT_MARKER: #rt::OnceLock<#rt::Substring> = #rt::OnceLock::new();
                    let marker = SEGMENT_MARKER.get_or_init(|| #rt::Substring::new(#needle));
                },
                quote! { marker.find(bytes, from).unwrap_or(bytes.len()) },
            )
        };
        // A marker cannot belong to Q, so the bounded backward Q checks
        // cannot overlap across candidates. A successful candidate skips P.
        return quote! {
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #required_guard
                #setup
                let mut count = 0usize;
                let mut from = 0usize;
                while from < bytes.len() {
                    let marker_at = #find_marker;
                    if marker_at == bytes.len() {
                        break;
                    }
                    let after_marker = marker_at + #marker_width;
                    from = after_marker;
                    if marker_at < #min as usize || after_marker == bytes.len() {
                        continue;
                    }
                    let (ch, clen) = #rt::decode_char(bytes, after_marker);
                    if !(#first) {
                        continue;
                    }
                    let mut before_marker = marker_at;
                    let mut remaining = #min;
                    while remaining > 0 && before_marker > 0 {
                        before_marker = #rt::prev_char_boundary(bytes, before_marker);
                        let (ch, _) = #rt::decode_char(bytes, before_marker);
                        if !(#required) {
                            break;
                        }
                        remaining -= 1;
                    }
                    if remaining != 0 {
                        continue;
                    }
                    count += 1;
                    let mut class_segment_from = after_marker + clen;
                    while class_segment_from < bytes.len() {
                        let byte = bytes[class_segment_from];
                        if byte < 128 {
                            if (#prefix_mask >> byte) & 1 == 0 {
                                break;
                            }
                            class_segment_from += 1;
                        } else {
                            #read
                            if !(#prefix) {
                                break;
                            }
                            class_segment_from += clen;
                        }
                    }
                    from = class_segment_from;
                }
                count
            }
        };
    }
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #required_guard
            let mut count = 0usize;
            let mut class_segment_from = 0usize;
            let mut segment_matched = false;
            let mut required_run = 0u32;
            let mut previous_marker = false;
            while class_segment_from < bytes.len() {
                #read
                if #prefix {
                    if !segment_matched {
                        if previous_marker && #first {
                            segment_matched = true;
                        }
                        previous_marker = ch == #marker && required_run >= #min;
                        if #required {
                            required_run += u32::from(required_run < #min);
                        } else {
                            required_run = 0;
                        }
                    }
                } else {
                    count += usize::from(segment_matched);
                    segment_matched = false;
                    required_run = 0;
                    previous_marker = false;
                }
                class_segment_from += clen;
            }
            count + usize::from(segment_matched)
        }
    }
}

pub(super) fn lower_class_greedy_suffix(
    unit: SingleUnit,
    suffix: u8,
    min: u32,
    start_boundary: Option<BoundaryKind>,
    fallback: Option<SingleUnit>,
    optional: bool,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let always_empty = fallback.is_none();
    let absent_suffix = if always_empty {
        let suffix = Literal::u8_unsuffixed(suffix);
        quote! {
            if #rt::last_byte_from(bytes, 0, #suffix).is_none() {
                return bytes.iter().filter(|&&byte| byte & 0xc0 != 0x80).count() + 1;
            }
        }
    } else {
        quote! {}
    };
    let suffix = Literal::character(char::from(suffix));
    let first_unit = cx.emitter.unit_test(&unit, &quote! { ch });
    let unit = cx.emitter.unit_test(&unit, &quote! { segment_ch });
    let fallback = fallback.map_or_else(
        || quote! { false },
        |fallback| cx.emitter.unit_test(&fallback, &quote! { ch }),
    );
    let count_fallback = quote! {
        if #fallback {
            count += 1;
            suppress_empty = true;
        } else {
            if #optional && !suppress_empty {
                count += 1;
            }
            suppress_empty = false;
        }
    };
    let guard = start_boundary.map_or_else(
        || quote! { true },
        |boundary| boundary_test(boundary, &quote! { bytes }, &quote! { from }, rt),
    );
    let required_guard = if always_empty {
        quote! {}
    } else {
        cx.required_count_guard.clone()
    };
    let (
        first_suffix,
        suffix_init,
        suffix_observe,
        minimum_setup,
        minimum_observe,
        minimum_walk,
        suffix_match,
        minimum_jump,
        minimum_step,
    ) = if min == 0 {
        (
            quote! { ch == #suffix && #guard },
            quote! { (ch == #suffix).then_some(segment_from) },
            quote! {
                unit_suffix_end = ::core::option::Option::Some(
                    segment_from + segment_width,
                );
            },
            quote! {},
            quote! {},
            quote! {},
            quote! {
                if let ::core::option::Option::Some(end) = unit_suffix_end
                    && from < end
                    && #guard
            },
            quote! {},
            quote! {},
        )
    } else {
        let min = Literal::u32_unsuffixed(min);
        (
            quote! { false },
            quote! { (ch == #suffix).then_some((segment_from, 0usize)) },
            quote! {
                unit_suffix_end = ::core::option::Option::Some(
                    (segment_from + segment_width, unit_scalar_count),
                );
            },
            quote! { let mut unit_scalar_count = 1usize; },
            quote! { unit_scalar_count += 1; },
            quote! { let mut consumed_scalars = 0usize; },
            quote! {
                if let ::core::option::Option::Some((end, suffix_scalars)) =
                    unit_suffix_end
                    && from < end
                    && suffix_scalars
                        .checked_sub(consumed_scalars)
                        .is_some_and(|remaining| remaining >= #min)
                    && #guard
            },
            quote! { consumed_scalars = suffix_scalars + 1; },
            quote! { consumed_scalars += 1; },
        )
    };
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #required_guard
            #absent_suffix
            let mut count = 0usize;
            let mut from = 0usize;
            let mut suppress_empty = false;
            while from < bytes.len() {
                let (ch, width) = #rt::decode_char(bytes, from);
                if !(#first_unit) {
                    if #first_suffix {
                        count += 1;
                        suppress_empty = true;
                    } else {
                        #count_fallback
                    }
                    from += width;
                    continue;
                }
                let mut segment_from = from + width;
                #minimum_setup
                let mut unit_suffix_end = #suffix_init;
                let tail_end = loop {
                    if segment_from == bytes.len() {
                        break segment_from;
                    }
                    let (segment_ch, segment_width) = #rt::decode_char(bytes, segment_from);
                    if segment_ch == #suffix {
                        #suffix_observe
                    }
                    if !(#unit) {
                        break segment_from + segment_width;
                    }
                    segment_from += segment_width;
                    #minimum_observe
                };
                #minimum_walk
                while from < tail_end {
                    #suffix_match {
                        count += 1;
                        from = end;
                        #minimum_jump
                        suppress_empty = true;
                        continue;
                    }
                    let (ch, width) = #rt::decode_char(bytes, from);
                    #count_fallback
                    from += width;
                    #minimum_step
                }
            }
            count + usize::from(#optional && !suppress_empty)
        }
    }
}

pub(super) fn lower_prefix_suffix_class_alternation(
    plan: PrefixSuffixClassAlternationCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let candidate_offset = Literal::usize_unsuffixed(plan.candidate_offset);
    let candidate_count = plan.candidate_bytes.len();
    let probes = (plan.candidate_offset == 0)
        .then(|| prefix_suffix_class_probes(&plan))
        .flatten();
    let probe_static = probes.map_or_else(
        || quote! {},
        |(probes, class, ascii, high)| {
            let probes = probes.iter().map(|&(offset, byte)| {
                let offset = Literal::usize_unsuffixed(offset);
                let byte = Literal::u8_unsuffixed(byte);
                quote! { (#offset, #byte) }
            });
            let class = Literal::usize_unsuffixed(class);
            let ascii = Literal::u128_unsuffixed(ascii);
            quote! {
                static PREFIX_SUFFIX_CLASS_PROBES: #rt::ClassProbeScanner =
                    #rt::ClassProbeScanner::new([#(#probes),*], #class, #ascii, #high, ::core::option::Option::None);
            }
        },
    );
    // Dense candidates step through tiers: the byte search, then the probe
    // search when the branches fix enough bytes, then a scalar loop for a
    // single candidate byte.
    let scalar = (plan.candidate_offset == 0)
        .then(|| plan.candidate_bytes.first().copied())
        .flatten()
        .filter(|_| plan.candidate_bytes.len() == 1);
    let probe_tier = u8::from(probes.is_some());
    let last_tier = probe_tier + u8::from(scalar.is_some());
    let (candidate_state, candidate_next, candidate_observe) = if last_tier > 0 {
        let probe_next = if probes.is_some() && scalar.is_some() {
            quote! {
                if candidate_tier == 1 {
                    PREFIX_SUFFIX_CLASS_PROBES.find(bytes, from)
                } else
            }
        } else {
            quote! {}
        };
        let scalar_next = scalar.map_or_else(
            || quote! { PREFIX_SUFFIX_CLASS_PROBES.find(bytes, from) },
            |byte| {
                let byte = Literal::u8_unsuffixed(byte);
                quote! {
                    {
                        while from < bytes.len() && bytes[from] != #byte {
                            from += 1;
                        }
                        (from < bytes.len()).then_some(from)
                    }
                }
            },
        );
        let last_tier = Literal::u8_unsuffixed(last_tier);
        (
            quote! {
                let mut candidate_tier = 0u8;
                let mut previous_candidate:
                    ::core::option::Option<usize> = ::core::option::Option::None;
            },
            quote! {
                if candidate_tier == 0 {
                    #rt::find_byte_set(bytes, from, &PREFIX_SUFFIX_CLASS_CANDIDATES)
                } else #probe_next {
                    #scalar_next
                }
            },
            quote! {
                if candidate_tier < #last_tier
                    && previous_candidate
                        .is_some_and(|previous| start.saturating_sub(previous) <= 64)
                {
                    candidate_tier += 1;
                }
                previous_candidate = ::core::option::Option::Some(start);
            },
        )
    } else {
        (
            quote! {},
            quote! {
                #rt::find_byte_set(
                    bytes,
                    from.saturating_add(#candidate_offset),
                    &PREFIX_SUFFIX_CLASS_CANDIDATES,
                )
                .map(|candidate| candidate - #candidate_offset)
            },
            quote! {},
        )
    };
    let candidate_bytes = plan.candidate_bytes.iter();
    // A failed start whose prefix matched cannot be followed by a match
    // before the next candidate byte inside that prefix.
    let skips = plan
        .branches
        .iter()
        .map(|branch| {
            if plan.candidate_offset != 0 {
                return 1;
            }
            let prefix = branch.prefix.as_bytes();
            (1..prefix.len())
                .find(|&at| plan.candidate_bytes.contains(&prefix[at]))
                .unwrap_or(prefix.len())
        })
        .collect::<Vec<_>>();
    let skipping = skips.iter().any(|&skip| skip > 1);
    let validators = plan.branches.iter().zip(&skips).map(|(branch, &skip)| {
        let skip = (skip > 1).then(|| {
            let skip = Literal::usize_unsuffixed(skip);
            quote! { skip = skip.max(#skip); }
        });
        let prefix_len = Literal::usize_unsuffixed(branch.prefix.len());
        let prefix = Literal::byte_string(branch.prefix.as_bytes());
        let final_unit = em.unit_test(&branch.final_unit, &quote! { final_ch });
        let suffixes = branch.suffixes.iter().map(|suffix| {
            let suffix_len = Literal::usize_unsuffixed(suffix.len());
            let suffix = Literal::byte_string(suffix.as_bytes());
            quote! {
                if branch_end.is_none()
                    && bytes
                        .get(prefix_end..)
                        .is_some_and(|tail| tail.starts_with(#suffix))
                {
                    let suffix_end = prefix_end + #suffix_len;
                    if let ::core::option::Option::Some(&final_byte) =
                        bytes.get(suffix_end)
                    {
                        let final_ch = final_byte as char;
                        if #final_unit {
                            branch_end =
                                ::core::option::Option::Some(suffix_end + 1);
                        }
                    }
                }
            }
        });
        quote! {
            if matched_end.is_none()
                && bytes
                    .get(start..)
                    .is_some_and(|tail| tail.starts_with(#prefix))
            {
                let prefix_end = start + #prefix_len;
                let mut branch_end = ::core::option::Option::None;
                #(#suffixes)*
                if let ::core::option::Option::Some(end) = branch_end {
                    matched_end = ::core::option::Option::Some(end);
                }
                #skip
            }
        }
    });
    let (skip_state, skip) = if skipping {
        (quote! { let mut skip = 1usize; }, quote! { skip })
    } else {
        (quote! {}, quote! { 1 })
    };
    quote! {
        static PREFIX_SUFFIX_CLASS_CANDIDATES: [u8; #candidate_count] =
            [#(#candidate_bytes),*];
        #probe_static

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            let mut count = 0usize;
            let mut from = 0usize;
            #candidate_state
            while let ::core::option::Option::Some(start) = { #candidate_next } {
                #candidate_observe
                let mut matched_end = ::core::option::Option::None;
                #skip_state
                #(#validators)*
                if let ::core::option::Option::Some(end) = matched_end {
                    count += 1;
                    from = end;
                } else {
                    from = start + #skip;
                }
            }
            count
        }
    }
}

#[expect(
    clippy::type_complexity,
    reason = "this private tuple bundles the dependent components of one generated plan or scanner"
)]
/// The probe search for a prefix, suffix, and class alternation: two bytes
/// that every alternative fixes, and the class of bytes that the alternatives
/// allow at the last offset they all cover. That offset holds the final class
/// of the shortest alternatives, which tells a match from a repeated literal.
pub(super) fn prefix_suffix_class_probes(
    plan: &PrefixSuffixClassAlternationCount,
) -> Option<([(usize, u8); 2], usize, u128, bool)> {
    let mut alternatives = Vec::new();
    for branch in &plan.branches {
        let last = match &branch.final_unit {
            SingleUnit::One(character) if character.is_ascii() => 1u128 << u32::from(*character),
            SingleUnit::Set(class) => ascii_class_mask(class)?,
            _ => return None,
        };
        for suffix in &branch.suffixes {
            let mut word = branch.prefix.as_bytes().to_vec();
            word.extend_from_slice(suffix.as_bytes());
            alternatives.push((word, last));
        }
    }
    let span = alternatives.iter().map(|(word, _)| word.len() + 1).min()?;
    if span < 2 {
        return None;
    }
    let sets = (0..span)
        .map(|offset| {
            alternatives
                .iter()
                .fold((0u128, false), |(ascii, high), (word, last)| {
                    match word.get(offset) {
                        Some(&byte) if byte.is_ascii() => (ascii | 1 << byte, high),
                        Some(_) => (ascii, true),
                        None => (ascii | last, high),
                    }
                })
        })
        .collect::<Vec<_>>();
    let class = span - 1;
    let fixed = |offset: usize| {
        let (ascii, high) = sets[offset];
        (!high && ascii.is_power_of_two()).then(|| (offset, ascii.trailing_zeros() as u8))
    };
    let mut singles = (0..class).filter_map(fixed);
    let first = singles.next().or_else(|| fixed(class))?;
    let last = singles.next_back().unwrap_or(first);
    let (ascii, high) = sets[class];
    Some(([first, last], class, ascii, high))
}

pub(super) fn lower_mixed_opener_atom(
    plan: MixedOpenerAtomCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let ascii_count = plan.ascii.len();
    let ascii = plan.ascii.iter().map(|byte| Literal::u8_unsuffixed(*byte));
    let ascii_match = plan.ascii.iter().map(|byte| Literal::u8_unsuffixed(*byte));
    let unicode_lead_count = plan.unicode_leads.len();
    let unicode_leads = plan
        .unicode_leads
        .iter()
        .map(|byte| Literal::u8_unsuffixed(*byte));
    let unicode = plan.unicode.iter().map(|literal| {
        let len = Literal::usize_unsuffixed(literal.len());
        let literal = Literal::byte_string(literal.as_bytes());
        quote! {
            if opener_end.is_none()
                && bytes
                    .get(start..)
                    .is_some_and(|tail| tail.starts_with(#literal))
            {
                opener_end = ::core::option::Option::Some(start + #len);
            }
        }
    });
    let follower = em.unit_test(&plan.follower, &quote! { ch });
    quote! {
        static MIXED_OPENER_ASCII: [u8; #ascii_count] = [#(#ascii),*];
        static MIXED_OPENER_UNICODE_LEADS: [u8; #unicode_lead_count] =
            [#(#unicode_leads),*];

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            let mut count = 0usize;
            let mut from = 0usize;
            let mut next_ascii =
                #rt::find_byte_set(bytes, 0, &MIXED_OPENER_ASCII);
            let mut next_unicode =
                #rt::find_byte_set(bytes, 0, &MIXED_OPENER_UNICODE_LEADS);
            loop {
                let start = match (next_ascii, next_unicode) {
                    (::core::option::Option::Some(ascii), ::core::option::Option::Some(unicode)) =>
                        ascii.min(unicode),
                    (::core::option::Option::Some(ascii), ::core::option::Option::None) => ascii,
                    (::core::option::Option::None, ::core::option::Option::Some(unicode)) =>
                        unicode,
                    (::core::option::Option::None, ::core::option::Option::None) => break,
                };
                let byte = bytes[start];
                let mut opener_end = if ::core::matches!(byte, #(#ascii_match)|*) {
                    ::core::option::Option::Some(start + 1)
                } else {
                    ::core::option::Option::None
                };
                #(#unicode)*
                let ::core::option::Option::Some(end) = opener_end else {
                    from = start + 1;
                    if next_ascii.is_some_and(|candidate| candidate < from) {
                        next_ascii = #rt::find_byte_set(bytes, from, &MIXED_OPENER_ASCII);
                    }
                    if next_unicode.is_some_and(|candidate| candidate < from) {
                        next_unicode =
                            #rt::find_byte_set(bytes, from, &MIXED_OPENER_UNICODE_LEADS);
                    }
                    continue;
                };
                if end < bytes.len() {
                    let (ch, width) = #rt::decode_char(bytes, end);
                    if #follower {
                        count += 1;
                        from = end + width;
                    } else {
                        from = start + 1;
                    }
                } else {
                    from = start + 1;
                }
                if next_ascii.is_some_and(|candidate| candidate < from) {
                    next_ascii = #rt::find_byte_set(bytes, from, &MIXED_OPENER_ASCII);
                }
                if next_unicode.is_some_and(|candidate| candidate < from) {
                    next_unicode =
                        #rt::find_byte_set(bytes, from, &MIXED_OPENER_UNICODE_LEADS);
                }
            }
            count
        }
    }
}

pub(super) fn lower_escaped_delimited_class(
    plan: EscapedDelimitedClassCount,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let delimiter = Literal::u8_unsuffixed(plan.delimiter);
    let escape = Literal::u8_unsuffixed(plan.escape);
    let bracket_open = Literal::u8_unsuffixed(plan.bracket_open);
    let bracket_close = Literal::u8_unsuffixed(plan.bracket_close);
    let outer_count = plan.outer_forbidden.len();
    let outer_forbidden = plan.outer_forbidden.iter();
    let inner_count = plan.inner_forbidden.len();
    let inner_forbidden = plan.inner_forbidden.iter();
    let escaped_forbidden = Literal::u8_unsuffixed(plan.escaped_forbidden);
    let tail_mask = Literal::u128_unsuffixed(plan.tail_mask);
    quote! {
        static ESCAPED_DELIMITED_OUTER: [u8; #outer_count] =
            [#(#outer_forbidden),*];
        static ESCAPED_DELIMITED_INNER: [u8; #inner_count] =
            [#(#inner_forbidden),*];

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_escaped_delimited_class(
                bytes,
                #delimiter,
                #escape,
                #bracket_open,
                #bracket_close,
                &ESCAPED_DELIMITED_OUTER,
                &ESCAPED_DELIMITED_INNER,
                #escaped_forbidden,
                #tail_mask,
            )
        }
    }
}

pub(super) fn lower_command_context(
    plan: CommandContextCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let opts = cx.opts;
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let command = Literal::byte_string(plan.command.as_bytes());
    let action = Literal::byte_string(plan.action.as_bytes());
    let action_guard = Literal::u8_unsuffixed(*plan.action.as_bytes().last().unwrap());
    let separators = (0u8..0x80)
        .filter(|byte| plan.separators.contains(*byte as char))
        .map(Literal::u8_unsuffixed);
    let whitespace = em.class_test(&plan.whitespace, &quote! { character });
    let end_anchor = match plan.end_anchor {
        AnchorKind::End => quote! { position == bytes.len() },
        AnchorKind::EndZ => {
            let terminator = Literal::u8_unsuffixed(opts.line_terminator);
            quote! { #rt::is_end_z(bytes, position, #terminator) }
        }
        AnchorKind::EndZAny(set) => {
            let set = char_slice(set);
            quote! { #rt::is_end_z_any(bytes, position, #set) }
        }
        _ => unreachable!("recognizer accepts only end anchors"),
    };
    quote! {
        static COMMAND_CONTEXT_FINDER: #rt::OnceLock<#rt::Substring> =
            #rt::OnceLock::new();
        static COMMAND_CONTEXT_ACTION_FINDER: #rt::OnceLock<#rt::Substring> =
            #rt::OnceLock::new();

        #[inline]
        fn command_context_whitespace(character: char) -> bool {
            #whitespace
        }

        #[inline]
        fn command_context_end(bytes: &[u8], position: usize) -> bool {
            #end_anchor
        }

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_command_context(
                bytes,
                &[#(#separators),*],
                #command,
                #action,
                COMMAND_CONTEXT_FINDER.get_or_init(|| #rt::Substring::new(#command)),
                COMMAND_CONTEXT_ACTION_FINDER.get_or_init(|| #rt::Substring::new(#action)),
                #action_guard,
                command_context_whitespace,
                command_context_end,
            )
        }
    }
}

pub(super) fn lower_placeholder(plan: PlaceholderCount, cx: &RegexCountContext<'_>) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let first_bytes = plan.first_bytes.iter();
    let first_bytes_len = plan.first_bytes.len();
    let branches = plan.branches.iter().map(|branch| {
        let prefix = Literal::byte_string(&branch.prefix);
        let tail = match &branch.tail {
            PlaceholderTailPlan::Excluded {
                excluded,
                terminator,
            } => {
                let terminator = Literal::byte_string(terminator);
                quote! {
                    #rt::PlaceholderTail::Excluded {
                        excluded: #excluded,
                        terminator: #terminator,
                    }
                }
            }
            PlaceholderTailPlan::Class {
                first_mask,
                rest_mask,
                rest_min,
                rest_max,
                terminator,
            } => {
                let first_mask = Literal::u128_suffixed(*first_mask);
                let rest_mask = Literal::u128_suffixed(*rest_mask);
                let rest_min = Literal::usize_unsuffixed(*rest_min as usize);
                let rest_max = if *rest_max == INFINITE {
                    quote! { usize::MAX }
                } else {
                    let rest_max = Literal::usize_unsuffixed(*rest_max as usize);
                    quote! { #rest_max }
                };
                let terminator = Literal::byte_string(terminator);
                quote! {
                    #rt::PlaceholderTail::Class {
                        first_mask: #first_mask,
                        rest_mask: #rest_mask,
                        rest_min: #rest_min,
                        rest_max: #rest_max,
                        terminator: #terminator,
                    }
                }
            }
        };
        quote! {
            #rt::PlaceholderBranch {
                prefix: #prefix,
                tail: #tail,
            }
        }
    });
    let (scanner_decl, count_call) = if (4..=8).contains(&first_bytes_len) {
        let scanner_bytes = plan.first_bytes.iter();
        let scanner_len = Literal::usize_unsuffixed(first_bytes_len);
        (
            quote! {
                static PLACEHOLDER_SCANNER: #rt::OnceLock<
                    #rt::PlaceholderScanner<#scanner_len>
                > =
                    #rt::OnceLock::new();

                #[inline]
                fn placeholder_scanner() -> &'static #rt::PlaceholderScanner<#scanner_len> {
                    PLACEHOLDER_SCANNER.get_or_init(|| {
                        #rt::PlaceholderScanner::new(
                            [#(#scanner_bytes),*],
                            PLACEHOLDER_BRANCHES,
                        )
                    })
                }
            },
            quote! {
                #rt::count_placeholders_fixed(
                    bytes,
                    placeholder_scanner(),
                    PLACEHOLDER_BRANCHES,
                )
            },
        )
    } else {
        (
            TokenStream::new(),
            quote! {
                #rt::count_placeholders(
                    bytes,
                    &PLACEHOLDER_FIRST_BYTES,
                    PLACEHOLDER_BRANCHES,
                )
            },
        )
    };
    quote! {
        static PLACEHOLDER_FIRST_BYTES: [u8; #first_bytes_len] =
            [#(#first_bytes),*];
        static PLACEHOLDER_BRANCHES: &[#rt::PlaceholderBranch] =
            &[#(#branches),*];
        #scanner_decl

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #count_call
        }
    }
}

pub(super) fn lower_delimited_span(
    plan: DelimitedSpanCountPlan,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let openers = plan
        .branches
        .iter()
        .map(|branch| Literal::string(str::from_utf8(&branch.opener).unwrap()));
    let branches = plan.branches.iter().map(|branch| {
        let opener = Literal::byte_string(&branch.opener);
        let closer_byte = Literal::u8_unsuffixed(branch.closer_byte);
        let closer_suffix = Literal::byte_string(&branch.closer_suffix);
        quote! {
            #rt::DelimitedSpanBranch {
                opener: #opener,
                closer_byte: #closer_byte,
                closer_suffix: #closer_suffix,
            }
        }
    });
    quote! {
        static DELIMITED_SPAN_OPENERS: #rt::OnceLock<#rt::LiteralSet> =
            #rt::OnceLock::new();
        static DELIMITED_SPAN_BRANCHES: &[#rt::DelimitedSpanBranch] =
            &[#(#branches),*];

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            let openers = DELIMITED_SPAN_OPENERS.get_or_init(|| {
                #rt::LiteralSet::new(&[#(#openers),*], false)
            });
            #rt::count_delimited_spans(bytes, openers, DELIMITED_SPAN_BRANCHES)
        }
    }
}

pub(super) fn lower_deterministic_delimited(
    plan: DeterministicDelimitedCountPlan,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let case_insensitive = plan.case_insensitive;
    let openers = plan
        .branches
        .iter()
        .map(|branch| Literal::string(str::from_utf8(&branch.opener).unwrap()));
    let branch_atoms = plan.branches.iter().enumerate().map(|(index, branch)| {
        let name = format_ident!("DETERMINISTIC_DELIMITED_ATOMS_{index}");
        let atoms = branch.atoms.iter().map(|atom| match atom {
            DeterministicDelimitedAtomPlan::Literal { bytes, folded } => {
                let bytes = Literal::byte_string(bytes);
                quote! {
                    #rt::DeterministicDelimitedAtom::Literal {
                        bytes: #bytes,
                        folded: #folded,
                    }
                }
            }
            DeterministicDelimitedAtomPlan::ByteRun { byte, min, max } => {
                let byte = Literal::u8_unsuffixed(*byte);
                let min = Literal::usize_unsuffixed(*min as usize);
                let max = if *max == INFINITE {
                    quote! { usize::MAX }
                } else {
                    let max = Literal::usize_unsuffixed(*max as usize);
                    quote! { #max }
                };
                quote! {
                    #rt::DeterministicDelimitedAtom::ByteRun {
                        byte: #byte,
                        min: #min,
                        max: #max,
                    }
                }
            }
            DeterministicDelimitedAtomPlan::ClassRun { mask, min, max } => {
                let mask = Literal::u128_suffixed(*mask);
                let min = Literal::usize_unsuffixed(*min as usize);
                let max = if *max == INFINITE {
                    quote! { usize::MAX }
                } else {
                    let max = Literal::usize_unsuffixed(*max as usize);
                    quote! { #max }
                };
                quote! {
                    #rt::DeterministicDelimitedAtom::ClassRun {
                        mask: #mask,
                        min: #min,
                        max: #max,
                    }
                }
            }
            DeterministicDelimitedAtomPlan::ExcludedRun { excluded } => {
                let excluded = Literal::u8_unsuffixed(*excluded);
                quote! {
                    #rt::DeterministicDelimitedAtom::ExcludedRun {
                        excluded: #excluded,
                    }
                }
            }
        });
        quote! {
            static #name: &[#rt::DeterministicDelimitedAtom] = &[#(#atoms),*];
        }
    });
    let branches = plan.branches.iter().enumerate().map(|(index, branch)| {
        let name = format_ident!("DETERMINISTIC_DELIMITED_ATOMS_{index}");
        let opener = Literal::byte_string(&branch.opener);
        let folded_opener = branch.folded_opener;
        quote! {
            #rt::DeterministicDelimitedBranch {
                opener: #opener,
                folded_opener: #folded_opener,
                atoms: #name,
            }
        }
    });
    quote! {
        static DETERMINISTIC_DELIMITED_OPENERS: #rt::OnceLock<#rt::LiteralSet> =
            #rt::OnceLock::new();
        #(#branch_atoms)*
        static DETERMINISTIC_DELIMITED_BRANCHES: &[#rt::DeterministicDelimitedBranch] =
            &[#(#branches),*];

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            let openers = DETERMINISTIC_DELIMITED_OPENERS.get_or_init(|| {
                #rt::LiteralSet::new(&[#(#openers),*], #case_insensitive)
            });
            #rt::count_deterministic_delimited(
                bytes,
                openers,
                DETERMINISTIC_DELIMITED_BRANCHES,
            )
        }
    }
}

pub(super) fn lower_candidate_path_field(
    plan: CandidatePathFieldCount,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let opener = Literal::u8_unsuffixed(plan.opener);
    let middle = Literal::byte_string(plan.middle.as_bytes());
    let suffix = Literal::byte_string(plan.suffix.as_bytes());
    let prefix_excluded = Literal::byte_string(&plan.prefix_excluded);
    let field_excluded = Literal::byte_string(&plan.field_excluded);
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_candidate_path_fields(
                bytes,
                #opener,
                #middle,
                #suffix,
                #prefix_excluded,
                #field_excluded,
            )
        }
    }
}

pub(super) fn lower_fixed_prefix_tail(
    plan: FixedPrefixTailCount,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let prefix = Literal::string(&plan.prefix);
    let prefix_len = Literal::usize_unsuffixed(plan.prefix.len());
    let optional = plan.optional.map_or_else(
        || quote! { None },
        |byte| {
            let byte = Literal::u8_unsuffixed(byte);
            quote! { Some(#byte) }
        },
    );
    let suffix = Literal::byte_string(plan.suffix.as_bytes());
    let has_suffix_finder =
        !plan.suffix.is_empty() && literal_density(&plan.suffix) < literal_density(&plan.prefix);
    let defer_suffix = has_suffix_finder
        && plan.prefix.len() >= 16
        && plan.prefix.is_ascii()
        && plan.optional.is_some_and(|byte| byte.is_ascii_alphabetic())
        && plan.suffix.as_bytes().iter().all(u8::is_ascii_punctuation)
        && cx.opts.heuristics
        && !cx.opts.bytes
        && !cx.opts.right_to_left
        && cx.opts.forced_backend.is_none()
        && cx.opts.forced_operation.is_none();
    let minimum_guard = defer_suffix.then(|| {
        quote! {
            if bytes.len() < #prefix_len {
                return 0;
            }
        }
    });
    let prefix_start = defer_suffix.then(|| {
        // Long inputs keep the rarer suffix scan selected by the planner.
        quote! {
            if bytes.len() <= 256 && finder.find(bytes, 0).is_none() {
                return 0;
            }
        }
    });
    let suffix_finder = if has_suffix_finder {
        quote! {
            Some({
                static FIXED_PREFIX_TAIL_SUFFIX_FINDER: #rt::OnceLock<#rt::Substring> =
                    #rt::OnceLock::new();
                FIXED_PREFIX_TAIL_SUFFIX_FINDER
                    .get_or_init(|| #rt::Substring::new_count_prefix(#suffix))
            })
        }
    } else {
        quote! { None }
    };
    let (whitespace, excluded) = match plan.stop {
        FixedPrefixTailStop::Whitespace(Builtin::Space) => {
            (quote! { Some(#rt::is_space) }, Literal::u8_unsuffixed(0))
        }
        FixedPrefixTailStop::Whitespace(Builtin::PythonSpace) => (
            quote! { Some(#rt::is_space_python) },
            Literal::u8_unsuffixed(0),
        ),
        FixedPrefixTailStop::Whitespace(_) => unreachable!(),
        FixedPrefixTailStop::Excluded(byte) => (quote! { None }, Literal::u8_unsuffixed(byte)),
    };
    quote! {
        static FIXED_PREFIX_TAIL_FINDER: #rt::OnceLock<#rt::Substring> =
            #rt::OnceLock::new();

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #minimum_guard
            let finder = FIXED_PREFIX_TAIL_FINDER.get_or_init(|| {
                #rt::Substring::new(#prefix.as_bytes())
            });
            #prefix_start
            #rt::count_fixed_prefix_tails(
                bytes,
                finder,
                #prefix_len,
                #optional,
                #suffix,
                #suffix_finder,
                #whitespace,
                #excluded,
            )
        }
    }
}

pub(super) fn lower_fixed_prefix_two_field(
    plan: FixedPrefixTwoFieldCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let opener = Literal::string(&plan.opener);
    let opener_len = Literal::usize_unsuffixed(plan.opener.len());
    let middle = Literal::byte_string(plan.middle.as_bytes());
    let suffix = Literal::byte_string(plan.suffix.as_bytes());
    let accepts = em.class_test(&plan.class, &quote! { ch });
    quote! {
        static FIXED_PREFIX_TWO_FIELD_FINDER: #rt::OnceLock<#rt::Substring> =
            #rt::OnceLock::new();

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            let finder = FIXED_PREFIX_TWO_FIELD_FINDER.get_or_init(|| {
                #rt::Substring::new(#opener.as_bytes())
            });
            #rt::count_two_fixed_unicode_fields(
                bytes,
                finder,
                #opener_len,
                #middle,
                #suffix,
                |ch| #accepts,
            )
        }
    }
}

pub(super) fn lower_prefixed_class_tail(
    plan: PrefixedClassTailCount,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let first_bytes = plan.first_bytes.iter();
    let first_bytes_len = plan.first_bytes.len();
    let branches = plan
        .branches
        .iter()
        .map(|branch| {
            let prefix = Literal::byte_string(&branch.prefix);
            let class_mask = Literal::u128_suffixed(branch.class_mask);
            let min = Literal::usize_unsuffixed(branch.min as usize);
            let max = if branch.max == INFINITE {
                quote! { usize::MAX }
            } else {
                let max = Literal::usize_unsuffixed(branch.max as usize);
                quote! { #max }
            };
            let terminator = Literal::byte_string(&branch.terminator);
            let follow = Literal::u128_suffixed(match branch.prefix.get(1) {
                Some(&next) => 1 << next,
                None if branch.min > 0 => branch.class_mask,
                None => branch
                    .terminator
                    .first()
                    .map_or(u128::MAX, |&next| branch.class_mask | 1 << next),
            });
            quote! {
                #rt::PrefixedClassTail {
                    prefix: #prefix,
                    class_mask: #class_mask,
                    min: #min,
                    max: #max,
                    terminator: #terminator,
                    follow: #follow,
                }
            }
        })
        .collect::<Vec<_>>();
    let count_call = if let [first, second] = plan.first_bytes.as_slice() {
        let second_group = plan
            .branches
            .partition_point(|branch| branch.prefix[0] == *first);
        quote! {
            #rt::count_prefixed_class_tails2(
                bytes,
                #first,
                #second,
                #second_group,
                PREFIXED_CLASS_BRANCHES,
            )
        }
    } else {
        quote! {
            #rt::count_prefixed_class_tails(
                bytes,
                &PREFIXED_CLASS_FIRST_BYTES,
                PREFIXED_CLASS_BRANCHES,
            )
        }
    };
    quote! {
        static PREFIXED_CLASS_FIRST_BYTES: [u8; #first_bytes_len] =
            [#(#first_bytes),*];
        static PREFIXED_CLASS_BRANCHES: &[#rt::PrefixedClassTail] =
            &[#(#branches),*];

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #count_call
        }
    }
}

pub(super) fn lower_multi_delimited(
    openers: &[String],
    case_insensitive: bool,
    closing_bytes: &[u8],
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let utf8_lit = !cx.opts.bytes;
    let memo_decl = cx.memo_decl;
    let entry_arg = cx.entry_arg;
    let required_search_guard = cx.required_search_guard;
    // Dense openers make every position a candidate, so a haystack without
    // the pattern's required text is rejected once up front instead.
    let presence_guard = (!required_search_guard.is_empty()).then(|| {
        quote! {
            let required = |bytes: &[u8], from: usize| -> ::core::option::Option<()> {
                #required_search_guard
                ::core::option::Option::Some(())
            };
            if required(bytes, 0).is_none() {
                return 0;
            }
        }
    });
    let invocation_decl = cx
        .emitter
        .invocation_start
        .map(|_| quote! { let mut invocation_start = 0; });
    let invocation_advance = cx
        .emitter
        .invocation_start
        .map(|_| quote! { invocation_start = end; });
    let opener_values = openers.iter().map(|opener| Literal::string(opener));
    let closing_bytes = closing_bytes
        .iter()
        .map(|byte| Literal::u8_unsuffixed(*byte));
    let pair = (!case_insensitive)
        .then(|| {
            let mut first = openers
                .iter()
                .map(|opener| opener.as_bytes()[0])
                .collect::<Vec<_>>();
            let mut second = openers
                .iter()
                .map(|opener| opener.as_bytes()[1])
                .collect::<Vec<_>>();
            first.sort_unstable();
            first.dedup();
            second.sort_unstable();
            second.dedup();
            (first.len() <= 3 && second.len() <= 3).then_some((first, second))
        })
        .flatten();
    let (candidate_defs, candidate_prep, candidate_find) = pair.map_or_else(
        || {
            (
                quote! {
                    static DELIMITED_OPENERS: #rt::OnceLock<#rt::LiteralSet> =
                        #rt::OnceLock::new();
                },
                quote! {
                    let openers = DELIMITED_OPENERS.get_or_init(|| {
                        #rt::LiteralSet::new(
                            &[#(#opener_values),*],
                            #case_insensitive,
                        )
                    });
                },
                quote! {
                    openers.find(bytes, from).map(|(start, _)| start)
                },
            )
        },
        |(first, second)| {
            let first = first.iter().map(|byte| {
                let byte = Literal::u8_unsuffixed(*byte);
                quote! { (#byte, #byte) }
            });
            let second = second.iter().map(|byte| {
                let byte = Literal::u8_unsuffixed(*byte);
                quote! { (#byte, #byte) }
            });
            (
                quote! {
                    static DELIMITED_FIRST: #rt::OnceLock<#rt::RangeScanner> =
                        #rt::OnceLock::new();
                    static DELIMITED_SECOND: #rt::OnceLock<#rt::RangeScanner> =
                        #rt::OnceLock::new();
                },
                quote! {
                    let first = DELIMITED_FIRST.get_or_init(|| {
                        #rt::RangeScanner::new(&[#(#first),*], false)
                    });
                    let second = DELIMITED_SECOND.get_or_init(|| {
                        #rt::RangeScanner::new(&[#(#second),*], false)
                    });
                },
                quote! { first.find_pair(second, bytes, from) },
            )
        },
    );
    quote! {
        #candidate_defs
        static DELIMITED_CLOSINGS: &[u8] = &[#(#closing_bytes),*];

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #presence_guard
            #candidate_prep
            #memo_decl
            #invocation_decl
            let mut count = 0;
            let mut from = 0;
            while let ::core::option::Option::Some(start) = #candidate_find {
                if #rt::scan_to(bytes, start + 1, DELIMITED_CLOSINGS) == bytes.len() {
                    break;
                }
                let mut caps: Caps = [::core::option::Option::None; NCAPS];
                if let ::core::option::Option::Some(end) =
                    (#entry_arg)(bytes, &mut caps, start)
                {
                    count += 1;
                    from = end;
                    #invocation_advance
                } else {
                    from = if #utf8_lit {
                        start + #rt::decode_char(bytes, start).1
                    } else {
                        start + 1
                    };
                }
            }
            count
        }
    }
}
