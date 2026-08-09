//! Attribute held-out witnesses to operation entry points, not unused helpers.

use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::proc_macro2::{Delimiter, TokenStream, TokenTree};
use regexity_macros_impl::{PlanBackend, RegexBuilder, RegexOperation};

fn bodies(tokens: TokenStream, name: &str) -> Vec<String> {
    let tokens: Vec<_> = tokens.into_iter().collect();
    let mut result = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        if matches!(token, TokenTree::Ident(ident) if ident == "fn")
            && matches!(tokens.get(index + 1), Some(TokenTree::Ident(ident)) if ident == name)
            && let Some(body) = tokens[index + 2..].iter().find_map(|token| match token {
                TokenTree::Group(group) if group.delimiter() == Delimiter::Brace => {
                    Some(group.stream().to_string())
                }
                _ => None,
            })
        {
            result.push(body);
        }
        if let TokenTree::Group(group) = token {
            result.extend(bodies(group.stream(), name));
        }
    }
    result
}

fn nfa(pattern: &str) -> TokenStream {
    let (tokens, facts) = RegexBuilder::new("TangerineAdmission", pattern)
        .dialect(Dialect::Rust)
        .force_backend(PlanBackend::Nfa)
        .build_reporting()
        .expect("held-out NFA witness compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Nfa, "{pattern}");
    tokens
}

#[test]
fn short_version_prefixes_keep_two_byte_accepts_and_filter_longer_paths() {
    let tokens = RegexBuilder::new(
        "ConditionalVersionPrefix",
        r"(?i)([A-K])( NOTICE)?\s*[;:-]?\s*(E|E\.|ED|ED\.|EDITION|EDITION-|-)?\s*([2-8](\.\d)*)[)]?",
    )
    .dialect(Dialect::Rust)
    .build()
    .expect("conditional prefix witness compiles");
    let entries = bodies(tokens, "count");
    assert!(
        entries.iter().any(|body| {
            body.contains("PREFIX_SECOND_0")
                && body.contains("PREFIX_THIRD_0")
                && body.contains("find_where")
        }),
        "the selected Count must use the conditional third-byte proof: {entries:?}"
    );
}

#[test]
fn absent_literal_alternatives_leave_an_exact_anchored_run_count() {
    let tokens = RegexBuilder::new(
        "AnchoredRunAlternative",
        r"example\.org/a/|sample\.net/b/|^[^:]+(/|$)",
    )
    .dialect(Dialect::Rust)
    .build()
    .expect("anchored alternative witness compiles");
    assert!(
        bodies(tokens, "count")
            .iter()
            .any(|body| body.contains("UNANCHORED_ALTERNATIVE_LITERALS")),
        "the selected Count must use the exact remaining anchored alternative"
    );
    for (pattern, dialect) in [
        (r"(?m)foo|bar|^[^:]+(/|$)", Dialect::Rust),
        (r"foo|bar|^(?>[^:]+)(/|\z)", Dialect::DotNet),
    ] {
        let tokens = RegexBuilder::new("IneligibleAnchoredAlternative", pattern)
            .dialect(dialect)
            .build()
            .expect("negative anchored alternative witness compiles");
        assert!(
            bodies(tokens, "count")
                .iter()
                .all(|body| !body.contains("UNANCHORED_ALTERNATIVE_LITERALS")),
            "line anchors and committed runs need the full counter: {pattern}"
        );
    }
}

#[test]
fn generic_counts_reuse_the_short_prefix_candidate() {
    for (pattern, entry) in [
        (
            r"\d?y?N?VID-?[S68](?:[ ._]|$)",
            "from . max (_prefix_count_start)",
        ),
        (
            r"(?i)[#%](?:render|reload(?:-now|-later)?|open|close|start|stop|step|skip|jump|select|unselect|toggle|move|copy|paste|cut|undo|redo|find|replace|edit|erase|clear|reset|refresh|run|wait|pause|resume|finish|abort|cancel|notify|confirm|accept|reject|submit|apply|save|load|print|export|import|transform|change|update|append|prepend|insert|delete|filter|sort|merge|split|join|expand|collapse|show|hide|focus|blur|enable|disable|lock|unlock)",
            "let mut from = _prefix_count_start",
        ),
    ] {
        let tokens = RegexBuilder::new("SharedShortPrefix", pattern)
            .dialect(Dialect::Rust)
            .build()
            .expect("short prefix witness compiles");
        assert!(
            bodies(tokens, "count").iter().any(|body| {
                body.contains("let _prefix_count_start = if") && body.contains(entry)
            }),
            "the selected Count must reuse the prefix scan: {pattern}"
        );
    }
}

#[test]
fn alternative_presence_guards_test_bytes_before_runs() {
    let tokens = RegexBuilder::new(
        "CheapAlternativePresence",
        r"([b-gB-G1-7]{8,}|[^~]+\.[^~]{3,}|[m-n][A-Z0-9]{6,}(?:SEED|BRANCH)|[^~]+@private)",
    )
    .dialect(Dialect::Rust)
    .build()
    .expect("alternative guard witness compiles");
    assert!(
        bodies(tokens, "count").iter().any(|body| {
            matches!(
                (
                    body.find("contains_byte (bytes , 0 , 46u8)"),
                    body.find("ALTERNATIVE_RUN"),
                ),
                (Some(byte), Some(run)) if byte < run
            )
        }),
        "the selected Count must short-circuit before the expensive run scan"
    );
}

#[test]
fn short_contextual_literals_keep_the_stronger_count_guard() {
    let tokens = RegexBuilder::new("ShortIdentifierContext", r"(^|[^/])<Q[G-N2-8]+>")
        .dialect(Dialect::Rust)
        .build()
        .expect("short context witness compiles");
    assert!(
        bodies(tokens, "count").iter().any(|body| {
            body.contains("contains_start_where") && body.contains("if bytes . len () >= MIN_LEN")
        }),
        "the short context must run before the unfiltered first literal probe"
    );
}

#[test]
fn greedy_terminal_line_gaps_admit_lazy_ordered_chains() {
    for pattern in [
        r"\s*(.*?)~(.*?) : (.*?)!(.+)",
        r".*?~.*? : .*?!.+",
        r"(?s:.*?)~(?s:.*?) : (?s:.*?)!(?s:.+)",
    ] {
        let tokens = RegexBuilder::new("TerminalLineChain", pattern)
            .dialect(Dialect::Rust)
            .build()
            .expect("terminal chain witness compiles");
        assert!(
            bodies(tokens, "count")
                .iter()
                .any(|body| body.contains("GREEDY_CHAIN_FINDERS") && body.contains("at < line_end")),
            "Count must reach the chain with its required final character: {pattern}"
        );
    }
    for pattern in [
        r"\s*.*?~.*? : .*?!.+?",
        r"[\s~:!a-z]*.*?~.*?:.*?!.+",
        r".*?~.*? : .*?!",
        r".*?~(?s:.*?) : .*?!.+",
    ] {
        let tokens = RegexBuilder::new("UnsafeTerminalLineChain", pattern)
            .dialect(Dialect::Rust)
            .build()
            .expect("negative chain witness compiles");
        assert!(
            bodies(tokens, "count")
                .iter()
                .all(|body| !body.contains("GREEDY_CHAIN_FINDERS")),
            "lazy tails, line-eating prefixes and mixed gaps need the general counter: {pattern}"
        );
    }
}

#[test]
fn compact_unbounded_searches_use_an_independent_ascii_count_table() {
    for pattern in [
        r"\b[A-Z][A-Z0-9_]*(?:CLIENT[_-]?ID|SESSION[_-]?ID|OBJECT[_-]?ID|LABEL|MARK|ALIAS|NAME|TAG)[A-Z0-9_]*\b",
        r"(?i)\b\S+\.(?:docx|text|json)\b",
    ] {
        let (tokens, facts) = RegexBuilder::new("CompactAsciiCount", pattern)
            .dialect(Dialect::Rust)
            .build_reporting()
            .expect("compact Count witness compiles");
        assert_eq!(facts.backends.chosen, PlanBackend::Nfa, "{pattern}");
        assert_eq!(facts.plans.count.backend, PlanBackend::Dfa, "{pattern}");
        assert!(
            bodies(tokens, "count")
                .iter()
                .any(|body| body.contains("ascii_count_f_find_end") && body.contains("is_ascii")),
            "Count must call the independent table and retain its Unicode fallback: {pattern}"
        );
    }
}

#[test]
fn generic_banded_counts_call_the_independent_long_counter() {
    let pattern = r"(?i)\b(?:ticket|message|record|marker|handle)\s*[=:]\s*\S+";
    let (tokens, facts) = RegexBuilder::new("BandedAsciiCount", pattern)
        .dialect(Dialect::Rust)
        .build_reporting()
        .expect("banded Count witness compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
    assert_eq!(facts.plans.count.backend, PlanBackend::Dfa);
    assert!(
        bodies(tokens, "count").iter().any(|body| {
            body.contains("__regexity_bandedasciicountlong :: count") && body.contains("is_ascii")
        }),
        "the public Count must reach the long arm, not repeat the primary span search"
    );
}

#[test]
fn ordered_tail_span_is_called_by_selected_nfa_find_and_count_routes() {
    for pattern in [
        r#"(?:\w="[^"]*"|\w=\w|\w)+"#,
        r"(?:[g-m]~\{[^{}]{2,}\}|[g-m]@'[g-m]+'|[g-m])+",
        r"(?:[^~; \t\r\n]~\{[^{}]+\}|[^~; \t\r\n])+",
    ] {
        let tokens = nfa(pattern);
        let span = bodies(tokens.clone(), "compact_find_span");
        assert!(
            span.iter()
                .any(|body| body.contains("'alternatives") && body.contains("find_class_run")),
            "selected NFA span did not run the ordered-tail recognizer: {pattern}"
        );
        let find = bodies(tokens.clone(), "run_from");
        assert!(
            find.iter().any(|body| body.contains("compact_find_span")),
            "public Find bypassed admitted structural span: {pattern}"
        );
        let count = bodies(tokens.clone(), "compact_count_spans");
        assert!(
            count.iter().any(|body| body.contains("compact_find_span")),
            "Count bypassed admitted structural span: {pattern}"
        );
        assert!(
            bodies(tokens, "count")
                .iter()
                .any(|body| body.contains("compact_count_spans")),
            "public Count bypassed the admitted structural counter: {pattern}"
        );
    }
}

#[test]
fn captures_lazy_nullable_and_bare_first_decline_ordered_tail_span() {
    for pattern in [
        r"(?:(?<key>[g-m])~\{(?<value>[^{}]{2,})\}|(?<bare>[g-m]))+",
        r"(?:[g-m]~\{[^{}]{2,}\}|[g-m])*",
        r"(?:[g-m]~\{[^{}]{2,}\}|[g-m])+?",
        r"(?:[g-m]~\{[^{}]{2,}\}|[g-m]?)+",
        r"(?:[g-m]|[g-m]~\{[^{}]{2,}\})+",
    ] {
        let tokens = nfa(pattern);
        assert!(
            !bodies(tokens, "compact_find_span")
                .iter()
                .any(|body| body.contains("'alternatives")),
            "unsafe structural span admission: {pattern}"
        );
    }
}

#[test]
fn nullable_capture_witnesses_select_the_tagged_nfa_not_a_forcing_fallback() {
    for pattern in [
        r"(a?)*",
        r"((a?)*)",
        r"((a?)*)b",
        r"((?:(a?)|(b?))*)",
        r"(?:(?<outer>(?<inner>a)?))*",
    ] {
        let (_, facts) = RegexBuilder::new("TangerineTaggedAdmission", pattern)
            .dialect(Dialect::Rust)
            .force_backend(PlanBackend::Nfa)
            .build_reporting()
            .expect("nullable tagged witness compiles");
        assert_eq!(facts.backends.chosen, PlanBackend::Nfa, "{pattern}");
        assert_eq!(facts.plans.captures.backend, PlanBackend::Nfa, "{pattern}");
    }
}

#[test]
fn byte_class_count_minima_really_call_the_mask_scanner() {
    for minimum in (1..=33).chain([47, 63, 64, 65]) {
        for class in ["[a-f0-9]", "[qxz]"] {
            let pattern = format!("{class}{{{minimum},}}");
            let (tokens, _) = RegexBuilder::new("TangerineCountAdmission", &pattern)
                .dialect(Dialect::Rust)
                .build_reporting()
                .expect("positive class-run fixture compiles");
            assert!(
                bodies(tokens, "count")
                    .iter()
                    .any(|body| body.contains("count_runs")),
                "Count emitted but did not call class mask counter: {pattern}"
            );
        }
    }
}

#[test]
fn uniform_high_class_primary_count_does_not_bypass_the_mask_scanner() {
    let (tokens, _) = RegexBuilder::new("TangerineComplementCount", r#"[^";]+"#)
        .dialect(Dialect::Rust)
        .build_reporting()
        .expect("uniform-high class-run fixture compiles");
    let count = bodies(tokens, "count");
    let calls: Vec<_> = count
        .iter()
        .map(|body| {
            body.split_whitespace()
                .filter(|token| token.contains("count") || token.contains("run"))
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(
        count.iter().any(|body| body.contains("count_runs")),
        "the primary uniform-high class route bypassed the selected Count acceleration: {calls:?}"
    );
}

#[test]
fn unicode_pair_span_and_existence_use_the_utf8_aware_start_filter() {
    let (tokens, _) = RegexBuilder::new("TangerinePairAdmission", r"(?:\p{L}+:\p{L}+|\p{L})+")
        .dialect(Dialect::Rust)
        .build_reporting()
        .expect("Unicode pair witness compiles");
    for name in ["run_span_from", "run_is_match"] {
        assert!(
            bodies(tokens.clone(), name).iter().any(|body| {
                body.contains("PREFIXES")
                    && body.contains("WIDTHS")
                    && body.contains("RangeScanner")
            }),
            "{name} bypassed UTF-8-aware structural candidate admission"
        );
    }
}

#[test]
fn pure_class_nfa_operations_call_the_scanner_instead_of_unused_helpers() {
    let patterns = (1..=33)
        .chain([65])
        .map(|minimum| format!("[a-f0-9]{{{minimum},}}"))
        .chain([r"\p{L}+".to_owned()]);
    for pattern in patterns {
        let tokens = nfa(&pattern);
        assert!(
            bodies(tokens.clone(), "class_find_span")
                .iter()
                .any(|body| body.contains("find_run") || body.contains("find_class_run")),
            "missing admitted class span scanner: {pattern}"
        );
        assert!(
            bodies(tokens.clone(), "run_from")
                .iter()
                .any(|body| body.contains("class_find_span")),
            "Find emitted a class helper but did not call it: {pattern}"
        );
        assert!(
            bodies(tokens, "run_is_match").iter().any(|body| {
                body.contains("class_span_scanner") || body.contains("contains_class_run")
            }),
            "IsMatch emitted a class helper but did not call it: {pattern}"
        );
    }
}

#[test]
fn pure_class_nfa_shortcut_declines_captures_nullable_lazy_and_unicode_minima() {
    for pattern in [
        r"(?<run>[a-f0-9]+)",
        r"[a-f0-9]*",
        r"[a-f0-9]+?",
        r"\p{L}{2,}",
    ] {
        assert!(
            bodies(nfa(pattern), "class_find_span").is_empty(),
            "unsafe pure class shortcut admission: {pattern}"
        );
    }
}

#[test]
fn compact_literal_entry_rejects_failed_leading_assertions_before_the_vm() {
    let tokens = RegexBuilder::new(
        "BoundaryPrefixPreparation",
        r"\bno\s+(?:argument|parameter|param|filter|identifier|id)\b[^.\n]*\bprovided\b",
    )
    .dialect(Dialect::Rust)
    .build()
    .expect("boundary-prefixed pattern compiles");
    let entries = bodies(tokens, "literal_entry_start");
    assert!(
        entries.iter().any(|body| {
            body.contains("is_boundary (bytes , pos)")
                && body.contains("f . find (bytes , start)")
                && body.contains("start = pos + 1")
        }),
        "literal preparation bypassed the leading boundary: {entries:?}"
    );
}

#[test]
fn mandatory_literal_context_is_checked_before_short_count_searches() {
    for pattern in [
        r"((?:\b|_)\d{1,4}(?:st|th|rd|nd)(?:\b|_))",
        r"\b[A-Z][A-Z0-9_]*(?:CLIENT[_-]?ID|SESSION[_-]?ID|OBJECT[_-]?ID|LABEL|MARK|ALIAS|NAME|TAG)[A-Z0-9_]*\b",
    ] {
        let tokens = RegexBuilder::new("LiteralContext", pattern)
            .dialect(Dialect::Rust)
            .build()
            .expect("contextual literal pattern compiles");
        let entries = bodies(tokens.clone(), "count");
        let has_context = |body: &String| {
            (body.contains("contains_where")
                || body.contains("contains_start_where")
                || body.contains("contains_after"))
                && body.contains("new_for_confirmation")
        };
        let guarded_span = tokens
            .to_string()
            .contains("run_span_from_unfiltered as count_run_span_from")
            && entries
                .iter()
                .any(|body| body.contains("count_run_span_from"))
            && bodies(tokens, "run_span_from_unfiltered")
                .iter()
                .any(has_context);
        assert!(
            entries.iter().any(has_context) || guarded_span,
            "{pattern}: {entries:?}",
        );
    }
}

#[test]
fn literal_set_entries_check_complete_prefixes_before_count_tables() {
    let tokens = RegexBuilder::new(
        "LiteralSetEntry",
        r"\b(?:gopher|nntps?|wss?|telnet|gemini|news|irc)://[^\s<>]+",
    )
    .dialect(Dialect::Rust)
    .build()
    .expect("literal-set entry pattern compiles");
    let entries = bodies(tokens.clone(), "literal_entry_start");
    assert!(
        entries.iter().any(|body| {
            body.contains("gopher://")
                && body.contains("pf . find")
                && body.contains("bytes . len () > 256")
                && body.contains("let from = start")
                && body.contains("START_SCANNER")
        }),
        "{entries:?}",
    );
    assert!(
        bodies(tokens, "count")
            .iter()
            .any(|body| body.contains("literal_entry_start")),
        "Count bypassed the complete-prefix entry",
    );
}

#[test]
fn nested_captured_literal_sets_keep_the_complete_entry_prefix() {
    let tokens = RegexBuilder::new("NestedLiteralEntry", r"\b((?:pack|bundle):\S+) near ")
        .dialect(Dialect::Rust)
        .build()
        .expect("nested literal-set entry compiles");
    let entries = bodies(tokens.clone(), "literal_entry_start");
    assert!(
        entries
            .iter()
            .any(|body| body.contains("\"pack:\"") && body.contains("\"bundle:\"")),
        "{entries:?}",
    );
    assert!(
        bodies(tokens, "count")
            .iter()
            .any(|body| body.contains("literal_entry_start")),
        "Count bypassed the complete nested-prefix entry",
    );
}

#[test]
fn count_neutral_lazy_edges_use_the_literal_counter_only_for_count() {
    let tokens = RegexBuilder::new("LazyLiteralCount", r"(.*?)/services/vendor\.security.*?")
        .dialect(Dialect::Rust)
        .build()
        .expect("count-neutral lazy wrappers compile");
    let entries = bodies(tokens, "count");
    assert!(
        entries.iter().any(|body| {
            body.contains("count_finder") && body.contains("count_with_probe_scanner")
        }),
        "{entries:?}",
    );
}

#[test]
fn nullable_nonquitting_counts_do_not_recover_unused_match_starts() {
    let (tokens, facts) = RegexBuilder::new("NullableEndCount", r"(?m)^(\s*//.*|\s*)$")
        .dialect(Dialect::Rust)
        .build_reporting()
        .expect("nullable line pattern compiles");
    assert_eq!(facts.plans.count.backend, PlanBackend::Dfa);
    assert_eq!(
        facts.plans.count.fallback,
        regexity_macros_impl::FallbackPlan::None,
    );
    let entries = bodies(tokens, "count");
    assert!(
        entries.iter().any(|body| {
            body.contains("count_match_ends")
                && body.contains("count_f_find_end")
                && !body.contains("count_run_span_from")
        }),
        "{entries:?}",
    );
}

#[test]
fn count_tables_reject_impossible_class_runs_before_walking() {
    for (pattern, helper) in [
        (r"[0-9]{2}[0-9]+[3xy]", "scanner . find_run"),
        (
            r"(?:\s|^|\{)([0-9a-f]{6,48})(?:\s|$|\}|[.,;](\s|$))",
            "required_run . find_run",
        ),
        (
            r"\b[A-F][A-F0-9]{3,}(?:_[A-F0-9]+)*\b",
            "required_run . find_run",
        ),
    ] {
        let tokens = RegexBuilder::new("MandatoryRunCount", pattern)
            .dialect(Dialect::Rust)
            .build()
            .expect("mandatory run pattern compiles");
        let entries = bodies(tokens, "count");
        assert!(
            entries.iter().any(|body| body.contains(helper)),
            "{pattern}: {entries:?}"
        );
    }
}

#[test]
fn selective_start_proofs_precede_more_expensive_context_guards() {
    let tokens = RegexBuilder::new(
        "SelectiveStartCount",
        r#"\[(?:input|source) :: \w+\] +"(.+)""#,
    )
    .dialect(Dialect::Rust)
    .build()
    .expect("selective start pattern compiles");
    let entries = bodies(tokens, "count");
    assert!(
        entries.iter().any(|body| {
            let prefix = body.find("const PREFIX_FIRST");
            let context = body.find("CONTEXT_LITERALS");
            matches!((prefix, context), (Some(prefix), Some(context)) if prefix < context)
                && body.contains("count_f_find_end")
        }),
        "{entries:?}",
    );
}

#[test]
fn deep_prefix_masks_reach_the_live_record_count() {
    let tokens = RegexBuilder::new("DeepPrefixCount", r"\b(?:[A-F0-9]{2}[:_]){8}[A-F0-9]{2}\b")
        .dialect(Dialect::Rust)
        .build()
        .expect("deep prefix record compiles");
    let entries = bodies(tokens, "count");
    assert!(
        entries.iter().any(|body| {
            body.contains("const PREFIX_BYTE_7")
                && body.contains("find_where")
                && body.contains("count_spans")
                && matches!(
                    (
                        body.find("PREFIX_BYTE_5 . contains"),
                        body.find("PREFIX_BYTE_0 . contains"),
                        body.find("PREFIX_BYTE_1 . contains"),
                    ),
                    (Some(first), Some(second), Some(wide))
                        if first < second && first < wide
                )
                && body.contains("let prefix_at = anchor_at - 2")
                && !body.contains("const PREFIX_BYTE_2")
        }),
        "{entries:?}",
    );
}

#[test]
fn narrow_two_byte_prefixes_precede_full_literal_guards() {
    let tokens = RegexBuilder::new(
        "NarrowPrefixBeforeLiterals",
        r"[/%](?:artifact[/_]symbols|lib)[/%](?:Id\.)?(?<Thing>[A-Za-z0-9]+)[/%]",
    )
    .dialect(Dialect::Rust)
    .build()
    .expect("narrow two-byte prefix compiles");
    let entries = bodies(tokens, "count");
    assert!(
        entries.iter().any(|body| matches!(
            (body.find("PREFIX_FIRST"), body.find("REQUIRED_LITERALS")),
            (Some(prefix), Some(literals)) if prefix < literals
        )),
        "{entries:?}",
    );
}

#[test]
fn preceding_literal_contexts_win_over_redundant_first_byte_contexts() {
    let (tokens, facts) = RegexBuilder::new(
        "PrecedingLiteralContext",
        r#"(?:TABLE (?:UNIQUE )?KEY|TRIGGER)\s+"([^"]+)""#,
    )
    .dialect(Dialect::Rust)
    .build_reporting()
    .expect("contextual record compiles");
    assert_eq!(facts.plans.count.backend, PlanBackend::Dfa);
    let entries = bodies(tokens, "count");
    assert!(
        entries.iter().any(|body| {
            body.contains("CONTEXT_LITERALS")
                && body.contains("contains_start_where")
                && body.contains("start . checked_sub")
        }),
        "{entries:?}",
    );
}

#[test]
fn short_required_classes_use_static_masks_without_changing_the_long_scanner() {
    let (tokens, facts) = RegexBuilder::new("ShortRequiredClasses", r"([d-y]+)([B-U])")
        .dialect(Dialect::Rust)
        .build_reporting()
        .expect("disjoint class fields compile");
    assert_eq!(facts.plans.count.backend, PlanBackend::Dfa);
    let entries = bodies(tokens, "count");
    assert!(
        entries.iter().any(|body| {
            body.contains("SHORT_REQUIRED_CLASS")
                && body.contains("SHORT_REQUIRED_CLASS . find")
                && body.contains("RangeScanner :: new")
        }),
        "{entries:?}",
    );
}

#[test]
fn absolute_start_dfa_counts_use_existence_but_multiline_counts_keep_restarts() {
    let (tokens, facts) = RegexBuilder::new("AbsoluteStartExistsCount", r"\A.*?;\s*")
        .dialect(Dialect::Rust)
        .build_reporting()
        .expect("absolute-start prefix compiles");
    assert_eq!(facts.plans.count.backend, PlanBackend::Dfa);
    let entries = bodies(tokens, "count");
    assert!(
        entries.iter().any(|body| {
            body.contains("f_is_match (bytes , 0 , TERMINATOR)")
                && body.contains("anchored_candidate")
                && !body.contains("while")
        }),
        "{entries:?}",
    );
    let tokens = RegexBuilder::new("MultilineRestartCount", r"(?m)^.*?;\s*")
        .dialect(Dialect::Rust)
        .build()
        .expect("multiline prefix compiles");
    let entries = bodies(tokens, "count");
    assert!(
        entries
            .iter()
            .all(|body| !body.contains("f_is_match (bytes , 0 , TERMINATOR)")),
        "{entries:?}",
    );
}

#[test]
fn anchored_prefix_probes_do_not_skip_earlier_newlines_or_narrow_exclusions() {
    for pattern in [r"\A.*?\n;\s*", r"\A[^z]*?;\s*", r"\A\b.*?;\s*"] {
        let tokens = RegexBuilder::new("NoBroadPrefixProbe", pattern)
            .dialect(Dialect::Rust)
            .build()
            .expect("non-probe prefix compiles");
        let entries = bodies(tokens, "count");
        assert!(
            entries
                .iter()
                .all(|body| !body.contains("anchored_candidate")),
            "{pattern}: {entries:?}",
        );
    }
}

#[test]
fn small_mixed_case_literal_counts_use_exact_spellings_only_for_count() {
    let (tokens, facts) = RegexBuilder::new("MixedCaseWordCount", r"(Live|[Aa]udio|[Vv]ideo)")
        .dialect(Dialect::Rust)
        .build_reporting()
        .expect("mixed case words compile");
    assert_eq!(
        facts.plans.count.backend,
        PlanBackend::CountKernel(regexity_macros_impl::CountKernel::LiteralSet)
    );
    assert!(
        bodies(tokens, "count")
            .iter()
            .any(|body| body.contains("COUNT_LITERALS") && body.contains(". count (bytes)"))
    );
    for pattern in [
        r"((?i:K)ite|fixed)",
        r"((?i:S)and|fixed)",
        r"([Aa][Bb][Cc][Dd]tail|plain)",
    ] {
        let tokens = RegexBuilder::new("DeclinedExactWordCount", pattern)
            .dialect(Dialect::Rust)
            .build()
            .expect("declined word expansion keeps the original matcher");
        assert!(
            bodies(tokens, "count")
                .iter()
                .all(|body| !body.contains("COUNT_LITERALS")),
            "{pattern}"
        );
    }
    let tokens = RegexBuilder::new("AtomicWordCount", r"(?>[Aa]|ab)c")
        .dialect(Dialect::DotNet)
        .build()
        .expect("atomic word pattern compiles");
    assert!(
        bodies(tokens, "count")
            .iter()
            .all(|body| !body.contains("COUNT_LITERALS"))
    );
}

#[test]
fn broad_wildcard_prefixes_do_not_repeat_the_literal_scan() {
    let tokens = RegexBuilder::new("BroadPrefixCount", r"\[(.*)(BLUE|GREEN)(.*)\]")
        .dialect(Dialect::Rust)
        .build()
        .expect("wildcard prefix pattern compiles");
    let entries = bodies(tokens, "count");
    assert!(
        entries.iter().any(|body| {
            body.contains("REQUIRED_LITERALS")
                && body.contains("count_f_find_end")
                && !body.contains("PREFIX_FIRST")
        }),
        "{entries:?}",
    );
}

#[test]
fn centered_ascii_fields_prove_a_wide_run_before_counting() {
    for (pattern, guarded) in [
        (r"[A-F0-9]{6}:[A-F0-9]{4}:[A-F0-9]{10}", true),
        (r"\d{6}:\d{4}:\d{10}", false),
    ] {
        let tokens = RegexBuilder::new("WideNumericFieldCount", pattern)
            .dialect(Dialect::Rust)
            .build()
            .expect("wide numeric field pattern compiles");
        let entries = bodies(tokens, "count");
        assert!(
            entries.iter().any(|body| {
                body.contains("count_centered_fixed_numeric_sequences")
                    && body.contains("REQUIRED_NUMERIC_RUN") == guarded
            }),
            "{pattern}: {entries:?}",
        );
    }
}

#[test]
fn alternative_suffix_contexts_reach_the_live_cps_count() {
    let tokens = RegexBuilder::new(
        "AlternativeSuffixCount",
        r"[A-Za-z]*at (.+)(\[[^\]]+\]|<[^>]+>)AFTER[xy]",
    )
    .dialect(Dialect::Rust)
    .force_operation_backend(RegexOperation::Count, PlanBackend::Cps)
    .build()
    .expect("alternative suffix pattern compiles");
    let entries = bodies(tokens, "count");
    assert!(
        entries.iter().any(|body| {
            body.contains("CONTEXT_LITERALS") && body.contains("contains_start_where")
        }),
        "{entries:?}",
    );
}

#[test]
fn mandatory_successor_pairs_reach_the_live_count_after_a_repeat() {
    let tokens = RegexBuilder::new(
        "RepeatedSuccessorCount",
        r"(?:[a-z]!\b){2,4}(?:2[0-4]|[01]?[0-9])",
    )
    .dialect(Dialect::Rust)
    .build()
    .expect("repeated successor pattern compiles");
    let entries = bodies(tokens, "count");
    assert!(
        entries.iter().any(|body| {
            body.contains("REQUIRED_PAIR_FIRST")
                && body.contains("REQUIRED_PAIR_SECOND")
                && body.contains("find_pair_sparse")
        }),
        "{entries:?}",
    );
}

#[test]
fn forward_dfa_counts_cache_a_required_successor_pair() {
    let tokens = RegexBuilder::new(
        "RequiredComponentPairCount",
        r"[A-Za-z0-9_-]+(?:~[A-Za-z0-9_-]+)+",
    )
    .dialect(Dialect::Rust)
    .build()
    .expect("component pair pattern compiles");
    let entries = bodies(tokens.clone(), "count");
    let scans = bodies(tokens, "next_required");
    assert!(
        entries.iter().any(|body| body.contains("next_required"))
            && scans.iter().any(|body| {
                body.contains("REQUIRED_NEXT")
                    && body.contains("find_where")
                    && body.contains("REQUIRED_NEXT . contains")
            }),
        "{entries:?}: {scans:?}",
    );
}

#[test]
fn generic_dfa_counts_enter_at_a_bounded_successor_pair() {
    for pattern in [
        r"((?:[a-c]{1,3}~){3}[0-9]+|(?:[d-f]{1,5}~){2,3}[A-F]+)",
        r"([é🙂]{1,3}~[0-9]+|[é🙂]{2,4}~[A-F]+)",
    ] {
        let (tokens, facts) = RegexBuilder::new("BoundedPairEntry", pattern)
            .dialect(Dialect::Rust)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Dfa)
            .build_reporting()
            .expect("bounded pair pattern compiles");
        assert_eq!(facts.plans.count.backend, PlanBackend::Dfa, "{pattern}");
        let entries = bodies(tokens, "count");
        assert!(
            entries.iter().any(|body| {
                body.contains("count_f_find_end")
                    && body.contains("required_pair_at")
                    && body.contains("saturating_sub")
                    && body.contains("count_start -= 1")
            }),
            "{pattern}: {entries:?}",
        );
    }
}

#[test]
fn whole_ascii_proofs_use_a_static_vector_class_in_the_live_count() {
    let tokens = RegexBuilder::new("AsciiTokenCount", r"^(value\(|[0-9]|[-+*/])+$")
        .dialect(Dialect::Rust)
        .build()
        .expect("ASCII token pattern compiles");
    let entries = bodies(tokens, "count");
    assert!(
        entries.iter().any(|body| {
            body.contains("const OUTSIDE_ASCII_CLASS")
                && body.contains("OUTSIDE_ASCII_CLASS . find")
        }),
        "{entries:?}",
    );
}

#[test]
fn absent_literal_branches_reach_the_live_neutral_byte_counter() {
    let tokens = RegexBuilder::new(
        "ContextOrDelimiterCount",
        r"(;?[_ ]+(?:plus|then)[_ ]+)|(;[ ]*)",
    )
    .dialect(Dialect::Rust)
    .build()
    .expect("mixed literal cover compiles");
    let entries = bodies(tokens, "count");
    assert!(
        entries.iter().any(|body| {
            body.contains("required_alternative")
                && body.contains("CONTEXT_LITERALS")
                && body.contains("contains_start_where")
                && body.contains("REQUIRED_LITERALS")
                && body.contains("count_byte")
        }),
        "{entries:?}",
    );
}

#[test]
fn neutral_branch_counts_keep_outer_assertions_and_overlapping_padding() {
    for pattern in [
        r"\b(?:(;?[_ ]+(?:plus|then)[_ ]+)|(;[ ]*))\b",
        r"(;?[_ ]+(?:plus|then)[_ ]+)|(;[ ;]*)",
    ] {
        let tokens = RegexBuilder::new("NonNeutralAlternativeCount", pattern)
            .dialect(Dialect::Rust)
            .build()
            .expect("non-neutral alternative compiles");
        let entries = bodies(tokens, "count");
        assert!(
            entries.iter().all(|body| !body.contains("count_byte")),
            "{pattern}: {entries:?}",
        );
    }
}

#[test]
fn disjoint_optional_padding_reaches_the_live_run_counter() {
    for pattern in [
        r"[;:]+[ \t]*|[ \t]*[;:]+",
        r"[ \t]{0,2}([;:]{2,})[ \t]{0,3}",
        r"(\s*[;:]{2,})|([;:]{3,}\s*)",
    ] {
        let tokens = RegexBuilder::new("PaddedRunCount", pattern)
            .dialect(Dialect::Rust)
            .build()
            .expect("padded run pattern compiles");
        let entries = bodies(tokens, "count");
        assert!(
            entries
                .iter()
                .any(|body| body.contains("CLASS . count_runs")),
            "{pattern}: {entries:?}",
        );
    }
}

#[test]
fn short_prefix_filters_reach_the_live_count_entry() {
    for pattern in [
        r"(?i)<(/?\w+/\w+|/[\w ]+/|/?(article|aside|header|%)\b)",
        r"\[((?:[A-Fa-f0-9]{1,3}:){2,5}[A-Fa-f0-9]{1,3}|::[A-Fa-f0-9]{1,4})\]",
    ] {
        let tokens = RegexBuilder::new("PrefixProofCount", pattern)
            .dialect(Dialect::Rust)
            .build()
            .expect("prefix-filtered pattern compiles");
        let entries = bodies(tokens, "count");
        assert!(
            entries.iter().any(|body| {
                body.contains("PREFIX_FIRST")
                    && body.contains("const PREFIX_BYTE_1")
                    && body.contains("find_where")
                    && (body.contains("count_f_find_end")
                        || body.contains("count_run_span_from")
                        || body.contains("count_span_from"))
            }),
            "{pattern}: {entries:?}",
        );
    }
}

#[test]
fn native_ascii_count_reuses_the_proven_prefix_entry() {
    let (tokens, facts) = RegexBuilder::new(
        "PrefixAttributeCount",
        r#"<\w+((\s+[^"'>/=\s]+(\s*=\s*(?:".*?"|'.*?'|[^'">\s]+))?)+\s*|\s*)/?>"#,
    )
    .dialect(Dialect::Rust)
    .build_reporting()
    .expect("native attribute tag compiles");
    assert_eq!(facts.plans.find.backend, PlanBackend::Nfa);
    assert_eq!(facts.plans.count.backend, PlanBackend::Dfa);
    assert!(
        bodies(tokens.clone(), "count")
            .iter()
            .any(|body| body.contains("count_short_runs")),
    );
    assert!(
        bodies(tokens.clone(), "count_short_runs")
            .iter()
            .any(|body| body.contains("prefix_entry_start")),
    );
    assert!(
        bodies(tokens, "prefix_entry_start")
            .iter()
            .any(|body| { body.contains("const PREFIX_BYTE_1") && body.contains("find_where") }),
    );
}

#[test]
fn literal_or_long_run_covers_retain_the_original_count_walker() {
    let tokens = RegexBuilder::new(
        "AlternativeCover",
        r"Build Mark: (<local build>)|([0-9a-fA-F]{24})",
    )
    .dialect(Dialect::Rust)
    .build()
    .expect("mixed literal and long run compile");
    let entries = bodies(tokens, "count");
    assert!(
        entries.iter().any(|body| {
            body.contains("ALTERNATIVE_LITERAL")
                && body.contains("ALTERNATIVE_RUN")
                && body.contains("find_run")
                && body.contains("count_f_find_end")
        }),
        "{entries:?}",
    );
}

#[test]
fn disjoint_ascii_suffix_classes_count_from_suffix_candidates() {
    for (pattern, helper, dfa) in [
        (r"[0-7]{3,}[qr]", "scan_to", true),
        (r"(?:[a-f]{2,}[UVWX])+", "finder . find", false),
    ] {
        let (tokens, facts) = RegexBuilder::new("SuffixClassCount", pattern)
            .dialect(Dialect::Rust)
            .dfa(dfa)
            .build_reporting()
            .expect("disjoint suffix class compiles");
        assert_eq!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(regexity_macros_impl::CountKernel::ClassRun),
        );
        let entries = bodies(tokens, "count");
        assert!(
            entries.iter().any(|body| {
                body.contains(helper)
                    && body.contains("start - consumed")
                    && body.contains("previous_end")
                    && !body.contains("count_f_find_end")
            }),
            "{pattern}: {entries:?}",
        );
    }
}

#[test]
fn short_folded_boundary_words_call_the_unicode_folded_counter() {
    for pattern in [r"(?i)\b((KS))\b", r"(?i)\b((3Q))\b"] {
        let (tokens, facts) = RegexBuilder::new("ShortFoldedWord", pattern)
            .dialect(Dialect::Rust)
            .build_reporting()
            .expect("short folded word compiles");
        assert_eq!(facts.plans.count.backend, PlanBackend::Span, "{pattern}");
        let entries = bodies(tokens, "count");
        assert!(
            entries
                .iter()
                .any(|body| body.contains("__regexity_shortfoldedwordspanonly :: count")),
            "captured Count must call its capture-erased counter: {pattern}: {entries:?}",
        );
        assert!(
            entries.iter().any(|body| {
                body.contains("count_stable_folded_boundary_literals")
                    && body.contains("FoldedBoundaryLiteralSet :: new")
            }),
            "{pattern}: {entries:?}",
        );
    }
}

#[test]
fn one_byte_phrase_starts_use_the_sequence_counter_without_prefix_overlap() {
    let tokens = RegexBuilder::new("ShortPhrase", r"(ax|q)\s*(ax|q)")
        .dialect(Dialect::Rust)
        .build()
        .expect("short phrase compiles");
    let entries = bodies(tokens, "count");
    assert!(
        entries
            .iter()
            .any(|body| body.contains("count_keyword_phrase_sequences")
                && body.contains("KeywordPhraseCandidateSet :: new_short")),
        "{entries:?}",
    );
    for pattern in [r"(q|qx)\s*(ax|q)", r"(ax|q)\s*(a|ab)", r"(ax|q)\s*(a|ab)\b"] {
        let tokens = RegexBuilder::new("OverlappingPhrase", pattern)
            .dialect(Dialect::Rust)
            .build()
            .expect("overlapping phrase compiles");
        assert!(
            bodies(tokens, "count")
                .iter()
                .all(|body| !body.contains("count_keyword_phrase_sequences")),
            "overlapping short literals need continuation backtracking: {pattern}",
        );
    }
}

#[test]
fn mandatory_bridged_runs_use_a_count_only_cluster_scan() {
    for pattern in [r"x+(.x+)+", r"[wx]+(.[wx]+)+", r"q+(-q+)+", r"x+(界x+)+"] {
        let (tokens, facts) = RegexBuilder::new("BridgedCount", pattern)
            .dialect(Dialect::Rust)
            .build_reporting()
            .expect("bridged run compiles");
        assert_eq!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(regexity_macros_impl::CountKernel::ClassRun),
            "{pattern}",
        );
        assert!(
            bodies(tokens.clone(), "count").iter().any(|body| {
                body.contains("BRIDGED_FIRST")
                    && body.contains("find_complement")
                    && body.contains("valid")
            }),
            "{pattern}",
        );
        assert!(
            bodies(tokens, "run_from")
                .iter()
                .all(|body| !body.contains("BRIDGED_FIRST")),
            "Count must not change span selection: {pattern}",
        );
    }
    for pattern in [r"[wx]+(w[wx]+)+", r"x+?(.x+)+", r"(?>x+)(.x+)+"] {
        let tokens = RegexBuilder::new("UnsupportedBridge", pattern)
            .dialect(Dialect::DotNet)
            .build()
            .expect("unsupported bridge retains its generic route");
        assert!(
            bodies(tokens, "count")
                .iter()
                .all(|body| !body.contains("BRIDGED_FIRST")),
            "{pattern}",
        );
    }
}

#[test]
fn auxiliary_literal_context_keeps_the_selected_guard_on_both_size_paths() {
    let tokens = RegexBuilder::new(
        "AuxiliaryNotice",
        r"(?<notice>//\s+Author \(C\) \d{3}.+(?:permission is granted).+END OF TERMS\.)",
    )
    .dialect(Dialect::Rust)
    .build()
    .expect("auxiliary notice guard compiles");
    let entries = bodies(tokens, "count");
    assert!(
        entries.iter().any(|body| {
            body.contains("CONTEXT_LITERALS")
                && body.contains("contains_start_where")
                && body.matches("static REQUIRED_LITERAL").count() >= 2
        }),
        "{entries:?}",
    );
}

#[test]
fn short_count_prefixes_do_not_move_absolute_beginning_into_the_input() {
    let tokens = RegexBuilder::new("BeginningPrefix", r"(?i)(?:^|[;:])\s*retired\b")
        .dialect(Dialect::Rust)
        .build()
        .expect("beginning-sensitive prefix compiles");
    let entries = bodies(tokens, "count");
    assert!(
        entries.iter().any(|body| {
            body.contains("PREFIX_AFTER_BEGINNING")
                && body.contains("prefix_from == 0")
                && body.contains("prefix_from . max (1)")
        }),
        "{entries:?}",
    );
    for pattern in [
        r"(?im)(?:^|[;:])\s*retired\b",
        r"(?i)(?:|[;:])\s*retired\b",
        r"(?i)(?:^|[;:])?\s*retired\b",
    ] {
        let tokens = RegexBuilder::new("UnanchoredPrefix", pattern)
            .dialect(Dialect::Rust)
            .build()
            .expect("unanchored prefix compiles");
        assert!(
            bodies(tokens, "count")
                .iter()
                .all(|body| !body.contains("PREFIX_AFTER_BEGINNING")),
            "{pattern}",
        );
    }
}

#[test]
fn generic_counts_seed_from_bounded_raw_class_witnesses_in_original_input() {
    let pattern = r"(?i)(^|[^[:alnum:]_-])(drift|support)([^[:alnum:]_-]|$)";
    let tokens = RegexBuilder::new("BoundedClassWitness", pattern)
        .dialect(Dialect::Rust)
        .build()
        .expect("bounded class witness compiles");
    let entries = bodies(tokens, "count");
    assert!(
        entries.iter().any(|body| {
            body.contains("COUNT_REQUIRED_CLASS")
                && body.contains("required_class_at . saturating_sub")
                && body.contains("count_start -= 1")
                && body.contains("let mut from = count_start")
                && body.contains("count_f_find_end")
        }),
        "{entries:?}",
    );
    for pattern in [
        r"(?i).+(drift|support)",
        r"(?i)\B(drift|support)",
        r"(?i)[^z]{0,4}(drift|support)",
        r"(?i)(drift|界)",
    ] {
        let tokens = RegexBuilder::new("UnboundedClassWitness", pattern)
            .dialect(Dialect::Rust)
            .build()
            .expect("unbounded class witness compiles");
        assert!(
            bodies(tokens, "count")
                .iter()
                .all(|body| !body.contains("COUNT_REQUIRED_CLASS")),
            "{pattern}",
        );
    }
}

#[test]
fn folded_two_member_classes_seed_the_original_count_input() {
    let tokens = RegexBuilder::new(
        "FoldedClassWitness",
        r"(?i)(^|[^[:alnum:]_-])(lumen|lupin)([^[:alnum:]_-]|$)",
    )
    .dialect(Dialect::Rust)
    .build()
    .expect("folded two-member class witness compiles");
    assert!(
        bodies(tokens, "count").iter().any(|body| {
            body.contains("COUNT_REQUIRED_CLASS")
                && body.contains("required_class_at . saturating_sub")
                && body.contains("let mut from = count_start")
        }),
        "Count must reach the bounded class witness"
    );
}

#[test]
fn anchored_broad_runs_probe_independent_class_pairs_before_the_dfa() {
    let tokens = RegexBuilder::new(
        "AnchoredClassPairs",
        r"\A(?<title>.+?)[;:](?:ab|cd)[;:](?:7[4-8]|8[0-5])",
    )
    .dialect(Dialect::Rust)
    .build()
    .expect("anchored class pairs compile");
    assert!(
        bodies(tokens, "count").iter().any(|body| {
            matches!(
                (
                    body.find("ANCHORED_REQUIRED_PAIR_LEFT"),
                    body.find("single_count_f_probe_end")
                ),
                (Some(guard), Some(probe)) if guard < probe
            )
        }),
        "the anchored Count must probe its required pairs before the DFA"
    );
    for pattern in [
        r".+?[;:](?:ab|cd)[;:](?:7[4-8]|8[0-5])",
        r"\A.+?[;:](?:ab|cd)\n7",
    ] {
        let tokens = RegexBuilder::new("UnboundedPairProbe", pattern)
            .dialect(Dialect::Rust)
            .build()
            .expect("pair-probe negative control compiles");
        assert!(
            bodies(tokens, "count")
                .iter()
                .all(|body| !body.contains("ANCHORED_REQUIRED_PAIR_LEFT")),
            "{pattern}"
        );
    }
}

#[test]
fn short_literal_alternatives_seed_the_live_dfa_count() {
    let tokens = RegexBuilder::new("ShortLiteralPairs", r"(?m)(<\{[\s\S]*?\}>)|(#!.+$)")
        .dialect(Dialect::Rust)
        .build()
        .expect("short literal alternatives compile");
    assert!(
        bodies(tokens, "count").iter().any(|body| {
            body.contains("SHORT_COUNT_PREFIX_LEFT")
                && body.contains("let mut from = count_start")
                && body.contains("count_f_find_end")
        }),
        "the short prefix scan must seed the DFA, not repeat a presence guard"
    );
}

#[test]
fn verified_boundary_prefix_count_does_not_repeat_its_own_candidate_scan() {
    let tokens = RegexBuilder::new("SparseNumericChoice", r"\b(7\d{2}|318)\b")
        .dialect(Dialect::Rust)
        .build()
        .expect("sparse numeric choice compiles");
    let entries = bodies(tokens, "count");
    let outer = entries
        .iter()
        .find(|body| {
            body.contains("__regexity_sparsenumericchoicespanonly :: count")
                && !body.contains("self ::")
        })
        .expect("public Count calls the complete auxiliary counter");
    assert!(!outer.contains("REQUIRED_LITERAL"), "{outer}");
    assert!(!outer.contains("contains_byte"), "{outer}");
    assert!(!outer.contains("scan_to"), "{outer}");
    assert!(
        entries
            .iter()
            .any(|body| body.contains("BOUNDARY_LITERALS")),
        "the auxiliary count must still discover and validate candidates: {entries:?}",
    );
}

#[test]
fn mandatory_class_seams_replace_a_short_presence_scan_at_count_entry() {
    for pattern in [
        r"(?:^|[-: ])(q038|q0621|[0-9]{2,3}X-?[0-9]{2}T)[-: ]",
        r"(?:\s|^|\()([!?][0-9]+)(?:\s|$|\))",
    ] {
        let tokens = RegexBuilder::new("MandatoryClassSeam", pattern)
            .dialect(Dialect::Rust)
            .build()
            .expect("mandatory class seam compiles");
        let entries = bodies(tokens, "count");
        assert!(
            entries.iter().any(|body| {
                body.contains("REQUIRED_CLASS_PAIR_LEFT")
                    && body.contains("find_adjacent_where")
                    && body.contains("bytes . len () <= 256")
            }),
            "{pattern}: {entries:?}",
        );
    }
    for pattern in [
        r"([!?][0-9]+|[~][A-F]+)",
        r"([!?][0-9]+)?[g-m]+",
        r"([!?][0-9]{3})",
        r"([é!?][0-9]+)",
        r"([!?][0-9]+)?",
    ] {
        let tokens = RegexBuilder::new("OptionalClassSeam", pattern)
            .dialect(Dialect::Rust)
            .build()
            .expect("optional class seam compiles");
        assert!(
            bodies(tokens, "count")
                .iter()
                .all(|body| !body.contains("REQUIRED_CLASS_PAIR_LEFT")),
            "{pattern}",
        );
    }
}

#[test]
fn fixed_context_widths_use_start_confirmation_but_different_widths_keep_ends() {
    for (pattern, width) in [
        (
            r"(mailbox|outbox)_archive_(r[0-9.]+_)?[._0-9]+\.dat",
            Some(9),
        ),
        (r"(;?[_ ]+(?:plus|then)[_ ]+)|(;[ ]*)", Some(4)),
        (r"(;?[_ ]+(?:plus|rather)[_ ]+)|(;[ ]*)", None),
    ] {
        let tokens = RegexBuilder::new("ContextWidthCount", pattern)
            .dialect(Dialect::Rust)
            .build()
            .expect("context-width pattern compiles");
        let entries = bodies(tokens, "count");
        assert!(
            entries.iter().any(|body| {
                body.contains("CONTEXT_LITERALS")
                    && match width {
                        Some(width) => {
                            body.contains("contains_start_where")
                                && body.contains(&format!("let end = start + {width}"))
                        }
                        None => body.contains("contains_where"),
                    }
            }),
            "{pattern}: {entries:?}",
        );
    }
}

#[test]
fn auxiliary_whitespace_does_not_add_a_second_required_scan() {
    let tokens = RegexBuilder::new(
        "BroadWordContext",
        r"\(([A-Za-z0-9()., -]+) \w+-\w+(?:| mobile| custom)\) ([\w@.-]+)",
    )
    .dialect(Dialect::Rust)
    .build()
    .expect("broad word context compiles");
    let entries = bodies(tokens, "count");
    assert!(
        entries
            .iter()
            .all(|body| body.matches("static REQUIRED_LITERAL").count() <= 1),
        "{entries:?}",
    );
}

#[test]
fn short_dfa_required_literals_check_their_mandatory_neighbors() {
    let tokens = RegexBuilder::new(
        "RequiredLiteralNeighbors",
        r"rev[ab][-_. ]\d+[-_. ](?:(?:(?:72|144|288)[xy]|)[-_. ])?Api\-?tail",
    )
    .dialect(Dialect::Rust)
    .build()
    .expect("contextual DFA count compiles");
    let scans = bodies(tokens, "next_required");
    assert!(
        scans.iter().any(|body| {
            body.contains("context_from")
                && body.contains("if FIRST")
                && body.contains("required . find")
        }),
        "{scans:?}",
    );
    let tokens = RegexBuilder::new("UnicodeNeighbors", r"([\s-])Ж+([)\]])")
        .dialect(Dialect::Rust)
        .build()
        .expect("Unicode literal neighbors compile");
    assert!(
        bodies(tokens, "count").iter().any(|body| {
            body.contains("CONTEXT_LITERALS") && body.contains("contains_start_where")
        }),
        "the live Unicode count must test the first repeated literal's predecessor",
    );
}

#[test]
fn bounded_short_keyword_class_tails_keep_a_streamed_candidate_scan() {
    let tokens = RegexBuilder::new("ShortClassTail", r"\b(?:ab|qy)\d{2}\b")
        .dialect(Dialect::Rust)
        .build()
        .expect("bounded keyword class tail compiles");
    let entries = bodies(tokens, "count");
    assert!(
        entries.iter().any(|body| {
            body.contains("count_keyword_phrase_sequences")
                && body.contains("KeywordPhraseCandidateSet :: new_short")
        }),
        "{entries:?}",
    );
}

#[test]
fn short_delimited_fields_prove_the_required_literal_and_nonempty_field() {
    let pattern =
        r"(.*?)/services/vendor.product/containers/(?<name>[^/]+)/records/(?<record>[^/]+)";
    let tokens = RegexBuilder::new("DelimitedFieldGuard", pattern)
        .dialect(Dialect::Rust)
        .build()
        .expect("delimited field guard compiles");
    let entries = bodies(tokens, "count");
    assert!(
        entries.iter().any(|body| {
            body.contains("REQUIRED_FIELD_SUFFIX")
                && body.contains("field_start < right_start")
                && body.contains("clause_floor")
        }),
        "{entries:?}",
    );
    let tokens = RegexBuilder::new(
        "CrossingField",
        r"(.*?)/services/vendor.product/containers/(?<name>\S+)/records/(?<record>\S+)",
    )
    .dialect(Dialect::Rust)
    .build()
    .expect("delimiter-crossing fields keep their ordinary guard");
    assert!(
        bodies(tokens, "count")
            .iter()
            .all(|body| !body.contains("REQUIRED_FIELD_SUFFIX")),
        "a field that permits its delimiter cannot use the reverse-delimiter proof",
    );
}

#[test]
fn mixed_one_byte_prefixes_use_proven_continuation_bytes() {
    let tokens = RegexBuilder::new("MixedPrefix", r"(?:%9|\{)(?:[a-f]x|[g-m]y|[n-s])+z\b")
        .dialect(Dialect::Rust)
        .build()
        .expect("mixed prefix pattern compiles");
    let entries = bodies(tokens.clone(), "literal_entry_start");
    assert!(
        entries.iter().any(|body| {
            body.contains("seed_candidate")
                && body.contains("FOLLOW")
                && body.contains("let from = start")
        }),
        "{entries:?}",
    );
    assert!(
        bodies(tokens, "count")
            .iter()
            .any(|body| body.contains("literal_entry_start")),
        "Count bypassed the continuation-filtered prefix entry",
    );
}
