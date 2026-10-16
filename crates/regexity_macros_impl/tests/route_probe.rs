use proc_macro2::{Delimiter, TokenStream, TokenTree};
use regexity_macros_impl::{PlanBackend, RegexBuilder, RegexOperation, dialect::Dialect};

fn bodies(tokens: TokenStream, name: &str) -> Vec<String> {
    let trees = tokens.into_iter().collect::<Vec<_>>();
    let mut result = Vec::new();
    for (index, tree) in trees.iter().enumerate() {
        if matches!(tree, TokenTree::Ident(word) if word == "fn")
            && matches!(trees.get(index + 1), Some(TokenTree::Ident(word)) if word == name)
        {
            result.push(trees[index + 2..].iter().find_map(|tree| match tree {
                TokenTree::Group(body) if body.delimiter() == Delimiter::Brace =>
                    Some(body.stream().to_string()),
                _ => None,
            }).unwrap());
        }

        if let TokenTree::Group(group) = tree {
            result.extend(bodies(group.stream(), name));
        }
    }
    result
}

#[test]
fn inspect_independent_count_and_forced_dfa() {
    for pattern in [r"((abc|ab[cd]){5})!", r"((\x{3b1}\x{3b2}|\x{3b1}[\x{3b2}\x{3b3}]){4})!"] {
        let (tokens, facts) = RegexBuilder::new("Probe", pattern)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Span)
            .build_reporting().unwrap();
        println!("FORCEDSPAN {pattern} {:?}", facts.plans.count.backend);
        println!("SPANCOUNT {:?}", bodies(tokens, "count"));
    }
    for pattern in [
        r"; {0,2}(?:Ideos |IDEOS )([^;/]{1,50}\s{0,5}|\s{0,5})Build",
        r"(foo|bar)[a-z]+",
    ] {
        let (tokens, facts) = RegexBuilder::new("Probe", pattern).bytes(true).unicode(false)
            .build_reporting().unwrap();
        println!("INDEPENDENT {pattern} count={:?} selection={:?} calibration={:?}",
            facts.plans.count.backend, facts.operations.count().selection,
            facts.operations.count().work.calibration);
        println!("ATTEMPTS {:?}", facts.operations.count().backends.iter().collect::<Vec<_>>());
        println!("COUNT {:?}", bodies(tokens, "count"));
    }
    let (tokens, _) = RegexBuilder::new("Probe", r"(a(b)*c?z)")
        .force_operation_backend(RegexOperation::Count, PlanBackend::Dfa)
        .build_reporting().unwrap();
    for name in ["count", "count_run_span_from", "count_f_find_end", "run_from"] {
        println!("FORCED {name} {:?}", bodies(tokens.clone(), name));
    }
}

#[test]
fn inspect_public_routes() {
    for pattern in [
        r"[0-9]{4}[a-z]{2}", r"[0-9]{4}[A-Z]{2}", r"[0-9]{4}(bar)\1", r"[0-9]{4}bar", r"[0-9]{4,}[^0-9](bar)\1",
        r"(?m)^", r#"[^ -~]|[&"]"#, r"^[0-9]|[^a-zA-Z0-9$_]", r"(?:^|, )",
        r"(?:alpha|bravo|charlie)", r"(?i)(?:foo-bar|baz-bar|qux-bar)",
        r"(?s:.*?)needle", r".*?needle",
        r"((abc|ab[cd]){5})!", r"((\x{3b1}\x{3b2}|\x{3b1}[\x{3b2}\x{3b3}]){4})!",
        r"(a(b){1,3}c?z)", r"(a(?:b?c?)z)|(a(?:d?e?)y)",
        r"(a(?:b?c?)z|a(?:d?e?)y)", r"(a(?:b?c?)z){1,3}",
        r"(a(b)?z)?", r"(a(b)?z)*", r"(a|ab)", r"(ab|a)",
        r"(?:foo)?bar[0-9]+", r"(\w)\1",
    ] {
        let (tokens, facts) = RegexBuilder::new("Probe", pattern)
            .dialect(Dialect::Pcre).build_reporting().unwrap();
        println!("ROUTE {pattern} primary={:?} strategy={:?} count={:?} calibration={:?} selection={:?}",
            facts.backends.chosen, facts.strategy, facts.plans.count.backend,
            facts.operations.count().work.calibration, facts.operations.count().selection);
        println!("MEMBER {}", tokens.to_string().contains("MEMBER"));
        println!("COUNT {:?}", bodies(tokens.clone(), "count"));
        if pattern == r".*?needle" {
            println!("RUN {:?}", bodies(tokens.clone(), "run_from"));
        }
        println!("SCAN {:?}", bodies(tokens, "next_start"));
    }
}
