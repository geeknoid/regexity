//! Emitting a compiled DFA as a matcher.
//!
//! The tier's tables are built in [`crate::dfa`]; this turns them into the
//! module a generated matcher expects, with the same `run_from` signature every
//! other shape produces so that `impl_regex!` does not need to know which
//! engine it is wrapping.
//!
//! # The tables are data, and a proc macro's output is tokens
//!
//! The date pattern this tier exists for determinizes to 3.7 million transition
//! entries. Emitting those as integer literals would send millions of
//! tokens across the proc-macro bridge to be re-parsed one at a time by rustc,
//! which is a compile-time cost of the same shape as the run-time cost the tier
//! is here to remove.
//!
//! So the tables go out as **byte-string literals** -- one token each -- and a
//! `const fn` in the runtime turns them back into arrays during constant
//! evaluation. What lands in rodata is the same array either way; what changes
//! is that the compiler front end never sees the elements individually.
//!
//! Little-endian is chosen and decoded explicitly rather than reinterpreted, so
//! the emitted matcher is not tied to the endianness of the machine that
//! compiled it.

use core::cell::Cell;
use std::collections::BTreeSet;

use proc_macro2::{Ident, Literal, Span, TokenStream};
use quote::quote;

use super::analysis::{
    anchored_to_start, first_chars, fixed_byte_width, literal_needle, node_nullable,
    required_ascii_bytes, required_byte_successors, required_character_classes, required_literals,
    unit_to_class,
};
use super::count::acceleration::CountAcceleration;
use super::emitter::has_match_start_reset;
use super::emitter::{Dir, Emitter};
use super::generated_attr::{default_derives, default_doc, describe_pattern, generated_code_attr};
use super::heuristics::{
    ascii_member_ranges, firstset_utf8_lead_bytes, firstset_utf8_needles, single_class_ascii_bytes,
};
use super::plan::SHORT_BAND_MAX_LEN;
use super::regex::{
    EmitContext, RegexImplShape, anchored_prefix_count_probe, ascii_folded_record_prefix_separator,
    best_mandatory_folded_literal_set, capture_names_array, contextual_folded_literal_edges,
    contextual_literal_edges, emit_anchored_ascii_validator_if_applicable, emit_push_type,
    emit_regex_impl,
};
use super::scan::{class_ascii_membership_exact, class_matches_no_non_ascii, class_run_ranges};
use super::{RANK_SCALE, byte_rank};
use crate::ast::{AnchorKind, INFINITE, LoopKind, Node, SingleUnit};
use crate::char_class::{CharClass, case_variants};
use crate::dfa::{CompiledDfa, Dfa};
use crate::dialect::Dialect;
use crate::reduce::FirstSet;
use core::array;
use core::cmp::Reverse;
use regexity_core::dfa::{DFA_DEAD, DFA_MATCH_FLAG, DFA_SPECIAL_FLAG, DFA_STATE_MASK};

#[cfg(test)]
#[path = "tests/dfa_transitions.rs"]
mod tests;

pub(super) fn finite_start_bytes(root: &Node, opts: &EmitContext) -> Option<Vec<u8>> {
    if node_nullable(root) {
        return None;
    }
    let classes = first_chars(root)?;
    let utf8_needles = if opts.bytes {
        None
    } else {
        firstset_utf8_needles(&classes)
    };
    let mut bytes = Vec::new();
    if let Some(needles) = utf8_needles {
        // A UTF-8 lead byte is a character boundary; the DFA verifies the rest.
        bytes.extend(needles.iter().map(|needle| needle.as_bytes()[0]));
    } else if !opts.bytes
        && let Some(leads) = firstset_utf8_lead_bytes(&classes, 4)
    {
        bytes = leads;
    } else {
        for class in classes {
            let mut members = single_class_ascii_bytes(&Node::Set(class), 4)?;
            bytes.append(&mut members);
            bytes.sort_unstable();
            bytes.dedup();
            if bytes.len() > 4 {
                return None;
            }
        }
    }
    bytes.sort_unstable();
    bytes.dedup();
    if bytes.is_empty() || bytes.len() > 4 {
        return None;
    }
    Some(bytes)
}

pub(super) fn position_independent(root: &Node, allow_commits: bool) -> bool {
    match root {
        Node::Empty
        | Node::Nothing
        | Node::One(_)
        | Node::Notone(_)
        | Node::Set(_)
        | Node::Multi(_) => true,
        Node::SingleLoop { kind, .. } => allow_commits || *kind != LoopKind::Atomic,
        Node::Atomic(child) => allow_commits && position_independent(child, allow_commits),
        Node::Loop { child, kind, .. } => {
            (allow_commits || *kind != LoopKind::Atomic)
                && position_independent(child, allow_commits)
        }
        Node::Capture { child, .. } => position_independent(child, allow_commits),
        Node::Concatenate(children) | Node::Alternate(children) => children
            .iter()
            .all(|child| position_independent(child, allow_commits)),
        _ => false,
    }
}

pub(super) fn count_search_root(root: &Node) -> &Node {
    let mut unwrapped = root;
    while let Node::Capture { child, .. } = unwrapped {
        unwrapped = child;
    }
    let Node::Concatenate(children) = unwrapped else {
        return root;
    };
    let [prefix, suffix, rest @ ..] = children.as_slice() else {
        return root;
    };
    let mut prefix = prefix;
    while let Node::Capture { child, .. } = prefix {
        prefix = child;
    }
    let Node::SingleLoop { unit, min: 0, .. } = prefix else {
        return root;
    };
    if !position_independent(suffix, true)
        || rest.iter().any(|child| !position_independent(child, true))
        || node_nullable(suffix)
    {
        return root;
    }
    let Some(first) = first_chars(suffix) else {
        return root;
    };
    let prefix_class = unit_to_class(unit);
    if !first.is_empty()
        && first
            .iter()
            .all(|class| crate::reduce::classes_disjoint(&prefix_class, class))
    {
        // Count publishes no start. The nullable prefix cannot cross any
        // suffix start, so searching from that suffix preserves preferred ends.
        suffix
    } else {
        root
    }
}

pub(super) fn emit_search_limit(
    root: &Node,
    opts: &EmitContext,
    absent: TokenStream,
) -> Option<TokenStream> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }
    fn last_byte(root: &Node) -> Option<u8> {
        match peel(root) {
            Node::One(character) if character.is_ascii() => Some(*character as u8),
            Node::Multi(literal) => literal.as_bytes().last().copied().filter(u8::is_ascii),
            Node::Concatenate(children) => children.last().and_then(last_byte),
            _ => None,
        }
    }
    fn ending_class_slice(children: &[Node]) -> Option<CharClass> {
        let last = children.last()?;
        if let Some(class) = ending_class(last) {
            return Some(class);
        }
        // An optional tail (`(?:\.\d+)?`) still guarantees the same ending
        // class when both its body and the preceding slice end in that class.
        let optional_body = match peel(last) {
            Node::Loop { child, min: 0, .. } => Some(child.as_ref()),
            Node::Alternate(branches) if branches.len() == 2 => {
                match (peel(&branches[0]), peel(&branches[1])) {
                    (Node::Empty, other) | (other, Node::Empty) => Some(other),
                    _ => None,
                }
            }
            _ => None,
        };
        if let Some(body) = optional_body
            && children.len() >= 2
        {
            let tail_class = ending_class(body)?;
            let prev_class = ending_class_slice(&children[..children.len() - 1])?;
            if tail_class == prev_class {
                return Some(tail_class);
            }
        }
        None
    }
    fn ending_class(node: &Node) -> Option<CharClass> {
        match peel(node) {
            Node::Set(class) => Some(class.clone()),
            Node::SingleLoop {
                unit: SingleUnit::Set(class),
                min,
                ..
            } if *min >= 1 => Some(class.clone()),
            Node::Loop { child, min, .. } if *min >= 1 => ending_class(child),
            Node::Concatenate(children) => ending_class_slice(children),
            _ => None,
        }
    }
    fn preceding_class(root: &Node) -> Option<CharClass> {
        let Node::Concatenate(children) = peel(root) else {
            return None;
        };
        if children.len() < 2 {
            return None;
        }
        let last = peel(children.last()?);
        let single_byte_tail = matches!(last, Node::One(c) if c.is_ascii())
            || matches!(last, Node::Multi(s) if s.len() == 1 && s.is_ascii());
        if !single_byte_tail {
            return None;
        }
        ending_class_slice(&children[..children.len() - 1])
    }
    if !position_independent(root, false) {
        return None;
    }
    let last_byte_val = last_byte(root)?;
    let byte = Literal::u8_suffixed(last_byte_val);
    let rt = &opts.runtime_path;
    let prev_guard = if opts.heuristics
        && !opts.bytes
        && let Some(prev_class) = preceding_class(root)
        && super::regex::class_membership_exact(&prev_class)
        && !prev_class.contains(last_byte_val as char)
    {
        let ascii_mask = (0u8..0x80)
            .filter(|&b| prev_class.contains(b as char))
            .fold(0u128, |mask, b| mask | (1u128 << b));
        let ascii_count = ascii_mask.count_ones();
        if (1..=16).contains(&ascii_count) {
            let mask_lit = Literal::u128_suffixed(ascii_mask);
            let has_non_ascii = !super::scan::class_matches_no_non_ascii(&prev_class);
            let non_ascii_branch = if has_non_ascii {
                let emitter = Emitter::new(rt.clone(), Dir::Forward, 1);
                let test = emitter.class_test(&prev_class, &quote! { ch });
                quote! {
                    let previous = #rt::prev_char_boundary(bytes, at);
                    let (ch, _) = #rt::decode_char(bytes, previous);
                    if #test {
                        return true;
                    }
                }
            } else {
                TokenStream::new()
            };
            let trailing_body = if has_non_ascii {
                quote! {
                    const SCANNER: #rt::ClassProbeScanner = #rt::ClassProbeScanner::new(
                        [(1, #byte), (1, #byte)],
                        0,
                        #mask_lit,
                        true,
                        ::core::option::Option::None,
                    );
                    let mut from = 0;
                    while let ::core::option::Option::Some(start) = SCANNER.find(bytes, from) {
                        if bytes[start] < 0x80 {
                            return true;
                        }
                        let at = start + 1;
                        #non_ascii_branch
                        from = at;
                    }
                    false
                }
            } else {
                quote! {
                    const SCANNER: #rt::ClassProbeScanner = #rt::ClassProbeScanner::new(
                        [(1, #byte), (1, #byte)],
                        0,
                        #mask_lit,
                        false,
                        ::core::option::Option::None,
                    );
                    SCANNER.find(bytes, 0).is_some()
                }
            };
            quote! {
                if bytes.len() > 256 {
                    #[inline(never)]
                    fn trailing_class_present(bytes: &[u8]) -> bool {
                        #trailing_body
                    }
                    if !trailing_class_present(bytes) {
                        #absent
                    }
                }
            }
        } else {
            TokenStream::new()
        }
    } else {
        TokenStream::new()
    };
    Some(quote! {
        let ::core::option::Option::Some(last) = #rt::last_byte_from(bytes, 0, #byte) else {
            #absent
        };
        // No assertion observes the omitted tail, and no match can end there.
        let bytes = &bytes[..=last];
        #prev_guard
    })
}

/// Skip impossible initial positions without changing the automaton's walk.
pub(super) fn emit_start_search(
    root: &Node,
    opts: &EmitContext,
    search: TokenStream,
    absent: TokenStream,
) -> TokenStream {
    let Some(bytes) = finite_start_bytes(root, opts) else {
        return search;
    };
    let members: Vec<_> = bytes.into_iter().map(Literal::u8_suffixed).collect();
    let rt = &opts.runtime_path;
    if anchored_to_start(root) {
        return quote! {
            if bytes.get(from).is_some_and(|&byte| matches!(byte, #(#members)|*)) {
                #search
            } else {
                #absent
            }
        };
    }
    let scan = if members.len() == 4 {
        quote!(#rt::FixedByteSetScanner::new([#(#members),*]).find(bytes, from))
    } else {
        quote!(#rt::find_byte_set(bytes, from, &[#(#members),*]))
    };
    quote! {
        {
            let candidate = if bytes.get(from).is_some_and(|&byte| matches!(byte, #(#members)|*)) {
                ::core::option::Option::Some(from)
            } else {
                #scan
            };
            match candidate {
                ::core::option::Option::Some(from) => #search,
                ::core::option::Option::None => #absent,
            }
        }
    }
}

/// Recover an exact-width span without walking the reverse automaton.
pub(super) fn emit_span_search(
    root: &Node,
    opts: &EmitContext,
    forward_end: TokenStream,
    reverse: TokenStream,
    terminator: TokenStream,
) -> TokenStream {
    let rt = &opts.runtime_path;
    let Some(width) = fixed_byte_width(root, opts.bytes) else {
        return quote! {
            match #forward_end(bytes, from, #terminator) {
                #rt::DfaOutcome::Found(end) => {
                    match #rt::helpers::find_start(&#reverse, bytes, end, from, #terminator) {
                        #rt::DfaOutcome::Found(start) => #rt::DfaSpanOutcome::Found(start, end),
                        #rt::DfaOutcome::NoMatch => #rt::DfaSpanOutcome::NoMatch,
                        #rt::DfaOutcome::Quit => #rt::DfaSpanOutcome::Quit,
                    }
                }
                #rt::DfaOutcome::NoMatch => #rt::DfaSpanOutcome::NoMatch,
                #rt::DfaOutcome::Quit => #rt::DfaSpanOutcome::Quit,
            }
        };
    };
    let width = Literal::usize_unsuffixed(width as usize);
    quote! {
        match #forward_end(bytes, from, #terminator) {
            #rt::DfaOutcome::Found(end) => {
                // Exact encoded width makes the start unique even when the
                // forward automaton merged several alternative paths.
                debug_assert!(end.saturating_sub(from) >= #width);
                #rt::DfaSpanOutcome::Found(end - #width, end)
            }
            #rt::DfaOutcome::NoMatch => #rt::DfaSpanOutcome::NoMatch,
            #rt::DfaOutcome::Quit => #rt::DfaSpanOutcome::Quit,
        }
    }
}

/// Where a matcher's DFA tables come from.
///
/// A matcher normally carries its own; a batch member may instead borrow one
/// copy that a sibling module owns, which is the only reason this is not simply
/// implied by [`EmitContext::dfa`]. Passing it beside the context rather than
/// inside it keeps every existing construction site untouched, and keeps the
/// decision where it is made -- in the batch -- rather than in a field every
/// single-pattern builder would have to fill in.
pub(crate) enum DfaTableSource<'a> {
    /// Emit the tables into the matcher's own module, which is what a lone
    /// `regex!` does and what every non-batch path passes.
    Inline,
    /// Import them from a sibling module of the matcher's own, which owns the
    /// single copy. `used` records whether the matcher took the offer: a
    /// pattern whose tables lose to an earlier strategy emits none at all, and
    /// the batch has to know that before it claims a saving or keeps a shared
    /// module alive for nobody.
    Shared {
        /// The sibling module holding `TERMINATOR`, `f_tables` and `r_tables`.
        module: &'a Ident,
        /// Set when the tables were actually imported.
        used: &'a Cell<bool>,
    },
}

/// A count body [`emit_dfa`] installs instead of its own table count.
#[derive(Clone, Copy)]
pub(super) enum DfaCount<'a> {
    /// The body also defines `run_is_match`.
    WithIsMatch(&'a TokenStream),
    /// The body defines only `count`.
    CountOnly(&'a TokenStream),
}

impl<'a> DfaCount<'a> {
    fn tokens(self) -> &'a TokenStream {
        match self {
            Self::WithIsMatch(tokens) | Self::CountOnly(tokens) => tokens,
        }
    }
}

/// Emit a matcher whose search is a table walk.
pub(super) fn emit_dfa(
    dfa: &CompiledDfa,
    root: &Node,
    opts: &EmitContext,
    required_byte: Option<u8>,
    suffix_guard: TokenStream,
    tables: &DfaTableSource<'_>,
    selected_count: Option<DfaCount<'_>>,
) -> TokenStream {
    let type_ident = Ident::new(&opts.type_name, Span::call_site());
    let module = Ident::new(
        &format!("__regexity_{}", opts.type_name.to_lowercase()),
        Span::call_site(),
    );
    let vis = &opts.visibility;
    let attrs = &opts.attributes;
    let rt = &opts.runtime_path;
    let span_search = {
        let span_search = emit_span_search(
            root,
            opts,
            quote!(f_find_end),
            quote!(r_tables()),
            quote!(TERMINATOR),
        );
        quote! {
            match #span_search {
                #rt::DfaSpanOutcome::Found(s, e) =>
                    ::core::option::Option::Some((
                        s, e, [::core::option::Option::None; NCAPS],
                    )),
                #rt::DfaSpanOutcome::NoMatch | #rt::DfaSpanOutcome::Quit =>
                    ::core::option::Option::None,
            }
        }
    };
    let public_search = emit_start_search(
        root,
        opts,
        quote!(run_from(bytes, from)),
        quote!(::core::option::Option::None),
    );

    let anchored_validator = (opts.heuristics
        && opts.forced_backend.is_none()
        && !opts.right_to_left
        && !has_match_start_reset(root))
    .then(|| emit_anchored_ascii_validator_if_applicable(root, rt, opts.line_terminator))
    .flatten();

    let tables = if anchored_validator.is_some() {
        TokenStream::new()
    } else {
        emit_dfa_tables(dfa, rt, tables)
    };

    let regex_impl = emit_regex_impl(
        &type_ident,
        rt,
        &module,
        RegexImplShape::ForwardOperationsCount,
        opts.bytes,
        false,
    );
    let push_type = emit_push_type(&type_ident, vis, rt, opts.bytes, opts.push);
    let pattern_lit = &opts.pattern;
    let capture_names = capture_names_array(opts.capture_count, &opts.capture_names);
    let required_guard = if let Some(limit) =
        emit_search_limit(root, opts, quote!(return ::core::option::Option::None;))
    {
        quote! {
            #limit
            if from > bytes.len() {
                return ::core::option::Option::None;
            }
        }
    } else {
        required_byte.map_or_else(TokenStream::new, |byte| {
            let byte = Literal::u8_suffixed(byte);
            quote! {
                if !#rt::contains_byte(bytes, from, #byte) {
                    return ::core::option::Option::None;
                }
            }
        })
    };
    let gen_attr = generated_code_attr();
    let boolean_search = emit_start_search(
        root,
        opts,
        quote!(f_is_match(bytes, from, TERMINATOR)),
        quote!(false),
    );
    let boolean_required_guard = required_byte.map_or_else(TokenStream::new, |byte| {
        let byte = Literal::u8_suffixed(byte);
        quote! {
            if !#rt::contains_byte(bytes, from, #byte) {
                return false;
            }
        }
    });
    let is_match = if anchored_validator.is_some() {
        quote! {
            #[inline]
            pub fn run_is_match(bytes: &[u8], from: usize) -> bool {
                run_span_from(bytes, from).is_some()
            }
        }
    } else if matches!(selected_count, Some(DfaCount::WithIsMatch(_))) {
        TokenStream::new()
    } else if opts.heuristics
        && opts.forced_backend.is_none()
        && opts.forced_operation.is_none()
        && !opts.right_to_left
        && super::analysis::unconditionally_matches_at_end(root)
        && matches!(
            super::analysis::end_anchor_kind(root),
            Some(
                crate::ast::AnchorKind::End
                    | crate::ast::AnchorKind::EndZ
                    | crate::ast::AnchorKind::EndZAny(_)
            )
        )
    {
        quote! {
            #[inline]
            pub fn run_is_match(bytes: &[u8], from: usize) -> bool {
                from <= bytes.len()
            }
        }
    } else {
        quote! {
            pub fn run_is_match(bytes: &[u8], from: usize) -> bool {
                #boolean_required_guard
                #boolean_search
            }
        }
    };
    let selected_count = if anchored_validator.is_some() {
        quote! {
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                usize::from(run_span_from(bytes, 0).is_some())
            }
        }
    } else {
        selected_count
            .map(DfaCount::tokens)
            .cloned()
            .unwrap_or_else(|| {
                if opts.heuristics
                    && opts.forced_backend.is_none()
                    && opts.forced_operation.is_none()
                    && !opts.right_to_left
                    && super::analysis::unconditionally_matches_at_end(root)
                {
                    match super::analysis::end_anchor_kind(root) {
                        Some(crate::ast::AnchorKind::End) => {
                            return quote! {
                                #[inline]
                                pub fn count(_bytes: &[u8]) -> usize {
                                    1
                                }
                            };
                        }
                        Some(crate::ast::AnchorKind::EndZ)
                            if super::analysis::readable_ascii_mask(root)
                                .is_some_and(|mask| (mask >> opts.line_terminator) & 1 == 0) =>
                        {
                            let terminator = Literal::u8_suffixed(opts.line_terminator);
                            return quote! {
                                #[inline]
                                pub fn count(bytes: &[u8]) -> usize {
                                    1 + usize::from(
                                        bytes.last() == ::core::option::Option::Some(&#terminator),
                                    )
                                }
                            };
                        }
                        _ => {}
                    }
                }
                if !opts.right_to_left && !dfa.quit_non_ascii && !node_nullable(root) {
                    return emit_forward_count(root, opts, &suffix_guard);
                }
                let utf8 = !opts.bytes;
                // Count retains its original unfiltered driver, including dense inputs.
                quote! {
                    pub fn count(bytes: &[u8]) -> usize {
                        #rt::count_matches::<NCAPS, _>(bytes, #utf8, MIN_LEN, run_from, true)
                    }
                }
            })
    };
    let (validator_tokens, run_from_body, run_find_from_body) =
        if let Some(validator) = anchored_validator {
            (
                validator,
                quote! {
                    run_span_from(bytes, from).map(|(start, end)| {
                        (start, end, [::core::option::Option::None; NCAPS])
                    })
                },
                quote! { run_from(bytes, from) },
            )
        } else {
            (
                TokenStream::new(),
                quote! {
                    #suffix_guard
                    #required_guard
                    #span_search
                },
                public_search,
            )
        };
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
            // Zero because the table finds the shortest match itself; there is
            // nothing for the outer length gate to add.
            pub const MIN_LEN: usize = 0;
            // The tier only takes patterns with no capture groups, so only the
            // whole-match group can ever participate.
            pub const STATIC_NGROUPS: ::core::option::Option<usize> =
                ::core::option::Option::Some(1);
            pub const PATTERN: &str = #pattern_lit;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] = #capture_names;

            #tables
            #validator_tokens
            #selected_count
            #is_match

            pub fn run_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                #run_from_body
            }

            pub fn run_find_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                #run_find_from_body
            }

            pub use run_find_from as run_captures_from;

        }

        #regex_impl
        #push_type
    }
}

/// Count a pattern whose every match is non-empty with the forward automaton
/// alone.
///
/// A non-empty match resumes the search at its own end, so the count needs
/// only each end: the reverse walk that recovers a start is skipped. Before each
/// walk the search skips to a possible start byte, and a cached scan stops it
/// once no byte set that every match must contain remains.
fn emit_forward_count(root: &Node, opts: &EmitContext, suffix_guard: &TokenStream) -> TokenStream {
    if let Some(count) = emit_greedy_segment_pair_count(root, opts) {
        return count;
    }
    let rt = &opts.runtime_path;
    let min_len = Literal::usize_unsuffixed(crate::reduce::min_length(root).max(1) as usize);
    let limit = emit_search_limit(root, opts, quote!(return 0;)).unwrap_or_default();
    if opts.heuristics && anchored_to_start(root) && suffix_guard.is_empty() {
        let probe = anchored_prefix_count_probe(root, opts);
        return quote! {
            pub fn count(bytes: &[u8]) -> usize {
                if bytes.len() < #min_len {
                    return 0;
                }
                #limit
                #probe
                usize::from(f_is_match(bytes, 0, TERMINATOR))
            }
        };
    }
    if opts.heuristics
        && let Some(slack) = super::analysis::end_anchor_slack(root)
        && slack <= 2
    {
        let reverse_check = quote! {
            match #rt::helpers::find_start(&r_tables(), bytes, bytes.len(), 0, TERMINATOR) {
                #rt::DfaOutcome::Found(_) => return 1,
                #rt::DfaOutcome::NoMatch => return 0,
                #rt::DfaOutcome::Quit => {}
            }
        };
        let end_reverse = if slack == 0 {
            reverse_check
        } else {
            quote! {
                if bytes.last() != ::core::option::Option::Some(&TERMINATOR) {
                    #reverse_check
                }
            }
        };
        let init_from = super::analysis::end_anchored_max_match_bytes(root, opts.bytes)
            .map_or_else(
                || quote! { let mut from = 0usize; },
                |max| {
                    let max = Literal::usize_unsuffixed(max);
                    let align = (!opts.bytes).then(|| {
                        quote! {
                            while from > 0 && bytes[from] & 0xC0 == 0x80 {
                                from -= 1;
                            }
                        }
                    });
                    quote! {
                        let mut from = bytes.len().saturating_sub(#max);
                        #align
                    }
                },
            );
        return quote! {
            pub fn count(bytes: &[u8]) -> usize {
                if bytes.len() < #min_len {
                    return 0;
                }
                #limit
                #end_reverse
                let mut count = 0usize;
                #init_from
                while let #rt::DfaOutcome::Found(end) = f_find_end(bytes, from, TERMINATOR) {
                    count += 1;
                    from = end;
                }
                count
            }
        };
    }
    let alternative_prefix_guard =
        super::regex::emit_long_alternative_prefix_count_guard(root, opts);
    let find_end = if alternative_prefix_guard.is_empty() {
        quote! { run_end_from(bytes, from) }
    } else {
        quote! {
            {
                if count == 0 {
                    #alternative_prefix_guard
                }
                run_end_from(bytes, from)
            }
        }
    };
    let (search_prep, search) = if opts.heuristics
        && !anchored_to_start(root)
        && !super::analysis::anchored_to_line(root)
        && let Some((class, min @ 2..=32, _)) = super::analysis::leading_class_run_at_least(root, 2)
        && let Some((ranges, false)) = class_run_ranges(class)
    {
        let ranges = ranges.iter().map(|(low, high)| {
            let low = Literal::u8_suffixed(*low);
            let high = Literal::u8_suffixed(*high);
            quote! { (#low, #high) }
        });
        let min = Literal::usize_unsuffixed(min as usize);
        (
            quote! {
                static START_RUN: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                let start_run =
                    START_RUN.get_or_init(|| #rt::RangeScanner::new(&[#(#ranges),*], false));
            },
            quote! {
                match start_run.find_run(bytes, from, #min) {
                    ::core::option::Option::Some(from) => #find_end,
                    ::core::option::Option::None => ::core::option::Option::None,
                }
            },
        )
    } else {
        (
            TokenStream::new(),
            emit_start_search(root, opts, find_end, quote!(::core::option::Option::None)),
        )
    };
    let required = (!anchored_to_start(root))
        .then(|| required_count_scan(root, opts))
        .flatten();
    let independent_byte_guard = if required.is_none()
        && opts.heuristics
        && !anchored_to_start(root)
        && let Some(start_bytes) = finite_start_bytes(root, opts)
    {
        fn has_unbounded(node: &Node) -> bool {
            match node {
                Node::SingleLoop { max, .. } | Node::Loop { max, .. } if *max == INFINITE => true,
                Node::Capture { child, .. } | Node::Atomic(child) | Node::Loop { child, .. } => {
                    has_unbounded(child)
                }
                Node::Concatenate(children) | Node::Alternate(children) => {
                    children.iter().any(has_unbounded)
                }
                _ => false,
            }
        }
        has_unbounded(root)
            .then(|| {
                required_ascii_bytes(root)
                    .into_iter()
                    .filter(|byte| !start_bytes.contains(byte))
                    .min_by_key(|&byte| (byte_rank(byte), byte))
            })
            .flatten()
            .map(|byte| {
                let byte = Literal::u8_suffixed(byte);
                quote! {
                    if bytes.len() >= 128 && !#rt::contains_byte(bytes, 0, #byte) {
                        return 0;
                    }
                }
            })
            .unwrap_or_default()
    } else {
        TokenStream::new()
    };
    let (required_fn, required_init, required_step, required_miss_decl, required_miss_reset) =
        required.map_or_else(Default::default, |scan| {
            let RequiredCountScan {
                prep,
                param_decl,
                param_arg,
                body,
                prefix_jump,
                has_miss_counter,
            } = scan;
            let miss_decl = if has_miss_counter {
                quote! { let mut req_misses = 0usize; }
            } else {
                TokenStream::new()
            };
            let miss_reset = if has_miss_counter {
                quote! { req_misses = 0; }
            } else {
                TokenStream::new()
            };
            (
                quote! {
                    fn next_required<const FIRST: bool>(
                        bytes: &[u8],
                        from: usize,
                        #param_decl
                    ) -> ::core::option::Option<usize> {
                        #body
                    }
                },
                quote! {
                    #prep
                    let ::core::option::Option::Some(mut required) =
                        next_required::<true>(bytes, 0, #param_arg)
                    else {
                        return 0;
                    };
                },
                // Every match contains a member at or after its start, so the
                // first member at or after `from` stays valid until a match
                // ends past it, and the scans never overlap.
                quote! {
                    if required < from {
                        match next_required::<false>(bytes, from, #param_arg) {
                            ::core::option::Option::Some(at) => required = at,
                            ::core::option::Option::None => break,
                        }
                    }
                    #prefix_jump
                },
                miss_decl,
                miss_reset,
            )
        });
    let count_end_guard = if suffix_guard.is_empty() {
        TokenStream::new()
    } else {
        super::regex::dfa_end_guard_with(root, opts, quote! { return 0; })
    };
    quote! {
        #required_fn

        fn run_end_from(bytes: &[u8], from: usize) -> ::core::option::Option<usize> {
            #suffix_guard
            match f_find_end(bytes, from, TERMINATOR) {
                #rt::DfaOutcome::Found(end) => ::core::option::Option::Some(end),
                #rt::DfaOutcome::NoMatch | #rt::DfaOutcome::Quit => ::core::option::Option::None,
            }
        }

        pub fn count(bytes: &[u8]) -> usize {
            if bytes.len() < #min_len {
                return 0;
            }
            #limit
            #count_end_guard
            #independent_byte_guard
            #required_init
            #search_prep
            let mut from = 0usize;
            let mut count = 0usize;
            #required_miss_decl
            while from < bytes.len() {
                #required_step
                let ::core::option::Option::Some(end) = (#search) else {
                    break;
                };
                count += 1;
                #required_miss_reset
                from = end;
            }
            count
        }
    }
}

fn emit_greedy_segment_pair_count(root: &Node, opts: &EmitContext) -> Option<TokenStream> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } => peel(child),
            _ => node,
        }
    }
    fn atom(node: &Node) -> Option<SingleUnit> {
        match peel(node) {
            Node::One(character) => Some(SingleUnit::One(*character)),
            Node::Notone(character) => Some(SingleUnit::Notone(*character)),
            Node::Set(class) => Some(SingleUnit::Set(class.clone())),
            Node::SingleLoop {
                unit,
                min: 1,
                max: 1,
                ..
            } => Some(unit.clone()),
            _ => None,
        }
    }
    if !opts.heuristics
        || opts.bytes
        || opts.right_to_left
        || opts.forced_backend.is_some()
        || opts.forced_operation.is_some()
    {
        return None;
    }
    let Node::Concatenate(parts) = peel(root) else {
        return None;
    };
    let [prefix, first, last] = parts.as_slice() else {
        return None;
    };
    let Node::SingleLoop {
        unit: SingleUnit::Notone(terminator),
        min: 0,
        max: INFINITE,
        kind: LoopKind::Greedy,
    } = peel(prefix)
    else {
        return None;
    };
    if !terminator.is_ascii() {
        return None;
    }
    let first = unit_to_class(&atom(first)?);
    let last = unit_to_class(&atom(last)?);
    if !super::scan::class_ascii_membership_exact(&first)
        || !super::scan::class_matches_no_non_ascii(&first)
        || first.contains(*terminator)
        || !super::scan::class_ascii_membership_exact(&last)
    {
        return None;
    }
    let first_mask = (0u8..128)
        .filter(|&byte| first.contains(char::from(byte)))
        .fold(0u128, |mask, byte| mask | (1 << byte));
    let last_mask = (0u8..128)
        .filter(|&byte| last.contains(char::from(byte)))
        .fold(0u128, |mask, byte| mask | (1 << byte));
    if first_mask == 0 {
        return None;
    }
    let high_mask = if super::scan::class_matches_no_non_ascii(&last) {
        0
    } else {
        u128::MAX
    };
    let first_mask = Literal::u128_suffixed(first_mask);
    let last_mask = Literal::u128_suffixed(last_mask);
    let high_mask = Literal::u128_suffixed(high_mask);
    let terminator = Literal::u8_suffixed(*terminator as u8);
    let rt = &opts.runtime_path;
    let emitter = Emitter::new(rt.clone(), Dir::Forward, 1);
    let last_test = emitter.class_test(&last, &quote! { character });
    // The greedy prefix chooses the last eligible pair in each segment.
    // Count needs only its existence, including a suffix on the separator.
    Some(quote! {
        pub fn count(bytes: &[u8]) -> usize {
            if bytes.is_empty() {
                return 0;
            }
            static SEGMENT_PREFIX: #rt::ByteClass =
                #rt::ByteClass::new(#first_mask, 0);
            static SEGMENT_SUFFIX: #rt::ByteClass =
                #rt::ByteClass::new(#last_mask, #high_mask);
            let mut from = 0usize;
            let mut count = 0usize;
            while from < bytes.len() {
                let candidate = if bytes.len() - from <= 32 {
                    SEGMENT_SUFFIX.find_where::<false, 1>(bytes, from + 1, |at| {
                        let preceding = bytes[at - 1];
                        preceding < 0x80
                            && (#first_mask >> preceding) & 1 != 0
                            && {
                                let (character, _) = #rt::decode_char(bytes, at);
                                #last_test
                            }
                    })
                } else {
                    SEGMENT_PREFIX.find_adjacent_where(
                        &SEGMENT_SUFFIX,
                        bytes,
                        from,
                        |at| {
                            let (character, _) = #rt::decode_char(bytes, at + 1);
                            #last_test
                        },
                    ).map(|at| at + 1)
                };
                let ::core::option::Option::Some(at) = candidate else {
                    break;
                };
                count += 1;
                let ::core::option::Option::Some(end) =
                    #rt::find_byte_set(bytes, at, &[#terminator])
                else {
                    break;
                };
                from = end + 1;
            }
            count
        }
    })
}

pub(super) fn emit_short_required_context(
    root: &Node,
    opts: &EmitContext,
    needle: &[u8],
    search: &TokenStream,
) -> Option<TokenStream> {
    if !opts.heuristics || opts.right_to_left || has_match_start_reset(root) {
        return None;
    }
    let (before, after) = contextual_literal_edges(root, needle)?;
    emit_short_required_context_edges(needle.len(), before, after, search)
}

fn emit_beginning_required_context(
    root: &Node,
    opts: &EmitContext,
    needle: &[u8],
    search: &TokenStream,
) -> Option<TokenStream> {
    if !opts.heuristics
        || opts.bytes
        || opts.right_to_left
        || has_match_start_reset(root)
        || opts.forced_backend.is_some()
        || opts.forced_operation.is_some()
        || needle.len() < 4
    {
        return None;
    }
    let Node::Concatenate(parts) = root else {
        return None;
    };
    let [Node::Alternate(branches), Node::Multi(literal), ..] = parts.as_slice() else {
        return None;
    };
    if literal.as_bytes() != needle || !needle.is_ascii() {
        return None;
    }
    let mut beginning = false;
    let mut mask = 0u128;
    for branch in branches {
        match branch {
            Node::Anchor(AnchorKind::Beginning) => beginning = true,
            Node::One(character) if character.is_ascii() => {
                mask |= 1u128 << u32::from(*character);
            }
            Node::Set(class) if super::scan::class_ascii_membership_exact(class) => {
                for byte in 0..128u8 {
                    if class.contains(char::from(byte)) {
                        mask |= 1u128 << byte;
                    }
                }
            }
            _ => return None,
        }
    }
    if !beginning || !(1..=64).contains(&mask.count_ones()) {
        return None;
    }
    let mask = Literal::u128_suffixed(mask);
    let short_max = Literal::u64_unsuffixed(SHORT_BAND_MAX_LEN);
    Some(quote! {
        if bytes.len() <= #short_max {
            let mut start = start;
            loop {
                if start == 0 || bytes.get(start - 1).is_some_and(|&byte| {
                    byte >= 0x80 || (#mask >> byte) & 1 != 0
                }) {
                    return ::core::option::Option::Some(start);
                }
                start = #search?;
            }
        }
    })
}

fn emit_short_required_context_edges(
    needle_len: usize,
    before: FirstSet,
    after: FirstSet,
    search: &TokenStream,
) -> Option<TokenStream> {
    emit_required_context_edges(needle_len, before, after, search, true)
}

fn emit_required_context_edges(
    needle_len: usize,
    before: FirstSet,
    after: FirstSet,
    search: &TokenStream,
    short_only: bool,
) -> Option<TokenStream> {
    let condition = emit_required_context_condition(needle_len, &before, &after)?;
    let short_max = Literal::u64_unsuffixed(SHORT_BAND_MAX_LEN);
    let admission = if short_only {
        quote! { FIRST && bytes.len() <= #short_max }
    } else {
        quote! { FIRST }
    };
    Some(quote! {
        if #admission {
            let mut context_from = from;
            while let ::core::option::Option::Some(start) = #search {
                if #condition {
                    return ::core::option::Option::Some(start);
                }
                context_from = start + 1;
            }
            return ::core::option::Option::None;
        }
    })
}

fn emit_required_context_condition(
    needle_len: usize,
    before: &FirstSet,
    after: &FirstSet,
) -> Option<TokenStream> {
    let mut conditions = Vec::new();
    for (before, edge) in [(true, before), (false, after)] {
        let FirstSet::Required(Some(class)) = edge else {
            continue;
        };
        if !super::scan::class_ascii_membership_exact(class) {
            continue;
        }
        let mask = (0..128u8)
            .filter(|&byte| class.contains(char::from(byte)))
            .fold(0u128, |mask, byte| mask | (1 << byte));
        if mask.count_ones() > 64 {
            continue;
        }
        let high = !super::scan::class_matches_no_non_ascii(class);
        let mask = Literal::u128_suffixed(mask);
        let length = Literal::usize_unsuffixed(needle_len);
        let byte = if before {
            quote! {
                start.checked_sub(1).filter(|&at| at >= from)
                    .and_then(|at| bytes.get(at))
            }
        } else {
            quote! { bytes.get(start + #length) }
        };
        conditions.push(quote! {
            #byte.is_some_and(|&byte| {
                if byte < 0x80 {
                    (#mask >> byte) & 1 != 0
                } else {
                    #high
                }
            })
        });
    }
    if conditions.is_empty() {
        return None;
    }
    Some(quote! { #((#conditions))&&* })
}

fn emit_ascii_pair_literal_probe(
    needle: &str,
    rt: &TokenStream,
    from: &TokenStream,
    after: &TokenStream,
    separator: Option<(u128, u128)>,
    folded: bool,
) -> Option<TokenStream> {
    if !needle.is_ascii() || needle.len() < 2 {
        return None;
    }
    let mask = |byte: u8| {
        if folded {
            (1u128 << byte.to_ascii_lowercase()) | (1u128 << byte.to_ascii_uppercase())
        } else {
            1u128 << byte
        }
    };
    let (offset, pair) = needle
        .as_bytes()
        .windows(2)
        .enumerate()
        .min_by_key(|(_, pair)| {
            let same_byte = if folded {
                pair[0].eq_ignore_ascii_case(&pair[1])
            } else {
                pair[0] == pair[1]
            };
            (
                same_byte,
                u32::from(byte_rank(pair[0].to_ascii_lowercase()))
                    + u32::from(byte_rank(pair[1].to_ascii_lowercase())),
            )
        })?;
    let leading = Literal::u8_suffixed(needle.as_bytes()[0]);
    let terminal = mask(*needle.as_bytes().last()?);
    let terminal_offset = needle.len() - 1;
    let length = Literal::usize_unsuffixed(needle.len());
    let after = if let Some((mask, high)) = separator {
        let mask = Literal::u128_suffixed(mask);
        let high = high != 0;
        quote! {
            bytes.get(start + #length).is_some_and(|&byte| {
                if byte < 0x80 { (#mask >> byte) & 1 != 0 } else { #high }
            }) && (#after)
        }
    } else {
        after.clone()
    };
    let needle = Literal::byte_string(needle.as_bytes());
    let equal = if folded {
        quote! { candidate.eq_ignore_ascii_case(#needle) }
    } else {
        quote! { candidate == #needle }
    };
    let probe = |offset: usize, first: u128, second: u128, high: u128| {
        let offset = Literal::usize_unsuffixed(offset);
        let first = Literal::u128_suffixed(first);
        let second = Literal::u128_suffixed(second);
        let high = Literal::u128_suffixed(high);
        quote! {{
            const FOLDED_FIRST: #rt::ByteClass = #rt::ByteClass::new(#first, 0);
            const FOLDED_SECOND: #rt::ByteClass = #rt::ByteClass::new(#second, #high);
            FOLDED_FIRST.find_adjacent_where(
                &FOLDED_SECOND, bytes, (#from).saturating_add(#offset), |at| {
                    at.checked_sub(#offset).filter(|&start| start >= #from)
                        .is_some_and(|start| {
                            #after && bytes.get(start..start + #length)
                                .is_some_and(|candidate| #equal)
                        })
                },
            ).map(|at| at - #offset)
        }}
    };
    let internal = probe(offset, mask(pair[0]), mask(pair[1]), 0);
    Some(if let Some((separator, high)) = separator {
        let terminal = probe(terminal_offset, terminal, separator, high);
        let starts_with_needle = if folded {
            quote! { byte.eq_ignore_ascii_case(&#leading) }
        } else {
            quote! { byte == #leading }
        };
        quote! {
            if bytes.get(#from).is_some_and(|&byte| #starts_with_needle) {
                #terminal
            } else {
                #internal
            }
        }
    } else {
        internal
    })
}

struct RequiredCountScan {
    prep: TokenStream,
    param_decl: TokenStream,
    param_arg: TokenStream,
    body: TokenStream,
    prefix_jump: TokenStream,
    has_miss_counter: bool,
}

fn required_miss_fallback(root: &Node, members: &[u8], opts: &EmitContext) -> Option<TokenStream> {
    if !opts.heuristics
        || opts.bytes
        || opts.right_to_left
        || opts.forced_backend.is_some()
        || opts.forced_operation.is_some()
    {
        return None;
    }
    let start_bytes = finite_start_bytes(root, opts)?;
    if !(1..=3).contains(&start_bytes.len())
        || start_bytes
            .iter()
            .any(|&b| b >= 128 || members.contains(&b))
    {
        return None;
    }
    let rt = &opts.runtime_path;
    let start_lits: Vec<_> = start_bytes
        .iter()
        .copied()
        .map(Literal::u8_suffixed)
        .collect();
    Some(quote! {
        req_misses += 1;
        if req_misses >= 8 {
            match #rt::find_byte_set(bytes, from, &[#(#start_lits),*]) {
                ::core::option::Option::Some(next_start) => {
                    from = next_start;
                    req_misses = 0;
                }
                ::core::option::Option::None => return count,
            }
        }
    })
}

/// Emits a backward prefix-jump (and optional required-successor rejection)
/// around a known earliest occurrence `required` of `members` at or after `from`.
///
/// Any match starting at `s` with `from <= s < required` contains no byte of
/// `members` in `bytes[s..required]`, so every byte in that slice must belong to
/// the pattern's prefix before its guaranteed occurrence of `members`.
fn required_byte_prefix_jump(
    root: &Node,
    members: &[u8],
    opts: &EmitContext,
    miss_action: Option<&TokenStream>,
) -> Option<(TokenStream, bool, bool)> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }
    fn contains_assertion(node: &Node) -> bool {
        match node {
            Node::Anchor(_) | Node::Boundary(_) | Node::Lookaround { .. } => true,
            Node::Capture { child, .. } | Node::Atomic(child) | Node::Loop { child, .. } => {
                contains_assertion(child)
            }
            Node::Concatenate(children) | Node::Alternate(children) => {
                children.iter().any(contains_assertion)
            }
            _ => false,
        }
    }
    fn unit_subset_of_members(unit: &SingleUnit, members: &[u8]) -> bool {
        match unit {
            SingleUnit::One(ch) => ch.is_ascii() && members.contains(&(*ch as u8)),
            SingleUnit::Set(cc) => {
                !cc.has_ops()
                    && class_run_ranges(cc).is_some_and(|(ranges, high)| {
                        !high
                            && !ranges.is_empty()
                            && ranges
                                .iter()
                                .all(|&(lo, hi)| (lo..=hi).all(|b| members.contains(&b)))
                    })
            }
            SingleUnit::Notone(_) => false,
        }
    }
    fn starts_with_member(node: &Node, members: &[u8]) -> bool {
        match peel(node) {
            Node::One(ch) => ch.is_ascii() && members.contains(&(*ch as u8)),
            Node::Set(cc) => unit_subset_of_members(&SingleUnit::Set(cc.clone()), members),
            Node::SingleLoop { unit, min, .. } if *min >= 1 => {
                unit_subset_of_members(unit, members)
            }
            Node::Loop { child, min, .. } if *min >= 1 => starts_with_member(child, members),
            Node::Concatenate(children) => children
                .first()
                .is_some_and(|child| starts_with_member(child, members)),
            Node::Alternate(children) => {
                !children.is_empty()
                    && children
                        .iter()
                        .all(|child| starts_with_member(child, members))
            }
            _ => false,
        }
    }
    fn is_single_member_byte(node: &Node, members: &[u8]) -> bool {
        match peel(node) {
            Node::One(ch) => ch.is_ascii() && members.contains(&(*ch as u8)),
            Node::Set(cc) => unit_subset_of_members(&SingleUnit::Set(cc.clone()), members),
            Node::SingleLoop {
                unit,
                min: 1,
                max: 1,
                ..
            } => unit_subset_of_members(unit, members),
            _ => false,
        }
    }
    fn collect_unit(unit: &SingleUnit, ascii_mask: &mut u128, non_ascii: &mut bool) -> bool {
        match unit {
            SingleUnit::One(ch) => {
                if ch.is_ascii() {
                    *ascii_mask |= 1u128 << (*ch as u8);
                } else {
                    *non_ascii = true;
                }
                true
            }
            SingleUnit::Set(cc) => {
                for b in 0u8..128 {
                    if cc.contains(char::from(b)) {
                        *ascii_mask |= 1u128 << b;
                    }
                }
                if class_run_ranges(cc).is_none_or(|(_, high)| high) {
                    *non_ascii = true;
                }
                true
            }
            SingleUnit::Notone(_) => false,
        }
    }
    fn collect_node(node: &Node, ascii_mask: &mut u128, non_ascii: &mut bool) -> bool {
        match node {
            Node::Empty => true,
            Node::One(ch) => collect_unit(&SingleUnit::One(*ch), ascii_mask, non_ascii),
            Node::Set(cc) => collect_unit(&SingleUnit::Set(cc.clone()), ascii_mask, non_ascii),
            Node::SingleLoop { unit, .. } => collect_unit(unit, ascii_mask, non_ascii),
            Node::Capture { child, .. } | Node::Atomic(child) | Node::Loop { child, .. } => {
                collect_node(child, ascii_mask, non_ascii)
            }
            Node::Concatenate(children) | Node::Alternate(children) => children
                .iter()
                .all(|child| collect_node(child, ascii_mask, non_ascii)),
            _ => false,
        }
    }
    fn required_first_chars(node: &Node, ascii_mask: &mut u128, non_ascii: &mut bool) -> bool {
        match peel(node) {
            Node::One(ch) => collect_unit(&SingleUnit::One(*ch), ascii_mask, non_ascii),
            Node::Set(cc) => collect_unit(&SingleUnit::Set(cc.clone()), ascii_mask, non_ascii),
            Node::SingleLoop { unit, min, .. } if *min >= 1 => {
                collect_unit(unit, ascii_mask, non_ascii)
            }
            Node::Loop { child, min, .. } if *min >= 1 => {
                required_first_chars(child, ascii_mask, non_ascii)
            }
            Node::Concatenate(children) => children
                .first()
                .is_some_and(|child| required_first_chars(child, ascii_mask, non_ascii)),
            Node::Alternate(children) => {
                !children.is_empty()
                    && children
                        .iter()
                        .all(|child| required_first_chars(child, ascii_mask, non_ascii))
            }
            _ => false,
        }
    }

    if !opts.heuristics
        || opts.bytes
        || opts.right_to_left
        || opts.forced_backend.is_some()
        || opts.forced_operation.is_some()
        || anchored_to_start(root)
        || super::analysis::anchored_to_line(root)
        || !(1..=3).contains(&members.len())
        || members.iter().any(|&b| b >= 128)
    {
        return None;
    }
    let Node::Concatenate(parts) = peel(root) else {
        return None;
    };
    let idx = parts
        .iter()
        .position(|part| starts_with_member(part, members))?;
    if idx == 0 || parts[..idx].iter().any(contains_assertion) {
        return None;
    }
    let mut prefix_mask = 0u128;
    let mut prefix_non_ascii = false;
    for part in &parts[..idx] {
        if !collect_node(part, &mut prefix_mask, &mut prefix_non_ascii) {
            return None;
        }
    }
    let members_mask = members
        .iter()
        .fold(0u128, |mask, &byte| mask | (1u128 << byte));
    let scan_mask = prefix_mask & !members_mask;
    if scan_mask.count_ones() > 80 {
        return None;
    }
    let r_disjoint = (prefix_mask & members_mask) == 0;
    let min_prefix = parts[..idx]
        .iter()
        .map(crate::reduce::min_length)
        .sum::<u32>() as usize;
    let suffix_check = if r_disjoint
        && is_single_member_byte(&parts[idx], members)
        && let Some(next_part) = parts.get(idx + 1)
        && !contains_assertion(next_part)
    {
        let mut suffix_mask = 0u128;
        let mut suffix_non_ascii = false;
        if required_first_chars(next_part, &mut suffix_mask, &mut suffix_non_ascii)
            && suffix_mask.count_ones() <= 80
        {
            let suffix_mask_lit = Literal::u128_suffixed(suffix_mask);
            if suffix_non_ascii {
                quote! {
                    if required + 1 >= bytes.len()
                        || (bytes[required + 1] < 0x80
                            && (#suffix_mask_lit >> bytes[required + 1]) & 1 == 0)
                    {
                        from = required + 1;
                        #miss_action
                        continue;
                    }
                }
            } else {
                quote! {
                    if required + 1 >= bytes.len()
                        || bytes[required + 1] >= 0x80
                        || (#suffix_mask_lit >> bytes[required + 1]) & 1 == 0
                    {
                        from = required + 1;
                        #miss_action
                        continue;
                    }
                }
            }
        } else {
            TokenStream::new()
        }
    } else {
        TokenStream::new()
    };
    let scan_mask_lit = Literal::u128_suffixed(scan_mask);
    let non_ascii_branch = if prefix_non_ascii {
        quote! {
            back = from;
            break;
        }
    } else {
        quote! { break; }
    };
    let min_prefix_check = if r_disjoint && min_prefix > 0 {
        let min_prefix_lit = Literal::usize_unsuffixed(min_prefix);
        quote! {
            if required - back < #min_prefix_lit {
                from = required + 1;
                #miss_action
                continue;
            }
        }
    } else {
        TokenStream::new()
    };
    let uses_miss_counter =
        miss_action.is_some() && (!suffix_check.is_empty() || !min_prefix_check.is_empty());
    Some((
        quote! {
            #suffix_check
            let mut back = required;
            while back > from {
                let prev = bytes[back - 1];
                if prev < 0x80 {
                    if (#scan_mask_lit >> prev) & 1 == 0 {
                        break;
                    }
                    back -= 1;
                } else {
                    #non_ascii_branch
                }
            }
            #min_prefix_check
            from = back;
        },
        r_disjoint,
        uses_miss_counter,
    ))
}

/// Builds a loop-body required-byte scan plus reverse-prefix jump for DFA count
/// loops that have no start-literal or start-byte gate.
pub(super) fn required_byte_prefix_jump_gate(
    root: &Node,
    opts: &EmitContext,
) -> Option<TokenStream> {
    if !opts.heuristics
        || opts.bytes
        || opts.right_to_left
        || opts.forced_backend.is_some()
        || opts.forced_operation.is_some()
        || anchored_to_start(root)
        || super::analysis::anchored_to_line(root)
    {
        return None;
    }
    let weight =
        |members: &[u8]| -> u32 { members.iter().map(|&byte| u32::from(byte_rank(byte))).sum() };
    let mut candidates: Vec<Vec<u8>> = required_ascii_bytes(root)
        .into_iter()
        .map(|byte| vec![byte])
        .collect();
    candidates.extend(
        required_character_classes(root)
            .iter()
            .filter_map(class_run_ranges)
            .filter(|(_, include_high)| !include_high)
            .map(|(ranges, _)| {
                ranges
                    .iter()
                    .flat_map(|&(lo, hi)| lo..=hi)
                    .collect::<Vec<_>>()
            })
            .filter(|members| (1..=3).contains(&members.len())),
    );
    candidates.sort_by_key(|members| (weight(members), members.clone()));
    candidates.dedup();
    let start_weight = finite_start_bytes(root, opts).map(|start| weight(&start));
    for members in candidates {
        if start_weight.is_some_and(|start| start <= weight(&members)) {
            continue;
        }
        if let Some((jump, _, _)) = required_byte_prefix_jump(root, &members, opts, None) {
            let rt = &opts.runtime_path;
            let member_lits: Vec<_> = members.iter().copied().map(Literal::u8_suffixed).collect();
            return Some(quote! {
                let ::core::option::Option::Some(required) =
                    #rt::find_byte_set(bytes, from, &[#(#member_lits),*])
                else {
                    break;
                };
                #jump
            });
        }
    }
    None
}

/// The scan for the rarest byte set from which every match must contain a
/// member, unless the start bytes the search already skips to are rarer.
fn required_count_scan(root: &Node, opts: &EmitContext) -> Option<RequiredCountScan> {
    let weight =
        |members: &[u8]| -> u32 { members.iter().map(|&byte| u32::from(byte_rank(byte))).sum() };
    let required_bytes = required_ascii_bytes(root);
    let mut candidates: Vec<Vec<u8>> = required_bytes
        .iter()
        .copied()
        .chain(
            opts.required_facts
                .trailing_literal
                .iter()
                .flat_map(|literal| literal_needle(opts.bytes, literal)),
        )
        .map(|byte| vec![byte])
        .collect();
    if !opts.bytes {
        candidates.extend(
            required_character_classes(root)
                .iter()
                .filter_map(class_run_ranges)
                .filter(|(_, include_high)| !include_high)
                .map(|(ranges, _)| {
                    ranges
                        .iter()
                        .flat_map(|&(lo, hi)| lo..=hi)
                        .collect::<Vec<_>>()
                })
                .filter(|members| members.len() <= 32),
        );
    }
    // Equal-rank bytes outside the leading run cannot stop inside that run.
    let leading_unit = (opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && opts.forced_backend.is_none()
        && opts.forced_operation.is_none())
    .then(|| {
        if let Some((class, _, _)) = super::analysis::leading_class_run_at_least(root, 1) {
            Some(SingleUnit::Set(class.clone()))
        } else {
            fn leading_notone(node: &Node) -> Option<char> {
                match node {
                    Node::Capture { child, .. } | Node::Atomic(child) => leading_notone(child),
                    Node::Concatenate(children) => children
                        .iter()
                        .find(|c| !matches!(c, Node::Boundary(_) | Node::Anchor(_) | Node::Empty))
                        .and_then(leading_notone),
                    Node::SingleLoop {
                        unit: SingleUnit::Notone(ch),
                        min,
                        ..
                    } if *min >= 1 => Some(*ch),
                    _ => None,
                }
            }
            leading_notone(root).map(SingleUnit::Notone)
        }
    })
    .flatten();
    let short_members = candidates
        .iter()
        .min_by_key(|members| (weight(members), (*members).clone()))
        .cloned();
    let members = candidates
        .iter()
        .min_by_key(|members| {
            (
                weight(members),
                leading_unit.as_ref().is_some_and(|unit| match unit {
                    SingleUnit::Set(class) => {
                        members.iter().all(|&byte| class.contains(char::from(byte)))
                    }
                    SingleUnit::Notone(excluded) => {
                        members.iter().all(|&byte| char::from(byte) != *excluded)
                    }
                    _ => false,
                }),
                (*members).clone(),
            )
        })
        .cloned();
    let scan = emit_required_count_scan(root, opts, &required_bytes, &candidates, members.clone())?;
    if members != short_members {
        let short_scan =
            emit_required_count_scan(root, opts, &required_bytes, &candidates, short_members)?;
        let short_prep = short_scan.prep;
        let short_body = short_scan.body;
        let scan_body = scan.body;
        let prefix_jump = if scan.prefix_jump.is_empty() {
            TokenStream::new()
        } else {
            let jump = scan.prefix_jump;
            quote! {
                if bytes.len() >= 64 {
                    #jump
                }
            }
        };
        return Some(RequiredCountScan {
            prep: scan.prep,
            param_decl: scan.param_decl,
            param_arg: scan.param_arg,
            body: quote! {
                if FIRST && bytes.len() < 64 {
                    #short_prep
                    #short_body
                } else {
                    #scan_body
                }
            },
            prefix_jump,
            has_miss_counter: scan.has_miss_counter,
        });
    }
    Some(scan)
}

fn emit_required_count_scan(
    root: &Node,
    opts: &EmitContext,
    required_bytes: &BTreeSet<u8>,
    candidates: &[Vec<u8>],
    members: Option<Vec<u8>>,
) -> Option<RequiredCountScan> {
    let weight =
        |members: &[u8]| -> u32 { members.iter().map(|&byte| u32::from(byte_rank(byte))).sum() };
    let probe_delimited_literal = |needle: &[u8]| {
        let whitespace_edge = |edge| {
            let FirstSet::Required(Some(class)) = edge else {
                return false;
            };
            (0u8..128).any(|byte| class.contains(char::from(byte)))
                && (0u8..128).all(|byte| {
                    !class.contains(char::from(byte)) || char::from(byte).is_whitespace()
                })
                && needle.iter().all(|&byte| !class.contains(char::from(byte)))
        };
        opts.heuristics
            && !opts.bytes
            && opts.forced_backend.is_none()
            && opts.forced_operation.is_none()
            && needle.is_ascii()
            && (2..=3).contains(&needle.len())
            && contextual_literal_edges(root, needle)
                .is_some_and(|(before, after)| whitespace_edge(before) && whitespace_edge(after))
    };
    // A literal is at least as selective as its rarest byte, and its scan
    // rejects a lone byte without returning to the walk.
    let literal = required_literals(root)
        .iter()
        .map(|literal| literal_needle(opts.bytes, literal))
        .filter(|needle| needle.len() >= 2)
        .map(|needle| {
            let rank = needle.iter().map(|&byte| u32::from(byte_rank(byte))).min();
            (
                probe_delimited_literal(&needle),
                rank.unwrap_or(u32::MAX),
                needle,
            )
        })
        .min_by_key(|(preferred, rank, needle)| {
            (!*preferred, *rank, Reverse(needle.len()), needle.clone())
        })
        .filter(|(preferred, rank, _)| {
            *preferred
                || members
                    .as_ref()
                    .is_none_or(|members| *rank <= weight(members))
        })
        .map(|(_, rank, needle)| (rank, needle));
    let best = literal.as_ref().map_or_else(
        || members.as_ref().map(|members| weight(members)),
        |(rank, _)| Some(*rank),
    )?;
    // A literal is strictly more selective than its rarest byte alone, so a
    // start set only as rare as that byte does not make its scan redundant.
    if finite_start_bytes(root, opts).is_some_and(|start| {
        let start = weight(&start);
        if literal.is_some() {
            start < best
        } else {
            start <= best
        }
    }) {
        return None;
    }
    let rt = &opts.runtime_path;
    let independent_guard = |covered: &[u8]| {
        if !opts.heuristics {
            return TokenStream::new();
        }
        if let Some(byte) = required_bytes
            .iter()
            .copied()
            .filter(|byte| !covered.contains(byte))
            .min_by_key(|&byte| (byte_rank(byte), byte))
        {
            let byte = Literal::u8_suffixed(byte);
            return quote! {
                if !#rt::contains_byte(bytes, from, #byte) {
                    return ::core::option::Option::None;
                }
            };
        }
        candidates
            .iter()
            .filter(|members| {
                (2..=3).contains(&members.len())
                    && members.iter().all(|byte| !covered.contains(byte))
            })
            .min_by_key(|members| (weight(members), (*members).clone()))
            .map_or_else(TokenStream::new, |members| {
                let members = members.iter().copied().map(Literal::u8_suffixed);
                // A late first hit already scanned a long prefix.
                let short_max = Literal::u64_unsuffixed(SHORT_BAND_MAX_LEN);
                quote! {
                    if start - from <= #short_max
                        && #rt::find_byte_set(bytes, from, &[#(#members),*]).is_none()
                    {
                        return ::core::option::Option::None;
                    }
                }
            })
    };
    if let Some((_, needle)) = literal {
        let long_context = (opts.heuristics
            && opts.semantic_profile.dialect == Dialect::Rust
            && !opts.bytes
            && !opts.right_to_left
            && !has_match_start_reset(root)
            && opts.forced_backend.is_none()
            && opts.forced_operation.is_none()
            && (3..=16).contains(&needle.len())
            && needle.is_ascii()
            && needle.first().is_some_and(u8::is_ascii_whitespace)
            && needle.last().is_some_and(u8::is_ascii_whitespace))
        .then(|| {
            let (before, after) = contextual_literal_edges(root, &needle)?;
            let condition = emit_required_context_condition(needle.len(), &before, &after)?;
            let probe = emit_ascii_pair_literal_probe(
                std::str::from_utf8(&needle).expect("ASCII needle"),
                rt,
                &quote! { from },
                &condition,
                None,
                false,
            )?;
            Some(quote! {
                if FIRST && bytes.len() > 256 {
                    return #probe;
                }
            })
        })
        .flatten();
        let needle_lit = Literal::byte_string(&needle);
        let init_required = if probe_delimited_literal(&needle) {
            quote! { REQUIRED.get_or_init(|| #rt::Substring::new_count_prefix(#needle_lit)) }
        } else {
            quote! { REQUIRED.get_or_init(|| #rt::Substring::new(#needle_lit)) }
        };
        let extra_guard = independent_guard(&needle);
        let rare_independent_delimiter = required_bytes
            .iter()
            .copied()
            .filter(|byte| !needle.contains(byte))
            .any(|byte| byte.is_ascii_punctuation() && !matches!(byte, b'.' | b',' | b'-' | b'_'))
            && needle
                .iter()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'));
        let (before_probe, after_probe) = if opts.heuristics
            && !opts.bytes
            && opts.forced_backend.is_none()
            && opts.forced_operation.is_none()
            && required_bytes.iter().any(|byte| !needle.contains(byte))
            && (probe_delimited_literal(&needle)
                || rare_independent_delimiter
                || (needle.len() >= 3 && needle.windows(2).all(|pair| pair[0] == pair[1])))
        {
            let short_max = Literal::u64_unsuffixed(SHORT_BAND_MAX_LEN);
            (
                quote! {
                    if bytes.len() > #short_max {
                        #extra_guard
                    }
                },
                quote! {
                    if bytes.len() <= #short_max {
                        #extra_guard
                    }
                },
            )
        } else {
            (TokenStream::new(), extra_guard)
        };
        let context = emit_short_required_context(
            root,
            opts,
            &needle,
            &quote! { required.find(bytes, context_from) },
        );
        let beginning_context = context
            .is_none()
            .then(|| {
                emit_beginning_required_context(
                    root,
                    opts,
                    &needle,
                    &quote! { required.find(bytes, start + 1) },
                )
            })
            .flatten();
        let repeated_start_probe = needle.len() == 2
            && needle[0].is_ascii_punctuation()
            && finite_start_bytes(root, opts).as_deref() == Some(&needle[..1]);
        let ascii_start_probe = repeated_start_probe
            && required_character_classes(root)
                .iter()
                .all(|class| class_run_ranges(class).is_some());
        let opening_probe = context.is_some()
            && opts.heuristics
            && opts.semantic_profile.dialect == Dialect::Rust
            && !opts.bytes
            && !opts.right_to_left
            && !has_match_start_reset(root)
            && opts.forced_backend.is_none()
            && opts.forced_operation.is_none()
            && (2..=3).contains(&needle.len())
            && needle.is_ascii()
            && !needle.iter().any(u8::is_ascii_whitespace)
            && (matches!(needle.first(), Some(b'[' | b'(' | b'{')) || repeated_start_probe)
            && !probe_delimited_literal(&needle);
        let needle = needle_lit;
        if opening_probe {
            let short_max = Literal::u64_unsuffixed(SHORT_BAND_MAX_LEN);
            let first_search = if ascii_start_probe {
                quote! {
                    let first = #rt::find_byte_set(bytes, from, &[#needle[0]])?;
                    #before_probe
                    let second = #rt::find_byte_set(bytes, first + 1, &[#needle[1]])?;
                    let start = if bytes[second - 1] == #needle[0] {
                        second - 1
                    } else {
                        let required = *required_cache.get_or_insert_with(|| #init_required);
                        required.find(bytes, second)?
                    };
                }
            } else if repeated_start_probe {
                // The two probes cover the whole literal, so no finder verification is needed.
                quote! {
                    static REQUIRED_PAIR: #rt::ProbeScanner =
                        #rt::ProbeScanner::new(&[(0, #needle[0]), (1, #needle[1])]);
                    let first = #rt::find_byte_set(bytes, from, &[#needle[0]])?;
                    #before_probe
                    let start = REQUIRED_PAIR.find(bytes, first)?;
                }
            } else {
                quote! {
                    let required = *required_cache.get_or_insert_with(|| #init_required);
                    #before_probe
                    let start = required.find_with_byte_probe(bytes, from, #needle[0], 0)?;
                }
            };
            return Some(RequiredCountScan {
                prep: quote! {
                    let mut required_cache: ::core::option::Option<&'static #rt::Substring> =
                        ::core::option::Option::None;
                },
                param_decl: quote! {
                    required_cache: &mut ::core::option::Option<&'static #rt::Substring>,
                },
                param_arg: quote! { &mut required_cache },
                body: quote! {
                    #long_context
                    static REQUIRED: #rt::OnceLock<#rt::Substring> = #rt::OnceLock::new();
                    if FIRST && bytes.len() <= #short_max {
                        let required = *required_cache.get_or_insert_with(|| #init_required);
                        #context
                    }
                    if FIRST {
                        #[inline(never)]
                        fn first_opening_required(
                            bytes: &[u8],
                            from: usize,
                            required_cache: &mut ::core::option::Option<&'static #rt::Substring>,
                        ) -> ::core::option::Option<usize> {
                            #first_search
                            #after_probe
                            #beginning_context
                            ::core::option::Option::Some(start)
                        }
                        first_opening_required(bytes, from, required_cache)
                    } else {
                        let required = *required_cache.get_or_insert_with(|| #init_required);
                        required.find(bytes, from)
                    }
                },
                prefix_jump: TokenStream::new(),
                has_miss_counter: false,
            });
        }
        // One rare byte scans the first, possibly long, gap faster than the
        // finder's byte pair. Later rescans start after a match, where a fresh
        // probe would resample a dense haystack once per match.
        return Some(RequiredCountScan {
            prep: quote! {
                static REQUIRED: #rt::OnceLock<#rt::Substring> = #rt::OnceLock::new();
                let required_finder = #init_required;
            },
            param_decl: quote! { required: &#rt::Substring, },
            param_arg: quote! { required_finder },
            body: quote! {
                #long_context
                #context
                if FIRST {
                    #before_probe
                    let start = required.find_with_probe(bytes, from)?;
                    #after_probe
                    #beginning_context
                    ::core::option::Option::Some(start)
                } else {
                    required.find(bytes, from)
                }
            },
            prefix_jump: TokenStream::new(),
            has_miss_counter: false,
        });
    }
    let members = members?;
    if opts.heuristics
        && !opts.bytes
        && let [required] = members.as_slice()
        && let Some((_, successors)) = required_byte_successors(root)
            .into_iter()
            .find(|(byte, _)| byte == required)
        && class_ascii_membership_exact(&successors)
    {
        let next_mask = (0u8..0x80)
            .filter(|&byte| successors.contains(char::from(byte)))
            .fold(0u128, |mask, byte| mask | (1u128 << byte));
        let next_high = if class_matches_no_non_ascii(&successors) {
            0u128
        } else {
            u128::MAX
        };
        if next_mask != 0 || next_high != 0 {
            let first = Literal::u128_suffixed(1u128 << *required);
            let next = Literal::u128_suffixed(next_mask);
            let next_high = Literal::u128_suffixed(next_high);
            let byte = Literal::u8_suffixed(*required);
            let miss_fallback = required_miss_fallback(root, &members, opts);
            let (prefix_jump, has_miss_counter) =
                required_byte_prefix_jump(root, &members, opts, miss_fallback.as_ref())
                    .filter(|&(_, r_disjoint, _)| r_disjoint)
                    .map(|(jump, _, uses_miss)| (jump, uses_miss))
                    .unwrap_or_default();
            return Some(RequiredCountScan {
                prep: TokenStream::new(),
                param_decl: TokenStream::new(),
                param_arg: TokenStream::new(),
                body: quote! {
                    if FIRST {
                        const REQUIRED_BYTE: #rt::ByteClass = #rt::ByteClass::new(#first, 0);
                        const REQUIRED_NEXT: #rt::ByteClass =
                            #rt::ByteClass::new(#next, #next_high);
                        return REQUIRED_BYTE.find_where::<false, 1>(bytes, from, |at| {
                            bytes.get(at + 1).is_some_and(|&byte| REQUIRED_NEXT.contains(byte))
                        });
                    }
                    #rt::find_byte_set(bytes, from, &[#byte])
                },
                prefix_jump,
                has_miss_counter,
            });
        }
    }
    let literals: Vec<_> = members.iter().copied().map(Literal::u8_suffixed).collect();
    let (scan_prep, scan_param_decl, scan_param_arg, scan) = match members.len() {
        1..=3 => (
            TokenStream::new(),
            TokenStream::new(),
            TokenStream::new(),
            quote!(#rt::find_byte_set(bytes, from, &[#(#literals),*])),
        ),
        4 => (
            TokenStream::new(),
            TokenStream::new(),
            TokenStream::new(),
            quote!(#rt::FixedByteSetScanner::new([#(#literals),*]).find(bytes, from)),
        ),
        _ => {
            let ranges = ascii_member_ranges(|byte| members.contains(&byte));
            let lower = ranges.iter().map(|&(lo, _)| Literal::u8_suffixed(lo));
            let upper = ranges.iter().map(|&(_, hi)| Literal::u8_suffixed(hi));
            (
                quote! {
                    static REQUIRED: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                    let required_scanner = REQUIRED
                        .get_or_init(|| #rt::RangeScanner::new(&[#((#lower, #upper)),*], false));
                },
                quote! { required_scanner: &#rt::RangeScanner, },
                quote! { required_scanner },
                quote! { required_scanner.find(bytes, from) },
            )
        }
    };
    let scan_expression = scan.clone();
    let wrap_scan =
        |body: TokenStream, prefix_jump: TokenStream, has_miss_counter: bool| RequiredCountScan {
            prep: scan_prep,
            param_decl: scan_param_decl,
            param_arg: scan_param_arg,
            body,
            prefix_jump,
            has_miss_counter,
        };
    let miss_fallback = required_miss_fallback(root, &members, opts);
    let prefix_jump = required_byte_prefix_jump(root, &members, opts, miss_fallback.as_ref());
    let extra_guard = independent_guard(&members);
    let folded_context = if opts.heuristics
        && opts.semantic_profile.dialect == Dialect::Rust
        && !opts.bytes
        && !opts.right_to_left
        && opts.forced_backend.is_none()
        && opts.forced_operation.is_none()
        && !has_match_start_reset(root)
        && let [first, second] = members.as_slice()
        && first.is_ascii_alphabetic()
        && first.eq_ignore_ascii_case(second)
    {
        best_mandatory_folded_literal_set(root).and_then(|literals| {
            let [needle] = literals.as_slice() else {
                return None;
            };
            if needle.len() < 7 {
                return None;
            }
            let (before, after) = contextual_folded_literal_edges(root, needle)?;
            if !matches!(&before, FirstSet::Required(Some(_))) {
                return None;
            }
            let condition = emit_required_context_condition(needle.len(), &before, &after)?;
            let required_offset = needle
                .as_bytes()
                .iter()
                .rposition(|byte| byte.eq_ignore_ascii_case(first))?;
            let required_offset = Literal::usize_unsuffixed(required_offset);
            let probe = emit_ascii_pair_literal_probe(
                needle,
                rt,
                &quote! { folded_from },
                &condition,
                None,
                true,
            )?;
            let ascii_guard = (!needle
                .chars()
                .all(|ch| case_variants(ch).all(|v| v.is_ascii())))
            .then(|| {
                quote! {
                    if !#rt::is_ascii(bytes) {
                        return ::core::option::Option::Some(start);
                    }
                }
            });
            Some(quote! {
                #[inline(never)]
                fn folded_required_context<const FIRST: bool>(
                    bytes: &[u8], from: usize, start: usize,
                ) -> ::core::option::Option<usize> {
                    #ascii_guard
                    let folded_from = start.saturating_sub(#required_offset).max(from);
                    #probe
                }
            })
        })
    } else {
        None
    };
    if let Some(context) = folded_context {
        let short_max = Literal::u64_unsuffixed(SHORT_BAND_MAX_LEN);
        return Some(wrap_scan(
            quote! {
                #context
                let start = (#scan_expression)?;
                if FIRST {
                    #extra_guard
                }
                let start = if FIRST && bytes.len() <= #short_max {
                    folded_required_context::<true>(bytes, from, start)?
                } else {
                    start
                };
                ::core::option::Option::Some(start)
            },
            TokenStream::new(),
            false,
        ));
    }
    let folded_prefix = if opts.heuristics
        && opts.semantic_profile.dialect == Dialect::Rust
        && !opts.bytes
        && !opts.right_to_left
        && opts.forced_backend.is_none()
        && opts.forced_operation.is_none()
        && !has_match_start_reset(root)
        && let [first, second] = members.as_slice()
        && first.is_ascii_alphabetic()
        && first.eq_ignore_ascii_case(second)
    {
        best_mandatory_folded_literal_set(root).and_then(|literals| {
            let [needle] = literals.as_slice() else {
                return None;
            };
            let separator = ascii_folded_record_prefix_separator(root, needle)?;
            let mask = (0..128u8)
                .filter(|&byte| separator.contains(char::from(byte)))
                .fold(0u128, |mask, byte| mask | (1 << byte));
            let high = !super::scan::class_matches_no_non_ascii(&separator);
            emit_ascii_pair_literal_probe(
                needle,
                rt,
                &quote! { from },
                &quote! { true },
                Some((mask, if high { u128::MAX } else { 0 })),
                true,
            )
        })
    } else {
        None
    };
    if let Some(probe) = folded_prefix {
        let short_max = Literal::u64_unsuffixed(SHORT_BAND_MAX_LEN);
        return Some(wrap_scan(
            quote! {
                #[inline(never)]
                fn folded_required_prefix(bytes: &[u8], from: usize) -> bool {
                    (#probe).is_some()
                }
                let start = (#scan_expression)?;
                if FIRST {
                    #extra_guard
                    if bytes.len() > #short_max && start - from <= #short_max
                        && !folded_required_prefix(bytes, from)
                    {
                        return ::core::option::Option::None;
                    }
                }
                ::core::option::Option::Some(start)
            },
            prefix_jump
                .as_ref()
                .map(|(jump, _, _)| jump.clone())
                .unwrap_or_default(),
            prefix_jump.as_ref().is_some_and(|(_, _, uses)| *uses),
        ));
    }
    let context = if opts.heuristics
        && opts.semantic_profile.dialect == Dialect::Rust
        && !opts.bytes
        && !opts.right_to_left
        && opts.forced_backend.is_none()
        && opts.forced_operation.is_none()
        && !has_match_start_reset(root)
        && let [required] = members.as_slice()
    {
        contextual_literal_edges(root, &[*required]).and_then(|(before, after)| {
            let long_context =
                if let (FirstSet::Required(Some(left)), FirstSet::Required(Some(right))) =
                    (&before, &after)
                    && left == right
                    && *required < 128
                    && !left.contains(char::from(*required))
                    && super::scan::class_ascii_membership_exact(left)
                {
                    let mask = (0u8..128)
                        .filter(|&byte| left.contains(char::from(byte)))
                        .fold(0u128, |mask, byte| mask | (1u128 << byte));
                    if (1..=64).contains(&mask.count_ones()) {
                        let high = if super::scan::class_matches_no_non_ascii(left) {
                            0
                        } else {
                            u128::MAX
                        };
                        let marker = Literal::u128_suffixed(1u128 << *required);
                        let mask = Literal::u128_suffixed(mask);
                        let high = Literal::u128_suffixed(high);
                        let condition = emit_required_context_condition(1, &before, &after)?;
                        Some(quote! {
                            if FIRST && bytes.len() > 256 {
                                let long_from = start.saturating_sub(1).max(from);
                                const REQUIRED_CONTEXT_FIRST: #rt::ByteClass =
                                    #rt::ByteClass::new(#mask, #high);
                                const REQUIRED_CONTEXT_MARKER: #rt::ByteClass =
                                    #rt::ByteClass::new(#marker, 0);
                                return REQUIRED_CONTEXT_FIRST.find_adjacent_where(
                                    &REQUIRED_CONTEXT_MARKER, bytes, long_from, |at| {
                                        let start = at + 1;
                                        #condition
                                    },
                                ).map(|at| at + 1);
                            }
                        })
                    } else {
                        None
                    }
                } else {
                    None
                };
            let required = Literal::u8_suffixed(*required);
            let short_context = emit_required_context_edges(
                1,
                before,
                after,
                &quote! {
                    if context_from == from {
                        ::core::option::Option::Some(start)
                    } else {
                        #rt::find_byte_set(bytes, context_from, &[#required])
                    }
                },
                true,
            )?;
            Some((short_context, long_context))
        })
    } else {
        None
    };
    if let Some((context, long_context)) = context {
        let short_max = Literal::u64_unsuffixed(SHORT_BAND_MAX_LEN);
        let admission = if long_context.is_some() {
            quote! { FIRST }
        } else {
            quote! { FIRST && bytes.len() <= #short_max }
        };
        return Some(wrap_scan(
            quote! {
                #[inline(never)]
                fn required_byte_context<const FIRST: bool>(
                    bytes: &[u8], from: usize, start: usize,
                ) -> ::core::option::Option<usize> {
                    #long_context
                    #context
                    ::core::option::Option::Some(start)
                }
                let start = (#scan_expression)?;
                if FIRST {
                    #extra_guard
                }
                let start = if #admission {
                    required_byte_context::<true>(bytes, from, start)?
                } else {
                    start
                };
                ::core::option::Option::Some(start)
            },
            prefix_jump
                .as_ref()
                .filter(|(_, r_disjoint, _)| *r_disjoint)
                .map(|(jump, _, _)| jump.clone())
                .unwrap_or_default(),
            prefix_jump
                .as_ref()
                .is_some_and(|(_, r_disjoint, uses)| *r_disjoint && *uses),
        ));
    }
    let (jump, uses_miss) = prefix_jump
        .map(|(jump, _, uses)| (jump, uses))
        .unwrap_or_default();
    Some(wrap_scan(
        if extra_guard.is_empty() {
            scan
        } else {
            quote! {
                let start = (#scan_expression)?;
                if FIRST {
                    #extra_guard
                }
                ::core::option::Option::Some(start)
            }
        },
        jump,
        uses_miss,
    ))
}

/// Emit both directional tables into an existing generated matcher module, or
/// the import that reaches the shared copy instead.
pub(super) fn emit_dfa_tables(
    dfa: &CompiledDfa,
    rt: &TokenStream,
    tables: &DfaTableSource<'_>,
) -> TokenStream {
    match tables {
        DfaTableSource::Inline => emit_dfa_table_defs(dfa, rt, &TokenStream::new()),
        DfaTableSource::Shared { module, used } => {
            used.set(true);
            // The three names the two walk sites use. Importing them rather
            // than re-exporting keeps the matcher module's own surface exactly
            // what it was, so the walk sites read identically either way.
            quote! {
                use super::#module::{
                    TERMINATOR, f_tables, r_tables, f_find_end, f_find_any_end, f_is_match,
                };
            }
        }
    }
}

/// The table definitions themselves, at `vis`.
///
/// Private (an empty `vis`) inside a matcher's own module; `pub(super)` inside
/// a batch's shared module, where the sibling matcher modules import them.
pub(super) fn emit_dfa_table_defs(
    dfa: &CompiledDfa,
    rt: &TokenStream,
    vis: &TokenStream,
) -> TokenStream {
    let fwd = emit_table(
        &dfa.forward,
        "F",
        dfa.quit_non_ascii,
        dfa.start_literals.as_ref(),
        rt,
        vis,
    );
    let rev = emit_table(&dfa.reverse, "R", dfa.quit_non_ascii, None, rt, vis);
    let terminator = Literal::u8_suffixed(dfa.terminator);
    quote! {
        #vis const TERMINATOR: u8 = #terminator;
        #fwd
        #rev
    }
}

/// How many bytes of `static` table data [`emit_dfa_table_defs`] produces.
///
/// The count is of the arrays the generated code holds, not of the byte-string
/// literals it decodes them from, because what a second copy costs the consumer
/// is rodata. Used only to report what sharing saved.
pub(super) fn dfa_table_bytes(dfa: &CompiledDfa) -> usize {
    fn one(d: &Dfa) -> usize {
        // `byte_classes` is a fixed 256-entry table, `trans` is `u16`,
        // `eoi_match` is one byte per state, `starts` is four `u16`.
        256 + TableEncoding::of(d).padded_len(d) * size_of::<u16>()
            + d.eoi_match.len()
            + d.starts.len() * size_of::<u16>()
    }
    one(&dfa.forward) + one(&dfa.reverse) + size_of::<u8>()
}

fn emit_transitions(transitions: &[u16], rt: &TokenStream) -> TokenStream {
    const CHUNK_LEN: usize = 4_096;
    // Separate constants bound decoder work; slice copies assemble the same dense table.
    if transitions.len() > CHUNK_LEN * 2 {
        let len = Literal::usize_unsuffixed(transitions.len());
        let chunks = transitions
            .chunks(CHUNK_LEN)
            .enumerate()
            .map(|(index, chunk)| {
                let offset = Literal::usize_unsuffixed(index * CHUNK_LEN);
                let chunk_len = Literal::usize_unsuffixed(chunk.len());
                let values = emit_transitions(chunk, rt);
                quote! {
                    {
                        const CHUNK: [u16; #chunk_len] = #values;
                        table.split_at_mut(#offset).1.split_at_mut(#chunk_len).0
                            .copy_from_slice(&CHUNK);
                    }
                }
            });
        return quote! {
            {
                let mut table = [0u16; #len];
                #(#chunks)*
                table
            }
        };
    }
    let mut runs = Vec::new();
    let mut at = 0;
    while at < transitions.len() {
        let value = transitions[at];
        let mut end = at + 1;
        while end < transitions.len()
            && end - at < usize::from(u16::MAX)
            && transitions[end] == value
        {
            end += 1;
        }
        let count = u16::try_from(end - at).expect("transition runs fit in u16");
        runs.extend_from_slice(&count.to_le_bytes());
        runs.extend_from_slice(&value.to_le_bytes());
        at = end;
    }
    // Sparse automata contain long dead-transition runs. Expand those during
    // const evaluation, retaining the same dense table and runtime table walk.
    if transitions.len() >= 256 && runs.len() <= transitions.len() {
        let encoded = Literal::byte_string(&runs);
        let len = Literal::usize_unsuffixed(transitions.len());
        return quote! {
            {
                let encoded: &[u8] = #encoded;
                let mut table = [0u16; #len];
                let mut input = 0;
                let mut output = 0;
                while input < encoded.len() {
                    let count = u16::from_le_bytes([encoded[input], encoded[input + 1]]) as usize;
                    let value = u16::from_le_bytes([encoded[input + 2], encoded[input + 3]]);
                    let end = output + count;
                    if value != 0 {
                        while output < end {
                            table[output] = value;
                            output += 1;
                        }
                    }
                    output = end;
                    input += 4;
                }
                table
            }
        };
    }
    let mut bytes = Vec::with_capacity(transitions.len() * 2);
    for value in transitions {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    let bytes = Literal::byte_string(&bytes);
    quote! { #rt::decode_u16s(#bytes) }
}

/// The literals a forward walk may search for instead of the exits of its idle
/// start states, from [`forward_start_literals`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct StartLiterals {
    pub(crate) literals: Vec<String>,
    /// Whether ASCII letters match in either case.
    pub(crate) ci: bool,
    /// Whether the literals replace the scanner of the table's [`IdleGroup`],
    /// rather than that of its single start state.
    pub(crate) group: bool,
    /// Whether rare nested starts keep byte scanning near the input's beginning.
    pub(crate) delayed: bool,
    /// The characters above `0x7f` that case-insensitively match a letter of a
    /// literal, which an ASCII-folding search cannot see.
    pub(crate) stops: Vec<char>,
    /// The most bytes a match may hold before its first character in `stops`.
    pub(crate) back: usize,
}

/// The literals a forward walk may search for instead of the exits of its
/// start state, when that state is idle in every context after the first byte,
/// or instead of the exits of its [`IdleGroup`] of start states.
///
/// A walk in such a state holds no partial match, so it is a fresh search from
/// that offset. Every match begins with one of the literals, so no match starts
/// before the next occurrence of one, and the walk may resume there in the same
/// state. A group walk resumes in the target of the last skipped byte instead,
/// which holds that byte's assertion context, and differs from the state an
/// unskipped walk reaches only in partial matches that began before the
/// occurrence and so can never complete. Each ASCII byte that leaves the state
/// must begin a literal, which also rules out an anchored table, whose start
/// state has no self loops. A byte above `0x7f` may leave it only to decode a
/// character of a `str` haystack, in which an ASCII literal always starts on a
/// character boundary, or in a table that `quit_non_ascii` never lets read one.
///
/// Case-insensitive literals are searched for with ASCII folding. A letter that
/// also matches a character above `0x7f` makes that search stop near each
/// occurrence of the character, unless the table never reads a byte above
/// `0x7f`. Such literals, and those of a group, replace only exits that stop a
/// scan often enough, by [`START_LITERAL_MIN_EXIT_WEIGHT`], to cost more than
/// the search.
pub(crate) fn forward_start_literals(
    root: &Node,
    d: &Dfa,
    bytes: bool,
    quit_non_ascii: bool,
) -> Option<StartLiterals> {
    const MAX_LITERALS: usize = 16;
    let start = d.starts[1];
    if start == DFA_DEAD {
        return None;
    }
    let single = d.starts[2] == start && d.starts[3] == start;
    let mut exits = [false; 256];
    let scans_first = if single {
        let row = usize::from(start) * d.class_count;
        for (byte, exit) in exits.iter_mut().enumerate() {
            *exit = d.trans[row + usize::from(d.byte_classes[byte])] != start;
        }
        d.starts[0] == start
    } else {
        let group = IdleGroup::analyze(d).filter(IdleGroup::contiguous)?;
        for (byte, exit) in exits.iter_mut().enumerate() {
            *exit = if byte < 0x80 {
                group.ascii >> byte & 1 != 0
            } else {
                group.upper >> (byte - 0x80) & 1 != 0
            };
        }
        group.states.contains(&d.starts[0])
    };
    let leading = if scans_first {
        super::analysis::leading_literal_set(root)
    } else {
        super::analysis::leading_literal_set_after_start(root)
    };
    let (mut literals, mut ci) = leading?;
    // Literals too short for the folding search are searched as their case
    // variants, unless a letter also folds to a character the variants miss.
    if ci
        && literals.len() > 1
        && !ci_teddy_holds(&literals)
        && let Some(variants) = ascii_case_variants(&literals, quit_non_ascii, MAX_LITERALS)
    {
        literals = variants;
        ci = false;
    }
    // A literal above `0x7f` is searched for as its UTF-8 bytes, which spell it
    // only in a `str` haystack, where each occurrence starts a character.
    let utf8 = !bytes && !ci && !quit_non_ascii;
    if literals.len() > MAX_LITERALS
        || literals
            .iter()
            .any(|literal| literal.len() < 2 || !(utf8 || literal.is_ascii()))
    {
        return None;
    }
    let (mut ascii, mut upper) = (0u128, 0u128);
    for (byte, _) in exits.iter().enumerate().filter(|(_, exit)| **exit) {
        if byte < 0x80 {
            ascii |= 1 << byte;
        } else {
            upper |= 1 << (byte - 0x80);
        }
    }
    let weight = exit_weight(ascii, upper);
    let clustered_folded_prefixes = ci
        && !single
        && !scans_first
        && literals.iter().any(|literal| {
            literals
                .iter()
                .any(|other| other.len() > literal.len() && other.ends_with(literal))
        });
    let single_group_literal = !single && !ci && literals.len() == 1 && literals[0].len() >= 4;
    let delayed = weight <= START_LITERAL_MIN_EXIT_WEIGHT
        && (clustered_folded_prefixes || single_group_literal);
    // A single start state's case-sensitive search pays even over rare exits.
    // Nested starts can exhaust byte-scan credit within one rejected word,
    // except a single multi-byte case-sensitive literal whose delayed search
    // switches to SIMD only past the short-haystack prefix.
    if weight <= START_LITERAL_MIN_EXIT_WEIGHT
        && (ci || !single)
        && !clustered_folded_prefixes
        && !single_group_literal
    {
        return None;
    }
    let mut stops = Vec::new();
    let mut leads = 0u128;
    let mut back = 0;
    if ci {
        if literals.len() > 1 && !ci_teddy_holds(&literals) {
            return None;
        }
        if !quit_non_ascii {
            for literal in &literals {
                for (index, c) in literal.chars().enumerate() {
                    for variant in crate::char_class::case_variants(c) {
                        if !variant.is_ascii() {
                            let mut utf8 = [0; 4];
                            let lead = variant.encode_utf8(&mut utf8).as_bytes()[0];
                            leads |= 1u128 << (lead - 0x80);
                            stops.push(variant);
                            back = back.max(index);
                        }
                    }
                }
            }
            stops.sort_unstable();
            stops.dedup();
        }
    }
    let leaves_only_into_literals = (u8::MIN..=u8::MAX).all(|byte| {
        !exits[usize::from(byte)]
            || (!byte.is_ascii() && (!bytes || quit_non_ascii || leads >> (byte - 0x80) & 1 != 0))
            || literals.iter().any(|literal| {
                let first = literal.as_bytes()[0];
                first == byte || (ci && first.eq_ignore_ascii_case(&byte))
            })
    });
    leaves_only_into_literals.then_some(StartLiterals {
        literals,
        ci,
        group: !single,
        delayed,
        stops,
        back,
    })
}

/// Every spelling of the case-insensitive `literals` under ASCII case, when
/// there are at most `max` and each covers all that its literal matches: no
/// letter also matches a character above `0x7f`, or the table never reads one.
fn ascii_case_variants(
    literals: &[String],
    quit_non_ascii: bool,
    max: usize,
) -> Option<Vec<String>> {
    let mut all: Vec<String> = Vec::new();
    for literal in literals {
        let mut variants = vec![String::with_capacity(literal.len())];
        for c in literal.chars() {
            if !c.is_ascii()
                || (!quit_non_ascii
                    && crate::char_class::case_variants(c).any(|variant| !variant.is_ascii()))
            {
                return None;
            }
            if c.is_ascii_alphabetic() {
                if all.len() + 2 * variants.len() > max {
                    return None;
                }
                variants = variants
                    .into_iter()
                    .flat_map(|prefix| {
                        [c.to_ascii_lowercase(), c.to_ascii_uppercase()].map(|case| {
                            let mut variant = prefix.clone();
                            variant.push(case);
                            variant
                        })
                    })
                    .collect();
            } else {
                for variant in &mut variants {
                    variant.push(c);
                }
            }
        }
        for variant in variants {
            if !all.contains(&variant) {
                all.push(variant);
            }
        }
    }
    Some(all)
}

/// Whether `CiTeddy::new` accepts `literals`: each holds a three-byte
/// fingerprint, and at most eight distinct ones exist when they need sharing.
fn ci_teddy_holds(literals: &[String]) -> bool {
    const FP: usize = 3;
    const MAX_LITS: usize = 8;
    if literals.iter().any(|literal| literal.len() < FP) {
        return false;
    }
    if literals.len() <= MAX_LITS {
        return true;
    }
    let mut fingerprints: Vec<[u8; FP]> = literals
        .iter()
        .map(|literal| array::from_fn(|index| literal.as_bytes()[index] | 0x20))
        .collect();
    fingerprints.sort_unstable();
    fingerprints.dedup();
    fingerprints.len() <= MAX_LITS
}

/// A scanner closure for a state whose exits `exit_scan` finds, which searches
/// for `start`'s literals instead.
fn start_literal_scanner(
    start: &StartLiterals,
    exit_scan: TokenStream,
    rt: &TokenStream,
) -> TokenStream {
    let literal_scan = literal_search(start, rt);
    let search = if start.stops.is_empty() {
        literal_scan
    } else {
        let count = Literal::usize_unsuffixed(start.stops.len());
        let needles = start.stops.iter().map(|stop| {
            let mut utf8 = [0; 4];
            Literal::byte_string(stop.encode_utf8(&mut utf8).as_bytes())
        });
        let back = Literal::usize_unsuffixed(start.back);
        let longest = start.literals.iter().map(String::len).max().unwrap_or(1);
        let reach = Literal::usize_unsuffixed(longest - 1);
        quote! {{
            static STOPS: #rt::OnceLock<[#rt::Substring; #count]> = #rt::OnceLock::new();
            let stops = STOPS.get_or_init(|| [#(#rt::Substring::new(#needles)),*]);
            let literal_scan = #literal_scan;
            let exit_scan = #exit_scan;
            move |bytes: &[u8], from: usize| {
                #rt::helpers::find_folded_start(
                    bytes,
                    from,
                    stops,
                    #back,
                    #reach,
                    &literal_scan,
                    &exit_scan,
                )
            }
        }}
    };
    if start.delayed {
        quote! {{
            let literal_scan = #search;
            let exit_scan = #exit_scan;
            move |bytes: &[u8], from: usize| {
                if from < 256 {
                    exit_scan(bytes, from)
                } else {
                    literal_scan(bytes, from)
                }
            }
        }}
    } else {
        search
    }
}

/// A scanner closure that finds the next occurrence of any of `start`'s
/// literals, folding ASCII case when they are case-insensitive.
fn literal_search(start: &StartLiterals, rt: &TokenStream) -> TokenStream {
    match (&*start.literals, start.ci) {
        ([literal], false) => {
            let needle = Literal::byte_string(literal.as_bytes());
            quote! {{
                static START_LITERAL: #rt::OnceLock<#rt::Substring> = #rt::OnceLock::new();
                let finder = START_LITERAL.get_or_init(|| #rt::Substring::new(#needle));
                move |bytes: &[u8], from: usize| finder.find(bytes, from)
            }}
        }
        ([literal], true) => {
            let needle = Literal::string(literal);
            quote! {{
                static START_LITERAL: #rt::OnceLock<#rt::CiSubstring> = #rt::OnceLock::new();
                let finder = START_LITERAL.get_or_init(|| #rt::CiSubstring::new(#needle));
                move |bytes: &[u8], from: usize| finder.find(bytes, from)
            }}
        }
        (literals, false) => {
            let literals = literals.iter().map(|literal| Literal::string(literal));
            quote! {{
                static START_LITERALS: #rt::OnceLock<#rt::Prefilter> = #rt::OnceLock::new();
                let finder = START_LITERALS
                    .get_or_init(|| #rt::Prefilter::new(&[#(#literals),*], false));
                move |bytes: &[u8], from: usize| finder.find(bytes, from)
            }}
        }
        (literals, true) => {
            let literals = literals.iter().map(|literal| Literal::string(literal));
            quote! {{
                static START_LITERALS: #rt::OnceLock<#rt::CiTeddy> = #rt::OnceLock::new();
                let finder = START_LITERALS.get_or_init(|| {
                    #rt::CiTeddy::new(&[#(#literals),*]).expect("start literals fit ci-Teddy")
                });
                move |bytes: &[u8], from: usize| finder.find(bytes, from).map(|(start, _)| start)
            }}
        }
    }
}

/// Renumber `d` so that the states its walks accelerate come last.
///
/// A walk then finds an entry into one of them by comparing the entry with
/// the state's name, which costs nothing in the loop that compares every entry
/// with a limit anyway. Marking those entries instead would make every walk
/// leave its loop for them, including the walks that have stopped
/// accelerating and the reverse walks that never do.
///
/// The walk's states go last, its start state after its single state, an idle
/// group after them with its own-scanned member last, and the count's state
/// before them all, so that a walk accelerating only the former does not stop
/// for the latter and the group's names stay consecutive. The walk's selection breaks ties toward
/// the highest state number, which these moves preserve, but the renumbered
/// table is still kept only if it selects the same walk states again and,
/// without an idle group, the same count state; otherwise the table is
/// returned unchanged and its encoding marks the entries as before.
pub(crate) fn number_accelerated_last(d: Dfa) -> Dfa {
    let walked = WalkAcceleration::select(&d);
    let counted = CountAcceleration::analyze(&d).map(|plan| plan.state());
    let mut last: Vec<u16> = counted.into_iter().collect();
    for state in walked.states() {
        if !last.contains(&state) {
            last.push(state);
        }
    }
    let states = d.eoi_match.len();
    let Ok(count) = u16::try_from(states) else {
        return d;
    };
    if last.is_empty()
        || last
            .iter()
            .rev()
            .zip((1..count).rev())
            .all(|(&state, expected)| state == expected)
    {
        return d;
    }
    let mut renamed = vec![0u16; states];
    let mut next = 1u16;
    for state in 1..count {
        if !last.contains(&state) {
            renamed[usize::from(state)] = next;
            next += 1;
        }
    }
    for &state in &last {
        renamed[usize::from(state)] = next;
        next += 1;
    }
    let mut trans = vec![0u16; d.trans.len()];
    let mut eoi_match = vec![false; states];
    for (state, &name) in renamed.iter().enumerate() {
        let name = usize::from(name);
        eoi_match[name] = d.eoi_match[state];
        let row = &d.trans[state * d.class_count..(state + 1) * d.class_count];
        for (slot, &entry) in trans[name * d.class_count..(name + 1) * d.class_count]
            .iter_mut()
            .zip(row)
        {
            *slot = renamed[usize::from(entry & !DFA_MATCH_FLAG)] | (entry & DFA_MATCH_FLAG);
        }
    }
    let renumbered = Dfa {
        byte_classes: d.byte_classes,
        class_count: d.class_count,
        trans,
        eoi_match,
        starts: d.starts.map(|state| renamed[usize::from(state)]),
        literal_start: d.literal_start,
    };
    let rename = |state: Option<u16>| state.map(|state| renamed[usize::from(state)]);
    let renamed_walk: Vec<u16> = walked
        .states()
        .map(|state| renamed[usize::from(state)])
        .collect();
    // A count state that a tie moves elsewhere is marked instead, as every
    // accelerated state outside the last ones is, so only the walk must agree.
    if WalkAcceleration::select(&renumbered)
        .states()
        .eq(renamed_walk)
        && (walked.group.is_some()
            || CountAcceleration::analyze(&renumbered).map(|plan| plan.state()) == rename(counted))
    {
        renumbered
    } else {
        d
    }
}

/// The most bytes below `0x80` that may leave an [`IdleGroup`] the walk
/// accelerates, beyond which its scans stop too often to pay.
const IDLE_GROUP_MAX_EXITS: u32 = 32;

/// The most summed [`byte_rank`] the exits of a start state may carry for a
/// walk to scan it beside a single state that is not one: one byte in sixteen
/// of the reference text, so that its scans skip sixteen bytes on average.
const START_SCAN_MAX_EXIT_WEIGHT: u32 = RANK_SCALE / 16;

/// The least summed [`byte_rank`] the exits of an idle group, or of a start
/// state with case-insensitive literals, must carry for a walk to search for
/// the literals instead: one byte in eight of the reference text. Below it, the
/// exits stop a scan too seldom for such a search to cost less.
const START_LITERAL_MIN_EXIT_WEIGHT: u32 = RANK_SCALE / 8;

/// Start states that a walk accelerates together with one scanner.
///
/// The group holds the start state that follows a byte that is neither a word
/// byte nor the terminator, and every start state into which some byte moves a
/// member. A byte stays in the group when every member reads it through an
/// unflagged entry into the same member, so the last byte a scan skips names
/// the state the walk is in. Every other byte is an exit.
#[derive(Clone, Debug)]
pub(super) struct IdleGroup {
    /// The members, in increasing order.
    states: Vec<u16>,
    /// The exits below `0x80`, bit `b` for byte `b`.
    ascii: u128,
    /// The exits at or above `0x80`, bit `b` for byte `0x80 + b`.
    upper: u128,
}

impl IdleGroup {
    pub(super) fn analyze(d: &Dfa) -> Option<Self> {
        let seed = d.starts[3];
        if seed == DFA_DEAD {
            return None;
        }
        let row = |state: u16| usize::from(state) * d.class_count;
        let mut states = vec![seed];
        let mut at = 0;
        while at < states.len() {
            let from = row(states[at]);
            for &target in &d.trans[from..from + d.class_count] {
                // A flagged entry differs from every state name.
                if target != DFA_DEAD && d.starts.contains(&target) && !states.contains(&target) {
                    states.push(target);
                }
            }
            at += 1;
        }
        if states.len() < 2 {
            return None;
        }
        states.sort_unstable();
        let stays: Vec<bool> = (0..d.class_count)
            .map(|class| {
                let target = d.trans[row(states[0]) + class];
                states.binary_search(&target).is_ok()
                    && states
                        .iter()
                        .all(|&state| d.trans[row(state) + class] == target)
            })
            .collect();
        let mut ascii = 0u128;
        let mut upper = 0u128;
        for byte in 0..=u8::MAX {
            if !stays[usize::from(d.byte_classes[usize::from(byte)])] {
                if byte < 128 {
                    ascii |= 1u128 << byte;
                } else {
                    upper |= 1u128 << (byte - 128);
                }
            }
        }
        (ascii.count_ones() <= IDLE_GROUP_MAX_EXITS).then_some(Self {
            states,
            ascii,
            upper,
        })
    }

    pub(super) fn states(&self) -> &[u16] {
        &self.states
    }

    /// The bytes below `0x80` on which no member leaves the group.
    pub(super) fn ascii_loops(&self) -> u128 {
        !self.ascii
    }

    /// Whether the members have consecutive names, which the runtime's range
    /// test for membership needs.
    pub(super) fn contiguous(&self) -> bool {
        self.states.windows(2).all(|pair| pair[1] == pair[0] + 1)
    }

    /// A scanner closure for the group's exits, which may skip every byte
    /// above `0x7f` when the walk reads `ascii_only` haystacks.
    pub(super) fn scanner(&self, ascii_only: bool, rt: &TokenStream) -> TokenStream {
        let find = if exit_weight(self.ascii, 0) <= FAR_SCAN_MAX_EXIT_WEIGHT {
            quote!(find_far)
        } else {
            quote!(find)
        };
        let ascii = Literal::u128_suffixed(self.ascii);
        let upper = Literal::u128_suffixed(if ascii_only { 0 } else { self.upper });
        quote! {
            |bytes: &[u8], from: usize| {
                static GROUP_EXITS: #rt::ByteClass = #rt::ByteClass::new(#ascii, #upper);
                GROUP_EXITS.#find(bytes, from)
            }
        }
    }
}

/// The states a forward walk accelerates: an idle group of start states, the
/// single state [`select_acceleration`] prefers outside it, and a member of the
/// group whose own exits are rarer than the group's.
pub(super) struct WalkAcceleration {
    pub(super) group: Option<IdleGroup>,
    pub(super) single: Option<(u16, Vec<u8>, bool)>,
    pub(super) member: Option<(u16, Vec<u8>, bool)>,
    /// Without a group, the start state scanned beside a `single` state that
    /// is not one, when its exits are rare enough to pay or the walk searches
    /// for its literals, or alone when there is no `single` state.
    pub(super) start: Option<(u16, Vec<u8>, bool)>,
    /// Whether `start` is scanned only because the walk searches for its
    /// literals. Its exits stop a byte scan too often, or no byte scan finds
    /// them, so the walk always searches.
    pub(super) start_by_literals: bool,
}

impl WalkAcceleration {
    pub(super) fn select(d: &Dfa) -> Self {
        let Some(group) = IdleGroup::analyze(d) else {
            let single = select_acceleration(d, &[]);
            // An unanchored walk spends most of its bytes in a start state, so
            // a single state elsewhere leaves that time unaccelerated.
            let mut start = single
                .as_ref()
                .filter(|(state, ..)| !d.starts.contains(state))
                .and_then(|_| select_keyed(d, |state| d.starts[1..].contains(&state)))
                .filter(|(_, _, exits, high)| {
                    let ascii = exits
                        .iter()
                        .fold(0u128, |mask, &byte| mask | (1u128 << byte));
                    exit_weight(ascii, if *high { u128::MAX } else { 0 })
                        <= START_SCAN_MAX_EXIT_WEIGHT
                })
                .map(|(_, state, exits, high)| (state, exits, high));
            let idle = d.starts[1];
            let start_by_literals = d.literal_start
                && start.is_none()
                && single.as_ref().is_none_or(|(state, ..)| *state != idle);
            if start_by_literals {
                let row = &d.trans[usize::from(idle) * d.class_count..][..d.class_count];
                let exits = (0..0x80u8)
                    .filter(|&byte| row[usize::from(d.byte_classes[usize::from(byte)])] != idle)
                    .collect();
                start = Some((idle, exits, high_exits(d, idle) != 0));
            }
            return Self {
                group: None,
                single,
                member: None,
                start,
                start_by_literals,
            };
        };
        // A member accelerated alone replaces the group only when it is
        // strictly preferred to every other state and leaves on fewer bytes.
        // Comparing keys rather than names keeps the choice when
        // `number_accelerated_last` renames the states.
        let inside = select_keyed(d, |state| group.states.binary_search(&state).is_ok());
        let outside = select_keyed(d, |state| group.states.binary_search(&state).is_err());
        if let Some((key, state, exits, high)) = &inside
            && outside.as_ref().is_none_or(|(other, ..)| key < other)
            && group.ascii.count_ones() as usize > exits.len()
        {
            return Self {
                group: None,
                single: Some((*state, exits.clone(), *high)),
                member: None,
                start: None,
                start_by_literals: false,
            };
        }
        // Otherwise that member keeps its own scanner within the group when
        // the bytes that leave it are rarer than those that leave the group.
        let member = inside
            .filter(|(_, _, exits, high)| {
                let ascii = exits
                    .iter()
                    .fold(0u128, |mask, &byte| mask | (1u128 << byte));
                exit_weight(ascii, if *high { u128::MAX } else { 0 })
                    < exit_weight(group.ascii, group.upper)
            })
            .map(|(_, state, exits, high)| (state, exits, high));
        Self {
            group: Some(group),
            single: outside.map(|(_, state, exits, high)| (state, exits, high)),
            member,
            start: None,
            start_by_literals: false,
        }
    }

    /// Every accelerated state once: the single state and the start state,
    /// then the group with its own-scanned member last, which keeps that
    /// member the highest-numbered one when `number_accelerated_last` renames
    /// them.
    pub(super) fn states(&self) -> impl Iterator<Item = u16> + '_ {
        let member = self.member.as_ref().map(|&(state, _, _)| state);
        self.single
            .iter()
            .chain(&self.start)
            .map(|&(state, _, _)| state)
            .chain(
                self.group
                    .iter()
                    .flat_map(|group| group.states.iter().copied())
                    .filter(move |&state| Some(state) != member),
            )
            .chain(member)
    }
}

/// Whether [`emit_table`]'s walk of `d`, given start literals, scans the
/// unanchored start state with them in every context after the first byte.
/// That walk is then a prefiltered search of its own, and walks the states
/// between candidates with the ordinary loop.
pub(super) fn walk_scans_start_literals(d: &Dfa) -> bool {
    let start = d.starts[1];
    if d.starts[2..].iter().any(|&other| other != start) {
        return false;
    }
    let plan = WalkAcceleration::select(d);
    if plan.group.as_ref().is_some_and(IdleGroup::contiguous) {
        return [&plan.single, &plan.member]
            .into_iter()
            .flatten()
            .any(|&(state, ..)| state == start);
    }
    if plan.start_by_literals {
        return true;
    }
    let Some((state, ..)) = select_acceleration(d, &[]) else {
        return false;
    };
    state == start
        || (plan.group.is_none()
            && plan.single.as_ref().is_some_and(|single| single.0 == state)
            && plan
                .start
                .as_ref()
                .is_some_and(|scanned| scanned.0 == start))
}

/// The summed [`byte_rank`] of the bytes a scanner stops on, `ascii` holding
/// bit `b` for byte `b` and `upper` bit `b` for byte `0x80 + b`.
fn exit_weight(ascii: u128, upper: u128) -> u32 {
    (0..=u8::MAX)
        .filter(|&byte| {
            if byte < 0x80 {
                ascii >> byte & 1 != 0
            } else {
                upper >> (byte - 0x80) & 1 != 0
            }
        })
        .map(|byte| u32::from(byte_rank(byte)))
        .sum()
}

/// The summed [`byte_rank`] of the bytes in a 256-bit set.
fn set_weight(set: [u128; 2]) -> u32 {
    (0..=u8::MAX)
        .filter(|&byte| set[usize::from(byte >> 7)] >> (byte & 0x7f) & 1 != 0)
        .map(|byte| u32::from(byte_rank(byte)))
        .sum()
}

/// The most buckets a `DfaExitPairs` table holds.
const MAX_EXIT_PAIR_BUCKETS: usize = 8;

/// Buckets of two-byte excursions from one state: the first bytes of each
/// bucket and the second bytes that bring the walk back after any of them.
type ExitPairBuckets = Vec<([u128; 2], [u128; 2])>;

/// The excursions from `state` that its scanner may skip, and their summed
/// weight, or `None` when they would skip under a quarter of its exits.
///
/// An excursion is an exit byte the state reads through an unflagged entry
/// into another live state, followed by a byte that state reads through an
/// unflagged entry back into `state`. The walk stands in `state` again after
/// the pair, as if both bytes had looped. A table that quits on every byte
/// above `0x7f` keeps none of them in either set.
fn exit_pairs(d: &Dfa, state: u16, quit_non_ascii: bool) -> Option<(ExitPairBuckets, u32)> {
    let width = d.class_count;
    let row = &d.trans[usize::from(state) * width..][..width];
    let mut members = vec![[0u128; 2]; width];
    let bytes = if quit_non_ascii {
        0..=0x7f
    } else {
        0..=u8::MAX
    };
    for byte in bytes {
        members[usize::from(d.byte_classes[usize::from(byte)])][usize::from(byte >> 7)] |=
            1 << (byte & 0x7f);
    }
    let total = set_weight([u128::MAX, if quit_non_ascii { 0 } else { u128::MAX }]);
    let mut exits = 0;
    let mut buckets: Vec<([u128; 2], [u128; 2])> = Vec::new();
    for (class, &entry) in row.iter().enumerate() {
        if entry == state || members[class] == [0; 2] {
            continue;
        }
        exits += set_weight(members[class]);
        if entry & DFA_MATCH_FLAG != 0 || entry == DFA_DEAD {
            continue;
        }
        let next = &d.trans[usize::from(entry) * width..][..width];
        let mut undo = [0u128; 2];
        for (class, &entry) in next.iter().enumerate() {
            if entry == state {
                undo[0] |= members[class][0];
                undo[1] |= members[class][1];
            }
        }
        if undo == [0; 2] {
            continue;
        }
        match buckets.iter_mut().find(|bucket| bucket.1 == undo) {
            Some(bucket) => {
                bucket.0[0] |= members[class][0];
                bucket.0[1] |= members[class][1];
            }
            None => buckets.push((members[class], undo)),
        }
    }
    let saving = |bucket: &([u128; 2], [u128; 2])| {
        u64::from(set_weight(bucket.0)) * u64::from(set_weight(bucket.1)) / u64::from(total.max(1))
    };
    buckets.sort_by_key(|bucket| Reverse(saving(bucket)));
    buckets.truncate(MAX_EXIT_PAIR_BUCKETS);
    let saved = u32::try_from(buckets.iter().map(saving).sum::<u64>()).unwrap_or(u32::MAX);
    (saved > 0 && saved.saturating_mul(4) >= exits).then_some((buckets, saved))
}

/// Scan for the exits of one state, stepping over the excursions `buckets`
/// admit. `exits` and `upper` hold its exits as [`state_scanner`] takes them,
/// and `skipped` the weight of the excursions.
///
/// Every exit the scan steps over is tested in place, so one vector pass
/// serves the excursions that come dense, such as spaces between words.
fn pair_scanner(
    buckets: &[([u128; 2], [u128; 2])],
    exits: &[u8],
    upper: u128,
    skipped: u32,
    rt: &TokenStream,
) -> TokenStream {
    let ascii = exits
        .iter()
        .fold(0u128, |mask, &byte| mask | (1u128 << byte));
    let far = exit_weight(ascii, 0).saturating_sub(skipped) <= FAR_SCAN_MAX_EXIT_WEIGHT;
    let stops = pair_stops(buckets, ascii, upper);
    if upper == 0 && !exits.is_empty() && exits.len() <= 3 && stops.is_none() {
        let members: Vec<_> = exits
            .iter()
            .map(|&byte| Literal::u8_suffixed(byte))
            .collect();
        let buckets_tokens = buckets.iter().map(|(first, second)| {
            let [f0, f1] = first.map(Literal::u128_suffixed);
            let [s0, s1] = second.map(Literal::u128_suffixed);
            quote!(([#f0, #f1], [#s0, #s1]))
        });
        if let Some((stop_ascii, high)) = pair_stop_class_dense(buckets, ascii, upper) {
            let ascii_lit = Literal::u128_suffixed(ascii);
            let stop_ascii = Literal::u128_suffixed(stop_ascii);
            return quote! {
                |bytes: &[u8], from: usize| {
                    static STATE_EXITS: #rt::ByteClass = #rt::ByteClass::new(#ascii_lit, 0u128);
                    static STOP_CLASS: #rt::ByteClass = #rt::ByteClass::new(#stop_ascii, 0u128);
                    static EXIT_PAIRS: #rt::helpers::DfaExitPairs =
                        #rt::helpers::DfaExitPairs::new(&[#(#buckets_tokens),*]);
                    let mut at = from;
                    let mut misses = 0u32;
                    while let ::core::option::Option::Some(found) =
                        #rt::find_byte_set(bytes, at, &[#(#members),*])
                    {
                        if !EXIT_PAIRS.admits(bytes, found) {
                            return ::core::option::Option::Some(found);
                        }
                        misses += 1;
                        if misses == 8 && bytes.len() - found >= 128 {
                            return STATE_EXITS.find_pair_class_where::<#far, #high>(
                                &STOP_CLASS,
                                bytes,
                                found + 1,
                                |pos: usize| !EXIT_PAIRS.admits(bytes, pos),
                            );
                        }
                        at = found + 1;
                    }
                    ::core::option::Option::None
                }
            };
        }
        return quote! {
            |bytes: &[u8], from: usize| {
                static EXIT_PAIRS: #rt::helpers::DfaExitPairs =
                    #rt::helpers::DfaExitPairs::new(&[#(#buckets_tokens),*]);
                let mut at = from;
                while let ::core::option::Option::Some(found) =
                    #rt::find_byte_set(bytes, at, &[#(#members),*])
                {
                    if !EXIT_PAIRS.admits(bytes, found) {
                        return ::core::option::Option::Some(found);
                    }
                    at = found + 1;
                }
                ::core::option::Option::None
            }
        };
    }
    let stop_class = if stops.is_none() {
        pair_stop_class(buckets, ascii, upper)
    } else {
        None
    };
    let (stop_static, find) = if let Some((next, high)) = stops {
        let next = next.map(Literal::u8_suffixed);
        (
            quote!(),
            quote!(find_pairs_where::<#far, #high>(bytes, from, [#(#next),*], accept)),
        )
    } else if let Some((stop_ascii, high)) = stop_class {
        let stop_ascii = Literal::u128_suffixed(stop_ascii);
        (
            quote!(static STOP_CLASS: #rt::ByteClass = #rt::ByteClass::new(#stop_ascii, 0u128);),
            quote!(find_pair_class_where::<#far, #high>(&STOP_CLASS, bytes, from, accept)),
        )
    } else {
        (quote!(), quote!(find_where::<#far, 2>(bytes, from, accept)))
    };
    let ascii = Literal::u128_suffixed(ascii);
    let upper = Literal::u128_suffixed(upper);
    let buckets = buckets.iter().map(|(first, second)| {
        let [f0, f1] = first.map(Literal::u128_suffixed);
        let [s0, s1] = second.map(Literal::u128_suffixed);
        quote!(([#f0, #f1], [#s0, #s1]))
    });
    quote! {
        |bytes: &[u8], from: usize| {
            static STATE_EXITS: #rt::ByteClass = #rt::ByteClass::new(#ascii, #upper);
            #stop_static
            static EXIT_PAIRS: #rt::helpers::DfaExitPairs =
                #rt::helpers::DfaExitPairs::new(&[#(#buckets),*]);
            let accept = |at: usize| !EXIT_PAIRS.admits(bytes, at);
            STATE_EXITS.#find
        }
    }
}

/// Dense-miss fallback variant of [`pair_stop_class`] used after a small
/// `find_byte_set` loop has already missed several consecutive times.
fn pair_stop_class_dense(
    buckets: &[([u128; 2], [u128; 2])],
    ascii: u128,
    upper: u128,
) -> Option<(u128, bool)> {
    let (firsts, stops) = buckets.iter().fold(
        ([0u128; 2], [0u128; 2]),
        |(firsts, stops), (first, second)| {
            (
                [firsts[0] | first[0], firsts[1] | first[1]],
                [stops[0] | !second[0], stops[1] | !second[1]],
            )
        },
    );
    if ascii & !firsts[0] != 0 || stops[0] == 0 || stops[0].count_ones() > 96 {
        return None;
    }
    let high = stops[1] != 0 || upper & !firsts[1] != 0;
    Some((stops[0], high))
}

/// When [`pair_stops`] declines because more than three ASCII bytes may stop
/// the excursion (for example `[A-Z]`), return `(stop_ascii, high)` for a
/// vectorized class-pair scan whenever every ASCII exit starts an excursion
/// and the stop class is selective enough to skip most exits in bulk.
fn pair_stop_class(
    buckets: &[([u128; 2], [u128; 2])],
    ascii: u128,
    upper: u128,
) -> Option<(u128, bool)> {
    let (firsts, stops) = buckets.iter().fold(
        ([0u128; 2], [0u128; 2]),
        |(firsts, stops), (first, second)| {
            (
                [firsts[0] | first[0], firsts[1] | first[1]],
                [stops[0] | !second[0], stops[1] | !second[1]],
            )
        },
    );
    if ascii & !firsts[0] != 0
        || stops[0] == 0
        || stops[0].count_ones() >= 64
        || set_weight([stops[0], 0]) > PAIR_STOP_CLASS_MAX_WEIGHT
    {
        return None;
    }
    let high = stops[1] != 0 || upper & !firsts[1] != 0;
    Some((stops[0], high))
}

/// Maximum summed [`byte_rank`] for the second-byte stop class in
/// [`pair_stop_class`].
const PAIR_STOP_CLASS_MAX_WEIGHT: u32 = RANK_SCALE / 3;

/// The bytes after an exit that may stop a pair scan, as
/// `ByteClass::find_pairs_where` takes them, when they are rare enough to
/// pass the other exits in bulk.
///
/// A byte may stop the scan after an exit when some bucket of the exit does
/// not admit it. Every exit below `0x80` must start an excursion, and the
/// bytes from `0x80` on, when any may stop it, all count as stops.
fn pair_stops(
    buckets: &[([u128; 2], [u128; 2])],
    ascii: u128,
    upper: u128,
) -> Option<([u8; 3], bool)> {
    let (firsts, stops) = buckets.iter().fold(
        ([0u128; 2], [0u128; 2]),
        |(firsts, stops), (first, second)| {
            (
                [firsts[0] | first[0], firsts[1] | first[1]],
                [stops[0] | !second[0], stops[1] | !second[1]],
            )
        },
    );
    if ascii & !firsts[0] != 0
        || stops[0].count_ones() > 3
        || set_weight([stops[0], 0]) > PAIR_STOP_MAX_WEIGHT
    {
        return None;
    }
    let high = stops[1] != 0 || upper & !firsts[1] != 0;
    let mut next = (0..=0x7f_u8).filter(|&byte| stops[0] >> byte & 1 != 0);
    let first = next.next().unwrap_or(0);
    let second = next.next().unwrap_or(first);
    Some(([first, second, next.next().unwrap_or(first)], high))
}

/// The most summed [`byte_rank`] the bytes that may stop a pair scan after an
/// exit may carry for the scan to test only the exits they follow.
const PAIR_STOP_MAX_WEIGHT: u32 = RANK_SCALE / 16;

pub(super) fn select_acceleration(d: &Dfa, excluded: &[u16]) -> Option<(u16, Vec<u8>, bool)> {
    select_keyed(d, |state| !excluded.contains(&state))
        .map(|(_, state, exits, high)| (state, exits, high))
}

/// How [`select_keyed`] ranks a state: a state with at most four exits below
/// `0x80` and none or all above it before any other, then fewer exits.
type AccelerationKey = (bool, u32, u32, bool, bool);

/// The admitted state a walk prefers to accelerate, with its rank, its exits
/// below `0x80`, and whether every byte above `0x7f` exits too.
///
/// Among equally ranked states the highest-numbered one wins, so the choice
/// survives `number_accelerated_last` moving it after the others.
fn select_keyed(
    d: &Dfa,
    admit: impl Fn(u16) -> bool,
) -> Option<(AccelerationKey, u16, Vec<u8>, bool)> {
    let mut best: Option<(AccelerationKey, u16, u128, bool)> = None;
    let mut ascii_members = [0u128; 256];
    let mut high_members = [0u16; 256];
    for byte in u8::MIN..=u8::MAX {
        let class = usize::from(d.byte_classes[usize::from(byte)]);
        if byte < 128 {
            ascii_members[class] |= 1u128 << byte;
        } else {
            high_members[class] += 1;
        }
    }
    for state in 1..d.eoi_match.len() {
        let Ok(state_id) = u16::try_from(state) else {
            break;
        };
        if !admit(state_id) {
            continue;
        }
        let row = &d.trans[state * d.class_count..(state + 1) * d.class_count];
        let mut exits = 0u128;
        let mut high_count = 0u16;
        for (class, &entry) in row.iter().enumerate() {
            if entry != state_id {
                exits |= ascii_members[class];
                high_count += high_members[class];
            }
        }
        let ascii_count = exits.count_ones();
        let ranges = (exits & !(exits << 1)).count_ones();
        let include_high = high_count == 128;
        let not_start = !d.starts.contains(&state_id);
        let candidate = if (high_count == 0 || include_high) && (1..=4).contains(&ascii_count) {
            Some((
                (false, ascii_count, 0, include_high, not_start),
                include_high,
            ))
        } else if (1..128).contains(&ascii_count) && ranges <= 8 {
            Some((
                (true, ascii_count, ranges, high_count > 0, not_start),
                high_count > 0,
            ))
        } else {
            None
        };
        if let Some((key, high)) = candidate
            && best.as_ref().is_none_or(|(other, ..)| key <= *other)
        {
            best = Some((key, state_id, exits, high));
        }
    }
    best.map(|(key, state, exits, high)| {
        let bytes = (0..128u8)
            .filter(|byte| exits & (1u128 << byte) != 0)
            .collect();
        (key, state, bytes, high)
    })
}

/// How [`emit_table`] lays out one direction's transitions for the runtime walk.
///
/// The runtime walk reads entries below [`limit`](Self::limit) without
/// inspecting them, so every entry it must inspect carries a flag bit that puts
/// it above the limit: [`DFA_MATCH_FLAG`] for an accepting transition, and
/// [`DFA_SPECIAL_FLAG`] for one into the dead state or into an accelerated state.
/// A state is named by its row offset when every offset fits below the flags,
/// which saves the walk a multiplication per byte. A larger table pads its rows
/// to a multiple of eight entries at most and names a state by its row offset
/// shifted right, which costs the walk no more than an unshifted name does.
#[derive(Clone, Copy, Debug)]
pub(super) struct TableEncoding {
    premultiplied: bool,
    /// How many low bits a name drops from its row offset.
    row_shift: u32,
    /// How many entries a row holds: the class count, padded to a multiple of
    /// `1 << row_shift`.
    stride: u16,
    limit: u16,
}

impl TableEncoding {
    /// The most low bits a name may drop from its row offset, which the
    /// largest scale of an x86 address keeps free.
    const MAX_ROW_SHIFT: u32 = 3;

    pub(super) fn of(d: &Dfa) -> Self {
        let last = d.eoi_match.len() - 1;
        let shifted = (0..=Self::MAX_ROW_SHIFT).find_map(|row_shift| {
            let stride = d.class_count.next_multiple_of(1 << row_shift);
            ((last * stride) >> row_shift <= usize::from(DFA_STATE_MASK))
                .then_some((row_shift, stride))
        });
        let (premultiplied, row_shift, stride) = match shifted {
            Some((row_shift, stride)) => (true, row_shift, stride),
            None => (false, 0, d.class_count),
        };
        let limit = if premultiplied {
            (last * stride) >> row_shift
        } else {
            last
        } + 1;
        Self {
            premultiplied,
            row_shift,
            stride: u16::try_from(stride).expect("at most 256 byte classes"),
            limit: u16::try_from(limit)
                .ok()
                .filter(|&limit| limit <= DFA_SPECIAL_FLAG)
                .expect("determinization bounds the state count below the flags"),
        }
    }

    /// The name the emitted tables use for `state`.
    pub(super) fn id(self, state: u16) -> u16 {
        if self.premultiplied {
            u16::try_from((usize::from(state) * usize::from(self.stride)) >> self.row_shift)
                .expect("a named row offset fits below the flags")
        } else {
            state
        }
    }

    pub(super) fn premultiplied(self) -> bool {
        self.premultiplied
    }

    pub(super) fn row_shift(self) -> u32 {
        self.row_shift
    }

    /// How many entries a row of the emitted table holds.
    pub(super) fn stride(self) -> usize {
        usize::from(self.stride)
    }

    pub(super) fn limit(self) -> u16 {
        self.limit
    }

    /// Enough entries that any byte class indexes the last row in bounds,
    /// which lets the compiler drop the walk's bounds check.
    pub(super) fn padded_len(self, d: &Dfa) -> usize {
        (d.eoi_match.len() - 1) * self.stride() + 256
    }

    /// The lowest state from which every state is in `accelerated`.
    ///
    /// [`number_accelerated_last`] puts the accelerated states there, so a walk
    /// finds an entry into one by comparing it with the state's name instead
    /// of by a mark that every other walk would also have to stop for.
    fn numbered_last(d: &Dfa, accelerated: &[u16]) -> usize {
        let mut first = d.eoi_match.len();
        while first > 1 && u16::try_from(first - 1).is_ok_and(|state| accelerated.contains(&state))
        {
            first -= 1;
        }
        first
    }

    /// The `accelerated_from` a walk that accelerates `walked` passes to the
    /// runtime, given the `accelerated` states the table was encoded for.
    ///
    /// This is the name of the lowest walked state among those numbered last,
    /// or [`DFA_SPECIAL_FLAG`] when the table marks entries into all of them.
    pub(super) fn accelerated_from(self, d: &Dfa, accelerated: &[u16], walked: &[u16]) -> u16 {
        let first = Self::numbered_last(d, accelerated);
        walked
            .iter()
            .copied()
            .filter(|&state| usize::from(state) >= first)
            .min()
            .map_or(DFA_SPECIAL_FLAG, |state| self.id(state))
    }

    /// The emitted transitions, marking entries into the dead state and into
    /// every `accelerated` state that is not numbered last, other than its own
    /// self loops.
    pub(super) fn transitions(self, d: &Dfa, accelerated: &[u16]) -> Vec<u16> {
        let first = Self::numbered_last(d, accelerated);
        let mut encoded = Vec::with_capacity(self.padded_len(d));
        for (source, row) in d.trans.chunks_exact(d.class_count).enumerate() {
            for &entry in row {
                let target = entry & !DFA_MATCH_FLAG;
                let special = target == DFA_DEAD
                    || (usize::from(target) != source
                        && usize::from(target) < first
                        && accelerated.contains(&target));
                encoded.push(
                    self.id(target)
                        | (entry & DFA_MATCH_FLAG)
                        | if special { DFA_SPECIAL_FLAG } else { 0 },
                );
            }
            // No byte class reads the padding.
            encoded.resize(
                encoded.len() + self.stride() - d.class_count,
                DFA_SPECIAL_FLAG,
            );
        }
        encoded.resize(self.padded_len(d), DFA_SPECIAL_FLAG);
        encoded
    }
}

/// The bytes above `0x7f` that leave `state`, bit `b` standing for byte
/// `0x80 + b`.
fn high_exits(d: &Dfa, state: u16) -> u128 {
    let row = &d.trans[usize::from(state) * d.class_count..][..d.class_count];
    (0x80..=u8::MAX)
        .filter(|&byte| row[usize::from(d.byte_classes[usize::from(byte)])] != state)
        .fold(0u128, |mask, byte| mask | 1u128 << (byte - 0x80))
}

/// The most summed [`byte_rank`] the exits below `0x80` of a scanned state may
/// carry for its scanner to skip the byte-at-a-time prefix: one byte in
/// sixteen, so that a scan is expected to pass the prefix anyway.
const FAR_SCAN_MAX_EXIT_WEIGHT: u32 = RANK_SCALE / 16;

/// A scanner closure for the exits of one state the walk accelerates, `upper`
/// holding its exits above `0x7f` as [`high_exits`] does.
fn state_scanner(exits: &[u8], upper: u128, rt: &TokenStream) -> TokenStream {
    if upper != 0 || exits.len() > 4 {
        let ascii = exits
            .iter()
            .fold(0u128, |mask, &byte| mask | (1u128 << byte));
        let ascii = Literal::u128_suffixed(ascii);
        let upper = Literal::u128_suffixed(upper);
        // `find_end_impl` only enters a state scanner with at least
        // `ACCELERATION_MIN_REST` bytes left and after its own scalar probe
        // (or proven long runs), so skip `ByteClass::find`'s 16-byte scalar prefix.
        return quote! {
            |bytes: &[u8], from: usize| {
                static STATE_EXITS: #rt::ByteClass = #rt::ByteClass::new(#ascii, #upper);
                STATE_EXITS.find_far(bytes, from)
            }
        };
    }
    let members: Vec<_> = exits
        .iter()
        .map(|&byte| Literal::u8_suffixed(byte))
        .collect();
    let scan = if exits.len() <= 3 {
        quote!(#rt::find_byte_set(bytes, from, &[#(#members),*]))
    } else {
        quote!(#rt::FixedByteSetScanner::new([#(#members),*]).find(bytes, from))
    };
    quote! {
        |bytes: &[u8], from: usize| {
            // Dense exits are cheaper to find one byte at a time than through
            // a vector scanner call.
            let prefix_end = (from + 8).min(bytes.len());
            let mut at = from;
            while at < prefix_end {
                if matches!(bytes[at], #(#members)|*) {
                    return ::core::option::Option::Some(at);
                }
                at += 1;
            }
            let from = prefix_end;
            #scan
        }
    }
}

/// Emit one direction's tables plus the borrow that ties them together.
///
/// `prefix` is `F` or `R`; the statics are named from it so the two directions
/// can sit in one module without a nested one, which would cost another item in
/// every expansion.
///
/// `start_literals` are a forward table's [`forward_start_literals`], which
/// replace the exit scanner of its start state when the walk accelerates it.
pub(super) fn emit_table(
    d: &Dfa,
    prefix: &str,
    quit_non_ascii: bool,
    start_literals: Option<&StartLiterals>,
    rt: &TokenStream,
    vis: &TokenStream,
) -> TokenStream {
    let classes = Ident::new(&format!("{prefix}_CLASSES"), Span::call_site());
    let trans = Ident::new(&format!("{prefix}_TRANS"), Span::call_site());
    let eoi = Ident::new(&format!("{prefix}_EOI"), Span::call_site());
    let starts = Ident::new(&format!("{prefix}_STARTS"), Span::call_site());
    let tables = Ident::new(
        &format!("{}_tables", prefix.to_lowercase()),
        Span::call_site(),
    );

    let plan = WalkAcceleration::select(d);
    let accelerated: Vec<u16> = plan
        .states()
        .chain(CountAcceleration::analyze(d).map(|plan| plan.state()))
        .collect();
    let encoding = TableEncoding::of(d);
    let encoded = encoding.transitions(d, &accelerated);

    let class_bytes = Literal::byte_string(&d.byte_classes);
    let transitions = emit_transitions(&encoded, rt);
    let eoi_bytes =
        Literal::byte_string(&d.eoi_match.iter().map(|&b| u8::from(b)).collect::<Vec<_>>());

    let trans_len = Literal::usize_unsuffixed(encoded.len());
    let eoi_len = Literal::usize_unsuffixed(d.eoi_match.len());
    let class_count = Literal::usize_unsuffixed(encoding.stride());
    let premultiplied = encoding.premultiplied();
    let row_shift = Literal::u32_unsuffixed(encoding.row_shift());
    let limit = Literal::u16_suffixed(encoding.limit());
    let starts_lits = d
        .starts
        .iter()
        .map(|&s| Literal::u16_suffixed(encoding.id(s)));
    let find_end = Ident::new(
        &format!("{}_find_end", prefix.to_lowercase()),
        Span::call_site(),
    );
    let is_match = Ident::new(
        &format!("{}_is_match", prefix.to_lowercase()),
        Span::call_site(),
    );
    let find_any_end = Ident::new(
        &format!("{}_find_any_end", prefix.to_lowercase()),
        Span::call_site(),
    );
    let probe_end = Ident::new(
        &format!("{}_probe_end", prefix.to_lowercase()),
        Span::call_site(),
    );
    let resume_any_end = Ident::new(
        &format!("{}_resume_any_end", prefix.to_lowercase()),
        Span::call_site(),
    );
    let find_end_ascii = Ident::new(
        &format!("{}_find_end_ascii", prefix.to_lowercase()),
        Span::call_site(),
    );
    let searches = Cell::new(false);
    let scanner_for =
        |state: u16, exits: &[u8], include_high: bool, literals: Option<&StartLiterals>| {
            // A table that quits on any byte above `0x7f` never walks one.
            let upper = if quit_non_ascii {
                0
            } else {
                high_exits(d, state)
            };
            debug_assert!(quit_non_ascii || (upper != 0) == include_high);
            let pairs = exit_pairs(d, state, quit_non_ascii);
            let scan = match pairs {
                Some((buckets, skipped)) => pair_scanner(&buckets, exits, upper, skipped, rt),
                None => state_scanner(exits, upper, rt),
            };
            match literals {
                Some(start) if !start.group && state == d.starts[1] => {
                    searches.set(true);
                    (start_literal_scanner(start, scan, rt), true)
                }
                _ => (scan, false),
            }
        };
    let walked: Vec<u16> = plan.states().collect();
    let accelerated_from =
        Literal::u16_suffixed(encoding.accelerated_from(d, &accelerated, &walked));
    let walk_with = |literals: Option<&StartLiterals>| {
        if let Some(group) = plan.group.as_ref().filter(|group| group.contiguous()) {
            let states = group.states();
            let first = Literal::u16_suffixed(encoding.id(states[0]));
            let last = Literal::u16_suffixed(encoding.id(states[states.len() - 1]));
            // A table that quits on any byte above `0x7f` never walks one.
            let mut group_scan = group.scanner(quit_non_ascii, rt);
            let group_literals = literals.filter(|start| start.group);
            if let Some(start) = group_literals {
                searches.set(true);
                group_scan = start_literal_scanner(start, group_scan, rt);
            }
            let (second, second_scan, second_uses_literals) = plan.single.as_ref().map_or_else(
                || {
                    (
                        Literal::u16_suffixed(DFA_DEAD),
                        quote!(|_: &[u8], _: usize| ::core::option::Option::None),
                        false,
                    )
                },
                |(state, exits, include_high)| {
                    let (scan, uses_literals) = scanner_for(*state, exits, *include_high, literals);
                    (
                        Literal::u16_suffixed(encoding.id(*state)),
                        scan,
                        uses_literals,
                    )
                },
            );
            // The group's literal search beats any member's own exits.
            let own_member = plan.member.as_ref().filter(|_| group_literals.is_none());
            let (member, member_scan, member_uses_literals) = own_member.map_or_else(
                || {
                    (
                        Literal::u16_suffixed(DFA_DEAD),
                        quote!(|_: &[u8], _: usize| ::core::option::Option::None),
                        false,
                    )
                },
                |(state, exits, include_high)| {
                    let (scan, uses_literals) = scanner_for(*state, exits, *include_high, literals);
                    (
                        Literal::u16_suffixed(encoding.id(*state)),
                        scan,
                        uses_literals,
                    )
                },
            );
            let skip_mask = Literal::u8_suffixed(
                u8::from(member_uses_literals)
                    | (u8::from(group_literals.is_some()) << 1)
                    | (u8::from(second_uses_literals) << 2),
            );
            quote! {
                #rt::helpers::find_end_accelerated_group::<EARLY, PROBE, #skip_mask>(
                    &walk_tables, bytes, from, terminator, budget, #accelerated_from,
                    (#first, #last, #group_scan),
                    (#member, #member_scan),
                    (#second, #second_scan),
                    cursor,
                )
            }
        } else if let Some((state, exits, include_high)) = select_acceleration(d, &[])
            .or_else(|| plan.start.clone().filter(|_| plan.start_by_literals))
        {
            let (scan, scan_uses_literals) = scanner_for(state, &exits, include_high, literals);
            let start = plan.start.as_ref().filter(|_| {
                plan.group.is_none() && plan.single.as_ref().is_some_and(|single| single.0 == state)
            });
            if let Some((start, start_exits, start_high)) = start {
                let accelerated_from = Literal::u16_suffixed(encoding.accelerated_from(
                    d,
                    &accelerated,
                    &[state, *start],
                ));
                let (start_scan, start_uses_literals) =
                    scanner_for(*start, start_exits, *start_high, literals);
                let state = Literal::u16_suffixed(encoding.id(state));
                let start = Literal::u16_suffixed(encoding.id(*start));
                let skip_mask = Literal::u8_suffixed(
                    (u8::from(scan_uses_literals) << 1) | (u8::from(start_uses_literals) << 2),
                );
                quote! {
                    #rt::helpers::find_end_accelerated_pair::<EARLY, PROBE, #skip_mask>(
                        &walk_tables, bytes, from, terminator, budget, #accelerated_from,
                        (#state, #scan),
                        (#start, #start_scan),
                        cursor,
                    )
                }
            } else {
                let accelerated_from =
                    Literal::u16_suffixed(encoding.accelerated_from(d, &accelerated, &[state]));
                let state = Literal::u16_suffixed(encoding.id(state));
                let skip_mask = Literal::u8_suffixed(u8::from(scan_uses_literals) << 1);
                quote! {
                    #rt::helpers::find_end_accelerated::<EARLY, PROBE, #skip_mask>(
                        &walk_tables, bytes, from, terminator, budget, #accelerated_from, #state,
                        #scan, cursor,
                    )
                }
            }
        } else {
            quote! {
                #rt::helpers::walk_end::<EARLY, PROBE>(
                    &walk_tables, bytes, from, terminator, budget, cursor,
                )
            }
        }
    };
    let searching = start_literals.map(|start| walk_with(Some(start)));
    let walk = match searching {
        // A start state that no byte scan pays for is cheaper to search even
        // over a short rest than to step.
        Some(searching)
            if searches.get()
                && (plan.start_by_literals
                    || start_literals.is_some_and(|start| start.delayed)) =>
        {
            searching
        }
        Some(searching) if searches.get() => {
            let plain = walk_with(None);
            quote! {
                // A literal search pays for its setup only over a longer rest.
                if bytes.len().saturating_sub(from) < 256 {
                    #plain
                } else {
                    #searching
                }
            }
        }
        _ => walk_with(None),
    };
    let walk_ident = Ident::new(
        &format!("{}_walk", prefix.to_lowercase()),
        Span::call_site(),
    );
    quote! {
        static #classes: [u8; 256] = #rt::decode_classes(#class_bytes);
        #[allow(
            long_running_const_eval,
            reason = "decode generated DFA transition table at compile time"
        )]
        static #trans: [u16; #trans_len] = #transitions;
        static #eoi: [bool; #eoi_len] = #rt::decode_flags(#eoi_bytes);
        static #starts: [u16; 4] = [ #( #starts_lits ),* ];

        #[inline]
        #vis fn #tables() -> #rt::DfaTables<'static> {
            #rt::DfaTables {
                byte_classes: &#classes,
                class_count: #class_count,
                trans: &#trans,
                eoi_match: &#eoi,
                starts: &#starts,
                quit_non_ascii: #quit_non_ascii,
                premultiplied: #premultiplied,
                row_shift: #row_shift,
                ordinary_limit: #limit,
            }
        }

        /// A `PROBE` walk steps at most `budget` bytes and returns
        /// `DfaOutcome::Quit` when it is still undecided, after it stores in
        /// `cursor` where it stopped. Another walk starts from `cursor`.
        /// An `ASCII` walk trusts its caller that `bytes` is ASCII, so it
        /// does not check again.
        #[inline]
        fn #walk_ident<const EARLY: bool, const PROBE: bool, const ASCII: bool>(
            bytes: &[u8],
            from: usize,
            terminator: u8,
            budget: usize,
            cursor: ::core::option::Option<&mut #rt::helpers::DfaCursor>,
        ) -> #rt::DfaOutcome {
            let mut walk_tables = #tables();
            walk_tables.quit_non_ascii &= !ASCII;
            #walk
        }

        #[inline]
        #vis fn #find_end(bytes: &[u8], from: usize, terminator: u8) -> #rt::DfaOutcome {
            #walk_ident::<false, false, false>(
                bytes, from, terminator, usize::MAX, ::core::option::Option::None,
            )
        }

        /// The forward end search over a haystack the caller proved ASCII,
        /// which a count calls once per match without checking it again.
        #[inline]
        #vis fn #find_end_ascii(bytes: &[u8], from: usize, terminator: u8) -> #rt::DfaOutcome {
            debug_assert!(bytes.is_ascii());
            #walk_ident::<false, false, true>(
                bytes, from, terminator, usize::MAX, ::core::option::Option::None,
            )
        }

        #[inline]
        #vis fn #find_any_end(bytes: &[u8], from: usize, terminator: u8) -> #rt::DfaOutcome {
            #walk_ident::<true, false, false>(
                bytes, from, terminator, usize::MAX, ::core::option::Option::None,
            )
        }

        #[inline]
        #vis fn #probe_end(
            bytes: &[u8],
            from: usize,
            terminator: u8,
            budget: usize,
            cursor: &mut #rt::helpers::DfaCursor,
        ) -> #rt::DfaOutcome {
            #walk_ident::<true, true, false>(
                bytes, from, terminator, budget, ::core::option::Option::Some(cursor),
            )
        }

        /// Goes on from where `#probe_end` stopped undecided, as
        /// `#find_any_end` would from the probe's start.
        #[inline]
        #vis fn #resume_any_end(
            bytes: &[u8],
            mut cursor: #rt::helpers::DfaCursor,
            terminator: u8,
        ) -> #rt::DfaOutcome {
            #walk_ident::<true, false, false>(
                bytes, 0, terminator, usize::MAX, ::core::option::Option::Some(&mut cursor),
            )
        }

        #[inline]
        #vis fn #is_match(bytes: &[u8], from: usize, terminator: u8) -> bool {
            matches!(#find_any_end(bytes, from, terminator), #rt::DfaOutcome::Found(_))
        }
    }
}
