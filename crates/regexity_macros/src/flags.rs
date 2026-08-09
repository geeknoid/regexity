use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{
    CountKernel, PlanBackend, RegexBuilder, RegexOperation, RegexSetBuilder,
};
use syn::Ident;
/// Resolve a `dialect = Name` identifier, listing the valid names on failure.
pub(super) fn resolve_dialect(ident: &Ident) -> Result<Dialect, syn::Error> {
    Dialect::from_name(&ident.to_string()).ok_or_else(|| {
        let names: Vec<&str> = Dialect::all().iter().map(|d| Dialect::name(*d)).collect();
        syn::Error::new(
            ident.span(),
            format!(
                "unknown regex dialect `{ident}`; expected one of: {}",
                names.join(", ")
            ),
        )
    })
}

/// Every backend `force_backend = Name` can pin, in the spelling
/// [`RegexBuilder::force_backend`] documents.
const FORCEABLE_BACKENDS: &[(&str, PlanBackend)] = &[
    ("Cps", PlanBackend::Cps),
    ("Dfa", PlanBackend::Dfa),
    ("Nfa", PlanBackend::Nfa),
    ("OnePass", PlanBackend::OnePass),
    ("Reverse", PlanBackend::Reverse),
    ("LazyDfa", PlanBackend::LazyDfa),
    ("Literal", PlanBackend::Literal),
    ("ShiftAnd", PlanBackend::ShiftAnd),
    ("BranchCandidates", PlanBackend::BranchCandidates),
    ("Span", PlanBackend::Span),
    ("NotGenerated", PlanBackend::NotGenerated),
    (
        "CountDeterministic",
        PlanBackend::CountKernel(CountKernel::Deterministic),
    ),
    (
        "CountAnchored",
        PlanBackend::CountKernel(CountKernel::Anchored),
    ),
    (
        "CountEndAnchored",
        PlanBackend::CountKernel(CountKernel::EndAnchored),
    ),
    (
        "CountReverse",
        PlanBackend::CountKernel(CountKernel::Reverse),
    ),
    (
        "CountReverseAutomaton",
        PlanBackend::CountKernel(CountKernel::ReverseAutomaton),
    ),
    (
        "CountLiteral",
        PlanBackend::CountKernel(CountKernel::Literal),
    ),
    (
        "CountCommonPrefixClassSuffix",
        PlanBackend::CountKernel(CountKernel::CommonPrefixClassSuffix),
    ),
    (
        "CountDisjointSuffixLiterals",
        PlanBackend::CountKernel(CountKernel::DisjointSuffixLiterals),
    ),
    (
        "CountOptionalPrefixLiterals",
        PlanBackend::CountKernel(CountKernel::OptionalPrefixLiterals),
    ),
    (
        "CountFoldedLiteralProbe",
        PlanBackend::CountKernel(CountKernel::FoldedLiteralProbe),
    ),
    (
        "CountLiteralSet",
        PlanBackend::CountKernel(CountKernel::LiteralSet),
    ),
    (
        "CountExactLiteral",
        PlanBackend::CountKernel(CountKernel::ExactLiteral),
    ),
    (
        "CountNumericToken",
        PlanBackend::CountKernel(CountKernel::NumericToken),
    ),
    (
        "CountCapturedLiteralSet",
        PlanBackend::CountKernel(CountKernel::CapturedLiteralSet),
    ),
    (
        "CountLazySuffix",
        PlanBackend::CountKernel(CountKernel::LazySuffix),
    ),
    (
        "CountUnicodeWordRuns",
        PlanBackend::CountKernel(CountKernel::UnicodeWordRuns),
    ),
    (
        "CountUnicodePairRuns",
        PlanBackend::CountKernel(CountKernel::UnicodePairRuns),
    ),
    (
        "CountShiftAnd",
        PlanBackend::CountKernel(CountKernel::ShiftAnd),
    ),
    (
        "CountClassRun",
        PlanBackend::CountKernel(CountKernel::ClassRun),
    ),
    ("CountRecord", PlanBackend::CountKernel(CountKernel::Record)),
];

/// Resolve a `force_backend = Name` identifier, listing the valid names on
/// failure.
pub(super) fn resolve_forced_backend(ident: &Ident) -> Result<PlanBackend, syn::Error> {
    let name = ident.to_string();
    FORCEABLE_BACKENDS
        .iter()
        .find(|(candidate, _)| *candidate == name)
        .map(|(_, backend)| *backend)
        .ok_or_else(|| {
            let names: Vec<&str> = FORCEABLE_BACKENDS.iter().map(|(name, _)| *name).collect();
            syn::Error::new(
                ident.span(),
                format!(
                    "unknown regex backend `{ident}`; expected one of: {}",
                    names.join(", ")
                ),
            )
        })
}

pub(super) fn resolve_forced_operation(
    ident: &Ident,
) -> Result<(RegexOperation, PlanBackend), syn::Error> {
    let name = ident.to_string();
    let prefixes = [
        ("IsMatch", RegexOperation::IsMatch),
        ("Find", RegexOperation::Find),
        ("Captures", RegexOperation::Captures),
        ("Count", RegexOperation::Count),
    ];
    for (prefix, operation) in prefixes {
        if let Some(backend_name) = name.strip_prefix(prefix)
            && let Some((_, backend)) = FORCEABLE_BACKENDS.iter().find(|(candidate, _)| {
                *candidate == backend_name
                    || (operation == RegexOperation::Count && *candidate == name)
            })
        {
            return Ok((operation, *backend));
        }
    }
    Err(syn::Error::new(
        ident.span(),
        "unknown forced operation; expected IsMatch/Find/Captures/Count followed by a forceable backend name",
    ))
}

/// Apply a flag identifier (named like a `RegexBuilder` option) to `builder`.
pub(super) fn apply_flag(builder: RegexBuilder, flag: &Ident) -> Result<RegexBuilder, syn::Error> {
    Ok(match flag.to_string().as_str() {
        "case_insensitive" => builder.case_insensitive(true),
        "multi_line" => builder.multi_line(true),
        "dot_matches_new_line" => builder.dot_matches_new_line(true),
        "ignore_whitespace" => builder.ignore_whitespace(true),
        "swap_greed" => builder.swap_greed(true),
        "crlf" => builder.crlf(true),
        "right_to_left" => builder.right_to_left(true),
        "push" => builder.push(true),
        "ecma_script" =>
        {
            #[expect(
                deprecated,
                reason = "the flag is deprecated but still supported, so it must keep working and stay tested"
            )]
            builder.ecma_script(true)
        }
        "octal" => builder.octal(true),
        "bytes" => builder.bytes(true),
        other => {
            return Err(syn::Error::new(
                flag.span(),
                format!(
                    "unknown regex flag `{other}`; expected one of: case_insensitive, \
                     multi_line, dot_matches_new_line, ignore_whitespace, swap_greed, crlf, \
                     right_to_left, push, ecma_script, octal, bytes"
                ),
            ));
        }
    })
}

/// Apply a flag identifier (named like a `RegexSetBuilder` option) to `builder`.
pub(super) fn apply_set_flag(
    builder: RegexSetBuilder,
    flag: &Ident,
) -> Result<RegexSetBuilder, syn::Error> {
    Ok(match flag.to_string().as_str() {
        "case_insensitive" => builder.case_insensitive(true),
        "multi_line" => builder.multi_line(true),
        "dot_matches_new_line" => builder.dot_matches_new_line(true),
        "ignore_whitespace" => builder.ignore_whitespace(true),
        "swap_greed" => builder.swap_greed(true),
        "crlf" => builder.crlf(true),
        "right_to_left" => builder.right_to_left(true),
        "ecma_script" =>
        {
            #[expect(
                deprecated,
                reason = "the flag is deprecated but still supported, so it must keep working and stay tested"
            )]
            builder.ecma_script(true)
        }
        "octal" => builder.octal(true),
        "bytes" => builder.bytes(true),
        "push" => {
            return Err(syn::Error::new(
                flag.span(),
                "`push` is not available on `regex_set!`: a set answers which of \
                 its patterns matched, and the set scan drives its components \
                 itself rather than through a window, so there is no single \
                 match to hold back or report. Use a separate \
                 `regex!(.., push)` matcher per pattern and combine the results",
            ));
        }
        other => {
            return Err(syn::Error::new(
                flag.span(),
                format!(
                    "unknown regex flag `{other}`; expected one of: case_insensitive, \
                     multi_line, dot_matches_new_line, ignore_whitespace, swap_greed, crlf, \
                     right_to_left, ecma_script, octal, bytes"
                ),
            ));
        }
    })
}
