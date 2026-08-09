//! Selected Count bodies, not unused support functions, own these proofs.

use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{CodegenFacts, CountKernel, PlanBackend, RegexBuilder};

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn emitted(builder: RegexBuilder) -> (String, String, CodegenFacts) {
    let (tokens, facts) = builder.build_reporting().expect("valid admission fixture");
    let output = tokens.to_string();
    let Some((_, tail)) = output.rsplit_once("pub fn count") else {
        assert_ne!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(CountKernel::EndAnchored)
        );
        assert_ne!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(CountKernel::Anchored)
        );
        // Cursor-backed Count has no independent generated entry to optimize.
        return (output, String::new(), facts);
    };
    let start = tail.find('{').expect("Count body");
    let mut depth = 0;
    let mut end = None;
    for (at, ch) in tail[start..].char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    end = Some(start + at + 1);
                    break;
                }
            }
            _ => {}
        }
    }
    let body = tail[start..end.expect("balanced generated Count body")].to_owned();
    (output, body, facts)
}

fn rust(pattern: &str) -> RegexBuilder {
    RegexBuilder::new("Heldout", pattern).dialect(Dialect::Rust)
}

#[test]
fn selected_strict_end_count_uses_reverse_existence_at_eoi() {
    for pattern in [
        r" (?P<version>\d+\.\d+\.\d+)\n\z",
        r" (?P<value>\d+:\d+:\d+)!\z",
        r" (?P<value>\d+-\d+-\d+)\r\n\z",
    ] {
        let (output, body, facts) = emitted(rust(pattern));
        assert_eq!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(CountKernel::EndAnchored),
            "{pattern}: {:?}",
            facts.plans.count
        );
        assert!(body.contains("dfa_find_any_start"), "{pattern}: {body}");
        assert!(body.contains("bytes . len () , 0"), "{pattern}: {body}");
        assert!(
            body.contains("DfaOutcome :: Found (_) => true"),
            "{pattern}: {body}"
        );
        assert!(
            body.contains("DfaOutcome :: NoMatch => false"),
            "{pattern}: {body}"
        );
        assert!(
            body.contains("DfaOutcome :: Quit => run_from (bytes , 0) . is_some ()"),
            "{pattern}: {body}"
        );
        assert!(
            !body.contains("find_start") && !body.contains("single_count_f_is_match"),
            "{pattern}: {body}"
        );
        assert!(output.contains("single_count_r_tables"), "{pattern}");
    }
}

#[test]
fn fixed_prefix_selected_boolean_count_omits_global_content_prepass() {
    for pattern in [
        r"\A(notify|report|inspect)",
        r"^(email|phone|address|website)",
        r"^(inline|attach)",
    ] {
        let (_, body, facts) = emitted(rust(pattern));
        assert_eq!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(CountKernel::Anchored),
            "{pattern}: {:?}",
            facts.plans.count
        );
        assert!(
            body.contains("single_count_f_is_match (bytes , 0"),
            "{pattern}: {body}"
        );
        assert!(
            !body.contains("contains_byte")
                && !body.contains("REQUIRED_CLASS")
                && !body.contains("required_at"),
            "{pattern}: {body}"
        );
        assert!(!body.contains("run_from"), "{pattern}: {body}");
    }
}

#[test]
fn nonstrict_dialect_ends_decline_reverse_only_proof() {
    for (pattern, dialect) in [
        (r"(ab)+\Z", Dialect::Pcre),
        (r"(ab)+\Z", Dialect::Java),
        (r"((?:ab)*)\Z", Dialect::Pcre),
        (r"(?m)(ab)+$", Dialect::Rust),
        (r"(?mR)(ab)+$", Dialect::Rust),
    ] {
        let (_, body, _) = emitted(RegexBuilder::new("NonStrict", pattern).dialect(dialect));
        assert!(!body.contains("dfa_find_any_start ("), "{pattern}: {body}");
        if body.contains("dfa_find_any_start_tail") {
            assert!(
                body.contains("at_end") && body.contains("at_cut"),
                "{pattern}: {body}"
            );
        }
    }
}

#[test]
fn nullable_end_declines_single_result_reverse_proof() {
    for pattern in [r"((?:ab)*)\z", r"((?:ab)+|)\z", r"(?s:.*?)\z"] {
        let (_, body, _) = emitted(rust(pattern));
        assert!(!body.contains("dfa_find_any_start"), "{pattern}: {body}");
    }
}

#[test]
fn unsupported_and_disabled_routes_retain_original_recognizer() {
    for builder in [
        rust(r"\A\b\w+![a-z]+\z"),
        rust(r"((?:a|ab)+)!(b|bc)\z").heuristics(false),
        rust(r"\Aproto://host/[^#]*/item/[^#]*").heuristics(false),
    ] {
        let (_, body, _) = emitted(builder);
        assert!(
            !body.contains("dfa_find_any_start") && !body.contains("single_count_f_is_match"),
            "{body}"
        );
    }
}

#[test]
fn supported_unicode_boundaries_keep_the_reverse_quit_recognizer() {
    for pattern in [r"(\b[a-z]+)\z", r"(\w+)\b\z"] {
        let (_, body, facts) = emitted(rust(pattern));
        assert_eq!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(CountKernel::EndAnchored),
            "{pattern}"
        );
        // The reverse recognizer is the runtime walk or its inlined form,
        // and either one answers a quit with the one forward search.
        assert!(
            body.contains("dfa_find_any_start") || body.contains("single_count_exists"),
            "{pattern}: {body}"
        );
        assert!(
            body.contains("DfaOutcome :: Quit => run_from (bytes , 0) . is_some")
                || body.contains("unwrap_or_else (|| run_from (bytes , 0) . is_some ())"),
            "{pattern}: {body}"
        );
        assert_eq!(body.matches("run_from").count(), 1, "{pattern}: {body}");
    }
}

#[test]
fn leading_unbounded_shapes_keep_required_content_guards() {
    for pattern in [r"\Aa*ab!bc", r"\Aa*b*ab!bc", r"\A,*\s*DEV_"] {
        let (_, body, facts) = emitted(rust(pattern));
        assert_eq!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(CountKernel::Anchored),
            "{pattern}: {:?}",
            facts.plans.count
        );
        assert!(
            body.contains("single_count_f_is_match") || body.contains("single_count_f_probe_end"),
            "{pattern}: {body}"
        );
        assert!(
            body.contains("contains_byte")
                || body.contains("find_literal")
                || body.contains("Substring")
                || body.contains("required"),
            "{pattern}: {body}"
        );
    }
}

#[test]
fn pcre_nullable_end_z_route_is_not_a_strict_eoi_proof() {
    let (_, body, facts) =
        emitted(RegexBuilder::new("NullableEndZ", r"((?:ab)*)\Z").dialect(Dialect::Pcre));
    eprintln!(
        "PCRE nullable EndZ: primary={:?}, Find={:?}, Count={:?}, body={body}",
        facts.backends.chosen, facts.plans.find.backend, facts.plans.count.backend
    );
    assert!(!body.contains("dfa_find_any_start"), "{body}");
}
