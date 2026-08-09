use proc_macro2::{Literal, TokenStream};
use quote::quote;

use super::super::heuristics::ascii_member_ranges;
use super::super::plan::{
    CandidateAdvance, CountKernel, CountPlanSpec, RequiredContent, RequiredDirection, RequiredFact,
    RequiredPosition, rarest_byte_rank,
};
use super::super::{Dir, EmitContext, Emitter};
use crate::ast::{BoundaryKind, INFINITE, LoopKind, Node, SingleUnit};
use crate::char_class::{Builtin, CharClass, ClassItem};

pub(in crate::emit) fn peel(node: &Node) -> &Node {
    match node {
        Node::Capture { child, .. } => peel(child),
        _ => node,
    }
}

pub(in crate::emit) fn class_run(node: &Node, atomic: bool) -> Option<&CharClass> {
    let Node::SingleLoop {
        unit: SingleUnit::Set(class),
        min: 1,
        max: INFINITE,
        kind,
    } = peel(node)
    else {
        return None;
    };
    let greedy = matches!(kind, LoopKind::Greedy) || (atomic && matches!(kind, LoopKind::Atomic));
    if !greedy || class.negated || class.has_ops() || class.items.is_empty() {
        return None;
    }
    Some(class)
}

fn word_run(node: &Node) -> Option<&CharClass> {
    let class = class_run(node, false)?;
    class
        .items
        .iter()
        .all(|item| match item {
            ClassItem::Builtin(
                Builtin::Digit | Builtin::AsciiDigit | Builtin::Word | Builtin::AsciiWord,
            ) => true,
            ClassItem::Range(lo, hi) => {
                lo.is_ascii()
                    && hi.is_ascii()
                    && (*lo as u8..=*hi as u8)
                        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
            }
            _ => false,
        })
        .then_some(class)
}

pub(in crate::emit) fn separator(node: &Node) -> Option<u8> {
    match peel(node) {
        Node::One(ch) if ch.is_ascii() && !ch.is_ascii_alphanumeric() && *ch != '_' => {
            Some(*ch as u8)
        }
        _ => None,
    }
}

pub(in crate::emit) fn ascii_test(class: &CharClass) -> TokenStream {
    let ranges = ascii_member_ranges(|byte| class.contains(char::from(byte)));
    if let [(lo, hi)] = ranges.as_slice() {
        let lo = Literal::u8_suffixed(*lo);
        let hi = Literal::u8_suffixed(*hi);
        return quote!(matches!(byte, #lo..=#hi));
    }
    let mask = Literal::u128_suffixed((0..128u8).fold(0u128, |mask, byte| {
        mask | (u128::from(class.contains(char::from(byte))) << byte)
    }));
    quote!(byte.is_ascii() && (#mask >> byte) & 1 != 0)
}

pub(in crate::emit) fn scan(class: &CharClass, opts: &EmitContext) -> TokenStream {
    let rt = &opts.runtime_path;
    let ascii_test = ascii_test(class);
    let emitter = Emitter::new(rt.clone(), Dir::Forward, 1);
    let test = emitter.unit_test(&SingleUnit::Set(class.clone()), &quote! { character });
    quote! {
        while let ::core::option::Option::Some(&byte) = bytes.get(at) {
            let width = if #ascii_test {
                1
            } else if byte.is_ascii() {
                break;
            } else {
                let (character, width) = #rt::decode_char(bytes, at);
                if !(#test) { break; }
                width
            };
            at += width;
        }
        at
    }
}

pub(in crate::emit) fn literal_count_plan(delimiter: u8, kernel: CountKernel) -> CountPlanSpec {
    CountPlanSpec::linear_literal_confirmed(
        kernel,
        RequiredFact {
            position: RequiredPosition::VariableOffset,
            content: RequiredContent::Literal { bytes: 1 },
            direction: RequiredDirection::Reverse,
            candidate_advance: CandidateAdvance::AfterCandidate,
            estimated_density: rarest_byte_rank(&[delimiter]),
            verification_cost: 1,
            ..RequiredFact::UNFILTERED
        },
    )
}

/// Count word-bounded class runs joined by disjoint punctuation.
///
/// Every admitted class contains only Unicode word characters. A boundary
/// cannot split a run, so greedy backtracking needs only segment endpoints.
/// Each separator candidate scans only its preceding class run backward.
pub(in crate::emit) struct SegmentedScalarCount<'a> {
    class: &'a CharClass,
    delimiter: u8,
    suffix: Option<(u8, &'a CharClass)>,
}

impl<'a> SegmentedScalarCount<'a> {
    pub(in crate::emit) fn analyze(root: &'a Node, opts: &EmitContext) -> Option<Self> {
        if opts.bytes || opts.right_to_left {
            return None;
        }
        let Node::Concatenate(parts) = peel(root) else {
            return None;
        };
        let [
            Node::Boundary(BoundaryKind::Boundary),
            first,
            repeated,
            tail @ ..,
        ] = parts.as_slice()
        else {
            return None;
        };
        let (suffix, boundary) = match tail {
            [boundary] => (None, boundary),
            [suffix, boundary] => (Some(suffix), boundary),
            _ => return None,
        };
        if !matches!(boundary, Node::Boundary(BoundaryKind::Boundary)) {
            return None;
        }
        let class = word_run(first)?;
        let Node::Loop {
            child,
            min: 1,
            max: INFINITE,
            kind: LoopKind::Greedy,
        } = peel(repeated)
        else {
            return None;
        };
        let Node::Concatenate(segment) = peel(child) else {
            return None;
        };
        let [delimiter, run] = segment.as_slice() else {
            return None;
        };
        let delimiter = separator(delimiter)?;
        if word_run(run)? != class {
            return None;
        }
        let suffix = if let Some(suffix) = suffix {
            let Node::Loop {
                child,
                min: 0,
                max: 1,
                kind: LoopKind::Greedy,
            } = peel(suffix)
            else {
                return None;
            };
            let Node::Concatenate(parts) = peel(child) else {
                return None;
            };
            let [marker, run] = parts.as_slice() else {
                return None;
            };
            let marker = separator(marker)?;
            if marker == delimiter {
                return None;
            }
            Some((marker, word_run(run)?))
        } else {
            None
        };
        Some(Self {
            class,
            delimiter,
            suffix,
        })
    }

    pub(in crate::emit) fn count_plan(&self) -> CountPlanSpec {
        literal_count_plan(self.delimiter, CountKernel::Deterministic)
    }

    pub(in crate::emit) fn emit(self, opts: &EmitContext, from: TokenStream) -> TokenStream {
        let rt = &opts.runtime_path;
        let scalar = self.emit_counter(opts, quote!(from), false);
        let ascii = self.emit_counter(opts, quote!(from), true);
        let short_max = Literal::u64_unsuffixed(super::super::plan::SHORT_BAND_MAX_LEN);
        quote! {
            {
                let from = #from;
                #[inline(never)]
                fn count_ascii_segments(bytes: &[u8], from: usize) -> usize {
                    #ascii
                }
                if bytes.len() > #short_max
                    && (1..16).contains(&from)
                    && (bytes[from - 1].is_ascii_alphanumeric() || bytes[from - 1] == b'_')
                    && #rt::is_ascii(bytes)
                {
                    count_ascii_segments(bytes, from)
                } else {
                    #scalar
                }
            }
        }
    }

    fn ascii_scan(class: &CharClass) -> TokenStream {
        let test = ascii_test(class);
        quote! {
            let tail = &bytes[at..];
            let tail = if tail.get(..3).is_some_and(|prefix| prefix.iter().all(|&byte| #test)) {
                at += 3;
                &tail[3..]
            } else {
                tail
            };
            at += tail.iter().position(|&byte| !(#test)).unwrap_or(tail.len());
            at
        }
    }

    fn emit_counter(&self, opts: &EmitContext, from: TokenStream, ascii: bool) -> TokenStream {
        let Self {
            class,
            delimiter,
            suffix,
        } = *self;
        let rt = &opts.runtime_path;
        let suffix = if let Some((marker, class)) = suffix {
            let scan = if ascii {
                Self::ascii_scan(class)
            } else {
                scan(class, opts)
            };
            quote! {
                if best_end == end && bytes.get(end) == ::core::option::Option::Some(&#marker) {
                    let suffix_start = end + 1;
                    let suffix_end = {
                        let mut at = suffix_start;
                        #scan
                    };
                    if suffix_end > suffix_start && !is_word_at(bytes, suffix_end) {
                        best_end = suffix_end;
                    }
                }
            }
        } else {
            TokenStream::new()
        };
        let scan = if ascii {
            Self::ascii_scan(class)
        } else {
            scan(class, opts)
        };
        let ascii_test = ascii_test(class);
        let emitter = Emitter::new(rt.clone(), Dir::Forward, 1);
        let first_test = emitter.unit_test(&SingleUnit::Set(class.clone()), &quote! { character });
        let backward = if ascii {
            quote! {
                while start > from {
                    let byte = bytes[start - 1];
                    if !(#ascii_test) { break; }
                    start -= 1;
                }
            }
        } else {
            quote! {
                while start > from {
                    let byte = bytes[start - 1];
                    if #ascii_test {
                        start -= 1;
                    } else if byte.is_ascii() {
                        break;
                    } else {
                        let previous = #rt::prev_char_boundary(bytes, start);
                        let (character, _) = #rt::decode_char(bytes, previous);
                        if !(#first_test) { break; }
                        start = previous;
                    }
                }
            }
        };
        let word_test = if ascii {
            quote! {
                let ::core::option::Option::Some(&byte) = bytes.get(at) else {
                    return false;
                };
                byte.is_ascii_alphanumeric() || byte == b'_'
            }
        } else {
            quote! {
                bytes.get(at).is_some_and(|&byte| {
                    if byte.is_ascii() {
                        byte.is_ascii_alphanumeric() || byte == b'_'
                    } else {
                        #rt::is_word_char(#rt::decode_char(bytes, at).0)
                    }
                })
            }
        };
        let previous = if ascii {
            quote!(start - 1)
        } else {
            quote!(#rt::prev_char_boundary(bytes, start))
        };
        let (pending, candidate, next_separator, prepare) = if ascii {
            (
                quote! {
                    if from > 0 && is_word_at(bytes, from - 1) {
                        from = #rt::helpers::find_ascii_word_end(bytes, from);
                    }
                },
                quote!(separator),
                quote! {
                    {
                        loop {
                            let ::core::option::Option::Some(&byte) = bytes.get(from) else {
                                break ::core::option::Option::None;
                            };
                            if #ascii_test {
                                let separator = segment_end(bytes, from);
                                from = separator;
                                if bytes.get(separator) == ::core::option::Option::Some(&#delimiter) {
                                    from += 1;
                                    break ::core::option::Option::Some(separator);
                                }
                            } else if is_word_at(bytes, from) {
                                from = #rt::helpers::find_ascii_word_end(bytes, from);
                            } else {
                                from += 1;
                            }
                        }
                    }
                },
                TokenStream::new(),
            )
        } else {
            (
                TokenStream::new(),
                quote!(separator),
                quote!(#rt::find_byte_set(bytes, from, &[#delimiter])),
                quote! {
                    let mut start = separator;
                    #backward
                    from = separator + 1;
                    if start == separator
                        || (start > 0 && is_word_at(bytes, #previous))
                    {
                        continue;
                    }
                },
            )
        };
        let failed_advance = if ascii {
            quote! {
                from = from.max(end);
                if from < bytes.len() && !is_word_at(bytes, from + 1) {
                    from += 1;
                }
            }
        } else {
            quote!(from = from.max(end);)
        };
        quote! {
            {
                #[inline]
                fn segment_end(bytes: &[u8], mut at: usize) -> usize {
                    #scan
                }
                #[inline]
                fn is_word_at(bytes: &[u8], at: usize) -> bool {
                    #word_test
                }
                let mut count = 0usize;
                let mut from = #from;
                #pending
                while let ::core::option::Option::Some(#candidate) = #next_separator
                {
                    #prepare
                    let mut end = separator;
                    let mut best_end = 0usize;
                    loop {
                        let start = end + 1;
                        let next = segment_end(bytes, start);
                        if next == start { break; }
                        end = next;
                        if bytes.get(end) == ::core::option::Option::Some(&#delimiter) {
                            best_end = end;
                            continue;
                        }
                        if !is_word_at(bytes, end) { best_end = end; }
                        break;
                    }
                    #suffix
                    if best_end != 0 {
                        count += 1;
                        from = best_end;
                    } else {
                        #failed_advance
                    }
                }
                count
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::emit::plan::{
        CandidateSource, ComplexityBound, CountKernel, PlanBackend, RequiredContent, ValidatorPlan,
        chosen_complexity,
    };

    #[test]
    fn selected_count_reports_literal_confirmation_and_linear_work() {
        let (_, facts) = crate::RegexBuilder::new("Version", r"\b\d+(\.\d+)+(-\w+)?\b")
            .dialect(crate::dialect::Dialect::Rust)
            .build_reporting()
            .expect("fixture compiles");
        assert_eq!(
            facts.operations.count().backends.chosen,
            PlanBackend::CountKernel(CountKernel::Deterministic)
        );
        assert_eq!(facts.plans.count.candidate, CandidateSource::Literal);
        assert_eq!(facts.plans.count.validator, ValidatorPlan::ConfirmedPrefix);
        assert_eq!(
            facts.plans.count.required.content,
            RequiredContent::Literal { bytes: 1 }
        );
        assert_eq!(
            chosen_complexity(&facts.operations.count().backends),
            ComplexityBound::LinearBytes
        );
    }

    #[test]
    fn admits_only_disjoint_greedy_word_bounded_segments() {
        for (pattern, eligible) in [
            (r"\b\d+(\.\d+)+(-\w+)?\b", true),
            (r"\b[0-9]+(:[0-9]+)+(/[A-Z]+)?\b", true),
            (r"\b\w+(,\w+)+\b", true),
            (r"\b\d+(\.\d+)+(\.\w+)?\b", false),
            (r"\b\d+(\.\d+)+?(-\w+)?\b", false),
            (r"\b\d+(\.\d+)+(-\W+)?\b", false),
            (r"\b\d+(\w\d+)+\b", false),
            (r"\b\d+(\.\d+)+(-\w+)?", false),
            (r"(?-u:\b)\d+(\.\d+)+\b", false),
            (r"\b\d+(\.\d+){2}\b", false),
        ] {
            let member = crate::RegexBuilder::new("Segmented", pattern)
                .dialect(crate::dialect::Dialect::Rust)
                .analyze()
                .expect("fixture compiles");
            assert_eq!(
                super::SegmentedScalarCount::analyze(&member.root, &member.ctx).is_some(),
                eligible,
                "{pattern}"
            );
        }
        let output = crate::RegexBuilder::new("Version", r"\b\d+(\.\d+)+(-\w+)?\b")
            .dialect(crate::dialect::Dialect::Rust)
            .build()
            .expect("fixture compiles")
            .to_string();
        assert!(output.contains("fn segment_end"), "{output}");
    }
}
