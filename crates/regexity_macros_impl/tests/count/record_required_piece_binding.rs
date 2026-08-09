//! Resolve the public Count binding and follow its guarded nonempty entry.

use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::proc_macro2::{Delimiter, TokenStream, TokenTree};
use regexity_macros_impl::{CountKernel, PlanBackend, RegexBuilder, RegexOperation};

fn compact(tokens: &TokenStream) -> String {
    tokens.to_string().split_whitespace().collect()
}

fn direct_body(tokens: TokenStream, keyword: &str, name: &str) -> Option<TokenStream> {
    let tokens: Vec<_> = tokens.into_iter().collect();
    for (index, token) in tokens.iter().enumerate() {
        if token.to_string() != keyword || tokens.get(index + 1)?.to_string() != name {
            continue;
        }
        for token in &tokens[index + 2..] {
            if let TokenTree::Group(group) = token
                && group.delimiter() == Delimiter::Brace
            {
                return Some(group.stream());
            }
        }
    }
    None
}

fn selected_count_module(pattern: &str) -> (String, TokenStream) {
    let tokens = RegexBuilder::new("RecordProof", pattern)
        .build()
        .expect("Record fixture compiles");
    selected_count_binding(pattern, tokens)
}

fn selected_count_binding(pattern: &str, tokens: TokenStream) -> (String, TokenStream) {
    let mut bindings = Vec::new();
    for token in tokens.clone() {
        let TokenTree::Group(group) = token else {
            continue;
        };
        let args: Vec<_> = group.stream().into_iter().collect();
        if args.first().is_some_and(|t| t.to_string() == "@")
            && args.get(1).is_some_and(|t| {
                matches!(
                    t.to_string().as_str(),
                    "ltr_span_operations"
                        | "ltr_operations_count"
                        | "ltr_prefilter_count"
                        | "ltr_span_memo"
                        | "ltr_memo"
                        | "set"
                )
            })
            && args.get(2).is_some_and(|t| t.to_string() == "RecordProof")
        {
            bindings.push((args[1].to_string(), args[4].to_string()));
        }
    }
    assert_eq!(
        bindings.len(),
        1,
        "actual public Count binding for {pattern}: {tokens}"
    );
    let (route, module) = &bindings[0];
    let body = direct_body(tokens, "mod", module).expect("bound module is generated");
    (route.clone(), body)
}

fn selected_count(pattern: &str) -> (String, String) {
    let (route, body) = selected_count_module(pattern);
    let count = direct_body(body.clone(), "fn", "count").expect("bound module has direct count");
    println!("public RecordProof @{route} Count: {count}");
    let mut count = compact(&count);
    if count.contains("count_fixed_terminal_nonempty(bytes)") {
        count.push_str(&compact(
            &direct_body(body, "fn", "count_fixed_terminal_nonempty")
                .expect("Count calls its nonempty scanner"),
        ));
    }
    (route, count)
}

#[test]
fn word_prefix_dfa_counts_probe_terminal_space_before_search() {
    for pattern in [r"version (\d[\.\d+]+)", r"edition (\d[\.\d+]+)"] {
        let (_, body) = selected_count(pattern);
        assert!(body.contains("count_f_find_end"), "{pattern}: {body}");
        assert!(body.contains("COUNT_PREFIX"), "{pattern}: {body}");
        assert!(body.contains(".find_with_probe("), "{pattern}: {body}");
        assert!(
            body.contains("count_word_prefix_start"),
            "{pattern}: {body}"
        );
        assert!(
            body.contains("COUNT_WORD_PREFIX_PROBES"),
            "{pattern}: {body}"
        );
        assert!(body.contains("find_byte_set(bytes,"), "{pattern}: {body}");
    }
    for pattern in [
        r"Logs are available at ([^\r\n]+)",
        r"Process exited with code (-?\d+)",
        r"Running ([A-Z]+) with ([0-9]+) threads .*",
        r"(?m)^created by (.*)\n\s+(.*):(\d+) \+0x[[:xdigit:]]+$",
        r"(?m)^nameserver (.*)",
    ] {
        let (_, body) = selected_count(pattern);
        assert!(
            !body.contains("count_word_prefix_start"),
            "{pattern}: {body}"
        );
    }
}

#[test]
fn long_optional_prefix_tails_prepare_the_suffix_after_prefix_search() {
    for pattern in [
        r"listening on (https?://[^\s]+)",
        r"listening in (https?://[^\s]+)",
    ] {
        let (_, body) = selected_count(pattern);
        assert!(
            body.contains("count_fixed_prefix_tails"),
            "{pattern}: {body}"
        );
        let search = body.find("finder.find(bytes,0)").expect("prefix search");
        let suffix = body
            .find("FIXED_PREFIX_TAIL_SUFFIX_FINDER")
            .expect("suffix finder");
        assert!(search < suffix, "{pattern}: {body}");
        assert!(
            body.contains("bytes.len()<=256&&finder.find(bytes,0).is_none()"),
            "{pattern}: {body}"
        );
    }
}

#[test]
fn unicode_numeric_fields_probe_opener_and_required_class() {
    for (pattern, first, last) in [(r"\.(\d+[BHSD])", 66, 83), (r"#(\d+[QTZX])", 81, 90)] {
        let (_, body) = selected_count(pattern);
        assert!(
            body.contains("count_fixed_field_sequence"),
            "{pattern}: {body}"
        );
        assert!(
            body.contains("fixed_field_opener_and_class_present"),
            "{pattern}: {body}"
        );
        assert!(body.contains("find_byte_set"), "{pattern}: {body}");
        assert!(body.contains("RangeScanner"), "{pattern}: {body}");
        assert!(
            body.contains(&format!("RangeScanner::new(&[({first}u8,{last}u8)],false)")),
            "{pattern}: {body}"
        );
        assert!(!body.contains("FIXED_FIELD_REQUIRED"), "{pattern}: {body}");
    }
}

#[test]
fn first_opening_delimited_literals_probe_only_after_short_context_returns() {
    for pattern in [r"!\d+\{q[A-Z]+", r"!\d+\(uv[A-Z]+"] {
        let (_, module) = selected_count_module(pattern);
        let body = compact(
            &direct_body(module, "fn", "next_required")
                .expect("test fixture must compile or produce the expected match"),
        );
        assert!(body.contains("required.find_with_byte_probe("), "{body}");
        assert!(body.contains("required.find(bytes,from)"), "{body}");
        assert!(body.contains("FIRST&&bytes.len()<=256"), "{body}");
        assert!(
            body.find("FIRST&&bytes.len()<=256")
                .expect("test fixture must compile or produce the expected match")
                < body
                    .find("required.find_with_byte_probe(")
                    .expect("test fixture must compile or produce the expected match"),
            "{body}"
        );
    }
    for pattern in [r"!\d+;q[A-Z]+", r"!\d+\.q[A-Z]+"] {
        let (_, module) = selected_count_module(pattern);
        assert!(!compact(&module).contains("required.find_with_byte_probe("));
    }
    let pattern = r"!\d+\{q[A-Z]+";
    for builder in [
        RegexBuilder::new("RecordProof", pattern).heuristics(false),
        RegexBuilder::new("RecordProof", pattern).bytes(true),
        RegexBuilder::new("RecordProof", pattern).force_backend(PlanBackend::Cps),
        RegexBuilder::new("RecordProof", pattern)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Cps),
        RegexBuilder::new("RecordProof", pattern).dialect(Dialect::JavaScript),
        RegexBuilder::new("RecordProof", pattern)
            .dialect(Dialect::DotNet)
            .right_to_left(true),
    ] {
        assert!(
            !compact(
                &builder
                    .build()
                    .expect("test fixture must compile or produce the expected match")
            )
            .contains("required.find_with_byte_probe(")
        );
    }
}

#[test]
fn count_discards_required_disjuncts_implied_by_singleton_guards() {
    for pattern in [
        r#"\.(\w+)|\[(\d+)\]|\["([^"]+)"\]|\['([^']+)'\]"#,
        r#":(\w+)|\{(\d+)\}|\{"([^"]+)"\}|\{'([^']+)'\}"#,
    ] {
        let (_, count) = selected_count(pattern);
        assert!(count.contains("contains_byte(bytes,0,"), "{count}");
        assert!(!count.contains("'required_alternative:"), "{count}");
    }
}

#[test]
fn folded_record_prefixes_reject_long_haystacks_without_ascii_keywords() {
    for pattern in [r"(?is)doctype\s+html\s?.*", r"(?i)catalog\s+record.*"] {
        let (_, module) = selected_count_module(pattern);
        let body = compact(
            &direct_body(module, "fn", "next_required")
                .expect("test fixture must compile or produce the expected match"),
        );
        assert!(body.contains("folded_required_prefix"), "{body}");
        assert!(body.contains("FOLDED_FIRST.find_adjacent_where"), "{body}");
        assert!(!body.contains("CiSubstring::new("), "{body}");
        assert!(body.contains("bytes.len()>256"), "{body}");
        assert!(body.contains("start-from<=256"), "{body}");
        assert!(!body.contains("is_ascii(bytes)"), "{body}");
        assert!(
            body.find("letstart=")
                .expect("test fixture must compile or produce the expected match")
                < body
                    .find("bytes.len()>256")
                    .expect("test fixture must compile or produce the expected match")
        );
    }
    for pattern in [
        r"(?i)catalog\s*record.*",
        r"(?i)catalog\s+record",
        r"(?i)sitemap\s+record.*",
        r"catalog\s+record.*",
    ] {
        let tokens = RegexBuilder::new("RecordProof", pattern)
            .build()
            .expect("test fixture must compile or produce the expected match");
        assert!(!compact(&tokens).contains("folded_required_prefix"));
    }
    let pattern = r"(?i)catalog\s+record.*";
    for builder in [
        RegexBuilder::new("RecordProof", pattern).heuristics(false),
        RegexBuilder::new("RecordProof", pattern).force_backend(PlanBackend::Cps),
        RegexBuilder::new("RecordProof", pattern)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Cps),
        RegexBuilder::new("RecordProof", pattern).dialect(Dialect::JavaScript),
    ] {
        assert!(
            !compact(
                &builder
                    .build()
                    .expect("test fixture must compile or produce the expected match")
            )
            .contains("folded_required_prefix")
        );
    }
}

#[test]
fn short_class_word_counts_confirm_the_mandatory_predecessor_run() {
    for pattern in [
        r"\b[a-z]{2,}[A-Z][A-Za-z0-9]*\b",
        r"\b[a-y]{3,}[B-Z][A-Za-z0-9]*\b",
    ] {
        let (_, module) = selected_count_module(pattern);
        let body = compact(
            &direct_body(module, "fn", "count")
                .expect("test fixture must compile or produce the expected match"),
        );
        assert!(body.contains("bytes[required_at-"), "{body}");
        assert!(
            body.contains("SHORT_REQUIRED_CLASS.find(bytes,required_at+1)"),
            "{body}"
        );
        assert!(body.contains("bytes.len()<=32"), "{body}");
        let native = compact(
            &RegexBuilder::new("RecordProof", pattern)
                .dialect(Dialect::JavaScript)
                .build()
                .expect("test fixture must compile or produce the expected match"),
        );
        assert!(!native.contains("bytes[required_at-"));
    }
    for pattern in [r"[a-z]{2,}[A-Z][A-Za-z0-9]*", r"prefix[a-y]{3,}[B-Z]"] {
        let (_, module) = selected_count_module(pattern);
        assert!(!compact(&module).contains("bytes[required_at-"));
    }
}

#[test]
fn anchored_alternative_counts_use_exact_edge_and_delimiter_proofs() {
    for pattern in [r"^(?:filter|find|map|reject)|While$", r"^(a|ab|λc)|(cc|λ)$"] {
        let (_, module) = selected_count_module(pattern);
        let body = compact(
            &direct_body(module, "fn", "count")
                .expect("test fixture must compile or produce the expected match"),
        );
        assert!(body.contains("letprefix_end="), "{body}");
        assert!(body.contains("bytes.len()-suffix.len()>=from"), "{body}");
    }
    for pattern in [r"^.*!|\?[^?!]*$", r"^.*;|:[^:;]*$", r"^.*;|\n[^\n;]*$"] {
        let (_, module) = selected_count_module(pattern);
        let body = compact(
            &direct_body(module, "fn", "count")
                .expect("test fixture must compile or produce the expected match"),
        );
        assert!(body.contains("scan_back_to("), "{body}");
        assert!(body.contains("bytes[last]"), "{body}");
        assert!(body.contains("bytes.len()>=64"), "{body}");
    }
    for pattern in [
        r"(?m)^.*!|\?[^?!]*$",
        r"(?s)^.*!|\?[^?!]*$",
        r"^.*?!|\?[^?!]*$",
        r"^.*!|\?[^?]*$",
        r"\?[^?!]*$|^.*!",
        r"^(?:|word)|tail$",
        r"^a|a$",
        r"(^[ab])|([βγ]$)",
    ] {
        let (_, module) = selected_count_module(pattern);
        let body = compact(
            &direct_body(module, "fn", "count")
                .expect("test fixture must compile or produce the expected match"),
        );
        assert!(!body.contains("letsuffix_matches="), "{pattern}: {body}");
        assert!(
            !body.contains("usize::from(bytes[last]=="),
            "{pattern}: {body}"
        );
    }
}

#[test]
fn long_ascii_token_prefix_counts_reject_missing_mandatory_punctuation() {
    for pattern in [
        r"\b(bkua_[a-z0-9]{40})\b",
        r"\b(held_[a-f0-9]{16})\b",
        r"held_[a-f0-9]{16}",
        r"marker-[a-z0-9]{20}",
    ] {
        let (_, module) = selected_count_module(pattern);
        let body = compact(
            &direct_body(module, "fn", "count")
                .expect("test fixture must compile or produce the expected match"),
        );
        assert!(body.contains("bytes.get(0)=="), "{body}");
        assert!(body.contains("scan_to(bytes,0,&["), "{body}");
        assert!(body.contains("bytes.len()<=256"), "{body}");
        let native = compact(
            &RegexBuilder::new("RecordProof", pattern)
                .dialect(Dialect::JavaScript)
                .build()
                .expect("test fixture must compile or produce the expected match"),
        );
        assert!(!native.contains("bytes.get(0)==::core::option::Option::Some(&"));
    }
    for pattern in [r"held_[a-f0-9]+", r"marker-[a-z0-9]{20,}"] {
        let (_, module) = selected_count_module(pattern);
        assert!(!compact(&module).contains("bytes.get(0)==::core::option::Option::Some(&"));
    }
}

#[test]
fn unicode_leading_keyword_counts_check_both_mandatory_separator_edges() {
    for pattern in [
        r"(.*?)\s+(in|of)\s+(.*)",
        r"([\s\S]*?)\s+(?:in|of)\s+(\S[\s\S]*)",
        r"([\s\S]*?)\s+(?:as|to)\s+([\s\S]*)",
    ] {
        let (_, module) = selected_count_module(pattern);
        let body = compact(
            &direct_body(module, "fn", "count")
                .expect("test fixture must compile or produce the expected match"),
        );
        assert!(
            body.contains("LONG_CONTEXT_FIRST.find_adjacent_where"),
            "{body}"
        );
        assert!(body.contains("byte>=0x80"), "{body}");
        assert!(body.contains("start.checked_sub(1)"), "{body}");
        assert!(body.contains("bytes.get(end)"), "{body}");
        assert!(!body.contains("CiSubstring"), "{body}");
        for builder in [
            RegexBuilder::new("RecordProof", pattern).dialect(Dialect::JavaScript),
            RegexBuilder::new("RecordProof", pattern).force_backend(PlanBackend::Cps),
        ] {
            assert!(
                !compact(
                    &builder
                        .build()
                        .expect("test fixture must compile or produce the expected match")
                )
                .contains("LONG_CONTEXT_FIRST")
            );
        }
    }
    for pattern in [r".*?(?:in|of)\s+.*", r".*?\s+(?:in|of).*"] {
        assert!(
            !compact(
                &RegexBuilder::new("RecordProof", pattern)
                    .build()
                    .expect("test fixture must compile or produce the expected match")
            )
            .contains("LONG_CONTEXT_FIRST")
        );
    }
}

#[test]
fn positional_unicode_class_counts_use_the_punctuation_probe_only_for_count() {
    for pattern in [r"\w+-snapshot-([a-z0-9]+)", r"\w+-release-([a-f0-9]+)"] {
        let (_, module) = selected_count_module(pattern);
        let count = compact(
            &direct_body(module.clone(), "fn", "positional_count")
                .expect("test fixture must compile or produce the expected match"),
        );
        assert!(count.contains("positional_bounds::<true,false>"), "{count}");
        let bounds = compact(
            &direct_body(module, "fn", "positional_bounds")
                .expect("test fixture must compile or produce the expected match"),
        );
        assert!(bounds.contains("ifSPAN&&!START"), "{bounds}");
        assert!(
            bounds.contains("finder.find_with_byte_probe(bytes,at,"),
            "{bounds}"
        );
        assert!(!bounds.contains("POSITIONAL_COUNT_MARKER"), "{bounds}");
        assert!(!bounds.contains("Substring::new_count_prefix"), "{bounds}");
        assert!(bounds.contains("POSITIONAL_MARKER.get_or_init"), "{bounds}");
    }
    for builder in [
        RegexBuilder::new("RecordProof", r"\w+-release-([a-f0-9]+)").dialect(Dialect::JavaScript),
        RegexBuilder::new("RecordProof", r"\w+-release-([a-f0-9]+)")
            .force_backend(PlanBackend::Cps),
    ] {
        assert!(
            !compact(
                &builder
                    .build()
                    .expect("test fixture must compile or produce the expected match")
            )
            .contains("finder.find_with_byte_probe(bytes,at,")
        );
    }
}

#[test]
fn bounded_word_runs_reject_short_overlong_whole_words() {
    for pattern in [r"\b[a-f0-9]{40,128}\b", r"\b[a-c0-3]{16,48}\b"] {
        let (_, count) = selected_count(pattern);
        assert!(count.contains("overlong_word_run(bytes)"), "{count}");
        assert!(
            count.contains("WORD_RUN.run_end(bytes,0,bytes.len())"),
            "{count}"
        );
        assert!(
            count
                .find("overlong_word_run(bytes)")
                .expect("test fixture must compile or produce the expected match")
                < count
                    .find("REQUIRED_RUN.get_or_init(")
                    .expect("test fixture must compile or produce the expected match"),
            "{count}"
        );
    }
    for pattern in [
        r"\b[a-c0-3]{0,48}\b",
        r"\b[a-c0-3]{16,}\b",
        r"\b[a-c0-3]{16,256}\b",
        r"\b[a-c0-3!]{16,48}\b",
        r"[a-c0-3]{16,48}",
    ] {
        let tokens = RegexBuilder::new("RecordProof", pattern)
            .build()
            .expect("test fixture must compile or produce the expected match");
        assert!(!compact(&tokens).contains("overlong_word_run"));
    }
    let pattern = r"\b[a-c0-3]{16,48}\b";
    for builder in [
        RegexBuilder::new("RecordProof", pattern).heuristics(false),
        RegexBuilder::new("RecordProof", pattern).force_backend(PlanBackend::Cps),
        RegexBuilder::new("RecordProof", pattern)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Cps),
        RegexBuilder::new("RecordProof", pattern).bytes(true),
        RegexBuilder::new("RecordProof", pattern).dialect(Dialect::JavaScript),
    ] {
        assert!(
            !compact(
                &builder
                    .build()
                    .expect("test fixture must compile or produce the expected match")
            )
            .contains("overlong_word_run")
        );
    }
}

#[test]
fn singleton_required_bytes_filter_predecessor_contexts() {
    for pattern in [
        r"\S+ \S+ is deprecated in v\d+\.\d+\+",
        r"\S+ \S+ was removed in r\d+\.\d+\!",
    ] {
        let (_, module) = selected_count_module(pattern);
        let body = compact(
            &direct_body(module, "fn", "next_required")
                .expect("test fixture must compile or produce the expected match"),
        );
        assert!(body.contains("checked_sub(1)"), "{body}");
        assert!(body.contains("Some(start)"), "{body}");
        assert!(body.contains("context_from==from"), "{body}");
        assert!(body.contains("required_byte_context::<true>"), "{body}");
        assert!(body.contains("bytes.len()<=256"), "{body}");
    }
    let pattern = r"\S+ \S+ is deprecated in v\d+\.\d+\+";
    for builder in [
        RegexBuilder::new("RecordProof", pattern).heuristics(false),
        RegexBuilder::new("RecordProof", pattern).force_backend(PlanBackend::Cps),
        RegexBuilder::new("RecordProof", pattern)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Cps),
        RegexBuilder::new("RecordProof", pattern).dialect(Dialect::JavaScript),
    ] {
        let tokens = builder
            .build()
            .expect("test fixture must compile or produce the expected match");
        assert!(!compact(&tokens).contains("context_from==from"));
    }
}

#[test]
fn folded_required_fragments_filter_short_ascii_contexts() {
    for (pattern, ascii_guard) in [
        (r"(?mi)[a-zA-Z1-9%.]+interact.sh", false),
        (r"(?i)[a-z1-9%]+catalog.us", false),
    ] {
        let (_, module) = selected_count_module(pattern);
        let body = compact(
            &direct_body(module, "fn", "next_required")
                .expect("test fixture must compile or produce the expected match"),
        );
        assert!(body.contains("folded_required_context"), "{body}");
        assert_eq!(
            body.contains("!::regexity::is_ascii(bytes)"),
            ascii_guard,
            "{body}"
        );
        assert!(body.contains("start.saturating_sub("), "{body}");
        assert!(body.contains("FOLDED_FIRST.find_adjacent_where"), "{body}");
        assert!(!body.contains("CiSubstring::new("), "{body}");
        assert!(body.contains("checked_sub(1)"), "{body}");
    }
    for pattern in [
        r"(?i)(?:[a-z]+catalog|[0-9]+catalog)",
        r"(?i)[a-z]*catalog",
        r"(?i)[a-z1-9%]+skylight.us",
        r"(?i)happy\s*birthday",
        r"(?i)NO\s+CYCLE",
        r"(?is)doctype\s+html\s?.*",
    ] {
        let tokens = RegexBuilder::new("RecordProof", pattern)
            .build()
            .expect("test fixture must compile or produce the expected match");
        assert!(!compact(&tokens).contains("folded_required_context"));
    }
    let pattern = r"(?mi)[a-zA-Z1-9%.]+interact.sh";
    for builder in [
        RegexBuilder::new("RecordProof", pattern).heuristics(false),
        RegexBuilder::new("RecordProof", pattern).force_backend(PlanBackend::Cps),
        RegexBuilder::new("RecordProof", pattern)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Cps),
    ] {
        let tokens = builder
            .dialect(Dialect::Rust)
            .build()
            .expect("test fixture must compile or produce the expected match");
        assert!(!compact(&tokens).contains("folded_required_context"));
    }
}

#[test]
fn long_delimited_literal_contexts_use_adjacent_probes_before_finder_sampling() {
    for pattern in [r"\d+ x \d+", r"\d+ ; \d+"] {
        let (_, module) = selected_count_module(pattern);
        let body = compact(
            &direct_body(module, "fn", "next_required")
                .expect("test fixture must compile or produce the expected match"),
        );
        assert!(body.contains("FOLDED_FIRST.find_adjacent_where"), "{body}");
        assert!(body.contains("bytes.len()>256"), "{body}");
        assert!(
            body.find("find_adjacent_where")
                .expect("test fixture must compile or produce the expected match")
                < body
                    .find("whilelet")
                    .expect("test fixture must compile or produce the expected match")
        );
    }
    for pattern in [r"\d+x\d+", r"\d+y\d+"] {
        let (_, module) = selected_count_module(pattern);
        let body = compact(
            &direct_body(module, "fn", "next_required")
                .expect("test fixture must compile or produce the expected match"),
        );
        assert!(
            body.contains("REQUIRED_CONTEXT_FIRST.find_adjacent_where"),
            "{body}"
        );
        assert!(
            body.find("letstart=(")
                .expect("test fixture must compile or produce the expected match")
                < body
                    .find("required_byte_context::<true>(bytes,from,start)")
                    .expect("test fixture must compile or produce the expected match")
        );
        assert!(body.contains("letstart=ifFIRST{"), "{body}");
    }
    for pattern in [r"\d+[ ]?x[ ]?\d+", r"\d+x \d+", r"\d+ x\d+"] {
        let (_, module) = selected_count_module(pattern);
        assert!(!compact(&module).contains("FOLDED_FIRST.find_adjacent_where"));
    }
    for pattern in [r"\d+x[A-Z]+", r"\d+1\d+"] {
        let (_, module) = selected_count_module(pattern);
        assert!(!compact(&module).contains("REQUIRED_CONTEXT_FIRST.find_adjacent_where"));
    }
}

#[test]
fn malformed_fixed_field_prefixes_are_checked_before_pair_guards() {
    for pattern in [
        r"=\?([0-9a-zA-Z-_]+)\?B\?([+/0-9a-zA-Z]+=*)\?=",
        r":;([a-zA-Z0-9_-]+);C;([a-zA-Z0-9]+=*);:",
    ] {
        let (_, module) = selected_count_module(pattern);
        let body = compact(
            &direct_body(module.clone(), "fn", "count")
                .expect("test fixture must compile or produce the expected match"),
        );
        assert!(body.contains("!bytes.starts_with("), "{body}");
        assert!(
            body.find("count_malformed_fixed_prefix") < body.find("REQUIRED_PAIR_FIRST"),
            "{body}"
        );
        let probe = compact(
            &direct_body(module, "fn", "count_malformed_fixed_prefix")
                .expect("test fixture must compile or produce the expected match"),
        );
        assert!(probe.contains("Substring::new_count_prefix"), "{probe}");
        assert!(probe.contains("find_byte_set(bytes,from,"), "{probe}");
    }
}

#[test]
fn finite_ascii_fields_filter_required_byte_contexts() {
    let pattern = r"([0-9a-z]{4})_([0-9a-z]{4})_([0-9a-z]{5})([0-9a-z]{13})";
    let (_, module) = selected_count_module(pattern);
    let body = compact(
        &direct_body(module.clone(), "fn", "count")
            .expect("test fixture must compile or produce the expected match"),
    );
    assert!(body.contains("count_required_context"), "{body}");
    assert!(
        body.find("find_byte_set(bytes,from,") < body.find("count_required_context::<true>"),
        "{body}"
    );
    let context = compact(
        &direct_body(module, "fn", "count_required_context")
            .expect("test fixture must compile or produce the expected match"),
    );
    assert!(context.contains("checked_sub(1)"), "{context}");
    assert!(context.contains("FIRST&&bytes.len()<=256"), "{context}");
    let short = RegexBuilder::new("RecordProof", r"[A-Z]_[A-Z]")
        .dialect(Dialect::Rust)
        .build()
        .expect("test fixture must compile or produce the expected match");
    assert!(!compact(&short).contains("count_required_context"));
    for builder in [
        RegexBuilder::new("RecordProof", pattern).heuristics(false),
        RegexBuilder::new("RecordProof", pattern).force_backend(PlanBackend::Cps),
        RegexBuilder::new("RecordProof", pattern)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Cps),
    ] {
        let tokens = builder
            .dialect(Dialect::Rust)
            .build()
            .expect("test fixture must compile or produce the expected match");
        assert!(!compact(&tokens).contains("count_required_context"));
    }
}

#[test]
fn independent_ascii_prefix_guards_precede_required_literal_checks() {
    for pattern in [
        r"([0-9\.]+-[a-z0-9]+)-SNAPSHOT",
        r"([1-9][0-9]+)-?bit",
        r"([2-7][0-9]+)-?MiB",
        r"([0-9.]+-[a-z0-9]+)-RELEASE",
    ] {
        let tokens = RegexBuilder::new("RecordProof", pattern)
            .dialect(Dialect::Rust)
            .build()
            .expect("test fixture must compile or produce the expected match");
        let (_, module) = selected_count_binding(pattern, tokens);
        let body = compact(
            &direct_body(module, "fn", "count")
                .expect("test fixture must compile or produce the expected match"),
        );
        let prefix = body.find("COUNT_INDEPENDENT_PREFIX").expect(&body);
        assert!(
            prefix < body.find("CONTEXT_LITERALS").expect(&body),
            "{pattern}: {body}"
        );
        assert!(
            body[..prefix].contains("matches!(byte,"),
            "{pattern}: {body}"
        );
    }
    for pattern in [
        r"[a-z]+tag",
        r"[a-zA-Z]+-tag",
        r"\d+MiB",
        r"[0-9]*MiB",
        r"prefix([0-9]+)SUFFIX",
        r"<a[^>]*>(.*?)</a>",
    ] {
        let tokens = RegexBuilder::new("RecordProof", pattern)
            .dialect(Dialect::Rust)
            .build()
            .expect("test fixture must compile or produce the expected match");
        assert!(
            !compact(&tokens).contains("COUNT_INDEPENDENT_PREFIX"),
            "{pattern}"
        );
    }
    let pattern = r"([2-7][0-9]+)-?MiB";
    for builder in [
        RegexBuilder::new("RecordProof", pattern).heuristics(false),
        RegexBuilder::new("RecordProof", pattern).force_backend(PlanBackend::Cps),
        RegexBuilder::new("RecordProof", pattern)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Cps),
    ] {
        let tokens = builder
            .dialect(Dialect::Rust)
            .build()
            .expect("test fixture must compile or produce the expected match");
        assert!(!compact(&tokens).contains("COUNT_INDEPENDENT_PREFIX"));
    }
}

#[test]
fn restricted_ascii_range_starts_use_direct_class_searches() {
    for pattern in [r"[1-9][0-9]*", r"[b-z][a-z]*", r"([C-F])([A-F]*)"] {
        let tokens = RegexBuilder::new("RecordProof", pattern)
            .dialect(Dialect::Rust)
            .build()
            .expect("test fixture must compile or produce the expected match");
        let (_, module) = selected_count_binding(pattern, tokens);
        let body = compact(
            &direct_body(module, "fn", "count")
                .expect("test fixture must compile or produce the expected match"),
        );
        assert!(body.contains("RUN_START"), "{pattern}: {body}");
        assert!(!body.contains("count_class_runs"), "{pattern}: {body}");
    }
    for pattern in [r"[a-z][a-z]*", r"[a-f][a-z]*", r"\p{Lu}\p{L}*"] {
        let tokens = RegexBuilder::new("RecordProof", pattern)
            .dialect(Dialect::Rust)
            .build()
            .expect("test fixture must compile or produce the expected match");
        assert!(!compact(&tokens).contains("RUN_START"), "{pattern}");
    }
}

#[test]
fn count_collapses_greedy_segment_pairs_without_changing_explicit_backends() {
    for pattern in [
        r"(?:.*[0-9a-zA-Z-_])\s",
        r"[^;]*[abc][ \t;]",
        r".*[A-Z][\sλ]",
    ] {
        let tokens = RegexBuilder::new("RecordProof", pattern)
            .dialect(Dialect::Rust)
            .build()
            .expect("test fixture must compile or produce the expected match");
        let (_, module) = selected_count_binding(pattern, tokens);
        let body = compact(
            &direct_body(module, "fn", "count")
                .expect("test fixture must compile or produce the expected match"),
        );
        assert!(body.contains("SEGMENT_SUFFIX"), "{pattern}: {body}");
        assert!(body.contains("find_adjacent_where"), "{pattern}: {body}");
        assert!(body.contains("find_byte_set"), "{pattern}: {body}");
    }
    for builder in [
        RegexBuilder::new("RecordProof", r".*[ab]\s").heuristics(false),
        RegexBuilder::new("RecordProof", r".*[ab]\s").force_backend(PlanBackend::Cps),
        RegexBuilder::new("RecordProof", r".*[ab]\s")
            .force_operation_backend(RegexOperation::Count, PlanBackend::Cps),
    ] {
        let tokens = builder
            .dialect(Dialect::Rust)
            .build()
            .expect("test fixture must compile or produce the expected match");
        assert!(!compact(&tokens).contains("SEGMENT_SUFFIX"));
    }
    for pattern in [r".*?[ab]\s", r".*[\na]\s", r".*[λa]\s", r".*[ab]{2}\s"] {
        let tokens = RegexBuilder::new("RecordProof", pattern)
            .dialect(Dialect::Rust)
            .build()
            .expect("test fixture must compile or produce the expected match");
        assert!(!compact(&tokens).contains("SEGMENT_SUFFIX"), "{pattern}");
    }
}

#[expect(
    clippy::panic,
    reason = "a missing or invalid test witness must fail explicitly"
)]
#[test]
fn count_probes_short_whitespace_delimited_required_tokens() {
    for (pattern, literal) in [(r"\s+eq\s+'", "eq"), (r"\s+et\s+'", "et")] {
        let tokens = RegexBuilder::new("RecordProof", pattern)
            .dialect(Dialect::Rust)
            .build()
            .expect("test fixture must compile or produce the expected match");
        let (_, module) = selected_count_binding(pattern, tokens);
        let scan = compact(
            &direct_body(module.clone(), "fn", "next_required")
                .or_else(|| direct_body(module, "fn", "count_next_start"))
                .unwrap_or_else(|| panic!("required scan for {pattern}")),
        );
        assert!(
            scan.contains(&format!("Substring::new_count_prefix(b\"{literal}\")")),
            "{pattern}: {scan}"
        );
        assert!(scan.contains("find_with_probe"), "{pattern}: {scan}");
        assert!(scan.contains("contains_byte"), "{pattern}: {scan}");
        assert!(
            scan.find("contains_byte") < scan.find("find_with_probe"),
            "{pattern}: {scan}"
        );
    }
}

#[test]
fn delimited_token_probe_preserves_explicit_backends_and_disabled_heuristics() {
    let pattern = r"\s+eq\s+'";
    for (index, builder) in [
        RegexBuilder::new("RecordProof", pattern).heuristics(false),
        RegexBuilder::new("RecordProof", pattern).force_backend(PlanBackend::Cps),
        RegexBuilder::new("RecordProof", pattern)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Cps),
    ]
    .into_iter()
    .enumerate()
    {
        let tokens = builder
            .dialect(Dialect::Rust)
            .build()
            .expect("test fixture must compile or produce the expected match");
        let emitted = compact(&tokens);
        if emitted.contains("impl_regex!(@ltrRecordProof,")
            || emitted.contains("impl_regex!(@ltr_spanRecordProof,")
        {
            assert!(!emitted.contains("Substring::new_count_prefix(b\"eq\")"));
            continue;
        }
        let (_, module) = selected_count_binding(pattern, tokens);
        if let Some(scan) = direct_body(module, "fn", "next_required") {
            assert!(
                !compact(&scan).contains("Substring::new_count_prefix(b\"eq\")"),
                "restricted builder {index}"
            );
        }
    }
}

#[test]
fn count_checks_independent_bytes_before_long_uniform_required_literals() {
    for pattern in [
        r"(?:\{<S>*\.{3}(?:[^{}]|<BRACES>)*\})",
        r"(?:\{<e>*\.{4}(?:[^{}]|<INNER>)*\})",
    ] {
        let (_, module) = selected_count_module(pattern);
        let required = direct_body(module, "fn", "next_required")
            .expect("forward count retains the required scanner");
        let required = compact(&required);
        let first = &required[required
            .find("ifFIRST{")
            .expect("first scan has its own guard")..];
        let probe = first
            .find("find_with_probe")
            .expect("uniform literal probe");
        let long = first.find("ifbytes.len()>256{").expect("long input guard");
        let short = first
            .find("ifbytes.len()<=256{")
            .expect("short input guard");
        assert!(long < probe && probe < short, "{required}");
        assert!(first[long..probe].contains("contains_byte"), "{required}");
        assert!(first[short..].contains("contains_byte"), "{required}");
    }
}

#[test]
fn byte_opener_fields_use_disjoint_ascii_stops_and_nonempty_scalar_bounds() {
    for pattern in [
        r#""[^"']*'[^"]*"|'[^'"]*"[^']*'"#,
        r#""[^"]+"|'[^']+'"#,
        r"`[^`]+`|~[^~]*~",
        r"`[^`~\n]+`|~[^~`\n]*~",
        r"`[^`]+`|~[^~]*~|![^!]*!",
    ] {
        let (_, count) = selected_count(pattern);
        assert!(count.contains("count_byte_opener_fields(bytes)"), "{count}");
        assert!(count.contains("ifbytes.len()<=64"), "{count}");
        assert!(
            count.contains("count_byte_opener_fields_long(bytes)"),
            "{count}"
        );
        let (_, module) = selected_count_module(pattern);
        let local = direct_body(module.clone(), "fn", "find_field_byte")
            .expect("short field count uses its own scanner");
        assert!(!compact(&local).contains("find_byte_set"));
        let long = direct_body(module, "fn", "count_byte_opener_fields_long")
            .expect("long field count uses cached candidate masks");
        let long = compact(&long);
        assert!(long.contains(".matches(bytes)"), "{long}");
        assert!(long.contains("candidates.advance_to(start+end)"), "{long}");
        assert!(!long.contains("find_byte_set"), "{long}");
    }
    for pattern in [
        r"p[^q]*q|r[^s]*s",
        r"~[^~]{2,}~|`[^`]+`",
        r"`[^`\pL]*`|~[^~]*~",
        r"λ[^λ]*λ|~[^~]*~",
        r"`[^`x]*x|`[^`y]*y",
    ] {
        let tokens = RegexBuilder::new("RecordProof", pattern)
            .build()
            .expect("test fixture must compile or produce the expected match");
        assert!(
            !tokens.to_string().contains("count_byte_opener_fields"),
            "{pattern}"
        );
    }
    for builder in [
        RegexBuilder::new("RecordProof", r"`[^`]+`|~[^~]*~").heuristics(false),
        RegexBuilder::new("RecordProof", r"`[^`]+`|~[^~]*~").bytes(true),
        RegexBuilder::new("RecordProof", r"`[^`]+`|~[^~]*~").force_backend(PlanBackend::Cps),
        RegexBuilder::new("RecordProof", r"`[^`]+`|~[^~]*~")
            .force_operation_backend(RegexOperation::Count, PlanBackend::Cps),
        RegexBuilder::new("RecordProof", r"`[^`]+`|~[^~]*~")
            .dialect(Dialect::DotNet)
            .right_to_left(true),
    ] {
        let tokens = builder
            .build()
            .expect("test fixture must compile or produce the expected match");
        assert!(!tokens.to_string().contains("count_byte_opener_fields"));
    }
}

#[test]
fn count_short_literal_sets_use_nonoverlapping_terminal_candidates() {
    for pattern in [
        r"(?:azure|ochre|indigo|amber)!",
        r"(?:gradient|element|cross-fade|image)\(",
    ] {
        let (_, count) = selected_count(pattern);
        assert!(count.contains("count_terminal_literals"), "{count}");
        assert!(count.contains("set().count(bytes)"), "{count}");
    }
    for pattern in [
        r"ab!c!|def!|ghi!",
        r"cat!|bob?|dog!",
        r"ab|cd|ef",
        r"λone!|λtwo!|λthree!",
        r"(?i)(?:azure|ochre|indigo|amber)!",
    ] {
        let tokens = RegexBuilder::new("RecordProof", pattern)
            .build()
            .expect("test fixture must compile or produce the expected match");
        assert!(
            !tokens.to_string().contains("count_terminal_literals"),
            "{pattern}"
        );
    }
    for builder in [
        RegexBuilder::new("RecordProof", r"(?:azure|ochre|indigo|amber)!").heuristics(false),
        RegexBuilder::new("RecordProof", r"(?:azure|ochre|indigo|amber)!").bytes(true),
        RegexBuilder::new("RecordProof", r"(?:azure|ochre|indigo|amber)!")
            .force_backend(PlanBackend::Cps),
        RegexBuilder::new("RecordProof", r"(?:azure|ochre|indigo|amber)!")
            .force_operation_backend(RegexOperation::Count, PlanBackend::Cps),
    ] {
        let tokens = builder
            .build()
            .expect("test fixture must compile or produce the expected match");
        assert!(!tokens.to_string().contains("count_terminal_literals"));
    }
}

#[test]
fn disjoint_literal_triples_require_a_narrow_shared_offset_probe() {
    for pattern in [r"cobalt|clover|ivory", r"acorn|astring|escape-html"] {
        let (_, count) = selected_count(pattern);
        assert!(count.contains("INDEPENDENT_LITERAL_2"), "{count}");
    }
    for pattern in [
        r"abc|bcd|abcd",
        r"abc|def|ghi",
        r"cat!|dog!|hen!",
        r"cobalt|cotton|ivory",
        r"(?i)cobalt|cotton|ivory",
    ] {
        let tokens = RegexBuilder::new("RecordProof", pattern)
            .build()
            .expect("test fixture must compile or produce the expected match");
        assert!(
            !tokens.to_string().contains("INDEPENDENT_LITERAL_2"),
            "{pattern}"
        );
    }
    for builder in [
        RegexBuilder::new("RecordProof", r"cobalt|clover|ivory").heuristics(false),
        RegexBuilder::new("RecordProof", r"cobalt|clover|ivory").bytes(true),
        RegexBuilder::new("RecordProof", r"cobalt|clover|ivory").force_backend(PlanBackend::Cps),
        RegexBuilder::new("RecordProof", r"cobalt|clover|ivory")
            .force_operation_backend(RegexOperation::Count, PlanBackend::Cps),
    ] {
        let tokens = builder
            .build()
            .expect("test fixture must compile or produce the expected match");
        assert!(!tokens.to_string().contains("INDEPENDENT_LITERAL_2"));
    }
    let (_, count) = selected_count(r"(cobalt)|(clover)|(ivory)");
    assert!(!count.contains("INDEPENDENT_LITERAL_2"), "{count}");
}

#[test]
fn count_discards_only_noncompeting_optional_literal_prefixes() {
    for pattern in [r"spark|z?word", r"(spark)|(z?word)", r"float|u?int"] {
        let (_, count) = selected_count(pattern);
        assert!(count.contains("INDEPENDENT_LITERAL_0"), "{count}");
        assert!(count.contains("INDEPENDENT_LITERAL_1"), "{count}");
        assert!(!count.contains("INDEPENDENT_LITERAL_2"), "{count}");
    }
    for pattern in [
        r"zabc|abc|zab",
        r"zabc|abc|bcd",
        r"zabc|abc|xyzabc",
        r"(?i)spark|z?word",
        r"spark|word",
    ] {
        let tokens = RegexBuilder::new("RecordProof", pattern)
            .build()
            .expect("test fixture must compile or produce the expected match");
        assert!(
            !tokens.to_string().contains("INDEPENDENT_LITERAL_"),
            "{pattern}"
        );
    }
    for builder in [
        RegexBuilder::new("RecordProof", r"spark|z?word").heuristics(false),
        RegexBuilder::new("RecordProof", r"spark|z?word").bytes(true),
        RegexBuilder::new("RecordProof", r"spark|z?word").force_backend(PlanBackend::Cps),
        RegexBuilder::new("RecordProof", r"spark|z?word")
            .force_operation_backend(RegexOperation::Count, PlanBackend::Cps),
    ] {
        let tokens = builder
            .build()
            .expect("test fixture must compile or produce the expected match");
        assert!(!tokens.to_string().contains("INDEPENDENT_LITERAL_"));
    }
}

#[test]
fn disjoint_class_literal_counts_require_independent_match_positions() {
    for pattern in [
        r"[qx]|cab|def",
        r"(cab)|([qx])|(def)",
        r"[\t\n\f\r ,]|\/\*",
        r"[=;:!]|url\(|@import",
        r"[!'()~]|%20",
        r"[qxyz]|aba",
        r"[#]|olive|brass",
        r"[=]|url\(|@import",
        r"\/|%2f",
        r"[`\\]|\$\{",
    ] {
        let (_, count) = selected_count(pattern);
        assert!(
            count.contains("count_disjoint_class_literals(bytes)"),
            "{count}"
        );
    }
    for pattern in [
        r"[ab]|cab",
        r"[qx]|abc|bcd",
        r"[aλ]|cab",
        r"[qx]|λab",
        r"(?i)[qx]|cab",
        r"[qx]+|cab",
        r"^[qx]|cab",
        r"[qx]|a?bc",
        r#"(?i)["']|&quot;|&apos;"#,
    ] {
        let tokens = RegexBuilder::new("RecordProof", pattern)
            .build()
            .expect("test fixture must compile or produce the expected match");
        assert!(
            !tokens.to_string().contains("count_disjoint_class_literals"),
            "{pattern}"
        );
    }
    for pattern in [
        r"[qx]|abc|ade",
        r"[#!]|cab|cob",
        r"'|&quot;|&apos;",
        r#"["']|&quot;|&apos;"#,
    ] {
        let (_, count) = selected_count(pattern);
        assert!(count.contains("ifbytes.len()<=256{"), "{count}");
        assert!(
            count.contains("count_disjoint_class_literals(bytes)"),
            "{count}"
        );
        assert!(count.contains("}else{set().count(bytes)}"), "{count}");
    }
    for pattern in [r"[qx]|cab|def", r"'|&quot;|&apos;"] {
        for builder in [
            RegexBuilder::new("RecordProof", pattern).heuristics(false),
            RegexBuilder::new("RecordProof", pattern).bytes(true),
            RegexBuilder::new("RecordProof", pattern).force_backend(PlanBackend::Cps),
            RegexBuilder::new("RecordProof", pattern)
                .force_operation_backend(RegexOperation::Count, PlanBackend::Cps),
            RegexBuilder::new("RecordProof", pattern)
                .dialect(Dialect::DotNet)
                .right_to_left(true),
        ] {
            let tokens = builder
                .build()
                .expect("test fixture must compile or produce the expected match");
            assert!(!tokens.to_string().contains("count_disjoint_class_literals"));
        }
    }
}

#[test]
fn short_leading_literal_counts_require_nonoverlapping_start_bytes() {
    for pattern in [
        r"node_modules|astro[/\\]dist",
        r"cobalt|ivory[/+-]stem",
        r"maple|cedar|cello",
    ] {
        let (_, count) = selected_count(pattern);
        assert!(count.contains("ifbytes.len()<=256{"), "{count}");
        assert!(count.contains("count_leading_literals(bytes)"), "{count}");
        assert!(count.contains("}else{set().count(bytes)}"), "{count}");
    }
    for pattern in [
        r"cab|abc|abd",
        r"cobalt|icicle|ivory",
        r"cobalt|cedar|cello",
        r"cab|dab|era",
        r"cobalt|ivory|λ",
        r"(?i)maple|cedar|cello",
    ] {
        let tokens = RegexBuilder::new("RecordProof", pattern)
            .build()
            .expect("test fixture must compile or produce the expected match");
        assert!(
            !tokens.to_string().contains("count_leading_literals"),
            "{pattern}"
        );
    }
    for builder in [
        RegexBuilder::new("RecordProof", r"maple|cedar|cello").heuristics(false),
        RegexBuilder::new("RecordProof", r"maple|cedar|cello").bytes(true),
        RegexBuilder::new("RecordProof", r"maple|cedar|cello").force_backend(PlanBackend::Cps),
        RegexBuilder::new("RecordProof", r"maple|cedar|cello")
            .force_operation_backend(RegexOperation::Count, PlanBackend::Cps),
        RegexBuilder::new("RecordProof", r"maple|cedar|cello")
            .dialect(Dialect::DotNet)
            .right_to_left(true),
    ] {
        let tokens = builder
            .build()
            .expect("test fixture must compile or produce the expected match");
        assert!(!tokens.to_string().contains("count_leading_literals"));
    }
}

#[test]
fn paired_class_count_uses_member_counts_and_nonoverlapping_pair_correction() {
    for pattern in [r"ab|[abλ]", r"(xy)|([xyδ])", r"\r\n|[\r\n\u2028\u2029]"] {
        let (_, count) = selected_count(pattern);
        assert!(
            count.contains("__paired_class_members::count(bytes)"),
            "{count}"
        );
        assert!(count.contains("members-CLASS_PAIR.get_or_init("), "{count}");
        if pattern.contains(r"\u2028") {
            let guard = count
                .find("REQUIRED_LITERALS")
                .expect("cheap rejection guard");
            let members = count
                .find("letmembers=")
                .expect("test fixture must compile or produce the expected match");
            assert!(guard < members, "{count}");
        }
    }
    for pattern in [
        r"aa|[abλ]",
        r"ab|[aλ]",
        r"ab|[bλ]",
        r"ab|[abλ]+",
        r"^ab|[abλ]",
    ] {
        let tokens = RegexBuilder::new("RecordProof", pattern)
            .build()
            .expect("test fixture must compile or produce the expected match");
        assert!(
            !tokens.to_string().contains("__paired_class_members"),
            "{pattern}"
        );
    }
    for builder in [
        RegexBuilder::new("RecordProof", r"ab|[abc]").force_backend(PlanBackend::Cps),
        RegexBuilder::new("RecordProof", r"ab|[abc]")
            .force_operation_backend(RegexOperation::Count, PlanBackend::Cps),
        RegexBuilder::new("RecordProof", r"ab|[abc]").heuristics(false),
        RegexBuilder::new("RecordProof", r"ab|[abc]").bytes(true),
    ] {
        let tokens = builder
            .build()
            .expect("test fixture must compile or produce the expected match");
        assert!(!tokens.to_string().contains("__paired_class_members"));
    }
}

#[test]
fn two_byte_alternative_prefixes_reject_long_inputs_before_verification() {
    for pattern in [r"az.*|aq[\s\S]*?zx", r"aq([\s\S]*?)zx|az.*"] {
        let (_, count) = selected_count(pattern);
        assert!(count.contains("ifbytes.len()>256"), "{pattern}: {count}");
        assert!(
            count.contains("ALTERNATIVE_PREFIX_FIRST.get_or_init(")
                && count.contains("first.find_pair(second,bytes,0)"),
            "{pattern}: {count}"
        );
        if count.contains("run_end_from(bytes,from)") {
            let candidate = count.find("letcandidate=").expect("initial byte search");
            let guard = count
                .find("ifcount==0")
                .expect("guard only before first match");
            let verify = count
                .rfind("run_end_from(bytes,from)")
                .expect("test fixture must compile or produce the expected match");
            assert!(candidate < guard && guard < verify, "{pattern}: {count}");
        }
    }
}

#[test]
fn two_byte_prefix_guards_do_not_scan_anchored_forms() {
    for pattern in [
        r"az[^\n]*$|aq[\s\S]*?zx$",
        r"^(?:az.*|aq[\s\S]*?zx)",
        r"(?m)^(?:az.*|aq[\s\S]*?zx)",
    ] {
        let tokens = RegexBuilder::new("RecordProof", pattern)
            .build()
            .expect("test fixture must compile or produce the expected match");
        assert!(!tokens.to_string().contains("ALTERNATIVE_PREFIX_FIRST"));
    }
}

#[test]
fn two_byte_prefix_guards_preserve_explicit_routes() {
    let pattern = r"az.*|aq[\s\S]*?zx";
    for builder in [
        RegexBuilder::new("RecordProof", pattern).force_backend(PlanBackend::Cps),
        RegexBuilder::new("RecordProof", pattern)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Cps),
        RegexBuilder::new("RecordProof", pattern).heuristics(false),
        RegexBuilder::new("RecordProof", pattern).bytes(true),
        RegexBuilder::new("RecordProof", pattern)
            .dialect(Dialect::DotNet)
            .right_to_left(true),
    ] {
        let tokens = builder
            .build()
            .expect("test fixture must compile or produce the expected match");
        assert!(!tokens.to_string().contains("ALTERNATIVE_PREFIX_FIRST"));
    }
}

#[test]
fn disjoint_fixed_class_alternatives_use_independent_counts() {
    for pattern in [r"[aceg]|z{2}", r"q{3}|[02468]"] {
        let (_, count) = selected_count(pattern);
        assert!(
            count.contains("__disjoint_class_0::count(bytes)"),
            "{count}"
        );
        assert!(
            count.contains("__disjoint_class_1::count(bytes)"),
            "{count}"
        );
        assert!(count.contains("SHORT_REQUIRED_CLASS"), "{count}");
    }
}

#[test]
fn short_disjoint_class_counts_precede_vector_scans() {
    let (_, count) = selected_count(r"[aceg]|z{2}");
    let short = count
        .find("letmutprevious_class")
        .expect("short scalar counter");
    let guard = count
        .find("SHORT_REQUIRED_CLASS")
        .expect("long-input guard");
    assert!(short < guard, "{count}");
}

#[test]
fn disjoint_class_counts_decline_overlap_and_preserve_backend_restrictions() {
    for pattern in [r"[aceg]|a{2}", r"[aceg]{2}|[cegi]", r"[aceλ]|z{2}"] {
        let (_, module) = selected_count_module(pattern);
        assert!(!compact(&module).contains("__disjoint_class_"));
    }
    let pattern = r"[aceg]|z{2}";
    for builder in [
        RegexBuilder::new("RecordProof", pattern).force_backend(PlanBackend::Cps),
        RegexBuilder::new("RecordProof", pattern)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Cps),
        RegexBuilder::new("RecordProof", pattern).heuristics(false),
        RegexBuilder::new("RecordProof", pattern).bytes(true),
        RegexBuilder::new("RecordProof", pattern)
            .dialect(Dialect::DotNet)
            .right_to_left(true),
    ] {
        let tokens = builder
            .build()
            .expect("test fixture must compile or produce the expected match");
        assert!(!tokens.to_string().contains("__disjoint_class_"));
    }
}

#[test]
fn folded_word_fields_bound_candidates_before_their_separator() {
    let pattern = r#"(?i)\b(am[_-]?ber|an[_-]?chor|ber|ripple|ivory|aurora|silver|parcel|packet|quark|tulip)\b\s*[:=]\s*['"]?[^'"\s,;]+['"]?"#;
    let (_, module) = selected_count_module(pattern);
    let next = compact(&direct_body(module, "fn", "next_start").expect("Count start scanner"));
    assert!(next.contains("letmutseparator_from=start;"), "{next}");
    assert!(next.contains("&bytes[..prefix_end]"), "{next}");
    assert!(next.contains("prev_char_boundary("), "{next}");
    assert!(next.contains("scan_back_to("), "{next}");

    let (_, module) = selected_count_module(
        r#"(?i)\b(am[ _-]?ber|an[_-]?chor|ber|ripple|ivory|aurora|silver|parcel|packet|quark|tulip)\b\s*[:=]\s*['"]?[^'"\s,;]+['"]?"#,
    );
    let next = compact(&direct_body(module, "fn", "next_start").expect("spaced prefix scanner"));
    assert!(next.contains("letmutseparator_from=start;"), "{next}");
    assert!(!next.contains("scan_back_to("), "{next}");

    for pattern in [
        r"(?i)\b(am:ber|anchor|ripple|ivory|aurora|silver|parcel|packet|quartz|tulip)\b\s*[:=]\s*\w+",
        r"(?i)\b(am.*ber|anchor|ripple|ivory|aurora|silver|parcel|packet|quartz|tulip)\b\s*[:=]\s*\w+",
    ] {
        let (_, module) = selected_count_module(pattern);
        assert!(!compact(&module).contains("letmutseparator_from=start;"));
    }
}

#[test]
fn dfa_byte_set_counts_check_independent_ascii_classes_after_the_probe() {
    for pattern in [r"(?i)\s+vv\s*nn", r"(?i)\s+qq[^\r\n]*zz"] {
        let (_, module) = selected_count_module(pattern);
        let required =
            compact(&direct_body(module, "fn", "next_required").expect("byte-set Count probe"));
        let probe = required
            .find("find_byte_set(bytes,from,")
            .expect("an initial byte-set scan");
        let guard = required
            .find("ifFIRST{if")
            .expect("an initial-only independent class check");
        assert!(probe < guard, "{required}");
        assert!(
            required[guard..].contains("find_byte_set(bytes,from,"),
            "{required}"
        );
        assert!(required[guard..].contains(".is_none()"), "{required}");
        assert!(required[guard..].contains("start-from<=256"), "{required}");
    }
}

#[test]
fn dfa_byte_set_guards_do_not_require_ascii_for_unicode_or_optional_classes() {
    for pattern in [r"(?i)\s+vv\s*ss", r"(?i)\s+vv\s*kk", r"(?i)\s+vv(?:\s*zz)?"] {
        let (_, module) = selected_count_module(pattern);
        let required =
            compact(&direct_body(module, "fn", "next_required").expect("byte-set Count probe"));
        assert!(required.contains("find_byte_set(bytes,from,"), "{required}");
        assert!(!required.contains("ifFIRST"), "{required}");
    }
}

#[test]
fn dfa_byte_set_counts_check_independent_bytes_after_the_probe() {
    for pattern in [
        r"(?i)regular folded annex[^\r\n:]*:\s*",
        r"(?i)another mixed request[^\r\n=]*=\s*",
    ] {
        let (_, module) = selected_count_module(pattern);
        let required =
            compact(&direct_body(module, "fn", "next_required").expect("byte-set Count probe"));
        let probe = required
            .find("find_byte_set(bytes,from,")
            .expect("a bounded byte-set scan");
        let guard = required
            .find("ifFIRST{if!")
            .expect("an initial-only independent check");
        assert!(probe < guard, "{required}");
        assert!(
            required[guard..].contains("contains_byte(bytes,from,"),
            "{required}"
        );
    }
}

#[test]
fn dfa_counts_check_independent_bytes_only_after_finding_the_required_literal() {
    for pattern in [r#"\s+xattr\s*=\s*"[^"]*""#, r#"\s+qname\s*:\s*"[^"]*""#] {
        let (_, module) = selected_count_module(pattern);
        let count = compact(&direct_body(module.clone(), "fn", "count").expect("Count entry"));
        assert!(count.starts_with("ifbytes.is_empty(){return0;}"), "{count}");
        assert!(count.contains("next_required::<true>(bytes,0)"), "{count}");
        let required = compact(
            &direct_body(module, "fn", "next_required").expect("selected Count's required scan"),
        );
        let probe = required
            .find("required.find_with_probe(bytes,from)")
            .expect(&required);
        let guard = required.find("contains_byte(bytes,from,").expect(&required);
        assert!(probe < guard, "{required}");
    }

    let (_, module) = selected_count_module(r#"\s+xattr"[^"]*""#);
    let required =
        compact(&direct_body(module, "fn", "next_required").expect("literal-only required scan"));
    assert!(!required.contains("contains_byte("), "{required}");
}

#[test]
fn minimum_ascii_class_runs_use_the_bound_counter() {
    for pattern in [
        r"\b[a-z_-]{3,}\b",
        r"\b[0-9A-F]{9,}\b",
        r"\B[a-]{2,}\B",
        r"\b[-+]{5,}\b",
    ] {
        let (_, count) = selected_count(pattern);
        assert!(
            count.contains("count_ascii_boundary_class_runs("),
            "{pattern}: {count}"
        );
    }
    for pattern in [r"\b[a-]{3,}?\b", r"\b[a-]{3,9}\b", r"\b[\w-]{3,}\b"] {
        let (_, count) = selected_count(pattern);
        assert!(
            !count.contains("count_ascii_boundary_class_runs("),
            "{pattern}: {count}"
        );
    }
}

#[test]
fn captured_prefixed_triples_count_without_literal_set_cache() {
    for pattern in [r"~(4C|4D|5A|5B)", r"!(a1|a2|b3|b4)"] {
        let (_, count) = selected_count(pattern);
        assert!(
            count.contains("count_prefixed_triples(bytes)"),
            "{pattern}: {count}"
        );
        assert!(
            count.contains("find_byte_set(bytes,from,"),
            "{pattern}: {count}"
        );
        assert!(
            !count.contains("COUNT_LITERALS.get_or_init"),
            "{pattern}: {count}"
        );
    }
    for pattern in [
        r"(?i)~(4C|4D|5A|5B)",
        r"x(4C|4D|5A|5B)",
        r"~(4CC|4DD|5AA|5BB)",
        r"~(4C|4D|5A|~B)",
        r"~(αC|αD|βA|βB)",
    ] {
        let (_, count) = selected_count(pattern);
        assert!(
            !count.contains("count_prefixed_triples"),
            "{pattern}: {count}"
        );
    }
}

#[test]
fn disjoint_field_literals_use_unique_body_probes_after_suffix_rejection() {
    for pattern in [r" (TITLE|KEY)=", r"\t(CODE|TAG):"] {
        let (_, count) = selected_count(pattern);
        assert!(count.contains("bytes.len()>256"), "{pattern}: {count}");
        assert!(
            count.contains("contains_byte(bytes,0,"),
            "{pattern}: {count}"
        );
        assert!(
            count.contains("find_byte_set(bytes,from,"),
            "{pattern}: {count}"
        );
        assert!(
            count.contains("hit.checked_sub(offset)"),
            "{pattern}: {count}"
        );
        assert!(
            count.contains("LITERALS.count(bytes)"),
            "{pattern}: {count}"
        );
    }
    for pattern in [
        r" (title|key)=",
        r"(?i) (TITLE|KEY)=",
        r" (ABBA|BAB)=",
        r"(TITLE|KEY)=",
    ] {
        let (_, count) = selected_count(pattern);
        assert!(
            !count.contains("hit.checked_sub(offset)"),
            "{pattern}: {count}"
        );
    }
}

#[test]
fn disjoint_literal_counts_prepare_probes_at_compile_time() {
    for pattern in [r"left(warning|error)right", r"-x|\+devx"] {
        let (_, count) = selected_count(pattern);
        assert!(
            count.contains("constLITERALS:") && count.contains("DisjointSuffixLiterals::new"),
            "{pattern}: {count}"
        );
        assert!(
            !count.contains("count_disjoint_suffix_literals("),
            "{count}"
        );
    }
}

#[test]
fn pair_retries_check_later_required_bytes_before_starting_a_scanner() {
    let (_, count) = selected_count(
        r"\b[a-zA-Z0-9]([a-zA-Z0-9._%-]*[a-zA-Z0-9])?@[a-zA-Z0-9]([a-zA-Z0-9.-]*[a-zA-Z0-9])?\.[a-zA-Z]{2,}\b",
    );
    let short = count.find("haystack.len()-candidate<=256").expect(&count);
    let cheap = count.find("contains_byte(bytes,0,64u8)").expect(&count);
    let expensive = count.find("REQUIRED_PAIR_FIRST").expect(&count);
    assert!(short < cheap, "{count}");
    assert!(cheap < expensive, "{count}");
}

#[test]
fn shared_class_path_headers_bind_fixed_offset_probes_only_when_eligible() {
    for pattern in [
        r"[/\\]packages[/\\](playwright|playwright-core|utils|isomorphic|injected)[/\\]",
        r"[/\\]artifacts[/\\](alpha|alphanumeric|beta|gamma|delta)[/\\]",
        r"[:/\\]artifacts[/\\](alpha|alphanumeric|beta|gamma|delta)[/\\]",
    ] {
        let tokens = RegexBuilder::new("RecordProof", pattern)
            .dialect(Dialect::Rust)
            .build()
            .expect("test fixture must compile or produce the expected match");
        let (_, module) = selected_count_binding(pattern, tokens);
        let count = compact(
            &direct_body(module.clone(), "fn", "count")
                .expect("test fixture must compile or produce the expected match"),
        );
        assert!(
            count.contains("find_folded_ascii_pair::<"),
            "{pattern}: {count}"
        );
        assert!(
            compact(&module).contains("constPATH_OPENER_HEADER_OFFSET:"),
            "{pattern}: {module}"
        );
        for builder in [
            RegexBuilder::new("RecordProof", pattern).heuristics(false),
            RegexBuilder::new("RecordProof", pattern).bytes(true),
            RegexBuilder::new("RecordProof", pattern).force_backend(PlanBackend::Cps),
            RegexBuilder::new("RecordProof", pattern)
                .force_operation_backend(RegexOperation::Count, PlanBackend::Cps),
        ] {
            let tokens = compact(
                &builder
                    .dialect(Dialect::Rust)
                    .build()
                    .expect("test fixture must compile or produce the expected match"),
            );
            assert!(
                !tokens.contains("PATH_OPENER_HEADER_OFFSET"),
                "{pattern}: {tokens}"
            );
        }
    }
    for pattern in [
        r"[/\\λ]packages[/\\](playwright|playwright-core|utils|isomorphic|injected)[/\\]",
        r"[/\\](packages|artifacts)[/\\](alpha|beta|gamma|delta|epsilon)[/\\]",
    ] {
        let tokens = RegexBuilder::new("RecordProof", pattern)
            .dialect(Dialect::Rust)
            .build()
            .expect("test fixture must compile or produce the expected match");
        let (_, module) = selected_count_binding(pattern, tokens);
        let count = compact(
            &direct_body(module, "fn", "count")
                .expect("test fixture must compile or produce the expected match"),
        );
        assert!(
            !count.contains("PATH_OPENER_HEADER_OFFSET"),
            "{pattern}: {count}"
        );
    }
}

#[test]
fn shared_path_openers_do_not_scan_additional_branch_candidates() {
    for pattern in [
        r"\\k[D-J]{3}|\\q[3-7]{2}|\\[^kq]",
        r"\\j[!#%]{2}|\\z[2-8]{4}|\\[^jz]",
    ] {
        let (_, module) = selected_count_module(pattern);
        let count = compact(&direct_body(module.clone(), "fn", "count").expect("Count entry"));
        assert!(
            count.contains("PATH_OPENER_CANDIDATES"),
            "{pattern}: {count}"
        );
        assert!(
            compact(&module).contains("constPATH_OPENER_CANDIDATES:[u8;1]"),
            "{pattern}: must scan only the opener that every branch already requires"
        );
    }
}

#[test]
fn optional_path_prefix_candidates_keep_both_widths_and_original_repeat_verifiers() {
    for pattern in [r"https?://[^\s>]+", r"sftps?://[^\s<>]+"] {
        let tokens = RegexBuilder::new("RecordProof", pattern)
            .dialect(Dialect::Rust)
            .build()
            .expect("test fixture must compile or produce the expected match");
        let (_, module) = selected_count_binding(pattern, tokens);
        let count = compact(&direct_body(module.clone(), "fn", "count").expect("Count entry"));
        assert!(
            compact(&module).contains("PATH_OPENER_CANDIDATES"),
            "{module}"
        );
        assert!(!compact(&module).contains("PATH_OPENER_PROBES"), "{module}");
        assert!(
            count.matches("letstart=candidate-").count() >= 2,
            "{pattern}: {count}"
        );
        assert!(
            count.matches("consumed<1").count() >= 2,
            "{pattern}: optional repeats must remain in both exact verifiers: {count}"
        );
    }
    let pattern = r"https?://[^\s>]+";
    for builder in [
        RegexBuilder::new("RecordProof", pattern).heuristics(false),
        RegexBuilder::new("RecordProof", pattern).force_backend(PlanBackend::Cps),
        RegexBuilder::new("RecordProof", pattern)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Cps),
    ] {
        let tokens = builder
            .build()
            .expect("test fixture must compile or produce the expected match");
        assert!(!compact(&tokens).contains("PATH_OPENER_CANDIDATES"));
    }
    let overlapping = RegexBuilder::new("RecordProof", r"(?>abx?)x//[^ ]+")
        .dialect(Dialect::DotNet)
        .build()
        .expect("test fixture must compile or produce the expected match");
    assert!(!compact(&overlapping).contains("PATH_OPENER_CANDIDATES"));
    let (_, module) = selected_count_module(r"as?bt?cu?dv?ew?fx?gy?://[^ ]+");
    let count = compact(&direct_body(module.clone(), "fn", "count").expect("Count entry"));
    assert!(compact(&module).contains("PATH_OPENER"), "{module}");
    assert_eq!(
        count.matches("letstart=candidate-").count(),
        1,
        "excessive expansion must preserve the original eligible plan: {count}"
    );
}

#[test]
fn captured_terminal_literal_counts_bind_short_scan_and_keep_long_literal_set() {
    for pattern in [r"(start|end|range|step)\(\)", r"(alpha|beta|gamma|delta)!"] {
        let (tokens, facts) = RegexBuilder::new("RecordProof", pattern)
            .dialect(Dialect::Rust)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(
            facts.operations.count().backends.chosen,
            PlanBackend::CountKernel(CountKernel::LiteralSet),
            "{pattern}"
        );
        let (_, module) = selected_count_binding(pattern, tokens);
        let count = compact(&direct_body(module, "fn", "count").expect("Count entry"));
        assert!(count.contains("ifbytes.len()<=256"), "{pattern}: {count}");
        assert!(
            count.contains("fncount_terminal_literals("),
            "{pattern}: {count}"
        );
        assert!(
            count.contains("COUNT_LITERALS.get_or_init("),
            "{pattern}: {count}"
        );
    }

    let pattern = r"(start|end|range|step)\(\)";
    for builder in [
        RegexBuilder::new("RecordProof", pattern).heuristics(false),
        RegexBuilder::new("RecordProof", pattern).bytes(true),
        RegexBuilder::new("RecordProof", pattern).force_backend(PlanBackend::Cps),
        RegexBuilder::new("RecordProof", pattern)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Cps),
        RegexBuilder::new("RecordProof", r"(?i)(start|end|range|step)\(\)"),
        RegexBuilder::new("RecordProof", r"(\u{732b}|\u{72ac}|\u{03bb}x)!").dialect(Dialect::Rust),
        RegexBuilder::new("RecordProof", r"(ab!cd|de!fg)!"),
        RegexBuilder::new("RecordProof", r"(a|bbb)!"),
        RegexBuilder::new("RecordProof", r"/(he(lp?)?|\?) "),
    ] {
        let tokens = builder
            .build()
            .expect("test fixture must compile or produce the expected match");
        let primary = direct_body(tokens, "mod", "__regexity_recordproof")
            .expect("primary capture matcher is emitted");
        let count = direct_body(primary, "fn", "count");
        assert!(
            count
                .as_ref()
                .is_none_or(|body| !compact(body).contains("count_terminal_literals(")),
            "ineligible Count must retain its existing entry: {count:?}"
        );
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "the test keeps its table fixture and all dependent assertions together"
)]
#[test]
fn folded_boundary_pairs_bind_their_byte_scan_after_capture_erasure() {
    for pattern in [
        r"(?i)\b((WS))\b",
        r"(?i)\b((3D))\b",
        r"(?i)\b((QK))\b",
        r"(?i)\b((7H))\b",
        r"(?i)\b((_S))\b",
    ] {
        let tokens = RegexBuilder::new("RecordProof", pattern)
            .dialect(Dialect::Rust)
            .build()
            .expect("test fixture must compile or produce the expected match");
        let (_, mut module) = selected_count_binding(pattern, tokens);
        let mut count = compact(&direct_body(module.clone(), "fn", "count").expect("Count entry"));
        while count.contains("__regexity_recordproofspanonly::count(bytes)") {
            module = direct_body(module, "mod", "__regexity_recordproofspanonly")
                .expect("Count delegates to its capture-erased module");
            count = compact(
                &direct_body(module.clone(), "fn", "count").expect("delegated Count entry"),
            );
        }
        assert!(
            count.contains("ifbytes.len()<2"),
            "the selected Count must keep its short rejection outside the scanner: {count}"
        );
        assert!(
            count.contains("count_folded_boundary_pair_nonempty(bytes)"),
            "{pattern}: {count}"
        );
        count = compact(
            &direct_body(module, "fn", "count_folded_boundary_pair_nonempty")
                .expect("Count calls its paired nonempty scanner"),
        );
        assert!(count.contains("FOLDED_PAIR_STARTS"), "{pattern}: {count}");
        assert!(count.contains("find_folded_ascii_pair::<"), "{count}");
        assert!(
            count.contains("skip_word_run_candidates(bytes,from,true,"),
            "{pattern}: {count}"
        );
        assert!(
            !count.contains("count_stable_folded_boundary_literals("),
            "{pattern}: {count}"
        );
        assert!(count.contains("tail.starts_with("), "{pattern}: {count}");
    }

    let pattern = r"(?i)\b((WS))\b";
    for (builder, expected) in [
        (
            RegexBuilder::new("RecordProof", pattern).force_backend(PlanBackend::Cps),
            PlanBackend::NotGenerated,
        ),
        (
            RegexBuilder::new("RecordProof", pattern)
                .force_operation_backend(RegexOperation::Count, PlanBackend::Cps),
            PlanBackend::Span,
        ),
    ] {
        let (tokens, facts) = builder
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(facts.backends.chosen, PlanBackend::Cps);
        assert_eq!(facts.operations.count().backends.chosen, expected);
        assert!(
            !compact(&tokens).contains("FOLDED_PAIR_STARTS"),
            "forcing must leave even unused capture-erased Count modules unchanged"
        );
        let primary =
            direct_body(tokens, "mod", "__regexity_recordproof").expect("forced primary module");
        let count = direct_body(primary, "fn", "count");
        if expected == PlanBackend::NotGenerated {
            assert!(
                count.is_none(),
                "primary forcing must keep the generic Count"
            );
        } else {
            let count = compact(&count.expect("forced Count entry"));
            assert!(
                !count.contains("FOLDED_PAIR_STARTS"),
                "forcing must retain its existing Span Count entry: {count}"
            );
        }
    }
    for builder in [
        RegexBuilder::new("RecordProof", pattern).heuristics(false),
        RegexBuilder::new("RecordProof", pattern).bytes(true),
        RegexBuilder::new("RecordProof", r"\b((WS))\b"),
        RegexBuilder::new("RecordProof", r"(?i)\b((SK))\b"),
        RegexBuilder::new("RecordProof", r"(?i)\b((HD))\b"),
        RegexBuilder::new("RecordProof", r"(?i)\b((WSS))\b"),
        RegexBuilder::new("RecordProof", r"(?i)\b((\u{03bb}S))\b").dialect(Dialect::Rust),
        RegexBuilder::new("RecordProof", r"(?i)\b((!S))\b"),
        RegexBuilder::new("RecordProof", r"(?i)\b7H\b"),
        RegexBuilder::new("RecordProof", r"(?i)\A\b((WS))\b").dialect(Dialect::Rust),
        RegexBuilder::new("RecordProof", r"(?i)\b((WS))\b\z").dialect(Dialect::Rust),
    ] {
        let tokens = builder
            .build()
            .expect("test fixture must compile or produce the expected match");
        assert!(
            !compact(&tokens).contains("FOLDED_PAIR_STARTS"),
            "ineligible pair must preserve its existing generated modules: {tokens}"
        );
    }
}

#[test]
fn fixed_ascii_shift_and_fields_count_from_literal_suffix_candidates() {
    for pattern in [r"[D-J]{28}END!", r"[!#%]{34}stop"] {
        let (_, module) = selected_count_module(pattern);
        let count = compact(&direct_body(module, "fn", "count").expect("Count entry"));
        assert!(
            count.contains("count_fixed_single_fields_reverse"),
            "{pattern}: {count}"
        );
        assert!(count.contains("bytes.len()<"), "{pattern}: {count}");
        assert!(!count.contains("run.find_complement"), "{pattern}: {count}");
    }
}

#[test]
fn shared_literal_counts_bind_terminal_classes() {
    for pattern in [
        r"(b|i|u|)(vec|mat)([2-4])",
        r"(x|y|z|)(cobalt|ivory)([2-4])",
    ] {
        let tokens = RegexBuilder::new("RecordProof", pattern)
            .dialect(Dialect::Rust)
            .build()
            .expect("test fixture must compile or produce the expected match");
        let (_, mut module) = selected_count_binding(pattern, tokens);
        let mut count = compact(
            &direct_body(module.clone(), "fn", "count")
                .expect("test fixture must compile or produce the expected match"),
        );
        while count.contains("__regexity_recordproofspanonly::count(bytes)") {
            module = direct_body(module, "mod", "__regexity_recordproofspanonly")
                .expect("test fixture must compile or produce the expected match");
            count = compact(
                &direct_body(module.clone(), "fn", "count")
                    .expect("test fixture must compile or produce the expected match"),
            );
        }
        assert!(
            count.contains("count_terminal_classes"),
            "{pattern}: {count}; reduced: {}",
            RegexBuilder::new("RecordProof", pattern)
                .dialect(Dialect::Rust)
                .zz_reduced()
        );
        assert!(
            count.contains("first.find_pair(second,bytes,from-1)"),
            "{count}"
        );
        assert!(
            count.contains("RangeScanner::new(&[(50,50),(51,51),(52,52)],false)"),
            "{count}"
        );
        for builder in [
            RegexBuilder::new("RecordProof", pattern).heuristics(false),
            RegexBuilder::new("RecordProof", pattern).bytes(true),
            RegexBuilder::new("RecordProof", pattern).force_backend(PlanBackend::Cps),
            RegexBuilder::new("RecordProof", pattern)
                .force_operation_backend(RegexOperation::Count, PlanBackend::Cps),
        ] {
            let tokens = compact(
                &builder
                    .dialect(Dialect::Rust)
                    .build()
                    .expect("test fixture must compile or produce the expected match"),
            );
            assert!(
                !tokens.contains("count_terminal_classes"),
                "{pattern}: {tokens}"
            );
        }
    }
    for pattern in [
        r"([biu]?)(x?)(alpha2|bravo3|delta4)",
        r"(b|i|u|)(xxbaz2yy|baz)([2-4])",
    ] {
        let tokens = compact(
            &RegexBuilder::new("RecordProof", pattern)
                .dialect(Dialect::Rust)
                .build()
                .expect("test fixture must compile or produce the expected match"),
        );
        assert!(
            !tokens.contains("count_terminal_classes"),
            "{pattern}: {tokens}"
        );
    }
}

#[test]
fn surviving_single_character_alternatives_use_the_shared_class_counter() {
    for pattern in [r"mN?|N|\u{3a9}|\u{1f600}", r"pQ?|Q|\u{2603}|\u{2604}"] {
        let (_, count) = selected_count(pattern);
        assert!(count.contains("ClassCounter::new"), "{pattern}: {count}");
        assert!(!count.contains("SURVIVING_LITERALS"), "{pattern}: {count}");
    }
}

#[test]
fn fixed_ascii_suffix_counts_decline_wide_anchored_and_nonliteral_tails() {
    for pattern in [
        r"[D-J\u{3a9}]{28}END!",
        r"(?m:^[D-J]{28}END!$)",
        r"[D-J]{28}[M-Q]{4}",
        r"[D-J]{28}D",
    ] {
        let (_, count) = selected_count(pattern);
        assert!(
            !count.contains("count_fixed_single_fields_reverse"),
            "{pattern}: {count}"
        );
    }
}

#[test]
fn reverse_adjacent_ascii_fields_jump_long_runs_without_losing_minimums() {
    for pattern in [r"[D-J]{2,}[3-7]{4,}\z", r"[r-v]+[!#%]{517,}\z"] {
        let (_, module) = selected_count_module(pattern);
        assert!(
            compact(&module).contains("#[inline(never)]fnreverse_end_class_field_matches"),
            "{pattern}: accelerated validation must not expand the fast rejection path"
        );
        let count = compact(&direct_body(module.clone(), "fn", "count").expect("Count entry"));
        assert!(
            count.contains("reverse_end_class_field_matches(bytes,candidate_end)"),
            "{pattern}: {count}"
        );
        let verify = compact(
            &direct_body(module, "fn", "reverse_end_class_field_matches")
                .expect("reverse class validator"),
        );
        assert!(verify.contains("ifend-pos==512"), "{pattern}: {verify}");
        assert!(
            verify.contains(".rfind(bytes,0,pos)"),
            "{pattern}: {verify}"
        );
        assert!(verify.contains("ifend-pos<"), "{pattern}: {verify}");
        assert!(!verify.contains("suffix_count"), "{pattern}: {verify}");
    }

    let (_, module) = selected_count_module(r"[D-J]{2,}[\u{3b1}-\u{3c9}]{4,}\z");
    assert!(compact(&module).contains("#[inline]fnreverse_end_class_field_matches"));
    let verify = compact(
        &direct_body(module, "fn", "reverse_end_class_field_matches")
            .expect("Unicode reverse class validator"),
    );
    assert!(verify.contains("suffix_count"), "{verify}");
    assert!(!verify.contains(".rfind("), "{verify}");
}

#[test]
fn fixed_ascii_fields_find_single_byte_openers_before_required_classes() {
    for pattern in [r"@([g-p])([m-r])", r"~[q-v][g-l]"] {
        let (_, count) = selected_count(pattern);
        let opener = count
            .find("find_byte_set(bytes,0,")
            .expect("the selected Count first finds its opener");
        let guard = count
            .find("FIXED_FIELD_REQUIRED.get_or_init")
            .expect("the required class remains guarded");
        let counter = count
            .find("count_fixed_ascii_field_sequences(")
            .expect("the original fixed-field counter remains selected");
        assert!(opener < guard && guard < counter, "{pattern}: {count}");
        assert!(
            count.contains("letbytes=ifbytes.len()>=64{"),
            "{pattern}: {count}"
        );
        assert!(count.contains("&bytes[start..]"), "{pattern}: {count}");
    }
}

#[test]
fn original_public_count_rejects_absence_before_initializing_expensive_finder() {
    // The anchors are rare. A space anchor stops often enough that the table
    // walk is cheaper, and the record kernel is not offered.
    let (route, count) = selected_count(r"#(=>|eq|in|as|\|\||[<>/+])#");
    assert_eq!(route, "ltr_operations_count");
    let guard = count
        .find("ifFIXED_FIELD_REQUIRED")
        .expect("selected Count has guard");
    let rejection = count
        .find(".find(bytes,0).is_none(){return0;}")
        .expect("absence, not presence, rejects");
    let finder = count
        .find("letfinder=FIXED_FIELD_FINDER.get_or_init")
        .expect("selected Count initializes real finder");
    let verify = count
        .find("count_fixed_field_sequences(bytes,finder,FIXED_FIELD_BRANCHES")
        .expect("full verification remains reachable");
    assert!(
        guard < rejection && rejection < finder && finder < verify,
        "{count}"
    );
    assert!(
        count.contains("OnceLock<::regexity::RangeScanner>"),
        "{count}"
    );
    assert!(count.contains("RangeScanner::new("), "{count}");
}

#[test]
fn short_suffix_anchored_records_reject_missing_complete_openers() {
    for pattern in [
        r"(?s)(<Q:(entry|root)>)<Q:item>/?([^<]*)/?</Q:item>",
        r"(begin|write|fetch) .+[\\/].+[\\/]item[^\\/]+[\\/][^\\/]+: ",
    ] {
        let (_, count) = selected_count(pattern);
        assert!(count.contains("ifbytes.len()<="), "{count}");
        assert!(count.contains("RequiredLiterals::new("), "{count}");
        assert!(count.contains(".contains(bytes,0)"), "{count}");
        assert!(count.contains("count_fixed_field_sequences("), "{count}");
        assert!(
            count.find(".contains(bytes,0)") < count.find("letfinder="),
            "{count}"
        );
    }
}

#[test]
fn heldout_branch_subsets_and_equivalent_class_spelling_have_bound_guards() {
    for pattern in [
        r"#(eq|[<>]{1,3})#",
        r"#([><]{1,3}|eq)#",
        r"#([+/<>]|\|\||as|in|eq|=>)#",
        r"#(=>|as|[+/<>\x7c]{1,2})#",
    ] {
        let (_, count) = selected_count(pattern);
        if count.contains("COUNT_LITERALS") {
            assert!(count.ends_with(".count(bytes)"), "{pattern}: {count}");
            continue;
        }
        assert!(
            count.contains("FIXED_FIELD_REQUIRED") || count.contains("REQUIRED_PAIR_FIRST"),
            "{pattern}: {count}"
        );
        assert!(
            count.contains("count_fixed_field_sequences"),
            "{pattern}: {count}"
        );
    }
}

#[test]
fn nullable_or_unconstrained_branch_cannot_supply_a_mandatory_ascii_piece() {
    for pattern in [
        r"key[<>]{0,3}|tag[+/]{1,3}",
        r"key[^a-z]|tag[+/]{1,3}",
        r"key[\x{e9}]|tag[+/]{1,3}",
    ] {
        let tokens = RegexBuilder::new("DeclinedPiece", pattern)
            .build()
            .expect("declined proof still compiles");
        assert!(
            !compact(&tokens).contains("FIXED_FIELD_REQUIRED"),
            "{pattern}"
        );
    }
}

#[test]
fn nullable_whole_match_assertions_and_backreferences_decline_record_guard() {
    for pattern in [
        r"(?: (eq|[<>]) )?",
        r"\b(eq|[<>]) ",
        r" (?=eq|[<>])(eq|[<>]) ",
        r" (e|q)\1 ",
    ] {
        let tokens = RegexBuilder::new("ContextDecline", pattern)
            .dialect(Dialect::Pcre)
            .build()
            .expect("context fixtures compile");
        assert!(
            !compact(&tokens).contains("FIXED_FIELD_REQUIRED"),
            "{pattern}"
        );
    }
}

#[test]
fn wide_required_union_declines_instead_of_truncating_members() {
    for pattern in [
        r"key[A-Z]{1,3}|tag[a-z]{1,3}",
        r"key[0-9A-F]{1,3}|tag[G-W]{1,3}",
    ] {
        let tokens = RegexBuilder::new("WideRequiredUnion", pattern)
            .build()
            .expect("wide class fixtures compile");
        assert!(
            !compact(&tokens).contains("FIXED_FIELD_REQUIRED"),
            "{pattern}"
        );
    }
}

#[test]
fn short_singleton_run_suffix_counts_reuse_exact_literal_probes() {
    for pattern in [r"q+r", r"[@]{2,}!"] {
        let (_, count) = selected_count(pattern);
        assert!(count.contains("find_byte_set"), "{count}");
        assert!(!count.contains("letmember="), "{count}");
    }
}

#[test]
fn singleton_runs_search_for_a_mandatory_repeated_literal() {
    for pattern in [r";{2,}", r"z{3,}", r"([~]{4,})"] {
        let (_, count) = selected_count(pattern);
        assert!(
            count.contains("count_with_required_run"),
            "{pattern}: {count}"
        );
        assert!(count.contains("bytes.len()>=64"), "{count}");
        assert!(count.contains("bytes.starts_with("), "{count}");
        assert!(
            count.contains("CLASS.count_runs(&bytes[start..]"),
            "{count}"
        );
    }
    for pattern in [r"[;:]{2,}", r";+", r";{2,4}", r";{2,}?", r"界{2,}"] {
        let (_, count) = selected_count(pattern);
        assert!(
            !count.contains("count_with_required_run"),
            "{pattern}: {count}"
        );
    }
    let pattern = r";{2,}";
    for builder in [
        RegexBuilder::new("RecordProof", pattern).heuristics(false),
        RegexBuilder::new("RecordProof", pattern).bytes(true),
        RegexBuilder::new("RecordProof", pattern)
            .dialect(Dialect::DotNet)
            .right_to_left(true),
        RegexBuilder::new("RecordProof", pattern).force_backend(PlanBackend::Cps),
        RegexBuilder::new("RecordProof", pattern)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Cps),
    ] {
        assert!(
            !compact(
                &builder
                    .build()
                    .expect("test fixture must compile or produce the expected match")
            )
            .contains("count_with_required_run")
        );
    }
}

#[test]
fn minimum_class_runs_reject_inputs_shorter_than_the_run() {
    for (pattern, minimum) in [(r"[A-F0-9]{17,}", 17), (r"[G-Z2-7]{23,}[:;]{0,3}", 23)] {
        let (_, count) = selected_count(pattern);
        assert!(count.contains("count_runs"), "{count}");
        assert!(
            count.contains(&format!("bytes.len()<{minimum}usize")),
            "{count}"
        );
    }
    for pattern in [r"[ab]{2,}", r"[ab]{4,}"] {
        let (_, count) = selected_count(pattern);
        assert!(count.contains("count_runs"), "{count}");
        assert!(!count.contains("ifbytes.len()<"), "{count}");
    }
}

#[test]
fn single_run_byte_fields_inline_only_disjoint_terminators() {
    for pattern in [r"#\w+[;,]", r"!\d+[;:]"] {
        let (_, count) = selected_count(pattern);
        assert!(count.contains("letfield_start="), "{count}");
        assert!(count.contains("decode_char"), "{count}");
        assert!(!count.contains("count_fixed_field_sequence"), "{count}");
    }
    let (_, count) = selected_count(r"#[a-z]+[a;]");
    assert!(!count.contains("letfield_start="), "{count}");
}

#[test]
fn reverse_required_classes_keep_the_short_walk_and_explicit_routes() {
    for pattern in [r"([@#%])(.*?)(?:stop)?$", r"(?s)([!?;])(.*?)(?:end)?\z"] {
        let (_, count) = selected_count(pattern);
        assert!(count.contains("count_with_required_class"), "{count}");
        assert!(count.contains("bytes.len()>=64"), "{count}");
        assert!(count.contains("reverse_count_probe::probe"), "{count}");
        assert!(count.contains("REQUIRED_CLASS.find(bytes,0)"), "{count}");
    }
    for pattern in [
        r".*([@#%])$",
        r"([@#%])?.*?$",
        r"(?m)([@#%]).*?$",
        r"!(.*)$",
        r"(alpha/|beta-)(.+)$",
        r"(?:/|p\.)atom\?.+$",
    ] {
        let tokens = RegexBuilder::new("RecordProof", pattern)
            .build()
            .expect("test fixture must compile or produce the expected match");
        assert!(!compact(&tokens).contains("count_with_required_class"));
    }
    let pattern = r"([@#%])(.*?)(?:stop)?$";
    for builder in [
        RegexBuilder::new("RecordProof", pattern).heuristics(false),
        RegexBuilder::new("RecordProof", pattern).force_backend(PlanBackend::Cps),
        RegexBuilder::new("RecordProof", pattern)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Cps),
        RegexBuilder::new("RecordProof", pattern)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Dfa),
    ] {
        assert!(
            !compact(
                &builder
                    .build()
                    .expect("test fixture must compile or produce the expected match")
            )
            .contains("count_with_required_class")
        );
    }
}

#[test]
fn required_byte_ties_prefer_separators_outside_the_leading_run() {
    for (pattern, byte) in [
        (r"[a-z._]+:[a-z._]+\.[a-z]{2,}", b':'),
        (r"[a-z._]+=[a-z._]+\.[a-z]{3,}", b'='),
    ] {
        let (_, module) = selected_count_module(pattern);
        let body = compact(
            &direct_body(module, "fn", "next_required")
                .expect("test fixture must compile or produce the expected match"),
        );
        assert!(body.contains("ifFIRST&&bytes.len()<64"), "{body}");
        assert!(
            body.contains(&format!(
                "REQUIRED_BYTE:\
                 ::regexity::ByteClass=\
                 ::regexity::ByteClass::new({}u128,0)",
                1u128 << b'.'
            )),
            "{body}"
        );
        assert!(
            body.contains(&format!(
                "REQUIRED_BYTE:\
                 ::regexity::ByteClass=\
                 ::regexity::ByteClass::new({}u128,0)",
                1u128 << byte
            )),
            "{body}"
        );
    }
}

#[test]
fn required_set_operations_use_exact_unicode_lead_scans() {
    for pattern in [r"([\p{P}&&[^:]]+\w)", r"([\p{P}--[;:]]+\w)"] {
        let (_, count) = selected_count(pattern);
        assert!(count.contains("REQUIRED_CLASS_LEADS"), "{count}");
        assert!(!count.contains("letmutrequired_at="), "{count}");
    }
}

#[test]
fn reverse_wildcard_counts_keep_required_prefix_rejection() {
    for pattern in [r"emit(\/\*|\s)(?:[\s\S]+)$", r"dispatch(?:/\*|\s).+$"] {
        let (_, count) = selected_count(pattern);
        assert!(count.contains("reverse_count::is_match(bytes)"), "{count}");
        assert!(count.matches("return0;").count() > 1, "{count}");
        assert!(
            count
                .find("REQUIRED_PAIR_FIRST")
                .expect("test fixture must compile or produce the expected match")
                < count
                    .find("REQUIRED_LITERAL")
                    .expect("test fixture must compile or produce the expected match"),
            "{count}"
        );
    }
}

#[test]
fn uniform_fixed_byte_classes_use_vector_runs_only_for_long_supported_widths() {
    for (pattern, width, adaptive) in [
        (r"[a-d0-3]{23}", 23, false),
        (r"[A-C0-2]{31}", 31, false),
        (r"[A-Z0-9]{32}", 32, false),
        (r"[a-d0-3]{32}", 32, true),
    ] {
        let (_, count) = selected_count(pattern);
        assert!(count.contains("ifbytes.len()<=256"), "{count}");
        if adaptive {
            let short = count
                .split("fncount_runs")
                .next()
                .expect("test fixture must compile or produce the expected match");
            assert!(short.contains("run.find(bytes,at)"), "{count}");
            assert!(!short.contains("remaining"), "{count}");
            assert!(count.contains("remaining-=1"), "{count}");
            assert!(
                count.contains("returncount+count_runs(&bytes[end+1..])"),
                "{count}"
            );
        } else {
            assert!(count.contains("shift_and_count(bytes,"), "{count}");
        }
        assert!(
            count.contains(&format!("find_run(bytes,from,{width})")),
            "{count}"
        );
        assert!(
            count.contains(&format!("count+=(end-start)/{width}")),
            "{count}"
        );
    }
    for pattern in [r"[a-d0-3]{33}", r"[a-d0-3]{23}[x-z]"] {
        let (_, count) = selected_count(pattern);
        assert!(!count.contains("FIXED_RUN"), "{count}");
    }
}

#[test]
fn multifield_counts_keep_short_pairs_and_probe_long_required_literals() {
    let (_, count) = selected_count(r"packet\s+(\d+)/(\d+)\s+layers end");
    assert!(count.contains("ifbytes.len()>=64"), "{count}");
    assert!(count.contains("ifbytes.len()>256"), "{count}");
    assert!(count.contains("bytes.first()!=Some(&112u8)"), "{count}");
    assert!(count.contains("scan_to(haystack,0,&[121u8])"), "{count}");
    assert!(count.contains("scan_to(haystack,0,&[47u8])"), "{count}");
    assert!(
        count.find("scan_to(haystack,0,&[47u8])") < count.find("count_fixed_field_sequence("),
        "{count}"
    );
}

#[test]
fn suffix_original_and_overlap_public_counts_bind_the_full_record_helper() {
    for pattern in [
        r"\{([0-9]+)\}\r\n",
        r"\{([0-9]+)\}\{1\}",
        r"\{([0-9\x{e9}]+)\}\{1\}",
        r"\{\p{Alpha}+\}\r\n",
    ] {
        let (_, count) = selected_count(pattern);
        assert!(
            count.contains("count_suffix_class_fields("),
            "NotSelected: {pattern}: {count}"
        );
        assert!(count.contains("ifbytes.len()<"), "{count}");
        assert!(!count.contains("<MIN_LEN"), "{count}");
        assert!(count.contains("Substring::new_count_prefix("), "{count}");
    }
}

#[test]
fn original_longest_literal_public_count_binds_a_fixed_field_helper() {
    let (_, count) = selected_count(r"\n[ ]* , [ ]*\n");
    assert!(
        count.contains("count_fixed_ascii_field_sequences(")
            || count.contains("count_fixed_field_sequence("),
        "NotSelected: {count}"
    );
}

#[test]
fn general_branch_capture_wrappers_reuse_impossible_pattern_emission() {
    for pattern in [
        r"((q\A))",
        r"(?P<unused>\z[uv])",
        r"(?P<outer>(?P<inner>[xy]+\A))",
    ] {
        let (_, count) = selected_count(pattern);
        assert_eq!(count, "0", "{pattern}");
    }
}

#[test]
fn general_branch_exact_end_literals_use_suffix_rejection() {
    for pattern in [r"foo|oobar\z", r"foobar\z|bar", r"ab|bc\z"] {
        let (_, count) = selected_count(pattern);
        assert!(count.contains(".ends_with("), "{pattern}: {count}");
        assert!(
            count.find(".ends_with(") < count.find("SURVIVING_LITERALS"),
            "{pattern}: {count}"
        );
    }
}

#[test]
fn general_branch_suffix_rejection_requires_exact_nonempty_end_literals() {
    for pattern in [
        r"left|right|lantern(?m:$)",
        r"left|right|(?i:lantern)\z",
        r"left|right|(?:ab)+\z",
        r"left|right|(?:ab)?\z",
    ] {
        let (_, count) = selected_count(pattern);
        assert!(!count.contains(".ends_with("), "{pattern}: {count}");
    }
}

#[test]
fn independent_exact_end_literals_add_matches_without_span_iteration() {
    for pattern in [
        r"(?:b|c)ark|lantern\z",
        r"left|right|(?:xy|zq)\z",
        r"\A_\z|lantern\z|bark",
    ] {
        let (_, count) = selected_count(pattern);
        assert!(count.contains("+usize::from("), "{pattern}: {count}");
    }
}

#[test]
fn overlapping_end_literals_keep_ordered_iteration() {
    for pattern in [
        r"foo|oobar\z",
        r"foobar\z|bar",
        r"ab|bc\z",
        r"foo|(?:foo|x)\z",
    ] {
        let (_, count) = selected_count(pattern);
        assert!(!count.contains("+usize::from("), "{pattern}: {count}");
    }
}

#[test]
fn nested_fixed_terminal_alternatives_use_the_fixed_field_counter() {
    for pattern in [r"uv(7|\d{3})", r"uv(\d{3}|7)", r"uv(?:7|\d{3})\d{2}"] {
        let (_, count) = selected_count(pattern);
        assert!(
            count.contains("count_fixed_field_sequences("),
            "{pattern}: {count}"
        );
    }
}

#[test]
fn nested_variable_terminal_alternatives_keep_greedy_ordering() {
    for pattern in [r"uv(7|\d{1,3})", r"uv(\d+|7)"] {
        let (_, count) = selected_count(pattern);
        assert!(
            !count.contains("count_fixed_field_sequences("),
            "{pattern}: {count}"
        );
    }
}

#[test]
fn captured_medium_literal_alternatives_adapt_to_haystack_length() {
    let pattern = r"(orchard/(amber|birch|cedar|dahlia|elm|fir|ginkgo|hazel|iris))|violet/garden";
    let (_, count) = selected_count(pattern);
    assert!(count.contains("COUNT_LITERALS"), "{pattern}: {count}");
    assert!(count.contains("ifbytes.len()>256{"), "{pattern}: {count}");
    assert!(count.contains("letmutbest_match"), "{pattern}: {count}");
    let backend = PlanBackend::CountKernel(CountKernel::LiteralSet);
    for builder in [
        RegexBuilder::new("RecordProof", pattern).force_backend(backend),
        RegexBuilder::new("RecordProof", pattern)
            .force_operation_backend(RegexOperation::Count, backend),
    ] {
        let (_, module) =
            selected_count_binding(pattern, builder.build().expect("forced literal Count"));
        let count = compact(&direct_body(module, "fn", "count").expect("direct forced Count"));
        assert!(count.contains("COUNT_LITERALS"), "{pattern}: {count}");
        assert!(!count.contains("letmutbest_match"), "{pattern}: {count}");
    }

    let pattern =
        r"(?i)(orchard/(amber|birch|cedar|dahlia|elm|fir|ginkgo|hazel|iris))|violet/garden";
    let (_, count) = selected_count(pattern);
    assert!(count.contains("COUNT_LITERALS"), "{pattern}: {count}");
    assert!(!count.contains("letmutbest_match"), "{pattern}: {count}");
}

#[test]
fn fixed_terminal_alternatives_filter_prefixes_with_their_successor_classes() {
    for pattern in [r"uv(7|\d{3})", r"uv(\d{3}|7)", r"uv(?:7|\d{3})\d{2}"] {
        let (_, count) = selected_count(pattern);
        assert!(count.contains("FIXED_TERMINAL_PROBE"), "{pattern}: {count}");
        assert!(
            count.contains("FIXED_TERMINAL_PREFIX"),
            "{pattern}: {count}"
        );
    }
}

#[test]
fn fixed_terminal_alternatives_reject_short_inputs_before_the_scan_frame() {
    let (_, module) = selected_count_module(r"uv(7|\d{3})");
    let count = compact(&direct_body(module.clone(), "fn", "count").expect("public Count"));
    let guard = count.find("bytes.len()").expect("a short-input guard");
    let scan = count
        .find("count_fixed_terminal_nonempty(bytes)")
        .expect("an out-of-line nonempty scanner");
    assert!(guard < scan, "{count}");
    assert!(
        compact(&module).contains("#[inline(never)]pubfncount_fixed_terminal_nonempty("),
        "{module}"
    );
}

#[test]
fn anchored_zero_run_prefix_checks_precede_required_byte_scans() {
    for pattern in [r"^\s*(go|wait)\s.+(:\d+)", r"^[ab]*(ab|bc)\s.+(:\d+)"] {
        let (_, count) = selected_count(pattern);
        let prefix = count
            .find("anchored_zero_run_matches")
            .expect("necessary zero-run prefix check");
        let required = count.find("contains_byte").expect("required byte guard");
        assert!(prefix < required, "{pattern}: {count}");
    }
}

#[test]
fn anchored_zero_run_prefix_checks_decline_universal_successors() {
    for pattern in [
        r#"^\s*(load|read)[\s\S]*?['"][^'"]*['"]"#,
        r#"^\s*(load|read)(?s:.)*?['"][^'"]*['"]"#,
    ] {
        let (_, count) = selected_count(pattern);
        assert!(
            !count.contains("anchored_zero_run_matches"),
            "{pattern}: {count}"
        );
    }
}

#[test]
fn initial_singletons_add_only_positions_outside_the_counted_class() {
    for pattern in [
        r"[\x00-\x1f\x7f ]|^<",
        r"[ab]|\Ax",
        r"(^λ)|([βγ])",
        r"[^ab]|^a",
    ] {
        let (_, count) = selected_count(pattern);
        assert!(
            count.contains("__initial_class_members::count(bytes)"),
            "{pattern}: {count}"
        );
        assert!(count.contains("bytes.starts_with("), "{pattern}: {count}");
        for forbidden in ["count_spans", "run_forward", "run_from"] {
            assert!(!count.contains(forbidden), "{pattern}: {count}");
        }
    }
    let (_, count) = selected_count(r"[aλ]|^λ");
    assert!(!count.contains("__initial_class_members"), "{count}");
    let (_, count) = selected_count(r"[\x00-\x1f\x7f ]|^<");
    let guard = count.find("SHORT_REQUIRED_CLASS").expect("absence guard");
    let bulk = count
        .find("__initial_class_members::count")
        .expect("bulk counter");
    assert!(guard < bulk, "{count}");
}

#[test]
fn initial_class_counts_preserve_backends_and_reject_noninitial_or_long_branches() {
    let pattern = r"[ab]|^x";
    for builder in [
        RegexBuilder::new("RecordProof", pattern).force_backend(PlanBackend::Cps),
        RegexBuilder::new("RecordProof", pattern)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Cps),
        RegexBuilder::new("RecordProof", pattern).heuristics(false),
        RegexBuilder::new("RecordProof", pattern).bytes(true),
        RegexBuilder::new("RecordProof", r"(?m)[ab]|^x"),
        RegexBuilder::new("RecordProof", r"[ab]|x$"),
        RegexBuilder::new("RecordProof", r"[ab]|^xy"),
        RegexBuilder::new("RecordProof", r"[ab]|^"),
        RegexBuilder::new("RecordProof", pattern)
            .dialect(Dialect::DotNet)
            .right_to_left(true),
    ] {
        let tokens = builder
            .build()
            .expect("test fixture must compile or produce the expected match");
        assert!(!tokens.to_string().contains("__initial_class_members"));
    }
}

#[test]
fn mixed_endpoint_units_count_only_distinct_character_positions() {
    for pattern in [r"^\s|\s$", r"(^[ab])|([βγ]$)", r"^a|a$"] {
        let (_, count) = selected_count(pattern);
        assert!(count.contains("endpoint_first_width"), "{pattern}: {count}");
        assert!(count.contains("prev_char_boundary"), "{pattern}: {count}");
        for forbidden in ["count_spans", "run_forward", "run_from"] {
            assert!(!count.contains(forbidden), "{pattern}: {count}");
        }
    }
}

#[test]
fn beginning_alternatives_use_proven_later_punctuation_anchors() {
    let pattern = r"(?:^|[/:])cache_files[/:](@[^/:]+[/:][^/:]+|[^/:]+)$";
    let (_, count) = selected_count(pattern);
    assert!(count.contains("PREFIX_AFTER_BEGINNING_ANCHOR"), "{count}");
    assert!(
        count.contains("PREFIX_AFTER_BEGINNING.contains(byte)"),
        "{count}"
    );
    assert!(count.contains("anchor_at-"), "{count}");
}

#[test]
fn required_literals_preserve_beginning_or_consumed_prefixes() {
    let pattern = r#"(?:^|\s)--feature-policy=(?:"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'|\S+)"#;
    let (_, module) = selected_count_module(pattern);
    let scan = compact(
        &direct_body(module, "fn", "next_required").expect("Count's required literal scanner"),
    );
    assert!(scan.contains("start==0||bytes.get(start-1)"), "{scan}");
    for unsupported in [
        r#"(?m)(?:^|\s)--feature-policy=(?:"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'|\S+)"#,
        r#"(?:\b|\s)--feature-policy=(?:"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'|\S+)"#,
    ] {
        let (_, module) = selected_count_module(unsupported);
        let scan = compact(&module);
        assert!(!scan.contains("start==0||bytes.get(start-1)"), "{scan}");
    }
}

#[test]
fn required_class_hits_confirm_proven_alternative_prefixes() {
    let pattern = r#"\s+|/\*[\s\S]*?\*/|//[^\n]*(?:\n|$)|load\s*(?:"(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)*')\s*;*"#;
    let (_, count) = selected_count(pattern);
    assert!(
        count.contains("required_alternative_prefix_present"),
        "{count}"
    );
    assert!(count.contains("required_class_leads.find"), "{count}");
    assert!(
        count.contains("count_after_prefix_presence(bytes)"),
        "{count}"
    );
    let (_, module) = selected_count_module(pattern);
    let loop_body = direct_body(module, "fn", "count_after_prefix_presence")
        .expect("prefix preparation is outside the bound Count hot loop");
    assert!(
        compact(&loop_body).contains("count_f_find_end"),
        "{loop_body}"
    );
    assert!(!compact(&loop_body).contains("required_alternative_prefix_present"));
    assert!(count.contains("WHOLE_CLASS_NONMEMBERS"), "{count}");
    for prefix in [r"\s+?", r"\s{1,2}", r"[\sl]+", r"\s+|[\sa]+"] {
        let limited = pattern.replacen(r"\s+", prefix, 1);
        let (_, module) = selected_count_module(&limited);
        assert!(
            !compact(&module).contains("WHOLE_CLASS_NONMEMBERS"),
            "{limited}"
        );
    }
    for builder in [
        RegexBuilder::new("RecordProof", pattern).heuristics(false),
        RegexBuilder::new("RecordProof", pattern).bytes(true),
        RegexBuilder::new("RecordProof", pattern)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Cps),
    ] {
        let tokens = builder
            .build()
            .expect("test fixture must compile or produce the expected match");
        let (_, module) = selected_count_binding(pattern, tokens);
        assert!(
            !compact(&module).contains("required_alternative_prefix_present"),
            "{}",
            compact(&module)
        );
    }
    let (_, module) = selected_count_module(r#"\s+|/\*[\s\S]*?\*/|load\s*"[^"]*"|."#);
    assert!(!compact(&module).contains("required_alternative_prefix_present"));
}

#[test]
fn end_field_chains_probe_suffixes_before_global_prefix_scans() {
    let pattern = r"//[!@]\s*map=([^\s' ]+)\s*$|/\*[!@]\s*map=[^\s*' ]+\s*\*/\s*$";
    let (_, count) = selected_count(pattern);
    let probe = count
        .find("__field_chain_reverse::probe(")
        .expect("bounded suffix probe");
    let prefix = count.find("let_prefix_count_start").expect("prefix scan");
    assert!(probe < prefix, "{pattern}: {count}");
}

#[test]
fn endpoint_counts_preserve_explicit_backends_and_unsupported_modes() {
    let pattern = r"^[ab]|[ab]$";
    for builder in [
        RegexBuilder::new("RecordProof", pattern).force_backend(PlanBackend::Cps),
        RegexBuilder::new("RecordProof", pattern)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Cps),
    ] {
        let (tokens, facts) = builder
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        assert!(matches!(
            facts.plans.count.backend,
            PlanBackend::Cps | PlanBackend::NotGenerated
        ));
        assert!(!tokens.to_string().contains("endpoint_first_width"));
    }
    for builder in [
        RegexBuilder::new("RecordProof", pattern).heuristics(false),
        RegexBuilder::new("RecordProof", pattern).bytes(true),
        RegexBuilder::new("RecordProof", r"(?m)^[ab]|[ab]$"),
        RegexBuilder::new("RecordProof", r"\A[ab]|[ab]\z")
            .dialect(Dialect::DotNet)
            .right_to_left(true),
    ] {
        let tokens = builder
            .build()
            .expect("test fixture must compile or produce the expected match");
        assert!(!tokens.to_string().contains("endpoint_first_width"));
    }
}
