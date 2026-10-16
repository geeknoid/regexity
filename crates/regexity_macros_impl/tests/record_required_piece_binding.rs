//! Resolve the generated public Count binding before inspecting its direct body.

use regexity_macros_impl::RegexBuilder;
use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::proc_macro2::{Delimiter, TokenStream, TokenTree};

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

fn selected_count(pattern: &str) -> (String, String) {
    let tokens = RegexBuilder::new("RecordProof", pattern)
        .build()
        .expect("Record fixture compiles");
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
                    "ltr_operations_count" | "ltr_span_memo" | "ltr_memo"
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
    let count = direct_body(body, "fn", "count").expect("bound module has direct count");
    println!("public RecordProof @{route} -> {module}::count: {count}");
    (route.clone(), compact(&count))
}

#[test]
fn original_public_count_rejects_absence_before_initializing_expensive_finder() {
    let (route, count) = selected_count(r" (=>|eq|in|as|\|\||[<>/+]) ");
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
fn heldout_branch_subsets_and_equivalent_class_spelling_have_bound_guards() {
    for pattern in [
        r" (eq|[<>]{1,3}) ",
        r" ([><]{1,3}|eq) ",
        r" ([+/<>]|\|\||as|in|eq|=>) ",
        r" (=>|as|[+/<>\x7c]{1,2}) ",
    ] {
        let (_, count) = selected_count(pattern);
        assert!(count.contains("FIXED_FIELD_REQUIRED"), "{pattern}: {count}");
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
fn suffix_original_and_overlap_public_counts_bind_the_full_record_helper() {
    for pattern in [
        r"\{([0-9]+)\}\r\n",
        r"\{([0-9]+)\}\{1\}",
        r"\{([0-9\x{e9}]+)\}\{1\}",
    ] {
        let (_, count) = selected_count(pattern);
        assert!(
            count.contains("count_suffix_class_fields("),
            "NotSelected: {pattern}: {count}"
        );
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
