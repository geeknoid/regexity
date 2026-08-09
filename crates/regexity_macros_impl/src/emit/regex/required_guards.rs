//! Mandatory literal, class-lead, and contextual required-guard emitters.

use super::*;

pub(super) struct EarlyEmission {
    pub(super) tokens: TokenStream,
    pub(super) count: OperationPlan,
    /// The count families this route compared, and why each loser lost.
    pub(super) count_backends: BackendPortfolio,
    /// The size-band dispatch the count portfolio planned (P13).
    pub(super) count_dispatch: RegimeDispatch,
    /// The selected count family's lowering-specific work equation.
    pub(super) count_work: WorkEquation,
}

/// The most selective set of literals, at least two bytes each, such that
/// every match contains one of them.
///
/// With `utf8`, the literals may hold non-ASCII characters, which a `str`
/// haystack spells in UTF-8.
pub(in crate::emit) fn best_mandatory_literal_alternation(
    root: &Node,
    utf8: bool,
) -> Option<Vec<String>> {
    best_mandatory_literal_alternation_with_limit(root, utf8, 32)
}

pub(in crate::emit) fn best_mandatory_literal_alternation_with_limit(
    root: &Node,
    utf8: bool,
    max_literals: usize,
) -> Option<Vec<String>> {
    let mut alternatives = mandatory_literal_alternations(root);
    alternatives.extend(longest_mandatory_literal(root).map(|literal| vec![literal]));
    alternatives
        .into_iter()
        .filter(|literals| {
            literals.len() <= max_literals
                && literals
                    .iter()
                    .all(|literal| literal.len() >= 2 && (utf8 || literal.is_ascii()))
        })
        .min_by_key(|literals| {
            let mut first_bytes = literals
                .iter()
                .map(|literal| literal.as_bytes()[0])
                .collect::<Vec<_>>();
            first_bytes.sort_unstable();
            first_bytes.dedup();
            // Distinct first bytes use RangeScanner below; a single literal
            // or LiteralSet can instead filter on the literals' rare bytes.
            let density = if literals.len() > 1 && first_bytes.len() == literals.len() {
                first_bytes
                    .iter()
                    .map(|&byte| u32::from(byte_rank(byte)))
                    .sum::<u32>()
            } else {
                literals
                    .iter()
                    .map(|literal| rarest_byte_rank(literal.as_bytes()))
                    .sum::<u32>()
            };
            (
                density,
                std::cmp::Reverse(literals.iter().map(String::len).min().unwrap_or(0)),
            )
        })
}

/// The body of `pub fn <function>` declared directly in `mod <module>`.
pub(super) fn module_function_body(
    tokens: &TokenStream,
    module: &Ident,
    function: &str,
) -> Option<TokenStream> {
    let tokens = tokens.clone().into_iter().collect::<Vec<_>>();
    tokens.windows(3).find_map(|window| {
        let [
            TokenTree::Ident(mod_kw),
            TokenTree::Ident(name),
            TokenTree::Group(body),
        ] = window
        else {
            return None;
        };
        if mod_kw != "mod" || name != module {
            return None;
        }
        let body = body.stream().into_iter().collect::<Vec<_>>();
        let at = body.windows(3).position(|window| {
            matches!(
                window,
                [TokenTree::Ident(vis), TokenTree::Ident(fn_kw), TokenTree::Ident(name)]
                    if vis == "pub" && fn_kw == "fn" && name == function
            )
        })?;
        body[at..].iter().find_map(|tree| match tree {
            TokenTree::Group(group) if group.delimiter() == Delimiter::Brace => {
                Some(group.stream())
            }
            _ => None,
        })
    })
}

/// Whether `tokens` opens with exactly the token trees of `prefix`.
pub(super) fn starts_with_tokens(tokens: &TokenStream, prefix: &TokenStream) -> bool {
    let mut tokens = tokens.clone().into_iter();
    prefix.clone().into_iter().all(|expected| {
        tokens
            .next()
            .is_some_and(|tree| tree.to_string() == expected.to_string())
    })
}

pub(super) fn module_exports_function(
    tokens: &TokenStream,
    module: &Ident,
    function: &str,
) -> bool {
    let tokens = tokens.clone().into_iter().collect::<Vec<_>>();
    tokens.windows(3).any(|window| {
        let [
            TokenTree::Ident(mod_kw),
            TokenTree::Ident(name),
            TokenTree::Group(body),
        ] = window
        else {
            return false;
        };
        if mod_kw != "mod" || name != module {
            return false;
        }
        let body = body.stream().into_iter().collect::<Vec<_>>();
        body.windows(3).any(|window| {
            matches!(
                window,
                [TokenTree::Ident(vis), TokenTree::Ident(fn_kw), TokenTree::Ident(name)]
                    if vis == "pub" && fn_kw == "fn" && name == function
            )
        }) || body.windows(5).any(|window| {
            matches!(
                window,
                [
                    TokenTree::Ident(vis),
                    TokenTree::Ident(use_kw),
                    TokenTree::Ident(_),
                    TokenTree::Ident(as_kw),
                    TokenTree::Ident(name),
                ] if vis == "pub" && use_kw == "use" && as_kw == "as" && name == function
            )
        })
    })
}

/// Whether build-time `CharClass` membership equals the runtime test for every
/// character, so ranges enumerated at build time can bound a runtime scan.
pub(in crate::emit) fn class_membership_exact(cc: &CharClass) -> bool {
    cc.ops.iter().all(|(_, rhs)| class_membership_exact(rhs))
        && cc.items.iter().all(|item| match item {
            ClassItem::Builtin(
                Builtin::UnicodeCategory(name) | Builtin::NotUnicodeCategory(name),
            ) => {
                crate::unicode::categories::category_membership_exact(name)
                    || crate::char_class::boolean_property_method(name).is_some()
            }
            ClassItem::Builtin(Builtin::CaseFolded { .. }) => false,
            _ => true,
        })
}

#[expect(
    clippy::type_complexity,
    reason = "this private tuple bundles the dependent components of one generated plan or scanner"
)]
/// The byte ranges a scan over a `&str` haystack must stop at to reach every
/// member of the class with the exact `ranges`: its ASCII members exactly,
/// then a superset of the lead bytes of its other members.
///
/// ASCII and lead bytes are always character boundaries, so no stop splits a
/// character. The scanner classifies any number of ASCII ranges at a fixed
/// cost, so they stay exact and an ASCII stop is a member. Each lead-byte range
/// costs a compare per chunk; bridging a gap between two of them only adds
/// lead bytes of non-members, which the caller's decode rejects.
pub(in crate::emit) fn class_lead_ranges(
    ranges: &[(char, char)],
) -> Option<(Vec<(u8, u8)>, Vec<(u8, u8)>)> {
    const MAX_HIGH_RANGES: usize = 4;

    let lead = |c: char| {
        let mut buf = [0u8; 4];
        c.encode_utf8(&mut buf);
        buf[0]
    };
    let mut ascii: Vec<(u8, u8)> = Vec::new();
    let mut high: Vec<(u8, u8)> = Vec::new();
    for &(lo, hi) in ranges {
        if lo.is_ascii() {
            ascii.push((lo as u8, hi.min('\x7F') as u8));
        }
        if !hi.is_ascii() {
            high.push((lead(lo.max('\u{80}')), lead(hi)));
        }
    }
    let merge = |group: &mut Vec<(u8, u8)>| {
        group.sort_unstable();
        let mut merged: Vec<(u8, u8)> = Vec::with_capacity(group.len());
        for &(lo, hi) in group.iter() {
            match merged.last_mut() {
                Some(last) if u16::from(lo) <= u16::from(last.1) + 1 => last.1 = last.1.max(hi),
                _ => merged.push((lo, hi)),
            }
        }
        *group = merged;
    };
    merge(&mut ascii);
    merge(&mut high);
    while high.len() > MAX_HIGH_RANGES {
        let at = high
            .windows(2)
            .enumerate()
            .min_by_key(|(_, pair)| pair[1].0 - pair[0].1)
            .map(|(at, _)| at)?;
        high[at].1 = high[at + 1].1;
        high.remove(at + 1);
    }
    Some((ascii, high))
}

pub(super) fn whole_alternative_class_count(
    root: &Node,
    opts: &EmitContext,
) -> Option<TokenStream> {
    let Node::Alternate(branches) = root else {
        return None;
    };
    let mut standalone = None;
    let mut starts = 0u128;
    for branch in branches {
        match branch {
            Node::SingleLoop {
                unit: SingleUnit::Set(class),
                min: 1,
                max: INFINITE,
                kind: LoopKind::Greedy | LoopKind::Atomic,
            } if super::scan::class_ascii_membership_exact(class) => {
                if standalone.replace(branch).is_some() {
                    return None;
                }
            }
            Node::Concatenate(parts) => {
                let [Node::Multi(literal), ..] = parts.as_slice() else {
                    return None;
                };
                if !literal.is_ascii() || !(2..=8).contains(&literal.len()) {
                    return None;
                }
                starts |= 1u128 << literal.as_bytes()[0];
            }
            _ => return None,
        }
    }
    let (mask, _) = whole_ascii_class_match(standalone?)?;
    if mask == 0 || mask.count_ones() > 32 || starts & mask != 0 {
        return None;
    }
    let mut ranges = ascii_member_ranges(|byte| (mask >> byte) & 1 == 0);
    if let Some((_, high)) = ranges.last_mut()
        && *high == 127
    {
        *high = 255;
    } else {
        ranges.push((128, 255));
    }
    let ranges = ranges.iter().map(|&(low, high)| {
        let low = Literal::u8_suffixed(low);
        let high = Literal::u8_suffixed(high);
        quote! { (#low, #high) }
    });
    let rt = &opts.runtime_path;
    let mask = Literal::u128_suffixed(mask);
    let short_max = Literal::u64_unsuffixed(SHORT_BAND_MAX_LEN);
    Some(quote! {
        if bytes.len() > #short_max && bytes
            .first()
            .is_some_and(|&byte| byte < 0x80 && (#mask >> byte) & 1 != 0)
        {
            static WHOLE_CLASS_NONMEMBERS: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
            let nonmembers = WHOLE_CLASS_NONMEMBERS
                .get_or_init(|| #rt::RangeScanner::new(&[#(#ranges),*], false));
            if nonmembers.find(bytes, 0).is_none() {
                return 1;
            }
        }
    })
}

pub(super) fn required_alternative_prefix_probe(
    root: &Node,
    opts: &EmitContext,
) -> Option<(u128, TokenStream)> {
    if !opts.heuristics
        || opts.bytes
        || opts.right_to_left
        || opts.forced_backend.is_some()
        || opts.forced_operation.is_some()
        || has_match_start_reset(root)
    {
        return None;
    }
    let Node::Alternate(branches) = root else {
        return None;
    };
    if !(2..=8).contains(&branches.len()) {
        return None;
    }
    let mut standalone = 0u128;
    let mut starts = 0u128;
    let mut prefixes = Vec::new();
    for branch in branches {
        match branch {
            Node::SingleLoop {
                unit: SingleUnit::Set(class),
                min,
                ..
            } if *min > 0 && super::scan::class_ascii_membership_exact(class) => {
                for byte in 0..128u8 {
                    if class.contains(char::from(byte)) {
                        standalone |= 1u128 << byte;
                    }
                }
            }
            Node::Concatenate(parts) => {
                let [Node::Multi(literal), tail @ ..] = parts.as_slice() else {
                    return None;
                };
                if !literal.is_ascii() || !(2..=8).contains(&literal.len()) {
                    return None;
                }
                starts |= 1u128 << literal.as_bytes()[0];
                let length = Literal::usize_unsuffixed(literal.len());
                let after = if tail.iter().all(node_nullable) {
                    TokenStream::new()
                } else {
                    let classes = first_chars_sequence(tail)?;
                    if !classes
                        .iter()
                        .all(super::scan::class_ascii_membership_exact)
                    {
                        return None;
                    }
                    let mask = (0..128u8)
                        .filter(|&byte| {
                            classes.iter().any(|class| class.contains(char::from(byte)))
                        })
                        .fold(0u128, |mask, byte| mask | (1u128 << byte));
                    let mask = Literal::u128_suffixed(mask);
                    quote! {
                        && bytes.get(candidate + #length).is_some_and(|&byte| {
                            byte >= 0x80 || (#mask >> byte) & 1 != 0
                        })
                    }
                };
                let literal = Literal::byte_string(literal.as_bytes());
                prefixes.push(quote! {
                    (bytes.get(candidate..candidate + #length)
                        .is_some_and(|prefix| prefix == #literal) #after)
                });
            }
            _ => return None,
        }
    }
    if standalone == 0 || standalone.count_ones() > 32 || prefixes.is_empty() {
        return None;
    }
    starts |= standalone;
    let mut ranges = ascii_member_ranges(|byte| (starts >> byte) & 1 != 0);
    ranges.push((128, 255));
    let ranges = ranges.iter().map(|&(low, high)| {
        let low = Literal::u8_suffixed(low);
        let high = Literal::u8_suffixed(high);
        quote! { (#low, #high) }
    });
    let rt = &opts.runtime_path;
    let mask = Literal::u128_suffixed(standalone);
    Some((
        standalone,
        quote! {
            #[inline(never)]
            fn required_alternative_prefix_present(bytes: &[u8], from: usize) -> bool {
                static PREFIX_STARTS: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                let scanner = PREFIX_STARTS
                    .get_or_init(|| #rt::RangeScanner::new(&[#(#ranges),*], false));
                let mut next = scanner.find(bytes, from);
                while let ::core::option::Option::Some(candidate) = next {
                    let byte = bytes[candidate];
                    if byte >= 0x80 || (#mask >> byte) & 1 != 0 || #(#prefixes)||* {
                        return true;
                    }
                    next = scanner.find(bytes, candidate + 1);
                }
                false
            }
        },
    ))
}

/// A presence test for a required class over a `&str` haystack that visits
/// only candidate bytes instead of decoding every character.
///
/// A class of a few characters searches for their encodings. A wider class
/// scans for its ASCII members and the lead bytes of its other members,
/// then decodes only there: ASCII and lead bytes are always character
/// boundaries, so no candidate splits a character. `None` leaves the caller's
/// per-character loop in place.
pub(in crate::emit) fn emit_required_class_presence(
    em: &Emitter,
    class: &CharClass,
    root: &Node,
    opts: &EmitContext,
    from: &TokenStream,
    on_miss: &TokenStream,
    refine_prefixes: bool,
) -> Option<TokenStream> {
    const MAX_LITERALS: u32 = 4;

    let rt = &opts.runtime_path;
    if !class_membership_exact(class) {
        return None;
    }
    let ranges = crate::dfa::class_ranges(class);
    let members = ranges
        .iter()
        .map(|&(lo, hi)| u32::from(hi) - u32::from(lo) + 1)
        .fold(0u32, u32::saturating_add);
    if members == 0 {
        return None;
    }
    if members <= MAX_LITERALS {
        let literals: Vec<String> = ranges
            .iter()
            .flat_map(|&(lo, hi)| lo..=hi)
            .map(String::from)
            .collect();
        let guard =
            emit_contextual_required_literal_guard(root, opts, &literals, from, on_miss, true);
        return (!guard.is_empty()).then(|| quote! { { #guard } });
    }

    let (ascii, high) = class_lead_ranges(&ranges)?;
    let prefix_probe = (refine_prefixes && !high.is_empty())
        .then(|| required_alternative_prefix_probe(root, opts))
        .flatten();
    let refinement = |at: &TokenStream| {
        prefix_probe
            .as_ref()
            .map_or_else(TokenStream::new, |(mask, helper)| {
                let mask = Literal::u128_suffixed(*mask);
                let short_max = Literal::u64_unsuffixed(SHORT_BAND_MAX_LEN);
                quote! {
                    if bytes.len() <= #short_max
                        && (bytes[#at] >= 0x80 || (#mask >> bytes[#at]) & 1 == 0)
                    {
                        #helper
                        if !required_alternative_prefix_present(bytes, #from) {
                            #on_miss
                        }
                    }
                }
            })
    };
    let candidate_refinement = refinement(&quote! { candidate });
    let first_refinement = refinement(from);
    let first_refinement = (!first_refinement.is_empty()).then(|| {
        quote! {
            else { #first_refinement }
        }
    });
    // A wide class usually holds the first byte, which a mask test finds for
    // less than the scanner's vector setup.
    let ascii_mask = ascii
        .iter()
        .flat_map(|&(lo, hi)| lo..=hi)
        .fold(0u128, |mask, byte| mask | 1 << byte);
    let first_member = (ascii_mask != 0).then(|| {
        let mask = Literal::u128_suffixed(ascii_mask);
        quote! {
            bytes
                .get(#from)
                .is_some_and(|&byte| byte < 0x80 && (#mask >> byte) & 1 != 0) ||
        }
    });
    let scan_ranges = ascii.iter().chain(&high).map(|&(lo, hi)| {
        let lo = Literal::u8_suffixed(lo);
        let hi = Literal::u8_suffixed(hi);
        quote! { (#lo, #hi) }
    });
    let scanner = quote! {
        static REQUIRED_CLASS_LEADS: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
        let required_class_leads = REQUIRED_CLASS_LEADS
            .get_or_init(|| #rt::RangeScanner::new(&[#(#scan_ranges),*], false));
    };
    if high.is_empty() {
        return Some(quote! {
            if bytes.len().saturating_sub(#from) >= 128 && !(#first_member false) {
                #scanner
                if required_class_leads.find(bytes, #from).is_none() {
                    #on_miss
                }
            }
        });
    }
    let test = em.class_test(class, &quote! { ch });
    Some(quote! {
        if bytes.len().saturating_sub(#from) >= 128 && !(#first_member false) {
            #scanner
            let mut required_found = false;
            let mut required_next = required_class_leads.find(bytes, #from);
            while let ::core::option::Option::Some(candidate) = required_next {
                if bytes[candidate] < 0x80 {
                    #candidate_refinement
                    required_found = true;
                    break;
                }
                let (ch, width) = #rt::decode_char(bytes, candidate);
                if #test {
                    required_found = true;
                    break;
                }
                required_next = required_class_leads.find(bytes, candidate + width);
            }
            if !required_found {
                #on_miss
            }
        }
        #first_refinement
    })
}

/// Emit a required-literal guard without the 128-byte short-haystack skip.
///
/// Used before expensive NFA/PikeVM searches where even a short haystack's
/// literal rejection is orders of magnitude cheaper than entering the engine.
pub(in crate::emit) fn emit_required_literal_guard_unbounded(
    literals: &[String],
    rt: &TokenStream,
) -> TokenStream {
    emit_required_literal_guard_inner(
        literals,
        rt,
        &quote! { from },
        &quote! { return ::core::option::Option::None; },
        false,
    )
}

pub(in crate::emit) fn emit_required_class_suffix_guard(
    root: &Node,
    opts: &EmitContext,
) -> Option<TokenStream> {
    if !opts.heuristics
        || opts.bytes
        || opts.right_to_left
        || opts.forced_for(RegexOperation::Count).is_some()
    {
        return None;
    }
    let plan = boundary_class_suffix_plan(root, INFINITE)?;
    if plan.max != INFINITE || plan.class.contains(plan.suffix.as_bytes()[0] as char) {
        return None;
    }
    let rt = &opts.runtime_path;
    let emitter = Emitter::new(rt.clone(), Dir::Forward, 1);
    let first = Literal::u8_unsuffixed(plan.suffix.as_bytes()[0]);
    let suffix = Literal::byte_string(plan.suffix.as_bytes());
    let test = emitter.class_test(&plan.class, &quote! { ch });
    Some(quote! {
        #[inline(never)]
        fn class_suffix_possible(bytes: &[u8]) -> bool {
            let mut from = 0;
            while let ::core::option::Option::Some(at) =
                #rt::find_byte_set(bytes, from, &[#first])
            {
                if at > 0 && bytes[at..].starts_with(#suffix) {
                    let previous = #rt::prev_char_boundary(bytes, at);
                    let (ch, _) = #rt::decode_char(bytes, previous);
                    if #test {
                        return true;
                    }
                }
                from = at + 1;
            }
            false
        }
        if bytes.len() > 256 && !class_suffix_possible(bytes) {
            return 0;
        }
    })
}

pub(super) fn emit_repeated_unicode_prefix_class_guard(
    em: &Emitter,
    root: &Node,
    opts: &EmitContext,
) -> Option<TokenStream> {
    if !opts.heuristics
        || opts.semantic_profile.dialect != Dialect::Rust
        || opts.forced_backend.is_some()
        || opts.forced_operation.is_some()
        || opts.bytes
        || opts.right_to_left
        || has_match_start_reset(root)
        || requires_runtime_budget(root)
    {
        return None;
    }
    let mut node = root;
    while let Node::Capture { child, .. } | Node::Atomic(child) = node {
        node = child;
    }
    let Node::Concatenate(children) = node else {
        return None;
    };
    let Node::Loop { child, min, .. } = children.first()? else {
        return None;
    };
    let prefix = as_pure_literal_set(child)?;
    if *min == 0
        || prefix.case_insensitive
        || !(2..=32).contains(&prefix.sequence.original.len())
        || prefix
            .sequence
            .original
            .iter()
            .any(|literal| literal.is_empty() || literal.chars().any(|ch| ch.is_ascii()))
    {
        return None;
    }
    let (_, class) = required_character_classes(root)
        .into_iter()
        .filter(|class| {
            class_membership_exact(class)
                && !prefix
                    .sequence
                    .original
                    .iter()
                    .any(|literal| literal.chars().any(|ch| class.contains(ch)))
        })
        .filter_map(|class| {
            let (ascii, high) = class_lead_ranges(&crate::dfa::class_ranges(&class))?;
            let width = ascii
                .iter()
                .chain(&high)
                .map(|&(lo, hi)| usize::from(hi - lo) + 1)
                .sum::<usize>();
            (!high.is_empty() && width <= 32).then_some((width, class))
        })
        .min_by_key(|(width, _)| *width)?;
    let guard = emit_required_class_presence(
        em,
        &class,
        root,
        opts,
        &quote! { 0 },
        &quote! { return 0; },
        false,
    )?;
    let short_max = Literal::u64_unsuffixed(SHORT_BAND_MAX_LEN);
    Some(quote! {
        if bytes.len() <= #short_max {
            #guard
        }
    })
}

pub(super) fn emit_independent_prefix_count_guard(
    root: &Node,
    opts: &EmitContext,
) -> Option<TokenStream> {
    if !opts.heuristics
        || opts.forced_backend.is_some()
        || opts.forced_operation.is_some()
        || opts.bytes
        || opts.right_to_left
        || anchored_to_start(root)
        || has_match_start_reset(root)
        || requires_runtime_budget(root)
        || end_anchored_max_match_bytes(root, false).is_some()
        || !matches!(
            compute_start_opt(root, false),
            StartOpt::FirstSet(_) | StartOpt::ClassRun { .. } | StartOpt::CharClassRun { .. }
        )
    {
        return None;
    }
    let FirstSet::Required(Some(first)) = adjacent_required_set(root, Dir::Forward) else {
        return None;
    };
    let mask = ascii_class_mask(&first)?;
    if mask == 0 || mask.count_ones() > 32 {
        return None;
    }
    let literals = best_mandatory_literal_alternation(root, true)?;
    if literals
        .iter()
        .any(|literal| !literal.is_ascii() || literal.bytes().any(|byte| mask & (1 << byte) != 0))
    {
        return None;
    }
    let mut literal_heads = literals
        .iter()
        .filter_map(|literal| literal.bytes().find(u8::is_ascii_alphanumeric))
        .collect::<Vec<_>>();
    literal_heads.sort_unstable();
    literal_heads.dedup();
    if literal_heads.is_empty() {
        return None;
    }
    let literal_heads = literal_heads.into_iter().map(Literal::u8_suffixed);
    let rt = &opts.runtime_path;
    let mask = Literal::u128_suffixed(mask);
    Some(quote! {
        if bytes.len() > 256
            && bytes.first().is_some_and(|&byte| matches!(byte, #(#literal_heads)|*))
        {
            const COUNT_INDEPENDENT_PREFIX: #rt::ByteClass = #rt::ByteClass::new(#mask, 0);
            if COUNT_INDEPENDENT_PREFIX.find(bytes, 0).is_none() {
                return 0;
            }
        }
    })
}

pub(super) fn emit_sparse_prefix_count_guard(
    opts: &EmitContext,
    needles: &[u8],
    from: &TokenStream,
) -> Option<TokenStream> {
    if !opts.heuristics
        || opts.bytes
        || opts.right_to_left
        || opts.forced_backend.is_some()
        || opts.forced_operation.is_some()
        || !(2..=3).contains(&needles.len())
    {
        return None;
    }
    let program = opts.nfa()?;
    let masks = super::nfa::initial_prefix_byte_masks(program, 3);
    let [first, second, third] = masks.as_slice() else {
        return None;
    };
    let mut expected = [0u64; 4];
    for &byte in needles {
        expected[usize::from(byte / 64)] |= 1u64 << (byte % 64);
    }
    if *first != expected
        || second[..2] != third[..2]
        || [second, third]
            .iter()
            .any(|mask| mask.iter().map(|word| word.count_ones()).sum::<u32>() <= 3)
    {
        return None;
    }
    let (definitions, scan, max_len) = super::nfa::emit_initial_prefix_scan(
        program,
        &opts.runtime_path,
        &quote! { required_first },
        true,
        true,
    )?;
    let max_len = Literal::usize_unsuffixed(max_len);
    let rt = &opts.runtime_path;
    let needles = needles.iter().map(|byte| Literal::u8_suffixed(*byte));
    Some(quote! {
        let required_first = #rt::scan_to(bytes, #from, &[#(#needles),*]);
        if required_first == bytes.len() {
            return 0;
        }
        if bytes.len() > #max_len && required_first > #from {
            #definitions
            if (#scan).is_none() {
                return 0;
            }
        }
    })
}

pub(super) fn emit_short_prefix_count_guard(
    root: &Node,
    opts: &EmitContext,
) -> Option<(TokenStream, bool)> {
    if !opts.heuristics
        || opts.forced_backend.is_some()
        || opts.forced_operation.is_some()
        || opts.right_to_left
    {
        return None;
    }
    match compute_start_opt(root, opts.bytes) {
        StartOpt::Literal(literal)
            if literal_needle(opts.bytes, &literal.iter().collect::<String>()).len() == 1 => {}
        StartOpt::FirstSet(_) | StartOpt::ClassRun { .. } | StartOpt::CharClassRun { .. } => {}
        _ => return None,
    }
    if required_literals(root)
        .iter()
        .any(|literal| literal.len() >= 3)
    {
        return None;
    }
    let program = opts.nfa()?;
    let bounded_end = end_anchored_max_match_bytes(root, opts.bytes);
    let scan_floor = bounded_end.map_or_else(
        || quote! { 0usize },
        |max_match| {
            let max_match = Literal::usize_unsuffixed(max_match);
            if opts.bytes {
                quote! { bytes.len().saturating_sub(#max_match) }
            } else {
                quote! {{
                    let mut floor = bytes.len().saturating_sub(#max_match);
                    while floor > 0 && bytes[floor] & 0xC0 == 0x80 {
                        floor -= 1;
                    }
                    floor
                }}
            }
        },
    );
    let scan_start_ident = if bounded_end.is_some() {
        quote! { _prefix_scan_floor }
    } else {
        quote! { 0 }
    };
    let (definitions, scan, max_len) = super::nfa::emit_initial_prefix_scan(
        program,
        &opts.runtime_path,
        &scan_start_ident,
        true,
        true,
    )?;
    let prefix_masks = super::nfa::initial_prefix_byte_masks(program, 2);
    // When the first byte is a single exact byte and the second byte accepts
    // over half of ASCII (e.g. `\W | \d`), the generic `ByteClass::find_where`
    // prefix guard rejects almost nothing while scanning the whole haystack.
    if max_len != usize::MAX
        && prefix_masks.len() >= 2
        && (prefix_masks[0][0].count_ones() + prefix_masks[0][1].count_ones()) == 1
        && prefix_masks[0][2] == 0
        && prefix_masks[0][3] == 0
        && (prefix_masks[1][0].count_ones() + prefix_masks[1][1].count_ones()) > 64
    {
        return None;
    }
    // A wide first-byte class with multiple conditional third-byte lookahead
    // rules pays two SIMD scans plus multi-predicate closure work on short
    // haystacks where a forward DFA already finishes cheaply.
    if opts.dfa.is_some()
        && max_len != usize::MAX
        && prefix_masks.len() == 2
        && (prefix_masks[0][0].count_ones() + prefix_masks[0][1].count_ones()) > 16
        && super::nfa::conditional_third_byte_masks(program).len() >= 2
    {
        return None;
    }
    let early = prefix_masks
        .iter()
        .all(|mask| mask.iter().map(|word| word.count_ones()).sum::<u32>() <= 3);
    let selective_two_byte = prefix_masks.len() == 2
        && prefix_masks[0][2] == 0
        && prefix_masks[0][3] == 0
        && prefix_masks[1][2] == 0
        && prefix_masks[1][3] == 0
        && (prefix_masks[0][0].count_ones() + prefix_masks[0][1].count_ones()) <= 2
        && (prefix_masks[1][0].count_ones() + prefix_masks[1][1].count_ones()) <= 8;
    let floor_binding = bounded_end.map(|_| {
        quote! { let _prefix_scan_floor = #scan_floor; }
    });
    let guard = if selective_two_byte || max_len == usize::MAX {
        quote! {
            let _prefix_count_start = {
                #floor_binding
                #definitions
                let ::core::option::Option::Some(start) = (#scan) else {
                    return 0;
                };
                start
            };
        }
    } else {
        let short_max = Literal::usize_unsuffixed(max_len);
        quote! {
            let _prefix_count_start = {
                #floor_binding
                if bytes.len().saturating_sub(#scan_start_ident) <= #short_max {
                    #definitions
                    let ::core::option::Option::Some(start) = (#scan) else {
                        return 0;
                    };
                    start
                } else {
                    #scan_start_ident
                }
            };
        }
    };
    Some((guard, early))
}

pub(in crate::emit) fn emit_long_alternative_prefix_count_guard(
    root: &Node,
    opts: &EmitContext,
) -> TokenStream {
    if !opts.heuristics
        || opts.bytes
        || opts.forced_backend.is_some()
        || opts.forced_operation.is_some()
        || opts.right_to_left
        || anchored_to_start(root)
        || anchored_to_line(root)
        || end_anchor_kind(root).is_some()
    {
        return TokenStream::new();
    }
    let Some((prefixes, false)) = repeated_alternation_prefixes(root) else {
        return TokenStream::new();
    };
    if prefixes.iter().any(|prefix| prefix.len() != 2) {
        return TokenStream::new();
    }
    let first = Literal::u8_unsuffixed(prefixes[0].as_bytes()[0]);
    let mut second = prefixes
        .iter()
        .map(|prefix| prefix.as_bytes()[1])
        .collect::<Vec<_>>();
    second.sort_unstable();
    second.dedup();
    let second = second.into_iter().map(Literal::u8_unsuffixed);
    let rt = &opts.runtime_path;
    quote! {
        if bytes.len() > 256 {
            #[inline(never)]
            fn alternative_prefix_present(bytes: &[u8]) -> bool {
                static ALTERNATIVE_PREFIX_FIRST: #rt::OnceLock<#rt::RangeScanner> =
                    #rt::OnceLock::new();
                static ALTERNATIVE_PREFIX_SECOND: #rt::OnceLock<#rt::RangeScanner> =
                    #rt::OnceLock::new();
                let first = ALTERNATIVE_PREFIX_FIRST
                    .get_or_init(|| #rt::RangeScanner::new(&[(#first, #first)], false));
                let second = ALTERNATIVE_PREFIX_SECOND
                    .get_or_init(|| #rt::RangeScanner::new(&[#((#second, #second)),*], false));
                first.find_pair(second, bytes, 0).is_some()
            }
            if !alternative_prefix_present(bytes) {
                return 0;
            }
        }
    }
}

/// The largest required literal set that the guard anchors on rare bytes.
pub(super) const MAX_ANCHORED_LITERALS: usize = 8;

pub(super) fn emit_whole_ascii_count_guard(root: &Node, rt: &TokenStream) -> TokenStream {
    if let Some((mask, min, allow_trailing_newline)) = exact_whole_ascii_class_match(root) {
        let mask = Literal::u128_suffixed(mask);
        let min = Literal::usize_unsuffixed(min);
        let reject_ascii = if allow_trailing_newline {
            quote! {
                if bytes[pos] < 0x80 && !(pos + 1 == bytes.len() && bytes[pos] == b'\n') {
                    return 0;
                }
            }
        } else {
            quote! {
                if bytes[pos] < 0x80 {
                    return 0;
                }
            }
        };
        return quote! {
            const OUTSIDE_ASCII_CLASS: #rt::ByteClass =
                #rt::ByteClass::new(!#mask, u128::MAX);
            match OUTSIDE_ASCII_CLASS.find(bytes, 0) {
                ::core::option::Option::None => return usize::from(bytes.len() >= #min),
                ::core::option::Option::Some(pos) => {
                    #reject_ascii
                }
            }
        };
    }
    let Some((mask, min)) = whole_ascii_class_match(root) else {
        return TokenStream::new();
    };
    let mask = Literal::u128_suffixed(mask);
    let min = Literal::usize_unsuffixed(min);
    quote! {
        const OUTSIDE_ASCII_CLASS: #rt::ByteClass =
            #rt::ByteClass::new(!#mask, u128::MAX);
        if bytes.len() >= #min && OUTSIDE_ASCII_CLASS.find(bytes, 0).is_none() {
            return 1;
        }
    }
}

pub(super) fn emit_short_overlong_word_run_guard(root: &Node, opts: &EmitContext) -> TokenStream {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    if !opts.heuristics
        || opts.bytes
        || opts.right_to_left
        || opts.forced_backend.is_some()
        || opts.forced_operation.is_some()
        || opts.semantic_profile.dialect != Dialect::Rust
    {
        return TokenStream::new();
    }
    let Node::Concatenate(children) = peel(root) else {
        return TokenStream::new();
    };
    let [before, body, after] = children.as_slice() else {
        return TokenStream::new();
    };
    let word_boundary = |node| {
        matches!(
            peel(node),
            Node::Boundary(BoundaryKind::Boundary | BoundaryKind::EcmaBoundary)
        )
    };
    let Node::SingleLoop { unit, min, max, .. } = peel(body) else {
        return TokenStream::new();
    };
    if !word_boundary(before) || !word_boundary(after) || *min < 16 || *max >= 256 {
        return TokenStream::new();
    }
    let class = unit_to_class(unit);
    if !super::scan::class_ascii_membership_exact(&class) {
        return TokenStream::new();
    }
    let mask = (0..128u8)
        .filter(|&byte| class.contains(char::from(byte)))
        .fold(0u128, |mask, byte| mask | (1 << byte));
    let word_mask = (0..128u8)
        .filter(|byte| byte.is_ascii_alphanumeric() || *byte == b'_')
        .fold(0u128, |mask, byte| mask | (1 << byte));
    if mask == 0 || mask & !word_mask != 0 {
        return TokenStream::new();
    }
    let rt = &opts.runtime_path;
    let mask = Literal::u128_suffixed(mask);
    let minimum = Literal::usize_unsuffixed(*max as usize + 1);
    quote! {
        if (#minimum..=256).contains(&bytes.len()) {
            const WORD_RUN: #rt::ByteClass = #rt::ByteClass::new(#mask, 0);
            #[inline(never)]
            fn overlong_word_run(bytes: &[u8]) -> bool {
                WORD_RUN.run_end(bytes, 0, bytes.len()) == bytes.len()
            }
            // A proper substring of one ASCII word cannot have both word boundaries.
            if WORD_RUN.contains(bytes[0]) && overlong_word_run(bytes) {
                return 0;
            }
        }
    }
}

pub(in crate::emit) fn contextual_literal_edges(
    root: &Node,
    needle: &[u8],
) -> Option<(FirstSet, FirstSet)> {
    match root {
        Node::Capture { child, .. } | Node::Atomic(child) => {
            contextual_literal_edges(child, needle)
        }
        Node::Loop { child, min, .. } if *min > 0 => contextual_literal_edges(child, needle),
        Node::Concatenate(children) => {
            for (index, child) in children.iter().enumerate() {
                let exact = pure_literal(child)
                    .is_some_and(|(literal, folded)| !folded && literal.as_bytes() == needle);
                let repeated = matches!(
                    child,
                    Node::SingleLoop {
                        unit: SingleUnit::One(character),
                        min,
                        ..
                    } if *min > 0 && character.to_string().as_bytes() == needle
                );
                if exact || repeated {
                    let before = conservative_adjacent_set_nodes(&children[..index], Dir::Backward);
                    // The first and last copies of a repeated literal need not coincide.
                    let after = if repeated && !exact {
                        FirstSet::Unknown
                    } else {
                        conservative_adjacent_set_nodes(&children[index + 1..], Dir::Forward)
                    };
                    if matches!(before, FirstSet::Required(Some(_)))
                        || matches!(after, FirstSet::Required(Some(_)))
                    {
                        return Some((before, after));
                    }
                }
                if let Some(context) = contextual_literal_edges(child, needle) {
                    return Some(context);
                }
            }
            None
        }
        _ => None,
    }
}

pub(in crate::emit) fn contextual_folded_literal_edges(
    root: &Node,
    needle: &str,
) -> Option<(FirstSet, FirstSet)> {
    match root {
        Node::Capture { child, .. } | Node::Atomic(child) => {
            contextual_folded_literal_edges(child, needle)
        }
        Node::Loop { child, min, .. } if *min > 0 => contextual_folded_literal_edges(child, needle),
        Node::Concatenate(children) => {
            for (index, child) in children.iter().enumerate() {
                let mut text = String::new();
                let mut folded = false;
                for (offset, piece) in children[index..].iter().enumerate() {
                    let Some((literal, case_insensitive)) = pure_literal(piece) else {
                        break;
                    };
                    text.push_str(&literal);
                    folded |= case_insensitive;
                    if text.len() > needle.len() {
                        break;
                    }
                    if folded && text.eq_ignore_ascii_case(needle) {
                        let before =
                            conservative_adjacent_set_nodes(&children[..index], Dir::Backward);
                        let after = conservative_adjacent_set_nodes(
                            &children[index + offset + 1..],
                            Dir::Forward,
                        );
                        if index > 0
                            && crate::reduce::min_length(&children[index - 1]) > 0
                            && matches!(before, FirstSet::Required(Some(_)))
                        {
                            return Some((before, after));
                        }
                    }
                }
                if let Some(context) = contextual_folded_literal_edges(child, needle) {
                    return Some(context);
                }
            }
            None
        }
        _ => None,
    }
}

pub(in crate::emit) fn ascii_folded_record_prefix_separator(
    root: &Node,
    needle: &str,
) -> Option<CharClass> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn ascii_literal(node: &Node) -> bool {
        match peel(node) {
            Node::Empty => true,
            Node::One(character) => character.is_ascii(),
            Node::Multi(text) => text.is_ascii(),
            Node::Set(class) => super::scan::class_matches_no_non_ascii(class),
            Node::Concatenate(children) => children.iter().all(ascii_literal),
            _ => false,
        }
    }

    fn unbounded(node: &Node) -> bool {
        match peel(node) {
            Node::SingleLoop { max, .. } => *max == INFINITE,
            Node::Loop { child, max, .. } => *max == INFINITE || unbounded(child),
            Node::Concatenate(children) | Node::Alternate(children) => {
                children.iter().any(unbounded)
            }
            _ => false,
        }
    }

    let Node::Concatenate(children) = peel(root) else {
        return None;
    };
    if needle.len() < 4 {
        return None;
    }
    let mut prefix = String::new();
    let mut folded = false;
    for (index, child) in children.iter().enumerate() {
        let (literal, case_insensitive) = pure_literal(child)?;
        if !ascii_literal(child) {
            return None;
        }
        prefix.push_str(&literal);
        folded |= case_insensitive;
        if prefix.len() < needle.len() {
            continue;
        }
        if !folded || !prefix.eq_ignore_ascii_case(needle) {
            return None;
        }
        let separator = children.get(index + 1)?;
        let Node::SingleLoop { unit, min, .. } = peel(separator) else {
            return None;
        };
        let class = unit_to_class(unit);
        if *min == 0 || !super::scan::class_ascii_membership_exact(&class) {
            return None;
        }
        let members: Vec<_> = (0..128u8)
            .filter(|&byte| class.contains(char::from(byte)))
            .collect();
        return (!members.is_empty()
            && members.len() <= 32
            && members
                .iter()
                .all(|byte| !byte.is_ascii_alphanumeric() && *byte != b'_')
            && children[index + 2..].iter().any(unbounded))
        .then_some(class);
    }
    None
}

pub(super) fn emit_short_delimited_field_guard(
    children: &[Node],
    required: &str,
    rt: &TokenStream,
    from: &TokenStream,
    on_miss: &TokenStream,
) -> Option<TokenStream> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    for parts in children.windows(3) {
        let Node::SingleLoop {
            unit: SingleUnit::Notone(delimiter),
            min: 1,
            max: INFINITE,
            ..
        } = peel(&parts[1])
        else {
            continue;
        };
        if !delimiter.is_ascii() {
            continue;
        }
        let Some((left, false)) = pure_literal(peel(&parts[0])) else {
            continue;
        };
        let Some((right, false)) = pure_literal(peel(&parts[2])) else {
            continue;
        };
        if left.len() < 8
            || right.len() < 3
            || !left.is_ascii()
            || !right.is_ascii()
            || !left.ends_with(*delimiter)
            || !right.starts_with(*delimiter)
            || !(left.contains(required) || right.contains(required))
        {
            continue;
        }
        let minimum = Literal::usize_unsuffixed(left.len() + 1);
        let left_length = Literal::usize_unsuffixed(left.len());
        let left = Literal::byte_string(left.as_bytes());
        let right = Literal::byte_string(right.as_bytes());
        let delimiter = Literal::u8_suffixed(*delimiter as u8);
        return Some(quote! {
            {
                static REQUIRED_FIELD_SUFFIX: #rt::OnceLock<#rt::Substring> =
                    #rt::OnceLock::new();
                let suffix = REQUIRED_FIELD_SUFFIX
                    .get_or_init(|| #rt::Substring::new_count_prefix(#right));
                let clause_floor: usize = #from;
                let mut clause_from = clause_floor.saturating_add(#minimum);
                let mut clause_found = false;
                while let ::core::option::Option::Some(right_start) =
                    suffix.find(bytes, clause_from)
                {
                    if let ::core::option::Option::Some(previous) =
                        bytes[clause_floor..right_start]
                            .iter()
                            .rposition(|&byte| byte == #delimiter)
                    {
                        let field_start = clause_floor + previous + 1;
                        if field_start < right_start
                            && field_start - clause_floor >= #left_length
                            && bytes[field_start - #left_length..field_start] == *#left
                        {
                            clause_found = true;
                            break;
                        }
                    }
                    clause_from = right_start + 1;
                }
                if !clause_found {
                    #on_miss
                }
            }
        });
    }
    None
}

pub(super) fn selective_context_class(edge: &FirstSet) -> Option<(u128, bool)> {
    let FirstSet::Required(Some(class)) = edge else {
        return None;
    };
    if !super::scan::class_ascii_membership_exact(class) {
        return None;
    }
    let mask = (0..128u8)
        .filter(|&byte| class.contains(char::from(byte)))
        .fold(0u128, |mask, byte| mask | (1 << byte));
    if mask.count_ones() > 72 {
        return None;
    }
    Some((mask, !super::scan::class_matches_no_non_ascii(class)))
}

pub(super) fn short_ascii_class_predecessor(
    root: &Node,
    required: &CharClass,
) -> Option<(u128, usize)> {
    fn peel(mut node: &Node) -> &Node {
        while let Node::Capture { child, .. } | Node::Atomic(child) = node {
            node = child;
        }
        node
    }

    fn ascii_mask(class: &CharClass) -> Option<u128> {
        let (mask, high) = selective_context_class(&FirstSet::Required(Some(class.clone())))?;
        (!high && mask != 0).then_some(mask)
    }

    fn visit(root: &Node, required: u128, remaining: &mut usize) -> Option<(u128, usize)> {
        if *remaining == 0 {
            return None;
        }
        *remaining -= 1;
        let Node::Concatenate(children) = peel(root) else {
            return None;
        };
        for pair in children.windows(2) {
            let Node::SingleLoop { unit, min, .. } = peel(&pair[0]) else {
                continue;
            };
            if !(2..=4).contains(min) {
                continue;
            }
            let Some(previous) = ascii_mask(&unit_to_class(unit)) else {
                continue;
            };
            let next = match peel(&pair[1]) {
                Node::Set(class) => Some(class.clone()),
                Node::One(ch) => Some(CharClass::single(*ch)),
                Node::SingleLoop { unit, min, .. } if *min > 0 => Some(unit_to_class(unit)),
                _ => None,
            };
            if next.as_ref().and_then(ascii_mask) == Some(required) && previous & required == 0 {
                return Some((previous, *min as usize));
            }
        }
        children
            .iter()
            .find_map(|child| visit(child, required, remaining))
    }

    let Node::Concatenate(children) = peel(root) else {
        return None;
    };
    let word_boundary = |node: &Node| {
        matches!(
            peel(node),
            Node::Boundary(BoundaryKind::Boundary | BoundaryKind::EcmaBoundary)
        )
    };
    if !children.first().is_some_and(word_boundary) || !children.last().is_some_and(word_boundary) {
        return None;
    }
    visit(root, ascii_mask(required)?, &mut 64)
}

pub(super) fn emit_contextual_required_literal_guard(
    root: &Node,
    opts: &EmitContext,
    literals: &[String],
    from: &TokenStream,
    on_miss: &TokenStream,
    short_context_only: bool,
) -> TokenStream {
    emit_contextual_required_literal_guard_inner(
        root,
        opts,
        literals,
        from,
        on_miss,
        short_context_only,
        true,
    )
}

pub(super) fn emit_contextual_required_literal_guard_without_standard(
    root: &Node,
    opts: &EmitContext,
    literals: &[String],
    from: &TokenStream,
    on_miss: &TokenStream,
    short_context_only: bool,
) -> TokenStream {
    emit_contextual_required_literal_guard_inner(
        root,
        opts,
        literals,
        from,
        on_miss,
        short_context_only,
        false,
    )
}

fn emit_contextual_required_literal_guard_inner(
    root: &Node,
    opts: &EmitContext,
    literals: &[String],
    from: &TokenStream,
    on_miss: &TokenStream,
    short_context_only: bool,
    include_standard: bool,
) -> TokenStream {
    let rt = &opts.runtime_path;
    let standard = if include_standard {
        emit_required_literal_guard_with(literals, rt, from, on_miss)
    } else {
        TokenStream::new()
    };
    if opts.right_to_left
        || !opts.heuristics
        || has_match_start_reset(root)
        || literals.len() > 32
        || (opts.bytes && literals.iter().any(|literal| !literal.is_ascii()))
    {
        return standard;
    }
    let mut node = root;
    while let Node::Capture { child, .. } | Node::Atomic(child) = node {
        node = child;
    }
    let children = match node {
        Node::Concatenate(children) => children.as_slice(),
        _ => &[],
    };
    if short_context_only
        && let [required] = literals
        && let Some(clause) =
            emit_short_delimited_field_guard(children, required, rt, from, on_miss)
    {
        let short_max = Literal::u64_unsuffixed(SHORT_BAND_MAX_LEN);
        return quote! {
            if bytes.len() <= #short_max {
                if bytes.len().saturating_sub(#from) >= 128 {
                    #clause
                }
            } else {
                #standard
            }
        };
    }
    let condition = |edge: FirstSet, before: bool| {
        let (mask, high) = selective_context_class(&edge)?;
        let literal_mask = Literal::u128_suffixed(mask);
        let byte = if before {
            quote! { start.checked_sub(1).filter(|&at| at >= #from).and_then(|at| bytes.get(at)) }
        } else {
            quote! { bytes.get(end) }
        };
        Some((
            quote! {
                #byte.is_some_and(|&byte| {
                    if byte < 0x80 {
                        (#literal_mask >> byte) & 1 != 0
                    } else {
                        #high
                    }
                })
            },
            mask,
            high,
        ))
    };
    let mut contexts = Vec::new();
    for (index, child) in children.iter().enumerate() {
        let Some(set) = as_pure_literal_set(child) else {
            continue;
        };
        if set.case_insensitive
            || set.sequence.original.len() != literals.len()
            || !set
                .sequence
                .original
                .iter()
                .all(|literal| literals.contains(literal))
        {
            continue;
        }
        let mut following = children.get(index + 1);
        while let Some(Node::Capture { child, .. } | Node::Atomic(child)) = following {
            following = Some(child.as_ref());
        }
        let repeated_after = matches!(following, Some(Node::SingleLoop { min, .. }) if *min >= 2);
        contexts.push((
            literals.to_vec(),
            conservative_adjacent_set_nodes(&children[..index], Dir::Backward),
            conservative_adjacent_set_nodes(&children[index + 1..], Dir::Forward),
            true,
            repeated_after,
        ));
    }
    if let [literal] = literals
        && let Some(context) = contextual_literal_edges(root, literal.as_bytes())
    {
        contexts.push((literals.to_vec(), context.0, context.1, true, false));
    }
    for literal in required_literals(root)
        .into_iter()
        .filter(|literal| {
            (1..=16).contains(&literal.len())
                && literal.is_ascii()
                && !literals.contains(literal)
                && !(literal.len() == 1 && literal.as_bytes()[0].is_ascii_whitespace())
        })
        .take(MAX_ANCHORED_LITERALS)
    {
        if let Some((before, after)) = contextual_literal_edges(root, literal.as_bytes()) {
            let proves_required = literals
                .iter()
                .any(|required| literal.contains(required.as_str()));
            contexts.push((vec![literal], before, after, proves_required, false));
        }
    }
    let mut contexts = contexts
        .into_iter()
        .filter_map(
            |(literals, before, after, proves_required, repeated_after)| {
                let before = condition(before, true);
                let after = condition(after, false);
                (before.is_some() || after.is_some()).then_some((
                    literals,
                    before,
                    after,
                    proves_required,
                    repeated_after,
                ))
            },
        )
        .collect::<Vec<_>>();
    let prefer_complete_numeric = short_context_only
        && !opts.bytes
        && opts.forced_backend.is_none()
        && opts.forced_operation.is_none()
        && literals.len() == 1
        && literals.first().is_some_and(|literal| {
            (4..=16).contains(&literal.len())
                && literal.is_ascii()
                && literal.as_bytes()[0].is_ascii_punctuation()
        });
    contexts.sort_by_key(|(candidates, before, after, proves_required, _)| {
        let complete_numeric = prefer_complete_numeric
            && *proves_required
            && candidates.as_slice() == literals
            && before.is_none()
            && after
                .as_ref()
                .is_some_and(|(_, mask, high)| *mask == (0x03ff_u128 << b'0') && !*high);
        (!complete_numeric, before.is_none())
    });
    if let Some((context_literals, before, after, proves_required, repeated_after)) =
        contexts.into_iter().next()
    {
        let long_context = if short_context_only
            && opts.semantic_profile.dialect == Dialect::Rust
            && !opts.bytes
            && opts.forced_backend.is_none()
            && opts.forced_operation.is_none()
            && (1..=4).contains(&context_literals.len())
            && context_literals
                .iter()
                .all(|literal| literal.len() == 2 && literal.is_ascii())
        {
            let whitespace = b" \t\n\r\x0b\x0c"
                .iter()
                .fold(0u128, |mask, &byte| mask | (1 << byte));
            let first = context_literals
                .iter()
                .fold(0u128, |mask, literal| mask | (1 << literal.as_bytes()[0]));
            let second = context_literals
                .iter()
                .fold(0u128, |mask, literal| mask | (1 << literal.as_bytes()[1]));
            if let (Some((before, before_mask, true)), Some((after, after_mask, true))) =
                (&before, &after)
                && *before_mask != 0
                && *after_mask != 0
                && before_mask & !whitespace == 0
                && after_mask & !whitespace == 0
            {
                (first.count_ones() <= 3).then(|| {
                    let first = Literal::u128_suffixed(first);
                    let second = Literal::u128_suffixed(second);
                    let raw: Vec<_> = context_literals
                        .iter()
                        .map(|literal| Literal::byte_string(literal.as_bytes()))
                        .collect();
                    quote! {
                        if bytes.get(#from).is_some_and(|&byte| byte >= 0x80) {
                            const LONG_CONTEXT_FIRST: #rt::ByteClass =
                                #rt::ByteClass::new(#first, 0);
                            const LONG_CONTEXT_SECOND: #rt::ByteClass =
                                #rt::ByteClass::new(#second, 0);
                            if LONG_CONTEXT_FIRST.find_adjacent_where(
                                &LONG_CONTEXT_SECOND, bytes, #from, |start| {
                                    let end = start + 2;
                                    (#before) && (#after)
                                        && bytes.get(start..end).is_some_and(|candidate| {
                                            [#(#raw as &[u8]),*].contains(&candidate)
                                        })
                                },
                            ).is_none() {
                                #on_miss
                            }
                        }
                    }
                })
            } else if repeated_after
                && context_literals.len() >= 2
                && context_literals
                    .iter()
                    .all(|literal| literal.bytes().all(|byte| byte.is_ascii_digit()))
                && first.count_ones() <= 3
                && second.count_ones() <= 3
                && let Some((after, after_mask, _)) = &after
                && *after_mask == (0x03ff_u128 << b'0')
            {
                let firsts: Vec<_> = (0..128u8)
                    .filter(|&byte| (first >> byte) & 1 != 0)
                    .map(Literal::u8_suffixed)
                    .collect();
                let ranges = |mask: u128| {
                    ascii_member_ranges(|byte| (mask >> byte) & 1 != 0)
                        .into_iter()
                        .map(|(low, high)| {
                            let low = Literal::u8_suffixed(low);
                            let high = Literal::u8_suffixed(high);
                            quote! { (#low, #high) }
                        })
                        .collect::<Vec<_>>()
                };
                let first_ranges = ranges(first);
                let second_ranges = ranges(second);
                // Two scalar matches require two bytes from this projection.
                Some(quote! {
                    let numeric_context_present = if let Some(mut at) =
                        #rt::find_byte_set(bytes, #from, &[#(#firsts),*])
                    {
                        static LONG_NUMERIC_CONTEXT_FIRST: #rt::OnceLock<#rt::RangeScanner> =
                            #rt::OnceLock::new();
                        static LONG_NUMERIC_CONTEXT_SECOND: #rt::OnceLock<#rt::RangeScanner> =
                            #rt::OnceLock::new();
                        let first = LONG_NUMERIC_CONTEXT_FIRST
                            .get_or_init(|| #rt::RangeScanner::new(&[#(#first_ranges),*], false));
                        let second = LONG_NUMERIC_CONTEXT_SECOND
                            .get_or_init(|| #rt::RangeScanner::new(&[#(#second_ranges),*], false));
                        let mut found = false;
                        while let Some(start) = first.find_pair_sparse(
                            second, bytes, at, |bytes: &[u8], at: usize| {
                                #rt::find_byte_set(bytes, at, &[#(#firsts),*])
                            },
                        ) {
                            let end = start + 2;
                            if (#after) && {
                                let end = end + 1;
                                #after
                            } {
                                found = true;
                                break;
                            }
                            at = start + 1;
                        }
                        found
                    } else {
                        false
                    };
                    if !numeric_context_present {
                        #on_miss
                    }
                })
            } else {
                None
            }
        } else if short_context_only
            && opts.semantic_profile.dialect == Dialect::Rust
            && !opts.bytes
            && opts.forced_backend.is_none()
            && opts.forced_operation.is_none()
            && let [literal] = context_literals.as_slice()
            && ((matches!(
                children.first(),
                Some(Node::Boundary(
                    BoundaryKind::Boundary | BoundaryKind::EcmaBoundary
                ))
            ) && matches!(
                children.last(),
                Some(Node::Boundary(
                    BoundaryKind::Boundary | BoundaryKind::EcmaBoundary
                ))
            )) || (children.len() == 2
                && matches!(
                    &children[1],
                    Node::SingleLoop { min, max, .. } if min == max && *min > 0
                )
                && as_pure_literal_set(&children[0]).is_some_and(|set| {
                    !set.case_insensitive
                        && set.sequence.original.len() == 1
                        && set.sequence.original.first() == Some(literal)
                })))
            && (4..=16).contains(&literal.len())
            && literal.is_ascii()
            && literal.as_bytes()[..literal.len() - 1]
                .iter()
                .all(u8::is_ascii_alphanumeric)
            && literal.as_bytes()[literal.len() - 1].is_ascii_punctuation()
            && after
                .as_ref()
                .is_some_and(|(_, mask, high)| !high && *mask != 0)
        {
            let first = Literal::u8_suffixed(literal.as_bytes()[0]);
            let stop = Literal::u8_suffixed(literal.as_bytes()[literal.len() - 1]);
            Some(quote! {
                if bytes.get(#from) == ::core::option::Option::Some(&#first)
                    && #rt::scan_to(bytes, #from, &[#stop]) == bytes.len()
                {
                    #on_miss
                }
            })
        } else {
            None
        };
        let tight_context = context_literals.len() == 1
            && context_literals[0].len() >= 4
            && (before
                .as_ref()
                .is_some_and(|(_, mask, _)| mask.count_ones() <= 16)
                || after
                    .as_ref()
                    .is_some_and(|(_, mask, _)| mask.count_ones() <= 16));
        let single_long_context = context_literals.len() == 1 && context_literals[0].len() >= 6;
        let short_context_min = Literal::usize_unsuffixed(if tight_context {
            32
        } else if single_long_context {
            64
        } else {
            128
        });
        let long_context_after = if short_context_only
            && long_context.is_none()
            && let [single] = context_literals.as_slice()
            && single.is_ascii()
            && single.len() >= 2
        {
            let single_len = Literal::usize_unsuffixed(single.len());
            let after_guard = after.as_ref().and_then(|(_, mask, high)| {
                (*mask != 0 && mask.count_ones() <= 16).then(|| {
                    let mask = Literal::u128_suffixed(*mask);
                    let upper = Literal::u128_suffixed(if *high { u128::MAX } else { 0 });
                    quote! {
                        {
                            const LONG_AFTER_CLASS: #rt::ByteClass =
                                #rt::ByteClass::new(#mask, #upper);
                            if LONG_AFTER_CLASS.find(bytes, #from + #single_len).is_none() {
                                #on_miss
                            }
                        }
                    }
                })
            });
            let before_guard = before.as_ref().and_then(|(_, mask, high)| {
                (*mask != 0 && mask.count_ones() <= 16).then(|| {
                    let mask = Literal::u128_suffixed(*mask);
                    let upper = Literal::u128_suffixed(if *high { u128::MAX } else { 0 });
                    quote! {
                        {
                            const LONG_BEFORE_CLASS: #rt::ByteClass =
                                #rt::ByteClass::new(#mask, #upper);
                            if LONG_BEFORE_CLASS
                                .find(bytes, (#from as usize).saturating_sub(1))
                                .is_none_or(|at| at + #single_len >= bytes.len())
                            {
                                #on_miss
                            }
                        }
                    }
                })
            });
            quote! {
                #after_guard
                #before_guard
            }
        } else {
            TokenStream::new()
        };
        let zero_init_short_contextual = if short_context_only
            && let [single] = context_literals.as_slice()
            && single.is_ascii()
            && single.len() >= 2
        {
            let (probe, offset) = short_literal_probe(single.as_bytes());
            let probe = Literal::u8_suffixed(probe);
            let offset = Literal::usize_unsuffixed(offset);
            let lit = Literal::byte_string(single.as_bytes());
            let (req_prev, prev_mask, prev_high) = match before {
                Some((_, mask, high)) => (true, mask, high),
                None => (false, u128::MAX, true),
            };
            let (req_next, next_mask, next_high) = match after {
                Some((_, mask, high)) => (true, mask, high),
                None => (false, u128::MAX, true),
            };
            let prev_mask = Literal::u128_suffixed(prev_mask);
            let next_mask = Literal::u128_suffixed(next_mask);
            Some(quote! {
                if !#rt::contains_short_literal_probe_edges(
                    bytes,
                    #from,
                    #lit,
                    #probe,
                    #offset,
                    #req_prev,
                    #prev_mask,
                    #prev_high,
                    #req_next,
                    #next_mask,
                    #next_high,
                ) {
                    #on_miss
                }
            })
        } else {
            None
        };
        let short_max = Literal::u64_unsuffixed(SHORT_BAND_MAX_LEN);
        let standard_after = (short_context_only && !proves_required).then(|| standard.clone());
        let contextual = if let Some(short_probe) = zero_init_short_contextual {
            short_probe
        } else {
            let confirm = match (before, after) {
                (Some((before, mask, high)), None) => {
                    let firsts = context_literals
                        .iter()
                        .filter_map(|literal| literal.as_bytes().first().copied())
                        .filter(u8::is_ascii)
                        .fold(0u128, |mask, byte| mask | (1u128 << byte));
                    if firsts.count_ones() >= 4 {
                        let mask = Literal::u128_suffixed(mask);
                        let high = Literal::u128_suffixed(if high { u128::MAX } else { 0 });
                        quote! {
                            .contains_after(bytes, #from, {
                                static CONTEXT_PREVIOUS: #rt::ByteClass =
                                    #rt::ByteClass::new(#mask, #high);
                                &CONTEXT_PREVIOUS
                            })
                        }
                    } else {
                        quote! { .contains_start_where(bytes, #from, |start| #before) }
                    }
                }
                (before, after) => {
                    let conditions: Vec<_> = before
                        .into_iter()
                        .chain(after)
                        .map(|(test, _, _)| test)
                        .collect();
                    if let Some(width) =
                        context_literals.first().map(String::len).filter(|&width| {
                            context_literals
                                .iter()
                                .all(|literal| literal.len() == width)
                        })
                    {
                        let width = Literal::usize_unsuffixed(width);
                        quote! {
                            .contains_start_where(bytes, #from, |start| {
                                let end = start + #width;
                                #((#conditions))&&*
                            })
                        }
                    } else {
                        quote! { .contains_where(bytes, #from, |start, end| #((#conditions))&&*) }
                    }
                }
            };
            let raw = context_literals
                .iter()
                .map(|literal| Literal::byte_string(literal.as_bytes()));
            quote! {
                static CONTEXT_LITERALS: #rt::OnceLock<#rt::RequiredLiterals> =
                    #rt::OnceLock::new();
                if !CONTEXT_LITERALS
                    .get_or_init(|| #rt::RequiredLiterals::new_for_confirmation(&[#(#raw as &[u8]),*]))
                    #confirm
                {
                    #on_miss
                }
            }
        };
        return if short_context_only {
            quote! {
                if bytes.len() <= #short_max {
                    if bytes.len().saturating_sub(#from) >= #short_context_min {
                        #contextual
                    }
                    #standard_after
                } else {
                    #long_context
                    #standard
                    #long_context_after
                }
            }
        } else {
            quote! {
                #standard
                if bytes.len().saturating_sub(#from) >= #short_context_min {
                    #contextual
                }
            }
        };
    }
    standard
}

fn short_literal_probe(needle: &[u8]) -> (u8, usize) {
    let rank = |byte: u8| -> (u8, u16) {
        let synthetic = matches!(byte, b'a' | b'b' | b'0' | b'1' | b'_' | b'-' | b' ' | b'\n');
        (u8::from(synthetic), byte_rank(byte))
    };
    needle
        .iter()
        .enumerate()
        .min_by_key(|&(offset, &byte)| (rank(byte), offset))
        .map_or((0, 0), |(offset, &byte)| (byte, offset))
}

pub(super) fn emit_required_literal_guard_with(
    literals: &[String],
    rt: &TokenStream,
    from: &TokenStream,
    on_miss: &TokenStream,
) -> TokenStream {
    emit_required_literal_guard_inner(literals, rt, from, on_miss, true)
}

fn emit_required_literal_guard_inner(
    literals: &[String],
    rt: &TokenStream,
    from: &TokenStream,
    on_miss: &TokenStream,
    gate_short: bool,
) -> TokenStream {
    if let [literal] = literals {
        if gate_short && literal.len() >= 4 && literal.len() < 12 && literal.is_ascii() {
            let (probe, offset) = short_literal_probe(literal.as_bytes());
            let probe = Literal::u8_suffixed(probe);
            let offset = Literal::usize_unsuffixed(offset);
            let literal = Literal::byte_string(literal.as_bytes());
            return quote! {
                if bytes.len().saturating_sub(#from) >= 128 {
                    static REQUIRED_LITERAL: #rt::OnceLock<#rt::Substring> = #rt::OnceLock::new();
                    if !REQUIRED_LITERAL
                        .get_or_init(|| #rt::Substring::new_count_prefix(#literal))
                        .contains(bytes, #from)
                    {
                        #on_miss
                    }
                } else if bytes.len().saturating_sub(#from) >= 32
                    && !#rt::contains_short_literal_probe(
                        bytes,
                        #from,
                        #literal,
                        #probe,
                        #offset,
                    )
                {
                    #on_miss
                }
            };
        }
        let len_gate = (gate_short && literal.len() < 12).then(|| {
            quote! { bytes.len().saturating_sub(#from) >= 128 && }
        });
        let literal = Literal::byte_string(literal.as_bytes());
        return quote! {
            static REQUIRED_LITERAL: #rt::OnceLock<#rt::Substring> = #rt::OnceLock::new();
            if #len_gate !REQUIRED_LITERAL
                .get_or_init(|| #rt::Substring::new_count_prefix(#literal))
                .contains(bytes, #from)
            {
                #on_miss
            }
        };
    }

    if literals.iter().any(String::is_empty) {
        return TokenStream::new();
    }

    // A small set anchors each literal on its rarest byte rather than its
    // first, which a common opener such as a space would turn into a stop at
    // nearly every position. Literals sharing a first byte anchor the same
    // way, and a byte they all hold anchors them together when it is cheap.
    if literals.len() <= MAX_ANCHORED_LITERALS {
        let short_pair_check = (literals.len() == 2
            && literals.iter().all(|literal| {
                literal.len() >= 2
                    && literal
                        .bytes()
                        .any(|byte| byte_rank(byte) <= byte_rank(b':'))
            }))
        .then(|| {
            let check_one = |literal: &str| {
                let (rare_offset, rare_byte) = literal
                    .bytes()
                    .enumerate()
                    .min_by_key(|&(index, byte)| (byte_rank(byte), index))
                    .expect("literal has length >= 2");
                let lit_bytes = Literal::byte_string(literal.as_bytes());
                let lit_len = Literal::usize_unsuffixed(literal.len());
                let rare_byte = Literal::u8_suffixed(rare_byte);
                let rare_offset = Literal::usize_unsuffixed(rare_offset);
                quote! {
                    if !required_short_found {
                        let mut at = #from;
                        while at + #lit_len <= bytes.len() {
                            let ::core::option::Option::Some(hit) =
                                #rt::find_byte_set(bytes, at + #rare_offset, &[#rare_byte])
                            else {
                                break;
                            };
                            let cand = hit - #rare_offset;
                            if bytes[cand..].starts_with(#lit_bytes) {
                                required_short_found = true;
                                break;
                            }
                            at = cand + 1;
                        }
                    }
                }
            };
            let c0 = check_one(&literals[0]);
            let c1 = check_one(&literals[1]);
            quote! {
                let mut required_short_found = false;
                #c0
                #c1
                if !required_short_found {
                    #on_miss
                }
            }
        });
        let literals = literals
            .iter()
            .map(|literal| Literal::byte_string(literal.as_bytes()));
        if let Some(short_check) = short_pair_check {
            return quote! {
                if bytes.len().saturating_sub(#from) < 128 {
                    #short_check
                } else {
                    static REQUIRED_LITERALS: #rt::OnceLock<#rt::RequiredLiterals> =
                        #rt::OnceLock::new();
                    if !REQUIRED_LITERALS
                        .get_or_init(|| #rt::RequiredLiterals::new(&[#(#literals as &[u8]),*]))
                        .contains(bytes, #from)
                    {
                        #on_miss
                    }
                }
            };
        }
        let len_gate = gate_short.then(|| {
            quote! { bytes.len().saturating_sub(#from) >= 128 && }
        });
        return quote! {
            static REQUIRED_LITERALS: #rt::OnceLock<#rt::RequiredLiterals> =
                #rt::OnceLock::new();
            if #len_gate !REQUIRED_LITERALS
                .get_or_init(|| #rt::RequiredLiterals::new(&[#(#literals as &[u8]),*]))
                .contains(bytes, #from)
            {
                #on_miss
            }
        };
    }

    let mut first_bytes = Vec::with_capacity(literals.len());
    for literal in literals {
        let first = literal.as_bytes()[0];
        if first_bytes.contains(&first) {
            // A set search can stall on false candidates, so a byte every
            // literal holds first rejects text without it at memchr speed.
            let shared = literals.split_first().and_then(|(head, rest)| {
                head.bytes()
                    .filter(|byte| rest.iter().all(|literal| literal.as_bytes().contains(byte)))
                    .min_by_key(|&byte| (byte_rank(byte), byte))
            });
            let shared = shared.map(|byte| {
                let byte = Literal::u8_suffixed(byte);
                quote! {
                    if !#rt::contains_byte(bytes, #from, #byte) {
                        #on_miss
                    }
                }
            });
            let literals = literals.iter().map(|literal| Literal::string(literal));
            return quote! {
                #shared
                if bytes.len().saturating_sub(#from) >= 128 {
                    static REQUIRED_LITERAL_ALTERNATION: #rt::OnceLock<#rt::LiteralSet> =
                        #rt::OnceLock::new();
                    if REQUIRED_LITERAL_ALTERNATION
                        .get_or_init(|| #rt::LiteralSet::new(&[#(#literals),*], false))
                        .find(bytes, #from)
                        .is_none()
                    {
                        #on_miss
                    }
                }
            };
        }
        first_bytes.push(first);
    }

    let ranges = first_bytes.iter().map(|byte| {
        let byte = Literal::u8_unsuffixed(*byte);
        quote! { (#byte, #byte) }
    });
    let literals = literals
        .iter()
        .map(|literal| Literal::byte_string(literal.as_bytes()));
    quote! {
        if bytes.len().saturating_sub(#from) >= 128 {
            static REQUIRED_LITERAL_FIRST_BYTES: #rt::OnceLock<#rt::RangeScanner> =
                #rt::OnceLock::new();
            let required_literal_first_bytes = REQUIRED_LITERAL_FIRST_BYTES.get_or_init(|| {
                #rt::RangeScanner::new(&[#(#ranges),*], false)
            });
            let mut required_at = #from;
            let mut required_found = false;
            while let ::core::option::Option::Some(candidate) =
                required_literal_first_bytes.find(bytes, required_at)
            {
                let tail = &bytes[candidate..];
                if #(
                    tail.starts_with(#literals)
                )||* {
                    required_found = true;
                    break;
                }
                required_at = candidate + 1;
            }
            if !required_found {
                #on_miss
            }
        }
    }
}

/// Pair every count family's owned lowering descriptor with the plan spec it
/// is compared under, so the two travel together into the portfolio and
/// cannot be matched up wrongly at the offer site.
macro_rules! attach_count_plans {
    ($($spec:expr => [$($name:ident),+ $(,)?]),+ $(,)?) => {
        $(
            $(
                let $name = ($spec, $name);
            )+
        )+
    };
}

/// Offer every named family to the count portfolio, in order.
///
/// The order is the tie-break rank (P7): it is the order the emitter's
/// former first-present chain tried these families in, which is what makes
/// the portfolio's answer identical wherever their costs tie and lets a
/// genuinely cheaper family overtake an earlier one wherever they do not.
macro_rules! offer_count_plans {
    ($portfolio:expr; $($name:ident),+ $(,)?) => {
        $(
            $portfolio.offer_optional_deferred($name.0, $name.1);
        )+
    };
}
