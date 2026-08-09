//! NFA class-run entry points, repetition span, and nullable-prefix count shortcuts.

use super::*;

pub(in crate::emit) fn class_run_alternative<'a>(
    root: &'a Node,
    opts: &EmitContext,
) -> Option<(&'a CharClass, u8)> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } => peel(child),
            _ => node,
        }
    }
    if !opts.heuristics || opts.bytes || opts.right_to_left || opts.capture_count != 0 {
        return None;
    }
    let Node::Loop {
        child,
        min: 1,
        max: INFINITE,
        kind: LoopKind::Greedy,
    } = peel(root)
    else {
        return None;
    };
    let Node::Alternate(branches) = peel(child) else {
        return None;
    };
    let class = branches.iter().find_map(|branch| match peel(branch) {
        Node::Set(class) if !class.has_ops() => Some(class),
        _ => None,
    })?;
    let mut marker = None;
    for branch in branches {
        if matches!(peel(branch), Node::Set(other) if other == class) {
            continue;
        }
        let Node::Concatenate(children) = peel(branch) else {
            return None;
        };
        let [first, second, ..] = children.as_slice() else {
            return None;
        };
        if !matches!(peel(first), Node::Set(other) if other == class) {
            return None;
        }
        let character = match peel(second) {
            Node::One(character) => *character,
            Node::Multi(literal) => literal.chars().next()?,
            _ => return None,
        };
        if !character.is_ascii() || class.contains(character) {
            return None;
        }
        let byte = character as u8;
        if marker.is_some_and(|other| other != byte) {
            return None;
        }
        marker = Some(byte);
    }
    Some((class, marker?))
}

pub(super) fn emit_class_start(class: &CharClass, opts: &EmitContext) -> TokenStream {
    let rt = &opts.runtime_path;
    let emitter = Emitter::new(rt.clone(), Dir::Forward, 1);
    let test = emitter.class_test(class, &quote! { character });
    let widths = (0u8..=255).map(|byte| {
        Literal::u8_suffixed(if byte.is_ascii() {
            u8::from(!class.contains(char::from(byte)))
        } else if byte < 0xC0 {
            1
        } else if byte < 0xE0 {
            2
        } else if byte < 0xF0 {
            3
        } else {
            4
        })
    });
    let ranges = ascii_member_ranges(|byte| class.contains(char::from(byte)))
        .into_iter()
        .map(|(lo, hi)| quote! { (#lo, #hi) });
    let mut prefixes = [0u64; 64];
    for character in (0x80..=0x10_FFFF).filter_map(char::from_u32) {
        if class.contains(character) {
            let mut encoded = [0; 4];
            let bytes = character.encode_utf8(&mut encoded).as_bytes();
            prefixes[usize::from(bytes[0] & 0x3F)] |= 1u64 << (bytes[1] & 0x3F);
        }
    }
    if prefixes.iter().all(|&mask| mask == 0) {
        let ascii_bytes: Vec<u8> = (0u8..128)
            .filter(|&byte| class.contains(char::from(byte)))
            .collect();
        if (1..=3).contains(&ascii_bytes.len()) {
            let literals = ascii_bytes.into_iter().map(Literal::u8_suffixed);
            return quote! {
                |bytes: &[u8], at: usize| #rt::find_byte_set(bytes, at, &[#(#literals),*])
            };
        }
        return quote! {
            |bytes: &[u8], at: usize| {
                static FIRST: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                FIRST
                    .get_or_init(|| #rt::RangeScanner::new(&[#(#ranges),*], false))
                    .find(bytes, at)
            }
        };
    }
    let prefixes = prefixes.map(Literal::u64_suffixed);
    quote! {
        |bytes: &[u8], mut at: usize| {
            while bytes.get(at).is_some_and(|byte| byte & 0xC0 == 0x80) {
                at += 1;
            }
            const PREFIXES: [u64; 64] = [#(#prefixes),*];
            const WIDTHS: [u8; 256] = [#(#widths),*];
            let mut ascii_skipped = 0u8;
            let mut first_scanner: ::core::option::Option<&'static #rt::RangeScanner> =
                ::core::option::Option::None;
            loop {
                let &byte = bytes.get(at)?;
                let width = WIDTHS[usize::from(byte)];
                if width == 0 {
                    return ::core::option::Option::Some(at);
                }
                if width == 1 {
                    at += 1;
                    ascii_skipped += 1;
                    if ascii_skipped == 16 {
                        // SIMD skips ASCII gaps, but every Unicode lead is a
                        // candidate. Do not reenter it for Unicode-dense gaps.
                        static FIRST: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                        let first = *first_scanner.get_or_insert_with(|| {
                            FIRST.get_or_init(|| #rt::RangeScanner::new(&[#(#ranges),*], true))
                        });
                        at = first.find(bytes, at)?;
                        ascii_skipped = 0;
                    }
                    continue;
                }
                ascii_skipped = 0;
                // A missing prefix excludes every scalar with these first
                // two UTF-8 bytes, without decoding or classifying.
                let second = *bytes.get(at + 1)?;
                if (PREFIXES[usize::from(byte & 0x3F)] >> (second & 0x3F)) & 1 == 0 {
                    at += usize::from(width);
                    // Fold an adjacent rejected ASCII scalar into this step.
                    at += usize::from(bytes.get(at).is_some_and(|byte| WIDTHS[usize::from(*byte)] == 1));
                    continue;
                }
                let (character, width) = #rt::decode_char(bytes, at);
                if #test {
                    return ::core::option::Option::Some(at);
                }
                at += width;
            }
        }
    }
}

pub(in crate::emit) fn nfa_deterministic_repetition_span(
    root: &Node,
    opts: &EmitContext,
) -> Option<TokenStream> {
    fn literal(node: &Node) -> Option<String> {
        match node {
            Node::One(character) => Some(character.to_string()),
            Node::Multi(text) => Some(text.clone()),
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

    fn unit_test(unit: &SingleUnit, opts: &EmitContext) -> (Literal, TokenStream) {
        let mask = Literal::u128_suffixed((0u8..=127).fold(0u128, |mask, byte| {
            mask | (u128::from(contains(unit, char::from(byte))) << byte)
        }));
        let emitter = Emitter::new(opts.runtime_path.clone(), Dir::Forward, 1);
        (mask, emitter.unit_test(unit, &quote! { character }))
    }

    if !opts.heuristics || opts.bytes || opts.right_to_left || opts.capture_count != 0 {
        return None;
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
    let (Node::Set(class), alternatives) = branches.split_last()? else {
        return None;
    };
    if alternatives.is_empty() {
        return None;
    }
    let rt = &opts.runtime_path;
    let mut tails = Vec::new();
    for branch in alternatives {
        let Node::Concatenate(children) = branch else {
            return None;
        };
        let [Node::Set(first), tail @ ..] = children.as_slice() else {
            return None;
        };
        let marker = literal(tail.first()?)?.chars().next()?;
        if first != class || !marker.is_ascii() || class.contains(marker) {
            return None;
        }
        let mut steps = TokenStream::new();
        for (index, node) in tail.iter().enumerate() {
            if let Some(text) = literal(node) {
                let width = text.len();
                let text = Literal::byte_string(text.as_bytes());
                steps.extend(quote! {
                    if !bytes.get(at..)?.starts_with(#text) {
                        return ::core::option::Option::None;
                    }
                    at += #width;
                });
                continue;
            }
            let unit = match node {
                Node::Set(class) => SingleUnit::Set(class.clone()),
                Node::Notone(character) => SingleUnit::Notone(*character),
                Node::SingleLoop {
                    unit,
                    min,
                    max: INFINITE,
                    kind: LoopKind::Greedy | LoopKind::Atomic,
                } => {
                    // Excluded closing literals make greedy tails deterministic.
                    // An excluded opener also bounds failed scans across retries.
                    let opener = literal(tail.get(index.checked_sub(1)?)?)?
                        .chars()
                        .next_back()?;
                    let closer = literal(tail.get(index + 1)?)?.chars().next()?;
                    if contains(unit, opener) || contains(unit, closer) {
                        return None;
                    }
                    if *min <= 1
                        && let Some(ScanKind::Stops(stops)) = loop_scan(unit)
                    {
                        let stops = Literal::byte_string(&stops);
                        let required = *min == 1;
                        steps.extend(quote! {
                            let next = #rt::scan_to(bytes, at, #stops);
                            if #required && next == at {
                                return ::core::option::Option::None;
                            }
                            at = next;
                        });
                        continue;
                    }
                    let (mask, test) = unit_test(unit, opts);
                    let min = *min as usize;
                    steps.extend(quote! {
                        let mut count = 0usize;
                        while let ::core::option::Option::Some(&byte) = bytes.get(at) {
                            let width = if byte.is_ascii() {
                                if (#mask >> byte) & 1 == 0 {
                                    break;
                                }
                                1
                            } else {
                                let (character, width) = #rt::decode_char(bytes, at);
                                if !(#test) {
                                    break;
                                }
                                width
                            };
                            at += width;
                            count += 1;
                        }
                        if count < #min {
                            return ::core::option::Option::None;
                        }
                    });
                    continue;
                }
                _ => return None,
            };
            let (mask, test) = unit_test(&unit, opts);
            steps.extend(quote! {
                let &byte = bytes.get(at)?;
                let width = if byte.is_ascii() {
                    if (#mask >> byte) & 1 == 0 {
                        return ::core::option::Option::None;
                    }
                    1
                } else {
                    let (character, width) = #rt::decode_char(bytes, at);
                    if !(#test) {
                        return ::core::option::Option::None;
                    }
                    width
                };
                at += width;
            });
        }
        tails.push(quote! {
            if let ::core::option::Option::Some(next) = (|| {
                let mut at = end;
                #steps
                ::core::option::Option::Some(at)
            })() {
                end = next;
                break 'alternatives;
            }
        });
    }
    let (mask, test) = unit_test(&SingleUnit::Set(class.clone()), opts);
    let first = emit_class_start(class, opts);
    Some(quote! {
        |bytes: &[u8], from: usize| {
            let start = (#first)(bytes, from)?;
            let (_, mut end) = #rt::find_class_run(
                bytes, start, #mask, #mask,
                (|character| #test) as fn(char) -> bool,
                (|character| #test) as fn(char) -> bool,
            )?;
            loop {
                'alternatives: {
                    #(#tails)*
                    return ::core::option::Option::Some((start, end));
                }
                // The bare final C always accepts, so no later iteration can
                // force an earlier tail choice to backtrack.
                let run_start = end;
                while let ::core::option::Option::Some(&byte) = bytes.get(end) {
                    let width = if byte.is_ascii() {
                        if (#mask >> byte) & 1 == 0 {
                            break;
                        }
                        1
                    } else {
                        let (character, width) = #rt::decode_char(bytes, end);
                        if !(#test) {
                            break;
                        }
                        width
                    };
                    end += width;
                }
                if end == run_start {
                    return ::core::option::Option::Some((start, end));
                }
            }
        }
    })
}

pub(in crate::emit) fn nfa_class_run_entry_points(
    root: &Node,
    opts: &EmitContext,
) -> Option<TokenStream> {
    if !opts.heuristics || opts.bytes || opts.right_to_left || opts.capture_count != 0 {
        return None;
    }
    let MaximalClassRunCount::Pure { class, min } = maximal_class_run_count(root)? else {
        return None;
    };
    let rt = &opts.runtime_path;
    let single = min == 1;
    let min = Literal::usize_unsuffixed(min as usize);
    let (span, contains, scanner) = if let Some((ranges, false)) = class_run_ranges(&class) {
        let ranges = ranges.iter().map(|(lo, hi)| {
            let lo = Literal::u8_unsuffixed(*lo);
            let hi = Literal::u8_unsuffixed(*hi);
            quote! { (#lo, #hi) }
        });
        (
            quote! {
                let scanner = class_span_scanner();
                let start = scanner.find_run(bytes, from, #min)?;
                let end = scanner.find_complement(bytes, start + #min).unwrap_or(bytes.len());
                ::core::option::Option::Some((start, end))
            },
            quote! { class_span_scanner().find_run(bytes, from, #min).is_some() },
            quote! {
                fn class_span_scanner() -> &'static #rt::RangeScanner {
                    static SCANNER: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                    SCANNER.get_or_init(|| #rt::RangeScanner::new(&[#(#ranges),*], false))
                }
            },
        )
    } else if single {
        let emitter = Emitter::new(rt.clone(), Dir::Forward, 1);
        let test = emitter.class_test(&class, &quote! { character });
        let mask = Literal::u128_suffixed((0u8..=127).fold(0u128, |mask, byte| {
            mask | (u128::from(class.contains(byte as char)) << byte)
        }));
        (
            quote! {
                #rt::find_class_run(
                    bytes, from, #mask, #mask,
                    (|character| #test) as fn(char) -> bool,
                    (|character| #test) as fn(char) -> bool,
                )
            },
            quote! {
                #rt::contains_class_run(
                    bytes, from, #mask, (|character| #test) as fn(char) -> bool,
                )
            },
            TokenStream::new(),
        )
    } else {
        return None;
    };
    Some(quote! {
        #scanner

        #[inline]
        fn class_find_span(bytes: &[u8], from: usize) -> ::core::option::Option<(usize, usize)> {
            #span
        }

        #[inline]
        pub fn run_is_match(bytes: &[u8], from: usize) -> bool {
            #contains
        }

        pub use run_from as run_find_from;
        pub use run_from as run_captures_from;
    })
}

pub(in crate::emit) fn nfa_nullable_prefix_count_shortcut(
    root: &Node,
    opts: &EmitContext,
) -> Option<TokenStream> {
    const MAX_PREFIXES: usize = 16;

    fn capture_child(mut node: &Node) -> &Node {
        while let Node::Capture { child, .. } = node {
            node = child;
        }
        node
    }

    if !opts.heuristics || opts.right_to_left {
        return None;
    }
    let Node::Alternate(branches) = capture_child(root) else {
        return None;
    };
    let empty = branches
        .iter()
        .position(|branch| matches!(capture_child(branch), Node::Empty))?;
    let mut prefixes = Vec::new();
    for branch in &branches[..empty] {
        let prefix = super::emitter::branch_literal_prefix_bytes(branch)?;
        if !prefixes.contains(&prefix) {
            if prefixes.len() == MAX_PREFIXES {
                return None;
            }
            prefixes.push(prefix);
        }
    }
    let tests = prefixes.iter().map(|prefix| {
        let prefix = Literal::byte_string(prefix);
        quote! { bytes[from..].starts_with(#prefix) }
    });
    let candidate = if prefixes.is_empty() {
        quote! { false }
    } else {
        quote! { #(#tests)||* }
    };
    let rt = &opts.runtime_path;
    Some(quote! {
        |bytes: &[u8], from: usize| {
            if #candidate {
                ::core::option::Option::None
            } else {
                // Every earlier alternative needs a missing prefix; the empty
                // alternative wins here without changing the driver's cursor.
                ::core::option::Option::Some(#rt::helpers::IndexedSpanShortcut::Match {
                    start: from,
                    end: from,
                })
            }
        }
    })
}

pub(in crate::emit) fn nfa_class_run_span_shortcut(
    root: &Node,
    opts: &EmitContext,
) -> Option<TokenStream> {
    let (class, marker) = class_run_alternative(root, opts)?;
    let marker = Literal::u8_unsuffixed(marker);
    let mask = (0u8..=127).fold(0u128, |mask, byte| {
        mask | (u128::from(class.contains(byte as char)) << byte)
    });
    let mask = Literal::u128_suffixed(mask);
    let rt = &opts.runtime_path;
    let emitter = Emitter::new(rt.clone(), Dir::Forward, 1);
    let test = emitter.class_test(class, &quote! { character });
    // Before the final scalar, every nonbare branch dies at the next C.
    // Retaining that scalar preserves ordered marker alternatives and bare
    // fallback; restarting on the original bytes preserves tail assertions.
    Some(quote! {
        |bytes: &[u8], from: usize| {
            let ::core::option::Option::Some((start, end)) = #rt::find_class_run(
                bytes,
                from,
                #mask,
                #mask,
                (|character| #test) as fn(char) -> bool,
                (|character| #test) as fn(char) -> bool,
            ) else {
                return ::core::option::Option::Some(#rt::helpers::IndexedSpanShortcut::NoMatch);
            };
            if bytes.get(end) == ::core::option::Option::Some(&#marker) {
                ::core::option::Option::Some(#rt::helpers::IndexedSpanShortcut::Prefix {
                    start,
                    at: #rt::prev_char_boundary(bytes, end),
                })
            } else {
                ::core::option::Option::Some(#rt::helpers::IndexedSpanShortcut::Match {
                    start,
                    end,
                })
            }
        }
    })
}

pub(super) fn emit_class_run_is_match(
    class: &CharClass,
    opts: &EmitContext,
    inner: TokenStream,
    inner_module: &Ident,
) -> TokenStream {
    let type_ident = Ident::new(&opts.type_name, Span::call_site());
    let module = format_ident!("__regexity_{}", opts.type_name.to_lowercase());
    let rt = &opts.runtime_path;
    let attrs = &opts.attributes;
    let vis = &opts.visibility;
    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(&opts.pattern));
    let first = emit_class_start(class, opts);
    let find = if module_exports_function(&inner, inner_module, "run_find_from") {
        format_ident!("run_find_from")
    } else {
        format_ident!("run_from")
    };
    let captures = if module_exports_function(&inner, inner_module, "run_captures_from") {
        format_ident!("run_captures_from")
    } else {
        format_ident!("run_from")
    };
    let count = if module_exports_function(&inner, inner_module, "count") {
        quote! { #inner_module::count(bytes) }
    } else {
        quote! {
            #rt::count_matches::<1, _>(
                bytes, true, MIN_LEN, #inner_module::run_from, true,
            )
        }
    };
    let push_type = emit_push_type(&type_ident, vis, rt, false, opts.push);
    quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            #inner
            pub use #inner_module::{
                NCAPS, NGROUPS, MIN_LEN, STATIC_NGROUPS, PATTERN, Caps, CAPTURE_NAMES, run_from,
            };

            #[inline]
            fn first(bytes: &[u8], at: usize) -> ::core::option::Option<usize> {
                (#first)(bytes, at)
            }

            #[inline]
            pub fn run_is_match(bytes: &[u8], from: usize) -> bool {
                // Every branch starts in C, and the bare C branch always accepts.
                first(bytes, from).is_some()
            }

            pub use #inner_module::#find as run_find_from;
            pub use #inner_module::#captures as run_captures_from;

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #count
            }
        }
        #rt::impl_regex!(@ltr_operations_count #type_ident, #module, str, true);
        #push_type
    }
}

pub(super) fn nfa_absent_alternative_count_guard(root: &Node, opts: &EmitContext) -> TokenStream {
    nfa_absent_alternative_count_guard_after(root, opts, &[])
}

/// Reject an anchored broad run without a required byte or class pair before a newline.
pub(in crate::emit) fn anchored_prefix_count_probe(root: &Node, opts: &EmitContext) -> TokenStream {
    fn broad_leading_run(node: &Node) -> bool {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => broad_leading_run(child),
            Node::Concatenate(children) => children
                .iter()
                .find(|child| !matches!(child, Node::Empty | Node::Anchor(AnchorKind::Beginning)))
                .is_some_and(broad_leading_run),
            Node::SingleLoop {
                unit: SingleUnit::Notone('\n'),
                max: INFINITE,
                ..
            } => true,
            _ => false,
        }
    }

    if !broad_leading_run(root) {
        return TokenStream::new();
    }
    let required = required_ascii_bytes(root)
        .into_iter()
        .filter(|&byte| {
            byte != b'\n' && start_anchored_required_byte_stops(root, opts, byte).contains(&b'\n')
        })
        .min_by_key(|&byte| byte_rank(byte));
    let rt = &opts.runtime_path;
    if let Some(required) = required {
        let required = Literal::u8_suffixed(required);
        return quote! {
            let anchored_candidate = #rt::scan_to(bytes, 0, &[#required, 10u8]);
            if bytes.get(anchored_candidate) != ::core::option::Option::Some(&#required) {
                return 0;
            }
        };
    }
    if !start_anchored_stop_bytes(root, opts).contains(&b'\n') {
        return TokenStream::new();
    }
    let pairs = required_ascii_class_pairs(root);
    if pairs.is_empty() {
        return TokenStream::new();
    }
    let guards = pairs.into_iter().map(|(left, right)| {
        let left = Literal::u128_suffixed(left);
        let right = Literal::u128_suffixed(right);
        quote! {
            {
                const ANCHORED_REQUIRED_PAIR_LEFT: #rt::ByteClass =
                    #rt::ByteClass::new(#left, 0);
                const ANCHORED_REQUIRED_PAIR_RIGHT: #rt::ByteClass =
                    #rt::ByteClass::new(#right, 0);
                if ANCHORED_REQUIRED_PAIR_LEFT.find_adjacent_where(
                    &ANCHORED_REQUIRED_PAIR_RIGHT, anchored_bytes, 0, |_| true,
                ).is_none() {
                    return 0;
                }
            }
        }
    });
    quote! {
        if bytes.len() <= 256 {
            let anchored_bytes = #rt::stop_prefix(bytes, &[10u8]);
            #(#guards)*
        }
    }
}

/// Up to two ASCII bytes that no unit of a start-anchored `root` can match,
/// newline first and then the most common.
///
/// A start-anchored match, and every byte it requires, lies before the first
/// of these bytes, so a required-byte scan can stop there.
pub(super) fn start_anchored_stop_bytes(root: &Node, opts: &EmitContext) -> Vec<u8> {
    start_anchored_prefix_stop_bytes(root, opts, |_| false)
}

/// [`start_anchored_stop_bytes`] for the shortest leading part of `root`
/// whose children require `byte`.
///
/// That part matches first, so the byte it requires lies before the first
/// byte none of its units can match, even when a later unit can.
pub(super) fn start_anchored_required_byte_stops(
    root: &Node,
    opts: &EmitContext,
    byte: u8,
) -> Vec<u8> {
    start_anchored_prefix_stop_bytes(root, opts, |prefix| {
        prefix
            .last()
            .is_some_and(|child| required_ascii_bytes(child).contains(&byte))
    })
}

/// Up to two ASCII bytes that no unit of the shortest leading part of a
/// start-anchored `root` for which `complete` holds can match, or of the
/// whole root when no part does. `complete` sees each leading part in turn,
/// shortest first.
pub(super) fn start_anchored_prefix_stop_bytes(
    root: &Node,
    opts: &EmitContext,
    mut complete: impl FnMut(&[Node]) -> bool,
) -> Vec<u8> {
    fn sequence(node: &Node) -> &[Node] {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => sequence(child),
            Node::Concatenate(children) => children,
            _ => slice::from_ref(node),
        }
    }

    if opts.bytes || opts.right_to_left || !opts.heuristics || !anchored_to_start(root) {
        return Vec::new();
    }
    let children = sequence(root);
    let mut readable = 0u128;
    for (index, child) in children.iter().enumerate() {
        let Some(mask) = readable_ascii_mask(child) else {
            return Vec::new();
        };
        readable |= mask;
        if complete(&children[..=index]) {
            break;
        }
    }
    let mut stops = (0..128u8)
        .filter(|&byte| (readable >> byte) & 1 == 0)
        .collect::<Vec<_>>();
    stops.sort_unstable_by_key(|&byte| (byte != b'\n', Reverse(byte_rank(byte)), byte));
    stops.truncate(2);
    stops
}

/// Up to two ASCII bytes that no unit after the leading unbounded run of a
/// start-anchored `root` can match, and the ASCII mask of that run's unit.
///
/// A haystack whose first byte is ASCII and outside the mask leaves the run
/// empty, so a match and every byte it requires lie before the first stop.
pub(super) fn start_anchored_empty_run_stop_bytes(
    root: &Node,
    opts: &EmitContext,
) -> Option<(Vec<u8>, u128)> {
    fn split(node: &Node) -> Option<(&Node, &[Node])> {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => split(child),
            Node::Concatenate(children) => {
                let first = children.iter().position(|child| {
                    !matches!(child, Node::Empty | Node::Anchor(_) | Node::Boundary(_))
                })?;
                matches!(children[first], Node::SingleLoop { max: INFINITE, .. })
                    .then(|| (&children[first], &children[first + 1..]))
            }
            _ => None,
        }
    }

    if opts.bytes || opts.right_to_left || !opts.heuristics || !anchored_to_start(root) {
        return None;
    }
    let (leading, rest) = split(root)?;
    let unit = readable_ascii_mask(leading)?;
    let readable = rest
        .iter()
        .try_fold(0, |mask, child| Some(mask | readable_ascii_mask(child)?))?;
    let mut stops = (0..128u8)
        .filter(|&byte| (readable >> byte) & 1 == 0)
        .collect::<Vec<_>>();
    stops.sort_unstable_by_key(|&byte| (byte != b'\n', Reverse(byte_rank(byte)), byte));
    stops.truncate(2);
    (!stops.is_empty()).then_some((stops, unit))
}

/// Whether `byte` occurs at or after `start`, within the `stop_prefix` of
/// `stops` when there are any.
pub(super) fn required_byte_present(
    rt: &TokenStream,
    start: &TokenStream,
    byte: &Literal,
    stops: &[u8],
) -> TokenStream {
    if stops.is_empty() {
        return quote! { #rt::contains_byte(bytes, #start, #byte) };
    }
    let stops = stops.iter().map(|&stop| Literal::u8_suffixed(stop));
    quote! { #rt::contains_byte(#rt::stop_prefix(bytes, &[#(#stops),*]), #start, #byte) }
}

/// [`required_byte_present`] for `byte` directly followed by a member of
/// `successors`, or `None` when the pair test cannot reject more than the byte
/// test does.
pub(super) fn required_pair_present(
    rt: &TokenStream,
    start: &TokenStream,
    byte: u8,
    successors: &CharClass,
    stops: &[u8],
    retry_guard: &TokenStream,
) -> Option<TokenStream> {
    let (ranges, include_high) = class_run_ranges(successors)?;
    if ranges == [(0, 0x7F)] {
        return None;
    }
    let mask = ranges
        .iter()
        .flat_map(|&(low, high)| low..=high)
        .fold(0u128, |mask, byte| mask | 1 << byte);
    if include_high && mask.count_ones() > 72 {
        return None;
    }
    let find = required_pair_mask_find(rt, start, byte, mask, include_high, stops, retry_guard);
    Some(quote! { (#find).is_some() })
}

/// [`required_pair_present`] for successors given as the ASCII bytes of `mask`,
/// plus every byte from `0x80` when `high` is true.
pub(super) fn required_pair_mask_present(
    rt: &TokenStream,
    start: &TokenStream,
    byte: u8,
    mask: u128,
    high: bool,
    stops: &[u8],
) -> TokenStream {
    let find = required_pair_mask_find(rt, start, byte, mask, high, stops, &quote! { true });
    quote! { (#find).is_some() }
}

pub(super) fn required_pair_mask_find(
    rt: &TokenStream,
    start: &TokenStream,
    byte: u8,
    mask: u128,
    high: bool,
    stops: &[u8],
    retry_guard: &TokenStream,
) -> TokenStream {
    let ranges = ascii_member_ranges(|member| (mask >> member) & 1 != 0);
    let mask = Literal::u128_suffixed(mask);
    let successor = if high {
        quote! { (next >= 0x80 || (#mask >> next) & 1 != 0) }
    } else {
        quote! { (next < 0x80 && (#mask >> next) & 1 != 0) }
    };
    let ranges = ranges.iter().map(|&(low, high)| {
        let low = Literal::u8_suffixed(low);
        let high = Literal::u8_suffixed(high);
        quote! { (#low, #high) }
    });
    let haystack = if stops.is_empty() {
        quote! { bytes }
    } else {
        let stops = stops.iter().map(|&stop| Literal::u8_suffixed(stop));
        quote! { #rt::stop_prefix(bytes, &[#(#stops),*]) }
    };
    let byte = Literal::u8_suffixed(byte);
    // The scanners are built only once a candidate fails, so a haystack
    // without the byte, or with the pair at its first candidate, pays no setup.
    quote! {
        {
            let haystack = #haystack;
            let candidate = #rt::scan_to(haystack, #start, &[#byte]);
            if candidate == haystack.len() {
                ::core::option::Option::None
            } else if haystack
                    .get(candidate + 1)
                    .is_some_and(|&next| #successor)
            {
                ::core::option::Option::Some(candidate)
            } else if haystack.len() - candidate <= 256 {
                let mut at = candidate + 1;
                let mut found = ::core::option::Option::None;
                while at < haystack.len() {
                    let next = #rt::scan_to(haystack, at, &[#byte]);
                    if next == haystack.len() {
                        break;
                    }
                    if haystack
                        .get(next + 1)
                        .is_some_and(|&next| #successor)
                    {
                        found = ::core::option::Option::Some(next);
                        break;
                    }
                    at = next + 1;
                }
                found
            } else if !(#retry_guard) {
                ::core::option::Option::None
            } else {
                        static REQUIRED_PAIR_FIRST: #rt::OnceLock<#rt::RangeScanner> =
                            #rt::OnceLock::new();
                        static REQUIRED_PAIR_SECOND: #rt::OnceLock<#rt::RangeScanner> =
                            #rt::OnceLock::new();
                        let first = REQUIRED_PAIR_FIRST
                            .get_or_init(|| #rt::RangeScanner::new(&[(#byte, #byte)], false));
                        let second = REQUIRED_PAIR_SECOND
                            .get_or_init(|| #rt::RangeScanner::new(&[#(#ranges),*], #high));
                        first
                            .find_pair_sparse(second, haystack, candidate + 1, |bytes: &[u8], at: usize| {
                                let found = #rt::scan_to(bytes, at, &[#byte]);
                                (found < bytes.len()).then_some(found)
                            })
            }
        }
    }
}

pub(super) fn leading_repeated_ascii_whitespace(root: &Node) -> Option<u8> {
    match root {
        Node::Capture { child, .. } => leading_repeated_ascii_whitespace(child),
        Node::Concatenate(children) => children.first().and_then(leading_repeated_ascii_whitespace),
        Node::SingleLoop {
            unit: SingleUnit::One(character),
            min: 2..,
            ..
        } if character.is_ascii_whitespace() => Some(*character as u8),
        _ => None,
    }
}

pub(super) fn short_literal_pair_count_start(
    root: &Node,
    opts: &EmitContext,
) -> Option<TokenStream> {
    if !opts.heuristics
        || opts.bytes
        || opts.right_to_left
        || opts.forced_backend.is_some()
        || opts.forced_operation.is_some()
        || anchored_to_start(root)
        || crate::reduce::min_length(root) >= 64
    {
        return None;
    }
    let StartOpt::Literals {
        literals,
        ci: false,
    } = compute_start_opt(root, opts.bytes)
    else {
        return None;
    };
    if !(2..=4).contains(&literals.len()) {
        return None;
    }
    let mut left = 0u128;
    let mut right = 0u128;
    for literal in literals {
        let [first, second, ..] = literal.as_bytes() else {
            return None;
        };
        if !first.is_ascii() || !second.is_ascii() {
            return None;
        }
        left |= 1u128 << first;
        right |= 1u128 << second;
    }
    let rt = &opts.runtime_path;
    let left = Literal::u128_suffixed(left);
    let right = Literal::u128_suffixed(right);
    Some(quote! {
        {
            const SHORT_COUNT_PREFIX_LEFT: #rt::ByteClass = #rt::ByteClass::new(#left, 0);
            const SHORT_COUNT_PREFIX_RIGHT: #rt::ByteClass = #rt::ByteClass::new(#right, 0);
            SHORT_COUNT_PREFIX_LEFT.find_adjacent_where(
                &SHORT_COUNT_PREFIX_RIGHT, bytes, 0, |_| true,
            )
        }
    })
}

pub(super) fn prefer_literal_over_horizontal_space(root: &Node, opts: &EmitContext) -> bool {
    if !opts.heuristics
        || opts.bytes
        || opts.right_to_left
        || opts.forced_backend.is_some()
        || opts.forced_operation.is_some()
    {
        return false;
    }
    let Some((mask, bound)) = bounded_required_ascii_class(root) else {
        return false;
    };
    let horizontal_space = [b' ', b'\t', 0x0B, 0x0C, b'\r']
        .into_iter()
        .fold(0u128, |mask, byte| mask | (1u128 << byte));
    bound <= 4
        && mask.count_ones() >= 3
        && mask & !horizontal_space == 0
        && longest_mandatory_literal(root).is_some_and(|literal| {
            (2..=3).contains(&literal.len())
                && literal.bytes().all(|byte| byte.is_ascii_alphabetic())
        })
}

pub(super) fn bounded_required_class_count_start(
    root: &Node,
    opts: &EmitContext,
    required: Option<u8>,
) -> Option<TokenStream> {
    if !opts.heuristics || opts.bytes || opts.right_to_left || required.is_some() {
        return None;
    }
    let (mask, bound) = bounded_required_ascii_class(root)?;
    let rt = &opts.runtime_path;
    let mask = Literal::u128_suffixed(mask);
    let bound = Literal::usize_unsuffixed(bound);
    Some(quote! {
        const COUNT_REQUIRED_CLASS: #rt::ByteClass = #rt::ByteClass::new(#mask, 0);
        let ::core::option::Option::Some(required_class_at) =
            COUNT_REQUIRED_CLASS.find(bytes, 0)
        else {
            return 0;
        };
        let mut count_start = required_class_at.saturating_sub(#bound);
        while count_start > 0 && bytes[count_start] & 0xC0 == 0x80 {
            count_start -= 1;
        }
    })
}

pub(super) fn bounded_required_pair_count_start(
    root: &Node,
    opts: &EmitContext,
    required: Option<u8>,
) -> Option<TokenStream> {
    if !opts.heuristics
        || opts.bytes
        || opts.right_to_left
        || !super::dfa::position_independent(root, true)
    {
        return None;
    }
    let byte = required?;
    let (_, successors, Some(bound)) = required_byte_successor_bounds(root)
        .into_iter()
        .find(|(seen, _, _)| *seen == byte)?
    else {
        return None;
    };
    let (ranges, false) = class_run_ranges(&successors)? else {
        return None;
    };
    let mask = ranges
        .iter()
        .flat_map(|&(low, high)| low..=high)
        .fold(0u128, |mask, byte| mask | (1u128 << byte));
    let find = required_pair_mask_find(
        &opts.runtime_path,
        &quote!(0),
        byte,
        mask,
        false,
        &[],
        &quote! { true },
    );
    let bound = Literal::usize_unsuffixed(bound);
    let short_max = Literal::u64_unsuffixed(SHORT_BAND_MAX_LEN);
    Some(quote! {
        let mut count_start = 0usize;
        if bytes.len() > #short_max {
            let ::core::option::Option::Some(required_pair_at) = (#find) else {
                return 0;
            };
            count_start = required_pair_at.saturating_sub(#bound);
            while count_start > 0 && bytes[count_start] & 0xC0 == 0x80 {
                count_start -= 1;
            }
        }
    })
}

/// The absent-alternative guards, minus the tests for bytes in `present`,
/// which an earlier guard already proved occur in the haystack.
pub(super) fn nfa_absent_alternative_count_guard_after(
    root: &Node,
    opts: &EmitContext,
    present: &[u8],
) -> TokenStream {
    nfa_absent_alternative_count_guard_parts(root, opts, present, true)
}

pub(super) fn nfa_absent_alternative_count_guard_without_literals(
    root: &Node,
    opts: &EmitContext,
    present: &[u8],
) -> TokenStream {
    nfa_absent_alternative_count_guard_parts(root, opts, present, false)
}

fn nfa_absent_alternative_count_guard_parts(
    root: &Node,
    opts: &EmitContext,
    present: &[u8],
    include_literals: bool,
) -> TokenStream {
    fn preceding_byte(node: &Node, members: &[u8]) -> Option<u8> {
        let children = match node {
            Node::Capture { child, .. } | Node::Atomic(child) => {
                return preceding_byte(child, members);
            }
            Node::Concatenate(children) => children,
            _ => return None,
        };
        let mut preceding = BTreeSet::new();
        for child in children {
            if required_character_classes(child)
                .iter()
                .any(|class| first_set_bytes(slice::from_ref(class)).as_deref() == Some(members))
                && let Some(byte) = preceding
                    .iter()
                    .copied()
                    .min_by_key(|&byte| (byte_rank(byte), byte))
            {
                return Some(byte);
            }
            preceding.extend(required_ascii_bytes(child));
        }
        None
    }

    if !opts.heuristics
        || opts.bytes
        || opts.right_to_left
        || !root.memo_safe()
        || has_match_start_reset(root)
    {
        return TokenStream::new();
    }
    let rt = &opts.runtime_path;
    let required_byte = required_ascii_bytes(root)
        .into_iter()
        .min_by_key(|&byte| (byte_rank(byte), byte));
    // An end-anchored match of bounded width lies in the haystack's tail, and
    // so does every byte it requires.
    let required_start = end_anchored_max_match_bytes(root, opts.bytes).map_or_else(
        || quote! { 0 },
        |max| {
            let max = Literal::usize_unsuffixed(max);
            quote! { bytes.len().saturating_sub(#max) }
        },
    );
    let stops = required_byte.map_or_else(
        || start_anchored_stop_bytes(root, opts),
        |byte| start_anchored_required_byte_stops(root, opts, byte),
    );
    let empty_run_stops = stops
        .is_empty()
        .then(|| start_anchored_empty_run_stop_bytes(root, opts))
        .flatten();
    let successors = required_byte_successors(root);
    let required = required_byte
        .filter(|byte| !present.contains(byte))
        .map(|byte| {
            let present = |stops: &[u8]| {
                successors
                    .iter()
                    .find(|(seen, _)| *seen == byte)
                    .and_then(|(_, class)| {
                        required_pair_present(
                            rt,
                            &required_start,
                            byte,
                            class,
                            stops,
                            &quote! { true },
                        )
                    })
                    .unwrap_or_else(|| {
                        required_byte_present(
                            rt,
                            &required_start,
                            &Literal::u8_unsuffixed(byte),
                            stops,
                        )
                    })
            };
            let present = match &empty_run_stops {
                Some((run_stops, unit)) => {
                    let bounded = present(run_stops);
                    let unbounded = present(&[]);
                    let unit = Literal::u128_suffixed(*unit);
                    quote! {
                        (if bytes
                            .first()
                            .is_some_and(|&first| first < 0x80 && (#unit >> first) & 1 == 0)
                        {
                            #bounded
                        } else {
                            #unbounded
                        })
                    }
                }
                None => present(&stops),
            };
            quote! {
                if !#present {
                    return 0;
                }
            }
        });
    let mut known = present.to_vec();
    known.extend(required_byte);
    let narrow_class = best_mandatory_literal_alternation(root, false).and_then(|literals| {
        required_character_classes(root)
            .iter()
            .filter_map(|class| first_set_bytes(slice::from_ref(class)))
            .filter(|members| {
                (2..=3).contains(&members.len())
                    && !members.iter().any(|byte| known.contains(byte))
                    && !literals
                        .iter()
                        .all(|literal| literal.as_bytes().iter().any(|byte| members.contains(byte)))
            })
            .min_by_key(|members| {
                members
                    .iter()
                    .map(|&byte| u32::from(byte_rank(byte)))
                    .sum::<u32>()
            })
    });
    let narrow_class_guard = narrow_class.map(|members| {
        let short_max = Literal::u64_unsuffixed(SHORT_BAND_MAX_LEN);
        let start = preceding_byte(root, &members).map_or_else(
            || required_start.clone(),
            |byte| {
                let byte = Literal::u8_unsuffixed(byte);
                quote! { #rt::scan_to(bytes, #required_start, &[#byte]) }
            },
        );
        let members = members.into_iter().map(Literal::u8_unsuffixed);
        quote! {
            if bytes.len() > #short_max
                && #rt::scan_to(bytes, #start, &[#(#members),*]) == bytes.len()
            {
                return 0;
            }
        }
    });
    let literals = if include_literals {
        absent_alternative_literal_count_guard(root, opts, &known)
    } else {
        TokenStream::new()
    };
    let empty = absent_alternative_empty_count_guard(root, opts);
    let runs = absent_alternative_class_run_count_guard(root, opts);
    let anchored = absent_literal_alternative_anchored_count_guard(root, opts);
    let unanchored = absent_unanchored_alternative_count_guard(root, opts, &known);
    quote! {
        #anchored
        #unanchored
        #narrow_class_guard
        #required
        #literals
        #empty
        #runs
    }
}

/// For top-level `^A | B` alternations mixing start-anchored and unanchored
/// branches, when `bytes` cannot satisfy the anchored branches' leading prefix
/// or start byte, any match must come from an unanchored branch; reject early
/// if a mandatory literal or byte of the unanchored branches is absent.
fn absent_unanchored_alternative_count_guard(
    root: &Node,
    opts: &EmitContext,
    known: &[u8],
) -> TokenStream {
    fn collect_concat_literals(node: &Node, out: &mut Vec<String>) {
        match node {
            Node::Multi(s) if s.is_ascii() && s.len() >= 2 => out.push(s.clone()),
            Node::Concatenate(parts) => {
                let mut run = String::new();
                for part in parts {
                    match part {
                        Node::One(c) if c.is_ascii() => run.push(*c),
                        Node::Multi(s) if s.is_ascii() => run.push_str(s),
                        _ => {
                            if run.len() >= 2 {
                                out.push(core::mem::take(&mut run));
                            } else {
                                run.clear();
                            }
                            if let Node::Capture { child, .. } | Node::Atomic(child) = part {
                                collect_concat_literals(child, out);
                            }
                        }
                    }
                }
                if run.len() >= 2 {
                    out.push(run);
                }
            }
            Node::Capture { child, .. } | Node::Atomic(child) => {
                collect_concat_literals(child, out);
            }
            _ => {}
        }
    }

    if !opts.specialized_count || opts.forced_backend.is_some() || opts.forced_operation.is_some() {
        return TokenStream::new();
    }
    let erased = erase_captures(root);
    let Node::Alternate(branches) = &erased else {
        return TokenStream::new();
    };
    if branches.len() < 2 {
        return TokenStream::new();
    }
    let mut anchored = Vec::new();
    let mut unanchored = Vec::new();
    for branch in branches {
        if anchored_to_start(branch) {
            anchored.push(branch.clone());
        } else {
            unanchored.push(branch.clone());
        }
    }
    if anchored.is_empty() || unanchored.is_empty() {
        return TokenStream::new();
    }
    let anchored_node = if anchored.len() == 1 {
        anchored.pop().expect("single anchored branch")
    } else {
        Node::Alternate(anchored)
    };
    if node_nullable(&anchored_node) {
        return TokenStream::new();
    }
    let anchored_miss = if let Some((prefix, false)) = extract_lit(&anchored_node)
        && !prefix.is_empty()
        && prefix.iter().all(char::is_ascii)
    {
        let bytes: Vec<u8> = prefix.into_iter().map(|c| c as u8).collect();
        let lit = Literal::byte_string(&bytes);
        quote! { !bytes.starts_with(#lit) }
    } else if let Some(firsts) =
        first_chars(&anchored_node).and_then(|classes| first_set_bytes(&classes))
        && !firsts.is_empty()
    {
        let firsts = firsts.into_iter().map(Literal::u8_suffixed);
        quote! { !bytes.first().is_some_and(|b| matches!(b, #(#firsts)|*)) }
    } else {
        return TokenStream::new();
    };

    let rt = &opts.runtime_path;
    let unanchored_node = if unanchored.len() == 1 {
        unanchored.pop().expect("single unanchored branch")
    } else {
        Node::Alternate(unanchored)
    };
    // Prefer a mandatory literal of the unanchored branch containing a byte not
    // already proven present by `known` (so e.g. `-pod` or `.slice` is picked
    // over a literal already shared with the anchored branch).
    let mut candidate_lits = Vec::new();
    if !matches!(unanchored_node, Node::Alternate(_)) {
        collect_concat_literals(&unanchored_node, &mut candidate_lits);
    }
    if let Some(best_lit) = candidate_lits
        .into_iter()
        .filter(|lit| lit.bytes().any(|b| !known.contains(&b)))
        .min_by_key(|lit| {
            let rarest_new = lit
                .bytes()
                .filter(|b| !known.contains(b))
                .map(byte_rank)
                .min()
                .unwrap_or(u16::MAX);
            (rarest_new, core::cmp::Reverse(lit.len()))
        })
    {
        let lit = Literal::byte_string(best_lit.as_bytes());
        return quote! {
            if #anchored_miss {
                static UNANCHORED_REQUIRED: #rt::OnceLock<#rt::Substring> =
                    #rt::OnceLock::new();
                if !UNANCHORED_REQUIRED
                    .get_or_init(|| #rt::Substring::new(#lit))
                    .contains(bytes, 0)
                {
                    return 0;
                }
            }
        };
    }
    if let Some(lits) = best_mandatory_literal_alternation(&unanchored_node, false)
        && (1..=8).contains(&lits.len())
        && lits
            .iter()
            .all(|l| l.is_ascii() && (2..=128).contains(&l.len()))
        && lits.iter().any(|l| l.bytes().any(|b| !known.contains(&b)))
    {
        let lits = lits.iter().map(|l| Literal::byte_string(l.as_bytes()));
        return quote! {
            if #anchored_miss {
                static UNANCHORED_REQUIRED: #rt::OnceLock<#rt::RequiredLiterals> =
                    #rt::OnceLock::new();
                if !UNANCHORED_REQUIRED
                    .get_or_init(|| #rt::RequiredLiterals::new(&[#(#lits),*]))
                    .contains(bytes, 0)
                {
                    return 0;
                }
            }
        };
    }
    if let Some(byte) = required_ascii_bytes(&unanchored_node)
        .into_iter()
        .filter(|b| !known.contains(b))
        .min_by_key(|&b| (byte_rank(b), b))
    {
        let byte = Literal::u8_suffixed(byte);
        return quote! {
            if #anchored_miss && !#rt::contains_byte(bytes, 0, #byte) {
                return 0;
            }
        };
    }
    TokenStream::new()
}

pub(super) fn absent_literal_alternative_anchored_count_guard(
    root: &Node,
    opts: &EmitContext,
) -> TokenStream {
    fn anchored_run(branch: &Node) -> Option<(u8, u8)> {
        let Node::Concatenate(parts) = branch else {
            return None;
        };
        let [
            Node::Anchor(AnchorKind::Beginning),
            Node::SingleLoop {
                unit: SingleUnit::Notone(stop),
                min: 1,
                max: INFINITE,
                kind: LoopKind::Greedy | LoopKind::Lazy,
            },
            Node::Alternate(ends),
        ] = parts.as_slice()
        else {
            return None;
        };
        let suffix = match ends.as_slice() {
            [Node::One(suffix), Node::Anchor(AnchorKind::End)]
            | [Node::Anchor(AnchorKind::End), Node::One(suffix)] => suffix,
            _ => return None,
        };
        (stop.is_ascii() && suffix.is_ascii() && stop != suffix)
            .then_some((*stop as u8, *suffix as u8))
    }

    if !opts.specialized_count || opts.forced_backend.is_some() || opts.forced_operation.is_some() {
        return TokenStream::new();
    }
    let erased = erase_captures(root);
    let Node::Alternate(branches) = &erased else {
        return TokenStream::new();
    };
    if !(2..=8).contains(&branches.len()) {
        return TokenStream::new();
    }
    let mut run = None;
    let mut literals = Vec::new();
    for branch in branches {
        if let Some(candidate) = anchored_run(branch) {
            if run.replace(candidate).is_some() {
                return TokenStream::new();
            }
        } else {
            let Some(set) = as_pure_literal_set(branch) else {
                return TokenStream::new();
            };
            if set.case_insensitive
                || set
                    .sequence
                    .original
                    .iter()
                    .any(|literal| !(2..=128).contains(&literal.len()) || !literal.is_ascii())
            {
                return TokenStream::new();
            }
            literals.extend(set.sequence.original);
            if literals.len() > 16 {
                return TokenStream::new();
            }
        }
    }
    let Some((stop, suffix)) = run.filter(|_| !literals.is_empty()) else {
        return TokenStream::new();
    };
    let rt = &opts.runtime_path;
    let stop = Literal::u8_unsuffixed(stop);
    let suffix = Literal::u8_unsuffixed(suffix);
    let literals = literals
        .iter()
        .map(|literal| Literal::byte_string(literal.as_bytes()));
    quote! {
        if bytes.len() < 64 {
            if bytes.is_empty() {
                return 0;
            }
            static UNANCHORED_ALTERNATIVE_LITERALS: #rt::OnceLock<#rt::RequiredLiterals> =
                #rt::OnceLock::new();
            if !UNANCHORED_ALTERNATIVE_LITERALS
                .get_or_init(|| #rt::RequiredLiterals::new(&[#(#literals),*]))
                .contains(bytes, 0)
            {
                let prefix = &bytes[..#rt::scan_to(bytes, 0, &[#stop])];
                return usize::from(!prefix.is_empty()
                    && (prefix.len() == bytes.len()
                        || #rt::contains_byte(prefix, 1, #suffix)));
            }
        }
    }
}

pub(super) fn absent_alternative_empty_count_guard(root: &Node, opts: &EmitContext) -> TokenStream {
    let erased = erase_captures(root);
    let Node::Alternate(branches) = &erased else {
        return TokenStream::new();
    };
    let mut has_empty = false;
    let mut common: Option<BTreeSet<u8>> = None;
    let mut witnesses = Vec::new();
    for branch in branches {
        if matches!(branch, Node::Empty) {
            has_empty = true;
            continue;
        }
        let required = required_ascii_bytes(branch);
        let Some(witness) = required
            .iter()
            .copied()
            .min_by_key(|&byte| (byte_rank(byte), byte))
        else {
            return TokenStream::new();
        };
        witnesses.push(witness);
        if let Some(common) = &mut common {
            common.retain(|byte| required.contains(byte));
        } else {
            common = Some(required);
        }
    }
    if !has_empty {
        return TokenStream::new();
    }
    if let Some(required) = common.and_then(|bytes| {
        bytes
            .into_iter()
            .min_by_key(|&byte| (byte_rank(byte), byte))
    }) {
        witnesses.clear();
        witnesses.push(required);
    }
    witnesses.sort_unstable();
    witnesses.dedup();
    let rt = &opts.runtime_path;
    let witnesses = witnesses.into_iter().map(Literal::u8_unsuffixed);
    // Each nonempty branch needs its own absent witness; the witnesses need
    // not coincide across alternatives.
    quote! {
        if true #(&& !#rt::contains_byte(bytes, 0, #witnesses))* {
            return bytes.iter().filter(|&&byte| byte & 0xc0 != 0x80).count() + 1;
        }
    }
}

/// `known` holds bytes already proved present, whose absence needs no branch.
pub(super) fn absent_alternative_literal_count_guard(
    root: &Node,
    opts: &EmitContext,
    known: &[u8],
) -> TokenStream {
    fn exact_end_literals(branch: &Node) -> Option<Vec<IndependentEndLiteralBranch>> {
        let Node::Concatenate(parts) = branch else {
            return None;
        };
        let (Node::Anchor(AnchorKind::End), mut body) = parts.split_last()? else {
            return None;
        };
        let start_anchored = matches!(body.first(), Some(Node::Anchor(AnchorKind::Beginning)));
        if start_anchored {
            body = &body[1..];
        }
        let (literals, case_insensitive) =
            as_pure_literal_set(&Node::Concatenate(body.to_vec()))?.into_parts();
        if case_insensitive || literals.iter().any(String::is_empty) {
            return None;
        }
        Some(
            literals
                .into_iter()
                .map(|literal| IndependentEndLiteralBranch {
                    literal,
                    start_anchored,
                    end_anchor: AnchorKind::End,
                })
                .collect(),
        )
    }

    let erased = erase_captures(root);
    let Node::Alternate(branches) = &erased else {
        return TokenStream::new();
    };
    let mut literals = Vec::new();
    let mut nonliterals = Vec::new();
    let mut common: Option<BTreeSet<u8>> = None;
    for branch in branches {
        if let Some(set) = as_pure_literal_set(branch) {
            let (branch_literals, case_insensitive) = set.into_parts();
            if case_insensitive || branch_literals.iter().any(String::is_empty) {
                return TokenStream::new();
            }
            literals.extend(branch_literals);
        } else {
            nonliterals.push(branch);
            let required = required_ascii_bytes(branch);
            if let Some(common) = &mut common {
                common.retain(|byte| required.contains(byte));
            } else {
                common = Some(required);
            }
        }
    }
    if literals.is_empty() || nonliterals.is_empty() {
        return TokenStream::new();
    }
    let rt = &opts.runtime_path;
    let single_nonliteral_mandatory = (nonliterals.len() == 1)
        .then(|| longest_mandatory_literal(nonliterals[0]))
        .flatten()
        .filter(|literal| literal.len() >= 2 && literal.is_ascii());
    let suffixes = (opts.heuristics
        && opts.specialized_count
        && !opts.bytes
        && !opts.right_to_left
        && opts.forced_backend.is_none()
        && opts.forced_operation.is_none())
    .then(|| {
        nonliterals
            .into_iter()
            .map(exact_end_literals)
            .collect::<Option<Vec<_>>>()
    })
    .flatten();
    let independent_suffixes = suffixes.as_ref().is_some_and(|branches| {
        branches.iter().flatten().all(|branch| {
            literals.iter().all(|literal| {
                !branch.literal.contains(literal.as_str())
                    && !(1..=literal.len().min(branch.literal.len())).any(|overlap| {
                        literal.as_bytes()[literal.len() - overlap..]
                            == branch.literal.as_bytes()[..overlap]
                    })
            })
        })
    });
    let absent = if let Some(suffixes) = suffixes {
        let matches = suffixes.iter().flatten().map(|branch| {
            let literal = Literal::byte_string(branch.literal.as_bytes());
            if branch.start_anchored {
                quote! { bytes == #literal }
            } else {
                quote! { bytes.ends_with(#literal) }
            }
        });
        quote! { true #(&& !(#matches))* }
    } else if let Some(mandatory) = single_nonliteral_mandatory {
        let raw = mandatory.as_bytes();
        let (anchor_offset, &anchor_byte) = raw
            .iter()
            .enumerate()
            .min_by_key(|&(i, &b)| (byte_rank(b), i))
            .expect("mandatory literal is non-empty");
        let lit_bytes = Literal::byte_string(raw);
        let lit_len = Literal::usize_unsuffixed(raw.len());
        let anchor_offset = Literal::usize_unsuffixed(anchor_offset);
        let anchor_byte = Literal::u8_suffixed(anchor_byte);
        quote! {{
            let mut found = false;
            if bytes.len() >= #lit_len {
                let mut at = #anchor_offset;
                let end = bytes.len() - #lit_len + #anchor_offset + 1;
                while let ::core::option::Option::Some(pos) =
                    #rt::find_byte_set(&bytes[..end], at, &[#anchor_byte])
                {
                    if bytes[pos - #anchor_offset..].starts_with(#lit_bytes) {
                        found = true;
                        break;
                    }
                    at = pos + 1;
                }
            }
            !found
        }}
    } else {
        let Some(required) = common.and_then(|bytes| {
            bytes
                .into_iter()
                .min_by_key(|&byte| (byte_rank(byte), byte))
        }) else {
            return TokenStream::new();
        };
        if known.contains(&required) {
            return TokenStream::new();
        }
        let required = Literal::u8_unsuffixed(required);
        quote! { !#rt::contains_byte(bytes, 0, #required) }
    };
    // One-character literals are disjoint, so their count is a class count.
    let scalar_count = (!opts.bytes
        && opts.specialized_count
        && opts.forced_backend.is_none()
        && opts.forced_operation.is_none())
    .then(|| {
        let members = literals
            .iter()
            .map(|literal| {
                let mut characters = literal.chars();
                let character = characters.next()?;
                characters.next().is_none().then_some(character)
            })
            .collect::<Option<BTreeSet<_>>>()?;
        let class = CharClass {
            negated: false,
            items: members
                .into_iter()
                .map(|character| ClassItem::Range(character, character))
                .collect(),
            ops: Vec::new(),
        };
        let emitter = Emitter::new(rt.clone(), Dir::Forward, 1);
        counted_class_parts(&class, &emitter, rt)
    })
    .flatten();
    let count = scalar_count.map_or_else(
        || {
            if let [single] = literals.as_slice()
                && single.len() >= 2
                && single.is_ascii()
            {
                let raw = single.as_bytes();
                let (anchor_offset, &anchor_byte) = raw
                    .iter()
                    .enumerate()
                    .min_by_key(|&(i, &b)| (byte_rank(b), i))
                    .expect("single literal is non-empty");
                let lit_bytes = Literal::byte_string(raw);
                let lit_len = Literal::usize_unsuffixed(raw.len());
                let anchor_offset = Literal::usize_unsuffixed(anchor_offset);
                let anchor_byte = Literal::u8_suffixed(anchor_byte);
                let lit_str = Literal::string(single);
                quote! {{
                    if bytes.len() < 128 {
                        let mut count = 0usize;
                        if bytes.len() >= #lit_len {
                            let mut at = #anchor_offset;
                            let end = bytes.len() - #lit_len + #anchor_offset + 1;
                            while let ::core::option::Option::Some(pos) =
                                #rt::find_byte_set(&bytes[..end], at, &[#anchor_byte])
                            {
                                let start = pos - #anchor_offset;
                                if bytes[start..].starts_with(#lit_bytes) {
                                    count += 1;
                                    at = start + #lit_len + #anchor_offset;
                                } else {
                                    at = pos + 1;
                                }
                            }
                        }
                        count
                    } else {
                        static SURVIVING_LITERALS: #rt::OnceLock<#rt::LiteralSet> =
                            #rt::OnceLock::new();
                        SURVIVING_LITERALS
                            .get_or_init(|| #rt::LiteralSet::new(&[#lit_str], false))
                            .count(bytes)
                    }
                }}
            } else {
                let literals = literals.iter().map(|literal| Literal::string(literal));
                quote! {{
                    static SURVIVING_LITERALS: #rt::OnceLock<#rt::LiteralSet> =
                        #rt::OnceLock::new();
                    SURVIVING_LITERALS
                        .get_or_init(|| #rt::LiteralSet::new(&[#(#literals),*], false))
                        .count(bytes)
                }}
            }
        },
        |(definitions, count)| quote! {{ #definitions #count }},
    );
    if independent_suffixes {
        // Every end-anchored match ends together, and no surviving match overlaps it.
        return quote! {
            return #count + usize::from(!(#absent));
        };
    }
    // The rejection eliminates every nonliteral branch for the entire iterator.
    quote! {
        if #absent {
            return #count;
        }
    }
}

pub(super) fn absent_alternative_neutral_literal_count_guard(
    root: &Node,
    opts: &EmitContext,
) -> Option<TokenStream> {
    let erased = erase_captures(root);
    let Node::Alternate(branches) = &erased else {
        return None;
    };
    let mut surviving = Vec::new();
    let mut omitted = Vec::new();
    for branch in branches {
        if as_pure_literal_set(branch)
            .or_else(|| count_neutral_literal_set(branch, opts.bytes))
            .is_some_and(|set| {
                !set.case_insensitive
                    && set
                        .sequence
                        .original
                        .iter()
                        .all(|literal| literal.len() == 1 && literal.is_ascii())
            })
        {
            surviving.push(branch.clone());
        } else {
            omitted.push((branch, best_mandatory_literal_alternation(branch, true)?));
        }
    }
    if surviving.is_empty() || omitted.is_empty() {
        return None;
    }
    let surviving = Node::alternate(surviving);
    let literals = as_pure_literal_set(&surviving)
        .or_else(|| count_neutral_literal_set(&surviving, opts.bytes))?;
    let [literal] = literals.sequence.original.as_slice() else {
        return None;
    };
    let byte = Literal::u8_suffixed(literal.as_bytes()[0]);
    let requirements = omitted.iter().map(|(branch, literals)| {
        let guard = emit_contextual_required_literal_guard(
            branch,
            opts,
            literals,
            &quote! { 0 },
            &quote! { break 'required_alternative false; },
            false,
        );
        quote! {
            'required_alternative: {
                #guard
                true
            }
        }
    });
    let rt = &opts.runtime_path;
    Some(quote! {
        if !(#(#requirements)||*) {
            return #rt::count_byte(bytes, #byte);
        }
    })
}

pub(super) fn absent_alternative_class_run_count_guard(
    root: &Node,
    opts: &EmitContext,
) -> TokenStream {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } => peel(child),
            _ => node,
        }
    }

    let recognize = || {
        if !opts.heuristics || opts.bytes || opts.right_to_left {
            return None;
        }
        let Node::Loop {
            child,
            min: 1,
            max: INFINITE,
            kind: LoopKind::Greedy,
        } = peel(root)
        else {
            return None;
        };
        let Node::Alternate(branches) = peel(child) else {
            return None;
        };
        let class = branches.iter().find_map(|branch| match peel(branch) {
            Node::Set(class) if !class.has_ops() => Some(class),
            _ => None,
        })?;
        let mut common = u128::MAX;
        let mut guarded = false;
        for branch in branches {
            if matches!(peel(branch), Node::Set(other) if other == class) {
                continue;
            }
            let literal = longest_mandatory_literal(branch)?;
            if !literal.is_ascii() || literal.is_empty() {
                return None;
            }
            let mask = literal
                .bytes()
                .fold(0u128, |mask, byte| mask | (1u128 << byte));
            common &= mask;
            guarded = true;
        }
        let byte = guarded
            .then(|| {
                (0u8..=127)
                    .filter(|&byte| common & (1u128 << byte) != 0)
                    .min_by_key(|&byte| byte_rank(byte))
            })
            .flatten()?;
        Some((class, byte))
    };
    let Some((class, required)) = recognize() else {
        return TokenStream::new();
    };
    let rt = &opts.runtime_path;
    let emitter = Emitter::new(rt.clone(), Dir::Forward, 1);
    let runs = class_runs_call(class, class, &emitter, rt, opts.bytes);
    let required = Literal::u8_unsuffixed(required);
    quote! {
        if bytes.len() < MIN_LEN {
            return 0;
        }
        if !#rt::contains_byte(bytes, 0, #required) {
            return #runs;
        }
    }
}

pub(super) fn class_run_suffix_count(root: &Node) -> Option<ClassRunSuffixCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    let (root, grouped) = match peel(root) {
        Node::Loop {
            child,
            min: 1,
            max: INFINITE,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        } => (peel(child), true),
        root => (root, false),
    };
    let Node::Concatenate(children) = root else {
        return None;
    };
    let [run, suffix] = children.as_slice() else {
        return None;
    };
    let Node::SingleLoop {
        unit,
        min,
        max: INFINITE,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = peel(run)
    else {
        return None;
    };
    let suffixes = match peel(suffix) {
        Node::One(character) if character.is_ascii() => vec![character.to_string()],
        Node::Multi(literal) if literal.is_ascii() => vec![literal.clone()],
        Node::Set(class) if class_matches_no_non_ascii(class) => {
            let bytes: Vec<u8> = (0u8..=127)
                .filter(|&byte| class.contains(char::from(byte)))
                .collect();
            if bytes.len() > 8 {
                return None;
            }
            bytes
                .into_iter()
                .map(|byte| char::from(byte).to_string())
                .collect()
        }
        _ => return None,
    };
    let class = crate::reduce::unit_to_class(unit);
    let (_, include_high) = class_run_ranges(&class)?;
    if *min == 0
        || include_high
        || suffixes.is_empty()
        || suffixes.iter().any(|suffix| {
            suffix
                .as_bytes()
                .first()
                .is_none_or(|&byte| class.contains(char::from(byte)))
        })
    {
        return None;
    }
    Some(ClassRunSuffixCount {
        class,
        min: *min,
        suffixes,
        grouped,
    })
}

pub(super) fn paired_class_count(root: &Node) -> Option<(CharClass, [u8; 2])> {
    let Node::Alternate(alternatives) = peel_capture(root) else {
        return None;
    };
    let [pair, class] = alternatives.as_slice() else {
        return None;
    };
    let (pair, false) = pure_literal(peel_capture(pair))? else {
        return None;
    };
    let pair: [u8; 2] = pair.as_bytes().try_into().ok()?;
    if !pair.is_ascii() || pair[0] == pair[1] {
        return None;
    }
    let Node::Set(class) = peel_capture(class) else {
        return None;
    };
    pair.iter()
        .all(|&byte| class.contains(char::from(byte)))
        .then(|| (class.clone(), pair))
}

pub(super) fn paired_class_literals(literals: &[String]) -> Option<(CharClass, [u8; 2])> {
    let (pair, singletons) = literals.split_first()?;
    let pair: [u8; 2] = pair.as_bytes().try_into().ok()?;
    if !pair.is_ascii() || pair[0] == pair[1] {
        return None;
    }
    let mut class = CharClass::empty();
    for singleton in singletons {
        let mut characters = singleton.chars();
        let character = characters.next()?;
        if characters.next().is_some() {
            return None;
        }
        class.push_char(character);
    }
    pair.iter()
        .all(|&byte| class.contains(char::from(byte)))
        .then_some((class, pair))
}

pub(super) fn disjoint_class_literals(root: &Node) -> Option<(CharClass, Vec<String>)> {
    let Node::Alternate(alternatives) = peel_capture(root) else {
        return None;
    };
    if !(2..=5).contains(&alternatives.len()) {
        return None;
    }
    let mut class = None;
    let mut literals = Vec::new();
    for alternative in alternatives {
        match peel_capture(alternative) {
            Node::One(character) if character.is_ascii() => {
                if class.is_some() {
                    return None;
                }
                class = Some(crate::reduce::unit_to_class(&SingleUnit::One(*character)));
            }
            Node::Set(members) => {
                if class.is_some() {
                    return None;
                }
                let (_, include_high) = class_run_ranges(members)?;
                if include_high {
                    return None;
                }
                class = Some(members.clone());
            }
            node => {
                let (literal, false) = pure_literal(node)? else {
                    return None;
                };
                if !literal.is_ascii() || !(2..=32).contains(&literal.len()) {
                    return None;
                }
                literals.push(literal);
            }
        }
    }
    disjoint_class_literal_parts(class?, literals, false)
}

pub(super) fn disjoint_class_literal_set(
    literals: &[String],
    allow_shared_prefix: bool,
) -> Option<(CharClass, Vec<String>)> {
    if !(2..=8).contains(&literals.len()) {
        return None;
    }
    let mut class = CharClass::empty();
    let mut longer = Vec::new();
    for literal in literals {
        if literal.len() == 1 && literal.is_ascii() {
            class.push_char(char::from(literal.as_bytes()[0]));
        } else {
            longer.push(literal.clone());
        }
    }
    if class.items.is_empty() {
        return None;
    }
    disjoint_class_literal_parts(class, longer, allow_shared_prefix)
}

pub(super) fn disjoint_class_literal_parts(
    class: CharClass,
    literals: Vec<String>,
    allow_shared_prefix: bool,
) -> Option<(CharClass, Vec<String>)> {
    let (_, include_high) = class_run_ranges(&class)?;
    if include_high
        || !(1..=4).contains(&literals.len())
        || literals
            .iter()
            .any(|literal| !literal.is_ascii() || !(2..=32).contains(&literal.len()))
        || literals
            .iter()
            .any(|literal| literal.bytes().any(|byte| class.contains(char::from(byte))))
        || literals.iter().enumerate().any(|(index, literal)| {
            literals[index + 1..]
                .iter()
                .any(|other| literal_pair_can_overlap(literal.as_bytes(), other.as_bytes()))
        })
    {
        return None;
    }
    if !allow_shared_prefix && disjoint_class_literal_prefers_grouped(&class, &literals) {
        return None;
    }
    Some((class, literals))
}

pub(super) fn disjoint_class_literal_prefers_grouped(
    class: &CharClass,
    literals: &[String],
) -> bool {
    disjoint_class_literal_starts(class, literals).len() <= 3
        && literals.iter().enumerate().any(|(index, literal)| {
            literals[..index]
                .iter()
                .any(|other| other.as_bytes()[0] == literal.as_bytes()[0])
        })
}

pub(super) fn disjoint_class_literal_starts(class: &CharClass, literals: &[String]) -> Vec<u8> {
    (0u8..128)
        .filter(|&byte| {
            class.contains(char::from(byte))
                || literals
                    .iter()
                    .any(|literal| literal.as_bytes().first() == Some(&byte))
        })
        .collect()
}

pub(super) fn disjoint_fixed_class_runs(root: &Node) -> Option<Vec<(CharClass, u32)>> {
    let Node::Alternate(alternatives) = peel_capture(root) else {
        return None;
    };
    if !(2..=8).contains(&alternatives.len()) {
        return None;
    }
    let mut runs = Vec::with_capacity(alternatives.len());
    let mut occupied = 0u128;
    for alternative in alternatives {
        let (class, width) = match peel_capture(alternative) {
            Node::One(character) => (
                crate::reduce::unit_to_class(&SingleUnit::One(*character)),
                1,
            ),
            Node::Set(class) => (class.clone(), 1),
            Node::Multi(literal) => {
                let mut characters = literal.chars();
                let character = characters.next()?;
                if !character.is_ascii() || characters.any(|next| next != character) {
                    return None;
                }
                (
                    crate::reduce::unit_to_class(&SingleUnit::One(character)),
                    u32::try_from(literal.len()).ok()?,
                )
            }
            _ => fixed_class_run_count(alternative)?,
        };
        let (_, include_high) = class_run_ranges(&class)?;
        if include_high {
            return None;
        }
        let mask = (0u8..=127).fold(0u128, |mask, byte| {
            mask | (u128::from(class.contains(byte as char)) << byte)
        });
        if mask == 0 || occupied & mask != 0 {
            return None;
        }
        occupied |= mask;
        runs.push((class, width));
    }
    Some(runs)
}

pub(super) fn fixed_class_run_count(root: &Node) -> Option<(CharClass, u32)> {
    match root {
        Node::Capture { child, .. } | Node::Atomic(child) => fixed_class_run_count(child),
        Node::SingleLoop { unit, min, max, .. } if *min > 0 && min == max && *max != INFINITE => {
            let class = crate::reduce::unit_to_class(unit);
            let (_, include_high) = class_run_ranges(&class)?;
            (!include_high).then_some((class, *min))
        }
        _ => None,
    }
}

pub(super) fn maximal_class_run_count(root: &Node) -> Option<MaximalClassRunCount> {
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

    // Disjoint padding cannot consume or split a later core run.
    fn padded_run(node: &Node) -> Option<(CharClass, u32)> {
        match peel(node) {
            Node::SingleLoop {
                unit,
                min,
                max: INFINITE,
                kind: LoopKind::Greedy | LoopKind::Atomic,
            } if *min > 0 => {
                let class = crate::reduce::unit_to_class(unit);
                let (_, high) = class_run_ranges(&class)?;
                (!high).then_some((class, *min))
            }
            Node::Concatenate(children) => {
                let core = children.iter().position(|child| !node_nullable(child))?;
                let (class, min) = padded_run(&children[core])?;
                for (index, child) in children.iter().enumerate() {
                    if index == core || matches!(peel(child), Node::Empty) {
                        continue;
                    }
                    let Node::SingleLoop { unit, min: 0, .. } = peel(child) else {
                        return None;
                    };
                    let padding = crate::reduce::unit_to_class(unit);
                    if !class_ascii_membership_exact(&padding)
                        || (0..128u8).any(|byte| {
                            class.contains(char::from(byte)) && padding.contains(char::from(byte))
                        })
                    {
                        return None;
                    }
                }
                Some((class, min))
            }
            Node::Alternate(branches) => {
                let (first, rest) = branches.split_first()?;
                let (class, mut min) = padded_run(first)?;
                for branch in rest {
                    let (other, other_min) = padded_run(branch)?;
                    if class != other {
                        return None;
                    }
                    min = min.min(other_min);
                }
                Some((class, min))
            }
            _ => None,
        }
    }

    fn edge(alternatives: &Node, beginning: bool) -> Option<(AnchorKind, SingleUnit)> {
        let Node::Alternate(branches) = peel(alternatives) else {
            return None;
        };
        let anchor = branches.iter().find_map(|branch| match peel(branch) {
            Node::Anchor(found)
                if (beginning && matches!(found, AnchorKind::Beginning))
                    || (!beginning
                        && matches!(
                            found,
                            AnchorKind::End | AnchorKind::EndZ | AnchorKind::EndZAny(_)
                        )) =>
            {
                Some(*found)
            }
            _ => None,
        })?;
        Some((anchor, branches.iter().find_map(unit)?))
    }

    if let Node::SingleLoop {
        unit,
        min,
        max: INFINITE,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = peel(root)
        && *min >= 1
    {
        return Some(MaximalClassRunCount::Pure {
            class: crate::reduce::unit_to_class(unit),
            min: *min,
        });
    }

    if let Some((class, min)) = padded_run(root) {
        return Some(MaximalClassRunCount::Pure { class, min });
    }

    if let Node::Alternate(branches) = peel(root)
        && branches.len() >= 2
        && let Node::SingleLoop {
            unit,
            min,
            max: INFINITE,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        } = peel(&branches[0])
        && *min >= 2
    {
        let sep_bytes = match unit {
            SingleUnit::Notone(ch) if ch.is_ascii() => Some(vec![*ch as u8]),
            SingleUnit::Set(class) if class.negated && !class.has_ops() => {
                let mut bytes = Vec::new();
                let mut ok = true;
                for item in &class.items {
                    if let crate::char_class::ClassItem::Range(lo, hi) = *item
                        && lo.is_ascii()
                        && hi.is_ascii()
                        && (hi as u8) - (lo as u8) < 3
                    {
                        for b in (lo as u8)..=(hi as u8) {
                            if !bytes.contains(&b) {
                                bytes.push(b);
                            }
                        }
                    } else {
                        ok = false;
                        break;
                    }
                }
                (ok && (1..=3).contains(&bytes.len())).then_some(bytes)
            }
            _ => None,
        };
        if let Some(sep_bytes) = sep_bytes {
            let mut fallback_bytes = Vec::new();
            let mut ok = true;
            for branch in &branches[1..] {
                match peel(branch) {
                    Node::One(ch) if ch.is_ascii() => {
                        let b = *ch as u8;
                        if !fallback_bytes.contains(&b) {
                            fallback_bytes.push(b);
                        }
                    }
                    Node::Set(class) if !class.negated && !class.has_ops() => {
                        for item in &class.items {
                            if let crate::char_class::ClassItem::Range(lo, hi) = *item
                                && lo.is_ascii()
                                && hi.is_ascii()
                                && (hi as u8) - (lo as u8) < 3
                            {
                                for b in (lo as u8)..=(hi as u8) {
                                    if !fallback_bytes.contains(&b) {
                                        fallback_bytes.push(b);
                                    }
                                }
                            } else {
                                ok = false;
                                break;
                            }
                        }
                    }
                    _ => {
                        ok = false;
                    }
                }
                if !ok || fallback_bytes.len() > 3 {
                    ok = false;
                    break;
                }
            }
            if ok
                && !fallback_bytes.is_empty()
                && fallback_bytes.iter().all(|b| !sep_bytes.contains(b))
            {
                return Some(MaximalClassRunCount::WithByteFallback {
                    sep_bytes,
                    min: *min,
                    fallback_bytes,
                });
            }
        }
    }

    let Node::Concatenate(children) = peel(root) else {
        return None;
    };
    let [left, run, padding, right] = children.as_slice() else {
        return None;
    };
    let (_, left) = edge(left, true)?;
    let (right_anchor, right) = edge(right, false)?;
    let Node::SingleLoop {
        unit: SingleUnit::Set(class),
        min,
        max: INFINITE,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = peel(run)
    else {
        return None;
    };
    let Node::SingleLoop {
        unit: padding,
        min: 0,
        max: padding_max,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = peel(padding)
    else {
        return None;
    };
    let (_, include_high) = class_run_ranges(class)?;
    let overlaps = |unit: &SingleUnit| {
        let edge = crate::reduce::unit_to_class(unit);
        (0u8..=127).any(|byte| class.contains(byte as char) && edge.contains(byte as char))
    };
    if *min < 2 || *padding_max > 8 || include_high || overlaps(&left) || overlaps(&right) {
        return None;
    }
    Some(MaximalClassRunCount::Wrapped {
        class: class.clone(),
        min: *min,
        padding: padding.clone(),
        padding_max: *padding_max,
        left,
        right_anchor,
        right,
    })
}

/// Exact `^SingleLoop{max: INFINITE}$` whole-input ASCII membership match,
/// including `min == 0`, returning `(ascii_mask, min, allow_trailing_newline)`.
pub(in crate::emit) fn exact_whole_ascii_class_match(
    mut root: &Node,
) -> Option<(u128, usize, bool)> {
    while let Node::Capture { child, .. } = root {
        root = child;
    }
    let Node::Concatenate(children) = root else {
        return None;
    };
    let [
        Node::Anchor(AnchorKind::Beginning),
        body,
        Node::Anchor(end_anchor @ (AnchorKind::End | AnchorKind::EndZ)),
    ] = children.as_slice()
    else {
        return None;
    };
    let mut body = body;
    while let Node::Capture { child, .. } = body {
        body = child;
    }
    let Node::SingleLoop {
        unit,
        min,
        max: INFINITE,
        kind: LoopKind::Greedy,
    } = body
    else {
        return None;
    };
    let class = crate::reduce::unit_to_class(unit);
    if !class_ascii_membership_exact(&class) {
        return None;
    }
    let mask = (0u8..=127).fold(0u128, |mask, byte| {
        mask | (u128::from(class.contains(byte as char)) << byte)
    });
    (mask != 0).then_some((mask, *min as usize, matches!(end_anchor, AnchorKind::EndZ)))
}

pub(in crate::emit) fn whole_ascii_class_match(root: &Node) -> Option<(u128, usize)> {
    fn class_mask(class: &CharClass) -> u128 {
        (0u8..=127).fold(0, |mask, byte| {
            mask | (u128::from(class.contains(byte as char)) << byte)
        })
    }

    fn one_byte_choices(node: &Node) -> u128 {
        if let Some(class) = single_match_class(node)
            && class_ascii_membership_exact(&class)
        {
            return class_mask(&class);
        }
        match node {
            Node::Capture { child, .. } => one_byte_choices(child),
            Node::Alternate(branches) => branches
                .iter()
                .fold(0, |mask, branch| mask | one_byte_choices(branch)),
            _ => 0,
        }
    }

    fn anchored_tokens(mut root: &Node) -> Option<(u128, usize)> {
        while let Node::Capture { child, .. } = root {
            root = child;
        }
        let Node::Concatenate(children) = root else {
            return None;
        };
        let [
            Node::Anchor(AnchorKind::Beginning),
            body,
            Node::Anchor(AnchorKind::End | AnchorKind::EndZ | AnchorKind::EndZAny(_)),
        ] = children.as_slice()
        else {
            return None;
        };
        let mut body = body;
        while let Node::Capture { child, .. } = body {
            body = child;
        }
        let (mask, min) = match body {
            Node::Loop {
                child,
                min,
                max: INFINITE,
                kind: LoopKind::Greedy,
            } if *min > 0 => (one_byte_choices(child), *min as usize),
            Node::SingleLoop {
                unit,
                min,
                max: INFINITE,
                kind: LoopKind::Greedy,
            } if *min > 0 => {
                let class = crate::reduce::unit_to_class(unit);
                if !class_ascii_membership_exact(&class) {
                    return None;
                }
                (class_mask(&class), *min as usize)
            }
            _ => return None,
        };
        // A greedy loop can retry its complete one-character alternatives.
        (mask != 0).then_some((mask, min))
    }

    fn skippable(node: &Node, mask: u128) -> bool {
        match node {
            Node::Empty
            | Node::SingleLoop {
                min: 0,
                kind: LoopKind::Greedy | LoopKind::Lazy,
                ..
            }
            | Node::Loop {
                min: 0,
                kind: LoopKind::Greedy | LoopKind::Lazy,
                ..
            } => true,
            Node::SingleLoop {
                unit,
                min: 0,
                kind: LoopKind::Atomic,
                ..
            } => class_mask(&crate::reduce::unit_to_class(unit)) & mask == 0,
            Node::Capture { child, .. } => skippable(child, mask),
            Node::Concatenate(children) => children.iter().all(|child| skippable(child, mask)),
            Node::Alternate(branches) => branches.iter().any(|child| skippable(child, mask)),
            _ => false,
        }
    }

    fn analyze(node: &Node, followed: bool) -> Option<(u128, usize, bool)> {
        match node {
            Node::Capture { child, .. } => analyze(child, followed),
            Node::One(character) if character.is_ascii() => {
                Some((1u128 << (*character as u8), 1, false))
            }
            Node::Set(class) => Some((class_mask(class), 1, false)),
            Node::SingleLoop {
                unit,
                min,
                max: INFINITE,
                kind,
            } if *min > 0
                && (*kind == LoopKind::Greedy || (*kind == LoopKind::Atomic && !followed)) =>
            {
                let class = crate::reduce::unit_to_class(unit);
                Some((class_mask(&class), *min as usize, true))
            }
            Node::Loop {
                child,
                min,
                max: INFINITE,
                kind,
            } if *min > 0
                && (*kind == LoopKind::Greedy || (*kind == LoopKind::Atomic && !followed)) =>
            {
                let (mask, child_min, _) = analyze(child, followed || *min > 1)?;
                (child_min == 1).then_some((mask, *min as usize, true))
            }
            Node::Alternate(_) => None,
            Node::Concatenate(children) => {
                if children.iter().any(|child| {
                    matches!(
                        child,
                        Node::Anchor(_)
                            | Node::Boundary(_)
                            | Node::Lookaround { .. }
                            | Node::MatchStartReset
                    )
                }) {
                    return None;
                }
                let nonnullable = children
                    .iter()
                    .enumerate()
                    .filter(|(_, child)| !node_nullable(child))
                    .map(|(index, _)| index)
                    .collect::<Vec<_>>();
                let last = nonnullable.last().copied()?;
                let mut mask = u128::MAX;
                let mut min = 0usize;
                let mut consuming = false;
                let mut unbounded = false;
                for (index, child) in children.iter().enumerate() {
                    if node_nullable(child) {
                        continue;
                    }
                    let (child_mask, child_min, child_unbounded) =
                        analyze(child, followed || index != last)?;
                    mask &= child_mask;
                    min = min.saturating_add(child_min);
                    consuming = true;
                    unbounded |= child_unbounded;
                }
                // Nullable assertions and overlapping committed repetitions do
                // not establish an unconditional empty path on this alphabet.
                (consuming
                    && unbounded
                    && mask != 0
                    && children
                        .iter()
                        .filter(|child| node_nullable(child))
                        .all(|child| skippable(child, mask)))
                .then_some((mask, min, true))
            }
            _ => None,
        }
    }

    if !root.memo_safe() {
        return None;
    }
    if let Some(proof) = anchored_tokens(root) {
        return Some(proof);
    }
    analyze(root, false)
        .filter(|(_, _, unbounded)| *unbounded)
        .map(|(mask, min, _)| (mask, min))
}

pub(super) fn has_boundary_assertion(node: &Node) -> bool {
    match node {
        Node::Boundary(_) => true,
        Node::Capture { child, .. }
        | Node::Loop { child, .. }
        | Node::Atomic(child)
        | Node::Lookaround { child, .. } => has_boundary_assertion(child),
        Node::Concatenate(children) | Node::Alternate(children) => {
            children.iter().any(has_boundary_assertion)
        }
        Node::BackreferenceConditional { yes, no, .. } => {
            has_boundary_assertion(yes) || has_boundary_assertion(no)
        }
        Node::ExpressionConditional { cond, yes, no } => {
            has_boundary_assertion(cond)
                || has_boundary_assertion(yes)
                || has_boundary_assertion(no)
        }
        Node::Empty
        | Node::Nothing
        | Node::One(_)
        | Node::Notone(_)
        | Node::Set(_)
        | Node::Multi(_)
        | Node::SingleLoop { .. }
        | Node::Anchor(_)
        | Node::MatchStartReset
        | Node::SubroutineCall { .. }
        | Node::Backreference { .. } => false,
    }
}

pub(in crate::emit) fn nullable_nonempty_trigger_bytes(
    root: &Node,
    bytes: bool,
) -> Option<Vec<u8>> {
    fn analyze(node: &Node, bytes: bool) -> Option<Vec<u8>> {
        if !node_nullable(node) {
            let facts = RequiredFacts::analyze(node, bytes, true);
            return facts
                .ascii_bytes
                .iter()
                .copied()
                .min_by_key(|&byte| (byte != b':', byte_rank(byte)))
                .map(|byte| vec![byte]);
        }

        match node {
            Node::Empty
            | Node::Nothing
            | Node::Boundary(_)
            | Node::Anchor(_)
            | Node::MatchStartReset
            | Node::Lookaround { .. } => Some(Vec::new()),
            Node::Capture { child, .. } | Node::Atomic(child) => analyze(child, bytes),
            Node::Loop { child, max, .. } if *max > 0 => analyze(child, bytes),
            Node::Concatenate(children) | Node::Alternate(children) => {
                let mut triggers = Vec::new();
                for child in children {
                    let child_triggers = analyze(child, bytes)?;
                    triggers.extend(child_triggers);
                }
                triggers.sort_unstable();
                triggers.dedup();
                Some(triggers)
            }
            _ => None,
        }
    }

    analyze(root, bytes).filter(|triggers| !triggers.is_empty())
}

pub(super) fn matches_empty_everywhere(node: &Node) -> bool {
    matches_empty_with_anchor(node, None)
}

pub(super) fn unconditional_end_match(node: &Node) -> bool {
    end_anchor_kind(node) == Some(AnchorKind::End)
        && matches_empty_with_anchor(node, Some(AnchorKind::End))
}

pub(super) fn matches_empty_with_anchor(node: &Node, allowed_anchor: Option<AnchorKind>) -> bool {
    match node {
        Node::Empty | Node::MatchStartReset => true,
        Node::Anchor(anchor) => Some(*anchor) == allowed_anchor,
        Node::Capture { child, .. } | Node::Atomic(child) => {
            matches_empty_with_anchor(child, allowed_anchor)
        }
        Node::Loop { min: 0, .. } | Node::SingleLoop { min: 0, .. } => true,
        Node::Concatenate(children) => children
            .iter()
            .all(|child| matches_empty_with_anchor(child, allowed_anchor)),
        Node::Alternate(children) => children
            .iter()
            .any(|child| matches_empty_with_anchor(child, allowed_anchor)),
        _ => false,
    }
}

pub(super) fn nullable_nonempty_trigger_literals(root: &Node, bytes: bool) -> Option<Vec<String>> {
    fn analyze(node: &Node, bytes: bool) -> Option<Vec<String>> {
        if !node_nullable(node) {
            let facts = RequiredFacts::analyze(node, bytes, true);
            return facts
                .trailing_literal
                .filter(|literal| !literal.is_empty())
                .map(|literal| vec![literal]);
        }

        match node {
            Node::Empty
            | Node::Nothing
            | Node::Boundary(_)
            | Node::Anchor(_)
            | Node::MatchStartReset
            | Node::Lookaround { .. } => Some(Vec::new()),
            Node::Capture { child, .. } | Node::Atomic(child) => analyze(child, bytes),
            Node::Loop { child, max, .. } if *max > 0 => analyze(child, bytes),
            Node::Concatenate(children) | Node::Alternate(children) => {
                let mut triggers = Vec::new();
                for child in children {
                    triggers.extend(analyze(child, bytes)?);
                }
                triggers.sort();
                triggers.dedup();
                Some(triggers)
            }
            _ => None,
        }
    }

    analyze(root, bytes).filter(|triggers| !triggers.is_empty())
}

pub(super) fn capitalized_token_sequence_count(
    root: &Node,
) -> Option<CapitalizedTokenSequenceCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn exact_ranges(node: &Node, expected: &[(u8, u8)]) -> bool {
        let Node::Set(class) = peel(node) else {
            return false;
        };
        class_run_ranges(class)
            .is_some_and(|(ranges, include_high)| !include_high && ranges == expected)
    }

    let Node::Loop {
        child,
        min,
        max,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = peel(root)
    else {
        return None;
    };
    if *min == 0 || *max == INFINITE {
        return None;
    }
    let Node::Concatenate(parts) = peel(child) else {
        return None;
    };
    let [uppercase, lowercase, whitespace] = parts.as_slice() else {
        return None;
    };
    let Node::SingleLoop {
        unit: SingleUnit::Set(lowercase),
        min: 1,
        max: INFINITE,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = peel(lowercase)
    else {
        return None;
    };
    let Node::SingleLoop {
        unit: SingleUnit::Set(whitespace),
        min: 0,
        max: INFINITE,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = peel(whitespace)
    else {
        return None;
    };
    if !exact_ranges(uppercase, &[(b'A', b'Z')])
        || !class_run_ranges(lowercase)
            .is_some_and(|(ranges, high)| !high && ranges == [(b'a', b'z')])
        || (0u8..=127)
            .any(|byte| whitespace.contains(byte as char) != matches!(byte, b'\t'..=b'\r' | b' '))
    {
        return None;
    }
    Some(CapitalizedTokenSequenceCount {
        min: *min,
        max: *max,
        unicode_whitespace: (!class_matches_no_non_ascii(whitespace)).then(|| whitespace.clone()),
    })
}

pub(super) fn keyword_token_tail_count(root: &Node) -> Option<KeywordTokenTailCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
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

    let Node::Concatenate(children) = peel(root) else {
        return None;
    };
    let [keyword, whitespace, token] = children.as_slice() else {
        return None;
    };
    let keyword = match peel(keyword) {
        Node::One(character) if character.is_ascii() => character.to_string(),
        Node::Multi(text) if text.is_ascii() => text.clone(),
        _ => return None,
    };
    let Node::SingleLoop {
        unit: whitespace,
        min: whitespace_min,
        max: INFINITE,
        ..
    } = peel(whitespace)
    else {
        return None;
    };
    let Node::SingleLoop {
        unit: token,
        min: token_min,
        max: INFINITE,
        ..
    } = peel(token)
    else {
        return None;
    };
    if !(2..=16).contains(&keyword.len())
        || *whitespace_min == 0
        || *token_min == 0
        || !is_whitespace(whitespace)
        || !is_word(token)
    {
        return None;
    }
    Some(KeywordTokenTailCount {
        keyword,
        whitespace: whitespace.clone(),
        whitespace_min: *whitespace_min,
        token: token.clone(),
        token_min: *token_min,
    })
}

pub(super) fn fixed_command_record_count(root: &Node) -> Option<FixedCommandRecordCount> {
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

    fn unit(node: &Node) -> Option<SingleUnit> {
        match peel(node) {
            Node::One(character) => Some(SingleUnit::One(*character)),
            Node::Notone(character) => Some(SingleUnit::Notone(*character)),
            Node::Set(class) => Some(SingleUnit::Set(class.clone())),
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

    fn byte(node: &Node) -> Option<u8> {
        let literal = literal(node)?;
        let [byte] = literal.as_bytes() else {
            return None;
        };
        Some(*byte)
    }

    fn complements(left: &SingleUnit, right: &SingleUnit) -> bool {
        match (left, right) {
            (SingleUnit::Set(left), SingleUnit::Set(right)) => {
                (left.negated != right.negated
                    && left.items == right.items
                    && left.ops == right.ops)
                    || matches!(
                        (left.items.as_slice(), right.items.as_slice()),
                        (
                            [ClassItem::Builtin(Builtin::Space)],
                            [ClassItem::Builtin(Builtin::NotSpace)]
                        ) | (
                            [ClassItem::Builtin(Builtin::AsciiSpace)],
                            [ClassItem::Builtin(Builtin::AsciiNotSpace)]
                        )
                    )
            }
            _ => false,
        }
    }

    let Node::Concatenate(parts) = peel(root) else {
        return None;
    };
    let [
        command,
        whitespace0,
        token_prefix,
        token_tail,
        whitespace1,
        quote_open,
        quote_body,
        quote_close,
        whitespace2,
        group_open,
        group_token,
        whitespace3,
        group_left,
        group_separator,
        group_right,
        group_close,
        whitespace4,
        final_token,
        trailing,
        optional,
        Node::Anchor(anchor),
    ] = parts.as_slice()
    else {
        return None;
    };

    let command = literal(command)?;
    let token_prefix = literal(token_prefix)?;
    if command.len() < 2 || token_prefix.is_empty() {
        return None;
    }
    let whitespace_runs = [
        run(whitespace0)?,
        run(whitespace1)?,
        unit(whitespace2).map(|unit| (unit, 1, 1))?,
        run(whitespace3)?,
        run(whitespace4)?,
    ];
    let whitespace = whitespace_runs[0].0.clone();
    if whitespace_runs
        .iter()
        .any(|(unit, min, _)| unit != &whitespace || *min == 0)
    {
        return None;
    }
    let (nonspace, 1, INFINITE) = run(token_tail)? else {
        return None;
    };
    for node in [group_token, final_token] {
        let (unit, 1, INFINITE) = run(node)? else {
            return None;
        };
        if unit != nonspace {
            return None;
        }
    }
    if !complements(&whitespace, &nonspace) {
        return None;
    }

    let quote = byte(quote_open)?;
    if byte(quote_close)? != quote {
        return None;
    }
    let (SingleUnit::Notone(quote_excluded), 1, INFINITE) = run(quote_body)? else {
        return None;
    };
    if quote_excluded as u32 != u32::from(quote) {
        return None;
    }

    let group_open = byte(group_open)?;
    let group_separator = byte(group_separator)?;
    let group_close = byte(group_close)?;
    let (SingleUnit::Notone(left_excluded), 1, INFINITE) = run(group_left)? else {
        return None;
    };
    let (SingleUnit::Notone(right_excluded), 1, INFINITE) = run(group_right)? else {
        return None;
    };
    if left_excluded as u32 != u32::from(group_separator)
        || right_excluded as u32 != u32::from(group_close)
    {
        return None;
    }

    let (SingleUnit::Notone(optional_excluded), 0, INFINITE) = run(trailing)? else {
        return None;
    };
    let Node::Loop {
        child,
        min: 0,
        max: 1,
        ..
    } = peel(optional)
    else {
        return None;
    };
    let Node::Concatenate(optional_parts) = peel(child) else {
        return None;
    };
    let [optional_open, dot, optional_close] = optional_parts.as_slice() else {
        return None;
    };
    let optional_open = byte(optional_open)?;
    let optional_close = byte(optional_close)?;
    if optional_excluded as u32 != u32::from(optional_open) {
        return None;
    }
    let (dot, 1, INFINITE) = run(dot)? else {
        return None;
    };
    if !matches!(
        anchor,
        AnchorKind::End | AnchorKind::EndZ | AnchorKind::EndZAny(_)
    ) {
        return None;
    }

    Some(FixedCommandRecordCount {
        command,
        token_prefix,
        whitespace,
        whitespace_bounds: whitespace_runs.map(|(_, min, max)| (min, max)),
        quote,
        group_open,
        group_separator,
        group_close,
        optional_open,
        optional_close,
        dot,
        anchor: *anchor,
    })
}

pub(super) fn fixed_marker_record_count(root: &Node) -> Option<FixedMarkerRecordCount> {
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

    fn unit(node: &Node) -> Option<SingleUnit> {
        match peel(node) {
            Node::One(character) => Some(SingleUnit::One(*character)),
            Node::Notone(character) => Some(SingleUnit::Notone(*character)),
            Node::Set(class) => Some(SingleUnit::Set(class.clone())),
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

    fn byte(node: &Node) -> Option<u8> {
        let literal = literal(node)?;
        let [byte] = literal.as_bytes() else {
            return None;
        };
        Some(*byte)
    }

    fn ascii_mask(unit: &SingleUnit) -> Option<u128> {
        let SingleUnit::Set(class) = unit else {
            return None;
        };
        (!class.negated && class_ascii_membership_exact(class) && class_matches_no_non_ascii(class))
            .then(|| ascii_bitmap(class))
            .flatten()
    }

    let Node::Concatenate(parts) = peel(root) else {
        return None;
    };
    let [
        opener,
        prefix_whitespace,
        marker,
        type_field,
        field_separator,
        field_whitespace,
        optional,
        identifier_first,
        identifier_rest,
        message_separator,
        message_whitespace,
        tail,
        Node::Anchor(anchor),
    ] = parts.as_slice()
    else {
        return None;
    };

    let opener = byte(opener)?;
    let marker = literal(marker)?;
    if marker.len() < 3 {
        return None;
    }
    let (whitespace, 0, INFINITE) = run(prefix_whitespace)? else {
        return None;
    };
    for node in [field_whitespace, message_whitespace] {
        let (unit, 0, INFINITE) = run(node)? else {
            return None;
        };
        if unit != whitespace {
            return None;
        }
    }

    let (type_field, 1, INFINITE) = run(type_field)? else {
        return None;
    };
    let type_mask = ascii_mask(&type_field)?;
    let field_separator = byte(field_separator)?;

    let Node::Loop {
        child,
        min: 0,
        max: 1,
        ..
    } = peel(optional)
    else {
        return None;
    };
    let Node::Concatenate(optional_parts) = peel(child) else {
        return None;
    };
    let [
        optional_open,
        optional_field,
        optional_close,
        optional_whitespace,
    ] = optional_parts.as_slice()
    else {
        return None;
    };
    let optional_open = byte(optional_open)?;
    let optional_close = byte(optional_close)?;
    let (optional_field, 1, INFINITE) = run(optional_field)? else {
        return None;
    };
    let optional_mask = ascii_mask(&optional_field)?;
    let (optional_space, 0, INFINITE) = run(optional_whitespace)? else {
        return None;
    };
    if optional_space != whitespace {
        return None;
    }

    let identifier_first = unit(identifier_first)?;
    let identifier_first_mask = ascii_mask(&identifier_first)?;
    let (identifier_rest, 1, INFINITE) = run(identifier_rest)? else {
        return None;
    };
    let identifier_rest_mask = ascii_mask(&identifier_rest)?;
    let message_separator = byte(message_separator)?;
    let (tail, 1, INFINITE) = run(tail)? else {
        return None;
    };
    if !matches!(
        anchor,
        AnchorKind::End | AnchorKind::EndZ | AnchorKind::EndZAny(_)
    ) {
        return None;
    }

    Some(FixedMarkerRecordCount {
        opener,
        marker,
        whitespace,
        type_mask,
        field_separator,
        optional_open,
        optional_mask,
        optional_close,
        identifier_first_mask,
        identifier_rest_mask,
        message_separator,
        tail,
        anchor: *anchor,
    })
}

pub(super) fn line_record_count(root: &Node) -> Option<LineRecordCount> {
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

    fn run(node: &Node) -> Option<(SingleUnit, u32, u32)> {
        match peel(node) {
            Node::SingleLoop { unit, min, max, .. } => Some((unit.clone(), *min, *max)),
            Node::Loop {
                child, min, max, ..
            } => unit(child).map(|unit| (unit, *min, *max)),
            _ => None,
        }
    }

    fn literal(node: &Node) -> Option<String> {
        let (literal, false) = pure_literal(peel(node))? else {
            return None;
        };
        Some(literal)
    }

    fn byte(node: &Node) -> Option<u8> {
        let literal = literal(node)?;
        let [byte] = literal.as_bytes() else {
            return None;
        };
        Some(*byte)
    }

    fn ascii_mask(unit: &SingleUnit) -> Option<u128> {
        let SingleUnit::Set(class) = unit else {
            return None;
        };
        (!class.negated && class_ascii_membership_exact(class) && class_matches_no_non_ascii(class))
            .then(|| ascii_bitmap(class))
            .flatten()
    }

    fn complements(left: &SingleUnit, right: &SingleUnit) -> bool {
        match (left, right) {
            (SingleUnit::Set(left), SingleUnit::Set(right)) => {
                (left.negated != right.negated
                    && left.items == right.items
                    && left.ops == right.ops)
                    || matches!(
                        (left.items.as_slice(), right.items.as_slice()),
                        (
                            [ClassItem::Builtin(Builtin::Space)],
                            [ClassItem::Builtin(Builtin::NotSpace)]
                        ) | (
                            [ClassItem::Builtin(Builtin::AsciiSpace)],
                            [ClassItem::Builtin(Builtin::AsciiNotSpace)]
                        )
                    )
            }
            _ => false,
        }
    }

    let Node::Concatenate(parts) = peel(root) else {
        return None;
    };
    let [
        line_start,
        prefix,
        identifier_first,
        identifier_rest,
        colon,
        whitespace0,
        token,
        whitespace1,
        keywords,
        whitespace2,
        marker,
        whitespace3,
        comparator,
        whitespace4,
        value,
        whitespace5,
        suffix,
    ] = parts.as_slice()
    else {
        return None;
    };

    let Node::Alternate(starts) = peel(line_start) else {
        return None;
    };
    if starts.len() != 2
        || !starts
            .iter()
            .any(|node| matches!(peel(node), Node::Anchor(AnchorKind::Bol)))
    {
        return None;
    }
    let line_terminator = starts.iter().find_map(|node| match peel(node) {
        Node::One(character) if character.is_ascii() => Some(*character as u8),
        _ => None,
    })?;
    let colon = byte(colon)?;
    let (SingleUnit::Set(prefix), 0, INFINITE) = run(prefix)? else {
        return None;
    };
    let mut exclusions = prefix
        .items
        .iter()
        .filter_map(|item| match item {
            ClassItem::Range(start, end) if start == end => Some(*start),
            _ => None,
        })
        .collect::<Vec<_>>();
    exclusions.sort_unstable();
    let mut expected = vec![line_terminator as char, colon as char];
    expected.sort_unstable();
    if !prefix.negated || prefix.has_ops() || exclusions != expected {
        return None;
    }

    let identifier_first = unit(identifier_first)?;
    let identifier_first_mask = ascii_mask(&identifier_first)?;
    let (identifier_rest, 0, INFINITE) = run(identifier_rest)? else {
        return None;
    };
    let identifier_rest_mask = ascii_mask(&identifier_rest)?;

    let (whitespace, 1, INFINITE) = run(whitespace0)? else {
        return None;
    };
    for node in [whitespace1, whitespace2] {
        let (unit, 1, INFINITE) = run(node)? else {
            return None;
        };
        if unit != whitespace {
            return None;
        }
    }
    for node in [whitespace3, whitespace4, whitespace5] {
        let (unit, 0, INFINITE) = run(node)? else {
            return None;
        };
        if unit != whitespace {
            return None;
        }
    }
    let (nonspace, 1, INFINITE) = run(token)? else {
        return None;
    };
    if !complements(&whitespace, &nonspace) {
        return None;
    }

    let relaxed = relax_prefilter_atomicity(peel(keywords));
    let (keywords, false) = as_pure_literal_set(&relaxed)?.into_parts() else {
        return None;
    };
    if keywords.len() < 2
        || keywords.len() > 16
        || keywords
            .iter()
            .any(|keyword| keyword.is_empty() || !keyword.is_ascii())
    {
        return None;
    }
    let marker = literal(marker)?;
    let suffix = literal(suffix)?;
    if marker.len() < 4 || !marker.is_ascii() || suffix.is_empty() {
        return None;
    }
    let comparator = byte(comparator)?;
    let (value, 1, INFINITE) = run(value)? else {
        return None;
    };

    Some(LineRecordCount {
        line_terminator,
        identifier_first_mask,
        identifier_rest_mask,
        colon,
        whitespace,
        keywords,
        marker,
        comparator,
        value,
        suffix,
    })
}
