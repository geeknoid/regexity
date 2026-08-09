//! Attribution through structured emitted items, not dormant probe helpers.

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{BackendDecline, PlanBackend, RegexBuilder};

fn item(stream: TokenStream, kind: &str, name: &str) -> Option<TokenStream> {
    let tokens: Vec<_> = stream.into_iter().collect();
    for (i, token) in tokens.iter().enumerate() {
        if matches!(token, TokenTree::Ident(id) if id == kind)
            && matches!(tokens.get(i + 1), Some(TokenTree::Ident(id)) if id == name)
        {
            for token in &tokens[i + 2..] {
                if let TokenTree::Group(group) = token
                    && group.delimiter() == Delimiter::Brace
                {
                    return Some(group.stream());
                }
            }
        }
    }
    None
}

fn function(stream: TokenStream, name: &str) -> TokenStream {
    item(stream, "fn", name).expect("actual named function must exist")
}

fn module(stream: TokenStream, name: &str) -> TokenStream {
    item(stream, "mod", name).expect("selected named module must exist")
}

fn binding(stream: TokenStream) -> String {
    stream
        .into_iter()
        .find_map(|token| {
            if let TokenTree::Group(group) = token {
                let text = group.stream().to_string();
                if text.starts_with("@ ltr") {
                    assert!(text.contains("__regexity_probe"), "{text}");
                    return Some(text);
                }
            }
            None
        })
        .expect("public impl_regex LTR binding must exist")
}

fn build(
    pattern: &str,
    dialect: Dialect,
    bytes: bool,
    force: bool,
) -> (TokenStream, regexity_macros_impl::CodegenFacts) {
    let builder = RegexBuilder::new("Probe", pattern)
        .dialect(dialect)
        .bytes(bytes);
    let builder = if force {
        builder.force_backend(PlanBackend::Reverse)
    } else {
        builder
    };
    builder
        .build_reporting()
        .expect("admission fixture compiles")
}

fn assert_probe_before_walk(body: &TokenStream, offset: usize) {
    let body = body.to_string();
    let subtraction = body
        .find(&format!("end . checked_sub ({offset} as usize)"))
        .expect("candidate-local checked subtraction must exist");
    let read = body
        .find("let probe_byte = bytes [probe_at]")
        .expect("candidate-local byte read");
    let rejection = body
        .find("return :: core :: option :: Option :: None")
        .expect("reject candidate");
    let walk = ["match ::", "match regexity", "match crate"]
        .into_iter()
        .filter_map(|needle| body.find(needle))
        .min()
        .expect("backward engine invocation");
    assert!(
        subtraction < read && read < rejection && rejection < walk,
        "{body}"
    );
    assert!(
        !body[..walk].contains("candidate_end"),
        "must not OR different candidate ends: {body}"
    );
}

#[test]
fn strict_find_binds_to_a_locally_guarded_reverse_walk() {
    {
        let (pattern, dialect) = (r"([ab]+)(b?)\z", Dialect::Rust);
        let (tokens, facts) = build(pattern, dialect, false, true);
        assert_eq!(facts.backends.chosen, PlanBackend::Reverse, "{pattern}");
        assert!(binding(tokens.clone()).starts_with("@ ltr"), "{pattern}");
        let selected = module(tokens, "__regexity_probe");
        let run = function(selected.clone(), "run_from").to_string();
        assert!(
            run.contains("find_start (bytes , len , from)"),
            "{pattern}: {run}"
        );
        if dialect != Dialect::Rust {
            assert!(
                run.contains("find_start (view , end , from)"),
                "{pattern}: {run}"
            );
        }
        assert_probe_before_walk(&function(selected, "find_start"), 1);
    }
}

#[test]
fn soft_end_forcing_retains_the_forward_ordered_nfa() {
    for (pattern, dialect) in [
        (r"([ab]+)(b?)\Z", Dialect::Pcre),
        (r"([ab]+)(b?)$", Dialect::Java),
    ] {
        let (tokens, facts) = build(pattern, dialect, false, true);
        assert_eq!(facts.backends.chosen, PlanBackend::Nfa, "{pattern}");
        assert!(
            facts.backends.iter().any(|attempt| {
                attempt.backend == PlanBackend::Reverse
                    && matches!(
                        attempt.outcome,
                        Err(BackendDecline::Other(
                            "final-terminator anchors require forward-ordered search"
                        ))
                    )
            }),
            "{pattern}: {:?}",
            facts.backends
        );
        assert!(
            binding(tokens.clone()).starts_with("@ ltr_span"),
            "{pattern}"
        );
        let selected = module(tokens, "__regexity_probe");
        let span = function(selected.clone(), "run_span_from").to_string();
        assert!(
            span.contains("compact_find_span") || span.contains("direct_find_span"),
            "{span}"
        );
        assert!(!span.contains("find_start"), "{span}");
        let captures = function(selected, "run_from").to_string();
        assert!(captures.contains("find_span_captures"), "{captures}");
    }
}

#[test]
fn bounded_frontier_reaches_64_255_and_256_but_not_257() {
    for (width, expected) in [
        (63, Some(64)),
        (254, Some(255)),
        (255, Some(256)),
        (256, None),
    ] {
        let pattern = format!(r"(?s-u:Q.{{{width}}})\z");
        let (tokens, facts) = build(&pattern, Dialect::Rust, true, true);
        assert_eq!(facts.backends.chosen, PlanBackend::Reverse, "{pattern}");
        binding(tokens.clone());
        let selected = module(tokens, "__regexity_probe");
        assert!(
            function(selected.clone(), "run_from")
                .to_string()
                .contains("find_start (bytes , len , from)")
        );
        let walk = function(selected, "find_start");
        if let Some(offset) = expected {
            assert_probe_before_walk(&walk, offset);
            assert!(
                walk.to_string().contains("(81 ..= 81)"),
                "{pattern}: {walk}"
            );
        } else {
            assert!(
                !walk.to_string().contains("probe_byte"),
                "{pattern}: {walk}"
            );
        }
    }
}

#[test]
fn mandatory_set_union_is_not_narrowed_to_one_alternative() {
    let (tokens, facts) = build(r"(?s-u:(?:Q|R).{63})\z", Dialect::Rust, true, true);
    assert_eq!(facts.backends.chosen, PlanBackend::Reverse);
    let walk = function(module(tokens, "__regexity_probe"), "find_start");
    assert_probe_before_walk(&walk, 64);
    assert!(walk.to_string().contains("(81 ..= 82)"), "{walk}");
}

#[test]
fn nullable_and_repeated_frontiers_do_not_invent_distant_proofs() {
    for pattern in [
        r"(?s-u:Q.*)\z",
        r"(?s-u:(?:Q.*)?)\z",
        r"(?s-u:(?:Q?|R?)*)\z",
    ] {
        let (tokens, facts) = build(pattern, Dialect::Rust, true, true);
        assert_eq!(facts.backends.chosen, PlanBackend::Reverse, "{pattern}");
        let walk = function(module(tokens, "__regexity_probe"), "find_start").to_string();
        assert!(!walk.contains("probe_byte"), "{pattern}: {walk}");
    }
}

#[test]
fn automatic_count_binds_its_own_guarded_reverse_module() {
    let (tokens, facts) = build(r"PREFIX.{24}TAIL.{125}\z", Dialect::Rust, true, false);
    assert!(
        binding(tokens.clone()).contains("count"),
        "public binding must route Count"
    );
    let selected = module(tokens, "__regexity_probe");
    let count = function(selected, "count");
    let source = count.to_string();
    assert!(
        source.contains(":: is_match (bytes)"),
        "{:?}: {source}",
        facts.plans.count
    );
    let nested = count.clone().into_iter().collect::<Vec<_>>();
    let name = nested
        .windows(2)
        .find_map(|pair| match (&pair[0], &pair[1]) {
            (TokenTree::Ident(kind), TokenTree::Ident(name)) if kind == "mod" => {
                Some(name.to_string())
            }
            _ => None,
        })
        .expect("Count's actually emitted reverse module");
    let reverse = module(count, &name);
    assert!(
        function(reverse.clone(), "is_match")
            .to_string()
            .contains("find_start (bytes , len , from)")
    );
    assert_probe_before_walk(&function(reverse, "find_start"), 126);
    assert!(
        !source.contains("candidate_end . checked_sub"),
        "no duplicate outer guard without a presence scan: {source}"
    );
}

#[test]
fn selected_content_scan_follows_the_outer_proof_and_calls_a_locally_guarded_walk() {
    let pattern = r"\s*(?P<key>.+?)\s*:\s*(?P<value>[\w.]+)\s*(/\s*(?P<attr>[\w.]+))?\s*(?P<extras>\[.*\])?\s*\z";
    let (tokens, facts) = build(pattern, Dialect::Rust, false, false);
    assert!(
        binding(tokens.clone()).contains("count"),
        "{:?}",
        facts.plans.count
    );
    let count = function(module(tokens, "__regexity_probe"), "count");
    let source = count.to_string();
    let proof = source
        .find("candidate_end . checked_sub")
        .expect("outer proof before presence scan");
    let content = source
        .find("contains_byte")
        .expect("actual required-content scan");
    assert!(proof < content, "{source}");
    let names: Vec<_> = count
        .clone()
        .into_iter()
        .collect::<Vec<_>>()
        .windows(2)
        .filter_map(|pair| match (&pair[0], &pair[1]) {
            (TokenTree::Ident(kind), TokenTree::Ident(name)) if kind == "mod" => {
                Some(name.to_string())
            }
            _ => None,
        })
        .collect();
    assert_eq!(names.len(), 1, "{source}");
    assert!(
        source.contains(&format!("{} :: is_match (bytes)", names[0])),
        "{source}"
    );
    let reverse = module(count, &names[0]);
    assert!(
        function(reverse.clone(), "is_match")
            .to_string()
            .contains("find_start (bytes , len , from)")
    );
    assert_probe_before_walk(&function(reverse, "find_start"), 1);
}

#[test]
fn nullable_soft_end_declines_the_unsafe_single_result_reverse_plan() {
    let (tokens, facts) = build(r"((ab)*)\Z", Dialect::Pcre, false, false);
    assert_ne!(facts.backends.chosen, PlanBackend::Reverse);
    let selected = module(tokens, "__regexity_probe");
    let count = function(selected, "count").to_string();
    assert!(!count.contains("usize :: from"), "{count}");
}
