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

use proc_macro2::{Ident, Literal, Span, TokenStream};
use quote::quote;

use super::analysis::{
    anchored_to_start, first_chars, fixed_byte_width, node_nullable, unit_to_class,
};
use super::generated_attr::{default_derives, default_doc, describe_pattern, generated_code_attr};
use super::heuristics::{ascii_member_ranges, firstset_utf8_needles, single_class_ascii_bytes};
use super::regex::{
    EmitContext, RegexImplShape, capture_names_array, emit_push_type, emit_regex_impl,
};
use crate::ast::{LoopKind, Node};
use crate::dfa::{CompiledDfa, Dfa};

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

fn position_independent(root: &Node, allow_commits: bool) -> bool {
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
    fn last_byte(root: &Node) -> Option<u8> {
        match root {
            Node::One(character) if character.is_ascii() => Some(*character as u8),
            Node::Multi(literal) => literal.as_bytes().last().copied().filter(u8::is_ascii),
            Node::Capture { child, .. } | Node::Atomic(child) => last_byte(child),
            Node::Concatenate(children) => children.last().and_then(last_byte),
            _ => None,
        }
    }
    if !position_independent(root, false) {
        return None;
    }
    let byte = Literal::u8_suffixed(last_byte(root)?);
    let rt = &opts.runtime_path;
    Some(quote! {
        let ::core::option::Option::Some(last) = #rt::last_byte_from(bytes, 0, #byte) else {
            #absent
        };
        // No assertion observes the omitted tail, and no match can end there.
        let bytes = &bytes[..=last];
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

/// Emit a matcher whose search is a table walk.
pub(super) fn emit_dfa(
    dfa: &CompiledDfa,
    root: &Node,
    opts: &EmitContext,
    required_byte: Option<u8>,
    suffix_guard: TokenStream,
    tables: &DfaTableSource<'_>,
    selected_count: Option<&TokenStream>,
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

    let tables = emit_dfa_tables(dfa, rt, tables);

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
    let is_match = selected_count
        .is_none()
        .then(|| {
            quote! {
                pub fn run_is_match(bytes: &[u8], from: usize) -> bool {
                    #boolean_required_guard
                    #boolean_search
                }
            }
        })
        .unwrap_or_default();
    let selected_count = selected_count.cloned().unwrap_or_else(|| {
        let utf8 = !opts.bytes;
        // Count retains its original unfiltered driver, including dense inputs.
        quote! {
            pub fn count(bytes: &[u8]) -> usize {
                #rt::count_matches::<NCAPS, _>(bytes, #utf8, MIN_LEN, run_from, true)
            }
        }
    });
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
            #selected_count
            #is_match

            pub fn run_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {

                #suffix_guard
                #required_guard
                #span_search
            }

            pub fn run_find_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                #public_search
            }

            pub fn run_captures_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                #public_search
            }

        }

        #regex_impl
        #push_type
    }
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
    let fwd = emit_table(&dfa.forward, "F", dfa.quit_non_ascii, rt, vis);
    let rev = emit_table(&dfa.reverse, "R", dfa.quit_non_ascii, rt, vis);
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
        256 + d.trans.len() * size_of::<u16>()
            + d.eoi_match.len()
            + d.starts.len() * size_of::<u16>()
    }
    one(&dfa.forward) + one(&dfa.reverse) + size_of::<u8>()
}

/// Bound code growth while replacing class lookup with exact transition predicates.
fn emit_transition_dispatch(d: &Dfa) -> Option<TokenStream> {
    if d.eoi_match.len() > 16 {
        return None;
    }
    let mut arms = Vec::new();
    let mut range_count = 0;
    for state in 1..d.eoi_match.len() {
        let mut groups = std::collections::BTreeMap::<u16, Vec<(u8, u8)>>::new();
        for byte in u8::MIN..=u8::MAX {
            let entry =
                d.trans[state * d.class_count + usize::from(d.byte_classes[usize::from(byte)])];
            let ranges = groups.entry(entry).or_default();
            if let Some((_, end)) = ranges.last_mut()
                && end.checked_add(1) == Some(byte)
            {
                *end = byte;
            } else {
                ranges.push((byte, byte));
            }
        }
        let default = *groups
            .iter()
            .max_by_key(|(_, ranges)| {
                ranges
                    .iter()
                    .map(|&(start, end)| usize::from(end) - usize::from(start) + 1)
                    .sum::<usize>()
            })?
            .0;
        groups.remove(&default);
        range_count += groups.values().map(Vec::len).sum::<usize>();
        if range_count > 64 {
            return None;
        }
        let cases = groups.into_iter().map(|(entry, ranges)| {
            let entry = Literal::u16_suffixed(entry);
            let starts = ranges.iter().map(|&(start, _)| Literal::u8_suffixed(start));
            let ends = ranges.iter().map(|&(_, end)| Literal::u8_suffixed(end));
            quote!(#(#starts..=#ends)|* => #entry,)
        });
        let state = Literal::usize_unsuffixed(state);
        let default = Literal::u16_suffixed(default);
        arms.push(quote! {
            #state => match byte {
                #(#cases)*
                _ => #default,
            },
        });
    }
    Some(quote! {
        |state, byte| match state {
            #(#arms)*
            _ => 0u16,
        }
    })
}

fn emit_transitions(transitions: &[u16], rt: &TokenStream) -> TokenStream {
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
                    while output < end {
                        table[output] = value;
                        output += 1;
                    }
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

/// Emit one direction's tables plus the borrow that ties them together.
///
/// `prefix` is `F` or `R`; the statics are named from it so the two directions
/// can sit in one module without a nested one, which would cost another item in
/// every expansion.
pub(super) fn emit_table(
    d: &Dfa,
    prefix: &str,
    quit_non_ascii: bool,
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

    let class_bytes = Literal::byte_string(&d.byte_classes);
    let transitions = emit_transitions(&d.trans, rt);
    let eoi_bytes =
        Literal::byte_string(&d.eoi_match.iter().map(|&b| u8::from(b)).collect::<Vec<_>>());

    let trans_len = Literal::usize_unsuffixed(d.trans.len());
    let eoi_len = Literal::usize_unsuffixed(d.eoi_match.len());
    let class_count = Literal::usize_unsuffixed(d.class_count);
    let starts_lits = d.starts.iter().map(|&s| Literal::u16_suffixed(s));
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
    let acceleration = (1..d.eoi_match.len())
        .filter_map(|state| {
            let state_id = u16::try_from(state).ok()?;
            let exits: Vec<u8> = (u8::MIN..=u8::MAX)
                .filter(|&byte| {
                    d.trans[state * d.class_count + usize::from(d.byte_classes[usize::from(byte)])]
                        != state_id
                })
                .collect();
            let ascii_count = exits.iter().take_while(|&&byte| byte < 128).count();
            let high_count = exits.len() - ascii_count;
            let include_high = high_count == 128;
            ((high_count == 0 || include_high) && (1..=4).contains(&ascii_count))
                .then(|| (state_id, exits[..ascii_count].to_vec(), include_high))
        })
        .min_by_key(|(state, exits, high)| (exits.len(), *high, !d.starts.contains(state)))
        .or_else(|| {
            (1..d.eoi_match.len())
                .filter_map(|state| {
                    let state = u16::try_from(state).ok()?;
                    let exits: Vec<u8> = (u8::MIN..=u8::MAX)
                        .filter(|&byte| {
                            d.trans[usize::from(state) * d.class_count
                                + usize::from(d.byte_classes[usize::from(byte)])]
                                != state
                        })
                        .collect();
                    let ascii_count = exits.iter().take_while(|&&byte| byte < 128).count();
                    let ranges = ascii_member_ranges(|byte| {
                        exits[..ascii_count].binary_search(&byte).is_ok()
                    });
                    // Stop at every high byte even when some would also loop.
                    // Only the proven ASCII self transitions are skipped.
                    ((1..128).contains(&ascii_count) && ranges.len() <= 8).then(|| {
                        (
                            state,
                            exits[..ascii_count].to_vec(),
                            exits.len() > ascii_count,
                            ranges.len(),
                        )
                    })
                })
                .min_by_key(|(state, exits, high, ranges)| {
                    (exits.len(), *ranges, *high, !d.starts.contains(state))
                })
                .map(|(state, exits, high, _)| (state, exits, high))
        });
    let walk = if let Some((state, exits, include_high)) = acceleration {
        let state = Literal::u16_suffixed(state);
        let members: Vec<_> = exits
            .iter()
            .map(|&byte| Literal::u8_suffixed(byte))
            .collect();
        let ranges = if exits.len() > 4 {
            ascii_member_ranges(|byte| exits.binary_search(&byte).is_ok())
        } else {
            exits.iter().map(|&byte| (byte, byte)).collect()
        };
        let lower: Vec<_> = ranges
            .iter()
            .map(|&(lo, _)| Literal::u8_suffixed(lo))
            .collect();
        let upper: Vec<_> = ranges
            .iter()
            .map(|&(_, hi)| Literal::u8_suffixed(hi))
            .collect();
        let scan = if include_high || exits.len() > 4 {
            quote! {
                {
                    static SCANNER: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                    SCANNER.get_or_init(|| {
                        #rt::RangeScanner::new(&[#((#lower, #upper)),*], #include_high)
                    }).find(bytes, from)
                }
            }
        } else if exits.len() <= 3 {
            quote!(#rt::find_byte_set(bytes, from, &[#(#members),*]))
        } else {
            quote!(#rt::FixedByteSetScanner::new([#(#members),*]).find(bytes, from))
        };
        quote! {
            #rt::helpers::find_end_accelerated::<EARLY>(
                &#tables(), bytes, from, terminator, #state,
                |bytes, from| {
                    if (#include_high && bytes[from] >= 128)
                        || matches!(bytes[from], #(#lower..=#upper)|*) {
                        ::core::option::Option::Some(from)
                    } else {
                        #scan
                    }
                },
            )
        }
    } else if let Some(transition) = emit_transition_dispatch(d) {
        quote! {
            #rt::helpers::find_end_dispatched::<EARLY>(
                &#tables(), bytes, from, terminator, #transition,
            )
        }
    } else {
        quote! {
            if EARLY {
                #rt::helpers::find_any_end(&#tables(), bytes, from, terminator)
            } else {
                #rt::helpers::find_end(&#tables(), bytes, from, terminator)
            }
        }
    };
    let walk_ident = Ident::new(
        &format!("{}_walk", prefix.to_lowercase()),
        Span::call_site(),
    );
    quote! {
        static #classes: [u8; 256] = #rt::decode_classes(#class_bytes);
        #[allow(long_running_const_eval)]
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
            }
        }

        #[inline]
        fn #walk_ident<const EARLY: bool>(bytes: &[u8], from: usize, terminator: u8) -> #rt::DfaOutcome {
            #walk
        }

        #[inline]
        #vis fn #find_end(bytes: &[u8], from: usize, terminator: u8) -> #rt::DfaOutcome {
            #walk_ident::<false>(bytes, from, terminator)
        }

        #[inline]
        #vis fn #find_any_end(bytes: &[u8], from: usize, terminator: u8) -> #rt::DfaOutcome {
            #walk_ident::<true>(bytes, from, terminator)
        }

        #[inline]
        #vis fn #is_match(bytes: &[u8], from: usize, terminator: u8) -> bool {
            matches!(#find_any_end(bytes, from, terminator), #rt::DfaOutcome::Found(_))
        }
    }
}
