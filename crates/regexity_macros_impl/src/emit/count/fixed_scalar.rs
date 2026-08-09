use proc_macro2::{Literal, TokenStream};
use quote::quote;

use super::super::analysis::unit_to_class;
use super::super::plan::{CountKernel, CountPlanSpec};
use super::super::{Dir, EmitContext, Emitter};
use super::segmented_scalar::{ascii_test, class_run, literal_count_plan, peel, scan, separator};
use crate::ast::{INFINITE, LoopKind, Node, SingleUnit};
use crate::char_class::CharClass;

/// Fixed class fields and optional, disjoint-marker suffix lists.
///
/// The separator cannot occur within a field. Greedy and atomic runs therefore
/// have the same endpoint. An optional disjoint prefix changes no Count ends.
pub(in crate::emit) struct FixedScalarCount<'a> {
    class: &'a CharClass,
    delimiter: u8,
    fields: usize,
    suffixes: Vec<(u8, &'a CharClass, bool)>,
}

impl<'a> FixedScalarCount<'a> {
    pub(in crate::emit) fn analyze(root: &'a Node, opts: &EmitContext) -> Option<Self> {
        if opts.bytes || opts.right_to_left {
            return None;
        }
        let Node::Concatenate(parts) = peel(root) else {
            return None;
        };
        let mut parts = parts.as_slice();
        if let Some(Node::SingleLoop {
            unit,
            min: 0,
            max: 1,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        }) = parts.first().map(peel)
        {
            let first = class_run(parts.get(1)?, true)?;
            if !crate::reduce::classes_disjoint(&unit_to_class(unit), first) {
                return None;
            }
            parts = &parts[1..];
        }
        let class = class_run(parts.first()?, true)?;
        let mut delimiter = None;
        let mut at = 1;
        let mut fields = 1;
        while let Some(marker) = parts.get(at).and_then(separator) {
            if class.contains(char::from(marker))
                || class_run(parts.get(at + 1)?, true)? != class
                || delimiter.is_some_and(|previous| previous != marker)
            {
                return None;
            }
            delimiter = Some(marker);
            fields += 1;
            at += 2;
        }
        let delimiter = delimiter?;
        let mut suffixes: Vec<(u8, &CharClass, bool)> = Vec::new();
        for suffix in &parts[at..] {
            let Node::Loop {
                child,
                min: 0,
                max: 1,
                kind: LoopKind::Greedy | LoopKind::Atomic,
            } = peel(suffix)
            else {
                return None;
            };
            let Node::Concatenate(parts) = peel(child) else {
                return None;
            };
            let [marker, run, rest @ ..] = parts.as_slice() else {
                return None;
            };
            let marker = separator(marker)?;
            let suffix_class = class_run(run, true)?;
            if marker == delimiter
                || class.contains(char::from(marker))
                || suffix_class.contains(char::from(delimiter))
                || suffixes.iter().any(|(previous, previous_class, _)| {
                    *previous == marker || previous_class.contains(char::from(marker))
                })
            {
                return None;
            }
            let repeated = match rest {
                [] => false,
                [repeated] => {
                    let Node::Loop {
                        child,
                        min: 0,
                        max: INFINITE,
                        kind: LoopKind::Greedy | LoopKind::Atomic,
                    } = peel(repeated)
                    else {
                        return None;
                    };
                    let Node::Concatenate(parts) = peel(child) else {
                        return None;
                    };
                    let [marker, run] = parts.as_slice() else {
                        return None;
                    };
                    if separator(marker)? != delimiter || class_run(run, true)? != suffix_class {
                        return None;
                    }
                    true
                }
                _ => return None,
            };
            suffixes.push((marker, suffix_class, repeated));
        }
        Some(Self {
            class,
            delimiter,
            fields,
            suffixes,
        })
    }

    pub(in crate::emit) fn count_plan(&self) -> CountPlanSpec {
        literal_count_plan(self.delimiter, CountKernel::Record)
    }

    pub(in crate::emit) fn emit(self, opts: &EmitContext, from: TokenStream) -> TokenStream {
        let Self {
            class,
            delimiter,
            fields,
            suffixes,
        } = self;
        let rt = &opts.runtime_path;
        let fields = Literal::usize_unsuffixed(fields);
        let class_scan = scan(class, opts);
        let ascii_test = ascii_test(class);
        let emitter = Emitter::new(rt.clone(), Dir::Forward, 1);
        let first_test = emitter.unit_test(&SingleUnit::Set(class.clone()), &quote!(character));
        let suffixes = suffixes.into_iter().map(|(marker, class, repeated)| {
            let scan = scan(class, opts);
            let repeated = repeated.then(|| {
                quote! {
                    while bytes.get(tail_end) == ::core::option::Option::Some(&#delimiter) {
                        let field_start = tail_end + 1;
                        let next = {
                            let mut at = field_start;
                            #scan
                        };
                        if next == field_start { break; }
                        tail_end = next;
                    }
                }
            });
            quote! {
                if bytes.get(end) == ::core::option::Option::Some(&#marker) {
                    let field_start = end + 1;
                    let mut tail_end = {
                        let mut at = field_start;
                        #scan
                    };
                    if tail_end > field_start {
                        #repeated
                        end = tail_end;
                    }
                }
            }
        });
        quote! {
            {
                #[inline]
                fn fixed_segment_end(bytes: &[u8], mut at: usize) -> usize {
                    #class_scan
                }
                let mut count = 0usize;
                let mut from = #from;
                while let ::core::option::Option::Some(candidate) =
                    #rt::find_byte_set(bytes, from, &[#delimiter])
                {
                    let mut start = candidate;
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
                    from = candidate + 1;
                    if start == candidate { continue; }
                    let mut end = candidate + 1;
                    let mut complete = true;
                    for field in 1..#fields {
                        let field_start = end;
                        end = fixed_segment_end(bytes, field_start);
                        if end == field_start {
                            complete = false;
                            break;
                        }
                        if field + 1 < #fields {
                            if bytes.get(end) != ::core::option::Option::Some(&#delimiter) {
                                complete = false;
                                break;
                            }
                            end += 1;
                        }
                    }
                    if !complete {
                        from = from.max(end);
                        continue;
                    }
                    #(#suffixes)*
                    count += 1;
                    from = end;
                }
                count
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::emit::plan::{
        CandidateSource, ComplexityBound, CountKernel, PlanBackend, ValidatorPlan,
        chosen_complexity,
    };

    #[test]
    fn fixed_fields_require_disjoint_greedy_components() {
        for (pattern, eligible) in [
            (r"v?\d+\.\d+\.\d+", true),
            (
                r"r?\d+:\d+:\d+(?:/[A-F0-9]+(?::[A-F0-9]+)*)?(?:@[a-z]+(?::[a-z]+)*)?",
                true,
            ),
            (r"(\d+)\.(\d+)\.(\d+)", true),
            (r"\d+\.\d+", true),
            (r"\d+\.?\d+\.\d+", false),
            (r"1?\d+\.\d+\.\d+", false),
            (r"\d+?\.\d+\.\d+", false),
            (r"\d+\.\d+\.\d+?", false),
            (r"\d+\.\d+\.\d+(?:-[a+]+)?(?:\+[a-z]+)?", false),
            (r"\d+\.\d+\.\d+(?:-[a.]+)?", false),
            (r"\d+\.\d+\.\d+(?:-[a-z]+)?(?:-[a-z]+)?", false),
            (r"\d+\.\d+\.\d+\b", false),
            (r"\d+\.\d+\.\d+$", false),
        ] {
            let member = crate::RegexBuilder::new("Fixed", pattern)
                .dialect(crate::dialect::Dialect::Rust)
                .analyze()
                .expect("fixture compiles");
            assert_eq!(
                super::FixedScalarCount::analyze(&member.root, &member.ctx).is_some(),
                eligible,
                "{pattern}"
            );
        }
    }

    #[test]
    fn selected_count_reports_fixed_record_confirmation_and_linear_work() {
        for pattern in [
            r"(?i:v?)\d+\.\d+\.\d+(?:-[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?",
            r"r?\d+:\d+:\d+(?:/[A-F0-9]+(?::[A-F0-9]+)*)?(?:@[a-z]+(?::[a-z]+)*)?",
        ] {
            let (tokens, facts) = crate::RegexBuilder::new("Semantic", pattern)
                .dialect(crate::dialect::Dialect::Rust)
                .build_reporting()
                .expect("fixture compiles");
            assert_eq!(
                facts.operations.count().backends.chosen,
                PlanBackend::CountKernel(CountKernel::Record)
            );
            assert_eq!(facts.plans.count.candidate, CandidateSource::Literal);
            assert_eq!(facts.plans.count.validator, ValidatorPlan::ConfirmedPrefix);
            assert_eq!(
                chosen_complexity(&facts.operations.count().backends),
                ComplexityBound::LinearBytes
            );
            assert!(tokens.to_string().contains("fn fixed_segment_end"));
        }
    }
}
