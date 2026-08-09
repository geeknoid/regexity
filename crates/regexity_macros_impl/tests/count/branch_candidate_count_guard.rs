//! Candidate-only rejection is sound only with the actual candidate scan wired.

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use regexity::_private::helpers::{AlternationCandidates, BranchNeedle};
use regexity_macros_impl::{
    PlanBackend, RegexBuilder, RegexOperation, SearchStrategy, dialect::Dialect,
};

#[path = "../support/selected_count.rs"]
mod selected_count;
#[macro_use]
#[path = "../../../regexity/tests/support/branch_count_guard_fixture.rs"]
mod fixture;

macro_rules! pattern_constant {
    ($pattern:literal) => {
        const HELDOUT: &str = $pattern;
    };
}
with_branch_count_guard_fixture!(pattern_constant);

fn function(tokens: TokenStream, name: &str) -> Option<TokenStream> {
    let items = tokens.into_iter().collect::<Vec<_>>();
    for (index, pair) in items.windows(2).enumerate() {
        if matches!(&pair[0], TokenTree::Ident(word) if word == "fn")
            && matches!(&pair[1], TokenTree::Ident(word) if word == name)
        {
            return items[index + 2..].iter().find_map(|token| match token {
                TokenTree::Group(body) if body.delimiter() == Delimiter::Brace => {
                    Some(body.stream())
                }
                _ => None,
            });
        }
    }
    items.into_iter().find_map(|token| match token {
        TokenTree::Group(group) => function(group.stream(), name),
        _ => None,
    })
}

fn selected(pattern: &str) -> (TokenStream, String) {
    let (tokens, facts) = RegexBuilder::new("CandidateGuard", pattern)
        .dialect(Dialect::Rust)
        .bytes(true)
        .unicode(false)
        .build_reporting()
        .expect("candidate fixture compiles");
    assert_eq!(
        facts.strategy,
        SearchStrategy::BranchCandidates,
        "{pattern}"
    );
    let body = selected_count::body(tokens.clone(), "CandidateGuard");
    assert!(body.contains("count_spans"), "{body}");
    assert!(body.contains("run_forward"), "{body}");
    assert!(body.contains("next_start ()"), "{body}");
    assert!(!body.contains("first_prefix_start"), "{body}");
    assert!(!body.contains("REQUIRED_LITERAL"), "{body}");
    let next = function(tokens.clone(), "next_start")
        .expect("the actual Count next_start function")
        .to_string();
    assert!(next.contains("AlternationCandidates :: new"), "{next}");
    assert!(next.contains(". find (bytes , start)"), "{next}");
    assert_ne!(facts.plans.count.backend, PlanBackend::NotGenerated);
    (tokens, body)
}

#[test]
fn original_hot_16_and_32_bind_the_candidate_only_cps_count() {
    let source =
        include_str!("../../../regexity_benches/benches/alternation_candidate_attribution.rs");
    let patterns = source
        .lines()
        .filter_map(|line| line.trim().strip_prefix("r\"")?.strip_suffix('"'))
        .take(2)
        .collect::<Vec<_>>();
    assert_eq!(patterns.len(), 2);
    for (pattern, width) in patterns.into_iter().zip([16, 32]) {
        assert_eq!(pattern.split('|').count(), width);
        selected(pattern);
    }
}

#[test]
fn heldout_names_still_bind_candidate_only_count_and_full_validation() {
    let (tokens, _) = selected(HELDOUT);
    let source = tokens.to_string();
    assert!(
        source.contains("1024"),
        "bounded original branch must remain"
    );
    assert!(
        source.contains("NCAPS"),
        "original CPS validator must remain"
    );
    assert!(function(tokens, "run_from").is_some());
}

#[expect(
    clippy::panic,
    reason = "a missing or invalid test witness must fail explicitly"
)]
#[test]
fn independent_required_byte_survives_the_literal_cover_removal() {
    let pattern = HELDOUT
        .split('|')
        .map(|branch| format!("{branch}@[0-9]"))
        .collect::<Vec<_>>()
        .join("|");
    let (_, body) = selected(&pattern);
    // The guard is either the plain byte test or the stronger pair test that
    // first scans for the same required byte.
    let guard = [
        "contains_byte (bytes , 0 , 64u8)",
        "scan_to (haystack , 0 , & [64u8])",
    ]
    .iter()
    .find_map(|guard| body.find(guard))
    .unwrap_or_else(|| panic!("independent guard: {body}"));
    assert!(
        guard < body.find("count_spans").expect("candidate search"),
        "{body}"
    );
}

#[derive(Debug)]
struct Descriptor {
    needle: Vec<u8>,
    lead: u32,
    folded: bool,
    word_start: bool,
    back: Vec<(u8, u8)>,
}

fn number(token: &TokenTree) -> u32 {
    token
        .to_string()
        .trim_end_matches("u32")
        .trim_end_matches("u8")
        .parse()
        .expect("generated unsigned descriptor integer")
}

fn descriptors(tokens: TokenStream, output: &mut Vec<Descriptor>) {
    let items = tokens.into_iter().collect::<Vec<_>>();
    for pair in items.windows(2) {
        if matches!(&pair[0], TokenTree::Ident(name) if name == "BranchNeedle")
            && let TokenTree::Group(group) = &pair[1]
        {
            let fields = group.stream().into_iter().collect::<Vec<_>>();
            let field = |name: &str| {
                fields
                    .windows(3)
                    .find(|row| matches!(&row[0], TokenTree::Ident(key) if key == name))
                    .expect("generated descriptor field")[2]
                    .clone()
            };
            let literal = field("needle").to_string();
            let needle = literal
                .strip_prefix("b\"")
                .and_then(|text| text.strip_suffix('"'))
                .expect("ASCII byte-string needle");
            assert!(!needle.contains('\\'), "fixture needs no escape decoder");
            let back = fields
                .iter()
                .find_map(|token| match token {
                    TokenTree::Group(group) if group.delimiter() == Delimiter::Bracket => Some(
                        group
                            .stream()
                            .into_iter()
                            .filter_map(|token| match token {
                                TokenTree::Group(range) => {
                                    let values = range.stream().into_iter().collect::<Vec<_>>();
                                    Some((
                                        u8::try_from(number(&values[0])).expect("byte range"),
                                        u8::try_from(number(&values[2])).expect("byte range"),
                                    ))
                                }
                                _ => None,
                            })
                            .collect(),
                    ),
                    _ => None,
                })
                .expect("generated backward range array");
            output.push(Descriptor {
                needle: needle.as_bytes().to_vec(),
                lead: number(&field("lead")),
                folded: field("ignore_case").to_string() == "true",
                word_start: field("word_start").to_string() == "true",
                back,
            });
        }
    }
    for token in items {
        if let TokenTree::Group(group) = token {
            descriptors(group.stream(), output);
        }
    }
}

#[test]
fn actual_emitted_needles_are_a_necessary_condition_at_every_start() {
    let (tokens, _) = selected(HELDOUT);
    let next = function(tokens, "next_start").expect("bound candidate function");
    let mut owned = Vec::new();
    descriptors(next, &mut owned);
    assert_eq!(owned.len(), 16, "every branch needs a witness");
    let needles = owned
        .iter()
        .map(|entry| BranchNeedle {
            needle: &entry.needle,
            lead: entry.lead,
            ignore_case: entry.folded,
            word_start: entry.word_start,
            back: &entry.back,
        })
        .collect::<Vec<_>>();
    let machine = AlternationCandidates::new(&needles);
    let reference = regex::bytes::Regex::new(HELDOUT).expect("reference");
    // Exhaust every short word over a collision-heavy alphabet, then embed each
    // branch witness at SIMD boundaries and enumerate every possible restart.
    let mut haystacks = vec![Vec::new()];
    for _ in 0..4 {
        let previous = haystacks.clone();
        for prefix in previous {
            for byte in b"!Qq0-" {
                let mut word = prefix.clone();
                word.push(*byte);
                haystacks.push(word);
            }
        }
    }
    let witnesses = [
        "quartzAZ",
        "ravenAZ",
        "sableAZ",
        "TULIPAZ",
        "umberAZ",
        "vividAZ",
        "WHORLAZ",
        "xenonAZ",
        "!Q",
        "!R",
        "!S",
        "!T",
        "ABCDEFGHIJKLMNOPQRST-OPAL",
        "12-plum",
        "1234567-reed",
        "12-silt",
    ];
    for witness in witnesses {
        for padding in [0, 1, 15, 16, 17, 31, 32, 63, 64, 65] {
            let mut hay = vec![0xff; padding];
            hay.extend_from_slice(witness.as_bytes());
            hay.extend_from_slice(b"!Qquartzaz!T");
            haystacks.push(hay);
        }
    }
    for hay in haystacks {
        for from in 0..=hay.len() + 1 {
            let expected = reference.find_at(&hay, from).map(|found| found.start());
            let candidate = machine.find(&hay, from);
            if let Some(start) = expected {
                assert!(
                    candidate.is_some_and(|candidate| from <= candidate && candidate <= start),
                    "candidate skipped a real match: {hay:?}, from={from}, expected={start}, got={candidate:?}"
                );
            }
            // Repeated rejection must eventually offer the real start, not only
            // some earlier false positive.
            let mut restart = from;
            let mut reached_match = expected.is_none();
            while let Some(candidate) = machine.find(&hay, restart) {
                assert!(candidate >= restart && candidate <= hay.len());
                if let Some(start) = expected {
                    assert!(candidate <= start);
                    if candidate == start {
                        reached_match = true;
                        break;
                    }
                }
                restart = candidate + 1;
            }
            assert!(
                reached_match,
                "candidate stream lost {expected:?} in {hay:?}"
            );
        }
    }
}

#[test]
fn punctuation_prefix_override_keeps_the_required_literal_rejection_guard() {
    let (tokens, _) = RegexBuilder::new(
        "PrefixOverrideGuard",
        r"!([a-z]{1,8}quartz|[0-9]{1,8}raven)",
    )
    .dialect(Dialect::Rust)
    .force_operation_backend(RegexOperation::Count, PlanBackend::Cps)
    .build_reporting()
    .expect("bounded punctuation-prefix control");
    let body = selected_count::body(tokens, "PrefixOverrideGuard");
    assert!(body.contains("first_prefix_start"), "{body}");
    assert!(body.contains("REQUIRED_LITERAL"), "{body}");
    assert!(body.contains("find_byte_set"), "{body}");
    assert!(body.contains("run_forward"), "{body}");
}

#[test]
fn nullable_and_unfiltered_controls_do_not_claim_candidate_only_count() {
    for pattern in [format!("{HELDOUT}|z*"), format!("(?:{HELDOUT})?")] {
        let (tokens, facts) = RegexBuilder::new("NullableGuard", pattern)
            .dialect(Dialect::Rust)
            .bytes(true)
            .unicode(false)
            .build_reporting()
            .expect("nullable control");
        assert_ne!(facts.strategy, SearchStrategy::BranchCandidates);
        assert!(!tokens.to_string().contains("AlternationCandidates :: new"));
    }
    let (tokens, facts) = RegexBuilder::new("UnfilteredGuard", HELDOUT)
        .dialect(Dialect::Rust)
        .heuristics(false)
        .build_reporting()
        .expect("unfiltered control");
    assert_eq!(facts.strategy, SearchStrategy::Disabled);
    assert!(!tokens.to_string().contains("AlternationCandidates :: new"));
}
