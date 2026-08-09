//! Admission checks complement the independent native public-API contracts.

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use regexity_macros_impl::{PlanBackend, RegexBuilder, dialect::Dialect};

fn functions(tokens: TokenStream, output: &mut Vec<(String, String)>) {
    let items = tokens.into_iter().collect::<Vec<_>>();
    for (index, pair) in items.windows(2).enumerate() {
        if matches!(&pair[0], TokenTree::Ident(word) if word == "fn")
            && let TokenTree::Ident(name) = &pair[1]
            && let Some(body) = items[index + 2..].iter().find_map(|token| match token {
                TokenTree::Group(body) if body.delimiter() == Delimiter::Brace => Some(body),
                _ => None,
            })
        {
            output.push((name.to_string(), body.stream().to_string()));
        }
    }
    for token in items {
        if let TokenTree::Group(group) = token {
            functions(group.stream(), output);
        }
    }
}

fn emitted(pattern: &str, bytes: bool) -> Vec<(String, String)> {
    let (tokens, facts) = RegexBuilder::new("BoundedWindowRoute", pattern)
        .dialect(Dialect::Rust)
        .bytes(bytes)
        .force_backend(PlanBackend::Cps)
        .build_reporting()
        .expect("route fixture compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Cps);
    assert!(!facts.operations.find().dispatch.banded);
    let mut result = Vec::new();
    functions(tokens, &mut result);
    result
}

#[test]
fn wide_byte_alternation_admission_preserves_primary_cps_and_explicit_controls() {
    let pattern = r"(?i:(alpha))[A-Z]{2}|bravo[A-Z]{2}|charlie[A-Z]{2}|delta[A-Z]{2}|echo[A-Z]{2}|foxtrot[A-Z]{2}|golf[A-Z]{2}|hotel[A-Z]{2}|~A|~B|~C|~D|([A-Z]{3,8})-(?i:finish)|([0-9]{2,6})-stop|([0-9]{2,6})-stamp|([0-9]{2,6})-stall";
    for dialect in [Dialect::Rust, Dialect::DotNet] {
        let report = admission(pattern, dialect, true, true);
        assert_primary_count_binding(&report);
        assert_eq!(
            report.facts.strategy,
            regexity_macros_impl::SearchStrategy::BranchCandidates
        );
        assert!(report.source.contains("AlternationCandidates :: new"));
        assert!(
            report
                .functions
                .iter()
                .any(|(name, body)| { name == "run_from" && body.contains("run_forward") })
        );
        for (heuristics, bytes) in [(false, true), (true, false)] {
            let report = admission(pattern, dialect, heuristics, bytes);
            assert_primary_count_binding(&report);
            assert!(!report.source.contains("AlternationCandidates :: new"));
        }
        for declined in [
            format!("{pattern}|a*"),
            format!("{pattern}|[a-z]{{2}}"),
            "alpha[A-Z]{2}|bravo[A-Z]{2}".to_owned(),
        ] {
            let report = admission(&declined, dialect, true, true);
            assert_primary_count_binding(&report);
            assert!(!report.source.contains("AlternationCandidates :: new"));
        }
    }
}

#[test]
fn failed_boundary_starts_scan_boundary_windows_only_after_primary_cps_rejection() {
    for pattern in [r"([^/]{1,4})\b", r"([^/,]{2,6})\b"] {
        let report = admission(pattern, Dialect::Rust, true, false);
        assert_primary_count_binding(&report);
        let entry = report
            .functions
            .iter()
            .find(|(name, _)| name == "run_from")
            .expect("primary CPS entry");
        assert!(entry.1.contains("run_forward_skip_run"), "{}", entry.1);
        assert!(entry.1.contains("REJECTED_STARTS"), "{}", entry.1);
        assert!(entry.1.contains("RangeScanner :: new"), "{}", entry.1);
        assert!(!entry.1.contains("run_end"), "{}", entry.1);
        assert!(entry.1.contains("prev_char_boundary"), "{}", entry.1);
    }
    for (pattern, bytes, heuristics) in [
        (r"([^/]{1,4})\b", false, false),
        (r"([^/]{1,4})\b", true, true),
        (r"([^/]{0,4})\b", false, true),
        (r"([^/]+)\b", false, true),
        (r"([a-z]{1,4})\b", false, true),
        (r"([^/]{1,4})\B", false, true),
        (r"!([^/]{1,4})\b", false, true),
        (r"([^/]{1,4}?)\b", false, true),
        (r"([^/]{1,4})\z", false, true),
    ] {
        let report = admission(pattern, Dialect::Rust, heuristics, bytes);
        assert!(!report.source.contains("REJECTED_STARTS"), "{pattern}");
    }
    for dialect in [Dialect::Go, Dialect::Python, Dialect::Pcre] {
        let report = admission(r"([^/]{1,4})\b", dialect, true, false);
        assert!(!report.source.contains("REJECTED_STARTS"), "{dialect:?}");
    }
}

#[test]
fn forced_cps_end_windows_use_ascii_width_without_changing_the_verifier() {
    let functions = emitted(r"([^/]{1,4})\z", false);
    let entry = functions
        .iter()
        .find(|(name, _)| name == "run_from")
        .expect("primary CPS entry");
    assert!(entry.1.contains("is_ascii"), "{}", entry.1);
    assert!(entry.1.contains("run_forward"), "{}", entry.1);
    assert!(entry.1.contains("0xC0"), "{}", entry.1);
    for (pattern, bytes) in [
        (r"([^/]{1,4})\z", true),
        (r"([a-z]{1,4})\z", false),
        (r"([^/]{1,4})", false),
        (r"([^/]+)\z", false),
    ] {
        assert!(
            emitted(pattern, bytes)
                .iter()
                .filter(|(name, _)| name == "run_from")
                .all(|(_, body)| !body.contains("is_ascii")),
            "{pattern}/{bytes}"
        );
    }
    let disabled = admission(r"([^/]{1,4})\z", Dialect::Rust, false, false);
    assert!(
        disabled
            .functions
            .iter()
            .filter(|(name, _)| name == "run_from")
            .all(|(_, body)| !body.contains("is_ascii"))
    );
}

#[test]
fn required_ascii_suffix_guards_precede_bounded_unicode_scans() {
    for pattern in [
        "!([^/]{0,4})X",
        "!([^/]{1,4})X",
        "!([^/]{0,50})X",
        "!([^/]{1,50})X",
    ] {
        let functions = emitted(pattern, false);
        let guards = functions
            .iter()
            .filter(|(_, body)| body.contains("let candidate_floor"))
            .collect::<Vec<_>>();
        assert!(!guards.is_empty(), "{pattern}: candidate path disabled");
        for (name, body) in guards {
            assert!(name.contains("vloop"), "{name}");
            let guard = body.find("let candidate_floor").expect("guard");
            let scan = body.find("let scan_end").expect("native bounded scan");
            assert!(guard < scan, "{pattern}: rejection must precede scan");
            assert!(body.contains("candidate_floor >= candidate_limit"));
            assert!(body.contains("saturating_mul (4usize)"));
            assert!(body.contains("saturating_add (1)"));
            assert!(body.contains("scan_to"));
        }
    }
}

#[test]
fn ineligible_routes_keep_their_distinct_native_lowerings() {
    for (pattern, bytes) in [
        ("!([^/]{0,4}?)X", false),
        ("!([^/]{1,4})\\z", false),
        ("!([^/]{1,4})\\b", false),
        ("!([^/]{1,4})X", true),
        ("!([a-z]{1,4})X", false),
        ("!([^/]+)X", false),
    ] {
        assert!(
            emitted(pattern, bytes)
                .iter()
                .all(|(_, body)| !body.contains("let candidate_floor")),
            "{pattern}/{bytes}: ineligible guard emitted"
        );
    }
}

#[test]
fn ascii_cap_keeps_unicode_scalar_fallback_and_full_haystack_continuations() {
    let functions = emitted("!([^/]{1,50})X", false);
    let capped = functions
        .iter()
        .filter(|(name, body)| name.contains("vloop") && body.contains("is_ascii"))
        .collect::<Vec<_>>();
    assert!(!capped.is_empty(), "ASCII cap path disabled");
    for (_, body) in capped {
        assert!(body.contains("scan_end - pos <= 50"));
        assert!(body.contains("pos + 50"));
        assert!(body.contains("let mut c = 0usize"));
        assert!(body.contains("(bytes , caps , p)"));
    }
}

struct Admission {
    facts: regexity_macros_impl::CodegenFacts,
    functions: Vec<(String, String)>,
    source: String,
}

fn admission(pattern: &str, dialect: Dialect, heuristics: bool, bytes: bool) -> Admission {
    let (tokens, facts) = RegexBuilder::new("BoundedAdmissionProbe", pattern)
        .dialect(dialect)
        .heuristics(heuristics)
        .bytes(bytes)
        .force_backend(PlanBackend::Cps)
        .build_reporting()
        .expect("admission fixture compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Cps, "{pattern}");
    assert!(!facts.operations.find().dispatch.banded);
    let source = tokens.to_string();
    let mut result = Vec::new();
    functions(tokens, &mut result);
    Admission {
        facts,
        functions: result,
        source,
    }
}

fn assert_primary_count_binding(report: &Admission) {
    assert_eq!(report.facts.plans.count.backend, PlanBackend::NotGenerated);
    // @ltr binds Count to count_matches(..., primary::run_from), not a second
    // backend. Pin that public binding rather than inventing a CountCps plan.
    assert!(report.source.contains(
        "impl_regex ! (@ ltr BoundedAdmissionProbe , __regexity_boundedadmissionprobe ,"
    ));
}

fn has_bounded_recovery(functions: &[(String, String)]) -> bool {
    functions.iter().any(|(name, body)| {
        name == "next_start"
            && body.contains("let floor")
            && body.contains("literal_at . saturating_sub")
    })
}

#[test]
fn forced_cps_bounded_prefix_admission_keeps_the_real_cps_verifier() {
    for (pattern, dialect) in [
        ("([a-z]{0,4})X", Dialect::Rust),
        ("([a-z]{1,4})X", Dialect::Rust),
        ("([a-z]{0,1})X", Dialect::Rust),
        ("([a-z]{0,50})XYZ", Dialect::Rust),
        ("([a-z]{1,50})XYZ", Dialect::Rust),
        ("([a-z]{0,4}?)X", Dialect::Rust),
        ("(?<prefix>[a-z]{0,4})XYX", Dialect::Rust),
        ("(a{0,4})XYZ", Dialect::Rust),
        ("([a-z]{0,4}+)X", Dialect::Pcre),
    ] {
        for bytes in [false, true] {
            let report = admission(pattern, dialect, true, bytes);
            assert_primary_count_binding(&report);
            assert_eq!(
                report.facts.strategy,
                regexity_macros_impl::SearchStrategy::ReverseInner { precheck: false },
                "{pattern}/{bytes}"
            );
            assert!(
                has_bounded_recovery(&report.functions),
                "{pattern}/{bytes}: bounded candidate path is disabled"
            );
            assert!(
                report
                    .functions
                    .iter()
                    .any(|(_, body)| body.contains("run_forward")),
                "{pattern}: unchanged full verifier must remain"
            );
        }
    }
}

#[test]
fn overlapping_unicode_prefix_admission_keeps_primary_cps_and_drops_repeated_guards() {
    for pattern in [r"([^/]{1,4})X", r"([^/]{1,50})X", r"([^,/]{0,50})X"] {
        let report = admission(pattern, Dialect::Rust, true, false);
        assert_primary_count_binding(&report);
        assert!(report.functions.iter().any(|(name, body)| {
            name == "next_start" && body.contains("literal_at") && body.contains("find_byte_set")
        }));
        assert!(
            report
                .functions
                .iter()
                .all(|(_, body)| !body.contains("candidate_floor")),
            "{pattern}: suffix presence is checked twice"
        );
        assert!(
            report
                .functions
                .iter()
                .any(|(name, body)| { name == "run_from" && body.contains("run_forward") })
        );
    }
}

#[test]
fn bounded_ascii_markers_keep_dense_rejection_fallback_and_primary_cps() {
    for pattern in ["([a-z]{1,4})X", "([a-z]{1,50})X"] {
        for bytes in [false, true] {
            let report = admission(pattern, Dialect::Rust, true, bytes);
            assert_primary_count_binding(&report);
            let body = &report
                .functions
                .iter()
                .find(|(name, _)| name == "next_start")
                .expect("bounded start admission")
                .1;
            let probe = body.find("find_byte_set").expect("direct marker probe");
            let fallback = body.find("find_pair").expect("dense rejection fallback");
            assert!(probe < fallback, "{pattern}/{bytes}: {body}");
            assert!(body.contains("marker_misses < 4"), "{body}");
            assert!(body.contains("marker_misses += 1"), "{body}");
            assert!(has_bounded_recovery(&report.functions));
        }
    }
}

#[test]
fn unbounded_ascii_marker_admission_keeps_primary_cps_and_explicit_controls() {
    for bytes in [false, true] {
        let report = admission("([a-z]+)X", Dialect::Rust, true, bytes);
        assert_primary_count_binding(&report);
        let body = &report
            .functions
            .iter()
            .find(|(name, _)| name == "next_start")
            .expect("unbounded start admission")
            .1;
        assert!(body.contains("for offset in 0 .. 2"), "{body}");
        assert!(body.contains("find_byte_set"), "{body}");
        assert!(body.contains("while pos > at"), "{body}");
        assert!(
            report
                .functions
                .iter()
                .any(|(name, body)| { name == "run_from" && body.contains("run_forward") })
        );
        for (pattern, heuristics) in [
            ("([a-z]+)X", false),
            ("([a-z]*)X", true),
            ("([a-z]+)x", true),
            ("([^/]+)X", true),
            ("([a-z]+?)X", true),
            ("([a-z]+)XY", true),
        ] {
            assert!(
                admission(pattern, Dialect::Rust, heuristics, bytes)
                    .functions
                    .iter()
                    .all(|(_, body)| !body.contains("for offset in 0 .. 2")),
                "{pattern}/{heuristics}/{bytes}"
            );
        }
    }
}

#[test]
fn explicit_heuristics_false_remains_an_unfiltered_cps_control() {
    for pattern in [
        "([a-z]{0,4})X",
        "([a-z]{1,50})XYZ",
        "(a{0,4})XYZ",
        "([^/]{1,50})X",
        "([^,/]{0,50})X",
    ] {
        let report = admission(pattern, Dialect::Rust, false, false);
        assert_primary_count_binding(&report);
        assert_eq!(
            report.facts.strategy,
            regexity_macros_impl::SearchStrategy::Disabled
        );
        assert!(!has_bounded_recovery(&report.functions), "{pattern}");
        let starts = report
            .functions
            .iter()
            .filter(|(name, _)| name == "next_start")
            .collect::<Vec<_>>();
        assert!(!starts.is_empty());
        assert!(
            starts.iter().all(|(_, body)| !body.contains("literal_at")),
            "{pattern}: explicit unfiltered control acquired a literal scanner"
        );
    }
}

#[test]
fn bounded_prefix_admission_declines_unsupported_roots_without_disabling_cps() {
    for (pattern, dialect) in [
        ("([a-zX]{0,4})X", Dialect::Rust),
        (r"([a\u{e9}]{0,4})X", Dialect::Rust),
        ("(?i:([a-z]{0,4})X)", Dialect::Rust),
        ("^([a-z]{0,4})X", Dialect::Rust),
        (r"([a-z]{0,4})X\b", Dialect::Rust),
        ("([a-z]{0,4})X(?=Q)", Dialect::Pcre),
        (r"\G([a-z]{0,4})X", Dialect::Pcre),
        ("([a-z]+)X", Dialect::Rust),
        ("([a-z]{0,0})X", Dialect::Rust),
    ] {
        let report = admission(pattern, dialect, true, false);
        assert!(
            !has_bounded_recovery(&report.functions),
            "{pattern}: unsupported bounded admission"
        );
    }
}
