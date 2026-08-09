use proc_macro2::{Ident, Literal, Span, TokenStream};
use quote::quote;

use super::super::EmitContext;
use super::super::analysis::unit_to_class;
use super::super::heuristics::ascii_member_ranges;
use super::super::scan::{class_ascii_membership_exact, class_matches_no_non_ascii};
use super::segmented_scalar::{ascii_test, peel};
use crate::ast::{INFINITE, LoopKind, Node, SingleUnit};
use crate::char_class::CharClass;

pub(in crate::emit) struct AsciiPrefixRunsCount {
    branches: Vec<(Vec<CharClass>, CharClass, u32)>,
    starts: Vec<u128>,
}

impl AsciiPrefixRunsCount {
    pub(in crate::emit) fn analyze(root: &Node) -> Option<Self> {
        let Node::Concatenate(parts) = peel(root) else {
            return None;
        };
        let [head, body] = parts.as_slice() else {
            return None;
        };
        let Node::SingleLoop {
            unit,
            min: 0,
            max: 1,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        } = peel(head)
        else {
            return None;
        };
        let head = ascii_mask(&unit_to_class(unit))?;
        if !matches!(peel(body), Node::Alternate(_)) {
            return None;
        }
        let mut branches = Vec::new();
        let mut starts = Vec::new();
        for nodes in alternatives(peel(body), true)? {
            let (run, prefix) = nodes.split_last()?;
            let Node::SingleLoop {
                unit,
                min: min @ 0..=1,
                max: INFINITE,
                kind: LoopKind::Greedy | LoopKind::Atomic,
            } = run
            else {
                return None;
            };
            let class = unit_to_class(unit);
            ascii_mask(&class)?;
            let mut units = Vec::new();
            for node in prefix {
                match node {
                    Node::One(character) => units.push(unit_to_class(&SingleUnit::One(*character))),
                    Node::Set(class) => units.push(class.clone()),
                    Node::Multi(text) if text.is_ascii() => {
                        units.extend(
                            text.chars()
                                .map(|character| unit_to_class(&SingleUnit::One(character))),
                        );
                    }
                    _ => return None,
                }
                if units.len() > 4 {
                    return None;
                }
            }
            for unit in &units {
                ascii_mask(unit)?;
            }
            let first = ascii_mask(units.first()?)?;
            if first & head != 0 {
                return None;
            }
            // A disjoint optional head changes starts, but never Count ends.
            if !starts.contains(&first) {
                starts.push(first);
            }
            branches.push((units, class, *min));
        }
        (branches.len() >= 2).then_some(Self { branches, starts })
    }

    pub(in crate::emit) fn emit(self, opts: &EmitContext) -> TokenStream {
        let rt = &opts.runtime_path;
        let start_mask = Literal::u128_suffixed(
            self.starts
                .iter()
                .copied()
                .fold(0, |union, mask| union | mask),
        );
        let starts = self.starts.into_iter().flat_map(ranges).collect::<Vec<_>>();
        let mut exit_inits = Vec::new();
        let branches = self.branches.into_iter().enumerate().map(|(branch_idx, (prefix, class, min))| {
            let width = Literal::usize_unsuffixed(prefix.len());
            let min = Literal::usize_unsuffixed(min as usize);
            let prefix = prefix.iter().enumerate().map(|(index, class)| {
                let index = Literal::usize_unsuffixed(index);
                let test = ascii_test(class);
                quote!(bytes.get(start + #index).is_some_and(|&byte| #test))
            });
            let test = ascii_test(&class);
            let exits = ranges(!ascii_mask(&class).expect("admitted ASCII class"));
            let exit_cache = Ident::new(&format!("run_exits_{branch_idx}"), Span::call_site());
            exit_inits.push(quote! {
                let mut #exit_cache: ::core::option::Option<&'static #rt::RangeScanner> =
                    ::core::option::Option::None;
            });
            quote! {
                if true #(&& #prefix)* {
                    let run_start = start + #width;
                    let mut end = run_start;
                    let prefix_end = (end + 8).min(bytes.len());
                    while end < prefix_end {
                        let byte = bytes[end];
                        if !(#test) { break; }
                        end += 1;
                    }
                    if end == prefix_end && end < bytes.len() {
                        static RUN_EXITS: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                        let run_exits = *#exit_cache.get_or_insert_with(|| {
                            RUN_EXITS.get_or_init(|| {
                                #rt::RangeScanner::new(&[#(#exits),*], true)
                            })
                        });
                        end = run_exits.find(bytes, end).unwrap_or(bytes.len());
                    }
                    if end - run_start >= #min {
                        break 'candidate ::core::option::Option::Some(end);
                    }
                }
            }
        }).collect::<Vec<_>>();
        quote! {
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                if bytes.is_empty() { return 0; }
                static RUN_STARTS: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                let mut count = 0usize;
                let mut from = 0usize;
                if bytes.len() >= 1024 {
                    let byte = bytes[0];
                    if (!byte.is_ascii() || (#start_mask >> byte) & 1 == 0)
                        && bytes[1] == byte && bytes[8] == byte {
                        while bytes.len() - from >= 512
                            && #rt::count_byte(&bytes[from..from + 512], byte) == 512 {
                            from += 512;
                        }
                    }
                }
                let run_starts = RUN_STARTS.get_or_init(|| {
                    #rt::RangeScanner::new(&[#(#starts),*], false)
                });
                #(#exit_inits)*
                while let ::core::option::Option::Some(start) = run_starts.find(bytes, from) {
                    let end = 'candidate: {
                        #(#branches)*
                        ::core::option::Option::None
                    };
                    if let ::core::option::Option::Some(end) = end {
                        debug_assert!(end > start);
                        count += 1;
                        from = end;
                    } else {
                        from = start + 1;
                    }
                }
                count
            }
        }
    }
}

fn ascii_mask(class: &CharClass) -> Option<u128> {
    if !class_ascii_membership_exact(class) || !class_matches_no_non_ascii(class) {
        return None;
    }
    let mask = (0..128u8).fold(0u128, |mask, byte| {
        mask | (u128::from(class.contains(char::from(byte))) << byte)
    });
    (mask != 0).then_some(mask)
}

fn ranges(mask: u128) -> Vec<TokenStream> {
    ascii_member_ranges(|byte| mask & (1u128 << byte) != 0)
        .into_iter()
        .map(|(lo, hi)| {
            let lo = Literal::u8_suffixed(lo);
            let hi = Literal::u8_suffixed(hi);
            quote!((#lo, #hi))
        })
        .collect()
}

fn alternatives(node: &Node, terminal: bool) -> Option<Vec<Vec<&Node>>> {
    match node {
        Node::Capture { child, .. } => alternatives(child, terminal),
        Node::Atomic(child) if terminal => alternatives(child, true),
        Node::Alternate(branches) => {
            let mut result = Vec::new();
            for branch in branches {
                result.extend(alternatives(branch, terminal)?);
                if result.len() > 4 {
                    return None;
                }
            }
            Some(result)
        }
        Node::Concatenate(parts) => {
            let mut result = vec![Vec::new()];
            for (index, part) in parts.iter().enumerate() {
                let variants = alternatives(part, terminal && index + 1 == parts.len())?;
                let mut next = Vec::new();
                for prefix in &result {
                    for suffix in &variants {
                        if prefix.len() + suffix.len() > 5 || next.len() == 4 {
                            return None;
                        }
                        let mut branch = prefix.clone();
                        branch.extend(suffix);
                        next.push(branch);
                    }
                }
                result = next;
            }
            Some(result)
        }
        _ => Some(vec![vec![node]]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dialect::Dialect;
    use crate::emit::plan::{ComplexityBound, CountKernel, PlanBackend, chosen_complexity};

    #[test]
    fn recognizes_radix_and_held_out_prefix_runs() {
        for (pattern, branches) in [
            (
                r"[-+]?(?:0[bB][0-1_]+|0[oO][0-7_]+|0[xX][0-9a-fA-F_]+|[0-9][0-9_]*)",
                4,
            ),
            (r"[$%]?(?:q[xy][a-c]+|w[uv][d-f]+|[a-f][a-f_]*)", 3),
        ] {
            let member = crate::RegexBuilder::new("Runs", pattern)
                .dialect(Dialect::Rust)
                .analyze()
                .expect("fixture compiles");
            let plan = AsciiPrefixRunsCount::analyze(&member.root)
                .unwrap_or_else(|| panic!("not recognized: {:?}", member.root));
            assert_eq!(plan.branches.len(), branches);
        }
    }

    #[test]
    fn rejects_ambiguous_heads_unicode_lazy_runs_and_nonterminal_atomic_choices() {
        for pattern in [
            r"a?(?:a[0-9]+|b[a-z]+)",
            r"[-+]?(?:a\d+|b[a-z]+)",
            r"[-+]?(?:a[0-9]+?|b[a-z]+)",
            r"[-+]?(?:a[0-9]+|b[a-z]+)\b",
            r"[-+]?(?:a[0-9]{2,}|b[a-z]+)",
        ] {
            let member = crate::RegexBuilder::new("Runs", pattern)
                .dialect(Dialect::Rust)
                .analyze()
                .expect("fixture compiles");
            assert!(
                AsciiPrefixRunsCount::analyze(&member.root).is_none(),
                "{pattern}"
            );
        }
        let member = crate::RegexBuilder::new("AtomicRuns", r"[-+]?(?:(?>ab|a)[0-9]+|c[a-z]+)")
            .dialect(Dialect::DotNet)
            .analyze()
            .expect("fixture compiles");
        assert!(AsciiPrefixRunsCount::analyze(&member.root).is_none());
    }

    #[test]
    fn selected_count_reports_an_independent_linear_class_kernel() {
        let (_, facts) = crate::RegexBuilder::new(
            "Runs",
            r"[-+]?(?:0[bB][0-1_]+|0[oO][0-7_]+|0[xX][0-9a-fA-F_]+|[0-9][0-9_]*)",
        )
        .dialect(Dialect::Rust)
        .build_reporting()
        .expect("fixture compiles");
        assert_eq!(
            facts.operations.count().backends.chosen,
            PlanBackend::CountKernel(CountKernel::ClassRun)
        );
        assert_eq!(
            chosen_complexity(&facts.operations.count().backends),
            ComplexityBound::LinearBytes
        );
    }
}
