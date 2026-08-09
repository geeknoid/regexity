//! Attribute real compiler routing separately from runtime semantic parity.

use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{PlanBackend, RegexBuilder};

fn emitted(pattern: &str, backend: PlanBackend) -> String {
    let (tokens, facts) = RegexBuilder::new("HeldoutCandidate", pattern)
        .force_backend(PlanBackend::OnePass)
        .build_reporting()
        .expect("heldout candidate pattern compiles");
    assert_eq!(facts.plans.captures.backend, backend, "{pattern}");
    tokens.to_string()
}

#[test]
fn ascii_multi_character_candidate_admits_ascii_substring_helper() {
    let source = emitted(r"(?i)(abC(z)?)", PlanBackend::Cps);
    assert!(source.contains("CiSubstring"), "{source}");
}

#[test]
fn unicode_orbit_pair_is_not_an_unguarded_ascii_only_search() {
    let source = emitted(r"(?i)(sk(z)?)", PlanBackend::Cps);
    assert!(source.contains("CiSubstring"), "{source}");
    assert!(source.contains("FoldedPrefilter"), "{source}");
    assert!(source.contains("contains_folded_ascii_lead"), "{source}");
}

#[test]
fn single_character_unicode_orbits_decline_ascii_substring_route() {
    for pattern in [r"(?i)(k(a)?)", r"(?i)(s(a)?)"] {
        let source = emitted(pattern, PlanBackend::Dfa);
        assert!(!source.contains("CiSubstring"), "{pattern}: {source}");
        assert!(source.contains("find_byte_set"), "{pattern}: {source}");
    }
}

#[test]
fn non_ascii_literal_declines_ascii_substring_route() {
    let source = emitted(r"(?i)(\x{3c3}(z)?)", PlanBackend::Cps);
    assert!(!source.contains("CiSubstring"), "{source}");
}

#[test]
fn exact_folded_literals_are_proven_onepass_not_advisory_fallbacks() {
    for pattern in [r"(?i)(q)", r"(?i)(qv)", r"(?i)(k)", r"(?i)(s)"] {
        let (tokens, facts) = RegexBuilder::new("HeldoutExact", pattern)
            .dialect(Dialect::Rust)
            .force_backend(PlanBackend::OnePass)
            .build_reporting()
            .expect("exact folded literal compiles");
        assert_eq!(
            facts.plans.captures.backend,
            PlanBackend::OnePass,
            "{pattern}"
        );
        let source = tokens.to_string();
        assert!(source.contains("impl_regex ! (@"), "{pattern}: {source}");
        assert!(
            source.contains("let mut caps : Caps"),
            "{pattern}: {source}"
        );
        assert!(
            source.contains("Some ((start , end , caps))"),
            "{pattern}: {source}"
        );
        if matches!(pattern, r"(?i)(q)" | r"(?i)(qv)") {
            assert!(source.contains("CiSubstring"), "{source}");
        } else {
            assert!(!source.contains("CiSubstring"), "{pattern}: {source}");
            assert!(source.contains("find_byte_set"), "{pattern}: {source}");
        }
    }
}
