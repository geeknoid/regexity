//! Branch keyword phrase, heterogeneous alternation, and UTF-8 lead/third-byte verdict lowerers.

use super::*;

pub(super) fn lower_branch_keyword_phrase(
    plan: BranchKeywordPhraseCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    if cx.opts.heuristics
        && !cx.opts.bytes
        && !cx.opts.right_to_left
        && cx.opts.forced_backend.is_none()
        && cx.opts.forced_operation.is_none()
        && !plan.first_case_insensitive
        && plan.start_boundary.is_none()
        && plan.end_boundary.is_none()
        && plan.class.is_none()
        && let Some(literals) = plan
            .branches
            .iter()
            .map(|branch| match branch.pieces.as_slice() {
                [
                    KeywordPhrasePiecePlan::Literals {
                        values,
                        case_insensitive: false,
                    },
                ] => Some(values.as_slice()),
                _ => None,
            })
            .collect::<Option<Vec<_>>>()
            .map(|branches| branches.into_iter().flatten().cloned().collect::<Vec<_>>())
        && optional_affix_count_literals(&literals).is_some()
        && let Some(literals) = independent_literal_count(&literals, false)
    {
        let optimized = emit_independent_literal_count(&literals, rt);
        let fallback = lower_branch_keyword_phrase_original(plan, cx);
        let dispatch = emit_optional_affix_count_dispatch(
            &literals,
            quote! { { #optimized count(bytes) } },
            quote! { { #fallback count(bytes) } },
        );
        return quote! {
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #dispatch
            }
        };
    }
    lower_branch_keyword_phrase_original(plan, cx)
}

pub(super) fn lower_branch_keyword_phrase_original(
    plan: BranchKeywordPhraseCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let utf8_lit = !cx.opts.bytes;
    let em = &mut *cx.emitter;
    let compact_boundary_literals = if plan.first_case_insensitive {
        compact_folded_literals(&plan.first)
    } else {
        Vec::new()
    };
    let boundary_literals = if compact_boundary_literals.is_empty() {
        plan.first.as_slice()
    } else {
        compact_boundary_literals.as_slice()
    };
    let compact_folded_boundary_set = plan.first_case_insensitive
        && plan.start_boundary.is_some()
        && plan.end_boundary.is_some()
        && stable_ci_teddy(boundary_literals)
        && plan.branches.iter().all(|branch| {
            matches!(
                branch.pieces.as_slice(),
                [KeywordPhrasePiecePlan::Literals {
                    case_insensitive: true,
                    ..
                }]
            )
        });
    // Without boundaries, each candidate of a branch made of one folded literal
    // piece is a match, so the count is the literal set's own count.
    if plan.first_case_insensitive
        && plan.start_boundary.is_none()
        && plan.end_boundary.is_none()
        && plan.branches.iter().all(|branch| {
            matches!(
                branch.pieces.as_slice(),
                [KeywordPhrasePiecePlan::Literals {
                    case_insensitive: true,
                    ..
                }]
            )
        })
    {
        let literals = plan.first.iter().map(|literal| Literal::string(literal));
        let folded_teddy =
            plan.first.len() >= 3 && plan.first.iter().all(|literal| literal.len() >= 3);
        return quote! {
            static FOLDED_LITERALS: #rt::OnceLock<#rt::CiFoldedLiteralSet> =
                #rt::OnceLock::new();

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                FOLDED_LITERALS
                    .get_or_init(|| #rt::CiFoldedLiteralSet::new(&[#(#literals),*], #folded_teddy))
                    .count(bytes)
            }
        };
    }
    if compact_folded_boundary_set {
        let suffix = (!cx.opts.bytes
            && cx.opts.forced_backend.is_none()
            && cx.opts.forced_operation.is_none()
            && plan.start_boundary == Some(BoundaryKind::Boundary)
            && plan.end_boundary == Some(BoundaryKind::Boundary))
        .then(|| boundary_count_suffix_literal(boundary_literals))
        .flatten();
        if suffix.is_some()
            && let Some(body) = lower_folded_boundary_suffix(boundary_literals, cx)
        {
            return body;
        }
        let literals = boundary_literals
            .iter()
            .map(|literal| Literal::string(literal));
        let word_start = boundary_rejects_word_runs(plan.start_boundary.expect("checked above"));
        let start = boundary_test(
            plan.start_boundary.expect("checked above"),
            &quote! { haystack },
            &quote! { position },
            rt,
        );
        let end = boundary_test(
            plan.end_boundary.expect("checked above"),
            &quote! { haystack },
            &quote! { position },
            rt,
        );
        return quote! {
            static BOUNDARY_LITERALS: #rt::OnceLock<#rt::FoldedBoundaryLiteralSet> =
                #rt::OnceLock::new();

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                let set = BOUNDARY_LITERALS.get_or_init(|| {
                    #rt::FoldedBoundaryLiteralSet::new(&[#(#literals),*])
                });
                #rt::count_stable_folded_boundary_literals(
                    bytes,
                    set,
                    (|haystack, position| #start)
                        as fn(&[u8], usize) -> bool,
                    #word_start,
                    (|haystack, position| #end)
                        as fn(&[u8], usize) -> bool,
                    #utf8_lit,
                )
            }
        };
    }
    let shared_suffix_phrase = plan.branches.as_slice().first().and_then(|branch| {
        if plan.branches.len() != 1 {
            return None;
        }
        match branch.pieces.as_slice() {
            [
                KeywordPhrasePiecePlan::Literals {
                    values: prefixes,
                    case_insensitive: false,
                },
                KeywordPhrasePiecePlan::Whitespace { min },
                KeywordPhrasePiecePlan::Literals {
                    values: suffixes,
                    case_insensitive: false,
                },
            ] if suffixes.len() == 1 => Some((prefixes, *min, suffixes[0].as_str())),
            _ => None,
        }
    });
    if let Some((prefixes, whitespace_min, suffix)) = shared_suffix_phrase {
        let prefixes = prefixes
            .iter()
            .map(|prefix| Literal::byte_string(prefix.as_bytes()));
        let suffix = Literal::byte_string(suffix.as_bytes());
        let whitespace_min = Literal::usize_unsuffixed(whitespace_min as usize);
        let whitespace = match plan.whitespace {
            Some(Builtin::Space) => quote! { #rt::is_space(character) },
            Some(Builtin::PythonSpace) => quote! { #rt::is_space_python(character) },
            Some(Builtin::AsciiSpace) => {
                quote! { ::core::matches!(character, ' ' | '\t' | '\n' | '\r' | '\u{0B}' | '\u{0C}') }
            }
            _ => unreachable!("shared suffix phrases require whitespace"),
        };
        let start = plan.start_boundary.map_or_else(
            || quote! { true },
            |kind| boundary_test(kind, &quote! { haystack }, &quote! { position }, rt),
        );
        let end = plan.end_boundary.map_or_else(
            || quote! { true },
            |kind| boundary_test(kind, &quote! { haystack }, &quote! { position }, rt),
        );
        return quote! {
            static SHARED_SUFFIX_PHRASES: #rt::OnceLock<#rt::SharedSuffixPhraseSet> =
                #rt::OnceLock::new();

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                let set = SHARED_SUFFIX_PHRASES.get_or_init(|| {
                    #rt::SharedSuffixPhraseSet::new(
                        &[#(#prefixes),*],
                        #suffix,
                        #whitespace_min,
                    )
                });
                #rt::count_shared_suffix_phrases(
                    bytes,
                    set,
                    |character| #whitespace,
                    (|haystack, position| #start) as fn(&[u8], usize) -> bool,
                    (|haystack, position| #end) as fn(&[u8], usize) -> bool,
                )
            }
        };
    }
    let deterministic_phrases = plan
        .branches
        .iter()
        .map(|branch| match branch.pieces.as_slice() {
            [
                KeywordPhrasePiecePlan::Literals {
                    values,
                    case_insensitive: false,
                },
            ] => Some(
                values
                    .iter()
                    .map(|literal| (literal.as_str(), 0usize, false))
                    .collect::<Vec<_>>(),
            ),
            [
                KeywordPhrasePiecePlan::Literals {
                    values,
                    case_insensitive: false,
                },
                KeywordPhrasePiecePlan::Whitespace { min },
            ] => Some(
                values
                    .iter()
                    .map(|literal| (literal.as_str(), *min as usize, true))
                    .collect::<Vec<_>>(),
            ),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()
        .map(|branches| branches.into_iter().flatten().collect::<Vec<_>>());
    if let Some(branches) = deterministic_phrases
        && !branches.first().is_some_and(|(first, _, _)| {
            first.len() >= 3
                && branches
                    .iter()
                    .all(|(literal, _, _)| literal.as_bytes().starts_with(&first.as_bytes()[..3]))
        })
    {
        let mut openers = branches
            .iter()
            .map(|(literal, _, _)| literal.as_bytes()[0])
            .collect::<Vec<_>>();
        openers.sort_unstable();
        openers.dedup();
        if (1..=8).contains(&openers.len()) {
            let opener_len = Literal::usize_unsuffixed(openers.len());
            let openers = openers.iter().map(|opener| Literal::u8_unsuffixed(*opener));
            let branches = branches.iter().map(|(literal, whitespace_min, unbounded)| {
                let literal = Literal::byte_string(literal.as_bytes());
                let whitespace_min = Literal::usize_unsuffixed(*whitespace_min);
                quote! {
                    #rt::DeterministicPhraseBranch {
                        literal: #literal,
                        whitespace_min: #whitespace_min,
                        whitespace_unbounded: #unbounded,
                    }
                }
            });
            let whitespace = match plan.whitespace {
                Some(Builtin::Space) => quote! { #rt::is_space(character) },
                Some(Builtin::PythonSpace) => quote! { #rt::is_space_python(character) },
                Some(Builtin::AsciiSpace) => {
                    quote! { ::core::matches!(character, ' ' | '\t' | '\n' | '\r' | '\u{0B}' | '\u{0C}') }
                }
                None => quote! { false },
                _ => unreachable!("deterministic phrases accept only whitespace builtins"),
            };
            let start = plan.start_boundary.map_or_else(
                || quote! { true },
                |kind| boundary_test(kind, &quote! { haystack }, &quote! { position }, rt),
            );
            let end = plan.end_boundary.map_or_else(
                || quote! { true },
                |kind| boundary_test(kind, &quote! { haystack }, &quote! { position }, rt),
            );
            let word_start = plan.start_boundary.is_some_and(boundary_rejects_word_runs);
            return quote! {
                static DETERMINISTIC_PHRASES: #rt::OnceLock<
                    #rt::DeterministicPhraseSet<#opener_len>
                > = #rt::OnceLock::new();

                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    let set = DETERMINISTIC_PHRASES.get_or_init(|| {
                        #rt::DeterministicPhraseSet::new(
                            [#(#openers),*],
                            &[#(#branches),*],
                        )
                    });
                    #rt::count_deterministic_phrases(
                        bytes,
                        set,
                        |character| #whitespace,
                        (|haystack, position| #start) as fn(&[u8], usize) -> bool,
                        #word_start,
                        (|haystack, position| #end) as fn(&[u8], usize) -> bool,
                    )
                }
            };
        }
    }
    let reverse_literal_records =
        (plan.start_boundary.is_none() && plan.end_boundary.is_none() && plan.class.is_none())
            .then(|| {
                plan.branches
                    .iter()
                    .map(|branch| {
                        let mut literals = Vec::new();
                        let mut whitespace_mins = Vec::new();
                        let mut expect_literal = true;
                        for piece in &branch.pieces {
                            match piece {
                                KeywordPhrasePiecePlan::Literals {
                                    values,
                                    case_insensitive: false,
                                } if expect_literal && values.len() == 1 => {
                                    literals.push(values[0].clone());
                                    expect_literal = false;
                                }
                                KeywordPhrasePiecePlan::Whitespace { min } if !expect_literal => {
                                    whitespace_mins.push(*min as usize);
                                    expect_literal = true;
                                }
                                _ => return None,
                            }
                        }
                        (!expect_literal
                            && literals.len() >= 2
                            && whitespace_mins.len() + 1 == literals.len())
                        .then_some((literals, whitespace_mins))
                    })
                    .collect::<Option<Vec<_>>>()
            })
            .flatten();
    if let Some(records) = reverse_literal_records {
        let records = records.iter().map(|(literals, whitespace_mins)| {
            let literals = literals
                .iter()
                .map(|literal| Literal::byte_string(literal.as_bytes()));
            let whitespace_mins = whitespace_mins
                .iter()
                .map(|minimum| Literal::usize_unsuffixed(*minimum));
            quote! {
                #rt::ReverseLiteralRecord::new(
                    &[#(#literals),*],
                    &[#(#whitespace_mins),*],
                )
            }
        });
        let whitespace_test = match plan.whitespace {
            Some(Builtin::Space) => quote! { #rt::is_space(character) },
            Some(Builtin::PythonSpace) => quote! { #rt::is_space_python(character) },
            Some(Builtin::AsciiSpace) => {
                quote! { ::core::matches!(character, ' ' | '\t' | '\n' | '\r' | '\u{0B}' | '\u{0C}') }
            }
            _ => unreachable!("reverse literal records require whitespace"),
        };
        return quote! {
            static REVERSE_LITERAL_RECORDS: #rt::OnceLock<
                ::std::vec::Vec<#rt::ReverseLiteralRecord>
            > = #rt::OnceLock::new();

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                let records = REVERSE_LITERAL_RECORDS.get_or_init(|| {
                    ::std::vec![#(#records),*]
                });
                #rt::count_reverse_literal_records(
                    bytes,
                    records,
                    |character| #whitespace_test,
                )
            }
        };
    }
    let keyword_class_shape = plan.branches.as_slice().first().and_then(|branch| {
        if plan.branches.len() != 1 {
            return None;
        }
        match branch.pieces.as_slice() {
            [
                KeywordPhrasePiecePlan::Literals { .. },
                KeywordPhrasePiecePlan::Whitespace { min },
                KeywordPhrasePiecePlan::ClassRun { min: 1, max },
            ] if *max == INFINITE => Some((*min, "")),
            [
                KeywordPhrasePiecePlan::Literals { .. },
                KeywordPhrasePiecePlan::Whitespace { min },
                KeywordPhrasePiecePlan::Literals {
                    values,
                    case_insensitive: false,
                },
                KeywordPhrasePiecePlan::ClassRun { min: 1, max },
            ] if *max == INFINITE && values.len() == 1 => Some((*min, values[0].as_str())),
            _ => None,
        }
    });
    if let (Some((whitespace_min, middle)), Some(class)) =
        (keyword_class_shape, plan.class.as_ref())
    {
        let keywords = plan.first.iter().map(|literal| Literal::string(literal));
        let middle = Literal::byte_string(middle.as_bytes());
        let whitespace_min = Literal::usize_unsuffixed(whitespace_min as usize);
        let ascii_mask = (0u8..=127).fold(0u128, |mask, byte| {
            let character = byte as char;
            let matches = match class {
                SingleUnit::One(expected) => character == *expected,
                SingleUnit::Notone(excluded) => character != *excluded,
                SingleUnit::Set(class) => class.contains(character),
            };
            mask | (u128::from(matches) << byte)
        });
        let ascii_mask = Literal::u128_unsuffixed(ascii_mask);
        let include_high = match class {
            SingleUnit::One(character) => !character.is_ascii(),
            SingleUnit::Notone(_) => true,
            SingleUnit::Set(class) => !class_matches_no_non_ascii(class),
        };
        let class_test = em.unit_test(class, &quote! { character });
        let whitespace_test = match plan.whitespace {
            Some(Builtin::Space) => quote! { #rt::is_space(character) },
            Some(Builtin::PythonSpace) => quote! { #rt::is_space_python(character) },
            Some(Builtin::AsciiSpace) => {
                quote! { ::core::matches!(character, ' ' | '\t' | '\n' | '\r' | '\u{0B}' | '\u{0C}') }
            }
            _ => unreachable!("keyword class shape requires whitespace"),
        };
        let start = plan.start_boundary.map_or_else(
            || quote! { true },
            |kind| boundary_test(kind, &quote! { haystack }, &quote! { position }, rt),
        );
        let end = plan.end_boundary.map_or_else(
            || quote! { true },
            |kind| boundary_test(kind, &quote! { haystack }, &quote! { position }, rt),
        );
        let case_insensitive = plan.first_case_insensitive;
        return quote! {
            static KEYWORD_CLASS_SET: #rt::OnceLock<#rt::KeywordClassRecordSet> =
                #rt::OnceLock::new();

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                let set = KEYWORD_CLASS_SET.get_or_init(|| {
                    #rt::KeywordClassRecordSet::new(
                        &[#(#keywords),*],
                        #case_insensitive,
                        #whitespace_min,
                        #middle,
                        #ascii_mask,
                        #include_high,
                    )
                });
                #rt::count_keyword_class_records(
                    bytes,
                    set,
                    |character| #whitespace_test,
                    |character| #class_test,
                    (|haystack, position| #start)
                        as fn(&[u8], usize) -> bool,
                    (|haystack, position| #end)
                        as fn(&[u8], usize) -> bool,
                )
            }
        };
    }
    let short_follow = keyword_phrase_follow_class(&plan);
    let follow_class = short_follow.map_or_else(
        || quote! { ::core::option::Option::None },
        |(mask, include_high)| {
            let mask = Literal::u128_unsuffixed(mask);
            quote! { ::core::option::Option::Some((#mask, #include_high)) }
        },
    );
    let first_folded = plan.first.iter().map(|literal| Literal::string(literal));
    let first_teddy = plan.first.iter().map(|literal| Literal::string(literal));
    let first_fixed = plan.first.iter().map(|literal| Literal::string(literal));
    let branches = plan.branches.iter().map(|branch| {
        let KeywordPhrasePiecePlan::Literals {
            values: branch_first,
            ..
        } = &branch.pieces[0]
        else {
            unreachable!()
        };
        let first_patterns = branch_first.iter().map(|literal| {
            Literal::usize_unsuffixed(
                plan.first
                    .iter()
                    .position(|candidate| candidate == literal)
                    .expect("first literals were collected from every branch"),
            )
        });
        let pieces = branch.pieces.iter().map(|piece| match piece {
            KeywordPhrasePiecePlan::Literals {
                values: literals,
                case_insensitive,
            } => {
                let literals = literals
                    .iter()
                    .map(|literal| Literal::byte_string(literal.as_bytes()));
                quote! {
                    #rt::KeywordPhrasePiece::Literals {
                        values: &[#(#literals),*],
                        case_insensitive: #case_insensitive,
                    }
                }
            }
            KeywordPhrasePiecePlan::Whitespace { min } => {
                let min = Literal::usize_unsuffixed(*min as usize);
                quote! { #rt::KeywordPhrasePiece::Whitespace { min: #min } }
            }
            KeywordPhrasePiecePlan::ClassRun { min, max } => {
                let min = Literal::usize_unsuffixed(*min as usize);
                let max = if *max == INFINITE {
                    quote! { usize::MAX }
                } else {
                    let max = Literal::usize_unsuffixed(*max as usize);
                    quote! { #max }
                };
                quote! {
                    #rt::KeywordPhrasePiece::ClassRun {
                        min: #min,
                        max: #max,
                    }
                }
            }
        });
        // Exact candidates of a prefix-free first piece already end where the
        // piece would.
        let first_exact = !plan.first_case_insensitive
            && branch_first.iter().all(|literal| {
                branch_first
                    .iter()
                    .all(|other| other == literal || !other.starts_with(literal.as_str()))
            });
        quote! {
            #rt::KeywordPhraseBranch {
                pieces: &[#(#pieces),*],
                first_patterns: &[#(#first_patterns),*],
                first_exact: #first_exact,
            }
        }
    });
    let whitespace = match plan.whitespace {
        Some(Builtin::Space) => quote! { #rt::is_space(character) },
        Some(Builtin::PythonSpace) => quote! { #rt::is_space_python(character) },
        Some(Builtin::AsciiSpace) => {
            quote! { ::core::matches!(character, ' ' | '\t' | '\n' | '\r' | '\u{0B}' | '\u{0C}') }
        }
        None => quote! { false },
        _ => unreachable!("branch phrase recognizer accepts only whitespace builtins"),
    };
    let class = plan.class.map_or_else(
        || quote! { false },
        |class| em.unit_test(&class, &quote! { character }),
    );
    let start_boundary = plan.start_boundary.map_or_else(
        || quote! { true },
        |kind| boundary_test(kind, &quote! { bytes }, &quote! { start }, rt),
    );
    let word_start = plan.start_boundary.is_some_and(boundary_rejects_word_runs);
    let end_boundary = plan.end_boundary.map_or_else(
        || quote! { true },
        |kind| boundary_test(kind, &quote! { bytes }, &quote! { end }, rt),
    );
    let case_insensitive = plan.first_case_insensitive;
    let folded_teddy = plan.first.len() >= 3 && plan.first.iter().all(|literal| literal.len() >= 3);
    let teddy_candidates = !case_insensitive
        && (1..=8).contains(&plan.first.len())
        && plan
            .first
            .iter()
            .all(|literal| literal.is_ascii() && literal.len() >= 3);
    let short_class_tail = plan.branches.len() == 1
        && matches!(
            plan.branches[0].pieces.as_slice(),
            [
                KeywordPhrasePiecePlan::Literals { case_insensitive: false, .. },
                KeywordPhrasePiecePlan::ClassRun { min, max },
            ] if min == max && (1..=16).contains(min)
        )
        && plan.first.iter().all(|literal| literal.len() == 2);
    let short_candidates = !case_insensitive
        && short_follow.is_some()
        && ((!word_start && plan.first.iter().any(|literal| literal.len() == 1))
            || short_class_tail)
        && plan
            .first
            .iter()
            .all(|literal| literal.is_ascii() && (1..=2).contains(&literal.len()));
    let finder = if short_candidates {
        let (mask, include_high) = short_follow.expect("short candidates require a continuation");
        let mask = Literal::u128_suffixed(mask);
        quote! {
            static BRANCH_KEYWORD_FINDER: #rt::OnceLock<#rt::KeywordPhraseCandidateSet> =
                #rt::OnceLock::new();
            let finder = BRANCH_KEYWORD_FINDER.get_or_init(|| {
                #rt::KeywordPhraseCandidateSet::new_short(
                    &[#(#first_fixed),*], #mask, #include_high,
                )
            });
            #rt::count_keyword_phrase_sequences(
                bytes, finder, BRANCH_KEYWORD_PHRASES, #follow_class,
                |character| #whitespace, |character| #class,
                |bytes, start| #start_boundary, #word_start, |bytes, end| #end_boundary,
            )
        }
    } else if case_insensitive {
        quote! {
            static BRANCH_KEYWORD_FINDER: #rt::OnceLock<#rt::KeywordPhraseCandidateSet> =
                #rt::OnceLock::new();
            let finder = BRANCH_KEYWORD_FINDER.get_or_init(|| {
                #rt::KeywordPhraseCandidateSet::Folded(
                    #rt::CiFoldedLiteralSet::new(&[#(#first_folded),*], #folded_teddy)
                )
            });
            #rt::count_keyword_phrase_sequences(
                bytes, finder, BRANCH_KEYWORD_PHRASES, #follow_class,
                |character| #whitespace, |character| #class,
                |bytes, start| #start_boundary, #word_start, |bytes, end| #end_boundary,
            )
        }
    } else if teddy_candidates {
        quote! {
            static BRANCH_KEYWORD_FINDER: #rt::OnceLock<#rt::KeywordPhraseCandidateSet> =
                #rt::OnceLock::new();
            let finder = BRANCH_KEYWORD_FINDER.get_or_init(|| {
                #rt::KeywordPhraseCandidateSet::CiTeddy(
                    #rt::CiTeddy::new_exact(&[#(#first_teddy),*]).expect("ci-teddy buildable")
                )
            });
            #rt::count_keyword_phrase_sequences(
                bytes, finder, BRANCH_KEYWORD_PHRASES, #follow_class,
                |character| #whitespace, |character| #class,
                |bytes, start| #start_boundary, #word_start, |bytes, end| #end_boundary,
            )
        }
    } else if plan.first.iter().any(|literal| !literal.is_ascii()) {
        quote! {
            static BRANCH_KEYWORD_FINDER: #rt::OnceLock<#rt::KeywordPhraseCandidateSet> =
                #rt::OnceLock::new();
            let finder = BRANCH_KEYWORD_FINDER.get_or_init(|| {
                #rt::KeywordPhraseCandidateSet::new_utf8(
                    &[#(#first_fixed.as_bytes()),*]
                )
            });
            #rt::count_keyword_phrase_sequences(
                bytes, finder, BRANCH_KEYWORD_PHRASES, #follow_class,
                |character| #whitespace, |character| #class,
                |bytes, start| #start_boundary, #word_start, |bytes, end| #end_boundary,
            )
        }
    } else {
        quote! {
            static BRANCH_KEYWORD_FINDER: #rt::OnceLock<#rt::KeywordPhraseCandidateSet> =
                #rt::OnceLock::new();
            let finder = BRANCH_KEYWORD_FINDER.get_or_init(|| {
                #rt::KeywordPhraseCandidateSet::new_fixed(
                    &[#(#first_fixed),*], false
                )
            });
            #rt::count_keyword_phrase_sequences(
                bytes, finder, BRANCH_KEYWORD_PHRASES, #follow_class,
                |character| #whitespace, |character| #class,
                |bytes, start| #start_boundary, #word_start, |bytes, end| #end_boundary,
            )
        }
    };
    quote! {
        static BRANCH_KEYWORD_PHRASES: &[#rt::KeywordPhraseBranch<'static>] =
            &[#(#branches),*];

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #finder
        }
    }
}

pub(super) fn lower_heterogeneous_literal_alternation(
    plan: HeterogeneousLiteralAlternationCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let opts = cx.opts;
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let mut set_candidates = Vec::new();
    let mut individual_candidates = Vec::new();
    for branch in &plan.branches {
        match branch {
            HeterogeneousLiteralBranch::Exact(literal) if literal.len() > 2 => {
                set_candidates.push(literal.clone());
            }
            HeterogeneousLiteralBranch::Exact(literal) => {
                individual_candidates.push(literal.clone());
            }
            HeterogeneousLiteralBranch::End { .. } => {}
            HeterogeneousLiteralBranch::AnchoredTail { prefix, .. }
            | HeterogeneousLiteralBranch::RepeatedFinal { prefix, .. } => {
                individual_candidates.push(prefix.clone());
            }
        }
    }
    set_candidates.dedup();
    individual_candidates.sort_by_key(String::len);
    let mut minimal_individuals = Vec::new();
    for candidate in individual_candidates {
        if !minimal_individuals
            .iter()
            .any(|previous: &String| candidate.starts_with(previous))
        {
            minimal_individuals.push(candidate);
        }
    }
    let set_values = set_candidates
        .iter()
        .map(|literal| Literal::string(literal));
    let set_search = (!set_candidates.is_empty()).then(|| {
        quote! {
            if let ::core::option::Option::Some((start, _, _)) =
                HETEROGENEOUS_LITERALS
                    .get_or_init(|| {
                        #rt::LiteralSet::new(&[#(#set_values),*], false)
                    })
                    .find_pattern(bytes, from)
            {
                next_start = ::core::option::Option::Some(start);
            }
        }
    });
    let individual_declarations = minimal_individuals.iter().enumerate().map(|(index, _)| {
        let name = Ident::new(
            &format!("HETEROGENEOUS_INDIVIDUAL_{index}"),
            Span::call_site(),
        );
        quote! {
            static #name: #rt::OnceLock<#rt::Substring> = #rt::OnceLock::new();
        }
    });
    let individual_searches = minimal_individuals
        .iter()
        .enumerate()
        .map(|(index, literal)| {
            let name = Ident::new(
                &format!("HETEROGENEOUS_INDIVIDUAL_{index}"),
                Span::call_site(),
            );
            let literal = Literal::byte_string(literal.as_bytes());
            quote! {
                if let ::core::option::Option::Some(start) =
                    #name
                        .get_or_init(|| #rt::Substring::new(#literal))
                        .find(bytes, from)
                    && next_start.is_none_or(|previous| start < previous)
                {
                    next_start = ::core::option::Option::Some(start);
                }
            }
        });
    let end_test = |anchor: &AnchorKind, at: TokenStream| match anchor {
        AnchorKind::End => quote! { #at == bytes.len() },
        AnchorKind::EndZ => {
            let terminator = Literal::u8_unsuffixed(opts.line_terminator);
            quote! { #rt::is_end_z(bytes, #at, #terminator) }
        }
        AnchorKind::EndZAny(set) => {
            let set = char_slice(set);
            quote! { #rt::is_end_z_any(bytes, #at, #set) }
        }
        _ => unreachable!("recognizer accepts only end anchors"),
    };
    let end_candidates = plan
        .branches
        .iter()
        .enumerate()
        .filter_map(|(priority, branch)| {
            let HeterogeneousLiteralBranch::End { literal, anchor } = branch else {
                return None;
            };
            let priority = Literal::usize_unsuffixed(priority);
            let len = Literal::usize_unsuffixed(literal.len());
            let literal = Literal::byte_string(literal.as_bytes());
            let anchor = end_test(anchor, quote! { literal_end });
            Some(quote! {
                {
                    let mut back = 0usize;
                    while back <= 4 && back <= bytes.len() {
                        let literal_end = bytes.len() - back;
                        if literal_end >= #len
                            && #anchor
                            && &bytes[literal_end - #len..literal_end] == #literal
                        {
                            let candidate = (literal_end - #len, literal_end, #priority);
                            if end_match.is_none_or(|previous| {
                                candidate.0 < previous.0
                                    || (candidate.0 == previous.0
                                        && candidate.2 < previous.2)
                            }) {
                                end_match =
                                    ::core::option::Option::Some(candidate);
                            }
                            break;
                        }
                        back += 1;
                    }
                }
            })
        });
    let validators = plan
        .branches
        .iter()
        .enumerate()
        .filter_map(|(priority, branch)| {
            let priority = Literal::usize_unsuffixed(priority);
            Some(match branch {
                HeterogeneousLiteralBranch::Exact(literal) => {
                    let len = Literal::usize_unsuffixed(literal.len());
                    let literal = Literal::byte_string(literal.as_bytes());
                    quote! {
                        if matched_end.is_none()
                            && bytes
                                .get(start..)
                                .is_some_and(|tail| tail.starts_with(#literal))
                        {
                            matched_end = ::core::option::Option::Some(start + #len);
                            matched_priority = #priority;
                        }
                    }
                }
                HeterogeneousLiteralBranch::End { .. } => return None,
                HeterogeneousLiteralBranch::AnchoredTail {
                    prefix,
                    tail,
                    suffix,
                    anchor,
                } => {
                    let prefix_len = Literal::usize_unsuffixed(prefix.len());
                    let suffix_len = Literal::usize_unsuffixed(suffix.len());
                    let prefix = Literal::byte_string(prefix.as_bytes());
                    let suffix = Literal::byte_string(suffix.as_bytes());
                    let tail = em.unit_test(tail, &quote! { ch });
                    let anchor = end_test(anchor, quote! { branch_end });
                    quote! {
                        if matched_end.is_none()
                            && start == 0
                            && bytes.starts_with(#prefix)
                        {
                            let prefix_end = #prefix_len;
                            let mut back = 0usize;
                            while back <= 4 && back <= bytes.len() {
                                let branch_end = bytes.len() - back;
                                if #anchor
                                    && branch_end >= prefix_end + #suffix_len
                                    && &bytes[branch_end - #suffix_len..branch_end] == #suffix
                                {
                                    let suffix_start = branch_end - #suffix_len;
                                    let mut tail_end = prefix_end;
                                    while tail_end < suffix_start {
                                        let (ch, width) = #rt::decode_char(bytes, tail_end);
                                        if !(#tail) {
                                            break;
                                        }
                                        tail_end += width;
                                    }
                                    if tail_end == suffix_start {
                                        matched_end =
                                            ::core::option::Option::Some(branch_end);
                                        matched_priority = #priority;
                                        break;
                                    }
                                }
                                back += 1;
                            }
                        }
                    }
                }
                HeterogeneousLiteralBranch::RepeatedFinal { prefix, repeated } => {
                    let prefix_len = Literal::usize_unsuffixed(prefix.len());
                    let prefix = Literal::byte_string(prefix.as_bytes());
                    let repeated = Literal::u8_unsuffixed(*repeated as u8);
                    quote! {
                        if matched_end.is_none()
                            && bytes
                                .get(start..)
                                .is_some_and(|tail| tail.starts_with(#prefix))
                        {
                            let mut end = start + #prefix_len;
                            while end < bytes.len() && bytes[end] == #repeated {
                                end += 1;
                            }
                            matched_end = ::core::option::Option::Some(end);
                            matched_priority = #priority;
                        }
                    }
                }
            })
        });
    quote! {
        static HETEROGENEOUS_LITERALS: #rt::OnceLock<#rt::LiteralSet> =
            #rt::OnceLock::new();
        #(#individual_declarations)*

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            let mut count = 0usize;
            let mut from = 0usize;
            let mut end_match:
                ::core::option::Option<(usize, usize, usize)> =
                ::core::option::Option::None;
            #(#end_candidates)*
            loop {
                let mut next_start = ::core::option::Option::None;
                #set_search
                #(#individual_searches)*
                let ::core::option::Option::Some(start) = next_start else {
                    break;
                };
                if let ::core::option::Option::Some((end_start, _, _)) = end_match
                    && end_start >= from
                    && end_start < start
                {
                    count += 1;
                    break;
                }
                let mut matched_end = ::core::option::Option::None;
                let mut matched_priority = usize::MAX;
                #(#validators)*
                if let ::core::option::Option::Some((end_start, end, end_priority)) =
                    end_match
                    && end_start == start
                    && end_priority < matched_priority
                {
                    matched_end = ::core::option::Option::Some(end);
                }
                if let ::core::option::Option::Some(end) = matched_end {
                    count += 1;
                    from = end;
                } else {
                    from = start + 1;
                }
            }
            if end_match.is_some_and(|(start, _, _)| start >= from) {
                count += 1;
            }
            count
        }
    }
}

pub(super) fn lower_compact_literal_alternation(
    plan: CompactLiteralAlternationCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let literals = plan.branches.iter().map(|branch| {
        let literal = match branch {
            CompactLiteralBranch::Exact(literal)
            | CompactLiteralBranch::Boundary { literal, .. }
            | CompactLiteralBranch::ClassTail { literal, .. } => literal,
        };
        Literal::string(literal)
    });
    let leading_boundary = boundary_test(
        plan.leading_boundary,
        &quote! { bytes },
        &quote! { start },
        rt,
    );
    let skip_word_runs = matches!(
        plan.leading_boundary,
        BoundaryKind::Boundary
            | BoundaryKind::EcmaBoundary
            | BoundaryKind::PythonBoundary
            | BoundaryKind::DotNetBoundary
            | BoundaryKind::JavaBoundary
            | BoundaryKind::WordStart
            | BoundaryKind::AsciiWordStart
    );
    let utf8 = !cx.opts.bytes;
    let (word_runs_init, advance_on_miss) = if skip_word_runs {
        (
            quote! { let mut word_runs = #rt::WordRunSkip::new(true, #utf8, true); },
            quote! { from = word_runs.next(bytes, start); },
        )
    } else {
        (TokenStream::new(), quote! { from = start + 1; })
    };
    let validators = plan.branches.iter().enumerate().map(|(index, branch)| {
        let index = Literal::usize_unsuffixed(index);
        let validation = match branch {
            CompactLiteralBranch::Exact(_) => {
                quote! { ::core::option::Option::Some(literal_end) }
            }
            CompactLiteralBranch::Boundary { boundary, .. } => {
                let boundary =
                    boundary_test(*boundary, &quote! { bytes }, &quote! { literal_end }, rt);
                quote! {
                    (#boundary)
                        .then_some(literal_end)
                }
            }
            CompactLiteralBranch::ClassTail { class, min, .. } => {
                let class = em.unit_test(class, &quote! { ch });
                let min = Literal::u32_unsuffixed(*min);
                quote! {
                    {
                        let mut end = literal_end;
                        let mut consumed = 0u32;
                        while end < bytes.len() {
                            if bytes[end] < 0x80 {
                                let ch = bytes[end] as char;
                                if !(#class) {
                                    break;
                                }
                                end += 1;
                            } else {
                                let (ch, width) = #rt::decode_char(bytes, end);
                                if !(#class) {
                                    break;
                                }
                                end += width;
                            }
                            consumed += 1;
                        }
                        (consumed >= #min).then_some(end)
                    }
                }
            }
        };
        quote! { #index => #validation }
    });
    let (prefilter_decl, prefilter_prep, candidate_find, candidate_found) =
        plan.first_byte_prefilter.as_ref().map_or_else(
            || {
                (
                    TokenStream::new(),
                    TokenStream::new(),
                    quote! { set.find_pattern(bytes, from) },
                    TokenStream::new(),
                )
            },
            |first_bytes| {
                let ranges = first_bytes.iter().map(|byte| {
                    let byte = Literal::u8_unsuffixed(*byte);
                    quote! { (#byte, #byte) }
                });
                (
                    quote! {
                        static COMPACT_LITERAL_FIRST_BYTES:
                            #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                    },
                    quote! {
                        let first_bytes = COMPACT_LITERAL_FIRST_BYTES.get_or_init(|| {
                            #rt::RangeScanner::new(&[#(#ranges),*], false)
                        });
                        let mut use_first_byte_prefilter = true;
                    },
                    quote! {
                        if use_first_byte_prefilter {
                            first_bytes
                                .find(bytes, from)
                                .and_then(|candidate| set.find_pattern(bytes, candidate))
                        } else {
                            set.find_pattern(bytes, from)
                        }
                    },
                    quote! { use_first_byte_prefilter = false; },
                )
            },
        );
    quote! {
        static COMPACT_LITERAL_SET: #rt::OnceLock<#rt::LiteralSet> = #rt::OnceLock::new();
        #prefilter_decl

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            let set = COMPACT_LITERAL_SET.get_or_init(|| {
                #rt::LiteralSet::new(&[#(#literals),*], false)
            });
            #prefilter_prep
            #word_runs_init
            let mut count = 0usize;
            let mut from = 0usize;
            while let ::core::option::Option::Some((start, literal_end, pattern)) =
                #candidate_find
            {
                #candidate_found
                if !(#leading_boundary) {
                    #advance_on_miss
                    continue;
                }
                let matched_end = match pattern {
                    #(#validators,)*
                    _ => ::core::unreachable!(),
                };
                if let ::core::option::Option::Some(end) = matched_end {
                    count += 1;
                    from = end;
                } else {
                    #advance_on_miss
                }
            }
            count
        }
    }
}

pub(super) fn lower_edge_path_literal(
    plan: EdgePathLiteralCount,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let opts = cx.opts;
    let rt = &cx.opts.runtime_path;
    let leading = Literal::u8_unsuffixed(plan.leading);
    let optional = Literal::u8_unsuffixed(plan.optional);
    let first = Literal::byte_string(plan.first.as_bytes());
    let middle = Literal::byte_string(&plan.middle);
    let second = Literal::byte_string(plan.second.as_bytes());
    let trailing = Literal::byte_string(&plan.trailing);
    let end_z = matches!(plan.end_anchor, AnchorKind::EndZ);
    let terminator = Literal::u8_unsuffixed(opts.line_terminator);
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_edge_path_literal(
                bytes,
                #leading,
                #optional,
                #first,
                #middle,
                #second,
                #trailing,
                #end_z,
                #terminator,
            )
        }
    }
}

pub(super) fn lower_fixed_whitespace_literal(
    plan: FixedWhitespaceLiteralCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let opener = Literal::byte_string(&plan.opener);
    let literal = Literal::byte_string(&plan.literal);
    let suffix = Literal::byte_string(&plan.suffix);
    let leading_min = Literal::usize_unsuffixed(plan.leading_min as usize);
    let trailing_min = Literal::usize_unsuffixed(plan.trailing_min as usize);
    let whitespace = em.class_test(&plan.whitespace, &quote! { ch });
    quote! {
        static FIXED_WHITESPACE_LITERAL_FINDER: #rt::OnceLock<#rt::Substring> =
            #rt::OnceLock::new();

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_fixed_whitespace_literal(
                bytes,
                #opener,
                #literal,
                #suffix,
                #leading_min,
                #trailing_min,
                &FIXED_WHITESPACE_LITERAL_FINDER,
                |ch| #whitespace,
            )
        }
    }
}

pub(super) fn lower_byte_run(byte: u8, min: u32, cx: &RegexCountContext<'_>) -> TokenStream {
    let opts = cx.opts;
    let rt = &opts.runtime_path;
    let required = (opts.heuristics
        && opts.semantic_profile.dialect == Dialect::Rust
        && !opts.bytes
        && !opts.right_to_left
        && opts.forced_backend.is_none()
        && opts.forced_operation.is_none()
        && (byte.is_ascii_punctuation() || byte.is_ascii_whitespace())
        && (2..=32).contains(&min))
    .then(|| {
        let value = Literal::u8_suffixed(byte);
        let minimum = Literal::usize_unsuffixed(min as usize);
        singleton_run_count_guard(
            opts,
            &[(byte, byte)],
            false,
            min as usize,
            quote! { #rt::count_repeated_byte_runs(&bytes[start..], #value, #minimum) },
        )
    })
    .flatten();
    let guard = required.map(|required| {
        let short_max = Literal::u64_unsuffixed(SHORT_BAND_MAX_LEN);
        quote! {
            if bytes.len() > #short_max {
                #required
            }
        }
    });
    let byte = Literal::u8_suffixed(byte);
    let min = Literal::usize_unsuffixed(min as usize);
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #guard
            #rt::count_repeated_byte_runs(bytes, #byte, #min)
        }
    }
}

pub(super) fn lower_line_start_class(bytes: &[u8], cx: &RegexCountContext<'_>) -> TokenStream {
    let opts = cx.opts;
    let rt = &cx.opts.runtime_path;
    let single = (bytes.len() == 1).then_some(bytes[0]);
    let bytes = bytes.iter();
    let terminator = Literal::u8_unsuffixed(opts.line_terminator);
    if let Some(single) = single {
        let single = Literal::u8_unsuffixed(single);
        quote! {
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #rt::count_line_start_byte(bytes, #single, #terminator)
            }
        }
    } else {
        quote! {
            static NEEDLES: &[u8] = &[#(#bytes),*];

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #rt::count_line_start_any(bytes, NEEDLES, #terminator)
            }
        }
    }
}

pub(super) fn lower_newline_candidate(
    plan: NewlineCandidateCount,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let opts = cx.opts;
    let rt = &cx.opts.runtime_path;
    match plan {
        NewlineCandidateCount::BoundedClass {
            repeated,
            min,
            max,
            class,
        } => {
            let repeated = Literal::u8_unsuffixed(repeated);
            let min = Literal::usize_unsuffixed(min as usize);
            let max = Literal::usize_unsuffixed(max as usize);
            let class = match class {
                Builtin::Space => quote! { #rt::is_space(character) },
                Builtin::PythonSpace => quote! { #rt::is_space_python(character) },
                Builtin::AsciiSpace => {
                    quote! { ::core::matches!(character, ' ' | '\t' | '\n' | '\r' | '\u{0B}' | '\u{0C}') }
                }
                _ => unreachable!("newline candidate accepts only whitespace builtins"),
            };
            quote! {
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    #rt::count_newline_bounded_class(
                        bytes,
                        #repeated,
                        #min,
                        #max,
                        |character| #class,
                    )
                }
            }
        }
        NewlineCandidateCount::LinePrefixDigits {
            prefix,
            digits,
            suffix,
        } => {
            let prefix = Literal::byte_string(prefix.as_bytes());
            let suffix = Literal::byte_string(suffix.as_bytes());
            let terminator = Literal::u8_unsuffixed(opts.line_terminator);
            let digit = match digits {
                Builtin::Digit => quote! { #rt::is_digit(character) },
                Builtin::AsciiDigit => quote! { ::core::matches!(character, '0'..='9') },
                _ => unreachable!("line digit candidate accepts only digit builtins"),
            };
            quote! {
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    #rt::count_line_prefix_digits(
                        bytes,
                        #terminator,
                        #prefix,
                        #suffix,
                        |character| #digit,
                    )
                }
            }
        }
    }
}

pub(super) fn lower_capitalized_token_sequence(
    plan: CapitalizedTokenSequenceCount,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let min = Literal::usize_unsuffixed(plan.min as usize);
    let max = Literal::usize_unsuffixed(plan.max as usize);
    let count = if let Some(whitespace) = plan.unicode_whitespace {
        let test = cx.emitter.class_test(&whitespace, &quote! { character });
        quote! {
            #rt::count_capitalized_token_sequences_with_whitespace(
                bytes, #min, #max, uppercase, lowercase,
                (|character| #test) as fn(char) -> bool,
            )
        }
    } else {
        quote! {
            #rt::count_capitalized_token_sequences(
                bytes, #min, #max, uppercase, lowercase,
            )
        }
    };
    quote! {
        static CAPITALIZED_UPPERCASE: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
        static CAPITALIZED_LOWERCASE: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            let uppercase = CAPITALIZED_UPPERCASE
                .get_or_init(|| #rt::RangeScanner::new(&[(b'A', b'Z')], false));
            let lowercase = CAPITALIZED_LOWERCASE
                .get_or_init(|| #rt::RangeScanner::new(&[(b'a', b'z')], false));
            #count
        }
    }
}

pub(super) fn lower_boundary_fixed_class(
    plan: BoundaryFixedClassCount,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let opts = cx.opts;
    let rt = &cx.opts.runtime_path;
    let width = plan.width;
    let at_start_boundary = boundary_test(plan.start, &quote! { bytes }, &quote! { start }, rt);
    let at_end_boundary = boundary_test(plan.end, &quote! { bytes }, &quote! { end }, rt);
    let (skip_word, word) = boundary_word_test(plan.start, &quote! { character }, rt)
        .map_or_else(|| (false, quote! { false }), |word| (true, word));
    let ascii_word_mask = Literal::u128_suffixed(
        (0u8..0x80)
            .filter(|byte| byte.is_ascii_alphanumeric() || *byte == b'_')
            .fold(0u128, |mask, byte| mask | (1u128 << byte)),
    );
    let utf8 = !opts.bytes;
    let mut first_bytes = plan
        .branches
        .iter()
        .map(|branch| branch.prefix[0])
        .collect::<Vec<_>>();
    first_bytes.sort_unstable();
    first_bytes.dedup();
    let first_ranges = first_bytes.iter().map(|byte| {
        let byte = Literal::u8_unsuffixed(*byte);
        quote! { (#byte, #byte) }
    });
    let mut second_bytes = plan
        .branches
        .iter()
        .map(|branch| branch.prefix[1])
        .collect::<Vec<_>>();
    second_bytes.sort_unstable();
    second_bytes.dedup();
    let second_ranges = second_bytes.iter().map(|byte| {
        let byte = Literal::u8_unsuffixed(*byte);
        quote! { (#byte, #byte) }
    });
    let branches = plan
        .branches
        .iter()
        .map(|branch| {
            let prefix = Literal::byte_string(&branch.prefix);
            let suffix_masks = branch
                .suffix
                .iter()
                .map(|unit| {
                    let mask = ascii_bitmap(&crate::reduce::unit_to_class(unit))
                        .expect("recognizer requires ASCII class atoms");
                    Literal::u128_suffixed(mask)
                })
                .collect::<Vec<_>>();
            quote! {
                #rt::BoundaryFixedClassBranch {
                    prefix: #prefix,
                    suffix_masks: &[#(#suffix_masks),*],
                }
            }
        })
        .collect::<Vec<_>>();
    quote! {
        static BOUNDARY_FIXED_FIRST: #rt::OnceLock<#rt::RangeScanner> =
            #rt::OnceLock::new();
        static BOUNDARY_FIXED_SECOND: #rt::OnceLock<#rt::RangeScanner> =
            #rt::OnceLock::new();
        static BOUNDARY_FIXED_BRANCHES: &[#rt::BoundaryFixedClassBranch<'static>] =
            &[#(#branches),*];

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_boundary_fixed_class_branches(
                bytes,
                BOUNDARY_FIXED_FIRST
                    .get_or_init(|| #rt::RangeScanner::new(&[#(#first_ranges),*], false)),
                BOUNDARY_FIXED_SECOND
                    .get_or_init(|| #rt::RangeScanner::new(&[#(#second_ranges),*], false)),
                BOUNDARY_FIXED_BRANCHES,
                #width,
                |bytes, start| #at_start_boundary,
                |bytes, end| #at_end_boundary,
                #skip_word,
                #ascii_word_mask,
                |character| #word,
                #utf8,
            )
        }
    }
}

pub(super) fn lower_boundary_class_suffix(
    plan: BoundaryClassSuffixCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let suffix = Literal::byte_string(plan.suffix.as_bytes());
    let suffix_first = Literal::u8_unsuffixed(plan.suffix.as_bytes()[0]);
    let suffix_len = plan.suffix.len();
    let min = plan.min as usize;
    let max = plan.max as usize;
    let class_test = em.class_test(&plan.class, &quote! { ch });
    let recover = plan.ascii_mask.map_or_else(
        || {
            quote! {
                while matched < #max && cursor > from {
                    let previous = #rt::prev_char_boundary(bytes, cursor);
                    let (ch, _) = #rt::decode_char(bytes, previous);
                    if !(#class_test) {
                        break;
                    }
                    starts[matched] = previous;
                    matched += 1;
                    cursor = previous;
                }
            }
        },
        |mask| {
            let mask = Literal::u128_suffixed(mask);
            quote! {
                while matched < #max && cursor > from {
                    let previous = cursor - 1;
                    let byte = bytes[previous];
                    if byte >= 128 || (#mask >> byte) & 1 == 0 {
                        break;
                    }
                    starts[matched] = previous;
                    matched += 1;
                    cursor = previous;
                }
            }
        },
    );
    let at_start_boundary = boundary_test(
        plan.start,
        &quote! { bytes },
        &quote! { candidate_start },
        rt,
    );
    let at_end_boundary = boundary_test(plan.end, &quote! { bytes }, &quote! { suffix_end }, rt);
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            let mut count = 0;
            let mut from = 0usize;
            while let ::core::option::Option::Some(suffix_start) =
                #rt::find_byte_set(bytes, from, &[#suffix_first])
            {
                let suffix_end = suffix_start + #suffix_len;
                if suffix_end > bytes.len()
                    || !bytes[suffix_start..].starts_with(#suffix)
                    || !(#at_end_boundary)
                {
                    from = suffix_start + 1;
                    continue;
                }

                let mut starts = [0usize; #max];
                let mut cursor = suffix_start;
                let mut matched = 0usize;
                #recover

                let mut run_len = ::core::cmp::min(matched, #max);
                let mut matched_start = ::core::option::Option::None;
                while run_len >= #min {
                    let candidate_start = starts[run_len - 1];
                    if #at_start_boundary {
                        matched_start = ::core::option::Option::Some(candidate_start);
                        break;
                    }
                    if run_len == #min {
                        break;
                    }
                    run_len -= 1;
                }
                if matched_start.is_some() {
                    count += 1;
                    from = suffix_end;
                } else {
                    from = suffix_start + 1;
                }
            }
            count
        }
    }
}

pub(super) fn lower_boundary_word_suffix(
    plan: BoundaryWordSuffixCount,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    const ASCII_WORD_MASK: u128 = {
        let mut mask = 0u128;
        let mut b = 0u8;
        while b < 128 {
            if b.is_ascii_alphanumeric() || b == b'_' {
                mask |= 1u128 << b;
            }
            b += 1;
        }
        mask
    };
    let rt = &cx.opts.runtime_path;
    let suffix_bytes = plan.suffix.as_bytes();
    let suffix_first = Literal::u8_unsuffixed(suffix_bytes[0]);
    let suffix_len = Literal::usize_unsuffixed(suffix_bytes.len());
    let first_mask = Literal::u128_suffixed(plan.first_mask);
    let word_mask = Literal::u128_suffixed(ASCII_WORD_MASK);
    let min_needed = Literal::usize_unsuffixed(plan.min as usize + 1);
    let suffix_check = if suffix_bytes.len() == 1 {
        TokenStream::new()
    } else {
        let suffix = Literal::byte_string(suffix_bytes);
        quote! {
            if suffix_end > bytes.len() || !bytes[suffix_start..].starts_with(#suffix) {
                from = suffix_start + 1;
                continue;
            }
        }
    };
    let count_step = if plan.min == 0 {
        TokenStream::new()
    } else {
        quote! { run_chars += 1; }
    };
    let count_decl = if plan.min == 0 {
        TokenStream::new()
    } else {
        quote! { let mut run_chars = 0usize; }
    };
    let min_check = if plan.min == 0 {
        quote! { cursor < suffix_start }
    } else {
        quote! { run_chars >= #min_needed }
    };
    let walk_back = if plan.unicode_word {
        quote! {
            while cursor > from {
                let byte = bytes[cursor - 1];
                if byte < 0x80 {
                    if (#word_mask >> byte) & 1 == 0 {
                        break;
                    }
                    cursor -= 1;
                } else {
                    let previous = #rt::prev_char_boundary(bytes, cursor);
                    let (ch, _) = #rt::decode_char(bytes, previous);
                    if !#rt::is_word_char(ch) {
                        break;
                    }
                    cursor = previous;
                }
                #count_step
            }
        }
    } else {
        quote! {
            while cursor > from {
                let byte = bytes[cursor - 1];
                if byte >= 0x80 || (#word_mask >> byte) & 1 == 0 {
                    break;
                }
                cursor -= 1;
                #count_step
            }
        }
    };
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            let mut count = 0usize;
            let mut from = 0usize;
            while let ::core::option::Option::Some(suffix_start) =
                #rt::find_byte_set(bytes, from, &[#suffix_first])
            {
                let suffix_end = suffix_start + #suffix_len;
                #suffix_check
                let mut cursor = suffix_start;
                #count_decl
                #walk_back
                if #min_check {
                    let first = bytes[cursor];
                    if first < 0x80 && (#first_mask >> first) & 1 != 0 {
                        count += 1;
                        from = suffix_end;
                        continue;
                    }
                }
                from = suffix_start + 1;
            }
            count
        }
    }
}

pub(super) fn lower_boundary_prefixed_class_tail(
    plan: BoundaryPrefixedClassTailCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let prefix = Literal::byte_string(&plan.prefix);
    let candidate = Literal::u8_unsuffixed(plan.candidate);
    let candidate_offset = Literal::usize_unsuffixed(plan.candidate_offset);
    let class_mask = Literal::u128_suffixed(plan.class_mask);
    let min = Literal::usize_unsuffixed(plan.min as usize);
    let class_test = em.class_test(&plan.class, &quote! { ch });
    let at_start_boundary = boundary_test(plan.start, &quote! { bytes }, &quote! { start }, rt);
    let at_end_boundary = boundary_test(plan.end, &quote! { bytes }, &quote! { candidate_end }, rt);
    quote! {
        static BOUNDARY_PREFIXED_CLASS_FINDER: #rt::OnceLock<#rt::Substring> =
            #rt::OnceLock::new();

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            let finder = BOUNDARY_PREFIXED_CLASS_FINDER
                .get_or_init(|| #rt::Substring::new(#prefix));
            let mut count = 0usize;
            let mut from = 0usize;
            while let ::core::option::Option::Some(start) =
                finder.find_with_byte_probe(bytes, from, #candidate, #candidate_offset)
            {
                if !(#at_start_boundary) {
                    from = start + 1;
                    continue;
                }
                let tail_start = start + #prefix.len();
                let mut candidate_end = tail_start;
                while candidate_end < bytes.len() {
                    let byte = bytes[candidate_end];
                    if byte >= 0x80 || (#class_mask >> byte) & 1 == 0 {
                        break;
                    }
                    candidate_end += 1;
                }
                if candidate_end - tail_start < #min {
                    from = start + 1;
                    continue;
                }
                while candidate_end - tail_start > #min && !(#at_end_boundary) {
                    let ch = bytes[candidate_end - 1] as char;
                    if !(#class_test) {
                        break;
                    }
                    candidate_end -= 1;
                }
                if #at_end_boundary {
                    count += 1;
                    from = candidate_end;
                } else {
                    from = start + 1;
                }
            }
            count
        }
    }
}

pub(super) fn lower_fixed_byte_run_class(
    plan: FixedByteRunClassCount,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let prefix = Literal::byte_string(&plan.prefix);
    let run = Literal::u8_unsuffixed(plan.run);
    let min = Literal::usize_unsuffixed(plan.min);
    let max = Literal::usize_unsuffixed(plan.max);
    let final_mask = Literal::u128_suffixed(plan.final_mask);
    quote! {
        static FIXED_BYTE_RUN_CLASS_FINDER: #rt::OnceLock<#rt::Substring> =
            #rt::OnceLock::new();

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_fixed_byte_run_class(
                bytes,
                #prefix,
                #run,
                #min,
                #max,
                #final_mask,
                &FIXED_BYTE_RUN_CLASS_FINDER,
            )
        }
    }
}

pub(super) fn utf8_class_unit(class: &CharClass, opts: &EmitContext) -> TokenStream {
    let rt = &opts.runtime_path;
    let emitter = Emitter::new(rt.clone(), Dir::Forward, 1);
    let test = emitter.class_test(class, &quote! { character });
    let mut members = [0u64; 1024];
    for value in 0u32..0x10000 {
        if char::from_u32(value).is_some_and(|character| class.contains(character)) {
            members[value as usize >> 6] |= 1u64 << (value & 63);
        }
    }
    let ascii = (0u8..128).map(|byte| class.contains(char::from(byte)));
    let mut prefixes = vec![0u8; 65536];
    for first in 0u8..128 {
        let state = 2 | u8::from(class.contains(char::from(first)));
        for second in 0u8..=255 {
            prefixes[usize::from(u16::from_le_bytes([first, second]))] = state;
        }
    }
    for lead in 0xC2u8..=0xF4 {
        for second in 0x80u8..=0xBF {
            let (candidate, width) = if lead < 0xE0 {
                (
                    (members[usize::from(lead & 31)] >> (second & 63)) & 1 != 0,
                    2,
                )
            } else if lead < 0xF0 {
                let row = (usize::from(lead & 15) << 6) | usize::from(second & 63);
                (members[row] != 0, 3)
            } else {
                (true, 4)
            };
            prefixes[usize::from(u16::from_le_bytes([lead, second]))] =
                (width << 1) | u8::from(candidate);
        }
    }
    let prefixes = Literal::byte_string(&prefixes);
    let members = members.map(Literal::u64_suffixed);
    let ranges = ascii_member_ranges(|byte| class.contains(char::from(byte)))
        .into_iter()
        .map(|(lo, hi)| quote! { (#lo, #hi) });
    let probes = (0usize..8).map(|offset| {
        let next = offset + 1;
        quote! {
            let prefix = usize::from(u16::from_le_bytes([window[#offset], window[#next]]));
            if PREFIXES[prefix] & 1 != 0 {
                return ::core::option::Option::Some(at + #offset);
            }
        }
    });
    quote! {
        {
        const ASCII: [bool; 128] = [#(#ascii),*];
        const PREFIXES: &[u8; 65536] = #prefixes;
        const MEMBERS: [u64; 1024] = [#(#members),*];
        #[inline(always)]
        fn classify(bytes: &[u8], at: usize) -> (bool, usize) {
            if bytes.len() - at < 2 {
                (ASCII[usize::from(bytes[at])], 1usize)
            } else {
                let prefix = usize::from(u16::from_le_bytes([bytes[at], bytes[at + 1]]));
                let state = PREFIXES[prefix];
                let width = usize::from(state >> 1);
                if state & 1 == 0 {
                    (false, width)
                } else if width <= 2 {
                    (true, width)
                } else if width == 3 {
                    let row = (usize::from(bytes[at] & 15) << 6) | usize::from(bytes[at + 1] & 63);
                    let member = (MEMBERS[row] >> (bytes[at + 2] & 63)) & 1;
                    (member != 0, 3usize)
                } else {
                    let (character, width) = #rt::decode_char(bytes, at);
                    (#test, width)
                }
            }
        }
        #[inline(always)]
        fn first(bytes: &[u8], mut at: usize) -> ::core::option::Option<usize> {
            while let ::core::option::Option::Some(window) =
                bytes.get(at..).and_then(|tail| tail.get(..9))
            {
                #(#probes)*
                at += 8;
                if window[..8].is_ascii() {
                    static SCANNER: #rt::OnceLock<#rt::RangeScanner> =
                        #rt::OnceLock::new();
                    at = SCANNER.get_or_init(|| {
                        #rt::RangeScanner::new(&[#(#ranges),*], true)
                    }).find(bytes, at)?;
                }
            }
            while bytes.len().saturating_sub(at) >= 2 {
                let prefix = usize::from(u16::from_le_bytes([bytes[at], bytes[at + 1]]));
                if PREFIXES[prefix] & 1 != 0 {
                    return ::core::option::Option::Some(at);
                }
                at += 1;
            }
            bytes.get(at).filter(|byte| byte.is_ascii() && ASCII[usize::from(**byte)])
                .map(|_| at)
        }
        (classify, first)
        }
    }
}

pub(super) fn singleton_run_count_guard(
    opts: &EmitContext,
    ranges: &[(u8, u8)],
    include_high: bool,
    min: usize,
    count: TokenStream,
) -> Option<TokenStream> {
    let rt = &opts.runtime_path;
    match ranges {
        [(low, high)]
            if low == high
                && !include_high
                && (2..=32).contains(&min)
                && opts.heuristics
                && !opts.bytes
                && !opts.right_to_left
                && opts.forced_backend.is_none()
                && opts.forced_operation.is_none() =>
        {
            let needle = Literal::byte_string(&vec![*low; min]);
            let byte = Literal::u8_unsuffixed(*low);
            Some(quote! {
                if bytes.len() >= 64 && !bytes.starts_with(#needle) {
                    #[inline(never)]
                    fn count_with_required_run(bytes: &[u8]) -> usize {
                        let ::core::option::Option::Some(first) =
                            #rt::find_byte_set(bytes, 0, &[#byte])
                        else {
                            return 0;
                        };
                        static REQUIRED_RUN: #rt::OnceLock<#rt::Substring> =
                            #rt::OnceLock::new();
                        let finder = REQUIRED_RUN.get_or_init(|| #rt::Substring::new(#needle));
                        let ::core::option::Option::Some(start) = finder.find(bytes, first) else {
                            return 0;
                        };
                        #count
                    }
                    return count_with_required_run(bytes);
                }
            })
        }
        _ => None,
    }
}

/// The vectorized `count` for a pure byte-scannable `C{min,}`: the number of
/// maximal class runs at least `min` bytes long.
pub(super) fn byte_class_run_count(
    opts: &EmitContext,
    ranges: &[(u8, u8)],
    include_high: bool,
    min: usize,
) -> TokenStream {
    let rt = &opts.runtime_path;
    let class = byte_run_class(ranges, include_high);
    let minimum = (min >= 16).then(|| {
        quote! {
            if bytes.len() < #min {
                return 0;
            }
        }
    });
    let required_run = singleton_run_count_guard(
        opts,
        ranges,
        include_high,
        min,
        quote! { CLASS.count_runs(&bytes[start..], #min) },
    );
    let min = Literal::usize_unsuffixed(min);
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #minimum
            static CLASS: #rt::ByteClass = #rt::ByteClass::new(#class);
            #required_run
            CLASS.count_runs(bytes, #min)
        }
    }
}

pub(super) fn bounded_byte_class_run_count(root: &Node, opts: &EmitContext) -> Option<TokenStream> {
    if !opts.heuristics
        || opts.bytes
        || opts.right_to_left
        || opts.forced_backend.is_some()
        || opts.forced_operation.is_some()
    {
        return None;
    }
    let (class, min, max) = match root {
        Node::Capture { child, .. } | Node::Atomic(child) => {
            return bounded_byte_class_run_count(child, opts);
        }
        Node::SingleLoop {
            unit,
            min,
            max,
            kind: LoopKind::Greedy | LoopKind::Atomic,
        } if (1..=32).contains(min) && min < max && *max != INFINITE => {
            (crate::reduce::unit_to_class(unit), *min, *max)
        }
        _ => return None,
    };
    let (ranges, false) = class_run_ranges(&class)? else {
        return None;
    };
    let rt = &opts.runtime_path;
    let ranges = ranges.into_iter().map(|(low, high)| {
        let low = Literal::u8_suffixed(low);
        let high = Literal::u8_suffixed(high);
        quote! { (#low, #high) }
    });
    let min = Literal::usize_unsuffixed(min as usize);
    let max = Literal::usize_unsuffixed(max as usize);
    Some(quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            if bytes.len() < #min {
                return 0;
            }
            static BOUNDED_RUN: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
            let scanner =
                BOUNDED_RUN.get_or_init(|| #rt::RangeScanner::new(&[#(#ranges),*], false));
            let mut count = 0usize;
            let mut from = 0usize;
            while let ::core::option::Option::Some(start) = scanner.find_run(bytes, from, #min) {
                let end = scanner.find_complement(bytes, start + #min).unwrap_or(bytes.len());
                let run_len = end - start;
                count += run_len / #max + usize::from(run_len % #max >= #min);
                from = end + 1;
            }
            count
        }
    })
}

/// Count a pure class repetition with the byte counters when its bounds and
/// class are supported.
pub(super) fn pure_byte_class_run_count(root: &Node, opts: &EmitContext) -> Option<TokenStream> {
    if let Some(count) = bounded_byte_class_run_count(root, opts) {
        return Some(count);
    }
    let Some(MaximalClassRunCount::Pure { class, min }) = maximal_class_run_count(root) else {
        return None;
    };
    let (ranges, include_high) = class_run_ranges(&class)?;
    (!include_high || min == 1)
        .then(|| byte_class_run_count(opts, &ranges, include_high, min as usize))
}

pub(super) fn lower_maximal_class_run(
    plan: MaximalClassRunCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let opts = cx.opts;
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    if let MaximalClassRunCount::WithByteFallback {
        sep_bytes,
        min,
        fallback_bytes,
    } = plan
    {
        let min_usize = min as usize;
        let min_lit = Literal::usize_unsuffixed(min_usize);
        let max_utf8_lit = Literal::usize_unsuffixed(min_usize.saturating_mul(4));
        let sep_lits: Vec<_> = sep_bytes.iter().map(|&b| Literal::u8_suffixed(b)).collect();
        let fb_lits: Vec<_> = fallback_bytes
            .iter()
            .map(|&b| Literal::u8_suffixed(b))
            .collect();
        let is_long_expr = if opts.bytes {
            quote! { len >= #min_lit }
        } else {
            quote! {
                len >= #min_lit
                    && (len >= #max_utf8_lit
                        || #rt::is_ascii(&bytes[pos..run_end])
                        || bytes[pos..run_end]
                            .iter()
                            .filter(|&&b| (b as i8) >= -64)
                            .count()
                            >= #min_lit)
            }
        };
        return quote! {
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                if bytes.len() < #min_lit {
                    return #rt::count_byte_set(bytes, &[#(#fb_lits),*]);
                }
                let mut next_fallback = #rt::scan_to(bytes, 0, &[#(#fb_lits),*]);
                let mut count = 0usize;
                let mut pos = 0usize;
                while pos < bytes.len() {
                    let run_end = #rt::scan_to(bytes, pos, &[#(#sep_lits),*]);
                    let len = run_end - pos;
                    if #is_long_expr {
                        count += 1;
                    } else if next_fallback < run_end {
                        if next_fallback < pos {
                            next_fallback = #rt::scan_to(bytes, pos, &[#(#fb_lits),*]);
                        }
                        if next_fallback < run_end {
                            count += #rt::count_byte_set(
                                &bytes[next_fallback..run_end],
                                &[#(#fb_lits),*],
                            );
                            next_fallback = #rt::scan_to(
                                bytes,
                                run_end.saturating_add(1),
                                &[#(#fb_lits),*],
                            );
                        }
                    }
                    pos = run_end.saturating_add(1);
                }
                count
            }
        };
    }
    let (class, min) = match &plan {
        MaximalClassRunCount::Pure { class, min }
        | MaximalClassRunCount::Wrapped { class, min, .. } => (class, *min),
        MaximalClassRunCount::WithByteFallback { .. } => unreachable!("lowered above"),
    };
    let byte_countable =
        class_run_ranges(class).is_some_and(|(_, include_high)| !include_high || min == 1);
    let minimum = min as usize;
    let min = Literal::usize_unsuffixed(min as usize);
    if matches!(plan, MaximalClassRunCount::Pure { .. }) && !byte_countable {
        let classify = utf8_class_unit(class, opts);
        if matches!(plan, MaximalClassRunCount::Pure { min: 1, .. }) {
            return quote! {
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    let (classify, first) = #classify;
                    let mut count = 0usize;
                    let mut pos = 0usize;
                    while let ::core::option::Option::Some(start) = first(bytes, pos) {
                        pos = start;
                        let (member, width) = classify(bytes, pos);
                        pos += width;
                        if !member {
                            continue;
                        }
                        count += 1;
                        while pos < bytes.len() {
                            let (member, width) = classify(bytes, pos);
                            pos += width;
                            if !member {
                                break;
                            }
                        }
                    }
                    count
                }
            };
        }
        let skip = class_ascii_membership_exact(class).then(|| {
            let first = emit_class_start(class, opts);
            quote! {
                if run == 0 {
                    pos = (#first)(bytes, pos + clen).unwrap_or(bytes.len());
                    continue;
                }
            }
        });
        return quote! {
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                let classify = (#classify).0;
                let mut count = 0usize;
                let mut run = 0usize;
                let mut pos = 0usize;
                while pos < bytes.len() {
                    let (member, clen) = classify(bytes, pos);
                    if member {
                        run += 1;
                    } else {
                        #skip
                        count += usize::from(run >= #min);
                        run = 0;
                    }
                    pos += clen;
                }
                count + usize::from(run >= #min)
            }
        };
    }
    let (ranges, include_high) =
        class_run_ranges(class).expect("wrapped recognizer requires a byte-scannable class");
    if let MaximalClassRunCount::Pure { .. } = plan {
        return byte_class_run_count(opts, &ranges, include_high, minimum);
    }
    let ranges = ranges.iter().map(|(start, end)| {
        let start = Literal::u8_unsuffixed(*start);
        let end = Literal::u8_unsuffixed(*end);
        quote! { (#start, #end) }
    });
    let count = match plan {
        MaximalClassRunCount::Pure { .. } | MaximalClassRunCount::WithByteFallback { .. } => {
            unreachable!("lowered above")
        }
        MaximalClassRunCount::Wrapped {
            padding,
            padding_max,
            left,
            right_anchor,
            right,
            ..
        } => {
            let padding_test = em.unit_test(&padding, &quote! { ch });
            let left_test = em.unit_test(&left, &quote! { ch });
            let right_test = em.unit_test(&right, &quote! { ch });
            let padding_max = Literal::u32_unsuffixed(padding_max);
            let end_test = match right_anchor {
                AnchorKind::End => quote! { tail_end == bytes.len() },
                AnchorKind::EndZ => {
                    let terminator = Literal::u8_unsuffixed(opts.line_terminator);
                    quote! { #rt::is_end_z(bytes, tail_end, #terminator) }
                }
                AnchorKind::EndZAny(set) => {
                    let set = char_slice(set);
                    quote! { #rt::is_end_z_any(bytes, tail_end, #set) }
                }
                _ => unreachable!("recognizer accepts only end anchors"),
            };
            quote! {
                let scanner = maximal_class_run_scanner();
                let mut count = 0usize;
                let mut from = 0usize;
                while let Some(run_start) = scanner.find_run(bytes, from, #min) {
                    let run_end = scanner
                        .find_complement(bytes, run_start + #min)
                        .unwrap_or(bytes.len());
                    let match_start = if run_start == 0 {
                        Some(0)
                    } else {
                        let previous = #rt::prev_char_boundary(bytes, run_start);
                        let (ch, _) = #rt::decode_char(bytes, previous);
                        (#left_test).then_some(previous)
                    };
                    let Some(match_start) = match_start.filter(|start| *start >= from) else {
                        from = run_end;
                        continue;
                    };

                    let mut tail_end = run_end;
                    let mut padding_count = 0u32;
                    while padding_count < #padding_max && tail_end < bytes.len() {
                        let (ch, char_len) = #rt::decode_char(bytes, tail_end);
                        if !(#padding_test) {
                            break;
                        }
                        tail_end += char_len;
                        padding_count += 1;
                    }
                    let match_end = if #end_test {
                        Some(tail_end)
                    } else if tail_end < bytes.len() {
                        let (ch, char_len) = #rt::decode_char(bytes, tail_end);
                        (#right_test).then_some(tail_end + char_len)
                    } else {
                        None
                    };
                    if let Some(match_end) = match_end {
                        let _ = match_start;
                        count += 1;
                        from = match_end;
                    } else {
                        from = run_end;
                    }
                }
                count
            }
        }
    };
    quote! {
        static MAXIMAL_CLASS_RUN_SCANNER: #rt::OnceLock<#rt::RangeScanner> =
            #rt::OnceLock::new();

        #[inline]
        fn maximal_class_run_scanner() -> &'static #rt::RangeScanner {
            MAXIMAL_CLASS_RUN_SCANNER.get_or_init(|| {
                #rt::RangeScanner::new(&[#(#ranges),*], #include_high)
            })
        }

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #count
        }
    }
}

pub(super) fn lower_class_run_suffix(
    plan: ClassRunSuffixCount,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let mask_bits = (0u8..=127).fold(0u128, |mask, byte| {
        mask | (u128::from(plan.class.contains(byte as char)) << byte)
    });
    let mask = Literal::u128_suffixed(mask_bits);
    let min = Literal::usize_unsuffixed(plan.min as usize);
    let prefix_guard = (plan.suffixes.len() > 1).then(|| {
        let short_max = Literal::u64_unsuffixed(SHORT_BAND_MAX_LEN);
        let (ranges, include_high) =
            class_run_ranges(&plan.class).expect("suffix counter requires ASCII class membership");
        debug_assert!(!include_high);
        let ranges = ranges.iter().map(|(lo, hi)| quote! { (#lo, #hi) });
        quote! {
            if bytes.len() > #short_max {
                static CLASS_RUN_PREFIX: #rt::OnceLock<#rt::RangeScanner> =
                    #rt::OnceLock::new();
                let scanner = CLASS_RUN_PREFIX
                    .get_or_init(|| #rt::RangeScanner::new(&[#(#ranges),*], false));
                let ::core::option::Option::Some(start) = scanner.find_run(bytes, 0, #min)
                else {
                    return 0;
                };
                from = start + #min;
            }
        }
    });
    let suffix_len = Literal::usize_unsuffixed(plan.suffixes[0].len());
    let (defs, prep, next_suffix) = if plan.suffixes.len() == 1 {
        let single_prefix = (mask_bits.is_power_of_two()
            && super::scan::class_matches_no_non_ascii(&plan.class))
        .then_some(mask_bits.trailing_zeros() as u8);
        if let Some(prefix_byte) = single_prefix {
            let prefix_len = (plan.min as usize).min(4);
            let mut needle_bytes = Vec::with_capacity(prefix_len + plan.suffixes[0].len());
            needle_bytes.resize(prefix_len, prefix_byte);
            needle_bytes.extend_from_slice(plan.suffixes[0].as_bytes());
            let needle = Literal::byte_string(&needle_bytes);
            if !plan.grouped && plan.min <= 4 && needle_bytes.len() <= 3 {
                // The suffix starts outside the run, so its shortest accepted
                // prefix preserves each match end and nonoverlapping count.
                let count = exact_literal_count_body(
                    &needle_bytes,
                    rt,
                    &quote! {
                        CLASS_RUN_SUFFIX.get_or_init(|| #rt::Substring::new(#needle))
                    },
                );
                let min_bytes = Literal::usize_unsuffixed(needle_bytes.len());
                return quote! {
                    static CLASS_RUN_SUFFIX: #rt::OnceLock<#rt::Substring> =
                        #rt::OnceLock::new();

                    #[inline]
                    pub fn count(bytes: &[u8]) -> usize {
                        if bytes.len() < #min_bytes {
                            return 0;
                        }
                        #count
                    }
                };
            }
            let prefix_len = Literal::usize_unsuffixed(prefix_len);
            (
                quote! {
                    static CLASS_RUN_SUFFIX: #rt::OnceLock<#rt::Substring> =
                        #rt::OnceLock::new();
                },
                quote! {
                    let finder = CLASS_RUN_SUFFIX.get_or_init(|| #rt::Substring::new(#needle));
                },
                quote! { finder.find(bytes, from).map(|pos| pos + #prefix_len) },
            )
        } else {
            let suffix = Literal::byte_string(plan.suffixes[0].as_bytes());
            (
                quote! {
                    static CLASS_RUN_SUFFIX: #rt::OnceLock<#rt::Substring> =
                        #rt::OnceLock::new();
                },
                quote! {
                    let finder = CLASS_RUN_SUFFIX.get_or_init(|| #rt::Substring::new(#suffix));
                },
                quote! { finder.find(bytes, from) },
            )
        }
    } else {
        let stops = plan.suffixes.iter().map(|suffix| suffix.as_bytes()[0]);
        if plan.suffixes.len() <= 3 {
            (
                TokenStream::new(),
                TokenStream::new(),
                quote! {
                    {
                        let start = #rt::scan_to(bytes, from, &[#(#stops),*]);
                        (start < bytes.len()).then_some(start)
                    }
                },
            )
        } else {
            let ranges = stops.map(|byte| quote! { (#byte, #byte) });
            (
                quote! {
                    static CLASS_RUN_SUFFIX: #rt::OnceLock<#rt::RangeScanner> =
                        #rt::OnceLock::new();
                },
                quote! {
                    let finder = CLASS_RUN_SUFFIX
                        .get_or_init(|| #rt::RangeScanner::new(&[#(#ranges),*], false));
                },
                quote! { finder.find(bytes, from) },
            )
        }
    };
    let grouped = plan.grouped;
    quote! {
        #defs

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            let mut from = 0usize;
            #prefix_guard
            #prep
            let member = |byte: u8| byte < 128 && (#mask >> byte) & 1 != 0;
            let mut count = 0usize;
            let mut consumed = 0usize;
            let mut previous_end: ::core::option::Option<usize> = ::core::option::Option::None;
            while let ::core::option::Option::Some(start) = #next_suffix {
                // The suffix starts outside the class, so its preceding minimum
                // determines existence without reconstructing the match start.
                if start - consumed >= #min
                    && bytes[start - #min..start].iter().rev().all(|&byte| member(byte))
                {
                    if !#grouped || previous_end.is_none_or(|end| {
                        bytes[end..start].iter().any(|&byte| !member(byte))
                    }) {
                        count += 1;
                    }
                    from = start + #suffix_len;
                    consumed = from;
                    previous_end = ::core::option::Option::Some(from);
                } else {
                    from = start + 1;
                }
            }
            count
        }
    }
}

pub(super) fn lower_paired_class(
    class: CharClass,
    pair: [u8; 2],
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let members = lower_single_class(class, cx);
    let rt = &cx.opts.runtime_path;
    emit_paired_class_count(members, pair, rt, cx.required_count_guard)
}

pub(super) fn emit_paired_class_count(
    members: TokenStream,
    pair: [u8; 2],
    rt: &TokenStream,
    guard: &TokenStream,
) -> TokenStream {
    let pair = Literal::byte_string(&pair);
    quote! {
        mod __paired_class_members {
            use super::*;
            #members
        }

        static CLASS_PAIR: #rt::OnceLock<#rt::Substring> = #rt::OnceLock::new();

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #guard
            let members = __paired_class_members::count(bytes);
            if members < 2 {
                return members;
            }
            // Distinct pair members cannot overlap, and each pair merges two singleton matches.
            members - CLASS_PAIR.get_or_init(|| #rt::Substring::new(#pair)).count(bytes, 2)
        }
    }
}

pub(super) fn lower_disjoint_class_literals(
    class: CharClass,
    literals: Vec<String>,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let starts = disjoint_class_literal_starts(&class, &literals);
    let members = lower_single_class(class, cx);
    let rt = &cx.opts.runtime_path;
    emit_disjoint_class_literal_count(members, &starts, &literals, rt, cx.required_count_guard)
}

pub(super) fn emit_disjoint_class_literal_count(
    members: TokenStream,
    starts: &[u8],
    literals: &[String],
    rt: &TokenStream,
    guard: &TokenStream,
) -> TokenStream {
    let trim_prefix = starts.len() == 3
        && literals.len() == 2
        && literals[0].as_bytes()[0] != literals[1].as_bytes()[0]
        && literals
            .iter()
            .all(|literal| literal.bytes().all(|byte| byte.is_ascii_alphabetic()))
        && starts.iter().any(|byte| {
            byte.is_ascii_digit()
                && !literals
                    .iter()
                    .any(|literal| literal.as_bytes().first() == Some(byte))
        });
    let short_count = trim_prefix.then(|| {
        // Recognition proves that no literal byte belongs to the class.
        let class = starts
            .iter()
            .copied()
            .filter(|byte| {
                !literals
                    .iter()
                    .any(|literal| literal.as_bytes().first() == Some(byte))
            })
            .map(Literal::u8_unsuffixed);
        let literals = literals.iter().map(|literal| {
            let needle = Literal::byte_string(literal.as_bytes());
            let length = Literal::usize_unsuffixed(literal.len());
            quote! {
                if bytes[from..].starts_with(#needle) {
                    count += 1;
                    from += #length;
                    continue;
                }
            }
        });
        quote! {
            if bytes.len() <= 32 {
                #[inline(never)]
                fn count_disjoint_class_literals_short(bytes: &[u8]) -> usize {
                    let mut count = 0;
                    let mut from = 0;
                    while from < bytes.len() {
                        let byte = bytes[from];
                        if false #(|| byte == #class)* {
                            count += 1;
                            from += 1;
                            continue;
                        }
                        #(#literals)*
                        from += 1;
                    }
                    count
                }
                return count_disjoint_class_literals_short(bytes);
            }
        }
    });
    let dispatch = if trim_prefix {
        let starts = starts.iter().copied().map(Literal::u8_unsuffixed);
        quote! {
            let start = #rt::scan_to(bytes, 0, &[#(#starts),*]);
            if start == bytes.len() {
                return 0;
            }
            if start >= 256 {
                count_disjoint_class_literals(&bytes[start..])
            } else {
                count_disjoint_class_literals(bytes)
            }
        }
    } else if starts.len() <= 3 {
        let starts = starts.iter().copied().map(Literal::u8_unsuffixed);
        quote! {
            if #rt::find_byte_set(bytes, 0, &[#(#starts),*]).is_none() {
                return 0;
            }
            count_disjoint_class_literals(bytes)
        }
    } else {
        quote! { count_disjoint_class_literals(bytes) }
    };
    let mut definitions = Vec::new();
    let mut counts = Vec::new();
    for (index, literal) in literals.iter().enumerate() {
        let finder = format_ident!("DISJOINT_CLASS_LITERAL_{index}");
        let needle = Literal::byte_string(literal.as_bytes());
        definitions.push(quote! {
            static #finder: #rt::OnceLock<#rt::Substring> = #rt::OnceLock::new();
        });
        let count = exact_literal_count_body(
            literal.as_bytes(),
            rt,
            &quote! { #finder.get_or_init(|| #rt::Substring::new(#needle)) },
        );
        counts.push(quote! { { #count } });
    }
    quote! {
        mod __disjoint_class_members {
            use super::*;
            #members
        }
        #(#definitions)*

        #[inline(never)]
        fn count_disjoint_class_literals(bytes: &[u8]) -> usize {
            __disjoint_class_members::count(bytes) + (#(#counts)+*)
        }

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            if bytes.is_empty() {
                return 0;
            }
            #short_count
            #guard
            #dispatch
        }
    }
}

pub(super) fn lower_disjoint_fixed_class_runs(
    runs: Vec<(CharClass, u32)>,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let mut short_classes = [0u16; 256];
    let mut modules = Vec::with_capacity(runs.len());
    let mut counts = Vec::with_capacity(runs.len());
    for (index, (class, width)) in runs.into_iter().enumerate() {
        if width <= 32 {
            // Keep the branch identity above its width, including equal-width branches.
            let descriptor = (u16::try_from(index + 1).expect("bounded branch index") << 8)
                | u16::try_from(width).expect("short width fits in u16");
            for byte in 0u8..128 {
                if class.contains(byte as char) {
                    short_classes[usize::from(byte)] = descriptor;
                }
            }
        }
        let name = format_ident!("__disjoint_class_{index}");
        let body = if width == 1 {
            lower_single_class(class, cx)
        } else {
            lower_fixed_class_run(&class, width, cx)
        };
        modules.push(quote! {
            mod #name {
                use super::*;
                #body
            }
        });
        counts.push(quote! { #name::count(bytes) });
    }
    let guard = cx.required_count_guard;
    let short_classes = short_classes.into_iter().map(Literal::u16_unsuffixed);
    quote! {
        static SHORT_CLASS_RUNS: [u16; 256] = [#(#short_classes),*];
        #(#modules)*

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            if bytes.len() <= 32 {
                let mut previous_class = 0u16;
                let mut run = 0usize;
                let mut count = 0usize;
                for &byte in bytes {
                    let class = SHORT_CLASS_RUNS[usize::from(byte)];
                    if class == 0 {
                        previous_class = 0;
                        run = 0;
                        continue;
                    }
                    if class != previous_class {
                        previous_class = class;
                        run = 0;
                    }
                    run += 1;
                    if run == usize::from(class & 0xff) {
                        count += 1;
                        run = 0;
                    }
                }
                return count;
            }
            #guard
            #(#counts)+*
        }
    }
}

pub(super) fn lower_fixed_class_run(
    class: &CharClass,
    width: u32,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let width = Literal::usize_unsuffixed(width as usize);
    let (ranges, include_high) =
        class_run_ranges(class).expect("fixed class run recognizer requires ASCII membership");
    debug_assert!(!include_high);
    let ranges = ranges.iter().map(|(lo, hi)| {
        let lo = Literal::u8_unsuffixed(*lo);
        let hi = Literal::u8_unsuffixed(*hi);
        quote! { (#lo, #hi) }
    });
    quote! {
        static FIXED_CLASS_RUN_SCANNER: #rt::OnceLock<#rt::RangeScanner> =
            #rt::OnceLock::new();

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            let scanner = FIXED_CLASS_RUN_SCANNER
                .get_or_init(|| #rt::RangeScanner::new(&[#(#ranges),*], false));
            let mut count = 0usize;
            let mut from = 0usize;
            while let ::core::option::Option::Some(start) = scanner.find_run(bytes, from, #width) {
                let end = scanner.find_complement(bytes, start + #width).unwrap_or(bytes.len());
                count += (end - start) / #width;
                from = end;
            }
            count
        }
    }
}

pub(super) fn lower_small_ascii_run(
    needles: &[u8],
    min: u32,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let min = min as usize;
    let ranges = needles.iter().map(|byte| quote! { (#byte, #byte) });
    quote! {
        static SMALL_ASCII_RUN: #rt::OnceLock<#rt::RangeScanner> =
            #rt::OnceLock::new();

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            let run = SMALL_ASCII_RUN.get_or_init(|| {
                #rt::RangeScanner::new(&[#(#ranges),*], false)
            });
            let mut count = 0;
            let mut from = 0;
            while let ::core::option::Option::Some(start) =
                run.find_pair(run, bytes, from)
            {
                let end = run
                    .find_complement(bytes, start + #min)
                    .unwrap_or(bytes.len());
                count += 1;
                from = end;
            }
            count
        }
    }
}

/// Fewest ASCII members for which one nibble lookup beats a comparison per
/// member.
pub(super) const COUNTED_CLASS_MIN_ASCII: usize = 8;

/// Count a class of UTF-8 text with the runtime `ClassCounter`, which tests
/// any set of ASCII members at a fixed cost and decodes only the characters
/// outside ASCII that the class does not settle wholesale.
///
/// Declines a class whose only members are a few ASCII bytes, which a
/// comparison per member counts faster.
pub(super) fn lower_counted_class(
    class: &CharClass,
    em: &Emitter,
    rt: &TokenStream,
) -> Option<TokenStream> {
    let (definitions, count) = counted_class_parts(class, em, rt)?;
    Some(quote! {
        #definitions

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #count
        }
    })
}

pub(super) fn counted_class_parts(
    class: &CharClass,
    em: &Emitter,
    rt: &TokenStream,
) -> Option<(TokenStream, TokenStream)> {
    let ascii = (0u8..=127).fold(0u128, |mask, byte| {
        mask | (u128::from(class.contains(byte as char)) << byte)
    });
    let mut defs = TokenStream::new();
    let (non_ascii, test) = if class_matches_no_non_ascii(class) {
        if (ascii.count_ones() as usize) < COUNTED_CLASS_MIN_ASCII {
            return None;
        }
        (quote! { None }, quote! { |_| false })
    } else if class_matches_all_non_ascii(class) {
        (quote! { All }, quote! { |_| true })
    } else {
        let ranges = crate::dfa::class_ranges(class);
        let pairs = lead_pair_verdicts(&ranges);
        let thirds = third_byte_verdicts(&ranges, &pairs);
        let third_count = thirds.len();
        // A table that decides every pair never consults the test.
        let test =
            if pairs.iter().enumerate().any(|(row, [_, mixed])| {
                *mixed != 0 && (thirds.is_empty() || !(30..46).contains(&row))
            }) {
                let test = em.class_test(class, &quote! { ch });
                quote! { |ch: char| #test }
            } else {
                quote! { |_| false }
            };
        let rows = pairs.iter().map(|[member, mixed]| {
            let member = Literal::u64_unsuffixed(*member);
            let mixed = Literal::u64_unsuffixed(*mixed);
            quote! { [#member, #mixed] }
        });
        let thirds = thirds.iter().map(|mask| Literal::u64_unsuffixed(*mask));
        defs.extend(quote! {
            static PAIRS: #rt::LeadPairs = [#(#rows),*];
            static THIRDS: [u64; #third_count] = [#(#thirds),*];
        });
        (quote! { Some(&PAIRS, &THIRDS) }, test)
    };
    let ascii = Literal::u128_suffixed(ascii);
    defs.extend(quote! {
        static COUNTER: #rt::ClassCounter =
            #rt::ClassCounter::new(#ascii, #rt::NonAsciiMembers::#non_ascii);
    });
    Some((defs, quote! { COUNTER.count(bytes, #test) }))
}

/// Most mixed three-byte pairs whose third-byte verdicts a counted class
/// tabulates; past it the class test decides them.
pub(super) const MAX_THIRD_BYTE_VERDICTS: usize = 64;

/// For each mixed pair of a three-byte lead in `pairs`, in byte order, the
/// characters of `ranges` it starts, bit `t` for the third byte `0x80 + t`.
/// Empty when more than [`MAX_THIRD_BYTE_VERDICTS`] pairs are mixed.
pub(in crate::emit) fn third_byte_verdicts(
    ranges: &[(char, char)],
    pairs: &[[u64; 2]; 51],
) -> Vec<u64> {
    let mut masks = Vec::new();
    for lead in 0xE0u32..=0xEF {
        let mut mixed = pairs[(lead - 0xC2) as usize][1];
        while mixed != 0 {
            let second = mixed.trailing_zeros();
            mixed &= mixed - 1;
            let block = ((lead & 0x0F) << 12) | (second << 6);
            let mask = ranges.iter().fold(0u64, |mask, &(start, end)| {
                let start = (start as u32).max(block);
                let end = (end as u32).min(block + 63);
                if start > end {
                    return mask;
                }
                let width = end - start + 1;
                let run = if width == 64 {
                    u64::MAX
                } else {
                    (1u64 << width) - 1
                };
                mask | (run << (start - block))
            });
            masks.push(mask);
            if masks.len() > MAX_THIRD_BYTE_VERDICTS {
                return Vec::new();
            }
        }
    }
    masks
}

/// For each well-formed pair of a lead byte and the byte after it, whether
/// every character it starts is in `ranges` and whether only some are.
///
/// A two-byte pair is one character and a three-byte pair a block of 64, so
/// prose resolves almost every character without decoding it. Pairs that no
/// well-formed text holds are left as non-members.
pub(in crate::emit) fn lead_pair_verdicts(ranges: &[(char, char)]) -> [[u64; 2]; 51] {
    let mut verdicts = [[0; 2]; 51];
    for (row, lead) in (0xC2u32..=0xF4).enumerate() {
        for second in 0x80u32..=0xBF {
            let (lo, len) = match lead {
                0xC2..=0xDF => (((lead & 0x1F) << 6) | (second & 0x3F), 1),
                0xE0..=0xEF => (((lead & 0x0F) << 12) | ((second & 0x3F) << 6), 64),
                _ => (((lead & 0x07) << 18) | ((second & 0x3F) << 12), 4096),
            };
            let hi = lo + len - 1;
            let well_formed = match lead {
                0xE0 => second >= 0xA0,
                0xED => second < 0xA0,
                0xF0 => second >= 0x90,
                0xF4 => second < 0x90,
                _ => true,
            };
            if !well_formed {
                continue;
            }
            let covered: u32 = ranges
                .iter()
                .map(|&(start, end)| {
                    let start = (start as u32).max(lo);
                    let end = (end as u32).min(hi);
                    if start <= end { end - start + 1 } else { 0 }
                })
                .sum();
            let bit = 1u64 << (second & 0x3F);
            if covered == len {
                verdicts[row][0] |= bit;
            } else if covered > 0 {
                verdicts[row][1] |= bit;
            }
        }
    }
    verdicts
}

pub(super) fn initial_count_class(root: &Node) -> Option<(CharClass, CharClass)> {
    let Node::Alternate(branches) = peel_capture(root) else {
        return None;
    };
    let [first, second] = branches.as_slice() else {
        return None;
    };
    for (unanchored, anchored) in [(first, second), (second, first)] {
        let Some(class) = single_count_class(unanchored) else {
            continue;
        };
        let Node::Concatenate(parts) = peel_capture(anchored) else {
            continue;
        };
        if let [start, unit] = parts.as_slice()
            && matches!(peel_capture(start), Node::Anchor(AnchorKind::Beginning))
        {
            let initial = match peel_capture(unit) {
                Node::One(ch) => Some(crate::reduce::unit_to_class(&SingleUnit::One(*ch))),
                other => single_count_class(other),
            };
            if let Some(initial) = initial {
                return Some((class, initial));
            }
        }
    }
    None
}

pub(super) fn lower_initial_class(
    class: CharClass,
    initial: CharClass,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let members = lower_single_class(class, cx);
    let guard = cx.required_count_guard;
    let initial_check = if class_matches_no_non_ascii(&initial) {
        let ascii_mask = (0u8..128).fold(0u128, |mask, byte| {
            mask | (u128::from(initial.contains(char::from(byte))) << byte)
        });
        let ascii_mask = Literal::u128_suffixed(ascii_mask);
        quote! {
            if let ::core::option::Option::Some(&first) = bytes.first()
                && first < 0x80
                && (#ascii_mask >> first) & 1 != 0
            {
                return 1 + __initial_class_members::count(&bytes[1..]);
            }
        }
    } else {
        let rt = &cx.opts.runtime_path;
        let initial_test = cx.emitter.class_test(&initial, &quote! { ch });
        quote! {
            if !bytes.is_empty() {
                let (ch, width) = #rt::decode_char(bytes, 0);
                if #initial_test {
                    return 1 + __initial_class_members::count(&bytes[width..]);
                }
            }
        }
    };
    quote! {
        mod __initial_class_members {
            use super::*;
            #members
        }

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #guard
            #initial_check
            __initial_class_members::count(bytes)
        }
    }
}

pub(super) fn endpoint_count_classes(root: &Node) -> Option<[Vec<CharClass>; 2]> {
    let Node::Alternate(branches) = peel_capture(root) else {
        return None;
    };
    if !(2..=MAX_ANCHORED_LITERALS).contains(&branches.len()) {
        return None;
    }
    let mut classes = [Vec::new(), Vec::new()];
    for branch in branches {
        let Node::Concatenate(parts) = peel_capture(branch) else {
            return None;
        };
        let [first, last] = parts.as_slice() else {
            return None;
        };
        let (side, node) = match (peel_capture(first), peel_capture(last)) {
            (Node::Anchor(AnchorKind::Beginning), node) => (0, node),
            (node, Node::Anchor(AnchorKind::End)) => (1, node),
            _ => return None,
        };
        let class = match node {
            Node::One(character) => crate::reduce::unit_to_class(&SingleUnit::One(*character)),
            Node::Notone(character) => {
                crate::reduce::unit_to_class(&SingleUnit::Notone(*character))
            }
            Node::Set(class) => class.clone(),
            Node::SingleLoop {
                unit,
                min: 1,
                max: 1,
                ..
            } => crate::reduce::unit_to_class(unit),
            _ => return None,
        };
        classes[side].push(class);
    }
    classes
        .iter()
        .all(|side| !side.is_empty())
        .then_some(classes)
}

pub(super) fn lower_endpoint_classes(
    classes: [Vec<CharClass>; 2],
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let em = &cx.emitter;
    let start = classes[0]
        .iter()
        .map(|class| em.class_test(class, &quote! { endpoint_first }));
    let one_end = classes[1]
        .iter()
        .map(|class| em.class_test(class, &quote! { endpoint_first }));
    let end = classes[1]
        .iter()
        .map(|class| em.class_test(class, &quote! { endpoint_last }));
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            if bytes.is_empty() {
                return 0;
            }
            let (endpoint_first, endpoint_first_width) = #rt::decode_char(bytes, 0);
            let endpoint_start_matches = #(#start)||*;
            if endpoint_first_width == bytes.len() {
                return usize::from(endpoint_start_matches || (#(#one_end)||*));
            }
            let endpoint_last_at = #rt::prev_char_boundary(bytes, bytes.len());
            let (endpoint_last, _) = #rt::decode_char(bytes, endpoint_last_at);
            usize::from(endpoint_start_matches) + usize::from(#(#end)||*)
        }
    }
}

pub(super) fn lower_single_class(class: CharClass, cx: &RegexCountContext<'_>) -> TokenStream {
    lower_single_class_with(class, cx.opts, cx.emitter)
}

pub(super) fn lower_single_class_with(
    class: CharClass,
    opts: &EmitContext,
    em: &Emitter,
) -> TokenStream {
    let rt = &opts.runtime_path;
    if let Some(bytes) = first_set_bytes(slice::from_ref(&class)) {
        let bytes = bytes.iter();
        return quote! {
            static NEEDLES: &[u8] = &[#(#bytes),*];

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #rt::count_any(bytes, NEEDLES)
            }
        };
    }
    if !opts.bytes
        && let Some(count) = lower_counted_class(&class, em, rt)
    {
        return count;
    }
    if class_ascii_ranges_only(&class) {
        let bytes = (0u8..0x80)
            .filter(|&byte| class.contains(byte as char))
            .collect::<Vec<_>>();
        let len = bytes.len();
        let bytes = bytes.iter();
        return quote! {
            static NEEDLES: [u8; #len] = [#(#bytes),*];

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #rt::count_byte_set(bytes, &NEEDLES)
            }
        };
    }
    if !class.negated && !class.has_ops() {
        let mut needles = Vec::new();
        for item in &class.items {
            let ClassItem::Range(lo, hi) = item else {
                needles.clear();
                break;
            };
            for value in (*lo as u32)..=(*hi as u32) {
                let Some(character) = char::from_u32(value) else {
                    needles.clear();
                    break;
                };
                let mut encoded = [0; 4];
                needles.push(character.encode_utf8(&mut encoded).as_bytes().to_vec());
                if needles.len() > 32 {
                    needles.clear();
                    break;
                }
            }
            if needles.is_empty() {
                break;
            }
        }
        if !needles.is_empty() {
            let ascii = needles
                .iter()
                .filter(|needle| needle.len() == 1)
                .map(|needle| needle[0])
                .collect::<Vec<_>>();
            let unicode = needles
                .iter()
                .filter(|needle| needle.len() > 1)
                .collect::<Vec<_>>();
            if !ascii.is_empty() && !unicode.is_empty() {
                let ascii_len = ascii.len();
                let ascii = ascii.iter();
                let unicode = unicode.iter().map(|needle| {
                    Literal::string(str::from_utf8(needle).expect("encoded characters are UTF-8"))
                });
                return quote! {
                    static ASCII: [u8; #ascii_len] = [#(#ascii),*];
                    static UNICODE: #rt::OnceLock<#rt::LiteralSet> = #rt::OnceLock::new();

                    #[inline]
                    pub fn count(bytes: &[u8]) -> usize {
                        #rt::count_byte_set(bytes, &ASCII)
                            + UNICODE
                                .get_or_init(|| {
                                    #rt::LiteralSet::new(&[#(#unicode),*], false)
                                })
                                .count(bytes)
                    }
                };
            }
            let needles = needles.iter().map(|needle| {
                Literal::string(str::from_utf8(needle).expect("encoded characters are UTF-8"))
            });
            return quote! {
                static SET: #rt::OnceLock<#rt::LiteralSet> = #rt::OnceLock::new();

                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    SET.get_or_init(|| {
                        #rt::LiteralSet::new(&[#(#needles),*], false)
                    }).count(bytes)
                }
            };
        }
    }
    let test = em.class_test(&class, &quote! { ch });
    if opts.bytes || class_run_ranges(&class).is_some_and(|(_, include_high)| !include_high) {
        quote! {
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                bytes
                    .iter()
                    .filter(|&&byte| {
                        let ch = byte as char;
                        #test
                    })
                    .count()
            }
        }
    } else {
        let ascii_mask = Literal::u128_suffixed((0u8..=127).fold(0u128, |mask, byte| {
            mask | (u128::from(class.contains(byte as char)) << byte)
        }));
        quote! {
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                let mut at = 0;
                let mut count = 0;
                while at < bytes.len() {
                    let byte = bytes[at];
                    if byte.is_ascii() {
                        count += ((#ascii_mask >> byte) & 1) as usize;
                        at += 1;
                    } else {
                        let (ch, width) = #rt::decode_char(bytes, at);
                        count += usize::from(#test);
                        at += width;
                    }
                }
                count
            }
        }
    }
}
