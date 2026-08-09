use proc_macro2::{Literal, TokenStream};
use quote::quote;

use super::super::EmitContext;
use super::super::analysis::{literal_needle, readable_ascii_mask};
use super::super::byte_rank;
use super::super::dfa::emit_table;
use super::super::heuristics::literal_density;
use crate::ast::{Node, SingleUnit};
use crate::dfa::{Dfa, compile_prefix_reverse};

/// A count that searches for a literal every match holds after its prefix,
/// walks back over the prefix to find the start, and walks forward from there.
///
/// The prefix cannot read the literal's first byte. So no match starts before
/// the start the walk back recovers, and the walks back cross no occurrence,
/// which keeps the count linear in the haystack.
pub(in crate::emit) struct ReverseInnerCount {
    literal: Vec<u8>,
    prefix: Dfa,
}

impl ReverseInnerCount {
    /// The rarest literal, by the calibrated density model, that some part of
    /// the pattern's top-level concatenation begins with, and whose prefix
    /// can be walked back.
    pub(in crate::emit) fn detect(opts: &EmitContext) -> Option<Self> {
        let mut parts = Vec::new();
        flatten(opts.programs.root()?, &mut parts);
        let mut best: Option<(u32, Self)> = None;
        for split in 1..parts.len() {
            let Some(literal) = leading_literal(&parts[split..]) else {
                continue;
            };
            let density = literal_density(&literal);
            if best
                .as_ref()
                .is_some_and(|(incumbent, _)| *incumbent <= density)
            {
                continue;
            }
            let prefix =
                Node::Concatenate(parts[..split].iter().map(|&part| part.clone()).collect());
            if walks_most_gaps(&prefix, density) {
                continue;
            }
            let literal = literal_needle(opts.bytes, &literal);
            if let Some(prefix) =
                compile_prefix_reverse(&prefix, literal[0], opts.line_terminator, opts.bytes)
            {
                best = Some((density, Self { literal, prefix }));
            }
        }
        best.map(|(_, plan)| plan)
    }

    /// The first byte of the literal.
    pub(in crate::emit) fn first_byte(&self) -> u8 {
        self.literal[0]
    }

    /// The count, after `guards`, over the forward table's `count_f_find_end`.
    pub(in crate::emit) fn emit_count(
        &self,
        opts: &EmitContext,
        guards: &TokenStream,
    ) -> TokenStream {
        let rt = &opts.runtime_path;
        let tables = emit_table(&self.prefix, "COUNT_RI", false, None, rt, &quote! {});
        let find_literal = if let [byte] = self.literal[..] {
            let byte = Literal::u8_suffixed(byte);
            quote!(#rt::find_byte_set(bytes, from, &[#byte]))
        } else {
            let literal = Literal::byte_string(&self.literal);
            quote! {{
                static COUNT_INNER: #rt::OnceLock<#rt::Substring> = #rt::OnceLock::new();
                COUNT_INNER
                    .get_or_init(|| #rt::Substring::new(#literal))
                    .find(bytes, from)
            }}
        };
        quote! {
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #guards
                #tables
                #rt::helpers::count_reverse_inner(
                    &count_ri_tables(),
                    bytes,
                    MIN_LEN,
                    COUNT_TERMINATOR,
                    |bytes: &[u8], from: usize| #find_literal,
                    |bytes: &[u8], from: usize| {
                        match count_f_find_end(bytes, from, COUNT_TERMINATOR) {
                            #rt::DfaOutcome::Found(end) => {
                                debug_assert!(end > from);
                                ::core::option::Option::Some(end)
                            }
                            #rt::DfaOutcome::NoMatch => ::core::option::Option::None,
                            #rt::DfaOutcome::Quit => {
                                unreachable!("nonquitting DFA returned Quit");
                            }
                        }
                    },
                )
            }
        }
    }
}

/// Fixed-point scale of [`expected_walk`], in steps per byte.
const WALK_SCALE: u64 = 16;

/// Whether the walk back over `prefix` from each occurrence of a literal of
/// `density` is expected to cover more than a quarter of the text between
/// occurrences. Such a walk costs more than the forward search it replaces,
/// as `[^\n]*` before `\n` does by walking back over every whole line.
fn walks_most_gaps(prefix: &Node, density: u32) -> bool {
    let total: u64 = (0..0x80u8).map(|byte| u64::from(byte_rank(byte))).sum();
    expected_walk(prefix, total).saturating_mul(4 * u64::from(density.max(1))) > total * WALK_SCALE
}

/// The expected length, in [`WALK_SCALE`] steps, of a match of `node` in
/// text with the calibrated byte frequencies, whose ASCII ranks sum to
/// `total`. An unbounded run lasts until the first byte outside its class.
fn expected_walk(node: &Node, total: u64) -> u64 {
    let repeat = |node: &Node, each: u64, min: u32, max: u32| {
        let run = readable_ascii_mask(node).map_or(u64::MAX, |mask| {
            let weight: u64 = (0..0x80u8)
                .filter(|&byte| (mask >> byte) & 1 != 0)
                .map(|byte| u64::from(byte_rank(byte)))
                .sum();
            (weight * WALK_SCALE)
                .checked_div(total.saturating_sub(weight))
                .unwrap_or(u64::MAX)
        });
        each.saturating_mul(u64::from(min))
            .saturating_add(run.min(each.saturating_mul(u64::from(max - min))))
    };
    match node {
        Node::Empty
        | Node::Nothing
        | Node::Anchor(_)
        | Node::Boundary(_)
        | Node::MatchStartReset
        | Node::Lookaround { .. } => 0,
        Node::One(_) | Node::Notone(_) | Node::Set(_) => WALK_SCALE,
        Node::Multi(literal) => literal.len() as u64 * WALK_SCALE,
        Node::SingleLoop { min, max, .. } => repeat(node, WALK_SCALE, *min, *max),
        Node::Loop {
            child, min, max, ..
        } => repeat(child, expected_walk(child, total), *min, *max),
        Node::Capture { child, .. } | Node::Atomic(child) => expected_walk(child, total),
        Node::Concatenate(children) => children.iter().fold(0, |sum, child| {
            sum.saturating_add(expected_walk(child, total))
        }),
        Node::Alternate(children) => children
            .iter()
            .map(|child| expected_walk(child, total))
            .max()
            .unwrap_or(0),
        _ => u64::MAX,
    }
}

/// The top-level concatenation of `node`, looking through groups, which
/// cannot change whether or where a match occurs.
fn flatten<'a>(node: &'a Node, parts: &mut Vec<&'a Node>) {
    match node {
        Node::Concatenate(children) => {
            for child in children {
                flatten(child, parts);
            }
        }
        Node::Capture { child, .. } => flatten(child, parts),
        _ => parts.push(node),
    }
}

/// The literal that every match of `parts` begins with: the run of literal
/// parts at its head, or else the literal the first part must begin with.
fn leading_literal(parts: &[&Node]) -> Option<String> {
    let mut literal = String::new();
    for part in parts {
        match part {
            Node::One(c) => literal.push(*c),
            Node::Multi(s) => literal.push_str(s),
            _ if literal.is_empty() => return required_leading_literal(part),
            _ => break,
        }
    }
    (!literal.is_empty()).then_some(literal)
}

fn required_leading_literal(node: &Node) -> Option<String> {
    match node {
        Node::One(c) => Some(c.to_string()),
        Node::Multi(s) => (!s.is_empty()).then(|| s.clone()),
        Node::SingleLoop {
            unit: SingleUnit::One(c),
            min,
            ..
        } if *min > 0 => Some(c.to_string()),
        Node::Loop { child, min, .. } if *min > 0 => required_leading_literal(child),
        Node::Capture { child, .. } => required_leading_literal(child),
        Node::Concatenate(children) => {
            let mut literal = String::new();
            for child in children {
                match child {
                    Node::One(c) => literal.push(*c),
                    Node::Multi(s) => literal.push_str(s),
                    _ if literal.is_empty() => return required_leading_literal(child),
                    _ => break,
                }
            }
            (!literal.is_empty()).then_some(literal)
        }
        _ => None,
    }
}
