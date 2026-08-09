//! Class-run, segment, word-punctuation, greedy-any, and boundary-run emitters.

use super::*;

pub(super) const ASSERTION_REVERSE_MIN_LEN: u64 = 192;

pub(super) struct AnchoredClassSegmentsCount {
    pub(super) first: CharClass,
    pub(super) tail: CharClass,
    pub(super) separators: Option<CharClass>,
    pub(super) trailing: Option<CharClass>,
    pub(super) end: AnchorKind,
}

pub(super) struct ClassRunCount {
    pub(super) first: CharClass,
    pub(super) tail: CharClass,
    pub(super) tail_min: u32,
    pub(super) trailing_boundary: Option<BoundaryKind>,
}

pub(super) struct GreedyClassSegmentCount {
    pub(super) prefix: CharClass,
    pub(super) required: SingleUnit,
    pub(super) min: u32,
    pub(super) marker: char,
    pub(super) first: SingleUnit,
}

pub(super) struct ClassSegmentsCount {
    pub(super) class: CharClass,
    pub(super) separator: CharClass,
    pub(super) paired: bool,
    pub(super) require_bridge: bool,
}

pub(super) struct EndPrefixedCapturedClassRun {
    pub(super) prefix: String,
    pub(super) field: CharClass,
    pub(super) trailing: CharClass,
    pub(super) end: AnchorKind,
}

pub(super) struct EndCapturedWordRecord {
    pub(super) first: CharClass,
    pub(super) marker: String,
    pub(super) delimiter: String,
    pub(super) second: CharClass,
    pub(super) suffix: String,
    pub(super) end: AnchorKind,
}

pub(super) struct EndDescriptionRecord {
    pub(super) space: CharClass,
    pub(super) word: CharClass,
}

pub(super) struct OptionalPath {
    pub(super) drive: CharClass,
    pub(super) word: CharClass,
}

pub(super) struct AnchoredPrefixWord {
    pub(super) prefixes: Vec<String>,
    pub(super) word: CharClass,
}

pub(super) struct WordPunctuationRuns {
    pub(super) word: CharClass,
    pub(super) punctuation: CharClass,
}

pub(super) struct WordSpaceLiteral {
    pub(super) word: CharClass,
    pub(super) space: CharClass,
    pub(super) literal: String,
    pub(super) trailing_word: bool,
}

pub(super) struct TemplatePlaceholder {
    pub(super) opener: String,
    pub(super) suffix: String,
    pub(super) word: CharClass,
    pub(super) space: CharClass,
}

pub(super) struct ClassRunSuffix {
    pub(super) class: CharClass,
    pub(super) suffix: String,
    pub(super) bounds: Option<(u32, u32, LoopKind)>,
}

pub(super) struct DelimitedPunctuation {
    pub(super) delimiters: Vec<u8>,
    pub(super) punctuation: CharClass,
    pub(super) min: u32,
    pub(super) max: u32,
}

pub(super) struct WordEndingLiteral {
    pub(super) suffix: u8,
}

pub(super) struct GreedyAny {
    pub(super) terminator: Option<u8>,
}

pub(super) struct GreedyAnyLiteralLine {
    pub(super) literal: u8,
    pub(super) terminator: u8,
}

pub(super) struct WhitespaceDelimiter {
    pub(super) delimiter: u8,
}

pub(super) struct LiteralRun {
    pub(super) prefixes: Vec<String>,
    pub(super) class: Option<CharClass>,
    pub(super) suffix: Option<String>,
}

pub(super) struct FoldedPrefix {
    pub(super) prefixes: Vec<FoldedPrefixPlan>,
    pub(super) tail: Option<CharClass>,
}

pub(super) struct FoldedPrefixPlan {
    pub(super) literal: String,
    pub(super) anchor: String,
    pub(super) leading_chars: usize,
    pub(super) unicode_leads: Vec<u8>,
}

pub(super) struct AnchoredSegmentedWord {
    pub(super) first: CharClass,
    pub(super) tail: CharClass,
    pub(super) separator: String,
}

#[derive(Clone, Copy)]
pub(in crate::emit) struct ExclusiveEndPrefix {
    pub marker: u8,
    pub required: Option<u8>,
    pub final_word: bool,
    pub end_z: bool,
}

pub(super) fn lower_anchored_class_segments(
    plan: AnchoredClassSegmentsCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let opts = cx.opts;
    let rt = &opts.runtime_path;
    let em = &mut *cx.emitter;
    let mask = |class: &CharClass| {
        (0u8..=127).fold(0u128, |mask, byte| {
            mask | (u128::from(class.contains(byte as char)) << byte)
        })
    };
    let first_mask = Literal::u128_suffixed(mask(&plan.first));
    let tail_class = byte_class(&plan.tail, UpperRole::Member, opts.bytes);
    let separator_mask = Literal::u128_suffixed(plan.separators.as_ref().map_or(0, &mask));
    let trailing_mask = Literal::u128_suffixed(plan.trailing.as_ref().map_or(0, &mask));
    let first = em.class_test(&plan.first, &quote! { character });
    let tail = em.class_test(&plan.tail, &quote! { character });
    let end_z = matches!(plan.end, AnchorKind::EndZ);
    let terminator = Literal::u8_unsuffixed(opts.line_terminator);
    quote! {
        static TAIL: #rt::ByteClass = #rt::ByteClass::new(#tail_class);

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_anchored_class_segments(
                bytes,
                #first_mask,
                &TAIL,
                #separator_mask,
                #trailing_mask,
                #end_z,
                #terminator,
                (|character| #first) as fn(char) -> bool,
                (|character| #tail) as fn(char) -> bool,
            )
        }
    }
}

pub(super) fn emit_anchored_class_segments(
    plan: &AnchoredClassSegmentsCount,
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
    let emitter = Emitter::new(rt.clone(), Dir::Forward, 1);
    let mask = |class: &CharClass| {
        (0u8..=127).fold(0u128, |mask, byte| {
            mask | (u128::from(class.contains(byte as char)) << byte)
        })
    };
    let first_mask = Literal::u128_suffixed(mask(&plan.first));
    let tail_class = byte_class(&plan.tail, UpperRole::Member, opts.bytes);
    let separator_mask = Literal::u128_suffixed(plan.separators.as_ref().map_or(0, &mask));
    let trailing_mask = Literal::u128_suffixed(plan.trailing.as_ref().map_or(0, &mask));
    let first = emitter.class_test(&plan.first, &quote! { character });
    let tail = emitter.class_test(&plan.tail, &quote! { character });
    let end_z = matches!(plan.end, AnchorKind::EndZ);
    let terminator = Literal::u8_unsuffixed(opts.line_terminator);
    let pattern = &opts.pattern;
    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(pattern));
    let matches = if opts.heuristics
        && !opts.bytes
        && opts.forced_backend.is_none()
        && opts.forced_operation.is_none()
        && matches!(plan.end, AnchorKind::End)
        && plan.first == plan.tail
        && plan.separators.is_none()
        && plan.trailing.is_none()
        && ascii_class_mask(&plan.tail).is_none()
    {
        // Both scalar checks are reached only for non-ASCII input.
        let mut scalar_class = plan.tail.clone();
        scalar_class
            .items
            .retain(|item| !matches!(item, ClassItem::Range(_, high) if high.is_ascii()));
        let scalar_test = emitter.class_test(&scalar_class, &quote! { character });
        let stop_upper = Literal::u128_suffixed(!utf8_upper_bytes(&plan.tail, UpperRole::Member));
        let advance_scalar = quote! {
            let (character, width) = #rt::decode_char(bytes, at);
            if !(#scalar_test) {
                return false;
            }
            at += width;
        };
        quote! {
            #[inline(never)]
            fn matches_class_run(bytes: &[u8], mut at: usize) -> bool {
                if TAIL.contains(bytes[at]) {
                    static STOPS: #rt::ByteClass =
                        #rt::ByteClass::new(!#first_mask, #stop_upper);
                    at = STOPS.find_far(bytes, at).unwrap_or(bytes.len());
                } else {
                    #advance_scalar
                    at = TAIL.run_end(bytes, at, bytes.len());
                }
                loop {
                    if at == bytes.len() {
                        return true;
                    }
                    if bytes[at].is_ascii() {
                        return false;
                    }
                    #advance_scalar
                    at = TAIL.run_end(bytes, at, bytes.len());
                }
            }

            #[inline(never)]
            fn matches_class_ascii(bytes: &[u8]) -> bool {
                let at = TAIL.run_end(bytes, 1, bytes.len());
                if at == bytes.len() {
                    return true;
                }
                if bytes[at].is_ascii() {
                    return false;
                }
                matches_class_run(bytes, at)
            }

            #[inline]
            fn matches(bytes: &[u8]) -> bool {
                let ::core::option::Option::Some(&last) = bytes.last() else {
                    return false;
                };
                if last.is_ascii() && !TAIL.contains(last) {
                    return false;
                }
                let first = bytes[0];
                if first.is_ascii() {
                    if !TAIL.contains(first) {
                        return false;
                    }
                    matches_class_ascii(bytes)
                } else {
                    matches_class_run(bytes, 0)
                }
            }
        }
    } else {
        quote! {
            #[inline]
            fn matches(bytes: &[u8]) -> bool {
                #rt::count_anchored_class_segments(
                    bytes,
                    #first_mask,
                    &TAIL,
                    #separator_mask,
                    #trailing_mask,
                    #end_z,
                    #terminator,
                    (|character| #first) as fn(char) -> bool,
                    (|character| #tail) as fn(char) -> bool,
                ) != 0
            }
        }
    };
    quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = 1;
            pub const NGROUPS: usize = 1;
            pub const MIN_LEN: usize = 1;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> =
                ::core::option::Option::Some(1);
            pub const PATTERN: &str = #pattern;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] =
                &[::core::option::Option::None];
            static TAIL: #rt::ByteClass = #rt::ByteClass::new(#tail_class);

            #matches

            #[inline]
            pub fn run_is_match(bytes: &[u8], from: usize) -> bool {
                from == 0 && matches(bytes)
            }

            #[inline]
            pub fn run_span_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize)> {
                if from != 0 || !matches(bytes) {
                    return ::core::option::Option::None;
                }
                let end = if #end_z
                    && bytes.last() == ::core::option::Option::Some(&#terminator)
                    && #rt::count_anchored_class_segments(
                        bytes,
                        #first_mask,
                        &TAIL,
                        #separator_mask,
                        #trailing_mask,
                        false,
                        #terminator,
                        (|character| #first) as fn(char) -> bool,
                        (|character| #tail) as fn(char) -> bool,
                    ) == 0
                {
                    bytes.len() - 1
                } else {
                    bytes.len()
                };
                ::core::option::Option::Some((0, end))
            }

            #[inline]
            pub fn run_find_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                run_span_from(bytes, from).map(|(start, end)| {
                    (start, end, [::core::option::Option::None; NCAPS])
                })
            }

            pub use run_find_from as run_captures_from;
            pub use run_find_from as run_from;

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                usize::from(matches(bytes))
            }
        }

        #rt::impl_regex!(@ltr_operations_count #type_ident, #module, str, true);
    }
}

pub(super) fn assertion_density_probe(
    terminator: u8,
    trailing_literal_len: Option<usize>,
) -> TokenStream {
    let terminator = Literal::u8_unsuffixed(terminator);
    let tail_checks = trailing_literal_len
        .into_iter()
        .flat_map(|literal_len| {
            (1usize..=3).map(move |terminator_len| {
                Literal::usize_unsuffixed(literal_len.saturating_add(terminator_len))
            })
        })
        .map(|offset| {
            quote! {
                || bytes
                    .get(sample_len.saturating_sub(#offset))
                    .copied()
                    .is_some_and(dense_byte)
            }
        });
    quote! {
        {
            let sample_len = bytes.len();
            let dense_byte = |byte: u8| {
                byte == #terminator
                    || byte == b'\r'
                    || byte == 0xC2
                    || byte == 0xE2
            };
            bytes.first().copied().is_some_and(dense_byte)
                || bytes.get(sample_len / 4).copied().is_some_and(dense_byte)
                || bytes.get(sample_len / 2).copied().is_some_and(dense_byte)
                || bytes
                    .get(sample_len.saturating_mul(3) / 4)
                    .copied()
                    .is_some_and(dense_byte)
                #(#tail_checks)*
        }
    }
}

pub(super) fn anchored_class_segments_count(root: &Node) -> Option<AnchoredClassSegmentsCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn optional_class(node: &Node) -> Option<CharClass> {
        let Node::SingleLoop {
            unit,
            min: 0,
            max: 1,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        } = peel(node)
        else {
            return None;
        };
        Some(crate::reduce::unit_to_class(unit))
    }

    fn nonempty_class_run(node: &Node) -> Option<&CharClass> {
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

    fn separator_class(node: &Node) -> Option<CharClass> {
        match peel(node) {
            Node::One(character) => {
                Some(crate::reduce::unit_to_class(&SingleUnit::One(*character)))
            }
            Node::Set(class) => Some(class.clone()),
            _ => None,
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

    if let [_, repeated, final_run, _] = parts.as_slice()
        && let Some(class) = nonempty_class_run(final_run)
        && let Node::Loop {
            child,
            min: 0,
            max: INFINITE,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        } = peel(repeated)
        && let Node::Concatenate(segment) = peel(child)
        && let [run, separator] = segment.as_slice()
        && nonempty_class_run(run) == Some(class)
    {
        let separator = separator_class(separator)?;
        if class.has_ops()
            || separator.has_ops()
            || !class_matches_no_non_ascii(&separator)
            || (0u8..=127)
                .any(|byte| class.contains(byte as char) && separator.contains(byte as char))
        {
            return None;
        }
        return Some(AnchoredClassSegmentsCount {
            first: class.clone(),
            tail: class.clone(),
            separators: Some(separator),
            trailing: None,
            end,
        });
    }

    let (first, tail, mut at) = if let Some(class) = nonempty_class_run(&parts[1]) {
        (class, class, 2)
    } else {
        let Node::Set(first) = peel(&parts[1]) else {
            return None;
        };
        let Node::SingleLoop {
            unit: SingleUnit::Set(tail),
            min: 0,
            max: INFINITE,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        } = parts.get(2).map(peel)?
        else {
            return None;
        };
        (first, tail, 3)
    };

    let separators = parts.get(at).and_then(|node| {
        let Node::Loop {
            child,
            min: 0,
            max: INFINITE,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        } = peel(node)
        else {
            return None;
        };
        let Node::Concatenate(segment) = peel(child) else {
            return None;
        };
        let (separator, segment_first, segment_tail) = match segment.as_slice() {
            [separator, run] => {
                let class = nonempty_class_run(run)?;
                (separator_class(separator)?, class, class)
            }
            [separator, segment_first, segment_tail] => {
                let Node::Set(segment_first) = peel(segment_first) else {
                    return None;
                };
                let Node::SingleLoop {
                    unit: SingleUnit::Set(segment_tail),
                    min: 0,
                    max: INFINITE,
                    kind: LoopKind::Greedy | LoopKind::Atomic,
                } = peel(segment_tail)
                else {
                    return None;
                };
                (separator_class(separator)?, segment_first, segment_tail)
            }
            _ => return None,
        };
        (*segment_first == *first && *segment_tail == *tail).then_some(separator)
    });
    if separators.is_some() {
        at += 1;
    }
    let trailing = parts
        .get(at)
        .filter(|_| at + 1 == parts.len() - 1)
        .and_then(optional_class);
    if trailing.is_some() {
        at += 1;
    }
    if at != parts.len() - 1
        || first.has_ops()
        || tail.has_ops()
        || separators
            .as_ref()
            .is_some_and(|class| class.has_ops() || !class_matches_no_non_ascii(class))
        || trailing
            .as_ref()
            .is_some_and(|class| class.has_ops() || !class_matches_no_non_ascii(class))
    {
        return None;
    }
    let overlaps_tail = |class: &CharClass| {
        (0u8..=127).any(|byte| class.contains(byte as char) && tail.contains(byte as char))
    };
    if separators.as_ref().is_some_and(&overlaps_tail)
        || trailing.as_ref().is_some_and(overlaps_tail)
    {
        return None;
    }
    Some(AnchoredClassSegmentsCount {
        first: first.clone(),
        tail: tail.clone(),
        separators,
        trailing,
        end,
    })
}

pub(super) fn lower_byte_class_run(class: &CharClass, rt: &TokenStream) -> Option<TokenStream> {
    let (ranges, include_high) = class_run_ranges(class)?;
    let class = byte_run_class(&ranges, include_high);
    Some(quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            static CLASS: #rt::ByteClass = #rt::ByteClass::new(#class);
            CLASS.count_runs(bytes, 1)
        }
    })
}

/// The `ByteClass::new` arguments for the ASCII `ranges` of a
/// [`class_run_ranges`] class, with every byte at or above `0x80` when
/// `include_high`.
pub(super) fn byte_run_class(ranges: &[(u8, u8)], include_high: bool) -> TokenStream {
    let ascii = ranges.iter().fold(0u128, |mask, &(lo, hi)| {
        (lo..=hi).fold(mask, |mask, byte| mask | (1 << byte))
    });
    let ascii = Literal::u128_suffixed(ascii);
    let upper = Literal::u128_suffixed(if include_high { !0 } else { 0 });
    quote! { #ascii, #upper }
}

pub(super) fn lower_class_run(plan: ClassRunCount, cx: &RegexCountContext<'_>) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    if let Some(boundary) = plan.trailing_boundary {
        let first_mask = (0u8..=127).fold(0u128, |mask, byte| {
            mask | (u128::from(plan.first.contains(byte as char)) << byte)
        });
        let tail_mask = (0u8..=127).fold(0u128, |mask, byte| {
            mask | (u128::from(plan.tail.contains(byte as char)) << byte)
        });
        let first_mask = Literal::u128_suffixed(first_mask);
        let tail_mask = Literal::u128_suffixed(tail_mask);
        let ascii_only = cx.opts.bytes
            || matches!(
                boundary,
                BoundaryKind::EcmaBoundary | BoundaryKind::AsciiWordEnd
            );
        let accept = if ascii_only {
            quote! { count += 1; }
        } else {
            let end_boundary = boundary_test(boundary, &quote! { bytes }, &quote! { end }, rt);
            quote! {
                if end == bytes.len() || bytes[end] < 0x80 || (#end_boundary) {
                    count += 1;
                }
            }
        };
        return quote! {
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                if bytes.is_empty() {
                    return 0;
                }
                static RUN_START: #rt::ByteClass = #rt::ByteClass::new(#first_mask, 0);
                static RUN_TAIL: #rt::ByteClass = #rt::ByteClass::new(#tail_mask, 0);
                let mut count = 0usize;
                let mut from = 0usize;
                while let ::core::option::Option::Some(start) = RUN_START.find(bytes, from) {
                    let end = RUN_TAIL.run_end(bytes, start + 1, bytes.len());
                    #accept
                    from = end;
                }
                count
            }
        };
    }
    if plan.tail_min > 0 {
        let first = emit_class_start(&plan.first, cx.opts);
        let tail = utf8_class_unit(&plan.tail, cx.opts);
        let min = Literal::usize_unsuffixed(plan.tail_min as usize);
        return quote! {
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                let first = #first;
                let tail = (#tail).0;
                let mut count = 0usize;
                let mut from = 0usize;
                while let ::core::option::Option::Some(start) = first(bytes, from) {
                    let (_, width) = #rt::decode_char(bytes, start);
                    let mut end = start + width;
                    let mut chars = 0usize;
                    while end < bytes.len() {
                        let (member, width) = tail(bytes, end);
                        if !member {
                            break;
                        }
                        chars += 1;
                        end += width;
                    }
                    count += usize::from(chars >= #min);
                    // A failed tail is too short for every later start within it.
                    from = end;
                }
                count
            }
        };
    }
    if plan.first == plan.tail
        && let Some(count) = lower_byte_class_run(&plan.first, rt)
    {
        return count;
    }
    let sparse_runs = if cx.opts.heuristics
        && !cx.opts.right_to_left
        && cx.opts.forced_backend.is_none()
        && cx.opts.forced_operation.is_none()
    {
        sparse_unicode_class_runs_call(&plan.first, &plan.tail, cx.emitter, rt, cx.opts.bytes)
    } else {
        None
    };
    let runs = sparse_runs
        .unwrap_or_else(|| class_runs_call(&plan.first, &plan.tail, cx.emitter, rt, cx.opts.bytes));
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #runs
        }
    }
}

/// The `count_class_runs` call over `bytes` for greedy runs that start with a
/// character of `first` and continue with characters of `tail`.
pub(super) fn class_runs_call(
    first: &CharClass,
    tail: &CharClass,
    em: &Emitter,
    rt: &TokenStream,
    bytes_mode: bool,
) -> TokenStream {
    if let (Some((first_ranges, false)), Some((tail_ranges, false))) =
        (class_run_ranges(first), class_run_ranges(tail))
        && let ([(first_lo, first_hi)], [(tail_lo, tail_hi)]) =
            (first_ranges.as_slice(), tail_ranges.as_slice())
        && first_lo > tail_lo
        && first_hi == tail_hi
        && !bytes_mode
    {
        let first_mask = (*first_lo..=*first_hi).fold(0u128, |mask, byte| mask | (1 << byte));
        let tail_mask = (*tail_lo..=*tail_hi).fold(0u128, |mask, byte| mask | (1 << byte));
        let first_mask = Literal::u128_suffixed(first_mask);
        let tail_mask = Literal::u128_suffixed(tail_mask);
        return quote! {
            {
                #[inline(never)]
                fn count_restricted_ascii_runs(bytes: &[u8]) -> usize {
                    static RUN_START: #rt::ByteClass = #rt::ByteClass::new(#first_mask, 0);
                    static RUN_TAIL: #rt::ByteClass = #rt::ByteClass::new(#tail_mask, 0);
                    let mut count = 0usize;
                    let mut from = 0usize;
                    loop {
                        let ::core::option::Option::Some(start) = RUN_START.find(bytes, from) else {
                            break count;
                        };
                        count += 1;
                        from = RUN_TAIL.run_end(bytes, start + 1, bytes.len());
                    }
                }
                if bytes.is_empty() {
                    0
                } else {
                    count_restricted_ascii_runs(bytes)
                }
            }
        };
    }
    let first_skip = byte_class(first, UpperRole::Skip, bytes_mode);
    let tail_class = byte_class(tail, UpperRole::Member, bytes_mode);
    let first = em.class_test(first, &quote! { character });
    let tail = em.class_test(tail, &quote! { character });
    quote! {
        #rt::count_class_runs(
            bytes,
            {
                static FIRST_SKIP: #rt::ByteClass = #rt::ByteClass::new(#first_skip);
                &FIRST_SKIP
            },
            {
                static TAIL: #rt::ByteClass = #rt::ByteClass::new(#tail_class);
                &TAIL
            },
            (|character| #first) as fn(char) -> bool,
            (|character| #tail) as fn(char) -> bool,
        )
    }
}

pub(super) fn sparse_unicode_class_runs_call(
    first: &CharClass,
    tail: &CharClass,
    em: &Emitter,
    rt: &TokenStream,
    bytes_mode: bool,
) -> Option<TokenStream> {
    if bytes_mode || first != tail {
        return None;
    }
    let ascii = (0u8..=127).fold(0u128, |mask, byte| {
        mask | (u128::from(first.contains(byte as char)) << byte)
    });
    let upper = !utf8_upper_bytes(first, UpperRole::Skip);
    if !(1..=8).contains(&ascii.count_ones())
        || !(1..=4).contains(&upper.count_ones())
        || !(0u8..=127).any(|byte| byte.is_ascii_punctuation() && first.contains(byte as char))
    {
        return None;
    }
    let ascii = Literal::u128_suffixed(ascii);
    let upper = Literal::u128_suffixed(upper);
    let tail_class = byte_class(tail, UpperRole::Member, false);
    let test = em.class_test(first, &quote! { character });
    Some(quote! {
        {
            #[inline(never)]
            fn count_sparse_unicode_class_runs(bytes: &[u8]) -> usize {
                static RUN_START: #rt::ByteClass = #rt::ByteClass::new(#ascii, #upper);
                static RUN_TAIL: #rt::ByteClass = #rt::ByteClass::new(#tail_class);
                let mut count = 0usize;
                let mut from = 0usize;
                while let ::core::option::Option::Some(start) = RUN_START.find(bytes, from) {
                    let mut end = start + 1;
                    if bytes[start] >= 0x80 {
                        let (character, width) = #rt::decode_char(bytes, start);
                        end = start + width;
                        if !(#test) {
                            from = end;
                            continue;
                        }
                    }
                    loop {
                        end = RUN_TAIL.run_end(bytes, end, bytes.len());
                        if end == bytes.len() || bytes[end] < 0x80 {
                            break;
                        }
                        let (character, width) = #rt::decode_char(bytes, end);
                        if !(#test) {
                            break;
                        }
                        end += width;
                    }
                    count += 1;
                    from = end;
                }
                count
            }
            if bytes.is_empty() {
                0
            } else {
                count_sparse_unicode_class_runs(bytes)
            }
        }
    })
}

/// The `ByteClass::new` arguments for the bytes that scan as members of
/// `class`, or as non-members for [`UpperRole::Skip`]. A haystack that may not
/// be UTF-8 keeps every byte at or above `0x80` out of the set.
pub(super) fn byte_class(class: &CharClass, role: UpperRole, bytes_mode: bool) -> TokenStream {
    let members = (0u8..=127).fold(0u128, |mask, byte| {
        mask | (u128::from(class.contains(byte as char)) << byte)
    });
    let ascii = match role {
        UpperRole::Skip => !members,
        UpperRole::Member => members,
    };
    let upper = if bytes_mode {
        0
    } else {
        utf8_upper_bytes(class, role)
    };
    let ascii = Literal::u128_suffixed(ascii);
    let upper = Literal::u128_suffixed(upper);
    quote! { #ascii, #upper }
}

/// Which bytes at or above `0x80` a [`utf8_upper_bytes`] set holds.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum UpperRole {
    /// The bytes a scan for a first character of the class can pass: every
    /// continuation byte and every lead none of whose characters are members.
    Skip,
    /// The bytes a scan over a run of the class can pass: every continuation
    /// byte and every lead all of whose characters are members.
    Member,
}

/// The bytes at or above `0x80`, bit `b` for byte `0x80 + b`, that a scan of
/// valid UTF-8 can pass without decoding when it starts at a character
/// boundary, or `0` when only the continuation bytes would qualify.
pub(super) fn utf8_upper_bytes(class: &CharClass, role: UpperRole) -> u128 {
    const CONTINUATIONS: u128 = u64::MAX as u128;
    let verdicts = lead_pair_verdicts(&crate::dfa::class_ranges(class));
    let mut leads = 0u128;
    for (lead, [member, mixed]) in (0xC2u32..=0xF4).zip(verdicts) {
        let valid = match lead {
            0xE0 => !0u64 << 0x20,
            0xED => !(!0u64 << 0x20),
            0xF0 => !0u64 << 0x10,
            0xF4 => !(!0u64 << 0x10),
            _ => !0,
        };
        let passes = match role {
            UpperRole::Skip => member == 0 && mixed == 0,
            UpperRole::Member => mixed == 0 && member == valid,
        };
        if passes {
            leads |= 1 << (lead - 0x80);
        }
    }
    if role == UpperRole::Skip {
        // C0, C1 and F5 through FF never occur in valid UTF-8.
        leads |= 0b11 << 0x40 | !0u128 << 0x75;
    }
    if leads == 0 { 0 } else { leads | CONTINUATIONS }
}

pub(super) fn emit_class_run(plan: &ClassRunCount, opts: &EmitContext) -> TokenStream {
    let type_ident = Ident::new(&opts.type_name, Span::call_site());
    let module = Ident::new(
        &format!("__regexity_{}", opts.type_name.to_lowercase()),
        Span::call_site(),
    );
    let vis = &opts.visibility;
    let attrs = &opts.attributes;
    let rt = &opts.runtime_path;
    let emitter = Emitter::new(rt.clone(), Dir::Forward, 1);
    let first = emitter.class_test(&plan.first, &quote! { character });
    let tail = emitter.class_test(&plan.tail, &quote! { character });
    let mask = |class: &CharClass| {
        (0u8..=127).fold(0u128, |mask, byte| {
            mask | (u128::from(class.contains(byte as char)) << byte)
        })
    };
    let first_mask = Literal::u128_suffixed(mask(&plan.first));
    let tail_mask = Literal::u128_suffixed(mask(&plan.tail));
    let count = if plan.first == plan.tail {
        lower_byte_class_run(&plan.first, rt)
    } else {
        None
    }
    .unwrap_or_else(|| {
        let sparse_runs = if opts.heuristics
            && !opts.right_to_left
            && opts.forced_backend.is_none()
            && opts.forced_operation.is_none()
        {
            sparse_unicode_class_runs_call(&plan.first, &plan.tail, &emitter, rt, opts.bytes)
        } else {
            None
        };
        let runs = sparse_runs
            .unwrap_or_else(|| class_runs_call(&plan.first, &plan.tail, &emitter, rt, opts.bytes));
        quote! {
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #runs
            }
        }
    });
    let pattern = &opts.pattern;
    let mut scan_defs = TokenStream::new();
    let contains = if let Some((ranges, include_high)) = class_run_ranges(&plan.first) {
        let ranges = ranges.iter().map(|&(lo, hi)| {
            let lo = Literal::u8_unsuffixed(lo);
            let hi = Literal::u8_unsuffixed(hi);
            quote! { (#lo, #hi) }
        });
        scan_defs.extend(quote! {
            fn first_scanner() -> &'static #rt::RangeScanner {
                static FIRST: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                FIRST.get_or_init(|| #rt::RangeScanner::new(&[#(#ranges),*], #include_high))
            }
        });
        quote! { first_scanner().find(bytes, from).is_some() }
    } else {
        quote! {
            #rt::contains_class_run(
                bytes, from, #first_mask, (|character| #first) as fn(char) -> bool,
            )
        }
    };
    let span = if class_run_ranges(&plan.first).is_some()
        && let Some((ranges, include_high)) = class_run_ranges(&plan.tail)
    {
        let end = match loop_scan(&SingleUnit::Set(plan.tail.clone())) {
            Some(ScanKind::All) => quote! { bytes.len() },
            Some(ScanKind::Stops(stops)) => {
                let stops = Literal::byte_string(&stops);
                quote! { #rt::scan_to(bytes, tail_from, #stops) }
            }
            _ => {
                let ranges = ranges.iter().map(|&(lo, hi)| {
                    let lo = Literal::u8_unsuffixed(lo);
                    let hi = Literal::u8_unsuffixed(hi);
                    quote! { (#lo, #hi) }
                });
                scan_defs.extend(quote! {
                    fn tail_scanner() -> &'static #rt::RangeScanner {
                        static TAIL: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                        TAIL.get_or_init(|| #rt::RangeScanner::new(
                            &[#(#ranges),*], #include_high
                        ))
                    }
                });
                quote! { tail_scanner().find_complement(bytes, tail_from).unwrap_or(bytes.len()) }
            }
        };
        quote! {
            let start = first_scanner().find(bytes, from)?;
            let tail_from = start + #rt::decode_char(bytes, start).1;
            let end = #end;
            ::core::option::Option::Some((start, end))
        }
    } else {
        quote! {
            #rt::find_class_run(
                bytes, from, #first_mask, #tail_mask,
                (|character| #first) as fn(char) -> bool,
                (|character| #tail) as fn(char) -> bool,
            )
        }
    };
    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(pattern));
    quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = 1;
            pub const NGROUPS: usize = 1;
            pub const MIN_LEN: usize = 1;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> =
                ::core::option::Option::Some(1);
            pub const PATTERN: &str = #pattern;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] =
                &[::core::option::Option::None];

            #scan_defs

            #[inline]
            pub fn run_is_match(bytes: &[u8], from: usize) -> bool {
                #contains
            }

            #[inline]
            pub fn run_span_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize)> {
                #span
            }

            #[inline]
            pub fn run_find_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                run_span_from(bytes, from).map(|(start, end)| {
                    (start, end, [::core::option::Option::None; NCAPS])
                })
            }

            pub use run_find_from as run_captures_from;
            pub use run_find_from as run_from;

            #count
        }

        #rt::impl_regex!(@ltr_operations_count #type_ident, #module, str, true);
    }
}

pub(super) fn emit_positional_class_span(root: &Node, opts: &EmitContext) -> TokenStream {
    let type_ident = Ident::new(&opts.type_name, Span::call_site());
    let module = Ident::new(
        &format!("__regexity_{}", opts.type_name.to_lowercase()),
        Span::call_site(),
    );
    let rt = &opts.runtime_path;
    let vis = &opts.visibility;
    let attrs = &opts.attributes;
    let helpers = super::prefilter::positional_class_span(root, opts)
        .expect("the selected positional span family has an exact structural proof");
    let name_index = emit_name_index(&opts.capture_names);
    let capture_names = capture_names_array(opts.capture_count, &opts.capture_names);
    let ncaps = Literal::u32_unsuffixed(opts.capture_count + 1);
    let static_ngroups = if let Some(count) = opts.pattern_facts.parsed.static_capture_count {
        let count = Literal::usize_unsuffixed(count as usize + 1);
        quote! { ::core::option::Option::Some(#count) }
    } else {
        quote! { ::core::option::Option::None }
    };
    let regex_impl = emit_regex_impl(
        &type_ident,
        rt,
        &module,
        RegexImplShape::ForwardOperationsCount,
        false,
        !opts.capture_names.is_empty(),
    );
    let push_type = emit_push_type(&type_ident, vis, rt, false, opts.push);
    let pattern = &opts.pattern;
    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(pattern));
    quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = #ncaps as usize;
            pub const NGROUPS: usize = NCAPS;
            pub const MIN_LEN: usize = 1;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> = #static_ngroups;
            pub const PATTERN: &str = #pattern;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] = #capture_names;

            #name_index
            #helpers

            #[inline]
            pub fn run_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                positional_find_captures(bytes, from)
            }

            #[inline]
            pub fn run_is_match(bytes: &[u8], from: usize) -> bool {
                positional_contains(bytes, from)
            }

            pub use run_from as run_find_from;
            pub use run_from as run_captures_from;

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                positional_count(bytes)
            }
        }

        #regex_impl
        #push_type
    }
}

pub(super) fn emit_word_punctuation_runs(
    plan: &WordPunctuationRuns,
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
    let emitter = Emitter::new(rt.clone(), Dir::Forward, 1);
    let word = emitter.class_test(&plan.word, &quote! { character });
    let punctuation = emitter.class_test(&plan.punctuation, &quote! { character });
    let punctuation_mask = Literal::u128_suffixed((0u8..=127).fold(0u128, |mask, byte| {
        mask | (u128::from(plan.punctuation.contains(byte as char)) << byte)
    }));
    let pattern = &opts.pattern;
    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(pattern));
    quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = 1;
            pub const NGROUPS: usize = 1;
            pub const MIN_LEN: usize = 1;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> =
                ::core::option::Option::Some(1);
            pub const PATTERN: &str = #pattern;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] =
                &[::core::option::Option::None];

            #[inline]
            pub fn run_span_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize)> {
                #rt::find_word_or_punctuation_run(
                    bytes,
                    from,
                    #punctuation_mask,
                    (|character| #word) as fn(char) -> bool,
                    (|character| #punctuation) as fn(char) -> bool,
                )
            }

            #[inline]
            pub fn run_is_match(bytes: &[u8], from: usize) -> bool {
                run_span_from(bytes, from).is_some()
            }

            #[inline]
            pub fn run_find_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                run_span_from(bytes, from).map(|(start, end)| {
                    (start, end, [::core::option::Option::None; NCAPS])
                })
            }

            pub use run_find_from as run_captures_from;
            pub use run_find_from as run_from;

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                let mut count = 0;
                let mut from = 0;
                while let ::core::option::Option::Some((_, end)) = run_span_from(bytes, from) {
                    count += 1;
                    from = end;
                }
                count
            }
        }

        #rt::impl_regex!(@ltr_operations_count #type_ident, #module, str, true);
    }
}

pub(super) fn emit_word_space_literal(plan: &WordSpaceLiteral, opts: &EmitContext) -> TokenStream {
    let type_ident = Ident::new(&opts.type_name, Span::call_site());
    let module = Ident::new(
        &format!("__regexity_{}", opts.type_name.to_lowercase()),
        Span::call_site(),
    );
    let vis = &opts.visibility;
    let attrs = &opts.attributes;
    let rt = &opts.runtime_path;
    let emitter = Emitter::new(rt.clone(), Dir::Forward, 1);
    let word = emitter.class_test(&plan.word, &quote! { character });
    let space = emitter.class_test(&plan.space, &quote! { character });
    let literal = Literal::byte_string(plan.literal.as_bytes());
    let literal_len = Literal::usize_unsuffixed(plan.literal.len());
    let minimum_len =
        Literal::usize_unsuffixed(plan.literal.len() + if plan.trailing_word { 4 } else { 2 });
    let finder = if plan.trailing_word {
        quote! { #rt::find_word_space_literal_between }
    } else {
        quote! { #rt::find_word_space_literal }
    };
    let pattern = &opts.pattern;
    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(pattern));
    quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = 1;
            pub const NGROUPS: usize = 1;
            pub const MIN_LEN: usize = #minimum_len;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> =
                ::core::option::Option::Some(1);
            pub const PATTERN: &str = #pattern;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] =
                &[::core::option::Option::None];

            #[inline]
            pub fn run_span_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize)> {
                static LITERAL: #rt::OnceLock<#rt::Substring> = #rt::OnceLock::new();
                #finder(
                    bytes,
                    from,
                    LITERAL.get_or_init(|| #rt::Substring::new(#literal)),
                    #literal_len,
                    (|character| #word) as fn(char) -> bool,
                    (|character| #space) as fn(char) -> bool,
                )
            }

            #[inline]
            pub fn run_is_match(bytes: &[u8], from: usize) -> bool {
                run_span_from(bytes, from).is_some()
            }

            #[inline]
            pub fn run_find_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                run_span_from(bytes, from).map(|(start, end)| {
                    (start, end, [::core::option::Option::None; NCAPS])
                })
            }

            pub use run_find_from as run_captures_from;
            pub use run_find_from as run_from;

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                let mut count = 0;
                let mut from = 0;
                while let ::core::option::Option::Some((_, end)) = run_span_from(bytes, from) {
                    count += 1;
                    from = end;
                }
                count
            }
        }

        #rt::impl_regex!(@ltr_operations_count #type_ident, #module, str, true);
    }
}

pub(super) fn emit_template_placeholder(
    plan: &TemplatePlaceholder,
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
    let emitter = Emitter::new(rt.clone(), Dir::Forward, 1);
    let word = emitter.class_test(&plan.word, &quote! { character });
    let space = emitter.class_test(&plan.space, &quote! { character });
    let mask = |class: &CharClass| {
        (0u8..=127).fold(0u128, |mask, byte| {
            mask | (u128::from(class.contains(byte as char)) << byte)
        })
    };
    let word_mask = Literal::u128_suffixed(mask(&plan.word));
    let space_mask = Literal::u128_suffixed(mask(&plan.space));
    let opener = Literal::byte_string(plan.opener.as_bytes());
    let opener_len = Literal::usize_unsuffixed(plan.opener.len());
    let suffix = Literal::byte_string(plan.suffix.as_bytes());
    let min_len = Literal::usize_unsuffixed(plan.opener.len() + plan.suffix.len() + 1);
    let pattern = &opts.pattern;
    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(pattern));
    quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = 2;
            pub const NGROUPS: usize = 2;
            pub const MIN_LEN: usize = #min_len;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> =
                ::core::option::Option::Some(2);
            pub const PATTERN: &str = #pattern;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] =
                &[::core::option::Option::None, ::core::option::Option::None];
            static OPENER: #rt::OnceLock<#rt::Substring> = #rt::OnceLock::new();

            #[inline]
            fn span(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, usize, usize)> {
                #rt::find_template_placeholder(
                    bytes,
                    from,
                    OPENER.get_or_init(|| #rt::Substring::new(#opener)),
                    #opener_len,
                    #suffix,
                    #word_mask,
                    #space_mask,
                    (|character| #word) as fn(char) -> bool,
                    (|character| #space) as fn(char) -> bool,
                )
            }

            #[inline]
            pub fn run_is_match(bytes: &[u8], from: usize) -> bool {
                span(bytes, from).is_some()
            }

            #[inline]
            pub fn run_span_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize)> {
                span(bytes, from).map(|(start, end, _, _)| (start, end))
            }

            #[inline]
            pub fn run_find_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                span(bytes, from).map(|(start, end, capture_start, capture_end)| {
                    (
                        start,
                        end,
                        [
                            ::core::option::Option::None,
                            ::core::option::Option::Some((capture_start, capture_end)),
                        ],
                    )
                })
            }

            pub use run_find_from as run_captures_from;
            pub use run_find_from as run_from;

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                let mut count = 0;
                let mut from = 0;
                while let ::core::option::Option::Some((_, end, _, _)) = span(bytes, from) {
                    count += 1;
                    from = end;
                }
                count
            }
        }

        #rt::impl_regex!(@ltr_operations_count #type_ident, #module, str, true);
    }
}

pub(super) fn emit_class_run_suffix(plan: &ClassRunSuffix, opts: &EmitContext) -> TokenStream {
    let type_ident = Ident::new(&opts.type_name, Span::call_site());
    let module = Ident::new(
        &format!("__regexity_{}", opts.type_name.to_lowercase()),
        Span::call_site(),
    );
    let vis = &opts.visibility;
    let attrs = &opts.attributes;
    let rt = &opts.runtime_path;
    let emitter = Emitter::new(rt.clone(), Dir::Forward, 1);
    let class = emitter.class_test(&plan.class, &quote! { character });
    let class_mask_bits = (0u8..=127).fold(0u128, |mask, byte| {
        mask | (u128::from(plan.class.contains(byte as char)) << byte)
    });
    let class_mask = Literal::u128_suffixed(class_mask_bits);
    let suffix = Literal::byte_string(plan.suffix.as_bytes());
    let suffix_len = Literal::usize_unsuffixed(plan.suffix.len());
    let min_len = Literal::usize_unsuffixed(
        plan.suffix.len() + plan.bounds.map_or(1, |(min, _, _)| min as usize),
    );
    let single_prefix_byte = (plan.bounds.is_none()
        && class_mask_bits.is_power_of_two()
        && super::scan::class_matches_no_non_ascii(&plan.class))
    .then_some(class_mask_bits.trailing_zeros() as u8);
    let (needle, needle_len) = if let Some(prefix_byte) = single_prefix_byte {
        let mut bytes = Vec::with_capacity(1 + plan.suffix.len());
        bytes.push(prefix_byte);
        bytes.extend_from_slice(plan.suffix.as_bytes());
        (
            Literal::byte_string(&bytes),
            Literal::usize_unsuffixed(bytes.len()),
        )
    } else {
        (suffix.clone(), suffix_len.clone())
    };
    let (uses_suffix_lock, suffix_needle, span_with_suffix) =
        if let Some((min, max, kind)) = plan.bounds {
            let min = Literal::usize_unsuffixed(min as usize);
            let max = Literal::usize_unsuffixed(max as usize);
            let extend = if kind == LoopKind::Greedy
                && plan.suffix.len() == 1
                && plan.class.contains(plan.suffix.as_bytes()[0] as char)
            {
                let marker = Literal::u8_unsuffixed(plan.suffix.as_bytes()[0]);
                quote! {
                    let mut end = candidate + 1;
                    // The first admissible marker fixes the leftmost start. Only
                    // the bounded remainder can improve its greedy endpoint.
                    let limit = start.saturating_add(#max).min(bytes.len().saturating_sub(1));
                    let mut next = candidate + 1;
                    while next <= limit {
                        let byte = bytes[next];
                        if !byte.is_ascii() || (#class_mask >> byte) & 1 == 0 {
                            break;
                        }
                        if byte == #marker {
                            end = next + 1;
                        }
                        next += 1;
                    }
                    end
                }
            } else {
                quote! { candidate + #suffix_len }
            };
            let (uses_lock, find) = if let [byte] = plan.suffix.as_bytes() {
                let byte = Literal::u8_unsuffixed(*byte);
                (
                    false,
                    quote! { #rt::find_byte_set(bytes, search, &[#byte]) },
                )
            } else {
                (true, quote! { suffix.find(bytes, search) })
            };
            (
                uses_lock,
                suffix,
                quote! {
                    let mut search = from.checked_add(#min)?;
                    while let ::core::option::Option::Some(candidate) = #find {
                        let limit = candidate.saturating_sub(#max).max(from);
                        let mut start = candidate;
                        while start > limit {
                            let byte = bytes[start - 1];
                            if !byte.is_ascii() || (#class_mask >> byte) & 1 == 0 {
                                break;
                            }
                            start -= 1;
                        }
                        if candidate - start >= #min {
                            let end = { #extend };
                            return ::core::option::Option::Some((start, end));
                        }
                        search = candidate + 1;
                    }
                    ::core::option::Option::None
                },
            )
        } else if let Some(prefix_byte) = single_prefix_byte {
            let prefix_byte = Literal::u8_unsuffixed(prefix_byte);
            (
                true,
                needle,
                quote! {
                    let pos = suffix.find(bytes, from)?;
                    let mut start = pos;
                    while start > from && bytes[start - 1] == #prefix_byte {
                        start -= 1;
                    }
                    ::core::option::Option::Some((start, pos + #needle_len))
                },
            )
        } else {
            (
                true,
                suffix,
                quote! {
                    #rt::find_class_run_suffix(
                        bytes,
                        from,
                        suffix,
                        #suffix_len,
                        #class_mask,
                        (|character| #class) as fn(char) -> bool,
                    )
                },
            )
        };
    let (span_helper, span, count_body) = if uses_suffix_lock {
        (
            quote! {
                #[inline]
                fn span_from_with(
                    bytes: &[u8],
                    from: usize,
                    suffix: &#rt::Substring,
                ) -> ::core::option::Option<(usize, usize)> {
                    #span_with_suffix
                }
            },
            quote! {
                let suffix = SUFFIX.get_or_init(|| #rt::Substring::new(#suffix_needle));
                span_from_with(bytes, from, suffix)
            },
            quote! {
                let suffix = SUFFIX.get_or_init(|| #rt::Substring::new(#suffix_needle));
                let mut count = 0;
                let mut from = 0;
                while let ::core::option::Option::Some((_, end)) =
                    span_from_with(bytes, from, suffix)
                {
                    count += 1;
                    from = end;
                }
                count
            },
        )
    } else {
        (
            TokenStream::new(),
            span_with_suffix,
            quote! {
                let mut count = 0;
                let mut from = 0;
                while let ::core::option::Option::Some((_, end)) = run_span_from(bytes, from) {
                    count += 1;
                    from = end;
                }
                count
            },
        )
    };
    let pattern = &opts.pattern;
    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(pattern));
    quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = 1;
            pub const NGROUPS: usize = 1;
            pub const MIN_LEN: usize = #min_len;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> =
                ::core::option::Option::Some(1);
            pub const PATTERN: &str = #pattern;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] =
                &[::core::option::Option::None];
            static SUFFIX: #rt::OnceLock<#rt::Substring> = #rt::OnceLock::new();

            #span_helper

            #[inline]
            pub fn run_span_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize)> {
                #span
            }

            #[inline]
            pub fn run_is_match(bytes: &[u8], from: usize) -> bool {
                run_span_from(bytes, from).is_some()
            }

            #[inline]
            pub fn run_find_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                run_span_from(bytes, from).map(|(start, end)| {
                    (start, end, [::core::option::Option::None; NCAPS])
                })
            }

            pub use run_find_from as run_captures_from;
            pub use run_find_from as run_from;

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #count_body
            }
        }

        #rt::impl_regex!(@ltr_operations_count #type_ident, #module, str, true);
    }
}

pub(super) fn emit_delimited_punctuation(
    plan: &DelimitedPunctuation,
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
    let delimiter_len = Literal::usize_unsuffixed(plan.delimiters.len());
    let delimiters = plan
        .delimiters
        .iter()
        .map(|byte| Literal::u8_unsuffixed(*byte));
    let punctuation_mask = Literal::u128_suffixed((0u8..=127).fold(0u128, |mask, byte| {
        mask | (u128::from(plan.punctuation.contains(byte as char)) << byte)
    }));
    let min = Literal::usize_unsuffixed(plan.min as usize);
    let max = Literal::usize_unsuffixed(plan.max as usize);
    let min_len = Literal::usize_unsuffixed(plan.min as usize + 3);
    let pattern = &opts.pattern;
    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(pattern));
    quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = 1;
            pub const NGROUPS: usize = 1;
            pub const MIN_LEN: usize = #min_len;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> =
                ::core::option::Option::Some(1);
            pub const PATTERN: &str = #pattern;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] =
                &[::core::option::Option::None];
            static DELIMITERS: [u8; #delimiter_len] = [#(#delimiters),*];

            #[inline]
            pub fn run_span_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize)> {
                #rt::find_bounded_delimited_punctuation(
                    bytes, from, &DELIMITERS, #punctuation_mask, #min, #max,
                )
            }

            #[inline]
            pub fn run_is_match(bytes: &[u8], from: usize) -> bool {
                run_span_from(bytes, from).is_some()
            }

            #[inline]
            pub fn run_find_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                run_span_from(bytes, from).map(|(start, end)| {
                    (start, end, [::core::option::Option::None; NCAPS])
                })
            }

            pub use run_find_from as run_captures_from;
            pub use run_find_from as run_from;

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                let mut count = 0;
                let mut from = 0;
                while let ::core::option::Option::Some((_, end)) = run_span_from(bytes, from) {
                    count += 1;
                    from = end;
                }
                count
            }
        }

        #rt::impl_regex!(@ltr_operations_count #type_ident, #module, str, true);
    }
}

pub(super) fn emit_word_ending_literal(
    plan: &WordEndingLiteral,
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
    let suffix = Literal::u8_unsuffixed(plan.suffix);
    let pattern = &opts.pattern;
    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(pattern));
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
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] =
                &[::core::option::Option::None];

            #[inline]
            pub fn run_span_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize)> {
                #rt::find_word_ending_literal(bytes, from, #suffix)
            }

            #[inline]
            pub fn run_is_match(bytes: &[u8], from: usize) -> bool {
                run_span_from(bytes, from).is_some()
            }

            #[inline]
            pub fn run_find_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                run_span_from(bytes, from).map(|(start, end)| {
                    (start, end, [::core::option::Option::None; NCAPS])
                })
            }

            pub use run_find_from as run_captures_from;
            pub use run_find_from as run_from;

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                let mut count = 0;
                let mut from = 0;
                while let ::core::option::Option::Some((_, end)) = run_span_from(bytes, from) {
                    count += 1;
                    from = end;
                }
                count
            }
        }

        #rt::impl_regex!(@ltr_operations_count #type_ident, #module, str, true);
    }
}

pub(super) fn emit_whitespace_delimiter(
    plan: WhitespaceDelimiter,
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
    let delimiter = Literal::u8_unsuffixed(plan.delimiter);
    let pattern = &opts.pattern;
    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(pattern));
    quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = 1;
            pub const NGROUPS: usize = 1;
            pub const MIN_LEN: usize = 1;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> =
                ::core::option::Option::Some(1);
            pub const PATTERN: &str = #pattern;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] =
                &[::core::option::Option::None];

            #[inline]
            pub fn run_span_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize)> {
                #rt::find_whitespace_delimiter(bytes, from, #delimiter)
            }

            #[inline]
            pub fn run_is_match(bytes: &[u8], from: usize) -> bool {
                #rt::find_byte_set(bytes, from, &[#delimiter]).is_some()
            }

            #[inline]
            pub fn run_find_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                run_span_from(bytes, from).map(|(start, end)| {
                    (start, end, [::core::option::Option::None; NCAPS])
                })
            }

            pub use run_find_from as run_captures_from;
            pub use run_find_from as run_from;

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #rt::count_byte(bytes, #delimiter)
            }
        }

        #rt::impl_regex!(@ltr_operations_count #type_ident, #module, str, true);
    }
}

pub(super) fn emit_greedy_any(plan: GreedyAny, opts: &EmitContext) -> TokenStream {
    let type_ident = Ident::new(&opts.type_name, Span::call_site());
    let module = Ident::new(
        &format!("__regexity_{}", opts.type_name.to_lowercase()),
        Span::call_site(),
    );
    let vis = &opts.visibility;
    let attrs = &opts.attributes;
    let rt = &opts.runtime_path;
    let terminator = plan.terminator.map_or_else(
        || quote! { ::core::option::Option::None },
        |byte| {
            let byte = Literal::u8_unsuffixed(byte);
            quote! { ::core::option::Option::Some(#byte) }
        },
    );
    let count = if let Some(byte) = plan.terminator {
        let byte = Literal::u8_unsuffixed(byte);
        quote! { #rt::count_byte(bytes, #byte) + 1 }
    } else {
        quote! { 1 }
    };
    let pattern = &opts.pattern;
    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(pattern));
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
            pub const PATTERN: &str = #pattern;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] =
                &[::core::option::Option::None];

            #[inline]
            pub fn run_span_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize)> {
                #rt::find_greedy_any(bytes, from, #terminator)
            }

            #[inline]
            pub fn run_is_match(bytes: &[u8], from: usize) -> bool {
                from <= bytes.len()
            }

            #[inline]
            pub fn run_find_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                run_span_from(bytes, from).map(|(start, end)| {
                    (start, end, [::core::option::Option::None; NCAPS])
                })
            }

            pub use run_find_from as run_captures_from;
            pub use run_find_from as run_from;

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #count
            }
        }

        #rt::impl_regex!(@ltr_operations_count #type_ident, #module, str, true);
    }
}

pub(super) fn emit_greedy_any_literal_line(
    plan: GreedyAnyLiteralLine,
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
    let literal = Literal::u8_unsuffixed(plan.literal);
    let terminator = Literal::u8_unsuffixed(plan.terminator);
    let pattern = &opts.pattern;
    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(pattern));
    let regex_impl = emit_regex_impl(
        &type_ident,
        rt,
        &module,
        RegexImplShape::ForwardOperationsCount,
        opts.bytes,
        false,
    );
    quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = 1;
            pub const NGROUPS: usize = 1;
            pub const MIN_LEN: usize = 1;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> =
                ::core::option::Option::Some(1);
            pub const PATTERN: &str = #pattern;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] =
                &[::core::option::Option::None];

            #[inline]
            pub fn run_span_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize)> {
                #rt::find_greedy_any_literal_line(bytes, from, #literal, #terminator)
            }

            #[inline]
            pub fn run_is_match(bytes: &[u8], from: usize) -> bool {
                #rt::find_byte_set(bytes, from, &[#literal]).is_some()
            }

            #[inline]
            pub fn run_find_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                run_span_from(bytes, from).map(|(start, end)| {
                    (start, end, [::core::option::Option::None; NCAPS])
                })
            }

            pub use run_find_from as run_captures_from;
            pub use run_find_from as run_from;

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                if bytes.is_empty() {
                    return 0;
                }
                let mut count = 0;
                let mut from = 0;
                while let ::core::option::Option::Some((_, end)) = run_span_from(bytes, from) {
                    count += 1;
                    from = end;
                }
                count
            }
        }

        #regex_impl
    }
}

pub(super) fn emit_folded_prefix(plan: &FoldedPrefix, opts: &EmitContext) -> TokenStream {
    let type_ident = Ident::new(&opts.type_name, Span::call_site());
    let module = Ident::new(
        &format!("__regexity_{}", opts.type_name.to_lowercase()),
        Span::call_site(),
    );
    let vis = &opts.visibility;
    let attrs = &opts.attributes;
    let rt = &opts.runtime_path;
    let prefixes = plan
        .prefixes
        .iter()
        .map(|prefix| {
            let literal = Literal::string(&prefix.literal);
            let anchor = Literal::string(&prefix.anchor);
            let leading_chars = Literal::usize_unsuffixed(prefix.leading_chars);
            let unicode_leads = prefix
                .unicode_leads
                .iter()
                .map(|lead| Literal::u8_unsuffixed(*lead));
            quote! {
                #rt::FoldedPrefixBranch {
                    literal: #literal,
                    anchor: #anchor,
                    leading_chars: #leading_chars,
                    unicode_leads: &[#(#unicode_leads),*],
                }
            }
        })
        .collect::<Vec<_>>();
    let tail_mask = Literal::u128_suffixed(plan.tail.as_ref().map_or(0, |tail| {
        (0u8..=127).fold(0u128, |mask, byte| {
            mask | (u128::from(tail.contains(byte as char)) << byte)
        })
    }));
    let tail = plan.tail.as_ref().map_or_else(
        || quote! { ::core::option::Option::None },
        |tail| {
            let emitter = Emitter::new(rt.clone(), Dir::Forward, 1);
            let test = emitter.class_test(tail, &quote! { character });
            quote! {
                ::core::option::Option::Some((|character| #test) as fn(char) -> bool)
            }
        },
    );
    let min_len = Literal::usize_unsuffixed(
        plan.prefixes
            .iter()
            .map(|prefix| prefix.literal.len())
            .min()
            .unwrap_or(0)
            + usize::from(plan.tail.is_some()),
    );
    let pattern = &opts.pattern;
    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(pattern));
    quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = 1;
            pub const NGROUPS: usize = 1;
            pub const MIN_LEN: usize = #min_len;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> =
                ::core::option::Option::Some(1);
            pub const PATTERN: &str = #pattern;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] =
                &[::core::option::Option::None];
            static PREFIXES: #rt::OnceLock<#rt::FoldedPrefixSearcher> = #rt::OnceLock::new();

            #[inline]
            pub fn run_span_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize)> {
                #rt::find_folded_prefix(
                    bytes,
                    from,
                    PREFIXES.get_or_init(|| #rt::FoldedPrefixSearcher::new(&[#(#prefixes),*])),
                    #tail_mask,
                    #tail,
                )
            }

            #[inline]
            pub fn run_is_match(bytes: &[u8], from: usize) -> bool {
                run_span_from(bytes, from).is_some()
            }

            #[inline]
            pub fn run_find_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                run_span_from(bytes, from).map(|(start, end)| {
                    (start, end, [::core::option::Option::None; NCAPS])
                })
            }

            pub use run_find_from as run_captures_from;
            pub use run_find_from as run_from;

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                PREFIXES.get_or_init(|| #rt::FoldedPrefixSearcher::new(&[#(#prefixes),*]))
                    .count(bytes, #tail_mask, #tail)
            }
        }

        #rt::impl_regex!(@ltr_operations_count #type_ident, #module, str, true);
    }
}

pub(super) fn emit_literal_run(plan: &LiteralRun, opts: &EmitContext) -> TokenStream {
    let type_ident = Ident::new(&opts.type_name, Span::call_site());
    let module = Ident::new(
        &format!("__regexity_{}", opts.type_name.to_lowercase()),
        Span::call_site(),
    );
    let vis = &opts.visibility;
    let attrs = &opts.attributes;
    let rt = &opts.runtime_path;
    let prefixes = plan
        .prefixes
        .iter()
        .map(|prefix| Literal::string(prefix))
        .collect::<Vec<_>>();
    let suffix = Literal::string(plan.suffix.as_deref().unwrap_or(""));
    let class_mask = Literal::u128_suffixed(plan.class.as_ref().map_or(0, |class| {
        (0u8..=127).fold(0u128, |mask, byte| {
            mask | (u128::from(class.contains(byte as char)) << byte)
        })
    }));
    let class = plan.class.as_ref().map_or_else(
        || quote! { ::core::option::Option::None },
        |class| {
            let emitter = Emitter::new(rt.clone(), Dir::Forward, 1);
            let test = emitter.class_test(class, &quote! { character });
            quote! {
                ::core::option::Option::Some((|character| #test) as fn(char) -> bool)
            }
        },
    );
    let min_len = Literal::usize_unsuffixed(
        plan.prefixes.iter().map(String::len).min().unwrap_or(0)
            + usize::from(plan.class.is_some())
            + plan.suffix.as_ref().map_or(0, String::len),
    );
    let pattern = &opts.pattern;
    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(pattern));
    quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = 1;
            pub const NGROUPS: usize = 1;
            pub const MIN_LEN: usize = #min_len;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> =
                ::core::option::Option::Some(1);
            pub const PATTERN: &str = #pattern;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] =
                &[::core::option::Option::None];
            static SEARCHER: #rt::OnceLock<#rt::LiteralRunSearcher> = #rt::OnceLock::new();

            #[inline]
            pub fn run_span_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize)> {
                SEARCHER.get_or_init(|| #rt::LiteralRunSearcher::new(&[#(#prefixes),*], #suffix))
                    .find(bytes, from, #class_mask, #class)
            }

            #[inline]
            pub fn run_is_match(bytes: &[u8], from: usize) -> bool {
                run_span_from(bytes, from).is_some()
            }

            #[inline]
            pub fn run_find_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                run_span_from(bytes, from).map(|(start, end)| {
                    (start, end, [::core::option::Option::None; NCAPS])
                })
            }

            pub use run_find_from as run_captures_from;
            pub use run_find_from as run_from;

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                SEARCHER.get_or_init(|| #rt::LiteralRunSearcher::new(&[#(#prefixes),*], #suffix))
                    .count(bytes, #class_mask, #class)
            }
        }

        #rt::impl_regex!(@ltr_operations_count #type_ident, #module, str, true);
    }
}

pub(super) fn emit_boundary_word_run(
    plan: &BoundaryClassRunCount,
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
    let min = Literal::usize_unsuffixed(
        plan.ascii_word_min
            .or(plan.unicode_word_min)
            .expect("a word-run plan must have a minimum") as usize,
    );
    let (scanner, find, count) = if plan.ascii_word_min.is_some() {
        let start_boundary = boundary_test(
            plan.start_boundary,
            &quote! { bytes },
            &quote! { start },
            rt,
        );
        let end_boundary = boundary_test(plan.end_boundary, &quote! { bytes }, &quote! { end }, rt);
        (
            quote! {
                static FIRST: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();

                #[inline]
                fn first() -> &'static #rt::RangeScanner {
                    FIRST.get_or_init(|| #rt::RangeScanner::new(
                        &[(b'0', b'9'), (b'A', b'Z'), (b'_', b'_'), (b'a', b'z')],
                        false,
                    ))
                }
            },
            quote! {
                #rt::find_ascii_boundary_word_run(
                    bytes,
                    from,
                    first(),
                    #min,
                    (|bytes, start| #start_boundary) as fn(&[u8], usize) -> bool,
                    (|bytes, end| #end_boundary) as fn(&[u8], usize) -> bool,
                )
            },
            quote! {
                #rt::count_ascii_boundary_word_runs(
                    bytes,
                    first(),
                    #min,
                    (|bytes, start| #start_boundary) as fn(&[u8], usize) -> bool,
                    (|bytes, end| #end_boundary) as fn(&[u8], usize) -> bool,
                )
            },
        )
    } else {
        (
            quote! {},
            quote! { #rt::find_unicode_word_run(bytes, from, #min) },
            quote! { #rt::count_unicode_word_runs(bytes, #min) },
        )
    };
    let pattern = &opts.pattern;
    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(pattern));
    let impl_tokens = emit_regex_impl(
        &type_ident,
        rt,
        &module,
        RegexImplShape::ForwardOperationsCount,
        opts.bytes,
        false,
    );
    quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = 1;
            pub const NGROUPS: usize = 1;
            pub const MIN_LEN: usize = #min;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> =
                ::core::option::Option::Some(1);
            pub const PATTERN: &str = #pattern;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] =
                &[::core::option::Option::None];
            #scanner

            #[inline]
            pub fn run_span_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize)> {
                #find
            }

            #[inline]
            pub fn run_is_match(bytes: &[u8], from: usize) -> bool {
                run_span_from(bytes, from).is_some()
            }

            #[inline]
            pub fn run_find_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                run_span_from(bytes, from)
                    .map(|(start, end)| (start, end, [::core::option::Option::None; NCAPS]))
            }

            pub use run_find_from as run_captures_from;
            pub use run_find_from as run_from;

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #count
            }
        }

        #impl_tokens
    }
}

pub(super) fn emit_boundary_class_run(
    plan: &BoundaryClassRunCount,
    opts: &EmitContext,
) -> TokenStream {
    if plan.unicode_word_min.is_some() || plan.ascii_word_min.is_some() {
        return emit_boundary_word_run(plan, opts);
    }
    let type_ident = Ident::new(&opts.type_name, Span::call_site());
    let module = Ident::new(
        &format!("__regexity_{}", opts.type_name.to_lowercase()),
        Span::call_site(),
    );
    let vis = &opts.visibility;
    let attrs = &opts.attributes;
    let rt = &opts.runtime_path;
    let emitter = Emitter::new(rt.clone(), Dir::Forward, 1);
    let tail = emitter.class_test(&plan.tail, &quote! { character });
    let tail_mask = (0u8..=127).fold(0u128, |mask, byte| {
        mask | (u128::from(plan.tail.contains(byte as char)) << byte)
    });
    let tail_mask = Literal::u128_suffixed(tail_mask);
    let mut first_ranges = Vec::new();
    let mut byte = 0u8;
    while byte < 128 {
        if !plan.first.contains(byte as char) {
            byte += 1;
            continue;
        }
        let start = byte;
        while byte < 127 && plan.first.contains((byte + 1) as char) {
            byte += 1;
        }
        let start = Literal::u8_unsuffixed(start);
        let end = Literal::u8_unsuffixed(byte);
        first_ranges.push(quote! { (#start, #end) });
        byte += 1;
    }
    let mut tail_stop_ranges = Vec::new();
    let mut byte = 0u8;
    while byte < 128 {
        if !plan.tail.contains(byte as char) {
            byte += 1;
            continue;
        }
        let start = byte;
        while byte < 127 && plan.tail.contains((byte + 1) as char) {
            byte += 1;
        }
        let start = Literal::u8_unsuffixed(start);
        let end = Literal::u8_unsuffixed(byte);
        tail_stop_ranges.push(quote! { (#start, #end) });
        byte += 1;
    }
    let tail_all_word = plan.tail_all_word;
    let tail_contains_all_word = plan.tail_contains_all_word;
    let count_skips_ascii_words = !tail_contains_all_word
        && opts.heuristics
        && opts.semantic_profile.dialect == Dialect::Rust
        && !opts.bytes
        && !opts.right_to_left
        && opts.forced_backend.is_none()
        && opts.forced_operation.is_none()
        && plan.end_boundary == BoundaryKind::Boundary
        && class_matches_no_non_ascii(&plan.tail)
        && (0u8..=127)
            .filter(|byte| byte.is_ascii_alphanumeric() || *byte == b'_')
            .all(|byte| plan.tail.contains(byte as char));
    let start_boundary = boundary_test(
        plan.start_boundary,
        &quote! { bytes },
        &quote! { start },
        rt,
    );
    let end_boundary = boundary_test(plan.end_boundary, &quote! { bytes }, &quote! { end }, rt);
    let count = if let Some(setup) = ascii_word_class_run_table(plan, rt) {
        quote! {
            #setup
            #rt::count_ascii_word_class_runs(
                bytes,
                &WORD_CLASS_RUN_TABLE,
                [word, first, tail],
                (|bytes, start| #start_boundary) as fn(&[u8], usize) -> bool,
                (|bytes, end| #end_boundary) as fn(&[u8], usize) -> bool,
            )
        }
    } else {
        let standard = quote! {
            #rt::count_boundary_class_runs_scanned(
                bytes,
                first(),
                #tail_mask,
                #tail_all_word,
                #tail_contains_all_word,
                (|character| #tail) as fn(char) -> bool,
                (|bytes, start| #start_boundary) as fn(&[u8], usize) -> bool,
                (|bytes, end| #end_boundary) as fn(&[u8], usize) -> bool,
            )
        };
        if count_skips_ascii_words {
            // A second flag value would inhibit specialization of the shared counter.
            let fast = quote! {
                let first = first();
                let mut count = 0usize;
                let mut from = 0usize;
                while let ::core::option::Option::Some((_, end)) =
                    #rt::find_boundary_class_run(
                        bytes,
                        from,
                        first,
                        #tail_mask,
                        #tail_all_word,
                        true,
                        (|character| #tail) as fn(char) -> bool,
                        (|bytes, start| #start_boundary) as fn(&[u8], usize) -> bool,
                        (|bytes, end| #end_boundary) as fn(&[u8], usize) -> bool,
                    )
                {
                    count += 1;
                    from = end;
                }
                count
            };
            let word_bytes = (0u8..=255).map(|byte| byte.is_ascii_alphanumeric() || byte == b'_');
            // Sample word density without constraining the fallback's input length.
            quote! {
                const COUNT_WORD_BYTES: [bool; 256] = [#(#word_bytes),*];
                if bytes.get(63).is_some_and(|&byte| COUNT_WORD_BYTES[byte as usize]) {
                    #[inline(never)]
                    fn count_ascii_word_tail(bytes: &[u8]) -> usize {
                        #fast
                    }
                    count_ascii_word_tail(bytes)
                } else {
                    #standard
                }
            }
        } else {
            standard
        }
    };
    let pattern = &opts.pattern;
    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(pattern));
    quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = 1;
            pub const NGROUPS: usize = 1;
            pub const MIN_LEN: usize = 1;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> =
                ::core::option::Option::Some(1);
            pub const PATTERN: &str = #pattern;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] =
                &[::core::option::Option::None];
            static FIRST: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
            static TAIL_STOP: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();

            #[inline]
            fn first() -> &'static #rt::RangeScanner {
                FIRST.get_or_init(|| #rt::RangeScanner::new(&[#(#first_ranges),*], false))
            }

            #[inline]
            fn tail_stop() -> &'static #rt::RangeScanner {
                TAIL_STOP.get_or_init(|| {
                    #rt::RangeScanner::new(&[#(#tail_stop_ranges),*], false)
                })
            }

            #[inline]
            pub fn run_span_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize)> {
                #rt::find_boundary_class_run(
                    bytes,
                    from,
                    first(),
                    #tail_mask,
                    #tail_all_word,
                    #tail_contains_all_word,
                    (|character| #tail) as fn(char) -> bool,
                    (|bytes, start| #start_boundary) as fn(&[u8], usize) -> bool,
                    (|bytes, end| #end_boundary) as fn(&[u8], usize) -> bool,
                )
            }

            #[inline]
            pub fn run_is_match(bytes: &[u8], from: usize) -> bool {
                if #tail_contains_all_word {
                    #rt::contains_boundary_class_run(
                        bytes,
                        from,
                        first(),
                        tail_stop(),
                        (|bytes, start| #start_boundary) as fn(&[u8], usize) -> bool,
                    )
                } else {
                    run_span_from(bytes, from).is_some()
                }
            }

            #[inline]
            pub fn run_find_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                run_span_from(bytes, from).map(|(start, end)| {
                    (start, end, [::core::option::Option::None; NCAPS])
                })
            }

            pub use run_find_from as run_captures_from;
            pub use run_find_from as run_from;

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #count
            }
        }

        #rt::impl_regex!(@ltr_operations_count #type_ident, #module, str, true);
    }
}

pub(super) fn emit_end_prefixed_captured_class_run(
    plan: &EndPrefixedCapturedClassRun,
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
    let emitter = Emitter::new(rt.clone(), Dir::Forward, 1);
    let field = emitter.class_test(&plan.field, &quote! { character });
    let trailing = emitter.class_test(&plan.trailing, &quote! { character });
    let mask = |class: &CharClass| {
        (0u8..=127).fold(0u128, |mask, byte| {
            mask | (u128::from(class.contains(byte as char)) << byte)
        })
    };
    let field_mask = Literal::u128_suffixed(mask(&plan.field));
    let trailing_mask = Literal::u128_suffixed(mask(&plan.trailing));
    let prefix = Literal::byte_string(plan.prefix.as_bytes());
    let prefix_len = Literal::usize_unsuffixed(plan.prefix.len());
    let end_z = matches!(plan.end, AnchorKind::EndZ);
    let terminator = Literal::u8_unsuffixed(opts.line_terminator);
    let pattern = &opts.pattern;
    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(pattern));
    quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = 2;
            pub const NGROUPS: usize = 2;
            pub const MIN_LEN: usize = #prefix_len + 1;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> =
                ::core::option::Option::Some(2);
            pub const PATTERN: &str = #pattern;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] =
                &[::core::option::Option::None, ::core::option::Option::None];
            static PREFIX: #rt::OnceLock<#rt::Substring> = #rt::OnceLock::new();

            #[inline]
            fn span(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, usize, usize)> {
                #rt::find_end_prefixed_class_run(
                    bytes,
                    from,
                    PREFIX.get_or_init(|| #rt::Substring::new(#prefix)),
                    #prefix_len,
                    #field_mask,
                    #trailing_mask,
                    (|character| #field) as fn(char) -> bool,
                    (|character| #trailing) as fn(char) -> bool,
                    #end_z,
                    #terminator,
                )
            }

            #[inline]
            pub fn run_is_match(bytes: &[u8], from: usize) -> bool {
                span(bytes, from).is_some()
            }

            #[inline]
            pub fn run_span_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize)> {
                span(bytes, from).map(|(start, end, _, _)| (start, end))
            }

            #[inline]
            pub fn run_find_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                span(bytes, from).map(|(start, end, field_start, field_end)| {
                    (
                        start,
                        end,
                        [
                            ::core::option::Option::None,
                            ::core::option::Option::Some((field_start, field_end)),
                        ],
                    )
                })
            }

            pub use run_find_from as run_captures_from;
            pub use run_find_from as run_from;

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                usize::from(span(bytes, 0).is_some())
            }
        }

        #rt::impl_regex!(@ltr_operations_count #type_ident, #module, str, true);
    }
}

pub(super) fn emit_end_captured_word_record(
    plan: &EndCapturedWordRecord,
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
    let emitter = Emitter::new(rt.clone(), Dir::Forward, 1);
    let first = emitter.class_test(&plan.first, &quote! { character });
    let second = emitter.class_test(&plan.second, &quote! { character });
    let marker = Literal::byte_string(plan.marker.as_bytes());
    let delimiter = Literal::byte_string(plan.delimiter.as_bytes());
    let suffix = Literal::byte_string(plan.suffix.as_bytes());
    let min_len = Literal::usize_unsuffixed(plan.marker.len() + 1);
    let end_z = matches!(plan.end, AnchorKind::EndZ);
    let terminator = Literal::u8_unsuffixed(opts.line_terminator);
    let pattern = &opts.pattern;
    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(pattern));
    quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = 2;
            pub const NGROUPS: usize = 2;
            pub const MIN_LEN: usize = #min_len;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> =
                ::core::option::Option::Some(2);
            pub const PATTERN: &str = #pattern;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] =
                &[::core::option::Option::None, ::core::option::Option::None];

            #[inline]
            fn span(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, usize, usize)> {
                #rt::find_end_captured_word_record(
                    bytes,
                    from,
                    #marker,
                    #delimiter,
                    #suffix,
                    (|character| #first) as fn(char) -> bool,
                    (|character| #second) as fn(char) -> bool,
                    #end_z,
                    #terminator,
                )
            }

            #[inline]
            pub fn run_is_match(bytes: &[u8], from: usize) -> bool {
                span(bytes, from).is_some()
            }

            #[inline]
            pub fn run_find_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                span(bytes, from).map(|(start, end, field_start, field_end)| {
                    (
                        start,
                        end,
                        [
                            ::core::option::Option::None,
                            ::core::option::Option::Some((field_start, field_end)),
                        ],
                    )
                })
            }

            pub use run_find_from as run_captures_from;
            pub use run_find_from as run_from;

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                usize::from(span(bytes, 0).is_some())
            }
        }

        #rt::impl_regex!(@ltr_operations_count #type_ident, #module, str, true);
    }
}

pub(super) fn emit_end_description_record(
    plan: &EndDescriptionRecord,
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
    let emitter = Emitter::new(rt.clone(), Dir::Forward, 4);
    let space = emitter.class_test(&plan.space, &quote! { character });
    let word = emitter.class_test(&plan.word, &quote! { character });
    let pattern = &opts.pattern;
    let capture_names = capture_names_array(opts.capture_count, &opts.capture_names);
    let name_index_fn = emit_name_index(&opts.capture_names);
    let names = (!opts.capture_names.is_empty()).then(|| quote! { , #module::name_index });
    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(pattern));
    quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = 5;
            pub const NGROUPS: usize = 5;
            pub const MIN_LEN: usize = 2;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> =
                ::core::option::Option::Some(5);
            pub const PATTERN: &str = #pattern;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] = #capture_names;

            #name_index_fn

            #[inline]
            fn span(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, usize, usize, usize)> {
                #rt::find_end_description_record(
                    bytes,
                    from,
                    (|character| #space) as fn(char) -> bool,
                    (|character| #word) as fn(char) -> bool,
                )
            }

            #[inline]
            pub fn run_is_match(bytes: &[u8], from: usize) -> bool {
                span(bytes, from).is_some()
            }

            #[inline]
            pub fn run_find_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                span(bytes, from).map(|(start, end, word_start, word_end, desc_start)| {
                    (
                        start,
                        end,
                        [
                            ::core::option::Option::None,
                            ::core::option::Option::Some((start, word_start)),
                            ::core::option::Option::Some((word_start, word_end)),
                            ::core::option::Option::Some((word_end, desc_start)),
                            ::core::option::Option::Some((desc_start, end)),
                        ],
                    )
                })
            }

            pub use run_find_from as run_captures_from;
            pub use run_find_from as run_from;

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                usize::from(span(bytes, 0).is_some())
            }
        }

        #rt::impl_regex!(@ltr_operations_count #type_ident, #module, str, true #names);
    }
}

pub(super) fn emit_optional_path(plan: &OptionalPath, opts: &EmitContext) -> TokenStream {
    let type_ident = Ident::new(&opts.type_name, Span::call_site());
    let module = Ident::new(
        &format!("__regexity_{}", opts.type_name.to_lowercase()),
        Span::call_site(),
    );
    let vis = &opts.visibility;
    let attrs = &opts.attributes;
    let rt = &opts.runtime_path;
    let emitter = Emitter::new(rt.clone(), Dir::Forward, 1);
    let drive = emitter.class_test(&plan.drive, &quote! { character });
    let word = emitter.class_test(&plan.word, &quote! { character });
    let pattern = &opts.pattern;
    let capture_names = capture_names_array(opts.capture_count, &opts.capture_names);
    let name_index_fn = emit_name_index(&opts.capture_names);
    let names = (!opts.capture_names.is_empty()).then(|| quote! { , #module::name_index });
    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(pattern));
    quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = 2;
            pub const NGROUPS: usize = 2;
            pub const MIN_LEN: usize = 1;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> =
                ::core::option::Option::Some(2);
            pub const PATTERN: &str = #pattern;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] = #capture_names;

            #name_index_fn

            #[inline]
            fn span(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, ::core::option::Option<(usize, usize)>)> {
                #rt::find_optional_path(
                    bytes,
                    from,
                    (|character| #drive) as fn(char) -> bool,
                    (|character| #word) as fn(char) -> bool,
                )
            }

            #[inline]
            pub fn run_is_match(bytes: &[u8], from: usize) -> bool {
                span(bytes, from).is_some()
            }

            #[inline]
            pub fn run_find_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                span(bytes, from).map(|(start, end, cap1)| {
                    (start, end, [::core::option::Option::None, cap1])
                })
            }

            pub use run_find_from as run_captures_from;
            pub use run_find_from as run_from;

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                let mut total = 0;
                let mut from = 0;
                while let ::core::option::Option::Some((_, end, _)) = span(bytes, from) {
                    total += 1;
                    from = end;
                }
                total
            }
        }

        #rt::impl_regex!(@ltr_operations_count #type_ident, #module, str, true #names);
    }
}

pub(super) fn emit_anchored_prefix_word(
    plan: &AnchoredPrefixWord,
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
    let emitter = Emitter::new(rt.clone(), Dir::Forward, 1);
    let word = emitter.class_test(&plan.word, &quote! { character });
    let prefixes = plan
        .prefixes
        .iter()
        .map(|prefix| Literal::byte_string(prefix.as_bytes()));
    let pattern = &opts.pattern;
    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(pattern));
    quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = 2;
            pub const NGROUPS: usize = 2;
            pub const MIN_LEN: usize = 1;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> =
                ::core::option::Option::Some(2);
            pub const PATTERN: &str = #pattern;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] =
                &[::core::option::Option::None, ::core::option::Option::None];
            const PREFIXES: &[&[u8]] = &[#(#prefixes),*];

            #[inline]
            fn span(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, usize)> {
                #rt::find_anchored_prefix_word(
                    bytes,
                    from,
                    PREFIXES,
                    (|character| #word) as fn(char) -> bool,
                )
            }

            #[inline]
            pub fn run_is_match(bytes: &[u8], from: usize) -> bool {
                span(bytes, from).is_some()
            }

            #[inline]
            pub fn run_find_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                span(bytes, from).map(|(start, end, field_start)| {
                    (
                        start,
                        end,
                        [
                            ::core::option::Option::None,
                            ::core::option::Option::Some((field_start, end)),
                        ],
                    )
                })
            }

            pub use run_find_from as run_captures_from;
            pub use run_find_from as run_from;

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                usize::from(span(bytes, 0).is_some())
            }
        }

        #rt::impl_regex!(@ltr_operations_count #type_ident, #module, str, true);
    }
}

pub(super) fn emit_anchored_segmented_word(
    plan: &AnchoredSegmentedWord,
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
    let emitter = Emitter::new(rt.clone(), Dir::Forward, 1);
    let word = emitter.class_test(&plan.tail, &quote! { character });
    let first_mask = Literal::u128_suffixed((0u8..=127).fold(0u128, |mask, byte| {
        mask | (u128::from(plan.first.contains(byte as char)) << byte)
    }));
    let separator = Literal::byte_string(plan.separator.as_bytes());
    let pattern = &opts.pattern;
    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(pattern));
    quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = 1;
            pub const NGROUPS: usize = 1;
            pub const MIN_LEN: usize = 1;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> =
                ::core::option::Option::Some(1);
            pub const PATTERN: &str = #pattern;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] =
                &[::core::option::Option::None];

            #[inline]
            pub fn run_is_match(bytes: &[u8], from: usize) -> bool {
                #rt::matches_anchored_segmented_word(
                    bytes,
                    from,
                    #first_mask,
                    #separator,
                    (|character| #word) as fn(char) -> bool,
                )
            }

            #[inline]
            pub fn run_find_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                run_is_match(bytes, from).then_some((
                    0,
                    bytes.len(),
                    [::core::option::Option::None; NCAPS],
                ))
            }

            pub use run_find_from as run_captures_from;
            pub use run_find_from as run_from;

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                usize::from(run_is_match(bytes, 0))
            }
        }

        #rt::impl_regex!(@ltr_operations_count #type_ident, #module, str, true);
    }
}

pub(super) fn emit_class_segments(plan: &ClassSegmentsCount, opts: &EmitContext) -> TokenStream {
    let type_ident = Ident::new(&opts.type_name, Span::call_site());
    let module = Ident::new(
        &format!("__regexity_{}", opts.type_name.to_lowercase()),
        Span::call_site(),
    );
    let vis = &opts.visibility;
    let attrs = &opts.attributes;
    let rt = &opts.runtime_path;
    let emitter = Emitter::new(rt.clone(), Dir::Forward, 1);
    let class = emitter.class_test(&plan.class, &quote! { character });
    let separator = emitter.class_test(&plan.separator, &quote! { character });
    let mask = |class: &CharClass| {
        (0u8..=127).fold(0u128, |mask, byte| {
            mask | (u128::from(class.contains(byte as char)) << byte)
        })
    };
    let class_mask = Literal::u128_suffixed(mask(&plan.class));
    let separator_mask = Literal::u128_suffixed(mask(&plan.separator));
    let is_match = if plan.paired {
        let first = emit_class_start(&plan.class, opts);
        quote! { (#first)(bytes, from).is_some() }
    } else {
        quote! {
            #rt::contains_class_run(
                bytes,
                from,
                #class_mask,
                (|character| #class) as fn(char) -> bool,
            )
        }
    };
    let span = if plan.paired {
        paired_class_segment_span(plan, opts)
    } else {
        quote! {
            #rt::find_class_segments(
                bytes,
                from,
                #class_mask,
                #separator_mask,
                (|character| #class) as fn(char) -> bool,
                (|character| #separator) as fn(char) -> bool,
            )
        }
    };
    let count = if plan.paired {
        paired_class_segment_count(plan, opts)
    } else {
        quote! {
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #rt::count_class_segments(
                    bytes,
                    #class_mask,
                    #separator_mask,
                    (|character| #class) as fn(char) -> bool,
                    (|character| #separator) as fn(char) -> bool,
                )
            }
        }
    };
    let pattern = &opts.pattern;
    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(pattern));
    quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = 1;
            pub const NGROUPS: usize = 1;
            pub const MIN_LEN: usize = 1;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> =
                ::core::option::Option::Some(1);
            pub const PATTERN: &str = #pattern;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] =
                &[::core::option::Option::None];

            #[inline]
            pub fn run_is_match(bytes: &[u8], from: usize) -> bool {
                #is_match
            }

            #[inline]
            pub fn run_span_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize)> {
                #span
            }

            #[inline]
            pub fn run_find_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                run_span_from(bytes, from).map(|(start, end)| {
                    (start, end, [::core::option::Option::None; NCAPS])
                })
            }

            pub use run_find_from as run_captures_from;
            pub use run_find_from as run_from;

            #count
        }

        #rt::impl_regex!(@ltr_operations_count #type_ident, #module, str, true);
    }
}

pub(super) fn paired_class_segment_span(
    plan: &ClassSegmentsCount,
    opts: &EmitContext,
) -> TokenStream {
    let rt = &opts.runtime_path;
    let emitter = Emitter::new(rt.clone(), Dir::Forward, 1);
    let test = emitter.class_test(&plan.class, &quote! { character });
    let separator = emitter.class_test(&plan.separator, &quote! { character });
    let mask = (0u8..=127).fold(0u128, |mask, byte| {
        mask | (u128::from(plan.class.contains(char::from(byte))) << byte)
    });
    let mask = Literal::u128_suffixed(mask);
    let first = emit_class_start(&plan.class, opts);
    quote! {
        (|| {
            let find_run = |from| #rt::find_class_run(
                bytes,
                from,
                #mask,
                #mask,
                (|character| #test) as fn(char) -> bool,
                (|character| #test) as fn(char) -> bool,
            );
            let candidate = if bytes.len().saturating_sub(from) < 32 {
                from
            } else {
                (#first)(bytes, from)?
            };
            let (start, end) = find_run(candidate)?;
            if end < bytes.len() {
                let (character, width) = #rt::decode_char(bytes, end);
                if #separator {
                    let next = end + width;
                    if next < bytes.len() {
                        let (character, _) = #rt::decode_char(bytes, next);
                        if #test {
                            let (_, finish) = find_run(next)?;
                            return ::core::option::Option::Some((start, finish));
                        }
                    }
                }
            }
            ::core::option::Option::Some((start, end))
        })()
    }
}

pub(super) fn paired_class_segment_count(
    plan: &ClassSegmentsCount,
    opts: &EmitContext,
) -> TokenStream {
    let span = paired_class_segment_span(plan, opts);
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            let mut count = 0usize;
            let mut from = 0usize;
            while let ::core::option::Option::Some((_, end)) = #span {
                count += 1;
                from = end;
            }
            count
        }
    }
}

pub(super) fn lower_class_segments(
    plan: ClassSegmentsCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    if plan.require_bridge {
        return bridged_class_segment_count(&plan, cx);
    }
    if plan.paired {
        return paired_class_segment_count(&plan, cx.opts);
    }
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let class = em.class_test(&plan.class, &quote! { character });
    let separator = em.class_test(&plan.separator, &quote! { character });
    let class_mask = (0u8..=127).fold(0u128, |mask, byte| {
        mask | (u128::from(plan.class.contains(byte as char)) << byte)
    });
    let class_mask = Literal::u128_suffixed(class_mask);
    let separator_mask = (0u8..=127).fold(0u128, |mask, byte| {
        mask | (u128::from(plan.separator.contains(byte as char)) << byte)
    });
    let separator_mask = Literal::u128_suffixed(separator_mask);
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_class_segments(
                bytes,
                #class_mask,
                #separator_mask,
                (|character| #class) as fn(char) -> bool,
                (|character| #separator) as fn(char) -> bool,
            )
        }
    }
}

pub(super) fn bridged_class_segment_count(
    plan: &ClassSegmentsCount,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let separator = cx
        .emitter
        .class_test(&plan.separator, &quote! { character });
    let (ranges, include_high) =
        class_run_ranges(&plan.class).expect("bridged runs require an ASCII class");
    debug_assert!(!include_high);
    let ranges = ranges.iter().map(|(lo, hi)| quote! { (#lo, #hi) });
    let mask = (0u8..=127)
        .filter(|&byte| plan.class.contains(char::from(byte)))
        .fold(0u128, |mask, byte| mask | (1u128 << byte));
    let self_bridge = (0u8..=127).any(|byte| {
        plan.class.contains(char::from(byte)) && plan.separator.contains(char::from(byte))
    });
    let mask = Literal::u128_suffixed(mask);
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            static BRIDGED_CLASS: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
            static BRIDGED_FIRST: #rt::ByteClass = #rt::ByteClass::new(#mask, 0);
            let scanner = BRIDGED_CLASS
                .get_or_init(|| #rt::RangeScanner::new(&[#(#ranges),*], false));
            let mut count = 0usize;
            let mut from = 0usize;
            while let ::core::option::Option::Some(start) =
                BRIDGED_FIRST.find_where::<true, 1>(bytes, from, |start| {
                    bytes.get(start + 1).is_some_and(|&byte| byte >= 0x80)
                        || bytes.get(start + 2).is_some_and(|&byte| {
                            byte < 0x80 && (#mask >> byte) & 1 != 0
                        })
                })
            {
                let mut end = scanner.find_complement(bytes, start + 1).unwrap_or(bytes.len());
                let mut valid = #self_bridge && end - start >= 3;
                while end < bytes.len() {
                    let (character, width) = #rt::decode_char(bytes, end);
                    if !(#separator) {
                        break;
                    }
                    let next = end + width;
                    if !bytes.get(next).is_some_and(|&byte| {
                        byte < 0x80 && (#mask >> byte) & 1 != 0
                    }) {
                        break;
                    }
                    end = scanner.find_complement(bytes, next + 1).unwrap_or(bytes.len());
                    valid = true;
                }
                count += usize::from(valid);
                if end == bytes.len() {
                    break;
                }
                from = end + 1;
            }
            count
        }
    }
}

pub(super) fn lower_greedy_any_literal(
    plan: GreedyAnyLiteralCount,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    emit_greedy_any_literal_count(plan, cx.opts)
}

pub(super) fn lower_greedy_negated_range_alternation(
    plan: GreedyNegatedRangeAlternationCount,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let lo = Literal::u8_suffixed(plan.lo);
    let hi = Literal::u8_suffixed(plan.hi);
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_greedy_negated_ascii_range_or_range(bytes, #lo, #hi)
        }
    }
}

pub(super) fn lower_bounded_ascii_letter_context(
    plan: BoundedAsciiLetterContextCount,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let literal = Literal::byte_string(plan.literal.as_bytes());
    let gap_max = Literal::usize_unsuffixed(plan.gap_max as usize);
    let letters = Literal::usize_unsuffixed(plan.letters as usize);
    quote! {
        static BOUNDED_ASCII_CONTEXT_FINDER: #rt::OnceLock<#rt::Substring> =
            #rt::OnceLock::new();

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_bounded_ascii_letter_context(
                bytes,
                #literal,
                BOUNDED_ASCII_CONTEXT_FINDER.get_or_init(|| #rt::Substring::new(#literal)),
                #gap_max,
                #letters,
            )
        }
    }
}

pub(super) fn lower_end_class_literal(
    plan: EndClassLiteralCount,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let literal = Literal::byte_string(plan.literal.as_bytes());
    let literal_len = Literal::usize_unsuffixed(plan.literal.len());
    let unit_matches = cx
        .emitter
        .unit_test(&plan.unit, &quote! { bytes[literal_start - 1] as char });
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            let literal_start = bytes.len().saturating_sub(#literal_len);
            usize::from(
                literal_start > 0
                    && bytes.get(literal_start..) == ::core::option::Option::Some(#literal)
                    && #unit_matches
            )
        }
    }
}
