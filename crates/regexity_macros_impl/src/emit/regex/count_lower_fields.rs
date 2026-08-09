//! Path-opener and fixed-opener field count lowerers.

use super::*;

fn emit_ascii_mask_member(
    mask: u128,
    byte: &TokenStream,
    table_ident: &str,
) -> (TokenStream, TokenStream) {
    let ranges = ascii_member_ranges(|b| (mask >> b) & 1 != 0);
    if let &[(lo_byte, hi_byte)] = ranges.as_slice() {
        let lo = Literal::u8_unsuffixed(lo_byte);
        let hi = Literal::u8_unsuffixed(hi_byte);
        let expr = if lo_byte == hi_byte {
            quote! { #byte == #lo }
        } else {
            quote! { (#byte >= #lo && #byte <= #hi) }
        };
        return (TokenStream::new(), expr);
    }
    let complement = ascii_member_ranges(|b| (mask >> b) & 1 == 0);
    if let &[(lo_byte, hi_byte)] = complement.as_slice() {
        let lo = Literal::u8_unsuffixed(lo_byte);
        let hi = Literal::u8_unsuffixed(hi_byte);
        let expr = if lo_byte == hi_byte {
            quote! { #byte != #lo }
        } else {
            quote! { (#byte < #lo || #byte > #hi) }
        };
        return (TokenStream::new(), expr);
    }
    let ident = Ident::new(table_ident, Span::call_site());
    let entries = (0u8..128).map(|b| {
        let ok = (mask >> b) & 1 != 0;
        quote! { #ok }
    });
    (
        quote! { const #ident: [bool; 128] = [#(#entries),*]; },
        quote! { #ident[#byte as usize] },
    )
}

fn emit_ascii_mask_member_256(
    mask: u128,
    byte: &TokenStream,
    table_ident: &str,
) -> (TokenStream, TokenStream) {
    let ranges = ascii_member_ranges(|b| (mask >> b) & 1 != 0);
    if let &[(lo_byte, hi_byte)] = ranges.as_slice() {
        let lo = Literal::u8_unsuffixed(lo_byte);
        let hi = Literal::u8_unsuffixed(hi_byte);
        let expr = if lo_byte == hi_byte {
            quote! { #byte == #lo }
        } else {
            quote! { (#byte >= #lo && #byte <= #hi) }
        };
        return (TokenStream::new(), expr);
    }
    let complement = ascii_member_ranges(|b| (mask >> b) & 1 == 0);
    if let &[(lo_byte, hi_byte)] = complement.as_slice() {
        let lo = Literal::u8_unsuffixed(lo_byte);
        let hi = Literal::u8_unsuffixed(hi_byte);
        let expr = if lo_byte == hi_byte {
            quote! { #byte != #lo }
        } else {
            quote! { (#byte < #lo || #byte > #hi) }
        };
        return (TokenStream::new(), expr);
    }
    let ident = Ident::new(table_ident, Span::call_site());
    let entries = (0u16..256).map(|b| {
        let ok = b < 128 && ((mask >> b) & 1 != 0);
        quote! { #ok }
    });
    (
        quote! { const #ident: [bool; 256] = [#(#entries),*]; },
        quote! { #ident[#byte as usize] },
    )
}

pub(super) fn lower_repeated_delimited_core(
    plan: RepeatedDelimitedCoreCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let sep = Literal::u8_unsuffixed(plan.sep);
    let segments = Literal::usize_unsuffixed(plan.segments);
    let (prefix_table, prefix_member) =
        emit_ascii_mask_member(plan.prefix_mask, &quote! { byte }, "PREFIX_ASCII");
    let (core_table, core_member) =
        emit_ascii_mask_member(plan.core_mask, &quote! { byte }, "CORE_ASCII");
    let (prefix_table_256, prefix_member_256) =
        emit_ascii_mask_member_256(plan.prefix_mask, &quote! { byte }, "PREFIX_ASCII_256");
    let (core_table_256, core_member_256) =
        emit_ascii_mask_member_256(plan.core_mask, &quote! { byte }, "CORE_ASCII_256");
    let prefix_non_ascii = if plan.prefix_ascii_only {
        quote! { break; }
    } else {
        let test = em.class_test(&plan.prefix, &quote! { ch });
        quote! {
            let (ch, width) = #rt::decode_char(bytes, after_prefix);
            if !(#test) {
                break;
            }
            after_prefix += width;
        }
    };
    let core_non_ascii = if plan.core_ascii_only {
        quote! { break; }
    } else {
        let test = em.class_test(&plan.core, &quote! { ch });
        quote! {
            let (ch, width) = #rt::decode_char(bytes, core_end);
            if !(#test) {
                break;
            }
            core_end += width;
        }
    };
    let gap_non_ascii = if plan.gap_ascii_only {
        quote! {
            gap_ok = false;
            break;
        }
    } else {
        let test = em.class_test(&plan.gap, &quote! { ch });
        quote! {
            let (ch, width) = #rt::decode_char(bytes, gap_pos);
            if !(#test) {
                gap_ok = false;
                break;
            }
            gap_pos += width;
        }
    };
    let gap_reject_ascii = !plan.gap_mask;
    let gap_reject_ascii_lit = Literal::u128_suffixed(gap_reject_ascii);
    let gap_reject_ranges = ascii_member_ranges(|b| (gap_reject_ascii >> b) & 1 != 0);
    let ascii_gap_check = if let &[(lo_byte, hi_byte)] = gap_reject_ranges.as_slice() {
        let lo = Literal::u8_unsuffixed(lo_byte);
        let hi = Literal::u8_unsuffixed(hi_byte);
        quote! { !#rt::contains_ascii_range(&bytes[prev_core_end..pos], #lo, #hi) }
    } else if gap_reject_ranges.is_empty() {
        quote! { true }
    } else {
        quote! {
            {
                const GAP_REJECT_ASCII_ONLY: #rt::ByteClass =
                    #rt::ByteClass::new(#gap_reject_ascii_lit, 0);
                GAP_REJECT_ASCII_ONLY.find(&bytes[..pos], prev_core_end).is_none()
            }
        }
    };
    let ascii_core_scan = if plan.core_min == 1 {
        quote! {
            let mut core_end = after_prefix;
            while core_end < bytes.len() {
                let byte = bytes[core_end];
                if !(#core_member_256) {
                    break;
                }
                core_end += 1;
            }
            if core_end == after_prefix {
                from = after_prefix;
                continue;
            }
        }
    } else {
        let core_min = Literal::usize_unsuffixed(plan.core_min as usize);
        quote! {
            let mut core_end = after_prefix;
            while core_end < bytes.len() {
                let byte = bytes[core_end];
                if !(#core_member_256) {
                    break;
                }
                core_end += 1;
            }
            if core_end - after_prefix < #core_min {
                from = core_end;
                continue;
            }
        }
    };
    let core_scan = if plan.core_min == 1 {
        quote! {
            let mut core_end = after_prefix;
            while core_end < bytes.len() {
                let byte = bytes[core_end];
                if byte < 0x80 {
                    if !(#core_member) {
                        break;
                    }
                    core_end += 1;
                } else {
                    #core_non_ascii
                }
            }
            if core_end == after_prefix {
                from = after_prefix;
                continue;
            }
        }
    } else {
        let core_min = Literal::usize_unsuffixed(plan.core_min as usize);
        quote! {
            let mut core_end = after_prefix;
            let mut core_count = 0usize;
            while core_end < bytes.len() {
                let byte = bytes[core_end];
                if byte < 0x80 {
                    if !(#core_member) {
                        break;
                    }
                    core_end += 1;
                } else {
                    #core_non_ascii
                }
                core_count += 1;
            }
            if core_count < #core_min {
                from = core_end;
                continue;
            }
        }
    };
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            if #rt::is_ascii(bytes) {
                #prefix_table_256
                #core_table_256
                let mut count = 0usize;
                let mut from = 0usize;
                let mut streak = 0usize;
                let mut prev_core_end = 0usize;
                for pos in #rt::memchr_iter(#sep, bytes) {
                    if pos < from {
                        continue;
                    }
                    let mut after_prefix = pos + 1;
                    while after_prefix < bytes.len() {
                        let byte = bytes[after_prefix];
                        if !(#prefix_member_256) {
                            break;
                        }
                        after_prefix += 1;
                    }
                    #ascii_core_scan
                    if streak > 0 {
                        if #ascii_gap_check {
                            streak += 1;
                        } else {
                            streak = 1;
                        }
                    } else {
                        streak = 1;
                    }
                    if streak == #segments {
                        count += 1;
                        streak = 0;
                    } else {
                        prev_core_end = core_end;
                    }
                    from = core_end;
                }
                return count;
            }
            #prefix_table
            #core_table
            const GAP_REJECT_NON_ASCII: #rt::ByteClass =
                #rt::ByteClass::new(#gap_reject_ascii_lit, u128::MAX);
            let mut count = 0usize;
            let mut from = 0usize;
            let mut streak = 0usize;
            let mut prev_core_end = 0usize;
            for pos in #rt::memchr_iter(#sep, bytes) {
                if pos < from {
                    continue;
                }
                let mut after_prefix = pos + 1;
                while after_prefix < bytes.len() {
                    let byte = bytes[after_prefix];
                    if byte < 0x80 {
                        if !(#prefix_member) {
                            break;
                        }
                        after_prefix += 1;
                    } else {
                        #prefix_non_ascii
                    }
                }
                #core_scan
                if streak > 0 {
                    let mut gap_ok = true;
                    let mut gap_pos = prev_core_end;
                    let span = &bytes[..pos];
                    while let ::core::option::Option::Some(hit) =
                        GAP_REJECT_NON_ASCII.find(span, gap_pos)
                    {
                        if bytes[hit] < 0x80 {
                            gap_ok = false;
                            break;
                        }
                        gap_pos = hit;
                        #gap_non_ascii
                    }
                    if gap_ok {
                        streak += 1;
                    } else {
                        streak = 1;
                    }
                } else {
                    streak = 1;
                }
                if streak == #segments {
                    count += 1;
                    streak = 0;
                } else {
                    prev_core_end = core_end;
                }
                from = core_end;
            }
            count
        }
    }
}

pub(super) fn lower_path_opener(
    mut plan: PathOpenerCount,
    cx: &mut RegexCountContext<'_>,
    long_literals: Option<&[String]>,
) -> TokenStream {
    let opts = cx.opts;
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let shared_header_pair = if long_literals.is_none()
        && opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && opts.forced_backend.is_none()
        && opts.forced_operation.is_none()
        && plan.probes.is_none()
        && let Some((offset, first, second)) = shared_class_path_prefix_pair(&plan.branches)
    {
        for branch in &mut plan.branches {
            branch.candidates = vec![second];
            branch.candidate_offset = offset + 1;
            branch.guard = branch.guard.filter(|guard| *guard != (offset + 1, second));
        }
        plan.candidates = vec![second];
        Some((offset, first, second))
    } else {
        None
    };
    let long_count = long_literals.map(|literals| {
        let threshold = if literals.len() >= 8 {
            32usize
        } else {
            256usize
        };
        let literals = literals.iter().map(|literal| Literal::string(literal));
        quote! {
            if bytes.len() >= #threshold {
                static COUNT_LITERALS: #rt::OnceLock<#rt::LiteralSet> =
                    #rt::OnceLock::new();
                return COUNT_LITERALS
                    .get_or_init(|| #rt::LiteralSet::new(&[#(#literals),*], false))
                    .count(bytes);
            }
        }
    });
    let terminal_mask = plan
        .branches
        .iter()
        .try_fold(0u128, |mask, branch| {
            let unit = match branch.atoms.last()? {
                PathAtom::Unit(unit) => unit,
                _ => return None,
            };
            let class = crate::reduce::unit_to_class(unit);
            let (_, high) = class_run_ranges(&class)?;
            (!high).then_some(mask | ascii_bitmap(&class)?)
        })
        .filter(|mask| (1..=4).contains(&mask.count_ones()));
    let (terminal_setup, terminal_guard) = terminal_mask.map_or_else(
        || (TokenStream::new(), TokenStream::new()),
        |mask| {
            let bytes = (0u8..0x80)
                .filter(|byte| mask & (1u128 << byte) != 0)
                .map(Literal::u8_unsuffixed);
            if shared_header_pair.is_some() {
                return (
                    quote! {
                        if bytes.is_empty()
                            || #rt::find_byte_set(bytes, 0, &[#(#bytes),*]).is_none()
                        {
                            return 0;
                        }
                    },
                    TokenStream::new(),
                );
            }
            (
                quote! { let mut checked_terminal = false; },
                quote! {
                    if !checked_terminal {
                        checked_terminal = true;
                        if #rt::find_byte_set(bytes, 0, &[#(#bytes),*]).is_none() {
                            return count;
                        }
                    }
                },
            )
        },
    );
    let candidates = plan
        .candidates
        .iter()
        .map(|byte| Literal::u8_unsuffixed(*byte));
    let candidate_count = Literal::usize_unsuffixed(plan.candidates.len());
    let max_offset = Literal::usize_unsuffixed(
        plan.branches
            .iter()
            .map(|branch| branch.candidate_offset)
            .max()
            .unwrap_or(0),
    );
    let terminator = Literal::u8_unsuffixed(opts.line_terminator);
    let emit_branch = |priority: usize, branch: &PathOpenerBranch| {
        let priority = Literal::usize_unsuffixed(priority);
        let offset = Literal::usize_unsuffixed(branch.candidate_offset);
        let guard = branch.guard.map(|(offset, byte)| {
            let offset = Literal::usize_unsuffixed(offset);
            let byte = Literal::u8_unsuffixed(byte);
            quote! {
                && bytes.get(start + #offset) == Some(&#byte)
            }
        });
        let atoms = branch.atoms.iter().map(|atom| match atom {
            PathAtom::Unit(SingleUnit::One(character)) if character.is_ascii() => {
                let byte = Literal::u8_unsuffixed(*character as u8);
                quote! {
                    if matched {
                        if bytes.get(pos) == Some(&#byte) {
                            pos += 1;
                        } else {
                            matched = false;
                        }
                    }
                }
            }
            PathAtom::Unit(SingleUnit::Set(class))
                if class_run_ranges(class).is_some_and(|(_, high)| !high)
                    && ascii_bitmap(class).is_some() =>
            {
                let mask = Literal::u128_suffixed(
                    ascii_bitmap(class).expect("ASCII path class has a bitmap"),
                );
                quote! {
                    if matched {
                        if bytes
                            .get(pos)
                            .is_some_and(|byte| *byte < 0x80 && (#mask >> *byte) & 1 != 0)
                        {
                            pos += 1;
                        } else {
                            matched = false;
                        }
                    }
                }
            }
            PathAtom::Unit(unit) => {
                let test = em.unit_test(unit, &quote! { ch });
                quote! {
                    if matched {
                        if pos >= bytes.len() {
                            matched = false;
                        } else {
                            let (ch, char_len) = #rt::decode_char(bytes, pos);
                            if #test {
                                pos += char_len;
                            } else {
                                matched = false;
                            }
                        }
                    }
                }
            }
            PathAtom::Repeat { unit, min, max } => {
                let min = Literal::u32_unsuffixed(*min);
                let limit = if *max == INFINITE {
                    TokenStream::new()
                } else {
                    let max = Literal::u32_unsuffixed(*max);
                    quote! { && consumed < #max }
                };
                if let SingleUnit::One(ch) = unit
                    && ch.is_ascii()
                {
                    let byte = Literal::u8_unsuffixed(*ch as u8);
                    quote! {
                        if matched {
                            let mut consumed = 0u32;
                            while pos < bytes.len() #limit && bytes[pos] == #byte {
                                pos += 1;
                                consumed += 1;
                            }
                            if consumed < #min {
                                matched = false;
                            }
                        }
                    }
                } else {
                    let test = em.unit_test(unit, &quote! { ch });
                    quote! {
                        if matched {
                            let mut consumed = 0u32;
                            while pos < bytes.len() #limit {
                                if bytes[pos] < 0x80 {
                                    let ch = bytes[pos] as char;
                                    if !(#test) {
                                        break;
                                    }
                                    pos += 1;
                                } else {
                                    let (ch, char_len) = #rt::decode_char(bytes, pos);
                                    if !(#test) {
                                        break;
                                    }
                                    pos += char_len;
                                }
                                consumed += 1;
                            }
                            if consumed < #min {
                                matched = false;
                            }
                        }
                    }
                }
            }
            PathAtom::Alternatives(alternatives) => {
                let alternatives = alternatives.iter().map(|alternative| {
                    let units = alternative.iter().map(|unit| match unit {
                        SingleUnit::One(ch) if ch.is_ascii() => {
                            let byte = Literal::u8_unsuffixed(*ch as u8);
                            quote! {
                                if alternative_pos >= bytes.len()
                                    || bytes[alternative_pos] != #byte
                                {
                                    return None;
                                }
                                alternative_pos += 1;
                            }
                        }
                        SingleUnit::Set(class)
                            if class_run_ranges(class).is_some_and(|(_, high)| !high) =>
                        {
                            let test = em.unit_test(unit, &quote! { ch });
                            quote! {
                                if alternative_pos >= bytes.len() {
                                    return None;
                                }
                                let byte = bytes[alternative_pos];
                                if byte >= 0x80 {
                                    return None;
                                }
                                let ch = byte as char;
                                if !(#test) {
                                    return None;
                                }
                                alternative_pos += 1;
                            }
                        }
                        _ => {
                            let test = em.unit_test(unit, &quote! { ch });
                            quote! {
                                if alternative_pos >= bytes.len() {
                                    return None;
                                }
                                let (ch, char_len) =
                                    #rt::decode_char(bytes, alternative_pos);
                                if !(#test) {
                                    return None;
                                }
                                alternative_pos += char_len;
                            }
                        }
                    });
                    quote! {
                        if alternative_end.is_none() {
                            alternative_end = (|| {
                                let mut alternative_pos = pos;
                                #(#units)*
                                Some(alternative_pos)
                            })();
                        }
                    }
                });
                quote! {
                    if matched {
                        let mut alternative_end = None;
                        #(#alternatives)*
                        if let Some(end) = alternative_end {
                            pos = end;
                        } else {
                            matched = false;
                        }
                    }
                }
            }
            PathAtom::EndAnchor(anchor) => {
                let test = match anchor {
                    AnchorKind::End => quote! { pos == bytes.len() },
                    AnchorKind::EndZ => quote! { #rt::is_end_z(bytes, pos, #terminator) },
                    _ => unreachable!("path atom accepts only end anchors"),
                };
                quote! {
                    if matched && !(#test) {
                        matched = false;
                    }
                }
            }
        });
        quote! {
            if candidate >= #offset {
                let start = candidate - #offset;
                if start >= from #guard {
                    let mut pos = start;
                    let mut matched = true;
                    #(#atoms)*
                    if matched {
                        let replace = best_match
                            .as_ref()
                            .is_none_or(|(best_start, _, best_priority)| {
                                (start, #priority) < (*best_start, *best_priority)
                            });
                        if replace {
                            best_match = Some((start, pos, #priority));
                        }
                    }
                }
            }
        }
    };
    let bytes_at = |branch: &PathOpenerBranch, target: usize| {
        let mut offset = 0usize;
        for atom in &branch.atoms {
            match atom {
                PathAtom::Unit(SingleUnit::One(character)) if character.is_ascii() => {
                    if offset == target {
                        return Some(vec![*character as u8]);
                    }
                    offset += 1;
                }
                PathAtom::Unit(SingleUnit::Set(class))
                    if class_run_ranges(class).is_some_and(|(_, high)| !high) =>
                {
                    if offset == target {
                        let mask = ascii_bitmap(class)?;
                        return Some(
                            (0u8..0x80)
                                .filter(|byte| mask & (1u128 << byte) != 0)
                                .collect::<Vec<_>>(),
                        );
                    }
                    offset += 1;
                }
                PathAtom::Repeat {
                    unit: SingleUnit::One(character),
                    min,
                    ..
                } if *min >= 1 && character.is_ascii() => {
                    if offset == target {
                        return Some(vec![*character as u8]);
                    }
                    return None;
                }
                PathAtom::Repeat {
                    unit: SingleUnit::Set(class),
                    min,
                    ..
                } if *min >= 1 && class_run_ranges(class).is_some_and(|(_, high)| !high) => {
                    if offset == target {
                        let mask = ascii_bitmap(class)?;
                        return Some(
                            (0u8..0x80)
                                .filter(|byte| mask & (1u128 << byte) != 0)
                                .collect::<Vec<_>>(),
                        );
                    }
                    return None;
                }
                PathAtom::EndAnchor(_) => {}
                _ => return None,
            }
        }
        None
    };
    let follower_bytes = |branch: &PathOpenerBranch| bytes_at(branch, branch.candidate_offset + 1);
    let mut candidate_groups = Vec::<(Vec<u8>, Vec<usize>)>::new();
    for &candidate in &plan.candidates {
        let branch_indexes = plan
            .branches
            .iter()
            .enumerate()
            .filter_map(|(index, branch)| branch.candidates.contains(&candidate).then_some(index))
            .collect::<Vec<_>>();
        if let Some((candidates, _)) = candidate_groups
            .iter_mut()
            .find(|(_, indexes)| *indexes == branch_indexes)
        {
            candidates.push(candidate);
        } else {
            candidate_groups.push((vec![candidate], branch_indexes));
        }
    }
    let candidate_arms = candidate_groups.into_iter().map(|(candidates, branches)| {
        let branch_tokens = branches
            .iter()
            .map(|&index| emit_branch(index, &plan.branches[index]))
            .collect::<Vec<_>>();
        let followers = branches
            .iter()
            .map(|&index| follower_bytes(&plan.branches[index]))
            .collect::<Option<Vec<_>>>()
            .map(|groups| {
                groups
                    .into_iter()
                    .flatten()
                    .fold(0u128, |mask, byte| mask | (1u128 << byte))
            });
        let follower_guard = followers.map(|mask| {
            let mask = Literal::u128_suffixed(mask);
            quote! {
                if bytes
                    .get(candidate + 1)
                    .is_some_and(|byte| *byte < 0x80 && (#mask >> *byte) & 1 != 0)
                {
                    #(#branch_tokens)*
                }
            }
        });
        let candidates = candidates
            .iter()
            .map(|candidate| Literal::u8_unsuffixed(*candidate));
        let body = follower_guard.unwrap_or_else(|| {
            quote! {
                #(#branch_tokens)*
            }
        });
        quote! {
            #(#candidates)|* => { #body }
        }
    });
    // Each byte that can sit before a candidate, with the candidates that can
    // follow it. Once candidates prove dense, a pair scan over these replaces
    // the search for lone candidate bytes.
    let candidate_pairs = plan
        .branches
        .iter()
        .try_fold(Vec::<(u8, Vec<u8>)>::new(), |mut pairs, branch| {
            let openers = bytes_at(branch, branch.candidate_offset.checked_sub(1)?)?;
            for opener in openers {
                let index = if let Some(index) = pairs.iter().position(|(byte, _)| *byte == opener)
                {
                    index
                } else {
                    pairs.push((opener, Vec::new()));
                    pairs.len() - 1
                };
                pairs[index].1.extend(&branch.candidates);
                pairs[index].1.sort_unstable();
                pairs[index].1.dedup();
            }
            Some(pairs)
        })
        .filter(|pairs| {
            pairs.len() <= 8 && pairs.iter().any(|(_, followers)| followers.len() == 1)
        });
    // With probes, `search_from` is the next start to try rather than the
    // next candidate byte.
    let (scanner, candidate_setup, next_candidate, advance) = if let Some((offset, first, second)) =
        shared_header_pair
    {
        let offset = Literal::usize_unsuffixed(offset);
        let first = Literal::u8_unsuffixed(first);
        let second = Literal::u8_unsuffixed(second);
        // Folding only broadens candidates; the original branches still verify every byte.
        (
            quote! {
                const PATH_OPENER_HEADER_OFFSET: usize = #offset;
            },
            TokenStream::new(),
            quote! {
                #rt::find_folded_ascii_pair::<#first, #second, false>(
                    bytes,
                    search_from + PATH_OPENER_HEADER_OFFSET,
                )
                .map(|pair| pair + 1)
            },
            quote! { search_from = candidate - PATH_OPENER_HEADER_OFFSET; },
        )
    } else {
        match &plan.probes {
            Some(probes) => {
                let anchor = Literal::usize_unsuffixed(probes[0].0);
                let probes = probes.iter().map(|(offset, byte)| {
                    let offset = Literal::usize_unsuffixed(*offset);
                    let byte = Literal::u8_unsuffixed(*byte);
                    quote! { (#offset, #byte) }
                });
                (
                    quote! {
                        static PATH_OPENER_PROBES: #rt::ProbeScanner =
                            #rt::ProbeScanner::new(&[#(#probes),*]);
                    },
                    TokenStream::new(),
                    quote! {
                        PATH_OPENER_PROBES
                            .find(bytes, search_from)
                            .map(|start| start + #anchor)
                    },
                    quote! { search_from = candidate + 1 - #anchor; },
                )
            }
            None => {
                if let Some(pairs) = candidate_pairs {
                    let width = Literal::usize_unsuffixed(pairs.len());
                    let openers = pairs
                        .iter()
                        .map(|(opener, _)| Literal::u8_unsuffixed(*opener));
                    let required = pairs
                        .iter()
                        .map(|(_, followers)| match followers.as_slice() {
                            [follower] => Literal::u8_unsuffixed(*follower),
                            _ => Literal::u8_unsuffixed(0),
                        });
                    let followers = pairs.iter().map(|(_, followers)| {
                        let followers = Literal::byte_string(followers);
                        quote! { &#followers[..] }
                    });
                    (
                        quote! {
                            const PATH_OPENER_CANDIDATES: [u8; #candidate_count] = [#(#candidates),*];
                            static PATH_OPENER_PAIRS: #rt::OnceLock<#rt::FixedByteSetScanner<#width>> =
                                #rt::OnceLock::new();

                            fn path_opener_pairs() -> &'static #rt::FixedByteSetScanner<#width> {
                                PATH_OPENER_PAIRS.get_or_init(|| {
                                    #rt::FixedByteSetScanner::new_with_second_sets(
                                        [#(#openers),*],
                                        [#(#required),*],
                                        [#(#followers),*],
                                    )
                                })
                            }
                        },
                        quote! {
                            let mut path_candidates = #rt::PairedByteCandidates::new(
                                bytes,
                                &PATH_OPENER_CANDIDATES,
                                path_opener_pairs,
                            );
                        },
                        quote! { path_candidates.find(search_from) },
                        quote! { search_from = candidate + 1; },
                    )
                } else {
                    let single_candidate_follower = (plan.candidates.len() == 1)
                        .then(|| {
                            let mut mask = 0u128;
                            for branch in &plan.branches {
                                let followers = bytes_at(branch, branch.candidate_offset + 1)?;
                                if followers.is_empty() {
                                    return None;
                                }
                                for byte in followers {
                                    if byte >= 0x80 {
                                        return None;
                                    }
                                    mask |= 1u128 << byte;
                                }
                            }
                            (1..=16).contains(&mask.count_ones()).then_some(mask)
                        })
                        .flatten();
                    if let Some(mask) = single_candidate_follower {
                        let cand = Literal::u8_suffixed(plan.candidates[0]);
                        let mask_lit = Literal::u128_suffixed(mask);
                        (
                            quote! {
                                const PATH_OPENER_SCANNER: #rt::ClassProbeScanner =
                                    #rt::ClassProbeScanner::new(
                                        [(0, #cand), (0, #cand)],
                                        1,
                                        #mask_lit,
                                        false,
                                        ::core::option::Option::None,
                                    );
                            },
                            TokenStream::new(),
                            quote! { PATH_OPENER_SCANNER.find(bytes, search_from) },
                            quote! { search_from = candidate + 1; },
                        )
                    } else {
                        (
                            quote! {
                                const PATH_OPENER_CANDIDATES: [u8; #candidate_count] =
                                    [#(#candidates),*];
                            },
                            TokenStream::new(),
                            quote! { #rt::find_byte_set(bytes, search_from, &PATH_OPENER_CANDIDATES) },
                            quote! { search_from = candidate + 1; },
                        )
                    }
                }
            }
        }
    };
    quote! {
        #scanner

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #long_count
            let mut count = 0usize;
            let mut from = 0usize;
            #terminal_setup
            #candidate_setup
            while from < bytes.len() {
                let mut search_from = from;
                let mut best_match: Option<(usize, usize, usize)> = None;
                while let Some(candidate) = #next_candidate {
                    #terminal_guard
                    if best_match
                        .as_ref()
                        .is_some_and(|(start, _, _)| candidate > start + #max_offset)
                    {
                        break;
                    }
                    match bytes[candidate] {
                        #(#candidate_arms,)*
                        _ => {}
                    }
                    #advance
                }
                if let Some((_, end, _)) = best_match {
                    count += 1;
                    from = end;
                } else {
                    break;
                }
            }
            count
        }
    }
}

pub(super) fn lower_fixed_command_record(
    plan: FixedCommandRecordCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let opts = cx.opts;
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let command = Literal::byte_string(plan.command.as_bytes());
    let token_prefix = Literal::byte_string(plan.token_prefix.as_bytes());
    let bounds = plan.whitespace_bounds.iter().map(|(min, max)| {
        let min = Literal::u32_unsuffixed(*min);
        let max = Literal::u32_unsuffixed(*max);
        quote! { (#min, #max) }
    });
    let quote = Literal::u8_unsuffixed(plan.quote);
    let group_open = Literal::u8_unsuffixed(plan.group_open);
    let group_separator = Literal::u8_unsuffixed(plan.group_separator);
    let group_close = Literal::u8_unsuffixed(plan.group_close);
    let optional_open = Literal::u8_unsuffixed(plan.optional_open);
    let optional_close = Literal::u8_unsuffixed(plan.optional_close);
    let whitespace = em.unit_test(&plan.whitespace, &quote! { ch });
    let dot = em.unit_test(&plan.dot, &quote! { ch });
    let end = match &plan.anchor {
        AnchorKind::End => quote! { pos == bytes.len() },
        AnchorKind::EndZ => {
            let terminator = Literal::u8_unsuffixed(opts.line_terminator);
            quote! { #rt::is_end_z(bytes, pos, #terminator) }
        }
        AnchorKind::EndZAny(set) => {
            let set = char_slice(set);
            quote! { #rt::is_end_z_any(bytes, pos, #set) }
        }
        _ => unreachable!("recognizer accepts only end anchors"),
    };
    quote! {
        static FIXED_COMMAND_RECORD_FINDER: #rt::OnceLock<#rt::Substring> =
            #rt::OnceLock::new();
        static FIXED_COMMAND_RECORD_WHITESPACE: [(u32, u32); 5] =
            [#(#bounds),*];

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            let finder = FIXED_COMMAND_RECORD_FINDER
                .get_or_init(|| #rt::Substring::new(#command));
            #rt::count_fixed_command_record(
                bytes,
                #command,
                finder,
                #token_prefix,
                &FIXED_COMMAND_RECORD_WHITESPACE,
                #quote,
                #group_open,
                #group_separator,
                #group_close,
                #optional_open,
                #optional_close,
                |ch| #whitespace,
                |ch| #dot,
                |pos| #end,
            )
        }
    }
}

pub(super) fn lower_fixed_marker_record(
    plan: FixedMarkerRecordCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let opts = cx.opts;
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let marker = Literal::byte_string(plan.marker.as_bytes());
    let marker_len = Literal::usize_unsuffixed(plan.marker.len());
    let opener = Literal::u8_unsuffixed(plan.opener);
    let type_mask = Literal::u128_suffixed(plan.type_mask);
    let field_separator = Literal::u8_unsuffixed(plan.field_separator);
    let optional_open = Literal::u8_unsuffixed(plan.optional_open);
    let optional_mask = Literal::u128_suffixed(plan.optional_mask);
    let optional_close = Literal::u8_unsuffixed(plan.optional_close);
    let identifier_first_mask = Literal::u128_suffixed(plan.identifier_first_mask);
    let identifier_rest_mask = Literal::u128_suffixed(plan.identifier_rest_mask);
    let message_separator = Literal::u8_unsuffixed(plan.message_separator);
    let whitespace = em.unit_test(&plan.whitespace, &quote! { ch });
    let tail = em.unit_test(&plan.tail, &quote! { ch });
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
        AnchorKind::EndZAny(set) => {
            let set = char_slice(set);
            quote! {
                {
                    let mut end = bytes.len();
                    let mut candidate = bytes.len();
                    for _ in 0..2 {
                        if candidate == 0 {
                            break;
                        }
                        candidate = #rt::prev_pos(bytes, candidate, true);
                        if #rt::is_end_z_any(bytes, candidate, #set) {
                            end = candidate;
                        } else {
                            break;
                        }
                    }
                    end
                }
            }
        }
        _ => unreachable!("recognizer accepts only end anchors"),
    };
    quote! {
        static FIXED_MARKER_RECORD_FINDER: #rt::OnceLock<#rt::Substring> =
            #rt::OnceLock::new();

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            let finder = FIXED_MARKER_RECORD_FINDER
                .get_or_init(|| #rt::Substring::new(#marker));
            let ::core::option::Option::Some(first_marker) = finder.find(bytes, 0) else {
                return 0;
            };
            let anchor_end = #anchor_end;
            let mut tail_floor = anchor_end;
            while tail_floor > 0 {
                let previous = #rt::prev_pos(bytes, tail_floor, true);
                let (ch, _) = #rt::decode_char(bytes, previous);
                if !(#tail) {
                    break;
                }
                tail_floor = previous;
            }
            #rt::count_fixed_marker_record(
                bytes,
                finder,
                first_marker,
                #marker_len,
                #opener,
                #type_mask,
                #field_separator,
                #optional_open,
                #optional_mask,
                #optional_close,
                #identifier_first_mask,
                #identifier_rest_mask,
                #message_separator,
                tail_floor,
                anchor_end,
                |ch| #whitespace,
            )
        }
    }
}

pub(super) fn lower_line_record(
    plan: LineRecordCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let marker = Literal::byte_string(plan.marker.as_bytes());
    let keywords = plan.keywords.iter().map(|keyword| Literal::string(keyword));
    let identifier_first_mask = Literal::u128_suffixed(plan.identifier_first_mask);
    let identifier_rest_mask = Literal::u128_suffixed(plan.identifier_rest_mask);
    let colon = Literal::u8_unsuffixed(plan.colon);
    let line_terminator = Literal::u8_unsuffixed(plan.line_terminator);
    let comparator = Literal::u8_unsuffixed(plan.comparator);
    let suffix = Literal::byte_string(plan.suffix.as_bytes());
    let whitespace = em.unit_test(&plan.whitespace, &quote! { ch });
    let value = em.unit_test(&plan.value, &quote! { ch });
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_line_record(
                bytes,
                #marker,
                &[#(#keywords),*],
                #identifier_first_mask,
                #identifier_rest_mask,
                #colon,
                #line_terminator,
                #comparator,
                #suffix,
                |ch| #whitespace,
                |ch| #value,
            )
        }
    }
}

pub(super) fn lower_deterministic_identifier_field(
    plan: DeterministicIdentifierFieldCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let opts = cx.opts;
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    match plan {
        DeterministicIdentifierFieldCount::Line {
            prefix,
            keyword,
            suffix,
            whitespace,
            word,
        } => {
            let prefix = Literal::byte_string(prefix.as_bytes());
            let keyword = Literal::byte_string(keyword.as_bytes());
            let suffix = Literal::byte_string(suffix.as_bytes());
            let line_terminator = Literal::u8_unsuffixed(opts.line_terminator);
            let whitespace = em.unit_test(&whitespace, &quote! { character });
            let word = em.unit_test(&word, &quote! { character });
            quote! {
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    #rt::count_line_identifier_fields(
                        bytes,
                        #prefix,
                        #keyword,
                        #suffix,
                        #line_terminator,
                        |character| #whitespace,
                        |character| #word,
                    )
                }
            }
        }
        DeterministicIdentifierFieldCount::Parenthesized {
            marker,
            whitespace,
            word,
            open,
            close,
        } => {
            let marker = Literal::byte_string(marker.as_bytes());
            let open = Literal::u8_unsuffixed(open);
            let close = Literal::u8_unsuffixed(close);
            let whitespace = em.unit_test(&whitespace, &quote! { character });
            let word = em.unit_test(&word, &quote! { character });
            quote! {
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    #rt::count_parenthesized_identifier_fields(
                        bytes,
                        #marker,
                        #open,
                        #close,
                        |character| #whitespace,
                        |character| #word,
                    )
                }
            }
        }
    }
}

pub(super) fn lower_whitespace_delimited_suffix(
    plan: WhitespaceDelimitedSuffixCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let delimiter = Literal::u8_unsuffixed(plan.delimiter);
    let body_excluded = Literal::u8_unsuffixed(plan.body_excluded);
    let suffix = Literal::byte_string(plan.suffix.as_bytes());
    let suffix_anchor = Literal::u8_unsuffixed(plan.suffix_anchor);
    let suffix_anchor_offset = Literal::usize_unsuffixed(plan.suffix_anchor_offset);
    let whitespace = em.unit_test(&plan.whitespace, &quote! { ch });
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_whitespace_delimited_suffix(
                bytes,
                #delimiter,
                #body_excluded,
                #suffix,
                #suffix_anchor,
                #suffix_anchor_offset,
                |ch| #whitespace,
            )
        }
    }
}

pub(super) fn lower_paired_block_delimiter(
    plan: PairedBlockDelimiterCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let begin_marker = Literal::byte_string(&plan.begin_marker);
    let begin_prefix = Literal::byte_string(plan.begin_prefix.as_bytes());
    let begin_suffix = Literal::byte_string(plan.begin_suffix.as_bytes());
    let end_marker = Literal::byte_string(&plan.end_marker);
    let end_prefix = Literal::byte_string(plan.end_prefix.as_bytes());
    let end_suffix = Literal::byte_string(plan.end_suffix.as_bytes());
    let label = em.class_test(&plan.label, &quote! { ch });
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_paired_block_delimiters(
                bytes,
                #begin_marker,
                #begin_prefix,
                #begin_suffix,
                #end_marker,
                #end_prefix,
                #end_suffix,
                |ch| #label,
            )
        }
    }
}

pub(super) fn lower_keyword_token_tail(
    plan: KeywordTokenTailCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let keyword = Literal::byte_string(plan.keyword.as_bytes());
    let keyword_len = Literal::usize_unsuffixed(plan.keyword.len());
    let keyword_advance = Literal::usize_unsuffixed(
        (1..plan.keyword.len())
            .find(|&shift| {
                plan.keyword.as_bytes()[shift..]
                    == plan.keyword.as_bytes()[..plan.keyword.len() - shift]
            })
            .unwrap_or(plan.keyword.len()),
    );
    let whitespace_test = em.unit_test(&plan.whitespace, &quote! { ch });
    let token_test = em.unit_test(&plan.token, &quote! { ch });
    let unit_ascii_mask = |unit: &SingleUnit| -> Option<u128> {
        let SingleUnit::Set(cc) = unit else {
            return None;
        };
        if !crate::emit::scan::class_ascii_membership_exact(cc) {
            return None;
        }
        let mut mask = 0u128;
        for b in 0u8..128 {
            if cc.contains(b as char) {
                mask |= 1u128 << b;
            }
        }
        Some(mask)
    };
    let ws_ascii_hit = if let Some(mask) = unit_ascii_mask(&plan.whitespace) {
        let mask = Literal::u128_suffixed(mask);
        quote! { ((#mask >> byte) & 1) != 0 }
    } else {
        quote! {
            let ch = byte as char;
            #whitespace_test
        }
    };
    let tok_ascii_hit = if let Some(mask) = unit_ascii_mask(&plan.token) {
        let mask = Literal::u128_suffixed(mask);
        quote! { ((#mask >> byte) & 1) != 0 }
    } else {
        quote! {
            let ch = byte as char;
            #token_test
        }
    };
    let whitespace_min = Literal::u32_unsuffixed(plan.whitespace_min);
    let token_min = Literal::u32_unsuffixed(plan.token_min);
    let skip_non_whitespace = (plan.whitespace_min == 1).then(|| {
        quote! {
            if consecutive_ws_misses > 0 && start.saturating_sub(last_ws_miss) <= 16 {
                consecutive_ws_misses += 1;
            } else {
                consecutive_ws_misses = 1;
            }
            last_ws_miss = start;
            if consecutive_ws_misses >= 8 {
                consecutive_ws_misses = 0;
                let mut boundary = pos;
                while boundary < bytes.len() {
                    let byte = bytes[boundary];
                    if byte < 0x80 {
                        if #ws_ascii_hit {
                            break;
                        }
                        boundary += 1;
                    } else {
                        let (ch, char_len) = #rt::decode_char(bytes, boundary);
                        if #whitespace_test {
                            break;
                        }
                        boundary += char_len;
                    }
                }
                if boundary == bytes.len() {
                    break;
                }
                if boundary >= #keyword_len {
                    let boundary_start = boundary - #keyword_len;
                    if boundary_start > start
                        && bytes[boundary_start..boundary].eq(#keyword)
                    {
                        from = boundary_start;
                        continue;
                    }
                }
                from = boundary;
                continue;
            }
        }
    });
    let (ws_loop, ws_short) = if plan.whitespace_min == 1 {
        (
            quote! {
                let ws_start = pos;
                while pos < bytes.len() {
                    let byte = bytes[pos];
                    if byte < 0x80 {
                        if !(#ws_ascii_hit) {
                            break;
                        }
                        pos += 1;
                    } else {
                        let (ch, char_len) = #rt::decode_char(bytes, pos);
                        if !(#whitespace_test) {
                            break;
                        }
                        pos += char_len;
                    }
                }
            },
            quote! { pos == ws_start },
        )
    } else {
        (
            quote! {
                let mut whitespace_count = 0u32;
                while pos < bytes.len() {
                    let byte = bytes[pos];
                    if byte < 0x80 {
                        if !(#ws_ascii_hit) {
                            break;
                        }
                        pos += 1;
                    } else {
                        let (ch, char_len) = #rt::decode_char(bytes, pos);
                        if !(#whitespace_test) {
                            break;
                        }
                        pos += char_len;
                    }
                    whitespace_count += 1;
                }
            },
            quote! { whitespace_count < #whitespace_min },
        )
    };
    let (tok_loop, tok_short) = if plan.token_min == 1 {
        (
            quote! {
                let tok_start = pos;
                while pos < bytes.len() {
                    let byte = bytes[pos];
                    if byte < 0x80 {
                        if !(#tok_ascii_hit) {
                            break;
                        }
                        pos += 1;
                    } else {
                        let (ch, char_len) = #rt::decode_char(bytes, pos);
                        if !(#token_test) {
                            break;
                        }
                        pos += char_len;
                    }
                }
            },
            quote! { pos == tok_start },
        )
    } else {
        (
            quote! {
                let mut token_count = 0u32;
                while pos < bytes.len() {
                    let byte = bytes[pos];
                    if byte < 0x80 {
                        if !(#tok_ascii_hit) {
                            break;
                        }
                        pos += 1;
                    } else {
                        let (ch, char_len) = #rt::decode_char(bytes, pos);
                        if !(#token_test) {
                            break;
                        }
                        pos += char_len;
                    }
                    token_count += 1;
                }
            },
            quote! { token_count < #token_min },
        )
    };
    let miss_state = (plan.whitespace_min == 1).then(|| {
        quote! {
            let mut consecutive_ws_misses = 0u32;
            let mut last_ws_miss = 0usize;
        }
    });
    let reset_miss_state = (plan.whitespace_min == 1).then(|| {
        quote! {
            consecutive_ws_misses = 0;
        }
    });
    quote! {
        static KEYWORD_TOKEN_FINDER: #rt::OnceLock<#rt::Substring> =
            #rt::OnceLock::new();

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            let finder = KEYWORD_TOKEN_FINDER.get_or_init(|| #rt::Substring::new(#keyword));
            let mut count = 0usize;
            let mut from = 0usize;
            #miss_state
            while let Some(start) = finder.find(bytes, from) {
                let mut pos = start + #keyword_len;
                #ws_loop
                if #ws_short {
                    #skip_non_whitespace
                    from = start + #keyword_advance;
                    continue;
                }
                #reset_miss_state
                #tok_loop
                if #tok_short {
                    from = start + #keyword_advance;
                    continue;
                }
                count += 1;
                from = pos;
            }
            count
        }
    }
}

pub(super) fn lower_folded_prefixed_ascii_tail(
    plan: FoldedPrefixedAsciiTailCount,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let utf8_lit = !cx.opts.bytes;
    let fold_sensitive_mask = plan.branches.iter().fold(0u128, |mask, branch| {
        branch.prefix.bytes().fold(mask, |mask, byte| {
            mask | (1u128 << byte.to_ascii_lowercase())
        })
    });
    let fold_sensitive_mask = Literal::u128_suffixed(fold_sensitive_mask);
    let mut lead_bytes = plan
        .branches
        .iter()
        .flat_map(|branch| {
            let lead = branch.prefix.as_bytes()[0];
            [lead.to_ascii_lowercase(), lead.to_ascii_uppercase()]
        })
        .collect::<Vec<_>>();
    lead_bytes.sort_unstable();
    lead_bytes.dedup();
    let opener_a = Literal::u8_unsuffixed(lead_bytes.first().copied().unwrap_or(0));
    let opener_b = Literal::u8_unsuffixed(lead_bytes.get(1).copied().unwrap_or(0));
    let two_openers = lead_bytes.len() == 2;
    let lead_bytes_len = Literal::usize_unsuffixed(lead_bytes.len());
    let lead_bytes = lead_bytes.iter().map(|byte| Literal::u8_unsuffixed(*byte));
    let branches = plan
        .branches
        .iter()
        .map(|branch| {
            let prefix = Literal::byte_string(branch.prefix.as_bytes());
            let whitespace = branch.whitespace;
            let class_mask = Literal::u128_suffixed(branch.class_mask);
            let non_ascii_tail = Literal::u8_unsuffixed(branch.non_ascii_tail);
            let min = Literal::usize_unsuffixed(branch.min as usize);
            quote! {
                #rt::FoldedPrefixedAsciiTail {
                    prefix: #prefix,
                    whitespace: #whitespace,
                    class_mask: #class_mask,
                    non_ascii_tail: #non_ascii_tail,
                    min: #min,
                }
            }
        })
        .collect::<Vec<_>>();
    let supports_non_ascii_tail = plan
        .branches
        .iter()
        .all(|branch| branch.non_ascii_tail != 3 && !branch.whitespace);
    let common_shape = plan.branches.len() >= 4
        && plan.branches.iter().all(|branch| {
            branch.prefix.len() >= 3
                && branch.prefix.as_bytes().last() == plan.branches[0].prefix.as_bytes().last()
                && branch.whitespace == plan.branches[0].whitespace
                && branch.class_mask == plan.branches[0].class_mask
                && branch.non_ascii_tail == plan.branches[0].non_ascii_tail
                && branch.min == plan.branches[0].min
        })
        && {
            let mut dispatches = plan
                .branches
                .iter()
                .map(|branch| {
                    (
                        branch.prefix.as_bytes()[0],
                        branch.prefix.as_bytes()[1].to_ascii_lowercase(),
                    )
                })
                .collect::<Vec<_>>();
            dispatches.sort_unstable();
            dispatches.dedup();
            dispatches.len() == plan.branches.len()
        };
    let use_opened_scan = common_shape && two_openers;
    if use_opened_scan {
        return quote! {
            static FOLDED_PREFIXED_ASCII_BRANCHES: &[#rt::FoldedPrefixedAsciiTail] =
                &[#(#branches),*];

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #rt::count_folded_opened_ascii_tails(
                    bytes,
                    #opener_a,
                    #opener_b,
                    FOLDED_PREFIXED_ASCII_BRANCHES,
                )
            }
        };
    }
    let prefixes = plan
        .branches
        .iter()
        .map(|branch| Literal::string(&branch.prefix))
        .collect::<Vec<_>>();
    quote! {
        static FOLDED_PREFIXED_ASCII_FINDER: #rt::OnceLock<#rt::CiTeddy> =
            #rt::OnceLock::new();
        static FOLDED_PREFIXED_ASCII_BRANCHES: &[#rt::FoldedPrefixedAsciiTail] =
            &[#(#branches),*];
        static FOLDED_PREFIXED_ASCII_LEADS: [u8; #lead_bytes_len] =
            [#(#lead_bytes),*];

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            let finder = FOLDED_PREFIXED_ASCII_FINDER.get_or_init(|| {
                #rt::CiTeddy::new(&[#(#prefixes),*])
                    .expect("validated folded prefix set")
            });
            if !#rt::is_ascii(bytes) {
                if #supports_non_ascii_tail
                    && !#rt::contains_folded_ascii_lead(bytes, #fold_sensitive_mask)
                {
                    return #rt::count_folded_prefixed_ascii_tails(
                        bytes,
                        finder,
                        &FOLDED_PREFIXED_ASCII_LEADS,
                        FOLDED_PREFIXED_ASCII_BRANCHES,
                    );
                }
                return #rt::count_spans(bytes, #utf8_lit, MIN_LEN, |bytes, from| {
                    run_from(bytes, from).map(|(start, end, _)| (start, end))
                });
            }
            #rt::count_folded_prefixed_ascii_tails(
                bytes,
                finder,
                &FOLDED_PREFIXED_ASCII_LEADS,
                FOLDED_PREFIXED_ASCII_BRANCHES,
            )
        }
    }
}

pub(super) fn lower_folded_keyword_delimited(
    plan: FoldedKeywordDelimitedCount,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let keyword = Literal::string(&plan.keyword);
    let opener = Literal::u8_unsuffixed(plan.opener);
    let closer = Literal::u8_unsuffixed(plan.closer);
    let whitespace = |builtin: Builtin, character: TokenStream| match builtin {
        Builtin::Space => quote! { #rt::is_space(#character) },
        Builtin::PythonSpace => quote! { #rt::is_space_python(#character) },
        Builtin::AsciiSpace => {
            quote! { ::core::matches!(#character, ' ' | '\t' | '\n' | '\r' | '\u{0B}' | '\u{0C}') }
        }
        _ => unreachable!("folded keyword delimiter accepts only whitespace builtins"),
    };
    let leading_whitespace = whitespace(plan.leading_whitespace, quote! { character });
    let trailing_whitespace = whitespace(plan.trailing_whitespace, quote! { character });
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_folded_keyword_delimited(
                bytes,
                #keyword.as_bytes(),
                #opener,
                #closer,
                |character| #leading_whitespace,
                |character| #trailing_whitespace,
            )
        }
    }
}

pub(super) fn lower_folded_keyword_suffix(
    plan: FoldedKeywordSuffixCount,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let utf8_lit = !cx.opts.bytes;
    let keyword = Literal::string(&plan.keyword);
    let keyword_len = Literal::usize_unsuffixed(plan.keyword.len());
    let suffixes = plan
        .suffixes
        .iter()
        .map(|suffix| Literal::byte_string(suffix.as_bytes()));
    let fold_sensitive_mask = plan.keyword.bytes().fold(0u128, |mask, byte| {
        mask | (1u128 << byte.to_ascii_lowercase())
    });
    let fold_sensitive_mask = Literal::u128_suffixed(fold_sensitive_mask);
    quote! {
        static FOLDED_KEYWORD_FINDER: #rt::OnceLock<#rt::CiSubstring> =
            #rt::OnceLock::new();
        static FOLDED_KEYWORD_SUFFIXES: &[&[u8]] = &[#(#suffixes),*];

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            let finder = FOLDED_KEYWORD_FINDER
                .get_or_init(|| #rt::CiSubstring::new(#keyword));
            if !#rt::is_ascii(bytes) {
                if finder.find(bytes, 0).is_none()
                    && !#rt::contains_folded_ascii_lead(bytes, #fold_sensitive_mask)
                {
                    return 0;
                }
                return #rt::count_spans(bytes, #utf8_lit, MIN_LEN, |bytes, from| {
                    run_from(bytes, from).map(|(start, end, _)| (start, end))
                });
            }
            #rt::count_folded_keyword_suffixes(
                bytes,
                finder,
                #keyword_len,
                FOLDED_KEYWORD_SUFFIXES,
            )
        }
    }
}

pub(super) fn lower_labeled_numeric_identifier(
    plan: LabeledNumericIdentifierCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let label = Literal::string(&plan.labels[0]);
    let case_insensitive = plan.case_insensitive;
    let probe_char_index = Literal::usize_unsuffixed(plan.probe_char_index);
    let probe_variants = plan
        .probe_variants
        .iter()
        .map(|variant| Literal::byte_string(variant.as_bytes()));
    let probe_lengths = plan
        .probe_variants
        .iter()
        .map(|variant| Literal::usize_unsuffixed(variant.len()));
    let punctuation_len = Literal::usize_unsuffixed(plan.punctuation.len());
    let punctuation = plan
        .punctuation
        .iter()
        .map(|byte| Literal::u8_unsuffixed(*byte));
    let numeric_prefix = Literal::byte_string(plan.numeric_prefix.as_bytes());
    let leading_whitespace = em.class_test(&plan.leading_whitespace, &quote! { character });
    let trailing_whitespace = em.class_test(&plan.trailing_whitespace, &quote! { character });
    let start_boundary = plan.start_boundary.map_or_else(
        || quote! { (|_, _| true) as fn(&[u8], usize) -> bool },
        |boundary| boundary_test(boundary, &quote! { bytes }, &quote! { start }, rt),
    );
    let end_boundary = plan.end_boundary.map_or_else(
        || quote! { (|_, _| true) as fn(&[u8], usize) -> bool },
        |boundary| boundary_test(boundary, &quote! { bytes }, &quote! { end }, rt),
    );
    let fields = plan.fields.iter().map(|field| {
        let class = em.class_test(&field.class, &quote! { character });
        let ascii_mask = (0u8..0x80).fold(0u128, |mask, byte| {
            mask | (u128::from(field.class.contains(byte as char)) << byte)
        });
        let ascii_mask = Literal::u128_suffixed(ascii_mask);
        let min = Literal::u32_unsuffixed(field.min);
        let max = Literal::u32_unsuffixed(field.max);
        quote! {
            #rt::LabeledNumericField {
                ascii_mask: #ascii_mask,
                min: #min,
                max: #max,
                predicate: (|character| #class) as fn(char) -> bool,
            }
        }
    });
    let separators = plan
        .separators
        .iter()
        .map(|separator| Literal::byte_string(separator.as_bytes()));
    let start_boundary = if plan.start_boundary.is_some() {
        quote! {
            (|bytes, start| #start_boundary) as fn(&[u8], usize) -> bool
        }
    } else {
        start_boundary
    };
    let end_boundary = if plan.end_boundary.is_some() {
        quote! {
            (|bytes, end| #end_boundary) as fn(&[u8], usize) -> bool
        }
    } else {
        end_boundary
    };
    if !case_insensitive && plan.labels.len() > 1 {
        let labels = plan
            .labels
            .iter()
            .map(|label| Literal::byte_string(label.as_bytes()));
        let first = plan.labels[0].as_bytes();
        let common_prefix_len = (0..first.len())
            .take_while(|&index| {
                plan.labels
                    .iter()
                    .all(|label| label.as_bytes().get(index) == Some(&first[index]))
            })
            .count();
        let opener = Literal::byte_string(&first[..common_prefix_len]);
        let (probe_offset, probe) = first[..common_prefix_len]
            .iter()
            .enumerate()
            .min_by_key(|(_, byte)| byte_rank(**byte))
            .map(|(offset, byte)| (offset, *byte))
            .expect("finite exact labels have a common opener");
        let probe_offset = Literal::usize_unsuffixed(probe_offset);
        let probe = Literal::u8_unsuffixed(probe);
        return quote! {
            static LABELED_NUMERIC_LABELS: &[&[u8]] = &[#(#labels),*];
            static LABELED_NUMERIC_PUNCTUATION: [u8; #punctuation_len] =
                [#(#punctuation),*];
            static LABELED_NUMERIC_FIELDS: &[#rt::LabeledNumericField] = &[#(#fields),*];
            static LABELED_NUMERIC_SEPARATORS: &[&[u8]] = &[#(#separators),*];

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #rt::count_exact_labeled_numeric_identifiers(
                    bytes,
                    #opener,
                    #probe,
                    #probe_offset,
                    LABELED_NUMERIC_LABELS,
                    &LABELED_NUMERIC_PUNCTUATION,
                    #numeric_prefix,
                    LABELED_NUMERIC_FIELDS,
                    LABELED_NUMERIC_SEPARATORS,
                    (|character| #leading_whitespace) as fn(char) -> bool,
                    (|character| #trailing_whitespace) as fn(char) -> bool,
                    #start_boundary,
                    #end_boundary,
                )
            }
        };
    }
    quote! {
        static LABELED_NUMERIC_FINDERS: #rt::OnceLock<::std::vec::Vec<#rt::Substring>> =
            #rt::OnceLock::new();
        static LABELED_NUMERIC_PUNCTUATION: [u8; #punctuation_len] =
            [#(#punctuation),*];
        static LABELED_NUMERIC_FIELDS: &[#rt::LabeledNumericField] = &[#(#fields),*];
        static LABELED_NUMERIC_SEPARATORS: &[&[u8]] = &[#(#separators),*];
        static LABELED_NUMERIC_PROBE_LENGTHS: &[usize] = &[#(#probe_lengths),*];

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            let finders = LABELED_NUMERIC_FINDERS.get_or_init(|| {
                ::std::vec![#(#rt::Substring::new(#probe_variants)),*]
            });
            #rt::count_labeled_numeric_identifiers(
                bytes,
                #label,
                #case_insensitive,
                #probe_char_index,
                finders,
                LABELED_NUMERIC_PROBE_LENGTHS,
                &LABELED_NUMERIC_PUNCTUATION,
                #numeric_prefix,
                LABELED_NUMERIC_FIELDS,
                LABELED_NUMERIC_SEPARATORS,
                (|character| #leading_whitespace) as fn(char) -> bool,
                (|character| #trailing_whitespace) as fn(char) -> bool,
                #start_boundary,
                #end_boundary,
            )
        }
    }
}

pub(super) fn lower_bounded_numeric_suffix(
    plan: BoundedNumericSuffixCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let memo_decl = cx.memo_decl;
    let entry_arg = cx.entry_arg;
    let em = &mut *cx.emitter;
    let separators = plan
        .separators
        .iter()
        .map(|byte| Literal::u8_unsuffixed(*byte));
    let suffixes = plan.suffixes.iter().map(|suffix| {
        let suffix = Literal::byte_string(suffix.as_bytes());
        quote! {
            if candidate_end.is_none()
                && suffix_at + #suffix.len() <= bytes.len()
                && bytes[suffix_at..suffix_at + #suffix.len()]
                    .eq_ignore_ascii_case(#suffix)
            {
                candidate_end = ::core::option::Option::Some(suffix_at + #suffix.len());
            }
        }
    });
    let first_digit = em.class_test(&plan.first_digit, &quote! { ch });
    let second_digit = em.class_test(&plan.second_digit, &quote! { ch });
    let whitespace = em.class_test(&plan.whitespace, &quote! { ch });
    let at_boundary = boundary_test(
        plan.boundary,
        &quote! { bytes },
        &quote! { candidate_start },
        rt,
    );
    quote! {
        static TIME_SEPARATORS: &[u8] = &[#(#separators),*];

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #memo_decl
            let mut count = 0;
            let mut from = 0;
            'candidates: while from < bytes.len() {
                let separator = #rt::scan_to(bytes, from, TIME_SEPARATORS);
                if separator == bytes.len() {
                    break;
                }
                if separator == 0 {
                    from = separator + 1;
                    continue;
                }
                let one_digit_start = #rt::prev_char_boundary(bytes, separator);
                let (ch, _) = #rt::decode_char(bytes, one_digit_start);
                if !(#first_digit) {
                    from = separator + 1;
                    continue;
                }
                let candidate_start = if one_digit_start > 0 {
                    let two_digit_start = #rt::prev_char_boundary(bytes, one_digit_start);
                    let (ch, _) = #rt::decode_char(bytes, two_digit_start);
                    if #first_digit && {
                        let candidate_start = two_digit_start;
                        #at_boundary
                    } {
                        two_digit_start
                    } else {
                        let candidate_start = one_digit_start;
                        if !(#at_boundary) {
                            from = separator + 1;
                            continue;
                        }
                        one_digit_start
                    }
                } else {
                    let candidate_start = one_digit_start;
                    if !(#at_boundary) {
                        from = separator + 1;
                        continue;
                    }
                    one_digit_start
                };
                let mut suffix_at = separator + 1;
                for _ in 0..2 {
                    if suffix_at >= bytes.len() {
                        from = separator + 1;
                        continue 'candidates;
                    }
                    let (ch, width) = #rt::decode_char(bytes, suffix_at);
                    if !(#second_digit) {
                        from = separator + 1;
                        continue 'candidates;
                    }
                    suffix_at += width;
                }
                while suffix_at < bytes.len() {
                    let (ch, width) = #rt::decode_char(bytes, suffix_at);
                    if !(#whitespace) {
                        break;
                    }
                    suffix_at += width;
                }
                let mut candidate_end = ::core::option::Option::None;
                #(#suffixes)*
                if candidate_end.is_none()
                    && bytes.get(suffix_at).is_some_and(|byte| byte.is_ascii())
                {
                    from = separator + 1;
                    continue;
                }
                let mut caps: Caps = [::core::option::Option::None; NCAPS];
                if let ::core::option::Option::Some(end) =
                    (#entry_arg)(bytes, &mut caps, candidate_start)
                {
                    count += 1;
                    from = end;
                } else {
                    from = separator + 1;
                }
            }
            count
        }
    }
}

pub(super) fn lower_unicode_folded_alternation(
    plan: UnicodeFoldedAlternationCount,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let prefixes = plan.prefixes.iter().map(|s| Literal::byte_string(s));
    let masks = plan.masks.iter().map(|&mask| Literal::u64_unsuffixed(mask));
    let branches = plan.branches.iter().enumerate().map(|(index, branch)| {
        let skip = if branch[..2]
            .iter()
            .all(|class| class.iter().all(|variant| variant.len() == 2))
        {
            2
        } else {
            0
        };
        let offset = skip * 2;
        let checks = branch.iter().skip(skip).map(|variants| {
            if variants.iter().all(|variant| variant.len() == 2) {
                let words = variants.iter().map(|variant| {
                    let bytes = variant.as_bytes();
                    Literal::u16_unsuffixed(u16::from_le_bytes([bytes[0], bytes[1]]))
                });
                quote! {
                    let pair = bytes.get(at..at + 2)?;
                    let word = u16::from_le_bytes([pair[0], pair[1]]);
                    if !matches!(word, #(#words)|*) {
                        return None;
                    }
                    at += 2;
                }
            } else if variants.iter().all(|variant| variant.len() == 1) {
                let bytes = variants
                    .iter()
                    .map(|variant| Literal::u8_unsuffixed(variant.as_bytes()[0]));
                quote! {
                    if !matches!(bytes.get(at), #(Some(&#bytes))|*) {
                        return None;
                    }
                    at += 1;
                }
            } else {
                let mut alternatives = variants.iter();
                let first = alternatives.next().expect("nonempty literal class");
                let first_len = first.len();
                let first = Literal::byte_string(first.as_bytes());
                let rest = alternatives.map(|variant| {
                    let length = variant.len();
                    let bytes = Literal::byte_string(variant.as_bytes());
                    quote! { else if bytes[at..].starts_with(#bytes) { at += #length; } }
                });
                quote! {
                    if bytes[at..].starts_with(#first) {
                        at += #first_len;
                    } #(#rest)* else {
                        return None;
                    }
                }
            }
        });
        quote! {
            #index => {
                let mut at = start + #offset;
                #(#checks)*
                Some(at)
            }
        }
    });
    quote! {
        static FOLDED_PREFIX_SET: #rt::OnceLock<#rt::FoldedPrefixSet> = #rt::OnceLock::new();
        #[inline]
        fn verify_folded_prefix(bytes: &[u8], start: usize, branch: usize) -> Option<usize> {
            match branch {
                #(#branches,)*
                _ => None,
            }
        }
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            FOLDED_PREFIX_SET.get_or_init(|| {
                #rt::FoldedPrefixSet::new(
                    &[#(#prefixes),*],
                    &[#(#masks),*],
                    verify_folded_prefix,
                )
            }).count(bytes)
        }
    }
}

pub(super) fn lower_alternation_prefix(
    prefixes: &[String],
    case_insensitive: bool,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let required_count_guard = cx.required_count_guard;
    let branch_byte_guard = if !case_insensitive && cx.opts.heuristics && !cx.opts.bytes {
        fn peel(node: &Node) -> &Node {
            match node {
                Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
                _ => node,
            }
        }
        let shared_prefix_bytes = |byte: u8| {
            prefixes
                .iter()
                .all(|prefix| prefix.as_bytes().contains(&byte))
        };
        if let Node::Alternate(branches) = peel(cx.reverse_count_root) {
            let picked = branches
                .iter()
                .map(|branch| {
                    required_ascii_bytes(branch)
                        .into_iter()
                        .filter(|&byte| !shared_prefix_bytes(byte))
                        .min_by_key(|&byte| byte_rank(byte))
                })
                .collect::<Option<Vec<u8>>>();
            if let Some(mut needles) = picked {
                needles.sort_unstable();
                needles.dedup();
                if (1..=3).contains(&needles.len()) {
                    let needles = needles.into_iter().map(Literal::u8_suffixed);
                    quote! {
                        if #rt::find_byte_set(bytes, 0, &[#(#needles),*]).is_none() {
                            return 0;
                        }
                    }
                } else {
                    TokenStream::new()
                }
            } else {
                TokenStream::new()
            }
        } else {
            TokenStream::new()
        }
    } else {
        TokenStream::new()
    };
    let memo_decl = cx.memo_decl;
    let entry_arg = cx.entry_arg;
    let invocation_decl = cx
        .emitter
        .invocation_start
        .map(|_| quote! { let mut invocation_start = 0; });
    let invocation_advance = cx
        .emitter
        .invocation_start
        .map(|_| quote! { invocation_start = end; });
    let em = &mut *cx.emitter;
    let mut definitions = Vec::new();
    let mut preparations = Vec::new();
    let mut probes = Vec::new();
    let mut candidate_guard = TokenStream::new();
    if case_insensitive {
        for chunk in prefixes.chunks(8) {
            let cell = em.fresh("prefix_teddy");
            let finder = em.fresh("prefix_finder");
            let values = chunk.iter().map(|prefix| Literal::string(prefix));
            definitions.push(quote! {
                static #cell: #rt::OnceLock<#rt::CiTeddy> = #rt::OnceLock::new();
            });
            preparations.push(quote! {
                let #finder = #cell.get_or_init(|| {
                    #rt::CiTeddy::new(&[#(#values),*])
                        .expect("validated multi-prefix candidate set")
                });
            });
            probes.push(quote! {
                if let ::core::option::Option::Some((start, _)) = #finder.find(bytes, from) {
                    candidate = ::core::option::Option::Some(
                        candidate.map_or(start, |current: usize| current.min(start))
                    );
                }
            });
        }
    } else {
        let first_cell = em.fresh("prefix_first");
        let first_finder = em.fresh("prefix_first_finder");
        let second_cell = em.fresh("prefix_second");
        let second_finder = em.fresh("prefix_second_finder");
        let third_table = em.fresh("prefix_third");
        let mut first = prefixes
            .iter()
            .map(|prefix| prefix.as_bytes()[0])
            .collect::<Vec<_>>();
        let mut second = prefixes
            .iter()
            .map(|prefix| prefix.as_bytes()[1])
            .collect::<Vec<_>>();
        first.sort_unstable();
        first.dedup();
        second.sort_unstable();
        second.dedup();
        let first = first.iter().map(|byte| {
            let byte = Literal::u8_unsuffixed(*byte);
            quote! { (#byte, #byte) }
        });
        let second = second.iter().map(|byte| {
            let byte = Literal::u8_unsuffixed(*byte);
            quote! { (#byte, #byte) }
        });
        let third = (0u8..0x80)
            .map(|byte| prefixes.iter().any(|prefix| prefix.as_bytes()[2] == byte))
            .collect::<Vec<_>>();
        definitions.push(quote! {
            static #first_cell: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
            static #second_cell: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
            static #third_table: [bool; 128] = [#(#third),*];
        });
        preparations.push(quote! {
            let #first_finder = #first_cell.get_or_init(|| {
                #rt::RangeScanner::new(&[#(#first),*], false)
            });
            let #second_finder = #second_cell.get_or_init(|| {
                #rt::RangeScanner::new(&[#(#second),*], false)
            });
        });
        probes.push(quote! {
            if let ::core::option::Option::Some(start) =
                #first_finder.find_pair(#second_finder, bytes, from)
            {
                candidate = ::core::option::Option::Some(start);
            }
        });
        candidate_guard = quote! {
            if start + 2 >= bytes.len()
                || bytes[start + 2] >= 0x80
                || !#third_table[bytes[start + 2] as usize]
            {
                from = start + 1;
                continue;
            }
        };
    }
    let verify = quote! {
        {
            let mut caps: Caps = [::core::option::Option::None; NCAPS];
            (#entry_arg)(bytes, &mut caps, start)
        }
    };
    quote! {
        #(#definitions)*

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #branch_byte_guard
            #required_count_guard
            #(#preparations)*
            #memo_decl
            #invocation_decl
            let mut count = 0;
            let mut from = 0;
            loop {
                let mut candidate = ::core::option::Option::None;
                #(#probes)*
                let ::core::option::Option::Some(start) = candidate else {
                    break;
                };
                #candidate_guard
                if let ::core::option::Option::Some(end) = #verify {
                    count += 1;
                    from = end;
                    #invocation_advance
                } else {
                    from = start + #rt::decode_char(bytes, start).1;
                }
            }
            count
        }
    }
}

pub(super) fn fixed_terminal_candidate_guard(
    plan: &FixedOpenerFieldCount,
    rt: &TokenStream,
) -> TokenStream {
    if !fixed_terminal_alternatives(&plan.branches) {
        return TokenStream::new();
    }
    let prefix = plan
        .anchors
        .iter()
        .min_by_key(|literal| literal.len())
        .expect("fixed terminal alternatives have openers");
    let single = |byte: u8| {
        if byte.is_ascii() {
            (1u128 << byte, false)
        } else {
            (0, true)
        }
    };
    let successors = plan
        .branches
        .iter()
        .try_fold((0u128, false), |(ascii, high), branch| {
            let Some(FixedFieldPiecePlan::Literal(opener)) = branch.pieces.first() else {
                return None;
            };
            let next = if let Some(&byte) = opener.get(prefix.len()) {
                single(byte)
            } else {
                let mut next = None;
                for piece in branch.pieces.iter().skip(1) {
                    match piece {
                        FixedFieldPiecePlan::Literal(literal) => {
                            next = Some(single(*literal.first()?));
                            break;
                        }
                        FixedFieldPiecePlan::Run { max: 0, .. } => {}
                        FixedFieldPiecePlan::Run {
                            ascii_mask,
                            ascii_only,
                            min: 1..,
                            ..
                        } => {
                            next = Some((*ascii_mask, !ascii_only));
                            break;
                        }
                        FixedFieldPiecePlan::Run { .. } => return None,
                    }
                }
                next?
            };
            Some((ascii | next.0, high | next.1))
        });
    let Some((ascii, high)) = successors else {
        return TokenStream::new();
    };
    if ascii == u128::MAX && high {
        return TokenStream::new();
    }
    let last = prefix.len() - 1;
    let first_byte = Literal::u8_unsuffixed(prefix[0]);
    let last_byte = Literal::u8_unsuffixed(prefix[last]);
    let last = Literal::usize_unsuffixed(last);
    let length = Literal::usize_unsuffixed(prefix.len());
    let prefix = Literal::byte_string(prefix);
    let ascii = Literal::u128_suffixed(ascii);
    quote! {
        static FIXED_TERMINAL_PREFIX: #rt::OnceLock<#rt::Substring> =
            #rt::OnceLock::new();
        static FIXED_TERMINAL_PROBE: #rt::ClassProbeScanner =
            #rt::ClassProbeScanner::new(
                [(0, #first_byte), (#last, #last_byte)],
                #length, #ascii, #high, ::core::option::Option::None,
            );
        let terminal_prefix = FIXED_TERMINAL_PREFIX
            .get_or_init(|| #rt::Substring::new_count_prefix(#prefix));
        let mut terminal_from = 0usize;
        let mut rejected = 0usize;
        let terminal_start = loop {
            let candidate = if rejected < 2 {
                terminal_prefix.find(bytes, terminal_from)
            } else {
                FIXED_TERMINAL_PROBE.find(bytes, terminal_from)
            };
            let ::core::option::Option::Some(candidate) = candidate else {
                return 0;
            };
            let ::core::option::Option::Some(&next) = bytes.get(candidate + #length) else {
                return 0;
            };
            if if next.is_ascii() { (#ascii >> next) & 1 != 0 } else { #high } {
                break candidate;
            }
            terminal_from = candidate + 1;
            rejected += 1;
        };
        let bytes = &bytes[terminal_start..];
    }
}

pub(super) fn excluded_ascii(class: &CharClass) -> Option<Vec<u8>> {
    if !class.negated || class.has_ops() {
        return None;
    }
    let mut excluded = class
        .items
        .iter()
        .map(|item| match item {
            ClassItem::Range(lo, hi) if lo == hi && lo.is_ascii() => Some(*lo as u8),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()?;
    excluded.sort_unstable();
    excluded.dedup();
    Some(excluded)
}

pub(super) fn lower_byte_opener_fields(
    plan: &FixedOpenerFieldCount,
    rt: &TokenStream,
) -> Option<TokenStream> {
    if !(2..=3).contains(&plan.branches.len()) {
        return None;
    }
    let mut openers = Vec::new();
    let mut arms = Vec::new();
    for branch in &plan.branches {
        let Some(FixedFieldPiecePlan::Literal(opener)) = branch.pieces.first() else {
            return None;
        };
        let [opener] = opener.as_slice() else {
            return None;
        };
        if !opener.is_ascii()
            || branch.anchor_piece != 0
            || ![3, 5, 7].contains(&branch.pieces.len())
        {
            return None;
        }
        openers.push(*opener);
        let mut verification = Vec::new();
        for pair in branch.pieces[1..].chunks_exact(2) {
            let [
                FixedFieldPiecePlan::Run {
                    unit,
                    min,
                    max: INFINITE,
                    ..
                },
                FixedFieldPiecePlan::Literal(literal),
            ] = pair
            else {
                return None;
            };
            if *min > 1 || literal.is_empty() || literal.len() > 32 {
                return None;
            }
            let excluded = match unit {
                SingleUnit::Notone(character) if character.is_ascii() => vec![*character as u8],
                SingleUnit::Set(class) => excluded_ascii(class)?,
                _ => return None,
            };
            // Stop before this branch's next opener and exclude backtracking continuations.
            if !(1..=3).contains(&excluded.len())
                || !excluded.contains(opener)
                || !excluded.contains(&literal[0])
            {
                return None;
            }
            let excluded_len = Literal::usize_unsuffixed(excluded.len());
            let excluded = excluded
                .into_iter()
                .map(Literal::u8_unsuffixed)
                .collect::<Vec<_>>();
            let literal_len = Literal::usize_unsuffixed(literal.len());
            let literal = Literal::byte_string(literal);
            let nonempty = (*min == 1).then(|| {
                quote! {
                    if end == 0 {
                        return ::core::option::Option::None;
                    }
                }
            });
            verification.push(quote! {
                let tail = &candidate[at..];
                if tail.is_empty() {
                    return ::core::option::Option::None;
                }
                let ::core::option::Option::Some(end) =
                    (if tail.len() <= 64 {
                        find_field_byte(tail, [#(#excluded),*])
                    } else {
                        static STOPS: #rt::OnceLock<#rt::FixedByteSetScanner<#excluded_len>> =
                            #rt::OnceLock::new();
                        STOPS
                            .get_or_init(|| #rt::FixedByteSetScanner::new([#(#excluded),*]))
                            .matches(tail)
                            .next()
                    })
                else {
                    return ::core::option::Option::None;
                };
                #nonempty
                if !tail[end..].starts_with(#literal) {
                    return ::core::option::Option::None;
                }
                at += end + #literal_len;
            });
        }
        let opener = Literal::u8_unsuffixed(*opener);
        arms.push(quote! {
            #opener => {
                let mut at = 1usize;
                #(#verification)*
                ::core::option::Option::Some(at)
            }
        });
    }
    openers.sort_unstable();
    openers.dedup();
    if openers.len() != plan.branches.len() {
        return None;
    }
    let opener_count = Literal::usize_unsuffixed(openers.len());
    let openers = openers
        .into_iter()
        .map(Literal::u8_unsuffixed)
        .collect::<Vec<_>>();
    Some(quote! {
        #[inline(always)]
        fn find_field_byte<const N: usize>(bytes: &[u8], needles: [u8; N]) -> ::core::option::Option<usize> {
            let mut chunks = bytes.chunks_exact(8);
            for (index, chunk) in chunks.by_ref().enumerate() {
                let word = u64::from_le_bytes(chunk.try_into().expect("eight-byte chunk"));
                let mut flags = 0u64;
                for needle in needles {
                    let different = word ^ (u64::from(needle) * 0x0101_0101_0101_0101);
                    flags |= different.wrapping_sub(0x0101_0101_0101_0101)
                        & !different
                        & 0x8080_8080_8080_8080;
                }
                // Borrow can flag later bytes, but the first flagged byte is exact.
                if flags != 0 {
                    return ::core::option::Option::Some(
                        index * 8 + flags.trailing_zeros() as usize / 8,
                    );
                }
            }
            let tail = chunks.remainder();
            let base = bytes.len() - tail.len();
            tail.iter()
                .position(|byte| needles.contains(byte))
                .map(|offset| base + offset)
        }

        #[inline(always)]
        fn verify_byte_opener_field(candidate: &[u8]) -> ::core::option::Option<usize> {
            match candidate[0] {
                #(#arms),*,
                _ => ::core::option::Option::None,
            }
        }

        #[inline(never)]
        fn count_byte_opener_fields(bytes: &[u8]) -> usize {
            let mut remaining = bytes;
            let mut count = 0usize;
            while !remaining.is_empty() {
                let ::core::option::Option::Some(start) =
                    find_field_byte(remaining, [#(#openers),*])
                else {
                    break;
                };
                let candidate = &remaining[start..];
                let end = verify_byte_opener_field(candidate);
                if let ::core::option::Option::Some(end) = end {
                    count += 1;
                    remaining = &candidate[end..];
                } else {
                    remaining = &candidate[1..];
                }
            }
            count
        }

        #[inline(never)]
        fn count_byte_opener_fields_long(bytes: &[u8]) -> usize {
            static OPENERS: #rt::OnceLock<#rt::FixedByteSetScanner<#opener_count>> =
                #rt::OnceLock::new();
            let mut candidates = OPENERS
                .get_or_init(|| #rt::FixedByteSetScanner::new([#(#openers),*]))
                .matches(bytes);
            let mut count = 0usize;
            while let ::core::option::Option::Some(start) = candidates.next() {
                if let ::core::option::Option::Some(end) =
                    verify_byte_opener_field(&bytes[start..])
                {
                    count += 1;
                    candidates.advance_to(start + end);
                }
            }
            count
        }

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            if bytes.len() <= 64 {
                count_byte_opener_fields(bytes)
            } else {
                count_byte_opener_fields_long(bytes)
            }
        }
    })
}

pub(super) fn lower_single_run_byte_field(
    plan: &FixedOpenerFieldCount,
    rt: &TokenStream,
    em: &Emitter,
) -> Option<TokenStream> {
    let [branch] = plan.branches.as_slice() else {
        return None;
    };
    if branch.anchor_piece != 0 || plan.late_suffixes.is_some() {
        return None;
    }
    let [
        FixedFieldPiecePlan::Literal(opener),
        FixedFieldPiecePlan::Run {
            unit,
            min: 1,
            max: INFINITE,
            ..
        },
        FixedFieldPiecePlan::Run {
            unit: terminal,
            ascii_mask,
            ascii_only: true,
            min: 1,
            max: 1,
        },
    ] = branch.pieces.as_slice()
    else {
        return None;
    };
    let [opener] = opener.as_slice() else {
        return None;
    };
    if !opener.is_ascii()
        || !(2..=3).contains(&ascii_mask.count_ones())
        || !crate::reduce::classes_disjoint(
            &crate::reduce::unit_to_class(unit),
            &crate::reduce::unit_to_class(terminal),
        )
    {
        return None;
    }
    let opener = Literal::u8_unsuffixed(*opener);
    let ends = (0..128u8)
        .filter(|&byte| (ascii_mask >> byte) & 1 != 0)
        .map(Literal::u8_unsuffixed)
        .collect::<Vec<_>>();
    let test = em.unit_test(unit, &quote! { ch });
    Some(quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            if bytes.len() < 3 {
                return 0;
            }
            if bytes.len() >= 64
                && bytes.first() == Some(&#opener)
                && #rt::find_byte_set(bytes, 0, &[#(#ends),*]).is_none()
            {
                return 0;
            }
            let mut from = 0usize;
            let mut count = 0usize;
            while let ::core::option::Option::Some(start) =
                #rt::find_byte_set(bytes, from, &[#opener])
            {
                let field_start = start + 1;
                let mut end = field_start;
                while end < bytes.len() {
                    let (ch, width) = #rt::decode_char(bytes, end);
                    if !(#test) {
                        break;
                    }
                    end += width;
                }
                if end > field_start
                    && bytes.get(end).is_some_and(|byte| matches!(*byte, #(#ends)|*))
                {
                    count += 1;
                    end += 1;
                }
                // Disjoint terminators make every start inside a failed run fail at its end.
                from = end;
            }
            count
        }
    })
}

pub(super) fn lower_fixed_opener_field(
    plan: &FixedOpenerFieldCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    if cx.opts.heuristics
        && !cx.opts.bytes
        && !cx.opts.right_to_left
        && cx.opts.forced_backend.is_none()
        && cx.opts.forced_operation.is_none()
        && let Some(count) = lower_byte_opener_fields(plan, rt)
            .or_else(|| lower_single_run_byte_field(plan, rt, cx.emitter))
            .or_else(|| lower_fixed_scalar_alternatives(plan, rt, cx.emitter))
    {
        return count;
    }
    let entry_inline = if fixed_terminal_alternatives(&plan.branches) {
        quote! { #[inline(never)] }
    } else {
        quote! { #[inline] }
    };
    let retry_opener = if cx.opts.heuristics
        && !cx.opts.bytes
        && !cx.opts.right_to_left
        && cx.opts.forced_backend.is_none()
        && cx.opts.forced_operation.is_none()
    {
        let first_byte = plan
            .branches
            .first()
            .and_then(|branch| match branch.pieces.first() {
                Some(FixedFieldPiecePlan::Literal(opener))
                    if opener.first().is_some_and(u8::is_ascii) =>
                {
                    Some(opener[0])
                }
                _ => None,
            });
        first_byte.filter(|&opener| {
            plan.branches.iter().all(|branch| {
                matches!(
                    branch.pieces.first(),
                    Some(FixedFieldPiecePlan::Literal(lit)) if lit.first() == Some(&opener)
                )
            })
        })
    } else {
        None
    };
    let em = &mut *cx.emitter;
    // Each branch must consume a member of its chosen non-anchor piece,
    // falling back to the anchor itself for single-piece literal branches when
    // another branch uses a common whitespace/lowercase anchor.
    let mut used_anchor_fallback = false;
    let mut has_common_anchor = false;
    let required_mask = plan
        .branches
        .iter()
        .try_fold(0u128, |union, branch| {
            let non_anchor = branch
                .pieces
                .iter()
                .enumerate()
                .filter(|(index, _)| *index != branch.anchor_piece)
                .filter_map(|(_, piece)| match piece {
                    FixedFieldPiecePlan::Literal(literal) => literal
                        .iter()
                        .copied()
                        .filter(u8::is_ascii)
                        .min_by_key(|&byte| byte_rank(byte))
                        .map(|byte| 1u128 << byte),
                    FixedFieldPiecePlan::Run {
                        ascii_mask,
                        ascii_only: true,
                        min,
                        ..
                    } if *min > 0 => Some(*ascii_mask),
                    FixedFieldPiecePlan::Run { .. } => None,
                })
                .min_by_key(|mask| class_mask_rank(*mask, false));
            let anchor_mask = match branch.pieces.get(branch.anchor_piece)? {
                FixedFieldPiecePlan::Literal(literal) => literal
                    .iter()
                    .copied()
                    .filter(u8::is_ascii)
                    .min_by_key(|&byte| byte_rank(byte))
                    .map(|byte| 1u128 << byte)?,
                FixedFieldPiecePlan::Run { .. } => return None,
            };
            let whitespace_mask = (1u128 << b' ')
                | (1u128 << b'\t')
                | (1u128 << b'\n')
                | (1u128 << b'\r')
                | (1u128 << 0x0b)
                | (1u128 << 0x0c);
            let mask = if let Some(mask) = non_anchor.filter(|&mask| {
                (mask & whitespace_mask == 0 || anchor_mask & whitespace_mask != 0)
                    && (plan.branches.len() == 1
                        || class_mask_rank(mask, false) < class_mask_rank(anchor_mask, false))
            }) {
                if let Some(FixedFieldPiecePlan::Literal(anchor)) =
                    branch.pieces.get(branch.anchor_piece)
                    && anchor
                        .iter()
                        .all(|&byte| byte.is_ascii_whitespace() || byte.is_ascii_lowercase())
                {
                    has_common_anchor = true;
                }
                mask
            } else {
                used_anchor_fallback = true;
                anchor_mask
            };
            Some(union | mask)
        })
        .filter(|_| !used_anchor_fallback || has_common_anchor);
    let required_guard = required_mask
        .filter(|mask| *mask != 0 && mask.count_ones() <= 16)
        .map(|mask| {
            if cx.opts.heuristics
                && !cx.opts.bytes
                && !cx.opts.right_to_left
                && cx.opts.forced_backend.is_none()
                && cx.opts.forced_operation.is_none()
                && mask.count_ones() > 1
                && mask & !(((1u128 << 26) - 1) << b'A') == 0
                && ascii_member_ranges(|byte| (mask >> byte) & 1 != 0).len() >= 3
                && let [branch] = plan.branches.as_slice()
                && branch.anchor_piece == 0
                && let Some(FixedFieldPiecePlan::Literal(prefix)) = branch.pieces.first()
                && let [byte] = prefix.as_slice()
                && byte.is_ascii_punctuation()
                && let Some((successors, true)) = fixed_field_byte_successors(&plan.branches, *byte)
                && successors.count_ones() <= 16
            {
                let byte = Literal::u8_suffixed(*byte);
                // The field kernel still validates exact membership after this envelope filter.
                let first =
                    u8::try_from(mask.trailing_zeros()).expect("an ASCII class starts below 128");
                let last = u8::try_from(mask.ilog2()).expect("an ASCII class ends below 128");
                return quote! {
                    #[inline(never)]
                    fn fixed_field_opener_and_class_present(bytes: &[u8]) -> bool {
                        let ::core::option::Option::Some(start) =
                            #rt::find_byte_set(bytes, 0, &[#byte])
                        else {
                            return false;
                        };
                        static REQUIRED_CLASS: #rt::OnceLock<#rt::RangeScanner> =
                            #rt::OnceLock::new();
                        REQUIRED_CLASS
                            .get_or_init(|| #rt::RangeScanner::new(&[(#first, #last)], false))
                            .find(&bytes[start..], 0)
                            .is_some()
                    }
                    if !fixed_field_opener_and_class_present(bytes) {
                        return 0;
                    }
                };
            }
            if mask.is_power_of_two() {
                let byte = u8::try_from(mask.trailing_zeros()).expect("an ASCII byte");
                // When a single branch already anchors on a multi-byte literal whose
                // rarest byte is at least as selective as this non-anchor byte, the
                // anchor search rejects absent haystacks faster than a common-byte
                // pair scan, and the runtime kernel still guards non-anchor literals
                // immediately after the first anchor hit.
                if let [branch] = plan.branches.as_slice()
                    && branch.anchor_piece == 0
                    && let Some(FixedFieldPiecePlan::Literal(anchor)) = branch.pieces.first()
                    && anchor.len() >= 4
                    && anchor
                        .iter()
                        .copied()
                        .map(byte_rank)
                        .min()
                        .is_some_and(|rank| rank <= byte_rank(byte))
                {
                    return TokenStream::new();
                }
                let guard = |byte| {
                    let present = fixed_field_byte_successors(&plan.branches, byte).map_or_else(
                        || {
                            let byte = Literal::u8_suffixed(byte);
                            quote! { #rt::contains_byte(bytes, 0, #byte) }
                        },
                        |(successors, high)| {
                            let retry_guard =
                                retry_opener.filter(|&opener| opener != byte).map_or_else(
                                    || quote! { true },
                                    |opener| {
                                        let opener = Literal::u8_suffixed(opener);
                                        // Keep the length bound local when shared byte scans specialize.
                                        quote! {
                                            bytes.len() <= 256
                                                || #rt::scan_to(bytes, 0, &[#opener]) < bytes.len()
                                        }
                                    },
                                );
                            let find = required_pair_mask_find(
                                rt,
                                &quote! { 0 },
                                byte,
                                successors,
                                high,
                                &[],
                                &retry_guard,
                            );
                            quote! { (#find).is_some() }
                        },
                    );
                    quote! {
                        if !#present {
                            return 0;
                        }
                    }
                };
                let preferred = fixed_field_byte_successors(&plan.branches, byte)
                    .filter(|(_, high)| *high)
                    .and_then(|_| match plan.branches.as_slice() {
                        [branch]
                            if branch.anchor_piece == 0
                                && matches!(branch.pieces.first(),
                                    Some(FixedFieldPiecePlan::Literal(prefix)) if prefix.len() >= 4)
                                && branch
                                    .pieces
                                    .iter()
                                    .filter(|piece| {
                                        matches!(piece, FixedFieldPiecePlan::Run { .. })
                                    })
                                    .count()
                                    >= 2 =>
                        {
                            branch
                                .pieces
                                .iter()
                                .enumerate()
                                .filter(|(index, _)| *index != branch.anchor_piece)
                                .filter_map(|(_, piece)| match piece {
                                    FixedFieldPiecePlan::Literal(literal) if literal.len() >= 4 => {
                                        literal
                                            .iter()
                                            .copied()
                                            .filter(u8::is_ascii)
                                            .min_by_key(|&byte| (byte_rank(byte), byte))
                                    }
                                    _ => None,
                                })
                                .min_by_key(|&byte| (byte_rank(byte), byte))
                        }
                        _ => None,
                    })
                    .filter(|&preferred| preferred != byte)
                    .and_then(|preferred| {
                        let branch = plan.branches.first()?;
                        let FixedFieldPiecePlan::Literal(prefix) = branch.pieces.first()? else {
                            return None;
                        };
                        Some((preferred, *prefix.first()?))
                    });
                let original = guard(byte);
                return preferred.map_or_else(
                    || original.clone(),
                    |(preferred, prefix_byte)| {
                        let long = guard(preferred);
                        let prefix_byte = Literal::u8_suffixed(prefix_byte);
                        quote! {
                            if bytes.len() > 256 && bytes.first() != Some(&#prefix_byte) {
                                #long
                            } else {
                                #original
                            }
                        }
                    },
                );
            }
            let ranges = ascii_member_ranges(|byte| (mask >> byte) & 1 != 0)
                .into_iter()
                .map(|(start, end)| quote! { (#start, #end) });
            quote! {
                static FIXED_FIELD_REQUIRED: #rt::OnceLock<#rt::RangeScanner> =
                    #rt::OnceLock::new();
                if FIXED_FIELD_REQUIRED
                    .get_or_init(|| #rt::RangeScanner::new(&[#(#ranges),*], false))
                    .find(bytes, 0)
                    .is_none()
                {
                    return 0;
                }
            }
        })
        .unwrap_or_default();
    // A shorter input costs the kernel less than the guard's scan.
    let gated_required_guard = if required_guard.is_empty() {
        TokenStream::new()
    } else {
        quote! {
            if bytes.len() >= 64 {
                #required_guard
            }
        }
    };
    let terminal_guard = fixed_terminal_candidate_guard(plan, rt);
    let required_guard = quote! { #terminal_guard #required_guard };
    let gated_required_guard = quote! { #terminal_guard #gated_required_guard };
    if let Some(suffixes) = &plan.late_suffixes {
        let branch = &plan.branches[0];
        let FixedFieldPiecePlan::Literal(opener) = &branch.pieces[0] else {
            unreachable!("bounded field sequences start with a literal")
        };
        let opener_len = opener.len();
        let opener = Literal::byte_string(opener);
        let alternatives = suffixes.iter().map(|suffix| {
            let len = suffix.len();
            let suffix = Literal::byte_string(suffix);
            quote! {
                if bytes[at..].starts_with(#suffix) {
                    return ::core::option::Option::Some(at + #len);
                }
            }
        });
        let mut verify = quote! {
            #(#alternatives)*
            ::core::option::Option::None
        };
        for piece in branch.pieces[1..].iter().rev() {
            verify = match piece {
                FixedFieldPiecePlan::Literal(literal) => {
                    let len = literal.len();
                    let literal = Literal::byte_string(literal);
                    quote! {
                        if bytes[at..].starts_with(#literal) {
                            let at = at + #len;
                            #verify
                        } else {
                            ::core::option::Option::None
                        }
                    }
                }
                FixedFieldPiecePlan::Run {
                    unit,
                    ascii_mask,
                    ascii_only,
                    min,
                    max,
                } => {
                    let min = *min as usize;
                    let max = *max as usize;
                    let mask = Literal::u128_suffixed(*ascii_mask);
                    let test = em.unit_test(unit, &quote! { character });
                    quote! {
                        let mut end = at;
                        let mut length = 0usize;
                        while length < #max && end < bytes.len() {
                            let byte = bytes[end];
                            let width = if byte.is_ascii() {
                                if (#mask >> byte) & 1 == 0 {
                                    break;
                                }
                                1
                            } else {
                                if #ascii_only {
                                    break;
                                }
                                let (character, width) = #rt::decode_char(bytes, end);
                                if !(#test) {
                                    break;
                                }
                                width
                            };
                            end += width;
                            length += 1;
                        }
                        loop {
                            if length < #min {
                                break ::core::option::Option::None;
                            }
                            let result = (|| {
                                let at = end;
                                #verify
                            })();
                            if result.is_some() {
                                break result;
                            }
                            if length == #min {
                                break ::core::option::Option::None;
                            }
                            end = #rt::prev_char_boundary(bytes, end);
                            length -= 1;
                        }
                    }
                }
            };
        }
        return quote! {
            static BOUNDED_FIELD_OPENER: #rt::OnceLock<#rt::Substring> =
                #rt::OnceLock::new();

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #gated_required_guard
                let finder = BOUNDED_FIELD_OPENER.get_or_init(|| #rt::Substring::new(#opener));
                let mut from = 0usize;
                let mut count = 0usize;
                while let ::core::option::Option::Some(start) = finder.find(bytes, from) {
                    let matched = (|| {
                        let at = start + #opener_len;
                        #verify
                    })();
                    if let ::core::option::Option::Some(end) = matched {
                        count += 1;
                        from = end;
                    } else {
                        from = start + 1;
                    }
                }
                count
            }
        };
    }
    let opener_skip = plan
        .branches
        .first()
        .and_then(|branch| match branch.pieces.first()? {
            FixedFieldPiecePlan::Literal(opener) => opener.first().copied(),
            FixedFieldPiecePlan::Run { .. } => None,
        })
        .filter(|byte| {
            byte.is_ascii()
                && plan.branches.iter().all(|branch| {
                    branch.anchor_piece > 0
                        && matches!(
                            branch.pieces.first(),
                            Some(FixedFieldPiecePlan::Literal(opener))
                                if opener.first() == Some(byte)
                        )
                })
        })
        .map(|byte| {
            let byte = Literal::u8_unsuffixed(byte);
            quote! {
                let opener = #rt::scan_to(bytes, 0, &[#byte]);
                if opener == bytes.len() {
                    return 0;
                }
                let bytes = &bytes[opener..];
            }
        });
    if let Some(opener) = plan.common_opener() {
        let short_opener_guard = (cx.opts.heuristics
            && !cx.opts.bytes
            && !cx.opts.right_to_left
            && cx.opts.forced_backend.is_none()
            && cx.opts.forced_operation.is_none()
            && opener.len() >= 4
            && opener.is_ascii())
        .then(|| {
            plan.branches
                .iter()
                .try_fold(0u128, |mask, branch| match branch.pieces.get(1)? {
                    FixedFieldPiecePlan::Run {
                        ascii_mask, min, ..
                    } if *min > 0 => Some(mask | ascii_mask),
                    _ => None,
                })
        })
        .flatten()
        .filter(|mask| mask.count_ones() <= 16)
        .map(|mask| {
            let mask = Literal::u128_suffixed(mask);
            let first = Literal::u8_suffixed(opener[0]);
            let len = opener.len();
            let opener = Literal::byte_string(opener);
            quote! {
                if bytes.len() < 256
                    && bytes.starts_with(#opener)
                    && bytes.get(#len).is_none_or(|byte| {
                        byte.is_ascii() && (#mask >> *byte) & 1 == 0
                    })
                    && !bytes[1..].contains(&#first)
                {
                    return 0;
                }
            }
        });
        let opener_is_single_byte = opener.len() == 1;
        let opener = Literal::byte_string(opener);
        let branches = plan.branches.iter().map(|branch| {
            let pieces = branch.pieces.iter().map(|piece| match piece {
                FixedFieldPiecePlan::Literal(literal) => {
                    let literal = Literal::byte_string(literal);
                    quote! { #rt::FixedFieldPiece::Literal(#literal) }
                }
                FixedFieldPiecePlan::Run {
                    unit,
                    ascii_mask,
                    ascii_only,
                    min,
                    max,
                } => {
                    let ascii_mask = Literal::u128_suffixed(*ascii_mask);
                    let ascii_only = *ascii_only;
                    let min = Literal::usize_unsuffixed(*min as usize);
                    let max = if *max == INFINITE {
                        quote! { usize::MAX }
                    } else {
                        let max = Literal::usize_unsuffixed(*max as usize);
                        quote! { #max }
                    };
                    let test = em.unit_test(unit, &quote! { character });
                    quote! {
                        #rt::FixedFieldPiece::Run {
                            ascii_mask: #ascii_mask,
                            ascii_only: #ascii_only,
                            min: #min,
                            max: #max,
                            predicate: (|character| #test) as fn(char) -> bool,
                        }
                    }
                }
            });
            quote! {
                #rt::FixedFieldBranch {
                    pieces: &[#(#pieces),*],
                    anchor_piece: 0,
                }
            }
        });
        let common_opener_required_guard = if opener_is_single_byte {
            TokenStream::new()
        } else {
            gated_required_guard
        };
        return quote! {
            static FIXED_FIELD_FINDER: #rt::OnceLock<#rt::Substring> =
                #rt::OnceLock::new();
            static FIXED_FIELD_BRANCHES: &[#rt::FixedFieldBranch] =
                &[#(#branches),*];

            #entry_inline
            pub fn count(bytes: &[u8]) -> usize {
                #short_opener_guard
                #common_opener_required_guard
                #opener_skip
                #rt::count_fixed_opener_field_sequences(
                    bytes,
                    #opener,
                    FIXED_FIELD_BRANCHES,
                    &FIXED_FIELD_FINDER,
                )
            }
        };
    }
    if let [branch] = plan.branches.as_slice() {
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
                Builtin::Word | Builtin::AsciiWord | Builtin::PythonWord | Builtin::DotNetWord => {
                    Some(2)
                }
                _ => None,
            }
        };
        let runs_disjoint = |left: &SingleUnit, right: &SingleUnit| {
            crate::reduce::classes_disjoint(
                &crate::reduce::unit_to_class(left),
                &crate::reduce::unit_to_class(right),
            ) || matches!(
                (category(left), category(right)),
                (Some(0 | 2), Some(1)) | (Some(1), Some(0 | 2))
            )
        };
        let deterministic = branch.pieces.windows(2).all(|pair| match pair {
            [
                FixedFieldPiecePlan::Run { unit, min, max, .. },
                FixedFieldPiecePlan::Literal(literal),
            ] => {
                min == max
                    || str::from_utf8(literal).ok().is_some_and(|literal| {
                        literal.chars().next().is_some_and(|character| {
                            !crate::reduce::unit_to_class(unit).contains(character)
                        })
                    })
            }
            [
                FixedFieldPiecePlan::Run { unit, min, max, .. },
                FixedFieldPiecePlan::Run {
                    unit: following, ..
                },
            ] => min == max || runs_disjoint(unit, following),
            _ => true,
        });
        let run_count = branch
            .pieces
            .iter()
            .filter(|piece| matches!(piece, FixedFieldPiecePlan::Run { .. }))
            .count();
        if branch.anchor_piece == 0
            && run_count >= 2
            && let Some(FixedFieldPiecePlan::Literal(prefix)) = branch.pieces.first()
        {
            let opener_byte = (prefix.len() == 1).then(|| prefix[0]);
            let malformed_prefix_probe = prefix.is_ascii()
                && (2..=3).contains(&prefix.len())
                && !gated_required_guard.is_empty();
            let short_prefix_probe = cx.opts.heuristics
                && !cx.opts.bytes
                && !cx.opts.right_to_left
                && cx.opts.forced_backend.is_none()
                && cx.opts.forced_operation.is_none()
                && run_count >= 3
                && prefix.is_ascii()
                && (4..=16).contains(&prefix.len())
                && !gated_required_guard.is_empty();
            let short_prefix_anchor = short_prefix_probe.then(|| {
                let offset = (0..prefix.len())
                    .min_by_key(|&offset| (super::byte_rank(prefix[offset]), offset))
                    .expect("nonempty fixed prefix");
                (
                    Literal::usize_unsuffixed(offset),
                    Literal::u8_suffixed(prefix[offset]),
                )
            });
            let prefix_first = Literal::u8_suffixed(prefix[0]);
            let prefix = Literal::byte_string(prefix);
            let ascii_only = branch.pieces.iter().all(|piece| {
                matches!(
                    piece,
                    FixedFieldPiecePlan::Literal(_)
                        | FixedFieldPiecePlan::Run {
                            ascii_only: true,
                            ..
                        }
                )
            });
            if deterministic && ascii_only {
                let short_prefix_scan = short_prefix_anchor.as_ref().map(|(offset, byte)| {
                    quote! {
                        #[inline(never)]
                        fn short_fixed_prefix_present(bytes: &[u8]) -> bool {
                            let mut from = #offset;
                            while from < bytes.len() {
                                let at = #rt::scan_to(bytes, from, &[#byte]);
                                if at == bytes.len() {
                                    return false;
                                }
                                if bytes[at - #offset..].starts_with(#prefix) {
                                    return true;
                                }
                                from = at + 1;
                            }
                            false
                        }
                    }
                });
                let short_prefix_guard = short_prefix_anchor.is_some().then(|| {
                    quote! {
                        if bytes.len() >= 64 && bytes.len() <= 128
                            && !short_fixed_prefix_present(bytes)
                        {
                            return 0;
                        }
                    }
                });
                let malformed_prefix_scan = malformed_prefix_probe.then(|| {
                    quote! {
                        #[inline(never)]
                        fn count_malformed_fixed_prefix(bytes: &[u8]) -> usize {
                            if bytes.len() <= 256 {
                                let mut from = 1usize;
                                while let ::core::option::Option::Some(start) =
                                    #rt::find_byte_set(bytes, from, &[#prefix_first])
                                {
                                    if bytes[start..].starts_with(#prefix) {
                                        return count(&bytes[start..]);
                                    }
                                    from = start + 1;
                                }
                                return 0;
                            }
                            let ::core::option::Option::Some(start) = FIXED_FIELD_FINDER
                                .get_or_init(|| #rt::Substring::new_count_prefix(#prefix))
                                .find_with_probe(bytes, 1)
                            else {
                                return 0;
                            };
                            count(&bytes[start..])
                        }
                    }
                });
                let prefix_start = opener_byte
                    .filter(|_| {
                        required_mask.is_some_and(|mask| (2..=16).contains(&mask.count_ones()))
                    })
                    .map(|byte| {
                        let byte = Literal::u8_suffixed(byte);
                        quote! {
                            let bytes = if bytes.len() >= 64 {
                                let ::core::option::Option::Some(start) =
                                    #rt::find_byte_set(bytes, 0, &[#byte])
                                else {
                                    return 0;
                                };
                                &bytes[start..]
                            } else {
                                bytes
                            };
                        }
                    })
                    .or_else(|| {
                        malformed_prefix_probe.then(|| {
                            quote! {
                                if bytes.first() == ::core::option::Option::Some(&#prefix_first)
                                    && !bytes.starts_with(#prefix)
                                {
                                    return count_malformed_fixed_prefix(bytes);
                                }
                            }
                        })
                    });
                let pieces = branch.pieces[1..].iter().map(|piece| match piece {
                    FixedFieldPiecePlan::Literal(literal) => {
                        let literal = Literal::byte_string(literal);
                        quote! { #rt::FixedAsciiFieldPiece::Literal(#literal) }
                    }
                    FixedFieldPiecePlan::Run {
                        ascii_mask,
                        min,
                        max,
                        ..
                    } => {
                        let mask = Literal::u128_suffixed(*ascii_mask);
                        let min = Literal::usize_unsuffixed(*min as usize);
                        let max = if *max == INFINITE {
                            quote! { usize::MAX }
                        } else {
                            let max = Literal::usize_unsuffixed(*max as usize);
                            quote! { #max }
                        };
                        quote! {
                            #rt::FixedAsciiFieldPiece::Run {
                                mask: #mask,
                                min: #min,
                                max: #max,
                            }
                        }
                    }
                });
                return quote! {
                    static FIXED_FIELD_FINDER: #rt::OnceLock<#rt::Substring> =
                        #rt::OnceLock::new();
                    static FIXED_FIELD_PIECES: &[#rt::FixedAsciiFieldPiece] =
                        &[#(#pieces),*];

                    #malformed_prefix_scan
                    #short_prefix_scan

                    #[inline]
                    pub fn count(bytes: &[u8]) -> usize {
                        #prefix_start
                        #short_prefix_guard
                        #gated_required_guard
                        #rt::count_fixed_ascii_field_sequences(
                            bytes,
                            #prefix,
                            FIXED_FIELD_PIECES,
                            &FIXED_FIELD_FINDER,
                        )
                    }
                };
            }
            let pieces = branch.pieces[1..].iter().map(|piece| match piece {
                FixedFieldPiecePlan::Literal(literal) => {
                    let literal = Literal::byte_string(literal);
                    quote! { #rt::FixedFieldPiece::Literal(#literal) }
                }
                FixedFieldPiecePlan::Run {
                    unit,
                    ascii_mask,
                    ascii_only,
                    min,
                    max,
                } => {
                    let ascii_mask = Literal::u128_suffixed(*ascii_mask);
                    let ascii_only = *ascii_only;
                    let min = Literal::usize_unsuffixed(*min as usize);
                    let max = if *max == INFINITE {
                        quote! { usize::MAX }
                    } else {
                        let max = Literal::usize_unsuffixed(*max as usize);
                        quote! { #max }
                    };
                    let test = em.unit_test(unit, &quote! { character });
                    quote! {
                        #rt::FixedFieldPiece::Run {
                            ascii_mask: #ascii_mask,
                            ascii_only: #ascii_only,
                            min: #min,
                            max: #max,
                            predicate: (|character| #test) as fn(char) -> bool,
                        }
                    }
                }
            });
            let prefix_first_guard = (branch.anchor_piece == 0 && !gated_required_guard.is_empty())
                .then(|| match branch.pieces.first() {
                    Some(FixedFieldPiecePlan::Literal(first_prefix)) if first_prefix.len() == 1 => {
                        let first = Literal::u8_suffixed(first_prefix[0]);
                        Some(quote! {
                            let bytes = if bytes.len() >= 64 {
                                let ::core::option::Option::Some(start) =
                                    #rt::find_byte_set(bytes, 0, &[#first])
                                else {
                                    return 0;
                                };
                                &bytes[start..]
                            } else {
                                bytes
                            };
                        })
                    }
                    _ => None,
                })
                .flatten();
            return quote! {
                static FIXED_FIELD_FINDER: #rt::OnceLock<#rt::Substring> =
                    #rt::OnceLock::new();
                static FIXED_FIELD_PIECES: &[#rt::FixedFieldPiece] =
                    &[#(#pieces),*];

                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    #prefix_first_guard
                    #gated_required_guard
                    #rt::count_fixed_field_sequence(
                        bytes,
                        #prefix,
                        FIXED_FIELD_PIECES,
                        &FIXED_FIELD_FINDER,
                    )
                }
            };
        }
        if let [
            FixedFieldPiecePlan::Literal(prefix),
            FixedFieldPiecePlan::Run {
                unit,
                ascii_mask,
                ascii_only,
                min,
                max,
            },
        ] = branch.pieces.as_slice()
        {
            let prefix_first_guard =
                (branch.anchor_piece == 0 && prefix.len() == 1 && !gated_required_guard.is_empty())
                    .then(|| {
                        let first = Literal::u8_suffixed(prefix[0]);
                        quote! {
                            let bytes = if bytes.len() >= 64 {
                                let ::core::option::Option::Some(start) =
                                    #rt::find_byte_set(bytes, 0, &[#first])
                                else {
                                    return 0;
                                };
                                &bytes[start..]
                            } else {
                                bytes
                            };
                        }
                    });
            let minimum = Literal::usize_unsuffixed(prefix.len() + (*min as usize));
            let prefix = Literal::byte_string(prefix);
            let ascii_mask = Literal::u128_suffixed(*ascii_mask);
            let ascii_only = *ascii_only;
            let min = Literal::usize_unsuffixed(*min as usize);
            let max = if *max == INFINITE {
                quote! { usize::MAX }
            } else {
                let max = Literal::usize_unsuffixed(*max as usize);
                quote! { #max }
            };
            let test = em.unit_test(unit, &quote! { character });
            return quote! {
                static FIXED_FIELD_FINDER: #rt::OnceLock<#rt::Substring> =
                    #rt::OnceLock::new();

                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    if bytes.len() < #minimum {
                        return 0;
                    }
                    #prefix_first_guard
                    #gated_required_guard
                    #rt::count_fixed_single_fields(
                        bytes,
                        #prefix,
                        b"",
                        #ascii_mask,
                        #ascii_only,
                        #min,
                        #max,
                        (|character| #test) as fn(char) -> bool,
                        &FIXED_FIELD_FINDER,
                    )
                }
            };
        }
        if let [
            FixedFieldPiecePlan::Literal(prefix),
            FixedFieldPiecePlan::Run {
                unit,
                ascii_mask,
                ascii_only,
                min,
                max,
            },
            FixedFieldPiecePlan::Literal(suffix),
        ] = branch.pieces.as_slice()
        {
            if cx.opts.heuristics
                && !cx.opts.bytes
                && !cx.opts.right_to_left
                && cx.opts.forced_backend.is_none()
                && cx.opts.forced_operation.is_none()
                && branch.anchor_piece == 0
                && let SingleUnit::Notone(excluded) = unit
                && excluded.is_ascii()
                && *min <= 1
                && *max == INFINITE
                && prefix.len() >= 2
                && suffix.len() >= 2
                && prefix.is_ascii()
                && suffix.is_ascii()
                && prefix.first().copied() == Some(*excluded as u8)
                && suffix.first().copied() == Some(*excluded as u8)
            {
                let minimum =
                    Literal::usize_unsuffixed(prefix.len() + suffix.len() + *min as usize);
                let prefix_len = Literal::usize_unsuffixed(prefix.len());
                let suffix_len = Literal::usize_unsuffixed(suffix.len());
                let min = Literal::usize_unsuffixed(*min as usize);
                let excluded = Literal::u8_suffixed(*excluded as u8);
                let prefix = Literal::byte_string(prefix);
                let suffix = Literal::byte_string(suffix);
                return quote! {
                    static FIXED_FIELD_FINDER: #rt::OnceLock<#rt::Substring> =
                        #rt::OnceLock::new();

                    #[inline(never)]
                    fn count_ascii_fenced_field(bytes: &[u8]) -> usize {
                        let finder = FIXED_FIELD_FINDER.get_or_init(|| {
                            #rt::Substring::new(#prefix)
                        });
                        let mut from = 0usize;
                        let mut count = 0usize;
                        while let ::core::option::Option::Some(start) = finder.find(bytes, from) {
                            let field_start = start + #prefix_len;
                            let end = #rt::scan_to(bytes, field_start, &[#excluded]);
                            if end - field_start >= #min && bytes[end..].starts_with(#suffix) {
                                count += 1;
                                from = end + #suffix_len;
                            } else {
                                from = start + 1;
                            }
                        }
                        count
                    }

                    #[inline]
                    pub fn count(bytes: &[u8]) -> usize {
                        if bytes.len() < #minimum {
                            return 0;
                        }
                        #gated_required_guard
                        count_ascii_fenced_field(bytes)
                    }
                };
            }
            let helper = if branch.anchor_piece == 0 {
                quote! { #rt::count_fixed_single_fields }
            } else {
                quote! { #rt::count_fixed_single_fields_reverse }
            };
            let nullable_context_guard = (cx.opts.heuristics
                && !cx.opts.bytes
                && !cx.opts.right_to_left
                && cx.opts.forced_backend.is_none()
                && cx.opts.forced_operation.is_none()
                && branch.anchor_piece == 0
                && *ascii_only
                && *min == 0
                && *max == INFINITE
                && (1..=16).contains(&ascii_mask.count_ones())
                && prefix.len() == 1
                && suffix.len() == 1
                && prefix[0].is_ascii()
                && suffix[0].is_ascii()
                && ascii_mask & (1u128 << prefix[0]) == 0
                && ascii_mask & (1u128 << suffix[0]) == 0)
                .then(|| {
                    let opener = Literal::u8_suffixed(prefix[0]);
                    let suffix = Literal::u8_suffixed(suffix[0]);
                    let mask = Literal::u128_suffixed(*ascii_mask);
                    quote! {
                        if bytes.len() < 2 {
                            return 0;
                        }
                        if bytes.len() <= 32 {
                            #[inline(never)]
                            fn count_short_nullable_field(bytes: &[u8]) -> usize {
                                let mut from = 0usize;
                                let mut count = 0usize;
                                while from < bytes.len() {
                                    if bytes[from] != #opener {
                                        from += 1;
                                        continue;
                                    }
                                    let mut end = from + 1;
                                    while bytes.get(end).is_some_and(|&byte| {
                                        byte < 128 && (#mask >> byte) & 1 != 0
                                    }) {
                                        end += 1;
                                    }
                                    if bytes.get(end) == Some(&#suffix) {
                                        count += 1;
                                        from = end + 1;
                                    } else {
                                        from = end;
                                    }
                                }
                                count
                            }
                            return count_short_nullable_field(bytes);
                        } else if bytes.len() > 256 && !#rt::contains_byte(bytes, 0, #opener) {
                            return 0;
                        }
                    }
                });
            let prefix_first_guard = (branch.anchor_piece == 0
                && prefix.len() == 1
                && !gated_required_guard.is_empty()
                && nullable_context_guard.is_none())
            .then(|| {
                let first = Literal::u8_suffixed(prefix[0]);
                quote! {
                    let bytes = if bytes.len() >= 64 {
                        let ::core::option::Option::Some(start) =
                            #rt::find_byte_set(bytes, 0, &[#first])
                        else {
                            return 0;
                        };
                        &bytes[start..]
                    } else {
                        bytes
                    };
                }
            });
            let minimum_guard = nullable_context_guard.is_none().then(|| {
                let minimum =
                    Literal::usize_unsuffixed(prefix.len() + suffix.len() + (*min as usize));
                quote! {
                    if bytes.len() < #minimum {
                        return 0;
                    }
                }
            });
            let prefix = Literal::byte_string(prefix);
            let suffix = Literal::byte_string(suffix);
            let ascii_mask = Literal::u128_suffixed(*ascii_mask);
            let ascii_only = *ascii_only;
            let min = Literal::usize_unsuffixed(*min as usize);
            let max = if *max == INFINITE {
                quote! { usize::MAX }
            } else {
                let max = Literal::usize_unsuffixed(*max as usize);
                quote! { #max }
            };
            let test = em.unit_test(unit, &quote! { character });
            return quote! {
                static FIXED_FIELD_FINDER: #rt::OnceLock<#rt::Substring> =
                    #rt::OnceLock::new();

                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    #minimum_guard
                    #nullable_context_guard
                    #prefix_first_guard
                    #gated_required_guard
                    #helper(
                        bytes,
                        #prefix,
                        #suffix,
                        #ascii_mask,
                        #ascii_only,
                        #min,
                        #max,
                        (|character| #test) as fn(char) -> bool,
                        &FIXED_FIELD_FINDER,
                    )
                }
            };
        }
        let two_fields = (branch.anchor_piece == 0)
            .then(|| match branch.pieces.as_slice() {
                [
                    FixedFieldPiecePlan::Literal(prefix),
                    first @ FixedFieldPiecePlan::Run { .. },
                    second @ FixedFieldPiecePlan::Run { .. },
                ] => Some((prefix, first, &[][..], second, &[][..])),
                [
                    FixedFieldPiecePlan::Literal(prefix),
                    first @ FixedFieldPiecePlan::Run { .. },
                    FixedFieldPiecePlan::Literal(middle),
                    second @ FixedFieldPiecePlan::Run { .. },
                    FixedFieldPiecePlan::Literal(suffix),
                ] => Some((prefix, first, middle.as_slice(), second, suffix.as_slice())),
                _ => None,
            })
            .flatten();
        if let Some((
            prefix,
            FixedFieldPiecePlan::Run {
                unit: first_unit,
                ascii_mask: first_ascii_mask,
                ascii_only: first_ascii_only,
                min: first_min,
                max: first_max,
            },
            middle,
            FixedFieldPiecePlan::Run {
                unit: second_unit,
                ascii_mask: second_ascii_mask,
                ascii_only: second_ascii_only,
                min: second_min,
                max: second_max,
            },
            suffix,
        )) = two_fields
        {
            let prefix = Literal::byte_string(prefix);
            let middle = Literal::byte_string(middle);
            let suffix = Literal::byte_string(suffix);
            let first_ascii_mask = Literal::u128_suffixed(*first_ascii_mask);
            let first_ascii_only = *first_ascii_only;
            let first_min = Literal::usize_unsuffixed(*first_min as usize);
            let first_max = if *first_max == INFINITE {
                quote! { usize::MAX }
            } else {
                let max = Literal::usize_unsuffixed(*first_max as usize);
                quote! { #max }
            };
            let second_ascii_mask = Literal::u128_suffixed(*second_ascii_mask);
            let second_ascii_only = *second_ascii_only;
            let second_min = Literal::usize_unsuffixed(*second_min as usize);
            let second_max = if *second_max == INFINITE {
                quote! { usize::MAX }
            } else {
                let max = Literal::usize_unsuffixed(*second_max as usize);
                quote! { #max }
            };
            let first_test = em.unit_test(first_unit, &quote! { character });
            let second_test = em.unit_test(second_unit, &quote! { character });
            return quote! {
                static FIXED_FIELD_FINDER: #rt::OnceLock<#rt::Substring> =
                    #rt::OnceLock::new();

                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    #gated_required_guard
                    #rt::count_fixed_two_fields(
                        bytes,
                        #prefix,
                        #first_ascii_mask,
                        #first_ascii_only,
                        #first_min,
                        #first_max,
                        (|character| #first_test) as fn(char) -> bool,
                        #middle,
                        #second_ascii_mask,
                        #second_ascii_only,
                        #second_min,
                        #second_max,
                        (|character| #second_test) as fn(char) -> bool,
                        #suffix,
                        &FIXED_FIELD_FINDER,
                    )
                }
            };
        }
        if let [
            FixedFieldPiecePlan::Literal(prefix),
            FixedFieldPiecePlan::Run {
                ascii_mask: first_mask,
                ascii_only: true,
                min: first_min,
                max: first_max,
                ..
            },
            FixedFieldPiecePlan::Literal(first_separator),
            FixedFieldPiecePlan::Run {
                ascii_mask: second_mask,
                ascii_only: true,
                min: second_min,
                max: second_max,
                ..
            },
            FixedFieldPiecePlan::Literal(second_separator),
            FixedFieldPiecePlan::Run {
                ascii_mask: third_mask,
                ascii_only: true,
                min: third_min,
                max: third_max,
                ..
            },
        ] = branch.pieces.as_slice()
            && *first_max == INFINITE
            && *second_max == INFINITE
            && *third_max == INFINITE
            && first_separator == second_separator
            && first_separator.len() == 1
        {
            let prefix = Literal::byte_string(prefix);
            let separator = Literal::u8_unsuffixed(first_separator[0]);
            let first_mask = Literal::u128_suffixed(*first_mask);
            let second_mask = Literal::u128_suffixed(*second_mask);
            let third_mask = Literal::u128_suffixed(*third_mask);
            let first_min = Literal::usize_unsuffixed(*first_min as usize);
            let second_min = Literal::usize_unsuffixed(*second_min as usize);
            let third_min = Literal::usize_unsuffixed(*third_min as usize);
            return quote! {
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    #gated_required_guard
                    #rt::count_three_ascii_fields(
                        bytes,
                        #prefix,
                        #separator,
                        [#first_mask, #second_mask, #third_mask],
                        [#first_min, #second_min, #third_min],
                    )
                }
            };
        }
        if let [
            FixedFieldPiecePlan::Literal(prefix),
            FixedFieldPiecePlan::Run {
                ascii_mask: left_mask,
                ascii_only: true,
                min: left_min,
                max: left_max,
                ..
            },
            FixedFieldPiecePlan::Literal(marker),
            FixedFieldPiecePlan::Run {
                ascii_mask: right_mask,
                ascii_only: true,
                min: right_min,
                max: right_max,
                ..
            },
        ] = branch.pieces.as_slice()
            && *left_max == INFINITE
            && *right_max == INFINITE
            && marker.len() >= 2
        {
            let prefix = Literal::byte_string(prefix);
            let marker = Literal::byte_string(marker);
            let left_mask = Literal::u128_suffixed(*left_mask);
            let right_mask = Literal::u128_suffixed(*right_mask);
            let left_min = Literal::usize_unsuffixed(*left_min as usize);
            let right_min = Literal::usize_unsuffixed(*right_min as usize);
            return quote! {
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    #gated_required_guard
                    #rt::count_two_ascii_fields(
                        bytes,
                        #prefix,
                        #left_mask,
                        #left_min,
                        #marker,
                        #right_mask,
                        #right_min,
                    )
                }
            };
        }
    }
    let opener_guard = plan
        .branches
        .iter()
        .map(|branch| {
            let FixedFieldPiecePlan::Literal(opener) = branch.pieces.first()? else {
                return None;
            };
            (branch.anchor_piece > 0
                && opener.len() >= 4
                && branch.pieces[..branch.anchor_piece].iter().any(|piece| {
                    matches!(
                        piece,
                        FixedFieldPiecePlan::Run { ascii_mask, max: INFINITE, .. }
                            if ascii_mask.count_ones() > 64
                    )
                }))
            .then(|| str::from_utf8(opener).ok().map(str::to_owned))
            .flatten()
        })
        .collect::<Option<Vec<_>>>()
        .map(|mut openers| {
            openers.sort();
            openers.dedup();
            emit_required_literal_guard_with(&openers, rt, &quote! { 0 }, &quote! { return 0; })
        });
    let shared_opener_byte = (cx.opts.heuristics
        && !cx.opts.bytes
        && !cx.opts.right_to_left
        && cx.opts.forced_backend.is_none()
        && cx.opts.forced_operation.is_none()
        && plan.branches.len() > 1)
        .then(|| {
            let FixedFieldPiecePlan::Literal(opener) = plan.branches.first()?.pieces.first()?
            else {
                return None;
            };
            let prefix = opener.get(..4)?;
            let byte = prefix[0];
            (byte.is_ascii_punctuation()
                && plan.branches.iter().all(|branch| {
                    branch.anchor_piece == 0
                        && matches!(
                            branch.pieces.first(),
                            Some(FixedFieldPiecePlan::Literal(literal))
                                if literal.starts_with(prefix)
                        )
                }))
            .then_some(byte)
        })
        .flatten();
    let short_required_guard = if plan.branches.iter().all(|branch| branch.anchor_piece == 0) {
        shared_opener_byte.map_or_else(
            || gated_required_guard.clone(),
            |byte| {
                let byte = Literal::u8_suffixed(byte);
                quote! {
                    if bytes.len() > 256 {
                        #terminal_guard
                        if !#rt::contains_byte(bytes, 0, #byte) {
                            return 0;
                        }
                    } else {
                        #gated_required_guard
                    }
                }
            },
        )
    } else {
        required_guard.clone()
    };
    let required_guard = opener_guard.map_or(short_required_guard, |opener_guard| {
        let short_max = Literal::u64_unsuffixed(SHORT_BAND_MAX_LEN);
        quote! {
            if bytes.len() <= #short_max {
                #opener_guard
            } else {
                #required_guard
            }
        }
    });
    let anchors = plan
        .anchors
        .iter()
        .map(|anchor| Literal::string(String::from_utf8_lossy(anchor).as_ref()));
    let branches = plan.branches.iter().map(|branch| {
        let anchor_piece = Literal::usize_unsuffixed(branch.anchor_piece);
        let pieces = branch.pieces.iter().map(|piece| match piece {
            FixedFieldPiecePlan::Literal(literal) => {
                let literal = Literal::byte_string(literal);
                quote! { #rt::FixedFieldPiece::Literal(#literal) }
            }
            FixedFieldPiecePlan::Run {
                unit,
                ascii_mask,
                ascii_only,
                min,
                max,
            } => {
                let ascii_mask = Literal::u128_suffixed(*ascii_mask);
                let ascii_only = *ascii_only;
                let min = Literal::usize_unsuffixed(*min as usize);
                let max = if *max == INFINITE {
                    quote! { usize::MAX }
                } else {
                    let max = Literal::usize_unsuffixed(*max as usize);
                    quote! { #max }
                };
                let test = em.unit_test(unit, &quote! { character });
                quote! {
                    #rt::FixedFieldPiece::Run {
                        ascii_mask: #ascii_mask,
                        ascii_only: #ascii_only,
                        min: #min,
                        max: #max,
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
    let before_anchor =
        if let Some((ascii, non_ascii)) = fixed_field_before_anchor_edge(&plan.branches) {
            let ascii = Literal::u128_suffixed(ascii);
            quote! { ::core::option::Option::Some((#ascii, #non_ascii)) }
        } else {
            quote! { ::core::option::Option::None }
        };
    let count = quote! {
        static FIXED_FIELD_FINDER: #rt::OnceLock<#rt::LiteralSet> = #rt::OnceLock::new();
        static FIXED_FIELD_BRANCHES: &[#rt::FixedFieldBranch] =
            &[#(#branches),*];

        #entry_inline
        pub fn count(bytes: &[u8]) -> usize {
            #opener_skip
            #required_guard
            let finder = FIXED_FIELD_FINDER.get_or_init(|| {
                #rt::LiteralSet::new(&[#(#anchors),*], false)
            });
            #rt::count_fixed_field_sequences(
                bytes,
                finder,
                FIXED_FIELD_BRANCHES,
                #before_anchor,
            )
        }
    };
    lower_class_prefixed_field(plan, rt, cx.emitter, &count).unwrap_or(count)
}

pub(super) fn fixed_scalar_alternatives_eligible(branches: &[FixedFieldBranchPlan]) -> bool {
    branches.len() > 16
        && branches.iter().all(|branch| {
            branch.anchor_piece == 0
                && branch.pieces.iter().all(|piece| match piece {
                    FixedFieldPiecePlan::Literal(literal) => literal.is_ascii(),
                    FixedFieldPiecePlan::Run { min: 1, max: 1, .. } => true,
                    FixedFieldPiecePlan::Run { .. } => false,
                })
        })
}

pub(super) fn lower_fixed_scalar_alternatives(
    plan: &FixedOpenerFieldCount,
    rt: &TokenStream,
    em: &Emitter,
) -> Option<TokenStream> {
    if !fixed_scalar_alternatives_eligible(&plan.branches) || plan.late_suffixes.is_some() {
        return None;
    }
    let mut groups = BTreeMap::<u8, Vec<&FixedFieldBranchPlan>>::new();
    for branch in &plan.branches {
        let FixedFieldPiecePlan::Literal(opener) = branch.pieces.first()? else {
            return None;
        };
        if branch.anchor_piece != 0 || !opener.is_ascii() {
            return None;
        }
        groups.entry(*opener.first()?).or_default().push(branch);
    }
    let groups = groups
        .into_iter()
        .map(|(first, branches)| {
            fn opener(branch: &FixedFieldBranchPlan) -> &[u8] {
                match &branch.pieces[0] {
                    FixedFieldPiecePlan::Literal(literal) => literal.as_slice(),
                    FixedFieldPiecePlan::Run { .. } => unreachable!(),
                }
            }
            let head = opener(branches[0]);
            let common_len = head
                .iter()
                .enumerate()
                .take_while(|&(index, byte)| {
                    branches
                        .iter()
                        .all(|branch| opener(branch).get(index) == Some(byte))
                })
                .count();
            let common = Literal::byte_string(&head[..common_len]);
            let common_len_literal = Literal::usize_unsuffixed(common_len);
            let ascii_heads = branches
                .iter()
                .map(|branch| {
                    let mut masks = Vec::new();
                    for (index, piece) in branch.pieces.iter().enumerate() {
                        match piece {
                            FixedFieldPiecePlan::Literal(literal) if literal.is_ascii() => {
                                let literal = if index == 0 {
                                    &literal[common_len..]
                                } else {
                                    literal.as_slice()
                                };
                                masks.extend(literal.iter().map(|byte| 1u128 << byte));
                            }
                            FixedFieldPiecePlan::Run {
                                ascii_mask,
                                min: 1,
                                max: 1,
                                ..
                            } => masks.push(*ascii_mask),
                            _ => return None,
                        }
                        if masks.len() >= 4 {
                            break;
                        }
                    }
                    Some(masks)
                })
                .collect::<Option<Vec<_>>>()?;
            let ascii_guard = (branches.len() >= 4)
                .then(|| {
                    (0..4)
                        .filter_map(|offset| {
                            let mask = ascii_heads
                                .iter()
                                .try_fold(0u128, |union, head| Some(union | head.get(offset)?))?;
                            (mask.count_ones() <= 8).then_some((offset, mask))
                        })
                        .min_by_key(|(_, mask)| mask.count_ones())
                })
                .flatten()
                .map(|(offset, mask)| {
                    let members = (0u8..128)
                        .filter(|byte| mask & (1u128 << byte) != 0)
                        .map(Literal::u8_unsuffixed)
                        .collect::<Vec<_>>();
                    let offset = Literal::usize_unsuffixed(offset);
                    let admitted = if members.is_empty() {
                        quote! { false }
                    } else {
                        quote! { matches!(prefix[#offset], #(#members)|*) }
                    };
                    quote! {
                        let ::core::option::Option::Some(prefix) =
                            bytes[start + #common_len_literal..].get(..=#offset)
                        else {
                            return ::core::option::Option::None;
                        };
                        if prefix.is_ascii() && !(#admitted) {
                            return ::core::option::Option::None;
                        }
                    }
                });
            let branches = branches
                .iter()
                .map(|branch| {
                    let pieces = branch
                        .pieces
                        .iter()
                        .enumerate()
                        .map(|(index, piece)| match piece {
                            FixedFieldPiecePlan::Literal(literal) if literal.is_ascii() => {
                                let literal = if index == 0 {
                                    &literal[common_len..]
                                } else {
                                    literal.as_slice()
                                };
                                if literal.is_empty() {
                                    return Some(TokenStream::new());
                                }
                                let len = Literal::usize_unsuffixed(literal.len());
                                let literal = Literal::byte_string(literal);
                                Some(quote! {
                                    if !bytes[at..].starts_with(#literal) {
                                        break 'fixed_branch;
                                    }
                                    at += #len;
                                })
                            }
                            FixedFieldPiecePlan::Run {
                                unit,
                                min: 1,
                                max: 1,
                                ..
                            } => {
                                let test = em.unit_test(unit, &quote! { character });
                                Some(quote! {
                                    if at == bytes.len() {
                                        break 'fixed_branch;
                                    }
                                    let (character, width) = #rt::decode_char(bytes, at);
                                    if !(#test) {
                                        break 'fixed_branch;
                                    }
                                    at += width;
                                })
                            }
                            _ => None,
                        })
                        .collect::<Option<Vec<_>>>()?;
                    if pieces.iter().all(TokenStream::is_empty) {
                        return Some(quote! {
                            return ::core::option::Option::Some(start + #common_len_literal);
                        });
                    }
                    Some(quote! {
                        'fixed_branch: {
                            let mut at = start + #common_len_literal;
                            #(#pieces)*
                            return ::core::option::Option::Some(at);
                        }
                    })
                })
                .collect::<Option<Vec<_>>>()?;
            let first = Literal::u8_unsuffixed(first);
            Some(quote! {
                #first => {
                    if !bytes[start..].starts_with(#common) {
                        return ::core::option::Option::None;
                    }
                    #ascii_guard
                    #(#branches)*
                }
            })
        })
        .collect::<Option<Vec<_>>>()?;
    let anchors = plan
        .anchors
        .iter()
        .map(|anchor| Literal::string(str::from_utf8(anchor).expect("ASCII opener")));
    Some(quote! {
        #[inline(never)]
        fn count_fixed_scalar_alternative_end(bytes: &[u8], start: usize) -> Option<usize> {
            match bytes[start] {
                #(#groups)*
                _ => {}
            }
            ::core::option::Option::None
        }

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            static FIXED_SCALAR_FINDER: #rt::OnceLock<#rt::LiteralSet> = #rt::OnceLock::new();
            let finder = FIXED_SCALAR_FINDER
                .get_or_init(|| #rt::LiteralSet::new(&[#(#anchors),*], false));
            let mut from = 0usize;
            let mut count = 0usize;
            while let ::core::option::Option::Some((start, _)) = finder.find(bytes, from) {
                if let ::core::option::Option::Some(end) =
                    count_fixed_scalar_alternative_end(bytes, start)
                {
                    count += 1;
                    from = end;
                } else {
                    from = start + 1;
                }
            }
            count
        }
    })
}

pub(super) fn lower_class_prefixed_field(
    plan: &FixedOpenerFieldCount,
    rt: &TokenStream,
    em: &Emitter,
    long_count: &TokenStream,
) -> Option<TokenStream> {
    let [branch] = plan.branches.as_slice() else {
        return None;
    };
    let [
        FixedFieldPiecePlan::Run {
            unit: leading,
            min: 1,
            max: 1,
            ..
        },
        FixedFieldPiecePlan::Literal(opener),
        FixedFieldPiecePlan::Run {
            unit,
            min,
            max: INFINITE,
            ..
        },
        FixedFieldPiecePlan::Literal(suffix),
    ] = branch.pieces.as_slice()
    else {
        return None;
    };
    let [suffix] = suffix.as_slice() else {
        return None;
    };
    if branch.anchor_piece != 1 || !opener.is_ascii() || !suffix.is_ascii() {
        return None;
    }
    let offset = (0..opener.len()).min_by_key(|&offset| (byte_rank(opener[offset]), offset))?;
    let probe = Literal::u8_suffixed(opener[offset]);
    let remaining_opener = Literal::usize_unsuffixed(opener.len() - offset);
    let offset = Literal::usize_unsuffixed(offset);
    let opener_len = Literal::usize_unsuffixed(opener.len());
    let opener = Literal::byte_string(opener);
    let suffix = Literal::u8_suffixed(*suffix);
    let min = Literal::usize_unsuffixed(*min as usize);
    let leading = em.unit_test(leading, &quote! { character });
    let field = em.unit_test(unit, &quote! { character });
    let long_name = format_ident!("count_class_prefixed_long");
    let long_count = count::portfolio::renamed_count_entry(long_count.clone(), &long_name);
    Some(quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            let ::core::option::Option::Some(last) = #rt::last_byte_from(bytes, 0, #suffix)
            else {
                return 0;
            };
            #[inline(never)]
            fn count_class_prefixed_field(bytes: &[u8]) -> usize {
                #long_count
                if bytes.len() > 64 {
                    return #long_name(bytes);
                }
                let ::core::option::Option::Some(limit) = bytes.len()
                    .checked_sub(#remaining_opener)
                    .and_then(|length| length.checked_sub(#min))
                else {
                    return 0;
                };
                let probes = &bytes[..limit];
                let mut from = 0usize;
                let mut count = 0usize;
                while from + 1 + #offset < limit {
                    let at = #rt::scan_to(probes, from + 1 + #offset, &[#probe]);
                    if at == limit {
                        break;
                    }
                    let anchor = at - #offset;
                    from = anchor;
                    if !bytes[anchor..].starts_with(#opener) {
                        continue;
                    }
                    let previous = #rt::prev_char_boundary(bytes, anchor);
                    let (character, _) = #rt::decode_char(bytes, previous);
                    if !(#leading) {
                        continue;
                    }
                    let mut end = anchor + #opener_len;
                    let mut length = 0usize;
                    while end < bytes.len() {
                        let (character, width) = #rt::decode_char(bytes, end);
                        if !(#field) {
                            break;
                        }
                        end += width;
                        length += 1;
                    }
                    if length >= #min && bytes.get(end) == Some(&#suffix) {
                        count += 1;
                        from = end + 1;
                    }
                }
                count
            }
            count_class_prefixed_field(&bytes[..=last])
        }
    })
}

pub(super) fn lower_boundary_digit_marker_suffix(
    plan: BoundaryDigitMarkerSuffixCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let digit_test = em.unit_test(&plan.digits, &quote! { ch });
    let marker_test = em.unit_test(&plan.marker, &quote! { ch });
    let whitespace_test = em.unit_test(&plan.whitespace, &quote! { ch });
    let first_bytes = plan
        .first_bytes
        .iter()
        .map(|byte| Literal::u8_unsuffixed(*byte));
    let first_byte_count = Literal::usize_unsuffixed(plan.first_bytes.len());
    let suffixes = plan.suffixes.iter().map(|branch| {
        let units = branch.iter().map(|unit| {
            let test = em.unit_test(unit, &quote! { ch });
            quote! {
                if matches_suffix {
                    if suffix_end >= bytes.len() {
                        matches_suffix = false;
                    } else {
                        let (ch, char_len) = #rt::decode_char(bytes, suffix_end);
                        if #test {
                            suffix_end += char_len;
                        } else {
                            matches_suffix = false;
                        }
                    }
                }
            }
        });
        let end_boundary = boundary_test(plan.end, &quote! { bytes }, &quote! { suffix_end }, rt);
        quote! {
            if matched_end.is_none() {
                let mut suffix_end = suffix_start;
                let mut matches_suffix = true;
                #(#units)*
                if matches_suffix && #end_boundary {
                    matched_end = Some(suffix_end);
                }
            }
        }
    });
    let start_boundary = boundary_test(plan.start, &quote! { bytes }, &quote! { digit_start }, rt);
    quote! {
        const BOUNDARY_DIGIT_SUFFIX_FIRST_BYTES: [u8; #first_byte_count] =
            [#(#first_bytes),*];

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            let mut count = 0usize;
            let mut match_from = 0usize;
            let mut from = 0usize;
            while let Some(candidate) =
                #rt::find_byte_set(bytes, from, &BOUNDARY_DIGIT_SUFFIX_FIRST_BYTES)
            {
                let mut pos = candidate;
                let digit_end = pos;
                while pos > 0 {
                    if bytes[pos - 1] < 0x80 {
                        let ch = bytes[pos - 1] as char;
                        if !(#digit_test) {
                            break;
                        }
                        pos -= 1;
                    } else {
                        let previous = #rt::prev_char_boundary(bytes, pos);
                        let (ch, _) = #rt::decode_char(bytes, previous);
                        if !(#digit_test) {
                            break;
                        }
                        pos = previous;
                    }
                }
                let digit_start = pos;
                if digit_start == digit_end
                    || digit_start < match_from
                    || !(#start_boundary)
                {
                    from = candidate + 1;
                    continue;
                }

                let (ch, marker_len) = #rt::decode_char(bytes, candidate);
                if !(#marker_test) {
                    from = candidate + 1;
                    continue;
                }
                let mut suffix_start = candidate + marker_len;
                while suffix_start < bytes.len() {
                    let (ch, char_len) = #rt::decode_char(bytes, suffix_start);
                    if !(#whitespace_test) {
                        break;
                    }
                    suffix_start += char_len;
                }
                let mut matched_end = None;
                #(#suffixes)*
                let Some(end) = matched_end else {
                    from = candidate + 1;
                    continue;
                };

                count += 1;
                match_from = end;
                from = end;
            }
            count
        }
    }
}

pub(super) fn lower_suffix_decimal_field(
    plan: SuffixDecimalFieldCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let opts = cx.opts;
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let unit_parts = |unit: &SingleUnit| {
        let ascii_mask = (0u8..=127).fold(0u128, |mask, byte| {
            let character = byte as char;
            let matches = match unit {
                SingleUnit::One(expected) => character == *expected,
                SingleUnit::Notone(excluded) => character != *excluded,
                SingleUnit::Set(class) => class.contains(character),
            };
            mask | (u128::from(matches) << byte)
        });
        let ascii_only = match unit {
            SingleUnit::One(character) => character.is_ascii(),
            SingleUnit::Notone(_) => false,
            SingleUnit::Set(class) => class_matches_no_non_ascii(class),
        };
        let ascii_mask = Literal::u128_suffixed(ascii_mask);
        let test = em.unit_test(unit, &quote! { character });
        (ascii_mask, ascii_only, test)
    };
    let (digit_ascii_mask, digit_ascii_only, digit_test) = unit_parts(&plan.digits);
    let (has_gap, gap_ascii_mask, gap_ascii_only, gap_test) = if let Some(gap) = &plan.gap {
        let (mask, ascii_only, test) = unit_parts(gap);
        (true, mask, ascii_only, test)
    } else {
        (false, Literal::u128_suffixed(0), true, quote! { false })
    };
    let (has_tail, tail_ascii_mask, tail_ascii_only, tail_test, tail_excluded, end_z) =
        if let Some((tail, anchor)) = &plan.tail {
            let (mask, ascii_only, test) = unit_parts(tail);
            let excluded = match tail {
                SingleUnit::Notone(character) if character.is_ascii() => {
                    Literal::u16_unsuffixed(*character as u16)
                }
                _ => Literal::u16_unsuffixed(256),
            };
            (
                true,
                mask,
                ascii_only,
                test,
                excluded,
                matches!(anchor, AnchorKind::EndZ),
            )
        } else {
            (
                false,
                Literal::u128_suffixed(0),
                true,
                quote! { false },
                Literal::u16_unsuffixed(256),
                false,
            )
        };
    let marker = Literal::u8_unsuffixed(plan.marker);
    let decimal_separator = Literal::u8_unsuffixed(plan.decimal_separator);
    let terminator = Literal::u8_unsuffixed(opts.line_terminator);
    let boundary = boundary_test(plan.boundary, &quote! { bytes }, &quote! { position }, rt);
    if plan.gap.is_none() && plan.tail.is_none() {
        return quote! {
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #rt::count_suffix_decimal_fields_simple(
                    bytes,
                    #marker,
                    #decimal_separator,
                    #digit_ascii_mask,
                    #digit_ascii_only,
                    (|character| #digit_test) as fn(char) -> bool,
                    (|bytes, position| #boundary) as fn(&[u8], usize) -> bool,
                )
            }
        };
    }
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_suffix_decimal_fields(
                bytes,
                #marker,
                #decimal_separator,
                #digit_ascii_mask,
                #digit_ascii_only,
                (|character| #digit_test) as fn(char) -> bool,
                #has_gap,
                #gap_ascii_mask,
                #gap_ascii_only,
                (|character| #gap_test) as fn(char) -> bool,
                (|bytes, position| #boundary) as fn(&[u8], usize) -> bool,
                #has_tail,
                #tail_ascii_mask,
                #tail_ascii_only,
                (|character| #tail_test) as fn(char) -> bool,
                #tail_excluded,
                #end_z,
                #terminator,
            )
        }
    }
}
