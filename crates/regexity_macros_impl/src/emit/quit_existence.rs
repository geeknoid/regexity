use proc_macro2::{Ident, Literal, Span, TokenStream};
use quote::quote;
use regexity_core::dfa::DFA_MATCH_FLAG;

use crate::dfa::Dfa;

use super::count::unicode_projection::ScalarProjector;

/// Emit `<prefix>_exists(bytes) -> Option<bool>`, a one-shot existence walk of
/// `dfa` over the whole haystack that answers `None` at the first non-ASCII
/// byte it reads.
///
/// With a `projector` a forward walk instead continues from that byte with
/// every later non-ASCII scalar replaced by its ASCII representative, which
/// preserves existence, and answers `None` only for an unrepresentable one.
///
/// `dfa` must judge every ASCII byte exactly, given ASCII context, which the
/// ASCII projection and a table that quits only for Unicode word boundaries
/// both do. Refusing a byte only when the walk reaches it, rather than
/// scanning the whole haystack first, lets an anchored walk that dies early
/// answer without reading the rest. A reverse walk starts at the end.
///
/// Returns `None` when the table is too wide for the encoding.
pub(super) fn emit(
    dfa: &Dfa,
    prefix: &str,
    reverse: bool,
    projector: Option<&ScalarProjector>,
    rt: &TokenStream,
) -> Option<TokenStream> {
    let quit_class = u8::try_from(dfa.class_count).ok()?;
    let width = dfa.class_count + 1;
    let states = dfa.trans.len() / dfa.class_count;
    // Live states keep their order below the dead row, so one unsigned test
    // catches the dead row, the quit row above it, and every flagged entry.
    let dead = states.checked_sub(1)?;
    let row_of = |state: u16| -> Option<u16> {
        let index = match usize::from(state) {
            0 => dead,
            state => state - 1,
        };
        u16::try_from(index * width).ok()
    };
    let limit = row_of(0)?;
    let quit = u16::try_from(states * width).ok()?;
    if quit & DFA_MATCH_FLAG != 0 {
        return None;
    }
    let mut classes = dfa.byte_classes;
    classes[0x80..].fill(quit_class);
    // An ordinary entry bounds the next index by `limit + 255`.
    let length = usize::from(limit) + 256;
    let mut transitions = Vec::with_capacity(length * 2);
    let mut eoi = Vec::with_capacity(dead);
    for state in 1..states {
        eoi.push(dfa.eoi_match[state]);
        for &entry in &dfa.trans[state * dfa.class_count..][..dfa.class_count] {
            let target = row_of(entry & !DFA_MATCH_FLAG)? | (entry & DFA_MATCH_FLAG);
            transitions.extend_from_slice(&target.to_le_bytes());
        }
        transitions.extend_from_slice(&quit.to_le_bytes());
    }
    transitions.resize(length * 2, 0);

    let start = row_of(dfa.starts[0])?;
    let exists = Ident::new(&format!("{prefix}_exists"), Span::call_site());
    if start == limit {
        let probe_fn = (!reverse).then(|| {
            let probe = Ident::new(&format!("{prefix}_probe"), Span::call_site());
            quote! {
                #[inline]
                fn #probe(bytes: &[u8], _budget: usize) -> ::core::option::Option<bool> {
                    #exists(bytes)
                }
            }
        });
        return Some(quote! {
            #[inline]
            fn #exists(bytes: &[u8]) -> ::core::option::Option<bool> {
                if #rt::is_ascii(bytes) {
                    ::core::option::Option::Some(false)
                } else {
                    ::core::option::Option::None
                }
            }
            #probe_fn
        });
    }
    let upper = prefix.to_uppercase();
    let classes_name = Ident::new(&format!("{upper}_CLASSES"), Span::call_site());
    let trans_name = Ident::new(&format!("{upper}_TRANS"), Span::call_site());
    let eoi_name = Ident::new(&format!("{upper}_EOI"), Span::call_site());
    let class_bytes = Literal::byte_string(&classes);
    let transitions = Literal::byte_string(&transitions);
    let eoi_bytes = Literal::byte_string(&eoi.iter().map(|&b| u8::from(b)).collect::<Vec<_>>());
    let length = Literal::usize_unsuffixed(length);
    let eoi_len = Literal::usize_unsuffixed(eoi.len());
    let width = Literal::usize_unsuffixed(width);
    let start = Literal::usize_unsuffixed(usize::from(start));
    let limit = Literal::u16_suffixed(limit);
    let quit = Literal::u16_suffixed(quit);
    let flag = Literal::u16_suffixed(DFA_MATCH_FLAG);
    let step = quote! {
        let transition = #trans_name[row + usize::from(#classes_name[usize::from(byte)])];
        if transition >= #limit {
            return ::core::option::Option::Some(transition & #flag != 0)
                .filter(|_| transition != #quit);
        }
        row = usize::from(transition);
    };
    let mut extra_block_tables = TokenStream::new();
    let walk = if let Some(ScalarProjector {
        refresh,
        two_byte_blocks,
        lead3_blocks,
        ..
    }) = projector.filter(|_| !reverse)
    {
        let quit_at = |at: TokenStream| {
            quote! {
                let transition = #trans_name[row + usize::from(#classes_name[usize::from(byte)])];
                if transition >= #limit {
                    if transition != #quit {
                        return ::core::option::Option::Some(transition & #flag != 0);
                    }
                    break 'ascii #at;
                }
                row = usize::from(transition);
            }
        };
        let chunk_step = quit_at(quote!(index * 16 + offset));
        let tail_step = quit_at(quote!(bytes.len() - tail.len() + offset));
        let use_block_tables = quit_class < 0xFF;
        let use_lead_fast = use_block_tables && dfa.class_count < 63;
        let non_ascii_loop = if use_lead_fast {
            let map_blocks = |blocks: &[u8]| -> Vec<u8> {
                blocks
                    .iter()
                    .map(|&rep| {
                        if rep == 0xFF {
                            0xFF
                        } else {
                            classes[usize::from(rep)]
                        }
                    })
                    .collect()
            };
            let two_mapped = map_blocks(two_byte_blocks);
            let three_mapped = map_blocks(lead3_blocks);
            let mut lead_fast = [0u8; 256];
            for b in 0usize..128 {
                lead_fast[b] = (classes[b] << 2) | 1;
            }
            for (offset, slot) in lead_fast[0xC2..=0xDF].iter_mut().enumerate() {
                let base = ((0xC2 + offset) & 0x1F) * 4;
                let c0 = two_mapped[base];
                if c0 != 0xFF
                    && two_mapped[base + 1] == c0
                    && two_mapped[base + 2] == c0
                    && two_mapped[base + 3] == c0
                {
                    *slot = (c0 << 2) | 2;
                }
            }
            for (offset, slot) in lead_fast[0xE0..=0xEF].iter_mut().enumerate() {
                let base = offset * 4;
                let c0 = three_mapped[base];
                if c0 != 0xFF
                    && three_mapped[base + 1] == c0
                    && three_mapped[base + 2] == c0
                    && three_mapped[base + 3] == c0
                {
                    *slot = (c0 << 2) | 3;
                }
            }
            let lead_name = Ident::new(&format!("{upper}_LEAD_FAST"), Span::call_site());
            let two_name = Ident::new(&format!("{upper}_TWO_BYTE_CLASSES"), Span::call_site());
            let three_name = Ident::new(&format!("{upper}_LEAD3_CLASSES"), Span::call_site());
            let lead_bytes = Literal::byte_string(&lead_fast);
            let two_bytes = Literal::byte_string(&two_mapped);
            let three_bytes = Literal::byte_string(&three_mapped);
            extra_block_tables = quote! {
                static #lead_name: [u8; 256] = *#lead_bytes;
                static #two_name: [u8; 128] = *#two_bytes;
                static #three_name: [u8; 64] = *#three_bytes;
            };
            quote! {
                while let ::core::option::Option::Some(&lead) = bytes.get(at) {
                    let packed = #lead_name[usize::from(lead)];
                    let class = if packed != 0 {
                        at += usize::from(packed & 3);
                        usize::from(packed >> 2)
                    } else if lead.wrapping_sub(0xC2) < 0x1E && at + 1 < bytes.len() {
                        let block =
                            (usize::from(lead & 0x1F) << 2) | (usize::from(bytes[at + 1] >> 4) & 3);
                        let fast = #two_name[block];
                        if fast != 0xFF {
                            at += 2;
                            usize::from(fast)
                        } else {
                            let (code, width) = #rt::decode_scalar_code(bytes, at);
                            at += width;
                            #refresh
                            usize::from(#classes_name[usize::from(projected)])
                        }
                    } else if lead.wrapping_sub(0xE0) < 0x10 && at + 2 < bytes.len() {
                        let block =
                            (usize::from(lead - 0xE0) << 2) | (usize::from(bytes[at + 1] >> 4) & 3);
                        let fast = #three_name[block];
                        if fast != 0xFF {
                            at += 3;
                            usize::from(fast)
                        } else {
                            let (code, width) = #rt::decode_scalar_code(bytes, at);
                            at += width;
                            #refresh
                            usize::from(#classes_name[usize::from(projected)])
                        }
                    } else {
                        let (code, width) = #rt::decode_scalar_code(bytes, at);
                        at += width;
                        #refresh
                        usize::from(#classes_name[usize::from(projected)])
                    };
                    // Every byte fed here is ASCII, so the walk cannot reach the quit row.
                    let transition = #trans_name[row + class];
                    if transition >= #limit {
                        return ::core::option::Option::Some(transition & #flag != 0);
                    }
                    row = usize::from(transition);
                }
            }
        } else {
            quote! {
                while let ::core::option::Option::Some(&lead) = bytes.get(at) {
                    let class = if lead < 0x80 {
                        at += 1;
                        usize::from(#classes_name[usize::from(lead)])
                    } else {
                        let (code, width) = #rt::decode_scalar_code(bytes, at);
                        at += width;
                        #refresh
                        usize::from(#classes_name[usize::from(projected)])
                    };
                    // Every byte fed here is ASCII, so the walk cannot reach the quit row.
                    let transition = #trans_name[row + class];
                    if transition >= #limit {
                        return ::core::option::Option::Some(transition & #flag != 0);
                    }
                    row = usize::from(transition);
                }
            }
        };
        quote! {
            let mut at = if bytes.first().is_some_and(|&b| b >= 0x80) {
                0
            } else {
                'ascii: {
                    let (chunks, tail) = bytes.as_chunks::<16>();
                    for (index, chunk) in chunks.iter().enumerate() {
                        for (offset, &byte) in chunk.iter().enumerate() {
                            #chunk_step
                        }
                    }
                    for (offset, &byte) in tail.iter().enumerate() {
                        #tail_step
                    }
                    return ::core::option::Option::Some(#eoi_name[row / #width]);
                }
            };
            let (mut low, mut high, mut projected) = (0u32, 0u32, 0u8);
            #non_ascii_loop
        }
    } else if reverse {
        quote! {
            let (head, chunks) = bytes.as_rchunks::<16>();
            for chunk in chunks.iter().rev() {
                for &byte in chunk.iter().rev() {
                    #step
                }
            }
            for &byte in head.iter().rev() {
                #step
            }
        }
    } else {
        quote! {
            let (chunks, tail) = bytes.as_chunks::<16>();
            for chunk in chunks {
                for &byte in chunk {
                    #step
                }
            }
            for &byte in tail {
                #step
            }
        }
    };
    let projector_support = projector
        .filter(|_| !reverse)
        .map(|projector| &projector.support);
    let probe_fn = (!reverse).then(|| {
        let probe = Ident::new(&format!("{prefix}_probe"), Span::call_site());
        quote! {
            #[inline]
            fn #probe(bytes: &[u8], budget: usize) -> ::core::option::Option<bool> {
                if bytes.len() <= budget {
                    return #exists(bytes);
                }
                let mut row: usize = #start;
                for &byte in &bytes[..budget] {
                    let transition = #trans_name[row + usize::from(#classes_name[usize::from(byte)])];
                    if transition >= #limit {
                        return ::core::option::Option::Some(transition & #flag != 0)
                            .filter(|_| transition != #quit);
                    }
                    row = usize::from(transition);
                }
                ::core::option::Option::None
            }
        }
    });
    Some(quote! {
        #projector_support
        #extra_block_tables
        static #classes_name: [u8; 256] = #rt::decode_classes(#class_bytes);
        static #trans_name: [u16; #length] = #rt::decode_u16s(#transitions);
        static #eoi_name: [bool; #eoi_len] = #rt::decode_flags(#eoi_bytes);

        #[inline]
        fn #exists(bytes: &[u8]) -> ::core::option::Option<bool> {
            let mut row: usize = #start;
            #walk
            ::core::option::Option::Some(#eoi_name[row / #width])
        }

        #probe_fn
    })
}
