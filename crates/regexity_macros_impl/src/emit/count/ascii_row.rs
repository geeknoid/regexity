use proc_macro2::{Literal, TokenStream};
use quote::quote;
use regexity_core::dfa::DFA_MATCH_FLAG;

use crate::dfa::Dfa;

use super::super::EmitContext;

fn word_idle_row(dfa: &Dfa) -> Option<usize> {
    let state = dfa.starts[1];
    if state == 0 {
        return None;
    }
    let row = usize::from(state).checked_mul(dfa.class_count)?;
    (0..128u8)
        .filter(|byte| byte.is_ascii_alphanumeric() || *byte == b'_')
        .all(|byte| dfa.trans[row + usize::from(dfa.byte_classes[usize::from(byte)])] == state)
        .then_some(row)
}

fn word_start_range(dfa: &Dfa, terminator: u8) -> Option<(u8, u8)> {
    word_idle_row(dfa)?;
    if terminator.is_ascii_alphanumeric()
        || terminator == b'_'
        || dfa
            .starts
            .iter()
            .any(|&state| dfa.eoi_match[usize::from(state)])
    {
        return None;
    }
    let mut candidates = [false; 128];
    for &start in &dfa.starts {
        let row = usize::from(start) * dfa.class_count;
        for byte in 0..128u8 {
            let entry = dfa.trans[row + usize::from(dfa.byte_classes[usize::from(byte)])];
            if byte.is_ascii_alphanumeric() || byte == b'_' {
                candidates[usize::from(byte)] |= entry != dfa.starts[1];
            } else if entry != dfa.starts[if byte == terminator { 2 } else { 3 }] {
                return None;
            }
        }
    }
    let ranges =
        super::super::heuristics::ascii_member_ranges(|byte| candidates[usize::from(byte)]);
    let [range] = ranges.as_slice() else {
        return None;
    };
    Some(*range)
}

fn short_word_rejects(dfa: &Dfa, terminator: u8, (lo, hi): (u8, u8)) -> Option<(usize, u128)> {
    let mut classes: Vec<_> = (lo..=hi)
        .map(|byte| usize::from(dfa.byte_classes[usize::from(byte)]))
        .collect();
    classes.sort_unstable();
    classes.dedup();
    let mut states = dfa.starts.to_vec();
    let mut mask = (0..128u8)
        .filter(|byte| !byte.is_ascii_alphanumeric() && *byte != b'_')
        .fold(0u128, |mask, byte| mask | (1u128 << byte));
    let mut best = None;
    'prefixes: for length in 1..=8 {
        let mut next = Vec::new();
        for &state in &states {
            let row = usize::from(state) * dfa.class_count;
            for &class in &classes {
                let entry = dfa.trans[row + class];
                if entry == 0 || entry & DFA_MATCH_FLAG != 0 || dfa.eoi_match[usize::from(entry)] {
                    break 'prefixes;
                }
                if !next.contains(&entry) {
                    if next.len() == 32 {
                        break 'prefixes;
                    }
                    next.push(entry);
                }
            }
        }
        for byte in 0..128u8 {
            if mask & (1u128 << byte) == 0 {
                continue;
            }
            let class = usize::from(dfa.byte_classes[usize::from(byte)]);
            let reset = dfa.starts[if byte == terminator { 2 } else { 3 }];
            if next
                .iter()
                .any(|&state| dfa.trans[usize::from(state) * dfa.class_count + class] != reset)
            {
                mask &= !(1u128 << byte);
            }
        }
        if mask == 0 {
            break;
        }
        best = Some((length, mask));
        states = next;
    }
    best
}

pub(in crate::emit) fn emit(
    dfa: &Dfa,
    tables: TokenStream,
    opts: &EmitContext,
    entry_scan: &TokenStream,
    terminator: TokenStream,
) -> Option<TokenStream> {
    let wide = dfa.trans.len() >= usize::from(DFA_MATCH_FLAG);
    let flag = if wide {
        1u32 << 31
    } else {
        u32::from(DFA_MATCH_FLAG)
    };
    // The dead state moves to the last row, so every live row lies below its
    // offset and one unsigned test finds both it and the flagged transitions.
    // An ordinary transition then bounds the next index by `limit + 255`,
    // which the padding keeps inside the table, so the walk needs no bounds
    // check.
    let width = dfa.class_count;
    let states = dfa.trans.len() / width;
    let dead = states.checked_sub(1)?;
    let row_of = |state: u16| -> Option<u32> {
        let index = match usize::from(state) {
            0 => dead,
            state => state - 1,
        };
        u32::try_from(index.checked_mul(width)?).ok()
    };
    let limit = row_of(0)?;
    if limit & flag != 0 {
        return None;
    }
    let padding = 256usize.saturating_sub(width);
    let capacity = (dfa.trans.len() + padding).checked_mul(if wide { 4 } else { 2 })?;
    let mut transitions = Vec::with_capacity(capacity);
    let mut eoi = Vec::with_capacity(states);
    for index in 0..states {
        let state = if index == dead { 0 } else { index + 1 };
        eoi.push(dfa.eoi_match[state]);
        for &entry in &dfa.trans[state * width..][..width] {
            let transition = row_of(entry & !DFA_MATCH_FLAG)?
                | if entry & DFA_MATCH_FLAG != 0 { flag } else { 0 };
            if wide {
                transitions.extend_from_slice(&transition.to_le_bytes());
            } else {
                transitions.extend_from_slice(&u16::try_from(transition).ok()?.to_le_bytes());
            }
        }
    }
    transitions.resize(capacity, 0);
    let word_idle = word_idle_row(dfa).and_then(|_| row_of(dfa.starts[1]));
    let start_rows = dfa
        .starts
        .iter()
        .map(|&state| row_of(state).map(Literal::u32_unsuffixed))
        .collect::<Option<Vec<_>>>()?;
    let rt = &opts.runtime_path;
    let transitions = Literal::byte_string(&transitions);
    let length = Literal::usize_unsuffixed(dfa.trans.len() + padding);
    let states = Literal::usize_unsuffixed(states);
    let width = Literal::usize_unsuffixed(width);
    let (element, limit, decode, row) = if wide {
        (
            quote!(u32),
            Literal::u32_suffixed(limit),
            quote! {
                {
                    let bytes = #transitions;
                    let mut rows = [0u32; #length];
                    let mut index = 0usize;
                    while index < #length {
                        let at = index * 4;
                        rows[index] = u32::from_le_bytes([
                            bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3],
                        ]);
                        index += 1;
                    }
                    rows
                }
            },
            quote! {
                usize::try_from(transition & 2147483647)
                    .expect("compiled DFA row fits the target index")
            },
        )
    } else {
        (
            quote!(u16),
            Literal::u16_suffixed(u16::try_from(limit).ok()?),
            quote!(#rt::decode_u16s(#transitions)),
            quote!(usize::from(transition & 32767)),
        )
    };
    let flag = Literal::u32_unsuffixed(flag);
    let eoi = eoi.iter();
    let word_range = word_start_range(dfa, opts.line_terminator);
    let short_rejects =
        word_range.and_then(|range| short_word_rejects(dfa, opts.line_terminator, range));
    let short_max = Literal::u64_unsuffixed(super::super::plan::SHORT_BAND_MAX_LEN);
    let idle = word_idle.map(|row| {
        let row = Literal::usize_unsuffixed(row as usize);
        quote! {
            if WORD_IDLE && row == #row {
                at = #rt::helpers::find_ascii_word_end(bytes, at);
            }
        }
    });
    let word_filter = word_range.map(|(lo_val, hi_val)| {
        let lo = Literal::u8_suffixed(lo_val);
        let hi = Literal::u8_suffixed(hi_val);
        let parameter = short_rejects.as_ref().map(|_| quote!(<const SHORT_WORDS: bool>));
        let reject = short_rejects.map(|(length, mask)| {
            let length = Literal::usize_unsuffixed(length);
            let mask = Literal::u128_suffixed(mask);
            quote! {
                if SHORT_WORDS {
                    let mut end = from + 1;
                    while end - from < #length
                        && bytes.get(end).is_some_and(|&byte| matches!(byte, #lo..=#hi))
                    {
                        end += 1;
                    }
                    if end == bytes.len() {
                        return ::core::option::Option::None;
                    }
                    let byte = bytes[end];
                    if byte.is_ascii() && (#mask >> byte) & 1 != 0 {
                        from = end + 1;
                        continue;
                    }
                }
            }
        });
        let range_is_word = (lo_val..=hi_val).all(|b| b.is_ascii_alphanumeric() || b == b'_');
        if range_is_word {
            quote! {
                #[inline(never)]
                fn search_word_start #parameter(bytes: &[u8], mut from: usize) -> ::core::option::Option<usize> {
                    while let ::core::option::Option::Some(hit) =
                        #rt::helpers::find_ascii_word_start_in_range(bytes, from, #lo, #hi)
                    {
                        from = hit;
                        #reject
                        return ::core::option::Option::Some(from);
                    }
                    ::core::option::Option::None
                }
            }
        } else {
            quote! {
                #[inline(never)]
                fn search_word_start #parameter(bytes: &[u8], mut from: usize) -> ::core::option::Option<usize> {
                    if from > 0 && (bytes[from - 1].is_ascii_alphanumeric() || bytes[from - 1] == b'_') {
                        from = #rt::helpers::find_ascii_word_end(bytes, from);
                    }
                    while let ::core::option::Option::Some(&byte) = bytes.get(from) {
                        if matches!(byte, #lo..=#hi) {
                            #reject
                            return ::core::option::Option::Some(from);
                        }
                        if byte.is_ascii_alphanumeric() || byte == b'_' {
                            from = #rt::helpers::find_ascii_word_end(bytes, from + 1);
                        } else {
                            from += 1;
                        }
                    }
                    ::core::option::Option::None
                }
            }
        }
    });
    let word_search = word_filter.as_ref().map(|_| {
        let argument = short_rejects.as_ref().map(|_| quote!(::<SHORT_WORDS>));
        let condition = short_rejects.as_ref().map(|_| quote!(|| SHORT_WORDS));
        quote! {
            let from = if WORD_IDLE #condition {
                search_word_start #argument(bytes, from)?
            } else {
                from
            };
        }
    });
    let has_entry_scan = !entry_scan.is_empty();
    let all_starts_equal = dfa.starts.iter().all(|&start| start == dfa.starts[0]);
    let reenter_entry_scan =
        has_entry_scan && all_starts_equal && short_rejects.is_none() && word_filter.is_none();
    let outer_label = if reenter_entry_scan {
        quote! { 'outer: }
    } else {
        TokenStream::new()
    };
    let chunk_reenter = if reenter_entry_scan {
        quote! {
            if end == 0 && row == START_ROWS[0] {
                from = at + (index + 1) * 16;
                continue 'outer;
            }
        }
    } else {
        TokenStream::new()
    };
    let entry_scan = if short_rejects.is_some() {
        quote! {
            let from = if SHORT_WORDS || (WORD_IDLE && SHORT_RESTARTS && from > 0) {
                from
            } else {
                (|| {
                    #entry_scan
                    ::core::option::Option::Some(from)
                })()?
            };
        }
    } else {
        entry_scan.clone()
    };
    let body = quote! {
            #[allow(long_running_const_eval, reason = "decode generated row offsets at compile time")]
            static ROW_TRANSITIONS: [#element; #length] = #decode;
            static ROW_EOI: [bool; #states] = [#(#eoi),*];
            const START_ROWS: [usize; 4] = [#(#start_rows),*];
            let tables = #tables;
            let mut count = 0usize;
            let mut from = 0usize;
            #outer_label while bytes.len() - from >= MIN_LEN {
                let ::core::option::Option::Some(scan_from) = (|| {
                    #entry_scan
                    #word_search
                    ::core::option::Option::Some(from)
                })() else {
                    break;
                };
                let previous = if scan_from == 0 {
                    0
                } else if bytes[scan_from - 1] == #terminator {
                    2
                } else if bytes[scan_from - 1].is_ascii_alphanumeric()
                    || bytes[scan_from - 1] == b'_'
                {
                    1
                } else {
                    3
                };
                let mut row = START_ROWS[previous];
                let mut at = scan_from;
                let mut end = 0usize;
                #idle
                'walk: loop {
                    if row >= #limit as usize {
                        break;
                    }
                    let (chunks, tail) = bytes[at..].as_chunks::<16>();
                    let mut special = ::core::option::Option::None;
                    'chunks: for (index, chunk) in chunks.iter().enumerate() {
                        for (offset, &byte) in chunk.iter().enumerate() {
                            let transition = ROW_TRANSITIONS
                                [row + usize::from(tables.byte_classes[usize::from(byte)])];
                            if transition >= #limit {
                                special = ::core::option::Option::Some((transition, index * 16 + offset));
                                break 'chunks;
                            }
                            row = transition as usize;
                        }
                        #chunk_reenter
                    }
                    if special.is_none() {
                        let base = chunks.len() * 16;
                        for (offset, &byte) in tail.iter().enumerate() {
                            let transition = ROW_TRANSITIONS
                                [row + usize::from(tables.byte_classes[usize::from(byte)])];
                            if transition >= #limit {
                                special = ::core::option::Option::Some((transition, base + offset));
                                break;
                            }
                            row = transition as usize;
                        }
                    }
                    let ::core::option::Option::Some((mut transition, offset)) = special else {
                        at = bytes.len();
                        break;
                    };
                    at += offset;
                    // A greedy repetition accepts at every byte it consumes, so
                    // walk a run of accepting transitions without re-chunking.
                    while transition & #flag != 0 {
                        end = at;
                        row = #row;
                        if row >= #limit as usize {
                            break 'walk;
                        }
                        at += 1;
                        let ::core::option::Option::Some(&byte) = bytes.get(at) else {
                            break 'walk;
                        };
                        transition = ROW_TRANSITIONS
                            [row + usize::from(tables.byte_classes[usize::from(byte)])];
                    }
                    row = #row;
                    at += 1;
                }
                if at == bytes.len() && ROW_EOI[row / #width] {
                    end = at;
                }
                if end == 0 { break; }
                debug_assert!(end > from);
                count += 1;
                from = end;
            }
            count
    };
    let body = if idle.is_some() {
        let short_parameter = short_rejects
            .as_ref()
            .map(|_| quote!(, const SHORT_WORDS: bool, const SHORT_RESTARTS: bool));
        let normal_argument = short_rejects.as_ref().map(|_| quote!(, false, false));
        let restart_dispatch = short_rejects.as_ref().map(|_| {
            quote! {
                if bytes.len() <= #short_max {
                    return count_rows::<true, false, true>(bytes);
                }
            }
        });
        let short_dispatch = short_rejects
            .zip(word_range)
            .map(|((length, mask), (lo, hi))| {
                let lo = Literal::u8_suffixed(lo);
                let hi = Literal::u8_suffixed(hi);
                let length = Literal::usize_unsuffixed(length + 1);
                let mask = Literal::u128_suffixed(mask);
                quote! {
                    if (bytes.len() <= #short_max
                        || bytes.iter().take(#length)
                            .position(|&byte| !matches!(byte, #lo..=#hi))
                            .is_some_and(|at| at > 0 && bytes[at].is_ascii()
                                && (#mask >> bytes[at]) & 1 != 0))
                        && bytes.first().is_some_and(|&byte| matches!(byte, #lo..=#hi))
                    {
                        return count_rows::<false, true, false>(bytes);
                    }
                }
            });
        quote! {
            #[inline]
            fn count_rows<const WORD_IDLE: bool #short_parameter>(bytes: &[u8]) -> usize {
                #body
            }
            #short_dispatch
            if bytes.first().is_some_and(|byte| byte.is_ascii_alphabetic() || *byte == b'_') {
                #restart_dispatch
                count_rows::<true #normal_argument>(bytes)
            } else {
                count_rows::<false #normal_argument>(bytes)
            }
        }
    } else {
        body
    };
    Some(quote! {
        #[inline(never)]
        fn count_short_runs(bytes: &[u8]) -> usize {
            #word_filter
            #body
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_prefix_filter_preserves_accepting_and_required_continuations() {
        for (pattern, length, required) in [
            (r"\b[0-9]{6,8}\b|\b[0-9]+:[0-9]+\b", Some(5), Some(b':')),
            (r"\b[0-9]+\.[0-9]+\b", Some(8), Some(b'.')),
            (r"\b[0-9]+\b", None, None),
        ] {
            let member = crate::RegexBuilder::new("ShortWords", pattern)
                .dialect(crate::dialect::Dialect::Rust)
                .analyze()
                .expect("fixture compiles");
            let dfa = &member.ctx.programs.ascii_dfa().expect("ASCII DFA").forward;
            let range = word_start_range(dfa, b'\n').expect("word-bounded digit starts");
            let proof = short_word_rejects(dfa, b'\n', range);
            assert_eq!(proof.map(|(length, _)| length), length, "{pattern}");
            if let Some(required) = required {
                let (_, mask) = proof.expect("short words without a required separator fail");
                assert_eq!(mask & (1u128 << required), 0, "{pattern}");
                assert_ne!(mask & (1u128 << b' '), 0, "{pattern}");
            }
        }
    }

    #[test]
    fn word_start_filter_admits_digit_boundary_alternations() {
        for pattern in [
            r"\b[0-9]{6,8}\b|\b[0-9]+:[0-9]+\b",
            "\\b\\d+(?:-\\d+)?(\\\\\\.\\d+)+(-\\w+)?\\b|\\b\\d+-\\d{6,8}(\\\\\\.\\d+)?\\b|\\b(19|20)\\d{2}\\d{2}\\d{2}(\\\\\\.\\d+)?\\b|\\b\\d{6,8}(\\\\\\.\\d+)?\\b",
        ] {
            let member = crate::RegexBuilder::new("WordStarts", pattern)
                .dialect(crate::dialect::Dialect::Rust)
                .analyze()
                .expect("fixture compiles");
            let dfa = member.ctx.programs.ascii_dfa().expect("ASCII Count DFA");
            assert_eq!(word_start_range(&dfa.forward, b'\n'), Some((b'0', b'9')));
        }
    }

    #[test]
    fn word_start_skipping_requires_exact_reset_states_and_nonaccepting_idle() {
        let mut trans = vec![0; 4 * 256];
        for byte in 0..128u8 {
            let word = byte.is_ascii_alphanumeric() || byte == b'_';
            trans[256 + usize::from(byte)] = if word { 1 } else { 2 };
            trans[512 + usize::from(byte)] = if byte.is_ascii_digit() {
                3
            } else if word {
                1
            } else {
                2
            };
            trans[768 + usize::from(byte)] = if byte.is_ascii_digit() {
                3
            } else if word {
                1
            } else {
                2 | DFA_MATCH_FLAG
            };
        }
        let mut dfa = Dfa {
            byte_classes: std::array::from_fn(|byte| byte as u8),
            class_count: 256,
            trans,
            eoi_match: vec![false, false, false, true],
            starts: [2, 1, 2, 2],
            literal_start: false,
        };
        assert_eq!(word_start_range(&dfa, b'\n'), Some((b'0', b'9')));
        assert!(word_start_range(&dfa, b'_').is_none());
        for (index, changed) in [
            (256 + usize::from(b'-'), 3),
            (512 + usize::from(b' '), 3),
            (256 + usize::from(b'_'), 1 | DFA_MATCH_FLAG),
        ] {
            let previous = dfa.trans[index];
            dfa.trans[index] = changed;
            assert!(word_start_range(&dfa, b'\n').is_none());
            dfa.trans[index] = previous;
        }
        dfa.eoi_match[1] = true;
        assert!(word_start_range(&dfa, b'\n').is_none());
    }

    #[test]
    fn word_skipping_refuses_changed_states_and_accepting_transitions() {
        let mut trans = vec![0; 3 * 256];
        for byte in 0..128u8 {
            if byte.is_ascii_alphanumeric() || byte == b'_' {
                trans[256 + usize::from(byte)] = 1;
            }
        }
        let mut dfa = Dfa {
            byte_classes: std::array::from_fn(|byte| byte as u8),
            class_count: 256,
            trans,
            eoi_match: vec![false; 3],
            starts: [2, 1, 2, 2],
            literal_start: false,
        };
        assert!(word_idle_row(&dfa).is_some());
        dfa.trans[256 + usize::from(b'E')] = 2;
        assert!(word_idle_row(&dfa).is_none());
        dfa.trans[256 + usize::from(b'E')] = 1 | DFA_MATCH_FLAG;
        assert!(word_idle_row(&dfa).is_none());
    }
}
