#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::panic,
    clippy::unwrap_used,
    reason = "benchmark harness"
)]

//! Attribute public Count implementations before changing capture tracking.

use std::env;
use std::hint;

use regexity::{Regex, regex};
use regexity_macros_impl::{PlanBackend, RegexBuilder, RegexOperation};
use std::iter;

struct Case {
    name: &'static str,
    pattern: &'static str,
    sample: &'static str,
    selected: fn(&str) -> usize,
    nfa: fn(&str) -> usize,
    cps: fn(&str) -> usize,
}

macro_rules! triplet {
    ($case:ident, $selected:ident, $nfa:ident, $cps:ident, $name:literal, $pattern:literal, $sample:literal $(, $option:ident = $value:ident)*) => {
        regex!($selected, $pattern $(, $option = $value)*);
        regex!($nfa, $pattern, force_backend = Nfa $(, $option = $value)*);
        regex!($cps, $pattern, force_backend = Cps $(, $option = $value)*);
        const $case: Case = Case {
            name: $name,
            pattern: $pattern,
            sample: $sample,
            selected: |text| $selected.count(text),
            nfa: |text| $nfa.count(text),
            cps: |text| $cps.count(text),
        };
    };
}

triplet!(
    USER_AGENT,
    UserAgentSelected,
    UserAgentNfa,
    UserAgentCps,
    "user-agent",
    r"; {0,2}HP ([^/]{1,50})(?: Build|\) AppleWebKit)",
    "; HP DeskJet Build"
);
triplet!(
    LAZY,
    LazySelected,
    LazyNfa,
    LazyCps,
    "lazy-capture",
    r"(a+?)b",
    "aaab"
);
triplet!(
    COMPACT,
    CompactSelected,
    CompactNfa,
    CompactCps,
    "compact-capture",
    r"(a(?:b?c?d?e?f?g?h?i?))z",
    "abcdefghiz"
);
triplet!(
    NULLABLE,
    NullableSelected,
    NullableNfa,
    NullableCps,
    "nullable-capture",
    r"(a?)",
    "a"
);

const CASES: &[Case] = &[USER_AGENT, LAZY, COMPACT, NULLABLE];

triplet!(
    SCAN_SHORT,
    ScanShortSelected,
    ScanShortNfa,
    ScanShortCps,
    "scanner-short",
    r"; {0,2}HP ([^/]{1,4})(?: Build|\) AppleWebKit)",
    "; HP abc Build"
);
triplet!(
    SCAN_NULLABLE,
    ScanNullableSelected,
    ScanNullableNfa,
    ScanNullableCps,
    "scanner-nullable",
    r"; {0,2}HP ([^/]{0,50})(?: Build|\) AppleWebKit)",
    "; HP DeskJet Build"
);
triplet!(
    SCAN_POSITIVE,
    ScanPositiveSelected,
    ScanPositiveNfa,
    ScanPositiveCps,
    "scanner-positive",
    r"; {0,2}HP ([a-zA-Z\x{e9}\x{1f603}]{1,50})(?: Build|\) AppleWebKit)",
    "; HP DeskJet Build"
);
const SCANNER_CASES: &[Case] = &[USER_AGENT, SCAN_SHORT, SCAN_NULLABLE, SCAN_POSITIVE];
const SCANNER_REJECTION_REGIMES: &[&str] = &[
    "prefix-only",
    "suffix-only",
    "failed-candidates",
    "long-decoys",
    "mixed-decoys",
];

regex!(
    UserAgentCountCps,
    r"; {0,2}HP ([^/]{1,50})(?: Build|\) AppleWebKit)",
    force_operation = CountCps
);
regex!(
    ScanShortCountCps,
    r"; {0,2}HP ([^/]{1,4})(?: Build|\) AppleWebKit)",
    force_operation = CountCps
);
regex!(
    ScanNullableCountCps,
    r"; {0,2}HP ([^/]{0,50})(?: Build|\) AppleWebKit)",
    force_operation = CountCps
);
regex!(
    ScanPositiveCountCps,
    r"; {0,2}HP ([a-zA-Z\x{e9}\x{1f603}]{1,50})(?: Build|\) AppleWebKit)",
    force_operation = CountCps
);
regex!(
    PipePrefixCountCps,
    r"\| {0,2}HP ([^/]{1,50})(?: Build|\) AppleWebKit)",
    force_operation = CountCps
);
regex!(
    FoldedPrefixCountCps,
    r"(?i)! {0,2}HP ([^/]{1,4})(?: Build|\) AppleWebKit)",
    force_operation = CountCps
);
regex!(
    FoldedPrefixBytesCountCps,
    r"(?i)! {0,2}HP ([^/]{1,4})(?: Build|\) AppleWebKit)",
    bytes,
    force_operation = CountCps
);

fn count_cps_function(case: &Case) -> fn(&str) -> usize {
    match case.name {
        "user-agent" => |text| UserAgentCountCps.count(text),
        "scanner-short" => |text| ScanShortCountCps.count(text),
        "scanner-nullable" => |text| ScanNullableCountCps.count(text),
        "scanner-positive" => |text| ScanPositiveCountCps.count(text),
        other => panic!("independent CPS Count is not available for {other}"),
    }
}

fn count_function(case: &Case, variant: &str) -> fn(&str) -> usize {
    match variant {
        "selected" => case.selected,
        "nfa" => case.nfa,
        "cps" | "requested-cps" => case.cps,
        "count-cps" => count_cps_function(case),
        other => panic!("unknown generated Count implementation {other}"),
    }
}

triplet!(
    FLOOR_ASSIGNMENT,
    FloorAssignmentSelected,
    FloorAssignmentNfa,
    FloorAssignmentCps,
    "floor-assignment",
    r#"(\w+)=(?:"([^"]+)"|(\S+))END"#,
    "name=valueEND",
    dialect = Rust
);
triplet!(
    FLOOR_SEPARATOR,
    FloorSeparatorSelected,
    FloorSeparatorNfa,
    FloorSeparatorCps,
    "floor-separator",
    r"(?:(\w+)[:=](\w+))END",
    "name:valueEND",
    dialect = Rust
);
const FLOOR_CASES: &[Case] = &[FLOOR_ASSIGNMENT, FLOOR_SEPARATOR];

triplet!(
    FLOOR_FIXED,
    FloorFixedSelected,
    FloorFixedNfa,
    FloorFixedCps,
    "floor-fixed",
    r"\A(?:(a.)|(.a)){4,8}b\z",
    "aaaaaaaab",
    dialect = Rust
);
triplet!(
    FLOOR_PARTITION,
    FloorPartitionSelected,
    FloorPartitionNfa,
    FloorPartitionCps,
    "floor-partition",
    r"\A((?:ab|ba|bc|cb|cd|dc|de|ed){20,60})z\z",
    "ababababababababababababababababababababz",
    dialect = Rust
);
const UNBANDED_CASES: &[Case] = &[FLOOR_FIXED, FLOOR_PARTITION];

fn case(name: &str) -> &'static Case {
    CASES
        .iter()
        .chain(FLOOR_CASES)
        .chain(UNBANDED_CASES)
        .chain(SCANNER_CASES)
        .find(|case| case.name == name)
        .unwrap_or_else(|| panic!("unknown Count attribution case {name}"))
}

fn builder(case: &Case, variant: &str) -> RegexBuilder {
    let builder = RegexBuilder::new("CountAttribution", case.pattern);
    let builder = if case.name.starts_with("floor-") {
        builder.dialect(regexity_macros_impl::dialect::Dialect::Rust)
    } else {
        builder
    };
    match variant {
        "selected" => builder,
        "nfa" => builder.force_backend(PlanBackend::Nfa),
        "cps" | "requested-cps" => builder.force_backend(PlanBackend::Cps),
        "count-cps" => builder.force_operation_backend(RegexOperation::Count, PlanBackend::Cps),
        other => panic!("unknown generated variant {other}"),
    }
}

fn repeat_sample(sample: &str, len: usize) -> String {
    let mut text = String::with_capacity(len);
    while text.len() + sample.len() <= len {
        text.push_str(sample);
        if text.len() < len {
            text.push('~');
        }
    }
    text.extend(iter::repeat_n('~', len - text.len()));
    text
}

fn rejection_sample(case: &Case, regime: &str) -> String {
    assert!(
        SCANNER_CASES
            .iter()
            .any(|scanner| scanner.name == case.name),
        "scanner rejection regimes do not apply to {}",
        case.name
    );
    match regime {
        "prefix-only" => ";".to_owned(),
        "suffix-only" => " Build".to_owned(),
        "failed-candidates" => "; HP / Build".to_owned(),
        "long-decoys" => format!("; HP {} Build", "A".repeat(64)),
        "mixed-decoys" => format!("; HP / Build~{}~; HP {} Build", case.sample, "A".repeat(64)),
        other => panic!("unknown scanner rejection regime {other}"),
    }
}

fn materialize(case: &Case, len: usize, regime: &str) -> String {
    if SCANNER_REJECTION_REGIMES.contains(&regime) {
        return repeat_sample(&rejection_sample(case, regime), len);
    }
    if regime == "unicode-dense" {
        let sample = case.sample.replace("DeskJet", "\u{e9}\u{1f603}");
        let sample = sample.replace("abc", "\u{e9}");
        return repeat_sample(&sample, len);
    }
    if regime == "unicode" {
        let mut text = "\u{e9}".repeat(len / 2);
        if text.len() < len {
            text.push('~');
        }
        return text;
    }
    let mut text = "~".repeat(len);
    match regime {
        "background" => {}
        "sparse" => {
            if case.sample.len() <= len {
                let at = (len - case.sample.len()) / 2;
                text.replace_range(at..at + case.sample.len(), case.sample);
            }
        }
        "dense" => {
            let mut at = 0;
            while at + case.sample.len() <= len {
                text.replace_range(at..at + case.sample.len(), case.sample);
                at += case.sample.len() + 1;
            }
        }
        other => panic!("unknown Count input regime {other}"),
    }
    text
}

#[expect(
    clippy::allow_attributes,
    reason = "external native harnesses include this module"
)]
#[allow(
    dead_code,
    reason = "used by external native attribution harnesses, not this benchmark"
)]
pub(crate) fn native_input(name: &str, len: usize, regime: &str) -> (String, &'static str) {
    let case = case(name);
    (materialize(case, len, regime), case.pattern)
}

#[expect(
    clippy::allow_attributes,
    reason = "external native harnesses include this module"
)]
#[allow(
    dead_code,
    reason = "used by external native attribution harnesses, not this benchmark"
)]
pub(crate) fn native_function(name: &str, variant: &str) -> fn(&str) -> usize {
    count_function(case(name), variant)
}

#[expect(
    clippy::allow_attributes,
    reason = "external native harnesses include this module"
)]
#[allow(
    dead_code,
    reason = "used by external native attribution harnesses, not this benchmark"
)]
pub(crate) fn native_plan(name: &str, variant: &str) -> Result<String, String> {
    builder(case(name), variant)
        .build_reporting()
        .map(|(tokens, facts)| {
            format!(
                "source_bytes={} primary={:?} count={:?} facts={facts:?}",
                tokens.to_string().len(),
                facts.backends.chosen,
                facts.operations.count().backends.chosen
            )
        })
        .map_err(|error| error.to_string())
}

// A unique, non-inlined benchmark symbol lets Callgrind exclude compilation
// and randomized process startup without adding runtime client requests.
#[unsafe(export_name = "regexity_bench_count_measure_boundary")]
#[inline(never)]
fn count_measure_boundary(
    case: &Case,
    text: &str,
    variant: &str,
    reference: Option<&regex::Regex>,
    empty: bool,
) -> usize {
    if empty {
        return 0;
    }
    let text = hint::black_box(text);
    match variant {
        "selected" => (case.selected)(text),
        "nfa" => (case.nfa)(text),
        "cps" | "requested-cps" => (case.cps)(text),
        "regex" => reference.unwrap().find_iter(text).count(),
        other => panic!("unknown Count implementation {other}"),
    }
}

#[unsafe(export_name = "regexity_bench_count_cps_measure_boundary")]
#[inline(never)]
fn count_cps_measure_boundary(count: fn(&str) -> usize, text: &str, empty: bool) -> usize {
    if empty {
        return 0;
    }
    count(hint::black_box(text))
}

#[expect(
    clippy::too_many_lines,
    reason = "the benchmark selector keeps its complete workload matrix together"
)]
fn profile_main() {
    let args = env::args().skip(1).collect::<Vec<_>>();
    if args.first().is_some_and(|arg| arg == "--prefix-check") {
        let decoys = format!("{}! hp \u{e9}\u{1f603} build", "!".repeat(257));
        let samples = [
            "",
            "|",
            "!",
            "|| HP model Build",
            "| HP a Build| HP b) AppleWebKit",
            "\u{1f603}| HP \u{e9}\u{1f603} Build",
            "| HP a/b Build| HP \u{20ac}) AppleWebKit",
            "!! HP abc Build",
            "! hp ABC build! HP \u{20ac}) APPLEWEBKIT",
            "! HP abcde Build",
            "! HP a/b Build! hp b build",
            "\u{1f603}! hp \u{e9}\u{1f603} build",
            &decoys,
        ];
        let pipe = regex::Regex::new(PipePrefixCountCps.as_str()).unwrap();
        let folded = regex::Regex::new(FoldedPrefixCountCps.as_str()).unwrap();
        for text in samples {
            assert_eq!(
                PipePrefixCountCps.count(text),
                pipe.find_iter(text).count(),
                "pipe/{text:?}"
            );
            assert_eq!(
                FoldedPrefixCountCps.count(text),
                folded.find_iter(text).count(),
                "folded/{text:?}"
            );
        }
        let reference =
            regex::bytes::Regex::new(r"(?i-u:! {0,2}HP ([^/]{1,4})(?: Build|\) AppleWebKit))")
                .unwrap();
        for bytes in [
            b"".as_slice(),
            b"!",
            b"!! hp \xff\x80\xfe build! HP \x80) APPLEWEBKIT",
            b"! HP a/b Build! hp \xfe build",
            b"\xff\x80! hp \xfe build",
        ] {
            assert_eq!(
                FoldedPrefixBytesCountCps.count(bytes),
                reference.find_iter(bytes).count(),
                "{bytes:?}"
            );
        }
        for (pattern, bytes) in [
            (PipePrefixCountCps.as_str(), false),
            (FoldedPrefixCountCps.as_str(), false),
            (FoldedPrefixBytesCountCps.as_str(), true),
        ] {
            let (tokens, facts) = RegexBuilder::new("PrefixScreen", pattern)
                .bytes(bytes)
                .force_operation_backend(RegexOperation::Count, PlanBackend::Cps)
                .build_reporting()
                .unwrap();
            assert_eq!(facts.operations.count().backends.chosen, PlanBackend::Cps);
            let source = tokens.to_string();
            let count = source.rsplit_once("pub fn count").unwrap().1;
            assert!(count.contains("find_byte_set (bytes , start"));
            assert!(count.contains("start <= first_prefix_start"));
            assert!(!count.contains("next_start"));
        }
        println!("31 bounded punctuation/folding/invalid-UTF8 prefix Count screens passed");
        return;
    }
    let cases = match args.get(1).map(String::as_str) {
        Some("--floor") => FLOOR_CASES,
        Some("--unbanded") => UNBANDED_CASES,
        Some(
            "--scanner"
            | "--scanner-alternatives"
            | "--scanner-normalized"
            | "--scanner-rejections",
        ) => SCANNER_CASES,
        _ => CASES,
    };
    if args.first().is_some_and(|arg| arg == "--sample-check") {
        for case in cases {
            let expected = regex::Regex::new(case.pattern)
                .unwrap()
                .find_iter(case.sample)
                .count();
            assert!(expected > 0, "{} sample must match", case.name);
            for count in [case.selected, case.nfa, case.cps] {
                assert_eq!(count(case.sample), expected, "{} sample", case.name);
            }
            if SCANNER_CASES
                .iter()
                .any(|scanner| scanner.name == case.name)
            {
                assert_eq!(
                    count_cps_function(case)(case.sample),
                    expected,
                    "{} sample",
                    case.name
                );
            }
        }
        return;
    }
    if args.first().is_some_and(|arg| arg == "--profile-symbol") {
        if args.get(1).is_some_and(|arg| arg == "count-cps")
            || args.iter().skip(1).any(|arg| arg == "--pointer")
        {
            println!("regexity_bench_count_cps_measure_boundary");
        } else {
            println!("regexity_bench_count_measure_boundary");
        }
        return;
    }
    if args.first().is_some_and(|arg| arg == "--cases") {
        for case in cases {
            println!("{}", case.name);
        }
        return;
    }
    if args.first().is_some_and(|arg| arg == "--codegen") {
        println!("{}", builder(case(&args[1]), &args[2]).build().unwrap());
        return;
    }
    if args.first().is_some_and(|arg| arg == "--plans") {
        println!(
            "family\tvariant\tprimary\tcount\tcomplexity\tcalibration\tsource_bytes\twork\tprimary_dispatch\tforcing\tcandidate\trequired"
        );
        let variants = if args.get(1).is_some_and(|arg| arg == "--unbanded") {
            &["selected", "nfa", "requested-cps"][..]
        } else if args.get(1).is_some_and(|arg| {
            matches!(
                arg.as_str(),
                "--scanner-alternatives" | "--scanner-normalized" | "--scanner-rejections"
            )
        }) {
            &["selected", "nfa", "cps", "count-cps"][..]
        } else {
            &["selected", "nfa", "cps"][..]
        };
        for case in cases {
            for &variant in variants {
                let (tokens, facts) = builder(case, variant).build_reporting().unwrap();
                if variant == "count-cps" {
                    let selected = builder(case, "selected").codegen_facts().unwrap();
                    assert_eq!(
                        facts.backends.chosen, selected.backends.chosen,
                        "{} Count forcing must not replace the primary",
                        case.name
                    );
                    assert_eq!(
                        facts.operations.count().backends.chosen,
                        PlanBackend::Cps,
                        "{} independent CPS Count forcing failed",
                        case.name
                    );
                } else if variant != "selected" {
                    let expected = if variant == "nfa" || variant == "requested-cps" {
                        PlanBackend::Nfa
                    } else {
                        PlanBackend::Cps
                    };
                    assert_eq!(
                        facts.backends.chosen, expected,
                        "{}/{} forcing failed: {:?}",
                        case.name, variant, facts.backends
                    );
                } else if case.name.starts_with("floor-") {
                    assert_eq!(
                        facts.backends.chosen,
                        PlanBackend::Nfa,
                        "{} must exercise the selected Pike safety floor",
                        case.name
                    );
                    let dispatch = facts.operations.find().dispatch;
                    if case.name == "floor-assignment" || case.name == "floor-separator" {
                        assert!(dispatch.banded, "{} must exercise both bands", case.name);
                        assert_eq!(
                            dispatch.thresholds().collect::<Vec<_>>(),
                            [4_096],
                            "{} fixtures must straddle the measured boundary",
                            case.name
                        );
                    } else {
                        assert!(
                            !dispatch.banded,
                            "{} must exercise an unconditional floor",
                            case.name
                        );
                    }
                }
                let count = facts.operations.count();
                let forcing = if variant == "requested-cps" {
                    let attempt = facts
                        .backends
                        .iter()
                        .find(|attempt| attempt.backend == PlanBackend::Cps)
                        .expect("the safety floor records its declined CPS attempt");
                    assert!(
                        attempt.outcome.is_err(),
                        "{} CPS must be declined",
                        case.name
                    );
                    format!("Cps->Nfa: {:?}", attempt.outcome)
                } else {
                    "selected or accepted forcing".to_owned()
                };
                let attempt = count
                    .backends
                    .iter()
                    .find(|attempt| attempt.backend == count.backends.chosen)
                    .expect("chosen Count backend has a portfolio record");
                println!(
                    "{}\t{variant}\t{:?}\t{:?}\t{:?}\t{:?}\t{}\t{:?}\t{:?}\t{forcing}\t{:?}\t{:?}",
                    case.name,
                    facts.backends.chosen,
                    count.backends.chosen,
                    attempt.complexity,
                    count.work.calibration,
                    tokens.to_string().len(),
                    count.work,
                    facts.operations.find().dispatch,
                    facts.plans.count.candidate,
                    facts.plans.count.required,
                );
            }
        }
        return;
    }
    let case = case(args.first().expect("missing family"));
    let len = args[1]
        .parse::<usize>()
        .expect("Count input length is an integer");
    let regime = &args[2];
    let variant = &args[3];
    let text = materialize(case, len, regime);
    let check = args.get(4).is_some_and(|arg| arg == "--check");
    let reference = (variant == "regex" || check).then(|| regex::Regex::new(case.pattern).unwrap());
    if check {
        let reference = reference.as_ref().unwrap();
        let expected = reference.find_iter(&text).count();
        if SCANNER_REJECTION_REGIMES.contains(&regime.as_str()) {
            let sample = rejection_sample(case, regime);
            let expected_records = if regime == "mixed-decoys" {
                len / (sample.len() + 1) + usize::from(len % (sample.len() + 1) == sample.len())
            } else {
                0
            };
            assert_eq!(
                expected, expected_records,
                "{}/{regime}/{len}: malformed rejection fixture",
                case.name
            );
        }
        for (name, count) in [
            ("selected", case.selected),
            ("nfa", case.nfa),
            ("cps", case.cps),
        ] {
            assert_eq!(
                count(&text),
                expected,
                "{}/{name}/{len}/{regime}",
                case.name
            );
            assert_eq!(
                count_cps_measure_boundary(count_function(case, name), &text, false),
                expected,
                "{}/{name}/pointer/{len}/{regime}",
                case.name
            );
        }
        if SCANNER_CASES
            .iter()
            .any(|scanner| scanner.name == case.name)
        {
            assert_eq!(
                count_cps_function(case)(&text),
                expected,
                "{}/count-cps/{len}/{regime}",
                case.name
            );
        }
        return;
    }
    let empty = args.iter().skip(4).any(|arg| arg == "--empty");
    let pointer = args.iter().skip(4).any(|arg| arg == "--pointer");
    let got = if pointer || variant == "count-cps" {
        count_cps_measure_boundary(count_function(case, variant), &text, empty)
    } else {
        count_measure_boundary(case, &text, variant, reference.as_ref(), empty)
    };
    println!("{}\t{len}\t{regime}\t{variant}\t{got}", case.name);
}

#[cfg(test)]
mod tests {
    #[test]
    fn backgrounds_and_sample_inputs_preserve_requested_byte_lengths() {
        for case in super::CASES
            .iter()
            .chain(super::FLOOR_CASES)
            .chain(super::UNBANDED_CASES)
            .chain(super::SCANNER_CASES)
        {
            for regime in ["background", "sparse", "dense", "unicode", "unicode-dense"] {
                for len in [0, 1, 2, 3, 256, 257, 4_097] {
                    assert_eq!(super::materialize(case, len, regime).len(), len);
                }
            }
        }
        let case = super::case("lazy-capture");
        assert_eq!(super::materialize(case, 10, "sparse"), "~~~aaab~~~");
        assert_eq!(super::materialize(case, 10, "dense"), "aaab~aaab~");
        assert_eq!(super::materialize(case, 3, "unicode"), "\u{e9}~");
    }

    #[test]
    fn structural_scanner_inputs_have_real_unicode_matches_and_count_parity() {
        for case in super::SCANNER_CASES {
            let reference = regex::Regex::new(case.pattern).unwrap();
            for regime in ["background", "sparse", "dense", "unicode", "unicode-dense"] {
                for len in [256, 257] {
                    let text = super::materialize(case, len, regime);
                    let expected = reference.find_iter(&text).count();
                    if regime == "unicode-dense" {
                        assert!(!text.is_ascii());
                        assert!(expected > 0, "{}", case.name);
                    }
                    for count in [case.selected, case.nfa, case.cps] {
                        assert_eq!(count(&text), expected, "{}/{regime}/{len}", case.name);
                    }
                    assert_eq!(
                        super::count_cps_function(case)(&text),
                        expected,
                        "{}/count-cps/{regime}/{len}",
                        case.name
                    );
                }
            }
        }
    }

    #[test]
    fn scanner_rejections_separate_discovery_guards_and_failed_validation() {
        for case in super::SCANNER_CASES {
            let reference = regex::Regex::new(case.pattern).unwrap();
            for &regime in super::SCANNER_REJECTION_REGIMES {
                let sample = super::rejection_sample(case, regime);
                for len in [0, 1, sample.len() - 1, sample.len(), 256, 257] {
                    let text = super::materialize(case, len, regime);
                    assert_eq!(text.len(), len, "{}/{regime}/{len}", case.name);
                    let expected = if regime == "mixed-decoys" {
                        len / (sample.len() + 1)
                            + usize::from(len % (sample.len() + 1) == sample.len())
                    } else {
                        0
                    };
                    assert_eq!(
                        reference.find_iter(&text).count(),
                        expected,
                        "{}/{regime}/{len}",
                        case.name
                    );
                    for variant in ["selected", "nfa", "cps", "count-cps"] {
                        assert_eq!(
                            super::count_cps_measure_boundary(
                                super::count_function(case, variant),
                                &text,
                                false
                            ),
                            expected,
                            "{}/{regime}/{len}/{variant}",
                            case.name
                        );
                    }
                    if len >= sample.len() {
                        assert_eq!(text.contains(';'), regime != "suffix-only");
                        assert_eq!(text.contains(" Build"), regime != "prefix-only");
                    }
                }
            }
        }
    }
}

include!("support/attribution_benchmark.rs");

struct AttributionInput {
    run: fn(&str) -> usize,
    reference: Option<regex::Regex>,
    text: String,
}
fn prepare_attribution(
    name: &str,
    length: usize,
    regime: &str,
    variant: &str,
    portable: bool,
) -> AttributionInput {
    let case = case(name);
    let reference = portable
        .then(|| regex::Regex::new(case.pattern).expect("competitive Pike count pattern compiles"));
    let input = AttributionInput {
        run: count_function(case, variant),
        reference,
        text: materialize(case, length, regime),
    };
    if input.reference.is_some() {
        assert_eq!(
            run_attribution(&input),
            run_attribution_competitive(&input),
            "{name}: competitive Pike count disagrees"
        );
    }
    input
}
fn run_attribution(input: &AttributionInput) -> usize {
    (input.run)(hint::black_box(&input.text))
}
fn run_attribution_competitive(input: &AttributionInput) -> usize {
    input
        .reference
        .as_ref()
        .expect("Rust Pike count case has a competitive matcher")
        .find_iter(hint::black_box(&input.text))
        .count()
}

paired_attribution_benchmarks!("pike_count_attribution", "count", AttributionInput, prepare_attribution, run_attribution, run_attribution_competitive;
    user_agent_selected_background_256, user_agent_selected_background_256_competitive => (0; "user-agent", 256usize, "background", "selected", true);
    user_agent_nfa_background_256, user_agent_nfa_background_256_competitive => (1; "user-agent", 256usize, "background", "nfa", true);
    user_agent_cps_background_256, user_agent_cps_background_256_competitive => (2; "user-agent", 256usize, "background", "cps", true);
    user_agent_count_cps_background_256, user_agent_count_cps_background_256_competitive => (3; "user-agent", 256usize, "background", "count-cps", true);
    user_agent_selected_sparse_256, user_agent_selected_sparse_256_competitive => (4; "user-agent", 256usize, "sparse", "selected", true);
    user_agent_nfa_sparse_256, user_agent_nfa_sparse_256_competitive => (5; "user-agent", 256usize, "sparse", "nfa", true);
    user_agent_cps_sparse_256, user_agent_cps_sparse_256_competitive => (6; "user-agent", 256usize, "sparse", "cps", true);
    user_agent_count_cps_sparse_256, user_agent_count_cps_sparse_256_competitive => (7; "user-agent", 256usize, "sparse", "count-cps", true);
    user_agent_selected_dense_256, user_agent_selected_dense_256_competitive => (8; "user-agent", 256usize, "dense", "selected", true);
    user_agent_nfa_dense_256, user_agent_nfa_dense_256_competitive => (9; "user-agent", 256usize, "dense", "nfa", true);
    user_agent_cps_dense_256, user_agent_cps_dense_256_competitive => (10; "user-agent", 256usize, "dense", "cps", true);
    user_agent_count_cps_dense_256, user_agent_count_cps_dense_256_competitive => (11; "user-agent", 256usize, "dense", "count-cps", true);
    user_agent_selected_unicode_256, user_agent_selected_unicode_256_competitive => (12; "user-agent", 256usize, "unicode", "selected", true);
    user_agent_nfa_unicode_256, user_agent_nfa_unicode_256_competitive => (13; "user-agent", 256usize, "unicode", "nfa", true);
    user_agent_cps_unicode_256, user_agent_cps_unicode_256_competitive => (14; "user-agent", 256usize, "unicode", "cps", true);
    user_agent_count_cps_unicode_256, user_agent_count_cps_unicode_256_competitive => (15; "user-agent", 256usize, "unicode", "count-cps", true);
    user_agent_selected_unicode_dense_256, user_agent_selected_unicode_dense_256_competitive => (16; "user-agent", 256usize, "unicode-dense", "selected", true);
    user_agent_nfa_unicode_dense_256, user_agent_nfa_unicode_dense_256_competitive => (17; "user-agent", 256usize, "unicode-dense", "nfa", true);
    user_agent_cps_unicode_dense_256, user_agent_cps_unicode_dense_256_competitive => (18; "user-agent", 256usize, "unicode-dense", "cps", true);
    user_agent_count_cps_unicode_dense_256, user_agent_count_cps_unicode_dense_256_competitive => (19; "user-agent", 256usize, "unicode-dense", "count-cps", true);
    user_agent_selected_prefix_only_256, user_agent_selected_prefix_only_256_competitive => (20; "user-agent", 256usize, "prefix-only", "selected", true);
    user_agent_nfa_prefix_only_256, user_agent_nfa_prefix_only_256_competitive => (21; "user-agent", 256usize, "prefix-only", "nfa", true);
    user_agent_cps_prefix_only_256, user_agent_cps_prefix_only_256_competitive => (22; "user-agent", 256usize, "prefix-only", "cps", true);
    user_agent_count_cps_prefix_only_256, user_agent_count_cps_prefix_only_256_competitive => (23; "user-agent", 256usize, "prefix-only", "count-cps", true);
    user_agent_selected_suffix_only_256, user_agent_selected_suffix_only_256_competitive => (24; "user-agent", 256usize, "suffix-only", "selected", true);
    user_agent_nfa_suffix_only_256, user_agent_nfa_suffix_only_256_competitive => (25; "user-agent", 256usize, "suffix-only", "nfa", true);
    user_agent_cps_suffix_only_256, user_agent_cps_suffix_only_256_competitive => (26; "user-agent", 256usize, "suffix-only", "cps", true);
    user_agent_count_cps_suffix_only_256, user_agent_count_cps_suffix_only_256_competitive => (27; "user-agent", 256usize, "suffix-only", "count-cps", true);
    user_agent_selected_failed_candidates_256, user_agent_selected_failed_candidates_256_competitive => (28; "user-agent", 256usize, "failed-candidates", "selected", true);
    user_agent_nfa_failed_candidates_256, user_agent_nfa_failed_candidates_256_competitive => (29; "user-agent", 256usize, "failed-candidates", "nfa", true);
    user_agent_cps_failed_candidates_256, user_agent_cps_failed_candidates_256_competitive => (30; "user-agent", 256usize, "failed-candidates", "cps", true);
    user_agent_count_cps_failed_candidates_256, user_agent_count_cps_failed_candidates_256_competitive => (31; "user-agent", 256usize, "failed-candidates", "count-cps", true);
    user_agent_selected_long_decoys_256, user_agent_selected_long_decoys_256_competitive => (32; "user-agent", 256usize, "long-decoys", "selected", true);
    user_agent_nfa_long_decoys_256, user_agent_nfa_long_decoys_256_competitive => (33; "user-agent", 256usize, "long-decoys", "nfa", true);
    user_agent_cps_long_decoys_256, user_agent_cps_long_decoys_256_competitive => (34; "user-agent", 256usize, "long-decoys", "cps", true);
    user_agent_count_cps_long_decoys_256, user_agent_count_cps_long_decoys_256_competitive => (35; "user-agent", 256usize, "long-decoys", "count-cps", true);
    user_agent_selected_mixed_decoys_256, user_agent_selected_mixed_decoys_256_competitive => (36; "user-agent", 256usize, "mixed-decoys", "selected", true);
    user_agent_nfa_mixed_decoys_256, user_agent_nfa_mixed_decoys_256_competitive => (37; "user-agent", 256usize, "mixed-decoys", "nfa", true);
    user_agent_cps_mixed_decoys_256, user_agent_cps_mixed_decoys_256_competitive => (38; "user-agent", 256usize, "mixed-decoys", "cps", true);
    user_agent_count_cps_mixed_decoys_256, user_agent_count_cps_mixed_decoys_256_competitive => (39; "user-agent", 256usize, "mixed-decoys", "count-cps", true);
    user_agent_selected_background_257, user_agent_selected_background_257_competitive => (40; "user-agent", 257usize, "background", "selected", true);
    user_agent_nfa_background_257, user_agent_nfa_background_257_competitive => (41; "user-agent", 257usize, "background", "nfa", true);
    user_agent_cps_background_257, user_agent_cps_background_257_competitive => (42; "user-agent", 257usize, "background", "cps", true);
    user_agent_count_cps_background_257, user_agent_count_cps_background_257_competitive => (43; "user-agent", 257usize, "background", "count-cps", true);
    user_agent_selected_sparse_257, user_agent_selected_sparse_257_competitive => (44; "user-agent", 257usize, "sparse", "selected", true);
    user_agent_nfa_sparse_257, user_agent_nfa_sparse_257_competitive => (45; "user-agent", 257usize, "sparse", "nfa", true);
    user_agent_cps_sparse_257, user_agent_cps_sparse_257_competitive => (46; "user-agent", 257usize, "sparse", "cps", true);
    user_agent_count_cps_sparse_257, user_agent_count_cps_sparse_257_competitive => (47; "user-agent", 257usize, "sparse", "count-cps", true);
    user_agent_selected_dense_257, user_agent_selected_dense_257_competitive => (48; "user-agent", 257usize, "dense", "selected", true);
    user_agent_nfa_dense_257, user_agent_nfa_dense_257_competitive => (49; "user-agent", 257usize, "dense", "nfa", true);
    user_agent_cps_dense_257, user_agent_cps_dense_257_competitive => (50; "user-agent", 257usize, "dense", "cps", true);
    user_agent_count_cps_dense_257, user_agent_count_cps_dense_257_competitive => (51; "user-agent", 257usize, "dense", "count-cps", true);
    user_agent_selected_unicode_257, user_agent_selected_unicode_257_competitive => (52; "user-agent", 257usize, "unicode", "selected", true);
    user_agent_nfa_unicode_257, user_agent_nfa_unicode_257_competitive => (53; "user-agent", 257usize, "unicode", "nfa", true);
    user_agent_cps_unicode_257, user_agent_cps_unicode_257_competitive => (54; "user-agent", 257usize, "unicode", "cps", true);
    user_agent_count_cps_unicode_257, user_agent_count_cps_unicode_257_competitive => (55; "user-agent", 257usize, "unicode", "count-cps", true);
    user_agent_selected_unicode_dense_257, user_agent_selected_unicode_dense_257_competitive => (56; "user-agent", 257usize, "unicode-dense", "selected", true);
    user_agent_nfa_unicode_dense_257, user_agent_nfa_unicode_dense_257_competitive => (57; "user-agent", 257usize, "unicode-dense", "nfa", true);
    user_agent_cps_unicode_dense_257, user_agent_cps_unicode_dense_257_competitive => (58; "user-agent", 257usize, "unicode-dense", "cps", true);
    user_agent_count_cps_unicode_dense_257, user_agent_count_cps_unicode_dense_257_competitive => (59; "user-agent", 257usize, "unicode-dense", "count-cps", true);
    user_agent_selected_prefix_only_257, user_agent_selected_prefix_only_257_competitive => (60; "user-agent", 257usize, "prefix-only", "selected", true);
    user_agent_nfa_prefix_only_257, user_agent_nfa_prefix_only_257_competitive => (61; "user-agent", 257usize, "prefix-only", "nfa", true);
    user_agent_cps_prefix_only_257, user_agent_cps_prefix_only_257_competitive => (62; "user-agent", 257usize, "prefix-only", "cps", true);
    user_agent_count_cps_prefix_only_257, user_agent_count_cps_prefix_only_257_competitive => (63; "user-agent", 257usize, "prefix-only", "count-cps", true);
    user_agent_selected_suffix_only_257, user_agent_selected_suffix_only_257_competitive => (64; "user-agent", 257usize, "suffix-only", "selected", true);
    user_agent_nfa_suffix_only_257, user_agent_nfa_suffix_only_257_competitive => (65; "user-agent", 257usize, "suffix-only", "nfa", true);
    user_agent_cps_suffix_only_257, user_agent_cps_suffix_only_257_competitive => (66; "user-agent", 257usize, "suffix-only", "cps", true);
    user_agent_count_cps_suffix_only_257, user_agent_count_cps_suffix_only_257_competitive => (67; "user-agent", 257usize, "suffix-only", "count-cps", true);
    user_agent_selected_failed_candidates_257, user_agent_selected_failed_candidates_257_competitive => (68; "user-agent", 257usize, "failed-candidates", "selected", true);
    user_agent_nfa_failed_candidates_257, user_agent_nfa_failed_candidates_257_competitive => (69; "user-agent", 257usize, "failed-candidates", "nfa", true);
    user_agent_cps_failed_candidates_257, user_agent_cps_failed_candidates_257_competitive => (70; "user-agent", 257usize, "failed-candidates", "cps", true);
    user_agent_count_cps_failed_candidates_257, user_agent_count_cps_failed_candidates_257_competitive => (71; "user-agent", 257usize, "failed-candidates", "count-cps", true);
    user_agent_selected_long_decoys_257, user_agent_selected_long_decoys_257_competitive => (72; "user-agent", 257usize, "long-decoys", "selected", true);
    user_agent_nfa_long_decoys_257, user_agent_nfa_long_decoys_257_competitive => (73; "user-agent", 257usize, "long-decoys", "nfa", true);
    user_agent_cps_long_decoys_257, user_agent_cps_long_decoys_257_competitive => (74; "user-agent", 257usize, "long-decoys", "cps", true);
    user_agent_count_cps_long_decoys_257, user_agent_count_cps_long_decoys_257_competitive => (75; "user-agent", 257usize, "long-decoys", "count-cps", true);
    user_agent_selected_mixed_decoys_257, user_agent_selected_mixed_decoys_257_competitive => (76; "user-agent", 257usize, "mixed-decoys", "selected", true);
    user_agent_nfa_mixed_decoys_257, user_agent_nfa_mixed_decoys_257_competitive => (77; "user-agent", 257usize, "mixed-decoys", "nfa", true);
    user_agent_cps_mixed_decoys_257, user_agent_cps_mixed_decoys_257_competitive => (78; "user-agent", 257usize, "mixed-decoys", "cps", true);
    user_agent_count_cps_mixed_decoys_257, user_agent_count_cps_mixed_decoys_257_competitive => (79; "user-agent", 257usize, "mixed-decoys", "count-cps", true);
    user_agent_selected_background_4096, user_agent_selected_background_4096_competitive => (80; "user-agent", 4096usize, "background", "selected", true);
    user_agent_nfa_background_4096, user_agent_nfa_background_4096_competitive => (81; "user-agent", 4096usize, "background", "nfa", true);
    user_agent_cps_background_4096, user_agent_cps_background_4096_competitive => (82; "user-agent", 4096usize, "background", "cps", true);
    user_agent_count_cps_background_4096, user_agent_count_cps_background_4096_competitive => (83; "user-agent", 4096usize, "background", "count-cps", true);
    user_agent_selected_sparse_4096, user_agent_selected_sparse_4096_competitive => (84; "user-agent", 4096usize, "sparse", "selected", true);
    user_agent_nfa_sparse_4096, user_agent_nfa_sparse_4096_competitive => (85; "user-agent", 4096usize, "sparse", "nfa", true);
    user_agent_cps_sparse_4096, user_agent_cps_sparse_4096_competitive => (86; "user-agent", 4096usize, "sparse", "cps", true);
    user_agent_count_cps_sparse_4096, user_agent_count_cps_sparse_4096_competitive => (87; "user-agent", 4096usize, "sparse", "count-cps", true);
    user_agent_selected_dense_4096, user_agent_selected_dense_4096_competitive => (88; "user-agent", 4096usize, "dense", "selected", true);
    user_agent_nfa_dense_4096, user_agent_nfa_dense_4096_competitive => (89; "user-agent", 4096usize, "dense", "nfa", true);
    user_agent_cps_dense_4096, user_agent_cps_dense_4096_competitive => (90; "user-agent", 4096usize, "dense", "cps", true);
    user_agent_count_cps_dense_4096, user_agent_count_cps_dense_4096_competitive => (91; "user-agent", 4096usize, "dense", "count-cps", true);
    user_agent_selected_unicode_4096, user_agent_selected_unicode_4096_competitive => (92; "user-agent", 4096usize, "unicode", "selected", true);
    user_agent_nfa_unicode_4096, user_agent_nfa_unicode_4096_competitive => (93; "user-agent", 4096usize, "unicode", "nfa", true);
    user_agent_cps_unicode_4096, user_agent_cps_unicode_4096_competitive => (94; "user-agent", 4096usize, "unicode", "cps", true);
    user_agent_count_cps_unicode_4096, user_agent_count_cps_unicode_4096_competitive => (95; "user-agent", 4096usize, "unicode", "count-cps", true);
    user_agent_selected_unicode_dense_4096, user_agent_selected_unicode_dense_4096_competitive => (96; "user-agent", 4096usize, "unicode-dense", "selected", true);
    user_agent_nfa_unicode_dense_4096, user_agent_nfa_unicode_dense_4096_competitive => (97; "user-agent", 4096usize, "unicode-dense", "nfa", true);
    user_agent_cps_unicode_dense_4096, user_agent_cps_unicode_dense_4096_competitive => (98; "user-agent", 4096usize, "unicode-dense", "cps", true);
    user_agent_count_cps_unicode_dense_4096, user_agent_count_cps_unicode_dense_4096_competitive => (99; "user-agent", 4096usize, "unicode-dense", "count-cps", true);
    user_agent_selected_prefix_only_4096, user_agent_selected_prefix_only_4096_competitive => (100; "user-agent", 4096usize, "prefix-only", "selected", true);
    user_agent_nfa_prefix_only_4096, user_agent_nfa_prefix_only_4096_competitive => (101; "user-agent", 4096usize, "prefix-only", "nfa", true);
    user_agent_cps_prefix_only_4096, user_agent_cps_prefix_only_4096_competitive => (102; "user-agent", 4096usize, "prefix-only", "cps", true);
    user_agent_count_cps_prefix_only_4096, user_agent_count_cps_prefix_only_4096_competitive => (103; "user-agent", 4096usize, "prefix-only", "count-cps", true);
    user_agent_selected_suffix_only_4096, user_agent_selected_suffix_only_4096_competitive => (104; "user-agent", 4096usize, "suffix-only", "selected", true);
    user_agent_nfa_suffix_only_4096, user_agent_nfa_suffix_only_4096_competitive => (105; "user-agent", 4096usize, "suffix-only", "nfa", true);
    user_agent_cps_suffix_only_4096, user_agent_cps_suffix_only_4096_competitive => (106; "user-agent", 4096usize, "suffix-only", "cps", true);
    user_agent_count_cps_suffix_only_4096, user_agent_count_cps_suffix_only_4096_competitive => (107; "user-agent", 4096usize, "suffix-only", "count-cps", true);
    user_agent_selected_failed_candidates_4096, user_agent_selected_failed_candidates_4096_competitive => (108; "user-agent", 4096usize, "failed-candidates", "selected", true);
    user_agent_nfa_failed_candidates_4096, user_agent_nfa_failed_candidates_4096_competitive => (109; "user-agent", 4096usize, "failed-candidates", "nfa", true);
    user_agent_cps_failed_candidates_4096, user_agent_cps_failed_candidates_4096_competitive => (110; "user-agent", 4096usize, "failed-candidates", "cps", true);
    user_agent_count_cps_failed_candidates_4096, user_agent_count_cps_failed_candidates_4096_competitive => (111; "user-agent", 4096usize, "failed-candidates", "count-cps", true);
    user_agent_selected_long_decoys_4096, user_agent_selected_long_decoys_4096_competitive => (112; "user-agent", 4096usize, "long-decoys", "selected", true);
    user_agent_nfa_long_decoys_4096, user_agent_nfa_long_decoys_4096_competitive => (113; "user-agent", 4096usize, "long-decoys", "nfa", true);
    user_agent_cps_long_decoys_4096, user_agent_cps_long_decoys_4096_competitive => (114; "user-agent", 4096usize, "long-decoys", "cps", true);
    user_agent_count_cps_long_decoys_4096, user_agent_count_cps_long_decoys_4096_competitive => (115; "user-agent", 4096usize, "long-decoys", "count-cps", true);
    user_agent_selected_mixed_decoys_4096, user_agent_selected_mixed_decoys_4096_competitive => (116; "user-agent", 4096usize, "mixed-decoys", "selected", true);
    user_agent_nfa_mixed_decoys_4096, user_agent_nfa_mixed_decoys_4096_competitive => (117; "user-agent", 4096usize, "mixed-decoys", "nfa", true);
    user_agent_cps_mixed_decoys_4096, user_agent_cps_mixed_decoys_4096_competitive => (118; "user-agent", 4096usize, "mixed-decoys", "cps", true);
    user_agent_count_cps_mixed_decoys_4096, user_agent_count_cps_mixed_decoys_4096_competitive => (119; "user-agent", 4096usize, "mixed-decoys", "count-cps", true);
    user_agent_selected_background_4097, user_agent_selected_background_4097_competitive => (120; "user-agent", 4097usize, "background", "selected", true);
    user_agent_nfa_background_4097, user_agent_nfa_background_4097_competitive => (121; "user-agent", 4097usize, "background", "nfa", true);
    user_agent_cps_background_4097, user_agent_cps_background_4097_competitive => (122; "user-agent", 4097usize, "background", "cps", true);
    user_agent_count_cps_background_4097, user_agent_count_cps_background_4097_competitive => (123; "user-agent", 4097usize, "background", "count-cps", true);
    user_agent_selected_sparse_4097, user_agent_selected_sparse_4097_competitive => (124; "user-agent", 4097usize, "sparse", "selected", true);
    user_agent_nfa_sparse_4097, user_agent_nfa_sparse_4097_competitive => (125; "user-agent", 4097usize, "sparse", "nfa", true);
    user_agent_cps_sparse_4097, user_agent_cps_sparse_4097_competitive => (126; "user-agent", 4097usize, "sparse", "cps", true);
    user_agent_count_cps_sparse_4097, user_agent_count_cps_sparse_4097_competitive => (127; "user-agent", 4097usize, "sparse", "count-cps", true);
    user_agent_selected_dense_4097, user_agent_selected_dense_4097_competitive => (128; "user-agent", 4097usize, "dense", "selected", true);
    user_agent_nfa_dense_4097, user_agent_nfa_dense_4097_competitive => (129; "user-agent", 4097usize, "dense", "nfa", true);
    user_agent_cps_dense_4097, user_agent_cps_dense_4097_competitive => (130; "user-agent", 4097usize, "dense", "cps", true);
    user_agent_count_cps_dense_4097, user_agent_count_cps_dense_4097_competitive => (131; "user-agent", 4097usize, "dense", "count-cps", true);
    user_agent_selected_unicode_4097, user_agent_selected_unicode_4097_competitive => (132; "user-agent", 4097usize, "unicode", "selected", true);
    user_agent_nfa_unicode_4097, user_agent_nfa_unicode_4097_competitive => (133; "user-agent", 4097usize, "unicode", "nfa", true);
    user_agent_cps_unicode_4097, user_agent_cps_unicode_4097_competitive => (134; "user-agent", 4097usize, "unicode", "cps", true);
    user_agent_count_cps_unicode_4097, user_agent_count_cps_unicode_4097_competitive => (135; "user-agent", 4097usize, "unicode", "count-cps", true);
    user_agent_selected_unicode_dense_4097, user_agent_selected_unicode_dense_4097_competitive => (136; "user-agent", 4097usize, "unicode-dense", "selected", true);
    user_agent_nfa_unicode_dense_4097, user_agent_nfa_unicode_dense_4097_competitive => (137; "user-agent", 4097usize, "unicode-dense", "nfa", true);
    user_agent_cps_unicode_dense_4097, user_agent_cps_unicode_dense_4097_competitive => (138; "user-agent", 4097usize, "unicode-dense", "cps", true);
    user_agent_count_cps_unicode_dense_4097, user_agent_count_cps_unicode_dense_4097_competitive => (139; "user-agent", 4097usize, "unicode-dense", "count-cps", true);
    user_agent_selected_prefix_only_4097, user_agent_selected_prefix_only_4097_competitive => (140; "user-agent", 4097usize, "prefix-only", "selected", true);
    user_agent_nfa_prefix_only_4097, user_agent_nfa_prefix_only_4097_competitive => (141; "user-agent", 4097usize, "prefix-only", "nfa", true);
    user_agent_cps_prefix_only_4097, user_agent_cps_prefix_only_4097_competitive => (142; "user-agent", 4097usize, "prefix-only", "cps", true);
    user_agent_count_cps_prefix_only_4097, user_agent_count_cps_prefix_only_4097_competitive => (143; "user-agent", 4097usize, "prefix-only", "count-cps", true);
    user_agent_selected_suffix_only_4097, user_agent_selected_suffix_only_4097_competitive => (144; "user-agent", 4097usize, "suffix-only", "selected", true);
    user_agent_nfa_suffix_only_4097, user_agent_nfa_suffix_only_4097_competitive => (145; "user-agent", 4097usize, "suffix-only", "nfa", true);
    user_agent_cps_suffix_only_4097, user_agent_cps_suffix_only_4097_competitive => (146; "user-agent", 4097usize, "suffix-only", "cps", true);
    user_agent_count_cps_suffix_only_4097, user_agent_count_cps_suffix_only_4097_competitive => (147; "user-agent", 4097usize, "suffix-only", "count-cps", true);
    user_agent_selected_failed_candidates_4097, user_agent_selected_failed_candidates_4097_competitive => (148; "user-agent", 4097usize, "failed-candidates", "selected", true);
    user_agent_nfa_failed_candidates_4097, user_agent_nfa_failed_candidates_4097_competitive => (149; "user-agent", 4097usize, "failed-candidates", "nfa", true);
    user_agent_cps_failed_candidates_4097, user_agent_cps_failed_candidates_4097_competitive => (150; "user-agent", 4097usize, "failed-candidates", "cps", true);
    user_agent_count_cps_failed_candidates_4097, user_agent_count_cps_failed_candidates_4097_competitive => (151; "user-agent", 4097usize, "failed-candidates", "count-cps", true);
    user_agent_selected_long_decoys_4097, user_agent_selected_long_decoys_4097_competitive => (152; "user-agent", 4097usize, "long-decoys", "selected", true);
    user_agent_nfa_long_decoys_4097, user_agent_nfa_long_decoys_4097_competitive => (153; "user-agent", 4097usize, "long-decoys", "nfa", true);
    user_agent_cps_long_decoys_4097, user_agent_cps_long_decoys_4097_competitive => (154; "user-agent", 4097usize, "long-decoys", "cps", true);
    user_agent_count_cps_long_decoys_4097, user_agent_count_cps_long_decoys_4097_competitive => (155; "user-agent", 4097usize, "long-decoys", "count-cps", true);
    user_agent_selected_mixed_decoys_4097, user_agent_selected_mixed_decoys_4097_competitive => (156; "user-agent", 4097usize, "mixed-decoys", "selected", true);
    user_agent_nfa_mixed_decoys_4097, user_agent_nfa_mixed_decoys_4097_competitive => (157; "user-agent", 4097usize, "mixed-decoys", "nfa", true);
    user_agent_cps_mixed_decoys_4097, user_agent_cps_mixed_decoys_4097_competitive => (158; "user-agent", 4097usize, "mixed-decoys", "cps", true);
    user_agent_count_cps_mixed_decoys_4097, user_agent_count_cps_mixed_decoys_4097_competitive => (159; "user-agent", 4097usize, "mixed-decoys", "count-cps", true);
    user_agent_selected_background_65536, user_agent_selected_background_65536_competitive => (160; "user-agent", 65536usize, "background", "selected", true);
    user_agent_nfa_background_65536, user_agent_nfa_background_65536_competitive => (161; "user-agent", 65536usize, "background", "nfa", true);
    user_agent_cps_background_65536, user_agent_cps_background_65536_competitive => (162; "user-agent", 65536usize, "background", "cps", true);
    user_agent_count_cps_background_65536, user_agent_count_cps_background_65536_competitive => (163; "user-agent", 65536usize, "background", "count-cps", true);
    user_agent_selected_sparse_65536, user_agent_selected_sparse_65536_competitive => (164; "user-agent", 65536usize, "sparse", "selected", true);
    user_agent_nfa_sparse_65536, user_agent_nfa_sparse_65536_competitive => (165; "user-agent", 65536usize, "sparse", "nfa", true);
    user_agent_cps_sparse_65536, user_agent_cps_sparse_65536_competitive => (166; "user-agent", 65536usize, "sparse", "cps", true);
    user_agent_count_cps_sparse_65536, user_agent_count_cps_sparse_65536_competitive => (167; "user-agent", 65536usize, "sparse", "count-cps", true);
    user_agent_selected_dense_65536, user_agent_selected_dense_65536_competitive => (168; "user-agent", 65536usize, "dense", "selected", true);
    user_agent_nfa_dense_65536, user_agent_nfa_dense_65536_competitive => (169; "user-agent", 65536usize, "dense", "nfa", true);
    user_agent_cps_dense_65536, user_agent_cps_dense_65536_competitive => (170; "user-agent", 65536usize, "dense", "cps", true);
    user_agent_count_cps_dense_65536, user_agent_count_cps_dense_65536_competitive => (171; "user-agent", 65536usize, "dense", "count-cps", true);
    user_agent_selected_unicode_65536, user_agent_selected_unicode_65536_competitive => (172; "user-agent", 65536usize, "unicode", "selected", true);
    user_agent_nfa_unicode_65536, user_agent_nfa_unicode_65536_competitive => (173; "user-agent", 65536usize, "unicode", "nfa", true);
    user_agent_cps_unicode_65536, user_agent_cps_unicode_65536_competitive => (174; "user-agent", 65536usize, "unicode", "cps", true);
    user_agent_count_cps_unicode_65536, user_agent_count_cps_unicode_65536_competitive => (175; "user-agent", 65536usize, "unicode", "count-cps", true);
    user_agent_selected_unicode_dense_65536, user_agent_selected_unicode_dense_65536_competitive => (176; "user-agent", 65536usize, "unicode-dense", "selected", true);
    user_agent_nfa_unicode_dense_65536, user_agent_nfa_unicode_dense_65536_competitive => (177; "user-agent", 65536usize, "unicode-dense", "nfa", true);
    user_agent_cps_unicode_dense_65536, user_agent_cps_unicode_dense_65536_competitive => (178; "user-agent", 65536usize, "unicode-dense", "cps", true);
    user_agent_count_cps_unicode_dense_65536, user_agent_count_cps_unicode_dense_65536_competitive => (179; "user-agent", 65536usize, "unicode-dense", "count-cps", true);
    user_agent_selected_prefix_only_65536, user_agent_selected_prefix_only_65536_competitive => (180; "user-agent", 65536usize, "prefix-only", "selected", true);
    user_agent_nfa_prefix_only_65536, user_agent_nfa_prefix_only_65536_competitive => (181; "user-agent", 65536usize, "prefix-only", "nfa", true);
    user_agent_cps_prefix_only_65536, user_agent_cps_prefix_only_65536_competitive => (182; "user-agent", 65536usize, "prefix-only", "cps", true);
    user_agent_count_cps_prefix_only_65536, user_agent_count_cps_prefix_only_65536_competitive => (183; "user-agent", 65536usize, "prefix-only", "count-cps", true);
    user_agent_selected_suffix_only_65536, user_agent_selected_suffix_only_65536_competitive => (184; "user-agent", 65536usize, "suffix-only", "selected", true);
    user_agent_nfa_suffix_only_65536, user_agent_nfa_suffix_only_65536_competitive => (185; "user-agent", 65536usize, "suffix-only", "nfa", true);
    user_agent_cps_suffix_only_65536, user_agent_cps_suffix_only_65536_competitive => (186; "user-agent", 65536usize, "suffix-only", "cps", true);
    user_agent_count_cps_suffix_only_65536, user_agent_count_cps_suffix_only_65536_competitive => (187; "user-agent", 65536usize, "suffix-only", "count-cps", true);
    user_agent_selected_failed_candidates_65536, user_agent_selected_failed_candidates_65536_competitive => (188; "user-agent", 65536usize, "failed-candidates", "selected", true);
    user_agent_nfa_failed_candidates_65536, user_agent_nfa_failed_candidates_65536_competitive => (189; "user-agent", 65536usize, "failed-candidates", "nfa", true);
    user_agent_cps_failed_candidates_65536, user_agent_cps_failed_candidates_65536_competitive => (190; "user-agent", 65536usize, "failed-candidates", "cps", true);
    user_agent_count_cps_failed_candidates_65536, user_agent_count_cps_failed_candidates_65536_competitive => (191; "user-agent", 65536usize, "failed-candidates", "count-cps", true);
    user_agent_selected_long_decoys_65536, user_agent_selected_long_decoys_65536_competitive => (192; "user-agent", 65536usize, "long-decoys", "selected", true);
    user_agent_nfa_long_decoys_65536, user_agent_nfa_long_decoys_65536_competitive => (193; "user-agent", 65536usize, "long-decoys", "nfa", true);
    user_agent_cps_long_decoys_65536, user_agent_cps_long_decoys_65536_competitive => (194; "user-agent", 65536usize, "long-decoys", "cps", true);
    user_agent_count_cps_long_decoys_65536, user_agent_count_cps_long_decoys_65536_competitive => (195; "user-agent", 65536usize, "long-decoys", "count-cps", true);
    user_agent_selected_mixed_decoys_65536, user_agent_selected_mixed_decoys_65536_competitive => (196; "user-agent", 65536usize, "mixed-decoys", "selected", true);
    user_agent_nfa_mixed_decoys_65536, user_agent_nfa_mixed_decoys_65536_competitive => (197; "user-agent", 65536usize, "mixed-decoys", "nfa", true);
    user_agent_cps_mixed_decoys_65536, user_agent_cps_mixed_decoys_65536_competitive => (198; "user-agent", 65536usize, "mixed-decoys", "cps", true);
    user_agent_count_cps_mixed_decoys_65536, user_agent_count_cps_mixed_decoys_65536_competitive => (199; "user-agent", 65536usize, "mixed-decoys", "count-cps", true);
    lazy_capture_selected_background_256, lazy_capture_selected_background_256_competitive => (200; "lazy-capture", 256usize, "background", "selected", true);
    lazy_capture_nfa_background_256, lazy_capture_nfa_background_256_competitive => (201; "lazy-capture", 256usize, "background", "nfa", true);
    lazy_capture_cps_background_256, lazy_capture_cps_background_256_competitive => (202; "lazy-capture", 256usize, "background", "cps", true);
    lazy_capture_selected_sparse_256, lazy_capture_selected_sparse_256_competitive => (203; "lazy-capture", 256usize, "sparse", "selected", true);
    lazy_capture_nfa_sparse_256, lazy_capture_nfa_sparse_256_competitive => (204; "lazy-capture", 256usize, "sparse", "nfa", true);
    lazy_capture_cps_sparse_256, lazy_capture_cps_sparse_256_competitive => (205; "lazy-capture", 256usize, "sparse", "cps", true);
    lazy_capture_selected_dense_256, lazy_capture_selected_dense_256_competitive => (206; "lazy-capture", 256usize, "dense", "selected", true);
    lazy_capture_nfa_dense_256, lazy_capture_nfa_dense_256_competitive => (207; "lazy-capture", 256usize, "dense", "nfa", true);
    lazy_capture_cps_dense_256, lazy_capture_cps_dense_256_competitive => (208; "lazy-capture", 256usize, "dense", "cps", true);
    lazy_capture_selected_unicode_256, lazy_capture_selected_unicode_256_competitive => (209; "lazy-capture", 256usize, "unicode", "selected", true);
    lazy_capture_nfa_unicode_256, lazy_capture_nfa_unicode_256_competitive => (210; "lazy-capture", 256usize, "unicode", "nfa", true);
    lazy_capture_cps_unicode_256, lazy_capture_cps_unicode_256_competitive => (211; "lazy-capture", 256usize, "unicode", "cps", true);
    lazy_capture_selected_unicode_dense_256, lazy_capture_selected_unicode_dense_256_competitive => (212; "lazy-capture", 256usize, "unicode-dense", "selected", true);
    lazy_capture_nfa_unicode_dense_256, lazy_capture_nfa_unicode_dense_256_competitive => (213; "lazy-capture", 256usize, "unicode-dense", "nfa", true);
    lazy_capture_cps_unicode_dense_256, lazy_capture_cps_unicode_dense_256_competitive => (214; "lazy-capture", 256usize, "unicode-dense", "cps", true);
    lazy_capture_selected_background_257, lazy_capture_selected_background_257_competitive => (215; "lazy-capture", 257usize, "background", "selected", true);
    lazy_capture_nfa_background_257, lazy_capture_nfa_background_257_competitive => (216; "lazy-capture", 257usize, "background", "nfa", true);
    lazy_capture_cps_background_257, lazy_capture_cps_background_257_competitive => (217; "lazy-capture", 257usize, "background", "cps", true);
    lazy_capture_selected_sparse_257, lazy_capture_selected_sparse_257_competitive => (218; "lazy-capture", 257usize, "sparse", "selected", true);
    lazy_capture_nfa_sparse_257, lazy_capture_nfa_sparse_257_competitive => (219; "lazy-capture", 257usize, "sparse", "nfa", true);
    lazy_capture_cps_sparse_257, lazy_capture_cps_sparse_257_competitive => (220; "lazy-capture", 257usize, "sparse", "cps", true);
    lazy_capture_selected_dense_257, lazy_capture_selected_dense_257_competitive => (221; "lazy-capture", 257usize, "dense", "selected", true);
    lazy_capture_nfa_dense_257, lazy_capture_nfa_dense_257_competitive => (222; "lazy-capture", 257usize, "dense", "nfa", true);
    lazy_capture_cps_dense_257, lazy_capture_cps_dense_257_competitive => (223; "lazy-capture", 257usize, "dense", "cps", true);
    lazy_capture_selected_unicode_257, lazy_capture_selected_unicode_257_competitive => (224; "lazy-capture", 257usize, "unicode", "selected", true);
    lazy_capture_nfa_unicode_257, lazy_capture_nfa_unicode_257_competitive => (225; "lazy-capture", 257usize, "unicode", "nfa", true);
    lazy_capture_cps_unicode_257, lazy_capture_cps_unicode_257_competitive => (226; "lazy-capture", 257usize, "unicode", "cps", true);
    lazy_capture_selected_unicode_dense_257, lazy_capture_selected_unicode_dense_257_competitive => (227; "lazy-capture", 257usize, "unicode-dense", "selected", true);
    lazy_capture_nfa_unicode_dense_257, lazy_capture_nfa_unicode_dense_257_competitive => (228; "lazy-capture", 257usize, "unicode-dense", "nfa", true);
    lazy_capture_cps_unicode_dense_257, lazy_capture_cps_unicode_dense_257_competitive => (229; "lazy-capture", 257usize, "unicode-dense", "cps", true);
    lazy_capture_selected_background_4096, lazy_capture_selected_background_4096_competitive => (230; "lazy-capture", 4096usize, "background", "selected", true);
    lazy_capture_nfa_background_4096, lazy_capture_nfa_background_4096_competitive => (231; "lazy-capture", 4096usize, "background", "nfa", true);
    lazy_capture_cps_background_4096, lazy_capture_cps_background_4096_competitive => (232; "lazy-capture", 4096usize, "background", "cps", true);
    lazy_capture_selected_sparse_4096, lazy_capture_selected_sparse_4096_competitive => (233; "lazy-capture", 4096usize, "sparse", "selected", true);
    lazy_capture_nfa_sparse_4096, lazy_capture_nfa_sparse_4096_competitive => (234; "lazy-capture", 4096usize, "sparse", "nfa", true);
    lazy_capture_cps_sparse_4096, lazy_capture_cps_sparse_4096_competitive => (235; "lazy-capture", 4096usize, "sparse", "cps", true);
    lazy_capture_selected_dense_4096, lazy_capture_selected_dense_4096_competitive => (236; "lazy-capture", 4096usize, "dense", "selected", true);
    lazy_capture_nfa_dense_4096, lazy_capture_nfa_dense_4096_competitive => (237; "lazy-capture", 4096usize, "dense", "nfa", true);
    lazy_capture_cps_dense_4096, lazy_capture_cps_dense_4096_competitive => (238; "lazy-capture", 4096usize, "dense", "cps", true);
    lazy_capture_selected_unicode_4096, lazy_capture_selected_unicode_4096_competitive => (239; "lazy-capture", 4096usize, "unicode", "selected", true);
    lazy_capture_nfa_unicode_4096, lazy_capture_nfa_unicode_4096_competitive => (240; "lazy-capture", 4096usize, "unicode", "nfa", true);
    lazy_capture_cps_unicode_4096, lazy_capture_cps_unicode_4096_competitive => (241; "lazy-capture", 4096usize, "unicode", "cps", true);
    lazy_capture_selected_unicode_dense_4096, lazy_capture_selected_unicode_dense_4096_competitive => (242; "lazy-capture", 4096usize, "unicode-dense", "selected", true);
    lazy_capture_nfa_unicode_dense_4096, lazy_capture_nfa_unicode_dense_4096_competitive => (243; "lazy-capture", 4096usize, "unicode-dense", "nfa", true);
    lazy_capture_cps_unicode_dense_4096, lazy_capture_cps_unicode_dense_4096_competitive => (244; "lazy-capture", 4096usize, "unicode-dense", "cps", true);
    lazy_capture_selected_background_4097, lazy_capture_selected_background_4097_competitive => (245; "lazy-capture", 4097usize, "background", "selected", true);
    lazy_capture_nfa_background_4097, lazy_capture_nfa_background_4097_competitive => (246; "lazy-capture", 4097usize, "background", "nfa", true);
    lazy_capture_cps_background_4097, lazy_capture_cps_background_4097_competitive => (247; "lazy-capture", 4097usize, "background", "cps", true);
    lazy_capture_selected_sparse_4097, lazy_capture_selected_sparse_4097_competitive => (248; "lazy-capture", 4097usize, "sparse", "selected", true);
    lazy_capture_nfa_sparse_4097, lazy_capture_nfa_sparse_4097_competitive => (249; "lazy-capture", 4097usize, "sparse", "nfa", true);
    lazy_capture_cps_sparse_4097, lazy_capture_cps_sparse_4097_competitive => (250; "lazy-capture", 4097usize, "sparse", "cps", true);
    lazy_capture_selected_dense_4097, lazy_capture_selected_dense_4097_competitive => (251; "lazy-capture", 4097usize, "dense", "selected", true);
    lazy_capture_nfa_dense_4097, lazy_capture_nfa_dense_4097_competitive => (252; "lazy-capture", 4097usize, "dense", "nfa", true);
    lazy_capture_cps_dense_4097, lazy_capture_cps_dense_4097_competitive => (253; "lazy-capture", 4097usize, "dense", "cps", true);
    lazy_capture_selected_unicode_4097, lazy_capture_selected_unicode_4097_competitive => (254; "lazy-capture", 4097usize, "unicode", "selected", true);
    lazy_capture_nfa_unicode_4097, lazy_capture_nfa_unicode_4097_competitive => (255; "lazy-capture", 4097usize, "unicode", "nfa", true);
    lazy_capture_cps_unicode_4097, lazy_capture_cps_unicode_4097_competitive => (256; "lazy-capture", 4097usize, "unicode", "cps", true);
    lazy_capture_selected_unicode_dense_4097, lazy_capture_selected_unicode_dense_4097_competitive => (257; "lazy-capture", 4097usize, "unicode-dense", "selected", true);
    lazy_capture_nfa_unicode_dense_4097, lazy_capture_nfa_unicode_dense_4097_competitive => (258; "lazy-capture", 4097usize, "unicode-dense", "nfa", true);
    lazy_capture_cps_unicode_dense_4097, lazy_capture_cps_unicode_dense_4097_competitive => (259; "lazy-capture", 4097usize, "unicode-dense", "cps", true);
    lazy_capture_selected_background_65536, lazy_capture_selected_background_65536_competitive => (260; "lazy-capture", 65536usize, "background", "selected", true);
    lazy_capture_nfa_background_65536, lazy_capture_nfa_background_65536_competitive => (261; "lazy-capture", 65536usize, "background", "nfa", true);
    lazy_capture_cps_background_65536, lazy_capture_cps_background_65536_competitive => (262; "lazy-capture", 65536usize, "background", "cps", true);
    lazy_capture_selected_sparse_65536, lazy_capture_selected_sparse_65536_competitive => (263; "lazy-capture", 65536usize, "sparse", "selected", true);
    lazy_capture_nfa_sparse_65536, lazy_capture_nfa_sparse_65536_competitive => (264; "lazy-capture", 65536usize, "sparse", "nfa", true);
    lazy_capture_cps_sparse_65536, lazy_capture_cps_sparse_65536_competitive => (265; "lazy-capture", 65536usize, "sparse", "cps", true);
    lazy_capture_selected_dense_65536, lazy_capture_selected_dense_65536_competitive => (266; "lazy-capture", 65536usize, "dense", "selected", true);
    lazy_capture_nfa_dense_65536, lazy_capture_nfa_dense_65536_competitive => (267; "lazy-capture", 65536usize, "dense", "nfa", true);
    lazy_capture_cps_dense_65536, lazy_capture_cps_dense_65536_competitive => (268; "lazy-capture", 65536usize, "dense", "cps", true);
    lazy_capture_selected_unicode_65536, lazy_capture_selected_unicode_65536_competitive => (269; "lazy-capture", 65536usize, "unicode", "selected", true);
    lazy_capture_nfa_unicode_65536, lazy_capture_nfa_unicode_65536_competitive => (270; "lazy-capture", 65536usize, "unicode", "nfa", true);
    lazy_capture_cps_unicode_65536, lazy_capture_cps_unicode_65536_competitive => (271; "lazy-capture", 65536usize, "unicode", "cps", true);
    lazy_capture_selected_unicode_dense_65536, lazy_capture_selected_unicode_dense_65536_competitive => (272; "lazy-capture", 65536usize, "unicode-dense", "selected", true);
    lazy_capture_nfa_unicode_dense_65536, lazy_capture_nfa_unicode_dense_65536_competitive => (273; "lazy-capture", 65536usize, "unicode-dense", "nfa", true);
    lazy_capture_cps_unicode_dense_65536, lazy_capture_cps_unicode_dense_65536_competitive => (274; "lazy-capture", 65536usize, "unicode-dense", "cps", true);
    compact_capture_selected_background_256, compact_capture_selected_background_256_competitive => (275; "compact-capture", 256usize, "background", "selected", true);
    compact_capture_nfa_background_256, compact_capture_nfa_background_256_competitive => (276; "compact-capture", 256usize, "background", "nfa", true);
    compact_capture_cps_background_256, compact_capture_cps_background_256_competitive => (277; "compact-capture", 256usize, "background", "cps", true);
    compact_capture_selected_sparse_256, compact_capture_selected_sparse_256_competitive => (278; "compact-capture", 256usize, "sparse", "selected", true);
    compact_capture_nfa_sparse_256, compact_capture_nfa_sparse_256_competitive => (279; "compact-capture", 256usize, "sparse", "nfa", true);
    compact_capture_cps_sparse_256, compact_capture_cps_sparse_256_competitive => (280; "compact-capture", 256usize, "sparse", "cps", true);
    compact_capture_selected_dense_256, compact_capture_selected_dense_256_competitive => (281; "compact-capture", 256usize, "dense", "selected", true);
    compact_capture_nfa_dense_256, compact_capture_nfa_dense_256_competitive => (282; "compact-capture", 256usize, "dense", "nfa", true);
    compact_capture_cps_dense_256, compact_capture_cps_dense_256_competitive => (283; "compact-capture", 256usize, "dense", "cps", true);
    compact_capture_selected_unicode_256, compact_capture_selected_unicode_256_competitive => (284; "compact-capture", 256usize, "unicode", "selected", true);
    compact_capture_nfa_unicode_256, compact_capture_nfa_unicode_256_competitive => (285; "compact-capture", 256usize, "unicode", "nfa", true);
    compact_capture_cps_unicode_256, compact_capture_cps_unicode_256_competitive => (286; "compact-capture", 256usize, "unicode", "cps", true);
    compact_capture_selected_unicode_dense_256, compact_capture_selected_unicode_dense_256_competitive => (287; "compact-capture", 256usize, "unicode-dense", "selected", true);
    compact_capture_nfa_unicode_dense_256, compact_capture_nfa_unicode_dense_256_competitive => (288; "compact-capture", 256usize, "unicode-dense", "nfa", true);
    compact_capture_cps_unicode_dense_256, compact_capture_cps_unicode_dense_256_competitive => (289; "compact-capture", 256usize, "unicode-dense", "cps", true);
    compact_capture_selected_background_257, compact_capture_selected_background_257_competitive => (290; "compact-capture", 257usize, "background", "selected", true);
    compact_capture_nfa_background_257, compact_capture_nfa_background_257_competitive => (291; "compact-capture", 257usize, "background", "nfa", true);
    compact_capture_cps_background_257, compact_capture_cps_background_257_competitive => (292; "compact-capture", 257usize, "background", "cps", true);
    compact_capture_selected_sparse_257, compact_capture_selected_sparse_257_competitive => (293; "compact-capture", 257usize, "sparse", "selected", true);
    compact_capture_nfa_sparse_257, compact_capture_nfa_sparse_257_competitive => (294; "compact-capture", 257usize, "sparse", "nfa", true);
    compact_capture_cps_sparse_257, compact_capture_cps_sparse_257_competitive => (295; "compact-capture", 257usize, "sparse", "cps", true);
    compact_capture_selected_dense_257, compact_capture_selected_dense_257_competitive => (296; "compact-capture", 257usize, "dense", "selected", true);
    compact_capture_nfa_dense_257, compact_capture_nfa_dense_257_competitive => (297; "compact-capture", 257usize, "dense", "nfa", true);
    compact_capture_cps_dense_257, compact_capture_cps_dense_257_competitive => (298; "compact-capture", 257usize, "dense", "cps", true);
    compact_capture_selected_unicode_257, compact_capture_selected_unicode_257_competitive => (299; "compact-capture", 257usize, "unicode", "selected", true);
    compact_capture_nfa_unicode_257, compact_capture_nfa_unicode_257_competitive => (300; "compact-capture", 257usize, "unicode", "nfa", true);
    compact_capture_cps_unicode_257, compact_capture_cps_unicode_257_competitive => (301; "compact-capture", 257usize, "unicode", "cps", true);
    compact_capture_selected_unicode_dense_257, compact_capture_selected_unicode_dense_257_competitive => (302; "compact-capture", 257usize, "unicode-dense", "selected", true);
    compact_capture_nfa_unicode_dense_257, compact_capture_nfa_unicode_dense_257_competitive => (303; "compact-capture", 257usize, "unicode-dense", "nfa", true);
    compact_capture_cps_unicode_dense_257, compact_capture_cps_unicode_dense_257_competitive => (304; "compact-capture", 257usize, "unicode-dense", "cps", true);
    compact_capture_selected_background_4096, compact_capture_selected_background_4096_competitive => (305; "compact-capture", 4096usize, "background", "selected", true);
    compact_capture_nfa_background_4096, compact_capture_nfa_background_4096_competitive => (306; "compact-capture", 4096usize, "background", "nfa", true);
    compact_capture_cps_background_4096, compact_capture_cps_background_4096_competitive => (307; "compact-capture", 4096usize, "background", "cps", true);
    compact_capture_selected_sparse_4096, compact_capture_selected_sparse_4096_competitive => (308; "compact-capture", 4096usize, "sparse", "selected", true);
    compact_capture_nfa_sparse_4096, compact_capture_nfa_sparse_4096_competitive => (309; "compact-capture", 4096usize, "sparse", "nfa", true);
    compact_capture_cps_sparse_4096, compact_capture_cps_sparse_4096_competitive => (310; "compact-capture", 4096usize, "sparse", "cps", true);
    compact_capture_selected_dense_4096, compact_capture_selected_dense_4096_competitive => (311; "compact-capture", 4096usize, "dense", "selected", true);
    compact_capture_nfa_dense_4096, compact_capture_nfa_dense_4096_competitive => (312; "compact-capture", 4096usize, "dense", "nfa", true);
    compact_capture_cps_dense_4096, compact_capture_cps_dense_4096_competitive => (313; "compact-capture", 4096usize, "dense", "cps", true);
    compact_capture_selected_unicode_4096, compact_capture_selected_unicode_4096_competitive => (314; "compact-capture", 4096usize, "unicode", "selected", true);
    compact_capture_nfa_unicode_4096, compact_capture_nfa_unicode_4096_competitive => (315; "compact-capture", 4096usize, "unicode", "nfa", true);
    compact_capture_cps_unicode_4096, compact_capture_cps_unicode_4096_competitive => (316; "compact-capture", 4096usize, "unicode", "cps", true);
    compact_capture_selected_unicode_dense_4096, compact_capture_selected_unicode_dense_4096_competitive => (317; "compact-capture", 4096usize, "unicode-dense", "selected", true);
    compact_capture_nfa_unicode_dense_4096, compact_capture_nfa_unicode_dense_4096_competitive => (318; "compact-capture", 4096usize, "unicode-dense", "nfa", true);
    compact_capture_cps_unicode_dense_4096, compact_capture_cps_unicode_dense_4096_competitive => (319; "compact-capture", 4096usize, "unicode-dense", "cps", true);
    compact_capture_selected_background_4097, compact_capture_selected_background_4097_competitive => (320; "compact-capture", 4097usize, "background", "selected", true);
    compact_capture_nfa_background_4097, compact_capture_nfa_background_4097_competitive => (321; "compact-capture", 4097usize, "background", "nfa", true);
    compact_capture_cps_background_4097, compact_capture_cps_background_4097_competitive => (322; "compact-capture", 4097usize, "background", "cps", true);
    compact_capture_selected_sparse_4097, compact_capture_selected_sparse_4097_competitive => (323; "compact-capture", 4097usize, "sparse", "selected", true);
    compact_capture_nfa_sparse_4097, compact_capture_nfa_sparse_4097_competitive => (324; "compact-capture", 4097usize, "sparse", "nfa", true);
    compact_capture_cps_sparse_4097, compact_capture_cps_sparse_4097_competitive => (325; "compact-capture", 4097usize, "sparse", "cps", true);
    compact_capture_selected_dense_4097, compact_capture_selected_dense_4097_competitive => (326; "compact-capture", 4097usize, "dense", "selected", true);
    compact_capture_nfa_dense_4097, compact_capture_nfa_dense_4097_competitive => (327; "compact-capture", 4097usize, "dense", "nfa", true);
    compact_capture_cps_dense_4097, compact_capture_cps_dense_4097_competitive => (328; "compact-capture", 4097usize, "dense", "cps", true);
    compact_capture_selected_unicode_4097, compact_capture_selected_unicode_4097_competitive => (329; "compact-capture", 4097usize, "unicode", "selected", true);
    compact_capture_nfa_unicode_4097, compact_capture_nfa_unicode_4097_competitive => (330; "compact-capture", 4097usize, "unicode", "nfa", true);
    compact_capture_cps_unicode_4097, compact_capture_cps_unicode_4097_competitive => (331; "compact-capture", 4097usize, "unicode", "cps", true);
    compact_capture_selected_unicode_dense_4097, compact_capture_selected_unicode_dense_4097_competitive => (332; "compact-capture", 4097usize, "unicode-dense", "selected", true);
    compact_capture_nfa_unicode_dense_4097, compact_capture_nfa_unicode_dense_4097_competitive => (333; "compact-capture", 4097usize, "unicode-dense", "nfa", true);
    compact_capture_cps_unicode_dense_4097, compact_capture_cps_unicode_dense_4097_competitive => (334; "compact-capture", 4097usize, "unicode-dense", "cps", true);
    compact_capture_selected_background_65536, compact_capture_selected_background_65536_competitive => (335; "compact-capture", 65536usize, "background", "selected", true);
    compact_capture_nfa_background_65536, compact_capture_nfa_background_65536_competitive => (336; "compact-capture", 65536usize, "background", "nfa", true);
    compact_capture_cps_background_65536, compact_capture_cps_background_65536_competitive => (337; "compact-capture", 65536usize, "background", "cps", true);
    compact_capture_selected_sparse_65536, compact_capture_selected_sparse_65536_competitive => (338; "compact-capture", 65536usize, "sparse", "selected", true);
    compact_capture_nfa_sparse_65536, compact_capture_nfa_sparse_65536_competitive => (339; "compact-capture", 65536usize, "sparse", "nfa", true);
    compact_capture_cps_sparse_65536, compact_capture_cps_sparse_65536_competitive => (340; "compact-capture", 65536usize, "sparse", "cps", true);
    compact_capture_selected_dense_65536, compact_capture_selected_dense_65536_competitive => (341; "compact-capture", 65536usize, "dense", "selected", true);
    compact_capture_nfa_dense_65536, compact_capture_nfa_dense_65536_competitive => (342; "compact-capture", 65536usize, "dense", "nfa", true);
    compact_capture_cps_dense_65536, compact_capture_cps_dense_65536_competitive => (343; "compact-capture", 65536usize, "dense", "cps", true);
    compact_capture_selected_unicode_65536, compact_capture_selected_unicode_65536_competitive => (344; "compact-capture", 65536usize, "unicode", "selected", true);
    compact_capture_nfa_unicode_65536, compact_capture_nfa_unicode_65536_competitive => (345; "compact-capture", 65536usize, "unicode", "nfa", true);
    compact_capture_cps_unicode_65536, compact_capture_cps_unicode_65536_competitive => (346; "compact-capture", 65536usize, "unicode", "cps", true);
    compact_capture_selected_unicode_dense_65536, compact_capture_selected_unicode_dense_65536_competitive => (347; "compact-capture", 65536usize, "unicode-dense", "selected", true);
    compact_capture_nfa_unicode_dense_65536, compact_capture_nfa_unicode_dense_65536_competitive => (348; "compact-capture", 65536usize, "unicode-dense", "nfa", true);
    compact_capture_cps_unicode_dense_65536, compact_capture_cps_unicode_dense_65536_competitive => (349; "compact-capture", 65536usize, "unicode-dense", "cps", true);
    nullable_capture_selected_background_256, nullable_capture_selected_background_256_competitive => (350; "nullable-capture", 256usize, "background", "selected", true);
    nullable_capture_nfa_background_256, nullable_capture_nfa_background_256_competitive => (351; "nullable-capture", 256usize, "background", "nfa", true);
    nullable_capture_cps_background_256, nullable_capture_cps_background_256_competitive => (352; "nullable-capture", 256usize, "background", "cps", true);
    nullable_capture_selected_sparse_256, nullable_capture_selected_sparse_256_competitive => (353; "nullable-capture", 256usize, "sparse", "selected", true);
    nullable_capture_nfa_sparse_256, nullable_capture_nfa_sparse_256_competitive => (354; "nullable-capture", 256usize, "sparse", "nfa", true);
    nullable_capture_cps_sparse_256, nullable_capture_cps_sparse_256_competitive => (355; "nullable-capture", 256usize, "sparse", "cps", true);
    nullable_capture_selected_dense_256, nullable_capture_selected_dense_256_competitive => (356; "nullable-capture", 256usize, "dense", "selected", true);
    nullable_capture_nfa_dense_256, nullable_capture_nfa_dense_256_competitive => (357; "nullable-capture", 256usize, "dense", "nfa", true);
    nullable_capture_cps_dense_256, nullable_capture_cps_dense_256_competitive => (358; "nullable-capture", 256usize, "dense", "cps", true);
    nullable_capture_selected_unicode_256, nullable_capture_selected_unicode_256_competitive => (359; "nullable-capture", 256usize, "unicode", "selected", true);
    nullable_capture_nfa_unicode_256, nullable_capture_nfa_unicode_256_competitive => (360; "nullable-capture", 256usize, "unicode", "nfa", true);
    nullable_capture_cps_unicode_256, nullable_capture_cps_unicode_256_competitive => (361; "nullable-capture", 256usize, "unicode", "cps", true);
    nullable_capture_selected_unicode_dense_256, nullable_capture_selected_unicode_dense_256_competitive => (362; "nullable-capture", 256usize, "unicode-dense", "selected", true);
    nullable_capture_nfa_unicode_dense_256, nullable_capture_nfa_unicode_dense_256_competitive => (363; "nullable-capture", 256usize, "unicode-dense", "nfa", true);
    nullable_capture_cps_unicode_dense_256, nullable_capture_cps_unicode_dense_256_competitive => (364; "nullable-capture", 256usize, "unicode-dense", "cps", true);
    nullable_capture_selected_background_257, nullable_capture_selected_background_257_competitive => (365; "nullable-capture", 257usize, "background", "selected", true);
    nullable_capture_nfa_background_257, nullable_capture_nfa_background_257_competitive => (366; "nullable-capture", 257usize, "background", "nfa", true);
    nullable_capture_cps_background_257, nullable_capture_cps_background_257_competitive => (367; "nullable-capture", 257usize, "background", "cps", true);
    nullable_capture_selected_sparse_257, nullable_capture_selected_sparse_257_competitive => (368; "nullable-capture", 257usize, "sparse", "selected", true);
    nullable_capture_nfa_sparse_257, nullable_capture_nfa_sparse_257_competitive => (369; "nullable-capture", 257usize, "sparse", "nfa", true);
    nullable_capture_cps_sparse_257, nullable_capture_cps_sparse_257_competitive => (370; "nullable-capture", 257usize, "sparse", "cps", true);
    nullable_capture_selected_dense_257, nullable_capture_selected_dense_257_competitive => (371; "nullable-capture", 257usize, "dense", "selected", true);
    nullable_capture_nfa_dense_257, nullable_capture_nfa_dense_257_competitive => (372; "nullable-capture", 257usize, "dense", "nfa", true);
    nullable_capture_cps_dense_257, nullable_capture_cps_dense_257_competitive => (373; "nullable-capture", 257usize, "dense", "cps", true);
    nullable_capture_selected_unicode_257, nullable_capture_selected_unicode_257_competitive => (374; "nullable-capture", 257usize, "unicode", "selected", true);
    nullable_capture_nfa_unicode_257, nullable_capture_nfa_unicode_257_competitive => (375; "nullable-capture", 257usize, "unicode", "nfa", true);
    nullable_capture_cps_unicode_257, nullable_capture_cps_unicode_257_competitive => (376; "nullable-capture", 257usize, "unicode", "cps", true);
    nullable_capture_selected_unicode_dense_257, nullable_capture_selected_unicode_dense_257_competitive => (377; "nullable-capture", 257usize, "unicode-dense", "selected", true);
    nullable_capture_nfa_unicode_dense_257, nullable_capture_nfa_unicode_dense_257_competitive => (378; "nullable-capture", 257usize, "unicode-dense", "nfa", true);
    nullable_capture_cps_unicode_dense_257, nullable_capture_cps_unicode_dense_257_competitive => (379; "nullable-capture", 257usize, "unicode-dense", "cps", true);
    nullable_capture_selected_background_4096, nullable_capture_selected_background_4096_competitive => (380; "nullable-capture", 4096usize, "background", "selected", true);
    nullable_capture_nfa_background_4096, nullable_capture_nfa_background_4096_competitive => (381; "nullable-capture", 4096usize, "background", "nfa", true);
    nullable_capture_cps_background_4096, nullable_capture_cps_background_4096_competitive => (382; "nullable-capture", 4096usize, "background", "cps", true);
    nullable_capture_selected_sparse_4096, nullable_capture_selected_sparse_4096_competitive => (383; "nullable-capture", 4096usize, "sparse", "selected", true);
    nullable_capture_nfa_sparse_4096, nullable_capture_nfa_sparse_4096_competitive => (384; "nullable-capture", 4096usize, "sparse", "nfa", true);
    nullable_capture_cps_sparse_4096, nullable_capture_cps_sparse_4096_competitive => (385; "nullable-capture", 4096usize, "sparse", "cps", true);
    nullable_capture_selected_dense_4096, nullable_capture_selected_dense_4096_competitive => (386; "nullable-capture", 4096usize, "dense", "selected", true);
    nullable_capture_nfa_dense_4096, nullable_capture_nfa_dense_4096_competitive => (387; "nullable-capture", 4096usize, "dense", "nfa", true);
    nullable_capture_cps_dense_4096, nullable_capture_cps_dense_4096_competitive => (388; "nullable-capture", 4096usize, "dense", "cps", true);
    nullable_capture_selected_unicode_4096, nullable_capture_selected_unicode_4096_competitive => (389; "nullable-capture", 4096usize, "unicode", "selected", true);
    nullable_capture_nfa_unicode_4096, nullable_capture_nfa_unicode_4096_competitive => (390; "nullable-capture", 4096usize, "unicode", "nfa", true);
    nullable_capture_cps_unicode_4096, nullable_capture_cps_unicode_4096_competitive => (391; "nullable-capture", 4096usize, "unicode", "cps", true);
    nullable_capture_selected_unicode_dense_4096, nullable_capture_selected_unicode_dense_4096_competitive => (392; "nullable-capture", 4096usize, "unicode-dense", "selected", true);
    nullable_capture_nfa_unicode_dense_4096, nullable_capture_nfa_unicode_dense_4096_competitive => (393; "nullable-capture", 4096usize, "unicode-dense", "nfa", true);
    nullable_capture_cps_unicode_dense_4096, nullable_capture_cps_unicode_dense_4096_competitive => (394; "nullable-capture", 4096usize, "unicode-dense", "cps", true);
    nullable_capture_selected_background_4097, nullable_capture_selected_background_4097_competitive => (395; "nullable-capture", 4097usize, "background", "selected", true);
    nullable_capture_nfa_background_4097, nullable_capture_nfa_background_4097_competitive => (396; "nullable-capture", 4097usize, "background", "nfa", true);
    nullable_capture_cps_background_4097, nullable_capture_cps_background_4097_competitive => (397; "nullable-capture", 4097usize, "background", "cps", true);
    nullable_capture_selected_sparse_4097, nullable_capture_selected_sparse_4097_competitive => (398; "nullable-capture", 4097usize, "sparse", "selected", true);
    nullable_capture_nfa_sparse_4097, nullable_capture_nfa_sparse_4097_competitive => (399; "nullable-capture", 4097usize, "sparse", "nfa", true);
    nullable_capture_cps_sparse_4097, nullable_capture_cps_sparse_4097_competitive => (400; "nullable-capture", 4097usize, "sparse", "cps", true);
    nullable_capture_selected_dense_4097, nullable_capture_selected_dense_4097_competitive => (401; "nullable-capture", 4097usize, "dense", "selected", true);
    nullable_capture_nfa_dense_4097, nullable_capture_nfa_dense_4097_competitive => (402; "nullable-capture", 4097usize, "dense", "nfa", true);
    nullable_capture_cps_dense_4097, nullable_capture_cps_dense_4097_competitive => (403; "nullable-capture", 4097usize, "dense", "cps", true);
    nullable_capture_selected_unicode_4097, nullable_capture_selected_unicode_4097_competitive => (404; "nullable-capture", 4097usize, "unicode", "selected", true);
    nullable_capture_nfa_unicode_4097, nullable_capture_nfa_unicode_4097_competitive => (405; "nullable-capture", 4097usize, "unicode", "nfa", true);
    nullable_capture_cps_unicode_4097, nullable_capture_cps_unicode_4097_competitive => (406; "nullable-capture", 4097usize, "unicode", "cps", true);
    nullable_capture_selected_unicode_dense_4097, nullable_capture_selected_unicode_dense_4097_competitive => (407; "nullable-capture", 4097usize, "unicode-dense", "selected", true);
    nullable_capture_nfa_unicode_dense_4097, nullable_capture_nfa_unicode_dense_4097_competitive => (408; "nullable-capture", 4097usize, "unicode-dense", "nfa", true);
    nullable_capture_cps_unicode_dense_4097, nullable_capture_cps_unicode_dense_4097_competitive => (409; "nullable-capture", 4097usize, "unicode-dense", "cps", true);
    nullable_capture_selected_background_65536, nullable_capture_selected_background_65536_competitive => (410; "nullable-capture", 65536usize, "background", "selected", true);
    nullable_capture_nfa_background_65536, nullable_capture_nfa_background_65536_competitive => (411; "nullable-capture", 65536usize, "background", "nfa", true);
    nullable_capture_cps_background_65536, nullable_capture_cps_background_65536_competitive => (412; "nullable-capture", 65536usize, "background", "cps", true);
    nullable_capture_selected_sparse_65536, nullable_capture_selected_sparse_65536_competitive => (413; "nullable-capture", 65536usize, "sparse", "selected", true);
    nullable_capture_nfa_sparse_65536, nullable_capture_nfa_sparse_65536_competitive => (414; "nullable-capture", 65536usize, "sparse", "nfa", true);
    nullable_capture_cps_sparse_65536, nullable_capture_cps_sparse_65536_competitive => (415; "nullable-capture", 65536usize, "sparse", "cps", true);
    nullable_capture_selected_dense_65536, nullable_capture_selected_dense_65536_competitive => (416; "nullable-capture", 65536usize, "dense", "selected", true);
    nullable_capture_nfa_dense_65536, nullable_capture_nfa_dense_65536_competitive => (417; "nullable-capture", 65536usize, "dense", "nfa", true);
    nullable_capture_cps_dense_65536, nullable_capture_cps_dense_65536_competitive => (418; "nullable-capture", 65536usize, "dense", "cps", true);
    nullable_capture_selected_unicode_65536, nullable_capture_selected_unicode_65536_competitive => (419; "nullable-capture", 65536usize, "unicode", "selected", true);
    nullable_capture_nfa_unicode_65536, nullable_capture_nfa_unicode_65536_competitive => (420; "nullable-capture", 65536usize, "unicode", "nfa", true);
    nullable_capture_cps_unicode_65536, nullable_capture_cps_unicode_65536_competitive => (421; "nullable-capture", 65536usize, "unicode", "cps", true);
    nullable_capture_selected_unicode_dense_65536, nullable_capture_selected_unicode_dense_65536_competitive => (422; "nullable-capture", 65536usize, "unicode-dense", "selected", true);
    nullable_capture_nfa_unicode_dense_65536, nullable_capture_nfa_unicode_dense_65536_competitive => (423; "nullable-capture", 65536usize, "unicode-dense", "nfa", true);
    nullable_capture_cps_unicode_dense_65536, nullable_capture_cps_unicode_dense_65536_competitive => (424; "nullable-capture", 65536usize, "unicode-dense", "cps", true);
    floor_assignment_selected_background_256 => (425; "floor-assignment", 256usize, "background", "selected", false);
    floor_assignment_nfa_background_256 => (426; "floor-assignment", 256usize, "background", "nfa", false);
    floor_assignment_cps_background_256 => (427; "floor-assignment", 256usize, "background", "cps", false);
    floor_assignment_selected_sparse_256 => (428; "floor-assignment", 256usize, "sparse", "selected", false);
    floor_assignment_nfa_sparse_256 => (429; "floor-assignment", 256usize, "sparse", "nfa", false);
    floor_assignment_cps_sparse_256 => (430; "floor-assignment", 256usize, "sparse", "cps", false);
    floor_assignment_selected_dense_256 => (431; "floor-assignment", 256usize, "dense", "selected", false);
    floor_assignment_nfa_dense_256 => (432; "floor-assignment", 256usize, "dense", "nfa", false);
    floor_assignment_cps_dense_256 => (433; "floor-assignment", 256usize, "dense", "cps", false);
    floor_assignment_selected_unicode_256 => (434; "floor-assignment", 256usize, "unicode", "selected", false);
    floor_assignment_nfa_unicode_256 => (435; "floor-assignment", 256usize, "unicode", "nfa", false);
    floor_assignment_cps_unicode_256 => (436; "floor-assignment", 256usize, "unicode", "cps", false);
    floor_assignment_selected_unicode_dense_256 => (437; "floor-assignment", 256usize, "unicode-dense", "selected", false);
    floor_assignment_nfa_unicode_dense_256 => (438; "floor-assignment", 256usize, "unicode-dense", "nfa", false);
    floor_assignment_cps_unicode_dense_256 => (439; "floor-assignment", 256usize, "unicode-dense", "cps", false);
    floor_assignment_selected_background_257 => (440; "floor-assignment", 257usize, "background", "selected", false);
    floor_assignment_nfa_background_257 => (441; "floor-assignment", 257usize, "background", "nfa", false);
    floor_assignment_cps_background_257 => (442; "floor-assignment", 257usize, "background", "cps", false);
    floor_assignment_selected_sparse_257 => (443; "floor-assignment", 257usize, "sparse", "selected", false);
    floor_assignment_nfa_sparse_257 => (444; "floor-assignment", 257usize, "sparse", "nfa", false);
    floor_assignment_cps_sparse_257 => (445; "floor-assignment", 257usize, "sparse", "cps", false);
    floor_assignment_selected_dense_257 => (446; "floor-assignment", 257usize, "dense", "selected", false);
    floor_assignment_nfa_dense_257 => (447; "floor-assignment", 257usize, "dense", "nfa", false);
    floor_assignment_cps_dense_257 => (448; "floor-assignment", 257usize, "dense", "cps", false);
    floor_assignment_selected_unicode_257 => (449; "floor-assignment", 257usize, "unicode", "selected", false);
    floor_assignment_nfa_unicode_257 => (450; "floor-assignment", 257usize, "unicode", "nfa", false);
    floor_assignment_cps_unicode_257 => (451; "floor-assignment", 257usize, "unicode", "cps", false);
    floor_assignment_selected_unicode_dense_257 => (452; "floor-assignment", 257usize, "unicode-dense", "selected", false);
    floor_assignment_nfa_unicode_dense_257 => (453; "floor-assignment", 257usize, "unicode-dense", "nfa", false);
    floor_assignment_cps_unicode_dense_257 => (454; "floor-assignment", 257usize, "unicode-dense", "cps", false);
    floor_assignment_selected_background_4096 => (455; "floor-assignment", 4096usize, "background", "selected", false);
    floor_assignment_nfa_background_4096 => (456; "floor-assignment", 4096usize, "background", "nfa", false);
    floor_assignment_cps_background_4096 => (457; "floor-assignment", 4096usize, "background", "cps", false);
    floor_assignment_selected_sparse_4096 => (458; "floor-assignment", 4096usize, "sparse", "selected", false);
    floor_assignment_nfa_sparse_4096 => (459; "floor-assignment", 4096usize, "sparse", "nfa", false);
    floor_assignment_cps_sparse_4096 => (460; "floor-assignment", 4096usize, "sparse", "cps", false);
    floor_assignment_selected_dense_4096 => (461; "floor-assignment", 4096usize, "dense", "selected", false);
    floor_assignment_nfa_dense_4096 => (462; "floor-assignment", 4096usize, "dense", "nfa", false);
    floor_assignment_cps_dense_4096 => (463; "floor-assignment", 4096usize, "dense", "cps", false);
    floor_assignment_selected_unicode_4096 => (464; "floor-assignment", 4096usize, "unicode", "selected", false);
    floor_assignment_nfa_unicode_4096 => (465; "floor-assignment", 4096usize, "unicode", "nfa", false);
    floor_assignment_cps_unicode_4096 => (466; "floor-assignment", 4096usize, "unicode", "cps", false);
    floor_assignment_selected_unicode_dense_4096 => (467; "floor-assignment", 4096usize, "unicode-dense", "selected", false);
    floor_assignment_nfa_unicode_dense_4096 => (468; "floor-assignment", 4096usize, "unicode-dense", "nfa", false);
    floor_assignment_cps_unicode_dense_4096 => (469; "floor-assignment", 4096usize, "unicode-dense", "cps", false);
    floor_assignment_selected_background_4097 => (470; "floor-assignment", 4097usize, "background", "selected", false);
    floor_assignment_nfa_background_4097 => (471; "floor-assignment", 4097usize, "background", "nfa", false);
    floor_assignment_cps_background_4097 => (472; "floor-assignment", 4097usize, "background", "cps", false);
    floor_assignment_selected_sparse_4097 => (473; "floor-assignment", 4097usize, "sparse", "selected", false);
    floor_assignment_nfa_sparse_4097 => (474; "floor-assignment", 4097usize, "sparse", "nfa", false);
    floor_assignment_cps_sparse_4097 => (475; "floor-assignment", 4097usize, "sparse", "cps", false);
    floor_assignment_selected_dense_4097 => (476; "floor-assignment", 4097usize, "dense", "selected", false);
    floor_assignment_nfa_dense_4097 => (477; "floor-assignment", 4097usize, "dense", "nfa", false);
    floor_assignment_cps_dense_4097 => (478; "floor-assignment", 4097usize, "dense", "cps", false);
    floor_assignment_selected_unicode_4097 => (479; "floor-assignment", 4097usize, "unicode", "selected", false);
    floor_assignment_nfa_unicode_4097 => (480; "floor-assignment", 4097usize, "unicode", "nfa", false);
    floor_assignment_cps_unicode_4097 => (481; "floor-assignment", 4097usize, "unicode", "cps", false);
    floor_assignment_selected_unicode_dense_4097 => (482; "floor-assignment", 4097usize, "unicode-dense", "selected", false);
    floor_assignment_nfa_unicode_dense_4097 => (483; "floor-assignment", 4097usize, "unicode-dense", "nfa", false);
    floor_assignment_cps_unicode_dense_4097 => (484; "floor-assignment", 4097usize, "unicode-dense", "cps", false);
    floor_assignment_selected_background_65536 => (485; "floor-assignment", 65536usize, "background", "selected", false);
    floor_assignment_nfa_background_65536 => (486; "floor-assignment", 65536usize, "background", "nfa", false);
    floor_assignment_cps_background_65536 => (487; "floor-assignment", 65536usize, "background", "cps", false);
    floor_assignment_selected_sparse_65536 => (488; "floor-assignment", 65536usize, "sparse", "selected", false);
    floor_assignment_nfa_sparse_65536 => (489; "floor-assignment", 65536usize, "sparse", "nfa", false);
    floor_assignment_cps_sparse_65536 => (490; "floor-assignment", 65536usize, "sparse", "cps", false);
    floor_assignment_selected_dense_65536 => (491; "floor-assignment", 65536usize, "dense", "selected", false);
    floor_assignment_nfa_dense_65536 => (492; "floor-assignment", 65536usize, "dense", "nfa", false);
    floor_assignment_cps_dense_65536 => (493; "floor-assignment", 65536usize, "dense", "cps", false);
    floor_assignment_selected_unicode_65536 => (494; "floor-assignment", 65536usize, "unicode", "selected", false);
    floor_assignment_nfa_unicode_65536 => (495; "floor-assignment", 65536usize, "unicode", "nfa", false);
    floor_assignment_cps_unicode_65536 => (496; "floor-assignment", 65536usize, "unicode", "cps", false);
    floor_assignment_selected_unicode_dense_65536 => (497; "floor-assignment", 65536usize, "unicode-dense", "selected", false);
    floor_assignment_nfa_unicode_dense_65536 => (498; "floor-assignment", 65536usize, "unicode-dense", "nfa", false);
    floor_assignment_cps_unicode_dense_65536 => (499; "floor-assignment", 65536usize, "unicode-dense", "cps", false);
    floor_separator_selected_background_256 => (500; "floor-separator", 256usize, "background", "selected", false);
    floor_separator_nfa_background_256 => (501; "floor-separator", 256usize, "background", "nfa", false);
    floor_separator_cps_background_256 => (502; "floor-separator", 256usize, "background", "cps", false);
    floor_separator_selected_sparse_256 => (503; "floor-separator", 256usize, "sparse", "selected", false);
    floor_separator_nfa_sparse_256 => (504; "floor-separator", 256usize, "sparse", "nfa", false);
    floor_separator_cps_sparse_256 => (505; "floor-separator", 256usize, "sparse", "cps", false);
    floor_separator_selected_dense_256 => (506; "floor-separator", 256usize, "dense", "selected", false);
    floor_separator_nfa_dense_256 => (507; "floor-separator", 256usize, "dense", "nfa", false);
    floor_separator_cps_dense_256 => (508; "floor-separator", 256usize, "dense", "cps", false);
    floor_separator_selected_unicode_256 => (509; "floor-separator", 256usize, "unicode", "selected", false);
    floor_separator_nfa_unicode_256 => (510; "floor-separator", 256usize, "unicode", "nfa", false);
    floor_separator_cps_unicode_256 => (511; "floor-separator", 256usize, "unicode", "cps", false);
    floor_separator_selected_unicode_dense_256 => (512; "floor-separator", 256usize, "unicode-dense", "selected", false);
    floor_separator_nfa_unicode_dense_256 => (513; "floor-separator", 256usize, "unicode-dense", "nfa", false);
    floor_separator_cps_unicode_dense_256 => (514; "floor-separator", 256usize, "unicode-dense", "cps", false);
    floor_separator_selected_background_257 => (515; "floor-separator", 257usize, "background", "selected", false);
    floor_separator_nfa_background_257 => (516; "floor-separator", 257usize, "background", "nfa", false);
    floor_separator_cps_background_257 => (517; "floor-separator", 257usize, "background", "cps", false);
    floor_separator_selected_sparse_257 => (518; "floor-separator", 257usize, "sparse", "selected", false);
    floor_separator_nfa_sparse_257 => (519; "floor-separator", 257usize, "sparse", "nfa", false);
    floor_separator_cps_sparse_257 => (520; "floor-separator", 257usize, "sparse", "cps", false);
    floor_separator_selected_dense_257 => (521; "floor-separator", 257usize, "dense", "selected", false);
    floor_separator_nfa_dense_257 => (522; "floor-separator", 257usize, "dense", "nfa", false);
    floor_separator_cps_dense_257 => (523; "floor-separator", 257usize, "dense", "cps", false);
    floor_separator_selected_unicode_257 => (524; "floor-separator", 257usize, "unicode", "selected", false);
    floor_separator_nfa_unicode_257 => (525; "floor-separator", 257usize, "unicode", "nfa", false);
    floor_separator_cps_unicode_257 => (526; "floor-separator", 257usize, "unicode", "cps", false);
    floor_separator_selected_unicode_dense_257 => (527; "floor-separator", 257usize, "unicode-dense", "selected", false);
    floor_separator_nfa_unicode_dense_257 => (528; "floor-separator", 257usize, "unicode-dense", "nfa", false);
    floor_separator_cps_unicode_dense_257 => (529; "floor-separator", 257usize, "unicode-dense", "cps", false);
    floor_separator_selected_background_4096 => (530; "floor-separator", 4096usize, "background", "selected", false);
    floor_separator_nfa_background_4096 => (531; "floor-separator", 4096usize, "background", "nfa", false);
    floor_separator_cps_background_4096 => (532; "floor-separator", 4096usize, "background", "cps", false);
    floor_separator_selected_sparse_4096 => (533; "floor-separator", 4096usize, "sparse", "selected", false);
    floor_separator_nfa_sparse_4096 => (534; "floor-separator", 4096usize, "sparse", "nfa", false);
    floor_separator_cps_sparse_4096 => (535; "floor-separator", 4096usize, "sparse", "cps", false);
    floor_separator_selected_dense_4096 => (536; "floor-separator", 4096usize, "dense", "selected", false);
    floor_separator_nfa_dense_4096 => (537; "floor-separator", 4096usize, "dense", "nfa", false);
    floor_separator_cps_dense_4096 => (538; "floor-separator", 4096usize, "dense", "cps", false);
    floor_separator_selected_unicode_4096 => (539; "floor-separator", 4096usize, "unicode", "selected", false);
    floor_separator_nfa_unicode_4096 => (540; "floor-separator", 4096usize, "unicode", "nfa", false);
    floor_separator_cps_unicode_4096 => (541; "floor-separator", 4096usize, "unicode", "cps", false);
    floor_separator_selected_unicode_dense_4096 => (542; "floor-separator", 4096usize, "unicode-dense", "selected", false);
    floor_separator_nfa_unicode_dense_4096 => (543; "floor-separator", 4096usize, "unicode-dense", "nfa", false);
    floor_separator_cps_unicode_dense_4096 => (544; "floor-separator", 4096usize, "unicode-dense", "cps", false);
    floor_separator_selected_background_4097 => (545; "floor-separator", 4097usize, "background", "selected", false);
    floor_separator_nfa_background_4097 => (546; "floor-separator", 4097usize, "background", "nfa", false);
    floor_separator_cps_background_4097 => (547; "floor-separator", 4097usize, "background", "cps", false);
    floor_separator_selected_sparse_4097 => (548; "floor-separator", 4097usize, "sparse", "selected", false);
    floor_separator_nfa_sparse_4097 => (549; "floor-separator", 4097usize, "sparse", "nfa", false);
    floor_separator_cps_sparse_4097 => (550; "floor-separator", 4097usize, "sparse", "cps", false);
    floor_separator_selected_dense_4097 => (551; "floor-separator", 4097usize, "dense", "selected", false);
    floor_separator_nfa_dense_4097 => (552; "floor-separator", 4097usize, "dense", "nfa", false);
    floor_separator_cps_dense_4097 => (553; "floor-separator", 4097usize, "dense", "cps", false);
    floor_separator_selected_unicode_4097 => (554; "floor-separator", 4097usize, "unicode", "selected", false);
    floor_separator_nfa_unicode_4097 => (555; "floor-separator", 4097usize, "unicode", "nfa", false);
    floor_separator_cps_unicode_4097 => (556; "floor-separator", 4097usize, "unicode", "cps", false);
    floor_separator_selected_unicode_dense_4097 => (557; "floor-separator", 4097usize, "unicode-dense", "selected", false);
    floor_separator_nfa_unicode_dense_4097 => (558; "floor-separator", 4097usize, "unicode-dense", "nfa", false);
    floor_separator_cps_unicode_dense_4097 => (559; "floor-separator", 4097usize, "unicode-dense", "cps", false);
    floor_separator_selected_background_65536 => (560; "floor-separator", 65536usize, "background", "selected", false);
    floor_separator_nfa_background_65536 => (561; "floor-separator", 65536usize, "background", "nfa", false);
    floor_separator_cps_background_65536 => (562; "floor-separator", 65536usize, "background", "cps", false);
    floor_separator_selected_sparse_65536 => (563; "floor-separator", 65536usize, "sparse", "selected", false);
    floor_separator_nfa_sparse_65536 => (564; "floor-separator", 65536usize, "sparse", "nfa", false);
    floor_separator_cps_sparse_65536 => (565; "floor-separator", 65536usize, "sparse", "cps", false);
    floor_separator_selected_dense_65536 => (566; "floor-separator", 65536usize, "dense", "selected", false);
    floor_separator_nfa_dense_65536 => (567; "floor-separator", 65536usize, "dense", "nfa", false);
    floor_separator_cps_dense_65536 => (568; "floor-separator", 65536usize, "dense", "cps", false);
    floor_separator_selected_unicode_65536 => (569; "floor-separator", 65536usize, "unicode", "selected", false);
    floor_separator_nfa_unicode_65536 => (570; "floor-separator", 65536usize, "unicode", "nfa", false);
    floor_separator_cps_unicode_65536 => (571; "floor-separator", 65536usize, "unicode", "cps", false);
    floor_separator_selected_unicode_dense_65536 => (572; "floor-separator", 65536usize, "unicode-dense", "selected", false);
    floor_separator_nfa_unicode_dense_65536 => (573; "floor-separator", 65536usize, "unicode-dense", "nfa", false);
    floor_separator_cps_unicode_dense_65536 => (574; "floor-separator", 65536usize, "unicode-dense", "cps", false);
    floor_fixed_selected_background_256 => (575; "floor-fixed", 256usize, "background", "selected", false);
    floor_fixed_nfa_background_256 => (576; "floor-fixed", 256usize, "background", "nfa", false);
    floor_fixed_cps_background_256 => (577; "floor-fixed", 256usize, "background", "cps", false);
    floor_fixed_selected_sparse_256 => (578; "floor-fixed", 256usize, "sparse", "selected", false);
    floor_fixed_nfa_sparse_256 => (579; "floor-fixed", 256usize, "sparse", "nfa", false);
    floor_fixed_cps_sparse_256 => (580; "floor-fixed", 256usize, "sparse", "cps", false);
    floor_fixed_selected_dense_256 => (581; "floor-fixed", 256usize, "dense", "selected", false);
    floor_fixed_nfa_dense_256 => (582; "floor-fixed", 256usize, "dense", "nfa", false);
    floor_fixed_cps_dense_256 => (583; "floor-fixed", 256usize, "dense", "cps", false);
    floor_fixed_selected_unicode_256 => (584; "floor-fixed", 256usize, "unicode", "selected", false);
    floor_fixed_nfa_unicode_256 => (585; "floor-fixed", 256usize, "unicode", "nfa", false);
    floor_fixed_cps_unicode_256 => (586; "floor-fixed", 256usize, "unicode", "cps", false);
    floor_fixed_selected_unicode_dense_256 => (587; "floor-fixed", 256usize, "unicode-dense", "selected", false);
    floor_fixed_nfa_unicode_dense_256 => (588; "floor-fixed", 256usize, "unicode-dense", "nfa", false);
    floor_fixed_cps_unicode_dense_256 => (589; "floor-fixed", 256usize, "unicode-dense", "cps", false);
    floor_fixed_selected_background_257 => (590; "floor-fixed", 257usize, "background", "selected", false);
    floor_fixed_nfa_background_257 => (591; "floor-fixed", 257usize, "background", "nfa", false);
    floor_fixed_cps_background_257 => (592; "floor-fixed", 257usize, "background", "cps", false);
    floor_fixed_selected_sparse_257 => (593; "floor-fixed", 257usize, "sparse", "selected", false);
    floor_fixed_nfa_sparse_257 => (594; "floor-fixed", 257usize, "sparse", "nfa", false);
    floor_fixed_cps_sparse_257 => (595; "floor-fixed", 257usize, "sparse", "cps", false);
    floor_fixed_selected_dense_257 => (596; "floor-fixed", 257usize, "dense", "selected", false);
    floor_fixed_nfa_dense_257 => (597; "floor-fixed", 257usize, "dense", "nfa", false);
    floor_fixed_cps_dense_257 => (598; "floor-fixed", 257usize, "dense", "cps", false);
    floor_fixed_selected_unicode_257 => (599; "floor-fixed", 257usize, "unicode", "selected", false);
    floor_fixed_nfa_unicode_257 => (600; "floor-fixed", 257usize, "unicode", "nfa", false);
    floor_fixed_cps_unicode_257 => (601; "floor-fixed", 257usize, "unicode", "cps", false);
    floor_fixed_selected_unicode_dense_257 => (602; "floor-fixed", 257usize, "unicode-dense", "selected", false);
    floor_fixed_nfa_unicode_dense_257 => (603; "floor-fixed", 257usize, "unicode-dense", "nfa", false);
    floor_fixed_cps_unicode_dense_257 => (604; "floor-fixed", 257usize, "unicode-dense", "cps", false);
    floor_fixed_selected_background_4096 => (605; "floor-fixed", 4096usize, "background", "selected", false);
    floor_fixed_nfa_background_4096 => (606; "floor-fixed", 4096usize, "background", "nfa", false);
    floor_fixed_cps_background_4096 => (607; "floor-fixed", 4096usize, "background", "cps", false);
    floor_fixed_selected_sparse_4096 => (608; "floor-fixed", 4096usize, "sparse", "selected", false);
    floor_fixed_nfa_sparse_4096 => (609; "floor-fixed", 4096usize, "sparse", "nfa", false);
    floor_fixed_cps_sparse_4096 => (610; "floor-fixed", 4096usize, "sparse", "cps", false);
    floor_fixed_selected_dense_4096 => (611; "floor-fixed", 4096usize, "dense", "selected", false);
    floor_fixed_nfa_dense_4096 => (612; "floor-fixed", 4096usize, "dense", "nfa", false);
    floor_fixed_cps_dense_4096 => (613; "floor-fixed", 4096usize, "dense", "cps", false);
    floor_fixed_selected_unicode_4096 => (614; "floor-fixed", 4096usize, "unicode", "selected", false);
    floor_fixed_nfa_unicode_4096 => (615; "floor-fixed", 4096usize, "unicode", "nfa", false);
    floor_fixed_cps_unicode_4096 => (616; "floor-fixed", 4096usize, "unicode", "cps", false);
    floor_fixed_selected_unicode_dense_4096 => (617; "floor-fixed", 4096usize, "unicode-dense", "selected", false);
    floor_fixed_nfa_unicode_dense_4096 => (618; "floor-fixed", 4096usize, "unicode-dense", "nfa", false);
    floor_fixed_cps_unicode_dense_4096 => (619; "floor-fixed", 4096usize, "unicode-dense", "cps", false);
    floor_fixed_selected_background_4097 => (620; "floor-fixed", 4097usize, "background", "selected", false);
    floor_fixed_nfa_background_4097 => (621; "floor-fixed", 4097usize, "background", "nfa", false);
    floor_fixed_cps_background_4097 => (622; "floor-fixed", 4097usize, "background", "cps", false);
    floor_fixed_selected_sparse_4097 => (623; "floor-fixed", 4097usize, "sparse", "selected", false);
    floor_fixed_nfa_sparse_4097 => (624; "floor-fixed", 4097usize, "sparse", "nfa", false);
    floor_fixed_cps_sparse_4097 => (625; "floor-fixed", 4097usize, "sparse", "cps", false);
    floor_fixed_selected_dense_4097 => (626; "floor-fixed", 4097usize, "dense", "selected", false);
    floor_fixed_nfa_dense_4097 => (627; "floor-fixed", 4097usize, "dense", "nfa", false);
    floor_fixed_cps_dense_4097 => (628; "floor-fixed", 4097usize, "dense", "cps", false);
    floor_fixed_selected_unicode_4097 => (629; "floor-fixed", 4097usize, "unicode", "selected", false);
    floor_fixed_nfa_unicode_4097 => (630; "floor-fixed", 4097usize, "unicode", "nfa", false);
    floor_fixed_cps_unicode_4097 => (631; "floor-fixed", 4097usize, "unicode", "cps", false);
    floor_fixed_selected_unicode_dense_4097 => (632; "floor-fixed", 4097usize, "unicode-dense", "selected", false);
    floor_fixed_nfa_unicode_dense_4097 => (633; "floor-fixed", 4097usize, "unicode-dense", "nfa", false);
    floor_fixed_cps_unicode_dense_4097 => (634; "floor-fixed", 4097usize, "unicode-dense", "cps", false);
    floor_fixed_selected_background_65536 => (635; "floor-fixed", 65536usize, "background", "selected", false);
    floor_fixed_nfa_background_65536 => (636; "floor-fixed", 65536usize, "background", "nfa", false);
    floor_fixed_cps_background_65536 => (637; "floor-fixed", 65536usize, "background", "cps", false);
    floor_fixed_selected_sparse_65536 => (638; "floor-fixed", 65536usize, "sparse", "selected", false);
    floor_fixed_nfa_sparse_65536 => (639; "floor-fixed", 65536usize, "sparse", "nfa", false);
    floor_fixed_cps_sparse_65536 => (640; "floor-fixed", 65536usize, "sparse", "cps", false);
    floor_fixed_selected_dense_65536 => (641; "floor-fixed", 65536usize, "dense", "selected", false);
    floor_fixed_nfa_dense_65536 => (642; "floor-fixed", 65536usize, "dense", "nfa", false);
    floor_fixed_cps_dense_65536 => (643; "floor-fixed", 65536usize, "dense", "cps", false);
    floor_fixed_selected_unicode_65536 => (644; "floor-fixed", 65536usize, "unicode", "selected", false);
    floor_fixed_nfa_unicode_65536 => (645; "floor-fixed", 65536usize, "unicode", "nfa", false);
    floor_fixed_cps_unicode_65536 => (646; "floor-fixed", 65536usize, "unicode", "cps", false);
    floor_fixed_selected_unicode_dense_65536 => (647; "floor-fixed", 65536usize, "unicode-dense", "selected", false);
    floor_fixed_nfa_unicode_dense_65536 => (648; "floor-fixed", 65536usize, "unicode-dense", "nfa", false);
    floor_fixed_cps_unicode_dense_65536 => (649; "floor-fixed", 65536usize, "unicode-dense", "cps", false);
    floor_partition_selected_background_256 => (650; "floor-partition", 256usize, "background", "selected", false);
    floor_partition_nfa_background_256 => (651; "floor-partition", 256usize, "background", "nfa", false);
    floor_partition_cps_background_256 => (652; "floor-partition", 256usize, "background", "cps", false);
    floor_partition_selected_sparse_256 => (653; "floor-partition", 256usize, "sparse", "selected", false);
    floor_partition_nfa_sparse_256 => (654; "floor-partition", 256usize, "sparse", "nfa", false);
    floor_partition_cps_sparse_256 => (655; "floor-partition", 256usize, "sparse", "cps", false);
    floor_partition_selected_dense_256 => (656; "floor-partition", 256usize, "dense", "selected", false);
    floor_partition_nfa_dense_256 => (657; "floor-partition", 256usize, "dense", "nfa", false);
    floor_partition_cps_dense_256 => (658; "floor-partition", 256usize, "dense", "cps", false);
    floor_partition_selected_unicode_256 => (659; "floor-partition", 256usize, "unicode", "selected", false);
    floor_partition_nfa_unicode_256 => (660; "floor-partition", 256usize, "unicode", "nfa", false);
    floor_partition_cps_unicode_256 => (661; "floor-partition", 256usize, "unicode", "cps", false);
    floor_partition_selected_unicode_dense_256 => (662; "floor-partition", 256usize, "unicode-dense", "selected", false);
    floor_partition_nfa_unicode_dense_256 => (663; "floor-partition", 256usize, "unicode-dense", "nfa", false);
    floor_partition_cps_unicode_dense_256 => (664; "floor-partition", 256usize, "unicode-dense", "cps", false);
    floor_partition_selected_background_257 => (665; "floor-partition", 257usize, "background", "selected", false);
    floor_partition_nfa_background_257 => (666; "floor-partition", 257usize, "background", "nfa", false);
    floor_partition_cps_background_257 => (667; "floor-partition", 257usize, "background", "cps", false);
    floor_partition_selected_sparse_257 => (668; "floor-partition", 257usize, "sparse", "selected", false);
    floor_partition_nfa_sparse_257 => (669; "floor-partition", 257usize, "sparse", "nfa", false);
    floor_partition_cps_sparse_257 => (670; "floor-partition", 257usize, "sparse", "cps", false);
    floor_partition_selected_dense_257 => (671; "floor-partition", 257usize, "dense", "selected", false);
    floor_partition_nfa_dense_257 => (672; "floor-partition", 257usize, "dense", "nfa", false);
    floor_partition_cps_dense_257 => (673; "floor-partition", 257usize, "dense", "cps", false);
    floor_partition_selected_unicode_257 => (674; "floor-partition", 257usize, "unicode", "selected", false);
    floor_partition_nfa_unicode_257 => (675; "floor-partition", 257usize, "unicode", "nfa", false);
    floor_partition_cps_unicode_257 => (676; "floor-partition", 257usize, "unicode", "cps", false);
    floor_partition_selected_unicode_dense_257 => (677; "floor-partition", 257usize, "unicode-dense", "selected", false);
    floor_partition_nfa_unicode_dense_257 => (678; "floor-partition", 257usize, "unicode-dense", "nfa", false);
    floor_partition_cps_unicode_dense_257 => (679; "floor-partition", 257usize, "unicode-dense", "cps", false);
    floor_partition_selected_background_4096 => (680; "floor-partition", 4096usize, "background", "selected", false);
    floor_partition_nfa_background_4096 => (681; "floor-partition", 4096usize, "background", "nfa", false);
    floor_partition_cps_background_4096 => (682; "floor-partition", 4096usize, "background", "cps", false);
    floor_partition_selected_sparse_4096 => (683; "floor-partition", 4096usize, "sparse", "selected", false);
    floor_partition_nfa_sparse_4096 => (684; "floor-partition", 4096usize, "sparse", "nfa", false);
    floor_partition_cps_sparse_4096 => (685; "floor-partition", 4096usize, "sparse", "cps", false);
    floor_partition_selected_dense_4096 => (686; "floor-partition", 4096usize, "dense", "selected", false);
    floor_partition_nfa_dense_4096 => (687; "floor-partition", 4096usize, "dense", "nfa", false);
    floor_partition_cps_dense_4096 => (688; "floor-partition", 4096usize, "dense", "cps", false);
    floor_partition_selected_unicode_4096 => (689; "floor-partition", 4096usize, "unicode", "selected", false);
    floor_partition_nfa_unicode_4096 => (690; "floor-partition", 4096usize, "unicode", "nfa", false);
    floor_partition_cps_unicode_4096 => (691; "floor-partition", 4096usize, "unicode", "cps", false);
    floor_partition_selected_unicode_dense_4096 => (692; "floor-partition", 4096usize, "unicode-dense", "selected", false);
    floor_partition_nfa_unicode_dense_4096 => (693; "floor-partition", 4096usize, "unicode-dense", "nfa", false);
    floor_partition_cps_unicode_dense_4096 => (694; "floor-partition", 4096usize, "unicode-dense", "cps", false);
    floor_partition_selected_background_4097 => (695; "floor-partition", 4097usize, "background", "selected", false);
    floor_partition_nfa_background_4097 => (696; "floor-partition", 4097usize, "background", "nfa", false);
    floor_partition_cps_background_4097 => (697; "floor-partition", 4097usize, "background", "cps", false);
    floor_partition_selected_sparse_4097 => (698; "floor-partition", 4097usize, "sparse", "selected", false);
    floor_partition_nfa_sparse_4097 => (699; "floor-partition", 4097usize, "sparse", "nfa", false);
    floor_partition_cps_sparse_4097 => (700; "floor-partition", 4097usize, "sparse", "cps", false);
    floor_partition_selected_dense_4097 => (701; "floor-partition", 4097usize, "dense", "selected", false);
    floor_partition_nfa_dense_4097 => (702; "floor-partition", 4097usize, "dense", "nfa", false);
    floor_partition_cps_dense_4097 => (703; "floor-partition", 4097usize, "dense", "cps", false);
    floor_partition_selected_unicode_4097 => (704; "floor-partition", 4097usize, "unicode", "selected", false);
    floor_partition_nfa_unicode_4097 => (705; "floor-partition", 4097usize, "unicode", "nfa", false);
    floor_partition_cps_unicode_4097 => (706; "floor-partition", 4097usize, "unicode", "cps", false);
    floor_partition_selected_unicode_dense_4097 => (707; "floor-partition", 4097usize, "unicode-dense", "selected", false);
    floor_partition_nfa_unicode_dense_4097 => (708; "floor-partition", 4097usize, "unicode-dense", "nfa", false);
    floor_partition_cps_unicode_dense_4097 => (709; "floor-partition", 4097usize, "unicode-dense", "cps", false);
    floor_partition_selected_background_65536 => (710; "floor-partition", 65536usize, "background", "selected", false);
    floor_partition_nfa_background_65536 => (711; "floor-partition", 65536usize, "background", "nfa", false);
    floor_partition_cps_background_65536 => (712; "floor-partition", 65536usize, "background", "cps", false);
    floor_partition_selected_sparse_65536 => (713; "floor-partition", 65536usize, "sparse", "selected", false);
    floor_partition_nfa_sparse_65536 => (714; "floor-partition", 65536usize, "sparse", "nfa", false);
    floor_partition_cps_sparse_65536 => (715; "floor-partition", 65536usize, "sparse", "cps", false);
    floor_partition_selected_dense_65536 => (716; "floor-partition", 65536usize, "dense", "selected", false);
    floor_partition_nfa_dense_65536 => (717; "floor-partition", 65536usize, "dense", "nfa", false);
    floor_partition_cps_dense_65536 => (718; "floor-partition", 65536usize, "dense", "cps", false);
    floor_partition_selected_unicode_65536 => (719; "floor-partition", 65536usize, "unicode", "selected", false);
    floor_partition_nfa_unicode_65536 => (720; "floor-partition", 65536usize, "unicode", "nfa", false);
    floor_partition_cps_unicode_65536 => (721; "floor-partition", 65536usize, "unicode", "cps", false);
    floor_partition_selected_unicode_dense_65536 => (722; "floor-partition", 65536usize, "unicode-dense", "selected", false);
    floor_partition_nfa_unicode_dense_65536 => (723; "floor-partition", 65536usize, "unicode-dense", "nfa", false);
    floor_partition_cps_unicode_dense_65536 => (724; "floor-partition", 65536usize, "unicode-dense", "cps", false);
    scanner_short_selected_background_256, scanner_short_selected_background_256_competitive => (725; "scanner-short", 256usize, "background", "selected", true);
    scanner_short_nfa_background_256, scanner_short_nfa_background_256_competitive => (726; "scanner-short", 256usize, "background", "nfa", true);
    scanner_short_cps_background_256, scanner_short_cps_background_256_competitive => (727; "scanner-short", 256usize, "background", "cps", true);
    scanner_short_count_cps_background_256, scanner_short_count_cps_background_256_competitive => (728; "scanner-short", 256usize, "background", "count-cps", true);
    scanner_short_selected_sparse_256, scanner_short_selected_sparse_256_competitive => (729; "scanner-short", 256usize, "sparse", "selected", true);
    scanner_short_nfa_sparse_256, scanner_short_nfa_sparse_256_competitive => (730; "scanner-short", 256usize, "sparse", "nfa", true);
    scanner_short_cps_sparse_256, scanner_short_cps_sparse_256_competitive => (731; "scanner-short", 256usize, "sparse", "cps", true);
    scanner_short_count_cps_sparse_256, scanner_short_count_cps_sparse_256_competitive => (732; "scanner-short", 256usize, "sparse", "count-cps", true);
    scanner_short_selected_dense_256, scanner_short_selected_dense_256_competitive => (733; "scanner-short", 256usize, "dense", "selected", true);
    scanner_short_nfa_dense_256, scanner_short_nfa_dense_256_competitive => (734; "scanner-short", 256usize, "dense", "nfa", true);
    scanner_short_cps_dense_256, scanner_short_cps_dense_256_competitive => (735; "scanner-short", 256usize, "dense", "cps", true);
    scanner_short_count_cps_dense_256, scanner_short_count_cps_dense_256_competitive => (736; "scanner-short", 256usize, "dense", "count-cps", true);
    scanner_short_selected_unicode_256, scanner_short_selected_unicode_256_competitive => (737; "scanner-short", 256usize, "unicode", "selected", true);
    scanner_short_nfa_unicode_256, scanner_short_nfa_unicode_256_competitive => (738; "scanner-short", 256usize, "unicode", "nfa", true);
    scanner_short_cps_unicode_256, scanner_short_cps_unicode_256_competitive => (739; "scanner-short", 256usize, "unicode", "cps", true);
    scanner_short_count_cps_unicode_256, scanner_short_count_cps_unicode_256_competitive => (740; "scanner-short", 256usize, "unicode", "count-cps", true);
    scanner_short_selected_unicode_dense_256, scanner_short_selected_unicode_dense_256_competitive => (741; "scanner-short", 256usize, "unicode-dense", "selected", true);
    scanner_short_nfa_unicode_dense_256, scanner_short_nfa_unicode_dense_256_competitive => (742; "scanner-short", 256usize, "unicode-dense", "nfa", true);
    scanner_short_cps_unicode_dense_256, scanner_short_cps_unicode_dense_256_competitive => (743; "scanner-short", 256usize, "unicode-dense", "cps", true);
    scanner_short_count_cps_unicode_dense_256, scanner_short_count_cps_unicode_dense_256_competitive => (744; "scanner-short", 256usize, "unicode-dense", "count-cps", true);
    scanner_short_selected_prefix_only_256, scanner_short_selected_prefix_only_256_competitive => (745; "scanner-short", 256usize, "prefix-only", "selected", true);
    scanner_short_nfa_prefix_only_256, scanner_short_nfa_prefix_only_256_competitive => (746; "scanner-short", 256usize, "prefix-only", "nfa", true);
    scanner_short_cps_prefix_only_256, scanner_short_cps_prefix_only_256_competitive => (747; "scanner-short", 256usize, "prefix-only", "cps", true);
    scanner_short_count_cps_prefix_only_256, scanner_short_count_cps_prefix_only_256_competitive => (748; "scanner-short", 256usize, "prefix-only", "count-cps", true);
    scanner_short_selected_suffix_only_256, scanner_short_selected_suffix_only_256_competitive => (749; "scanner-short", 256usize, "suffix-only", "selected", true);
    scanner_short_nfa_suffix_only_256, scanner_short_nfa_suffix_only_256_competitive => (750; "scanner-short", 256usize, "suffix-only", "nfa", true);
    scanner_short_cps_suffix_only_256, scanner_short_cps_suffix_only_256_competitive => (751; "scanner-short", 256usize, "suffix-only", "cps", true);
    scanner_short_count_cps_suffix_only_256, scanner_short_count_cps_suffix_only_256_competitive => (752; "scanner-short", 256usize, "suffix-only", "count-cps", true);
    scanner_short_selected_failed_candidates_256, scanner_short_selected_failed_candidates_256_competitive => (753; "scanner-short", 256usize, "failed-candidates", "selected", true);
    scanner_short_nfa_failed_candidates_256, scanner_short_nfa_failed_candidates_256_competitive => (754; "scanner-short", 256usize, "failed-candidates", "nfa", true);
    scanner_short_cps_failed_candidates_256, scanner_short_cps_failed_candidates_256_competitive => (755; "scanner-short", 256usize, "failed-candidates", "cps", true);
    scanner_short_count_cps_failed_candidates_256, scanner_short_count_cps_failed_candidates_256_competitive => (756; "scanner-short", 256usize, "failed-candidates", "count-cps", true);
    scanner_short_selected_long_decoys_256, scanner_short_selected_long_decoys_256_competitive => (757; "scanner-short", 256usize, "long-decoys", "selected", true);
    scanner_short_nfa_long_decoys_256, scanner_short_nfa_long_decoys_256_competitive => (758; "scanner-short", 256usize, "long-decoys", "nfa", true);
    scanner_short_cps_long_decoys_256, scanner_short_cps_long_decoys_256_competitive => (759; "scanner-short", 256usize, "long-decoys", "cps", true);
    scanner_short_count_cps_long_decoys_256, scanner_short_count_cps_long_decoys_256_competitive => (760; "scanner-short", 256usize, "long-decoys", "count-cps", true);
    scanner_short_selected_mixed_decoys_256, scanner_short_selected_mixed_decoys_256_competitive => (761; "scanner-short", 256usize, "mixed-decoys", "selected", true);
    scanner_short_nfa_mixed_decoys_256, scanner_short_nfa_mixed_decoys_256_competitive => (762; "scanner-short", 256usize, "mixed-decoys", "nfa", true);
    scanner_short_cps_mixed_decoys_256, scanner_short_cps_mixed_decoys_256_competitive => (763; "scanner-short", 256usize, "mixed-decoys", "cps", true);
    scanner_short_count_cps_mixed_decoys_256, scanner_short_count_cps_mixed_decoys_256_competitive => (764; "scanner-short", 256usize, "mixed-decoys", "count-cps", true);
    scanner_short_selected_background_257, scanner_short_selected_background_257_competitive => (765; "scanner-short", 257usize, "background", "selected", true);
    scanner_short_nfa_background_257, scanner_short_nfa_background_257_competitive => (766; "scanner-short", 257usize, "background", "nfa", true);
    scanner_short_cps_background_257, scanner_short_cps_background_257_competitive => (767; "scanner-short", 257usize, "background", "cps", true);
    scanner_short_count_cps_background_257, scanner_short_count_cps_background_257_competitive => (768; "scanner-short", 257usize, "background", "count-cps", true);
    scanner_short_selected_sparse_257, scanner_short_selected_sparse_257_competitive => (769; "scanner-short", 257usize, "sparse", "selected", true);
    scanner_short_nfa_sparse_257, scanner_short_nfa_sparse_257_competitive => (770; "scanner-short", 257usize, "sparse", "nfa", true);
    scanner_short_cps_sparse_257, scanner_short_cps_sparse_257_competitive => (771; "scanner-short", 257usize, "sparse", "cps", true);
    scanner_short_count_cps_sparse_257, scanner_short_count_cps_sparse_257_competitive => (772; "scanner-short", 257usize, "sparse", "count-cps", true);
    scanner_short_selected_dense_257, scanner_short_selected_dense_257_competitive => (773; "scanner-short", 257usize, "dense", "selected", true);
    scanner_short_nfa_dense_257, scanner_short_nfa_dense_257_competitive => (774; "scanner-short", 257usize, "dense", "nfa", true);
    scanner_short_cps_dense_257, scanner_short_cps_dense_257_competitive => (775; "scanner-short", 257usize, "dense", "cps", true);
    scanner_short_count_cps_dense_257, scanner_short_count_cps_dense_257_competitive => (776; "scanner-short", 257usize, "dense", "count-cps", true);
    scanner_short_selected_unicode_257, scanner_short_selected_unicode_257_competitive => (777; "scanner-short", 257usize, "unicode", "selected", true);
    scanner_short_nfa_unicode_257, scanner_short_nfa_unicode_257_competitive => (778; "scanner-short", 257usize, "unicode", "nfa", true);
    scanner_short_cps_unicode_257, scanner_short_cps_unicode_257_competitive => (779; "scanner-short", 257usize, "unicode", "cps", true);
    scanner_short_count_cps_unicode_257, scanner_short_count_cps_unicode_257_competitive => (780; "scanner-short", 257usize, "unicode", "count-cps", true);
    scanner_short_selected_unicode_dense_257, scanner_short_selected_unicode_dense_257_competitive => (781; "scanner-short", 257usize, "unicode-dense", "selected", true);
    scanner_short_nfa_unicode_dense_257, scanner_short_nfa_unicode_dense_257_competitive => (782; "scanner-short", 257usize, "unicode-dense", "nfa", true);
    scanner_short_cps_unicode_dense_257, scanner_short_cps_unicode_dense_257_competitive => (783; "scanner-short", 257usize, "unicode-dense", "cps", true);
    scanner_short_count_cps_unicode_dense_257, scanner_short_count_cps_unicode_dense_257_competitive => (784; "scanner-short", 257usize, "unicode-dense", "count-cps", true);
    scanner_short_selected_prefix_only_257, scanner_short_selected_prefix_only_257_competitive => (785; "scanner-short", 257usize, "prefix-only", "selected", true);
    scanner_short_nfa_prefix_only_257, scanner_short_nfa_prefix_only_257_competitive => (786; "scanner-short", 257usize, "prefix-only", "nfa", true);
    scanner_short_cps_prefix_only_257, scanner_short_cps_prefix_only_257_competitive => (787; "scanner-short", 257usize, "prefix-only", "cps", true);
    scanner_short_count_cps_prefix_only_257, scanner_short_count_cps_prefix_only_257_competitive => (788; "scanner-short", 257usize, "prefix-only", "count-cps", true);
    scanner_short_selected_suffix_only_257, scanner_short_selected_suffix_only_257_competitive => (789; "scanner-short", 257usize, "suffix-only", "selected", true);
    scanner_short_nfa_suffix_only_257, scanner_short_nfa_suffix_only_257_competitive => (790; "scanner-short", 257usize, "suffix-only", "nfa", true);
    scanner_short_cps_suffix_only_257, scanner_short_cps_suffix_only_257_competitive => (791; "scanner-short", 257usize, "suffix-only", "cps", true);
    scanner_short_count_cps_suffix_only_257, scanner_short_count_cps_suffix_only_257_competitive => (792; "scanner-short", 257usize, "suffix-only", "count-cps", true);
    scanner_short_selected_failed_candidates_257, scanner_short_selected_failed_candidates_257_competitive => (793; "scanner-short", 257usize, "failed-candidates", "selected", true);
    scanner_short_nfa_failed_candidates_257, scanner_short_nfa_failed_candidates_257_competitive => (794; "scanner-short", 257usize, "failed-candidates", "nfa", true);
    scanner_short_cps_failed_candidates_257, scanner_short_cps_failed_candidates_257_competitive => (795; "scanner-short", 257usize, "failed-candidates", "cps", true);
    scanner_short_count_cps_failed_candidates_257, scanner_short_count_cps_failed_candidates_257_competitive => (796; "scanner-short", 257usize, "failed-candidates", "count-cps", true);
    scanner_short_selected_long_decoys_257, scanner_short_selected_long_decoys_257_competitive => (797; "scanner-short", 257usize, "long-decoys", "selected", true);
    scanner_short_nfa_long_decoys_257, scanner_short_nfa_long_decoys_257_competitive => (798; "scanner-short", 257usize, "long-decoys", "nfa", true);
    scanner_short_cps_long_decoys_257, scanner_short_cps_long_decoys_257_competitive => (799; "scanner-short", 257usize, "long-decoys", "cps", true);
    scanner_short_count_cps_long_decoys_257, scanner_short_count_cps_long_decoys_257_competitive => (800; "scanner-short", 257usize, "long-decoys", "count-cps", true);
    scanner_short_selected_mixed_decoys_257, scanner_short_selected_mixed_decoys_257_competitive => (801; "scanner-short", 257usize, "mixed-decoys", "selected", true);
    scanner_short_nfa_mixed_decoys_257, scanner_short_nfa_mixed_decoys_257_competitive => (802; "scanner-short", 257usize, "mixed-decoys", "nfa", true);
    scanner_short_cps_mixed_decoys_257, scanner_short_cps_mixed_decoys_257_competitive => (803; "scanner-short", 257usize, "mixed-decoys", "cps", true);
    scanner_short_count_cps_mixed_decoys_257, scanner_short_count_cps_mixed_decoys_257_competitive => (804; "scanner-short", 257usize, "mixed-decoys", "count-cps", true);
    scanner_short_selected_background_4096, scanner_short_selected_background_4096_competitive => (805; "scanner-short", 4096usize, "background", "selected", true);
    scanner_short_nfa_background_4096, scanner_short_nfa_background_4096_competitive => (806; "scanner-short", 4096usize, "background", "nfa", true);
    scanner_short_cps_background_4096, scanner_short_cps_background_4096_competitive => (807; "scanner-short", 4096usize, "background", "cps", true);
    scanner_short_count_cps_background_4096, scanner_short_count_cps_background_4096_competitive => (808; "scanner-short", 4096usize, "background", "count-cps", true);
    scanner_short_selected_sparse_4096, scanner_short_selected_sparse_4096_competitive => (809; "scanner-short", 4096usize, "sparse", "selected", true);
    scanner_short_nfa_sparse_4096, scanner_short_nfa_sparse_4096_competitive => (810; "scanner-short", 4096usize, "sparse", "nfa", true);
    scanner_short_cps_sparse_4096, scanner_short_cps_sparse_4096_competitive => (811; "scanner-short", 4096usize, "sparse", "cps", true);
    scanner_short_count_cps_sparse_4096, scanner_short_count_cps_sparse_4096_competitive => (812; "scanner-short", 4096usize, "sparse", "count-cps", true);
    scanner_short_selected_dense_4096, scanner_short_selected_dense_4096_competitive => (813; "scanner-short", 4096usize, "dense", "selected", true);
    scanner_short_nfa_dense_4096, scanner_short_nfa_dense_4096_competitive => (814; "scanner-short", 4096usize, "dense", "nfa", true);
    scanner_short_cps_dense_4096, scanner_short_cps_dense_4096_competitive => (815; "scanner-short", 4096usize, "dense", "cps", true);
    scanner_short_count_cps_dense_4096, scanner_short_count_cps_dense_4096_competitive => (816; "scanner-short", 4096usize, "dense", "count-cps", true);
    scanner_short_selected_unicode_4096, scanner_short_selected_unicode_4096_competitive => (817; "scanner-short", 4096usize, "unicode", "selected", true);
    scanner_short_nfa_unicode_4096, scanner_short_nfa_unicode_4096_competitive => (818; "scanner-short", 4096usize, "unicode", "nfa", true);
    scanner_short_cps_unicode_4096, scanner_short_cps_unicode_4096_competitive => (819; "scanner-short", 4096usize, "unicode", "cps", true);
    scanner_short_count_cps_unicode_4096, scanner_short_count_cps_unicode_4096_competitive => (820; "scanner-short", 4096usize, "unicode", "count-cps", true);
    scanner_short_selected_unicode_dense_4096, scanner_short_selected_unicode_dense_4096_competitive => (821; "scanner-short", 4096usize, "unicode-dense", "selected", true);
    scanner_short_nfa_unicode_dense_4096, scanner_short_nfa_unicode_dense_4096_competitive => (822; "scanner-short", 4096usize, "unicode-dense", "nfa", true);
    scanner_short_cps_unicode_dense_4096, scanner_short_cps_unicode_dense_4096_competitive => (823; "scanner-short", 4096usize, "unicode-dense", "cps", true);
    scanner_short_count_cps_unicode_dense_4096, scanner_short_count_cps_unicode_dense_4096_competitive => (824; "scanner-short", 4096usize, "unicode-dense", "count-cps", true);
    scanner_short_selected_prefix_only_4096, scanner_short_selected_prefix_only_4096_competitive => (825; "scanner-short", 4096usize, "prefix-only", "selected", true);
    scanner_short_nfa_prefix_only_4096, scanner_short_nfa_prefix_only_4096_competitive => (826; "scanner-short", 4096usize, "prefix-only", "nfa", true);
    scanner_short_cps_prefix_only_4096, scanner_short_cps_prefix_only_4096_competitive => (827; "scanner-short", 4096usize, "prefix-only", "cps", true);
    scanner_short_count_cps_prefix_only_4096, scanner_short_count_cps_prefix_only_4096_competitive => (828; "scanner-short", 4096usize, "prefix-only", "count-cps", true);
    scanner_short_selected_suffix_only_4096, scanner_short_selected_suffix_only_4096_competitive => (829; "scanner-short", 4096usize, "suffix-only", "selected", true);
    scanner_short_nfa_suffix_only_4096, scanner_short_nfa_suffix_only_4096_competitive => (830; "scanner-short", 4096usize, "suffix-only", "nfa", true);
    scanner_short_cps_suffix_only_4096, scanner_short_cps_suffix_only_4096_competitive => (831; "scanner-short", 4096usize, "suffix-only", "cps", true);
    scanner_short_count_cps_suffix_only_4096, scanner_short_count_cps_suffix_only_4096_competitive => (832; "scanner-short", 4096usize, "suffix-only", "count-cps", true);
    scanner_short_selected_failed_candidates_4096, scanner_short_selected_failed_candidates_4096_competitive => (833; "scanner-short", 4096usize, "failed-candidates", "selected", true);
    scanner_short_nfa_failed_candidates_4096, scanner_short_nfa_failed_candidates_4096_competitive => (834; "scanner-short", 4096usize, "failed-candidates", "nfa", true);
    scanner_short_cps_failed_candidates_4096, scanner_short_cps_failed_candidates_4096_competitive => (835; "scanner-short", 4096usize, "failed-candidates", "cps", true);
    scanner_short_count_cps_failed_candidates_4096, scanner_short_count_cps_failed_candidates_4096_competitive => (836; "scanner-short", 4096usize, "failed-candidates", "count-cps", true);
    scanner_short_selected_long_decoys_4096, scanner_short_selected_long_decoys_4096_competitive => (837; "scanner-short", 4096usize, "long-decoys", "selected", true);
    scanner_short_nfa_long_decoys_4096, scanner_short_nfa_long_decoys_4096_competitive => (838; "scanner-short", 4096usize, "long-decoys", "nfa", true);
    scanner_short_cps_long_decoys_4096, scanner_short_cps_long_decoys_4096_competitive => (839; "scanner-short", 4096usize, "long-decoys", "cps", true);
    scanner_short_count_cps_long_decoys_4096, scanner_short_count_cps_long_decoys_4096_competitive => (840; "scanner-short", 4096usize, "long-decoys", "count-cps", true);
    scanner_short_selected_mixed_decoys_4096, scanner_short_selected_mixed_decoys_4096_competitive => (841; "scanner-short", 4096usize, "mixed-decoys", "selected", true);
    scanner_short_nfa_mixed_decoys_4096, scanner_short_nfa_mixed_decoys_4096_competitive => (842; "scanner-short", 4096usize, "mixed-decoys", "nfa", true);
    scanner_short_cps_mixed_decoys_4096, scanner_short_cps_mixed_decoys_4096_competitive => (843; "scanner-short", 4096usize, "mixed-decoys", "cps", true);
    scanner_short_count_cps_mixed_decoys_4096, scanner_short_count_cps_mixed_decoys_4096_competitive => (844; "scanner-short", 4096usize, "mixed-decoys", "count-cps", true);
    scanner_short_selected_background_4097, scanner_short_selected_background_4097_competitive => (845; "scanner-short", 4097usize, "background", "selected", true);
    scanner_short_nfa_background_4097, scanner_short_nfa_background_4097_competitive => (846; "scanner-short", 4097usize, "background", "nfa", true);
    scanner_short_cps_background_4097, scanner_short_cps_background_4097_competitive => (847; "scanner-short", 4097usize, "background", "cps", true);
    scanner_short_count_cps_background_4097, scanner_short_count_cps_background_4097_competitive => (848; "scanner-short", 4097usize, "background", "count-cps", true);
    scanner_short_selected_sparse_4097, scanner_short_selected_sparse_4097_competitive => (849; "scanner-short", 4097usize, "sparse", "selected", true);
    scanner_short_nfa_sparse_4097, scanner_short_nfa_sparse_4097_competitive => (850; "scanner-short", 4097usize, "sparse", "nfa", true);
    scanner_short_cps_sparse_4097, scanner_short_cps_sparse_4097_competitive => (851; "scanner-short", 4097usize, "sparse", "cps", true);
    scanner_short_count_cps_sparse_4097, scanner_short_count_cps_sparse_4097_competitive => (852; "scanner-short", 4097usize, "sparse", "count-cps", true);
    scanner_short_selected_dense_4097, scanner_short_selected_dense_4097_competitive => (853; "scanner-short", 4097usize, "dense", "selected", true);
    scanner_short_nfa_dense_4097, scanner_short_nfa_dense_4097_competitive => (854; "scanner-short", 4097usize, "dense", "nfa", true);
    scanner_short_cps_dense_4097, scanner_short_cps_dense_4097_competitive => (855; "scanner-short", 4097usize, "dense", "cps", true);
    scanner_short_count_cps_dense_4097, scanner_short_count_cps_dense_4097_competitive => (856; "scanner-short", 4097usize, "dense", "count-cps", true);
    scanner_short_selected_unicode_4097, scanner_short_selected_unicode_4097_competitive => (857; "scanner-short", 4097usize, "unicode", "selected", true);
    scanner_short_nfa_unicode_4097, scanner_short_nfa_unicode_4097_competitive => (858; "scanner-short", 4097usize, "unicode", "nfa", true);
    scanner_short_cps_unicode_4097, scanner_short_cps_unicode_4097_competitive => (859; "scanner-short", 4097usize, "unicode", "cps", true);
    scanner_short_count_cps_unicode_4097, scanner_short_count_cps_unicode_4097_competitive => (860; "scanner-short", 4097usize, "unicode", "count-cps", true);
    scanner_short_selected_unicode_dense_4097, scanner_short_selected_unicode_dense_4097_competitive => (861; "scanner-short", 4097usize, "unicode-dense", "selected", true);
    scanner_short_nfa_unicode_dense_4097, scanner_short_nfa_unicode_dense_4097_competitive => (862; "scanner-short", 4097usize, "unicode-dense", "nfa", true);
    scanner_short_cps_unicode_dense_4097, scanner_short_cps_unicode_dense_4097_competitive => (863; "scanner-short", 4097usize, "unicode-dense", "cps", true);
    scanner_short_count_cps_unicode_dense_4097, scanner_short_count_cps_unicode_dense_4097_competitive => (864; "scanner-short", 4097usize, "unicode-dense", "count-cps", true);
    scanner_short_selected_prefix_only_4097, scanner_short_selected_prefix_only_4097_competitive => (865; "scanner-short", 4097usize, "prefix-only", "selected", true);
    scanner_short_nfa_prefix_only_4097, scanner_short_nfa_prefix_only_4097_competitive => (866; "scanner-short", 4097usize, "prefix-only", "nfa", true);
    scanner_short_cps_prefix_only_4097, scanner_short_cps_prefix_only_4097_competitive => (867; "scanner-short", 4097usize, "prefix-only", "cps", true);
    scanner_short_count_cps_prefix_only_4097, scanner_short_count_cps_prefix_only_4097_competitive => (868; "scanner-short", 4097usize, "prefix-only", "count-cps", true);
    scanner_short_selected_suffix_only_4097, scanner_short_selected_suffix_only_4097_competitive => (869; "scanner-short", 4097usize, "suffix-only", "selected", true);
    scanner_short_nfa_suffix_only_4097, scanner_short_nfa_suffix_only_4097_competitive => (870; "scanner-short", 4097usize, "suffix-only", "nfa", true);
    scanner_short_cps_suffix_only_4097, scanner_short_cps_suffix_only_4097_competitive => (871; "scanner-short", 4097usize, "suffix-only", "cps", true);
    scanner_short_count_cps_suffix_only_4097, scanner_short_count_cps_suffix_only_4097_competitive => (872; "scanner-short", 4097usize, "suffix-only", "count-cps", true);
    scanner_short_selected_failed_candidates_4097, scanner_short_selected_failed_candidates_4097_competitive => (873; "scanner-short", 4097usize, "failed-candidates", "selected", true);
    scanner_short_nfa_failed_candidates_4097, scanner_short_nfa_failed_candidates_4097_competitive => (874; "scanner-short", 4097usize, "failed-candidates", "nfa", true);
    scanner_short_cps_failed_candidates_4097, scanner_short_cps_failed_candidates_4097_competitive => (875; "scanner-short", 4097usize, "failed-candidates", "cps", true);
    scanner_short_count_cps_failed_candidates_4097, scanner_short_count_cps_failed_candidates_4097_competitive => (876; "scanner-short", 4097usize, "failed-candidates", "count-cps", true);
    scanner_short_selected_long_decoys_4097, scanner_short_selected_long_decoys_4097_competitive => (877; "scanner-short", 4097usize, "long-decoys", "selected", true);
    scanner_short_nfa_long_decoys_4097, scanner_short_nfa_long_decoys_4097_competitive => (878; "scanner-short", 4097usize, "long-decoys", "nfa", true);
    scanner_short_cps_long_decoys_4097, scanner_short_cps_long_decoys_4097_competitive => (879; "scanner-short", 4097usize, "long-decoys", "cps", true);
    scanner_short_count_cps_long_decoys_4097, scanner_short_count_cps_long_decoys_4097_competitive => (880; "scanner-short", 4097usize, "long-decoys", "count-cps", true);
    scanner_short_selected_mixed_decoys_4097, scanner_short_selected_mixed_decoys_4097_competitive => (881; "scanner-short", 4097usize, "mixed-decoys", "selected", true);
    scanner_short_nfa_mixed_decoys_4097, scanner_short_nfa_mixed_decoys_4097_competitive => (882; "scanner-short", 4097usize, "mixed-decoys", "nfa", true);
    scanner_short_cps_mixed_decoys_4097, scanner_short_cps_mixed_decoys_4097_competitive => (883; "scanner-short", 4097usize, "mixed-decoys", "cps", true);
    scanner_short_count_cps_mixed_decoys_4097, scanner_short_count_cps_mixed_decoys_4097_competitive => (884; "scanner-short", 4097usize, "mixed-decoys", "count-cps", true);
    scanner_short_selected_background_65536, scanner_short_selected_background_65536_competitive => (885; "scanner-short", 65536usize, "background", "selected", true);
    scanner_short_nfa_background_65536, scanner_short_nfa_background_65536_competitive => (886; "scanner-short", 65536usize, "background", "nfa", true);
    scanner_short_cps_background_65536, scanner_short_cps_background_65536_competitive => (887; "scanner-short", 65536usize, "background", "cps", true);
    scanner_short_count_cps_background_65536, scanner_short_count_cps_background_65536_competitive => (888; "scanner-short", 65536usize, "background", "count-cps", true);
    scanner_short_selected_sparse_65536, scanner_short_selected_sparse_65536_competitive => (889; "scanner-short", 65536usize, "sparse", "selected", true);
    scanner_short_nfa_sparse_65536, scanner_short_nfa_sparse_65536_competitive => (890; "scanner-short", 65536usize, "sparse", "nfa", true);
    scanner_short_cps_sparse_65536, scanner_short_cps_sparse_65536_competitive => (891; "scanner-short", 65536usize, "sparse", "cps", true);
    scanner_short_count_cps_sparse_65536, scanner_short_count_cps_sparse_65536_competitive => (892; "scanner-short", 65536usize, "sparse", "count-cps", true);
    scanner_short_selected_dense_65536, scanner_short_selected_dense_65536_competitive => (893; "scanner-short", 65536usize, "dense", "selected", true);
    scanner_short_nfa_dense_65536, scanner_short_nfa_dense_65536_competitive => (894; "scanner-short", 65536usize, "dense", "nfa", true);
    scanner_short_cps_dense_65536, scanner_short_cps_dense_65536_competitive => (895; "scanner-short", 65536usize, "dense", "cps", true);
    scanner_short_count_cps_dense_65536, scanner_short_count_cps_dense_65536_competitive => (896; "scanner-short", 65536usize, "dense", "count-cps", true);
    scanner_short_selected_unicode_65536, scanner_short_selected_unicode_65536_competitive => (897; "scanner-short", 65536usize, "unicode", "selected", true);
    scanner_short_nfa_unicode_65536, scanner_short_nfa_unicode_65536_competitive => (898; "scanner-short", 65536usize, "unicode", "nfa", true);
    scanner_short_cps_unicode_65536, scanner_short_cps_unicode_65536_competitive => (899; "scanner-short", 65536usize, "unicode", "cps", true);
    scanner_short_count_cps_unicode_65536, scanner_short_count_cps_unicode_65536_competitive => (900; "scanner-short", 65536usize, "unicode", "count-cps", true);
    scanner_short_selected_unicode_dense_65536, scanner_short_selected_unicode_dense_65536_competitive => (901; "scanner-short", 65536usize, "unicode-dense", "selected", true);
    scanner_short_nfa_unicode_dense_65536, scanner_short_nfa_unicode_dense_65536_competitive => (902; "scanner-short", 65536usize, "unicode-dense", "nfa", true);
    scanner_short_cps_unicode_dense_65536, scanner_short_cps_unicode_dense_65536_competitive => (903; "scanner-short", 65536usize, "unicode-dense", "cps", true);
    scanner_short_count_cps_unicode_dense_65536, scanner_short_count_cps_unicode_dense_65536_competitive => (904; "scanner-short", 65536usize, "unicode-dense", "count-cps", true);
    scanner_short_selected_prefix_only_65536, scanner_short_selected_prefix_only_65536_competitive => (905; "scanner-short", 65536usize, "prefix-only", "selected", true);
    scanner_short_nfa_prefix_only_65536, scanner_short_nfa_prefix_only_65536_competitive => (906; "scanner-short", 65536usize, "prefix-only", "nfa", true);
    scanner_short_cps_prefix_only_65536, scanner_short_cps_prefix_only_65536_competitive => (907; "scanner-short", 65536usize, "prefix-only", "cps", true);
    scanner_short_count_cps_prefix_only_65536, scanner_short_count_cps_prefix_only_65536_competitive => (908; "scanner-short", 65536usize, "prefix-only", "count-cps", true);
    scanner_short_selected_suffix_only_65536, scanner_short_selected_suffix_only_65536_competitive => (909; "scanner-short", 65536usize, "suffix-only", "selected", true);
    scanner_short_nfa_suffix_only_65536, scanner_short_nfa_suffix_only_65536_competitive => (910; "scanner-short", 65536usize, "suffix-only", "nfa", true);
    scanner_short_cps_suffix_only_65536, scanner_short_cps_suffix_only_65536_competitive => (911; "scanner-short", 65536usize, "suffix-only", "cps", true);
    scanner_short_count_cps_suffix_only_65536, scanner_short_count_cps_suffix_only_65536_competitive => (912; "scanner-short", 65536usize, "suffix-only", "count-cps", true);
    scanner_short_selected_failed_candidates_65536, scanner_short_selected_failed_candidates_65536_competitive => (913; "scanner-short", 65536usize, "failed-candidates", "selected", true);
    scanner_short_nfa_failed_candidates_65536, scanner_short_nfa_failed_candidates_65536_competitive => (914; "scanner-short", 65536usize, "failed-candidates", "nfa", true);
    scanner_short_cps_failed_candidates_65536, scanner_short_cps_failed_candidates_65536_competitive => (915; "scanner-short", 65536usize, "failed-candidates", "cps", true);
    scanner_short_count_cps_failed_candidates_65536, scanner_short_count_cps_failed_candidates_65536_competitive => (916; "scanner-short", 65536usize, "failed-candidates", "count-cps", true);
    scanner_short_selected_long_decoys_65536, scanner_short_selected_long_decoys_65536_competitive => (917; "scanner-short", 65536usize, "long-decoys", "selected", true);
    scanner_short_nfa_long_decoys_65536, scanner_short_nfa_long_decoys_65536_competitive => (918; "scanner-short", 65536usize, "long-decoys", "nfa", true);
    scanner_short_cps_long_decoys_65536, scanner_short_cps_long_decoys_65536_competitive => (919; "scanner-short", 65536usize, "long-decoys", "cps", true);
    scanner_short_count_cps_long_decoys_65536, scanner_short_count_cps_long_decoys_65536_competitive => (920; "scanner-short", 65536usize, "long-decoys", "count-cps", true);
    scanner_short_selected_mixed_decoys_65536, scanner_short_selected_mixed_decoys_65536_competitive => (921; "scanner-short", 65536usize, "mixed-decoys", "selected", true);
    scanner_short_nfa_mixed_decoys_65536, scanner_short_nfa_mixed_decoys_65536_competitive => (922; "scanner-short", 65536usize, "mixed-decoys", "nfa", true);
    scanner_short_cps_mixed_decoys_65536, scanner_short_cps_mixed_decoys_65536_competitive => (923; "scanner-short", 65536usize, "mixed-decoys", "cps", true);
    scanner_short_count_cps_mixed_decoys_65536, scanner_short_count_cps_mixed_decoys_65536_competitive => (924; "scanner-short", 65536usize, "mixed-decoys", "count-cps", true);
    scanner_nullable_selected_background_256, scanner_nullable_selected_background_256_competitive => (925; "scanner-nullable", 256usize, "background", "selected", true);
    scanner_nullable_nfa_background_256, scanner_nullable_nfa_background_256_competitive => (926; "scanner-nullable", 256usize, "background", "nfa", true);
    scanner_nullable_cps_background_256, scanner_nullable_cps_background_256_competitive => (927; "scanner-nullable", 256usize, "background", "cps", true);
    scanner_nullable_count_cps_background_256, scanner_nullable_count_cps_background_256_competitive => (928; "scanner-nullable", 256usize, "background", "count-cps", true);
    scanner_nullable_selected_sparse_256, scanner_nullable_selected_sparse_256_competitive => (929; "scanner-nullable", 256usize, "sparse", "selected", true);
    scanner_nullable_nfa_sparse_256, scanner_nullable_nfa_sparse_256_competitive => (930; "scanner-nullable", 256usize, "sparse", "nfa", true);
    scanner_nullable_cps_sparse_256, scanner_nullable_cps_sparse_256_competitive => (931; "scanner-nullable", 256usize, "sparse", "cps", true);
    scanner_nullable_count_cps_sparse_256, scanner_nullable_count_cps_sparse_256_competitive => (932; "scanner-nullable", 256usize, "sparse", "count-cps", true);
    scanner_nullable_selected_dense_256, scanner_nullable_selected_dense_256_competitive => (933; "scanner-nullable", 256usize, "dense", "selected", true);
    scanner_nullable_nfa_dense_256, scanner_nullable_nfa_dense_256_competitive => (934; "scanner-nullable", 256usize, "dense", "nfa", true);
    scanner_nullable_cps_dense_256, scanner_nullable_cps_dense_256_competitive => (935; "scanner-nullable", 256usize, "dense", "cps", true);
    scanner_nullable_count_cps_dense_256, scanner_nullable_count_cps_dense_256_competitive => (936; "scanner-nullable", 256usize, "dense", "count-cps", true);
    scanner_nullable_selected_unicode_256, scanner_nullable_selected_unicode_256_competitive => (937; "scanner-nullable", 256usize, "unicode", "selected", true);
    scanner_nullable_nfa_unicode_256, scanner_nullable_nfa_unicode_256_competitive => (938; "scanner-nullable", 256usize, "unicode", "nfa", true);
    scanner_nullable_cps_unicode_256, scanner_nullable_cps_unicode_256_competitive => (939; "scanner-nullable", 256usize, "unicode", "cps", true);
    scanner_nullable_count_cps_unicode_256, scanner_nullable_count_cps_unicode_256_competitive => (940; "scanner-nullable", 256usize, "unicode", "count-cps", true);
    scanner_nullable_selected_unicode_dense_256, scanner_nullable_selected_unicode_dense_256_competitive => (941; "scanner-nullable", 256usize, "unicode-dense", "selected", true);
    scanner_nullable_nfa_unicode_dense_256, scanner_nullable_nfa_unicode_dense_256_competitive => (942; "scanner-nullable", 256usize, "unicode-dense", "nfa", true);
    scanner_nullable_cps_unicode_dense_256, scanner_nullable_cps_unicode_dense_256_competitive => (943; "scanner-nullable", 256usize, "unicode-dense", "cps", true);
    scanner_nullable_count_cps_unicode_dense_256, scanner_nullable_count_cps_unicode_dense_256_competitive => (944; "scanner-nullable", 256usize, "unicode-dense", "count-cps", true);
    scanner_nullable_selected_prefix_only_256, scanner_nullable_selected_prefix_only_256_competitive => (945; "scanner-nullable", 256usize, "prefix-only", "selected", true);
    scanner_nullable_nfa_prefix_only_256, scanner_nullable_nfa_prefix_only_256_competitive => (946; "scanner-nullable", 256usize, "prefix-only", "nfa", true);
    scanner_nullable_cps_prefix_only_256, scanner_nullable_cps_prefix_only_256_competitive => (947; "scanner-nullable", 256usize, "prefix-only", "cps", true);
    scanner_nullable_count_cps_prefix_only_256, scanner_nullable_count_cps_prefix_only_256_competitive => (948; "scanner-nullable", 256usize, "prefix-only", "count-cps", true);
    scanner_nullable_selected_suffix_only_256, scanner_nullable_selected_suffix_only_256_competitive => (949; "scanner-nullable", 256usize, "suffix-only", "selected", true);
    scanner_nullable_nfa_suffix_only_256, scanner_nullable_nfa_suffix_only_256_competitive => (950; "scanner-nullable", 256usize, "suffix-only", "nfa", true);
    scanner_nullable_cps_suffix_only_256, scanner_nullable_cps_suffix_only_256_competitive => (951; "scanner-nullable", 256usize, "suffix-only", "cps", true);
    scanner_nullable_count_cps_suffix_only_256, scanner_nullable_count_cps_suffix_only_256_competitive => (952; "scanner-nullable", 256usize, "suffix-only", "count-cps", true);
    scanner_nullable_selected_failed_candidates_256, scanner_nullable_selected_failed_candidates_256_competitive => (953; "scanner-nullable", 256usize, "failed-candidates", "selected", true);
    scanner_nullable_nfa_failed_candidates_256, scanner_nullable_nfa_failed_candidates_256_competitive => (954; "scanner-nullable", 256usize, "failed-candidates", "nfa", true);
    scanner_nullable_cps_failed_candidates_256, scanner_nullable_cps_failed_candidates_256_competitive => (955; "scanner-nullable", 256usize, "failed-candidates", "cps", true);
    scanner_nullable_count_cps_failed_candidates_256, scanner_nullable_count_cps_failed_candidates_256_competitive => (956; "scanner-nullable", 256usize, "failed-candidates", "count-cps", true);
    scanner_nullable_selected_long_decoys_256, scanner_nullable_selected_long_decoys_256_competitive => (957; "scanner-nullable", 256usize, "long-decoys", "selected", true);
    scanner_nullable_nfa_long_decoys_256, scanner_nullable_nfa_long_decoys_256_competitive => (958; "scanner-nullable", 256usize, "long-decoys", "nfa", true);
    scanner_nullable_cps_long_decoys_256, scanner_nullable_cps_long_decoys_256_competitive => (959; "scanner-nullable", 256usize, "long-decoys", "cps", true);
    scanner_nullable_count_cps_long_decoys_256, scanner_nullable_count_cps_long_decoys_256_competitive => (960; "scanner-nullable", 256usize, "long-decoys", "count-cps", true);
    scanner_nullable_selected_mixed_decoys_256, scanner_nullable_selected_mixed_decoys_256_competitive => (961; "scanner-nullable", 256usize, "mixed-decoys", "selected", true);
    scanner_nullable_nfa_mixed_decoys_256, scanner_nullable_nfa_mixed_decoys_256_competitive => (962; "scanner-nullable", 256usize, "mixed-decoys", "nfa", true);
    scanner_nullable_cps_mixed_decoys_256, scanner_nullable_cps_mixed_decoys_256_competitive => (963; "scanner-nullable", 256usize, "mixed-decoys", "cps", true);
    scanner_nullable_count_cps_mixed_decoys_256, scanner_nullable_count_cps_mixed_decoys_256_competitive => (964; "scanner-nullable", 256usize, "mixed-decoys", "count-cps", true);
    scanner_nullable_selected_background_257, scanner_nullable_selected_background_257_competitive => (965; "scanner-nullable", 257usize, "background", "selected", true);
    scanner_nullable_nfa_background_257, scanner_nullable_nfa_background_257_competitive => (966; "scanner-nullable", 257usize, "background", "nfa", true);
    scanner_nullable_cps_background_257, scanner_nullable_cps_background_257_competitive => (967; "scanner-nullable", 257usize, "background", "cps", true);
    scanner_nullable_count_cps_background_257, scanner_nullable_count_cps_background_257_competitive => (968; "scanner-nullable", 257usize, "background", "count-cps", true);
    scanner_nullable_selected_sparse_257, scanner_nullable_selected_sparse_257_competitive => (969; "scanner-nullable", 257usize, "sparse", "selected", true);
    scanner_nullable_nfa_sparse_257, scanner_nullable_nfa_sparse_257_competitive => (970; "scanner-nullable", 257usize, "sparse", "nfa", true);
    scanner_nullable_cps_sparse_257, scanner_nullable_cps_sparse_257_competitive => (971; "scanner-nullable", 257usize, "sparse", "cps", true);
    scanner_nullable_count_cps_sparse_257, scanner_nullable_count_cps_sparse_257_competitive => (972; "scanner-nullable", 257usize, "sparse", "count-cps", true);
    scanner_nullable_selected_dense_257, scanner_nullable_selected_dense_257_competitive => (973; "scanner-nullable", 257usize, "dense", "selected", true);
    scanner_nullable_nfa_dense_257, scanner_nullable_nfa_dense_257_competitive => (974; "scanner-nullable", 257usize, "dense", "nfa", true);
    scanner_nullable_cps_dense_257, scanner_nullable_cps_dense_257_competitive => (975; "scanner-nullable", 257usize, "dense", "cps", true);
    scanner_nullable_count_cps_dense_257, scanner_nullable_count_cps_dense_257_competitive => (976; "scanner-nullable", 257usize, "dense", "count-cps", true);
    scanner_nullable_selected_unicode_257, scanner_nullable_selected_unicode_257_competitive => (977; "scanner-nullable", 257usize, "unicode", "selected", true);
    scanner_nullable_nfa_unicode_257, scanner_nullable_nfa_unicode_257_competitive => (978; "scanner-nullable", 257usize, "unicode", "nfa", true);
    scanner_nullable_cps_unicode_257, scanner_nullable_cps_unicode_257_competitive => (979; "scanner-nullable", 257usize, "unicode", "cps", true);
    scanner_nullable_count_cps_unicode_257, scanner_nullable_count_cps_unicode_257_competitive => (980; "scanner-nullable", 257usize, "unicode", "count-cps", true);
    scanner_nullable_selected_unicode_dense_257, scanner_nullable_selected_unicode_dense_257_competitive => (981; "scanner-nullable", 257usize, "unicode-dense", "selected", true);
    scanner_nullable_nfa_unicode_dense_257, scanner_nullable_nfa_unicode_dense_257_competitive => (982; "scanner-nullable", 257usize, "unicode-dense", "nfa", true);
    scanner_nullable_cps_unicode_dense_257, scanner_nullable_cps_unicode_dense_257_competitive => (983; "scanner-nullable", 257usize, "unicode-dense", "cps", true);
    scanner_nullable_count_cps_unicode_dense_257, scanner_nullable_count_cps_unicode_dense_257_competitive => (984; "scanner-nullable", 257usize, "unicode-dense", "count-cps", true);
    scanner_nullable_selected_prefix_only_257, scanner_nullable_selected_prefix_only_257_competitive => (985; "scanner-nullable", 257usize, "prefix-only", "selected", true);
    scanner_nullable_nfa_prefix_only_257, scanner_nullable_nfa_prefix_only_257_competitive => (986; "scanner-nullable", 257usize, "prefix-only", "nfa", true);
    scanner_nullable_cps_prefix_only_257, scanner_nullable_cps_prefix_only_257_competitive => (987; "scanner-nullable", 257usize, "prefix-only", "cps", true);
    scanner_nullable_count_cps_prefix_only_257, scanner_nullable_count_cps_prefix_only_257_competitive => (988; "scanner-nullable", 257usize, "prefix-only", "count-cps", true);
    scanner_nullable_selected_suffix_only_257, scanner_nullable_selected_suffix_only_257_competitive => (989; "scanner-nullable", 257usize, "suffix-only", "selected", true);
    scanner_nullable_nfa_suffix_only_257, scanner_nullable_nfa_suffix_only_257_competitive => (990; "scanner-nullable", 257usize, "suffix-only", "nfa", true);
    scanner_nullable_cps_suffix_only_257, scanner_nullable_cps_suffix_only_257_competitive => (991; "scanner-nullable", 257usize, "suffix-only", "cps", true);
    scanner_nullable_count_cps_suffix_only_257, scanner_nullable_count_cps_suffix_only_257_competitive => (992; "scanner-nullable", 257usize, "suffix-only", "count-cps", true);
    scanner_nullable_selected_failed_candidates_257, scanner_nullable_selected_failed_candidates_257_competitive => (993; "scanner-nullable", 257usize, "failed-candidates", "selected", true);
    scanner_nullable_nfa_failed_candidates_257, scanner_nullable_nfa_failed_candidates_257_competitive => (994; "scanner-nullable", 257usize, "failed-candidates", "nfa", true);
    scanner_nullable_cps_failed_candidates_257, scanner_nullable_cps_failed_candidates_257_competitive => (995; "scanner-nullable", 257usize, "failed-candidates", "cps", true);
    scanner_nullable_count_cps_failed_candidates_257, scanner_nullable_count_cps_failed_candidates_257_competitive => (996; "scanner-nullable", 257usize, "failed-candidates", "count-cps", true);
    scanner_nullable_selected_long_decoys_257, scanner_nullable_selected_long_decoys_257_competitive => (997; "scanner-nullable", 257usize, "long-decoys", "selected", true);
    scanner_nullable_nfa_long_decoys_257, scanner_nullable_nfa_long_decoys_257_competitive => (998; "scanner-nullable", 257usize, "long-decoys", "nfa", true);
    scanner_nullable_cps_long_decoys_257, scanner_nullable_cps_long_decoys_257_competitive => (999; "scanner-nullable", 257usize, "long-decoys", "cps", true);
    scanner_nullable_count_cps_long_decoys_257, scanner_nullable_count_cps_long_decoys_257_competitive => (1000; "scanner-nullable", 257usize, "long-decoys", "count-cps", true);
    scanner_nullable_selected_mixed_decoys_257, scanner_nullable_selected_mixed_decoys_257_competitive => (1001; "scanner-nullable", 257usize, "mixed-decoys", "selected", true);
    scanner_nullable_nfa_mixed_decoys_257, scanner_nullable_nfa_mixed_decoys_257_competitive => (1002; "scanner-nullable", 257usize, "mixed-decoys", "nfa", true);
    scanner_nullable_cps_mixed_decoys_257, scanner_nullable_cps_mixed_decoys_257_competitive => (1003; "scanner-nullable", 257usize, "mixed-decoys", "cps", true);
    scanner_nullable_count_cps_mixed_decoys_257, scanner_nullable_count_cps_mixed_decoys_257_competitive => (1004; "scanner-nullable", 257usize, "mixed-decoys", "count-cps", true);
    scanner_nullable_selected_background_4096, scanner_nullable_selected_background_4096_competitive => (1005; "scanner-nullable", 4096usize, "background", "selected", true);
    scanner_nullable_nfa_background_4096, scanner_nullable_nfa_background_4096_competitive => (1006; "scanner-nullable", 4096usize, "background", "nfa", true);
    scanner_nullable_cps_background_4096, scanner_nullable_cps_background_4096_competitive => (1007; "scanner-nullable", 4096usize, "background", "cps", true);
    scanner_nullable_count_cps_background_4096, scanner_nullable_count_cps_background_4096_competitive => (1008; "scanner-nullable", 4096usize, "background", "count-cps", true);
    scanner_nullable_selected_sparse_4096, scanner_nullable_selected_sparse_4096_competitive => (1009; "scanner-nullable", 4096usize, "sparse", "selected", true);
    scanner_nullable_nfa_sparse_4096, scanner_nullable_nfa_sparse_4096_competitive => (1010; "scanner-nullable", 4096usize, "sparse", "nfa", true);
    scanner_nullable_cps_sparse_4096, scanner_nullable_cps_sparse_4096_competitive => (1011; "scanner-nullable", 4096usize, "sparse", "cps", true);
    scanner_nullable_count_cps_sparse_4096, scanner_nullable_count_cps_sparse_4096_competitive => (1012; "scanner-nullable", 4096usize, "sparse", "count-cps", true);
    scanner_nullable_selected_dense_4096, scanner_nullable_selected_dense_4096_competitive => (1013; "scanner-nullable", 4096usize, "dense", "selected", true);
    scanner_nullable_nfa_dense_4096, scanner_nullable_nfa_dense_4096_competitive => (1014; "scanner-nullable", 4096usize, "dense", "nfa", true);
    scanner_nullable_cps_dense_4096, scanner_nullable_cps_dense_4096_competitive => (1015; "scanner-nullable", 4096usize, "dense", "cps", true);
    scanner_nullable_count_cps_dense_4096, scanner_nullable_count_cps_dense_4096_competitive => (1016; "scanner-nullable", 4096usize, "dense", "count-cps", true);
    scanner_nullable_selected_unicode_4096, scanner_nullable_selected_unicode_4096_competitive => (1017; "scanner-nullable", 4096usize, "unicode", "selected", true);
    scanner_nullable_nfa_unicode_4096, scanner_nullable_nfa_unicode_4096_competitive => (1018; "scanner-nullable", 4096usize, "unicode", "nfa", true);
    scanner_nullable_cps_unicode_4096, scanner_nullable_cps_unicode_4096_competitive => (1019; "scanner-nullable", 4096usize, "unicode", "cps", true);
    scanner_nullable_count_cps_unicode_4096, scanner_nullable_count_cps_unicode_4096_competitive => (1020; "scanner-nullable", 4096usize, "unicode", "count-cps", true);
    scanner_nullable_selected_unicode_dense_4096, scanner_nullable_selected_unicode_dense_4096_competitive => (1021; "scanner-nullable", 4096usize, "unicode-dense", "selected", true);
    scanner_nullable_nfa_unicode_dense_4096, scanner_nullable_nfa_unicode_dense_4096_competitive => (1022; "scanner-nullable", 4096usize, "unicode-dense", "nfa", true);
    scanner_nullable_cps_unicode_dense_4096, scanner_nullable_cps_unicode_dense_4096_competitive => (1023; "scanner-nullable", 4096usize, "unicode-dense", "cps", true);
    scanner_nullable_count_cps_unicode_dense_4096, scanner_nullable_count_cps_unicode_dense_4096_competitive => (1024; "scanner-nullable", 4096usize, "unicode-dense", "count-cps", true);
    scanner_nullable_selected_prefix_only_4096, scanner_nullable_selected_prefix_only_4096_competitive => (1025; "scanner-nullable", 4096usize, "prefix-only", "selected", true);
    scanner_nullable_nfa_prefix_only_4096, scanner_nullable_nfa_prefix_only_4096_competitive => (1026; "scanner-nullable", 4096usize, "prefix-only", "nfa", true);
    scanner_nullable_cps_prefix_only_4096, scanner_nullable_cps_prefix_only_4096_competitive => (1027; "scanner-nullable", 4096usize, "prefix-only", "cps", true);
    scanner_nullable_count_cps_prefix_only_4096, scanner_nullable_count_cps_prefix_only_4096_competitive => (1028; "scanner-nullable", 4096usize, "prefix-only", "count-cps", true);
    scanner_nullable_selected_suffix_only_4096, scanner_nullable_selected_suffix_only_4096_competitive => (1029; "scanner-nullable", 4096usize, "suffix-only", "selected", true);
    scanner_nullable_nfa_suffix_only_4096, scanner_nullable_nfa_suffix_only_4096_competitive => (1030; "scanner-nullable", 4096usize, "suffix-only", "nfa", true);
    scanner_nullable_cps_suffix_only_4096, scanner_nullable_cps_suffix_only_4096_competitive => (1031; "scanner-nullable", 4096usize, "suffix-only", "cps", true);
    scanner_nullable_count_cps_suffix_only_4096, scanner_nullable_count_cps_suffix_only_4096_competitive => (1032; "scanner-nullable", 4096usize, "suffix-only", "count-cps", true);
    scanner_nullable_selected_failed_candidates_4096, scanner_nullable_selected_failed_candidates_4096_competitive => (1033; "scanner-nullable", 4096usize, "failed-candidates", "selected", true);
    scanner_nullable_nfa_failed_candidates_4096, scanner_nullable_nfa_failed_candidates_4096_competitive => (1034; "scanner-nullable", 4096usize, "failed-candidates", "nfa", true);
    scanner_nullable_cps_failed_candidates_4096, scanner_nullable_cps_failed_candidates_4096_competitive => (1035; "scanner-nullable", 4096usize, "failed-candidates", "cps", true);
    scanner_nullable_count_cps_failed_candidates_4096, scanner_nullable_count_cps_failed_candidates_4096_competitive => (1036; "scanner-nullable", 4096usize, "failed-candidates", "count-cps", true);
    scanner_nullable_selected_long_decoys_4096, scanner_nullable_selected_long_decoys_4096_competitive => (1037; "scanner-nullable", 4096usize, "long-decoys", "selected", true);
    scanner_nullable_nfa_long_decoys_4096, scanner_nullable_nfa_long_decoys_4096_competitive => (1038; "scanner-nullable", 4096usize, "long-decoys", "nfa", true);
    scanner_nullable_cps_long_decoys_4096, scanner_nullable_cps_long_decoys_4096_competitive => (1039; "scanner-nullable", 4096usize, "long-decoys", "cps", true);
    scanner_nullable_count_cps_long_decoys_4096, scanner_nullable_count_cps_long_decoys_4096_competitive => (1040; "scanner-nullable", 4096usize, "long-decoys", "count-cps", true);
    scanner_nullable_selected_mixed_decoys_4096, scanner_nullable_selected_mixed_decoys_4096_competitive => (1041; "scanner-nullable", 4096usize, "mixed-decoys", "selected", true);
    scanner_nullable_nfa_mixed_decoys_4096, scanner_nullable_nfa_mixed_decoys_4096_competitive => (1042; "scanner-nullable", 4096usize, "mixed-decoys", "nfa", true);
    scanner_nullable_cps_mixed_decoys_4096, scanner_nullable_cps_mixed_decoys_4096_competitive => (1043; "scanner-nullable", 4096usize, "mixed-decoys", "cps", true);
    scanner_nullable_count_cps_mixed_decoys_4096, scanner_nullable_count_cps_mixed_decoys_4096_competitive => (1044; "scanner-nullable", 4096usize, "mixed-decoys", "count-cps", true);
    scanner_nullable_selected_background_4097, scanner_nullable_selected_background_4097_competitive => (1045; "scanner-nullable", 4097usize, "background", "selected", true);
    scanner_nullable_nfa_background_4097, scanner_nullable_nfa_background_4097_competitive => (1046; "scanner-nullable", 4097usize, "background", "nfa", true);
    scanner_nullable_cps_background_4097, scanner_nullable_cps_background_4097_competitive => (1047; "scanner-nullable", 4097usize, "background", "cps", true);
    scanner_nullable_count_cps_background_4097, scanner_nullable_count_cps_background_4097_competitive => (1048; "scanner-nullable", 4097usize, "background", "count-cps", true);
    scanner_nullable_selected_sparse_4097, scanner_nullable_selected_sparse_4097_competitive => (1049; "scanner-nullable", 4097usize, "sparse", "selected", true);
    scanner_nullable_nfa_sparse_4097, scanner_nullable_nfa_sparse_4097_competitive => (1050; "scanner-nullable", 4097usize, "sparse", "nfa", true);
    scanner_nullable_cps_sparse_4097, scanner_nullable_cps_sparse_4097_competitive => (1051; "scanner-nullable", 4097usize, "sparse", "cps", true);
    scanner_nullable_count_cps_sparse_4097, scanner_nullable_count_cps_sparse_4097_competitive => (1052; "scanner-nullable", 4097usize, "sparse", "count-cps", true);
    scanner_nullable_selected_dense_4097, scanner_nullable_selected_dense_4097_competitive => (1053; "scanner-nullable", 4097usize, "dense", "selected", true);
    scanner_nullable_nfa_dense_4097, scanner_nullable_nfa_dense_4097_competitive => (1054; "scanner-nullable", 4097usize, "dense", "nfa", true);
    scanner_nullable_cps_dense_4097, scanner_nullable_cps_dense_4097_competitive => (1055; "scanner-nullable", 4097usize, "dense", "cps", true);
    scanner_nullable_count_cps_dense_4097, scanner_nullable_count_cps_dense_4097_competitive => (1056; "scanner-nullable", 4097usize, "dense", "count-cps", true);
    scanner_nullable_selected_unicode_4097, scanner_nullable_selected_unicode_4097_competitive => (1057; "scanner-nullable", 4097usize, "unicode", "selected", true);
    scanner_nullable_nfa_unicode_4097, scanner_nullable_nfa_unicode_4097_competitive => (1058; "scanner-nullable", 4097usize, "unicode", "nfa", true);
    scanner_nullable_cps_unicode_4097, scanner_nullable_cps_unicode_4097_competitive => (1059; "scanner-nullable", 4097usize, "unicode", "cps", true);
    scanner_nullable_count_cps_unicode_4097, scanner_nullable_count_cps_unicode_4097_competitive => (1060; "scanner-nullable", 4097usize, "unicode", "count-cps", true);
    scanner_nullable_selected_unicode_dense_4097, scanner_nullable_selected_unicode_dense_4097_competitive => (1061; "scanner-nullable", 4097usize, "unicode-dense", "selected", true);
    scanner_nullable_nfa_unicode_dense_4097, scanner_nullable_nfa_unicode_dense_4097_competitive => (1062; "scanner-nullable", 4097usize, "unicode-dense", "nfa", true);
    scanner_nullable_cps_unicode_dense_4097, scanner_nullable_cps_unicode_dense_4097_competitive => (1063; "scanner-nullable", 4097usize, "unicode-dense", "cps", true);
    scanner_nullable_count_cps_unicode_dense_4097, scanner_nullable_count_cps_unicode_dense_4097_competitive => (1064; "scanner-nullable", 4097usize, "unicode-dense", "count-cps", true);
    scanner_nullable_selected_prefix_only_4097, scanner_nullable_selected_prefix_only_4097_competitive => (1065; "scanner-nullable", 4097usize, "prefix-only", "selected", true);
    scanner_nullable_nfa_prefix_only_4097, scanner_nullable_nfa_prefix_only_4097_competitive => (1066; "scanner-nullable", 4097usize, "prefix-only", "nfa", true);
    scanner_nullable_cps_prefix_only_4097, scanner_nullable_cps_prefix_only_4097_competitive => (1067; "scanner-nullable", 4097usize, "prefix-only", "cps", true);
    scanner_nullable_count_cps_prefix_only_4097, scanner_nullable_count_cps_prefix_only_4097_competitive => (1068; "scanner-nullable", 4097usize, "prefix-only", "count-cps", true);
    scanner_nullable_selected_suffix_only_4097, scanner_nullable_selected_suffix_only_4097_competitive => (1069; "scanner-nullable", 4097usize, "suffix-only", "selected", true);
    scanner_nullable_nfa_suffix_only_4097, scanner_nullable_nfa_suffix_only_4097_competitive => (1070; "scanner-nullable", 4097usize, "suffix-only", "nfa", true);
    scanner_nullable_cps_suffix_only_4097, scanner_nullable_cps_suffix_only_4097_competitive => (1071; "scanner-nullable", 4097usize, "suffix-only", "cps", true);
    scanner_nullable_count_cps_suffix_only_4097, scanner_nullable_count_cps_suffix_only_4097_competitive => (1072; "scanner-nullable", 4097usize, "suffix-only", "count-cps", true);
    scanner_nullable_selected_failed_candidates_4097, scanner_nullable_selected_failed_candidates_4097_competitive => (1073; "scanner-nullable", 4097usize, "failed-candidates", "selected", true);
    scanner_nullable_nfa_failed_candidates_4097, scanner_nullable_nfa_failed_candidates_4097_competitive => (1074; "scanner-nullable", 4097usize, "failed-candidates", "nfa", true);
    scanner_nullable_cps_failed_candidates_4097, scanner_nullable_cps_failed_candidates_4097_competitive => (1075; "scanner-nullable", 4097usize, "failed-candidates", "cps", true);
    scanner_nullable_count_cps_failed_candidates_4097, scanner_nullable_count_cps_failed_candidates_4097_competitive => (1076; "scanner-nullable", 4097usize, "failed-candidates", "count-cps", true);
    scanner_nullable_selected_long_decoys_4097, scanner_nullable_selected_long_decoys_4097_competitive => (1077; "scanner-nullable", 4097usize, "long-decoys", "selected", true);
    scanner_nullable_nfa_long_decoys_4097, scanner_nullable_nfa_long_decoys_4097_competitive => (1078; "scanner-nullable", 4097usize, "long-decoys", "nfa", true);
    scanner_nullable_cps_long_decoys_4097, scanner_nullable_cps_long_decoys_4097_competitive => (1079; "scanner-nullable", 4097usize, "long-decoys", "cps", true);
    scanner_nullable_count_cps_long_decoys_4097, scanner_nullable_count_cps_long_decoys_4097_competitive => (1080; "scanner-nullable", 4097usize, "long-decoys", "count-cps", true);
    scanner_nullable_selected_mixed_decoys_4097, scanner_nullable_selected_mixed_decoys_4097_competitive => (1081; "scanner-nullable", 4097usize, "mixed-decoys", "selected", true);
    scanner_nullable_nfa_mixed_decoys_4097, scanner_nullable_nfa_mixed_decoys_4097_competitive => (1082; "scanner-nullable", 4097usize, "mixed-decoys", "nfa", true);
    scanner_nullable_cps_mixed_decoys_4097, scanner_nullable_cps_mixed_decoys_4097_competitive => (1083; "scanner-nullable", 4097usize, "mixed-decoys", "cps", true);
    scanner_nullable_count_cps_mixed_decoys_4097, scanner_nullable_count_cps_mixed_decoys_4097_competitive => (1084; "scanner-nullable", 4097usize, "mixed-decoys", "count-cps", true);
    scanner_nullable_selected_background_65536, scanner_nullable_selected_background_65536_competitive => (1085; "scanner-nullable", 65536usize, "background", "selected", true);
    scanner_nullable_nfa_background_65536, scanner_nullable_nfa_background_65536_competitive => (1086; "scanner-nullable", 65536usize, "background", "nfa", true);
    scanner_nullable_cps_background_65536, scanner_nullable_cps_background_65536_competitive => (1087; "scanner-nullable", 65536usize, "background", "cps", true);
    scanner_nullable_count_cps_background_65536, scanner_nullable_count_cps_background_65536_competitive => (1088; "scanner-nullable", 65536usize, "background", "count-cps", true);
    scanner_nullable_selected_sparse_65536, scanner_nullable_selected_sparse_65536_competitive => (1089; "scanner-nullable", 65536usize, "sparse", "selected", true);
    scanner_nullable_nfa_sparse_65536, scanner_nullable_nfa_sparse_65536_competitive => (1090; "scanner-nullable", 65536usize, "sparse", "nfa", true);
    scanner_nullable_cps_sparse_65536, scanner_nullable_cps_sparse_65536_competitive => (1091; "scanner-nullable", 65536usize, "sparse", "cps", true);
    scanner_nullable_count_cps_sparse_65536, scanner_nullable_count_cps_sparse_65536_competitive => (1092; "scanner-nullable", 65536usize, "sparse", "count-cps", true);
    scanner_nullable_selected_dense_65536, scanner_nullable_selected_dense_65536_competitive => (1093; "scanner-nullable", 65536usize, "dense", "selected", true);
    scanner_nullable_nfa_dense_65536, scanner_nullable_nfa_dense_65536_competitive => (1094; "scanner-nullable", 65536usize, "dense", "nfa", true);
    scanner_nullable_cps_dense_65536, scanner_nullable_cps_dense_65536_competitive => (1095; "scanner-nullable", 65536usize, "dense", "cps", true);
    scanner_nullable_count_cps_dense_65536, scanner_nullable_count_cps_dense_65536_competitive => (1096; "scanner-nullable", 65536usize, "dense", "count-cps", true);
    scanner_nullable_selected_unicode_65536, scanner_nullable_selected_unicode_65536_competitive => (1097; "scanner-nullable", 65536usize, "unicode", "selected", true);
    scanner_nullable_nfa_unicode_65536, scanner_nullable_nfa_unicode_65536_competitive => (1098; "scanner-nullable", 65536usize, "unicode", "nfa", true);
    scanner_nullable_cps_unicode_65536, scanner_nullable_cps_unicode_65536_competitive => (1099; "scanner-nullable", 65536usize, "unicode", "cps", true);
    scanner_nullable_count_cps_unicode_65536, scanner_nullable_count_cps_unicode_65536_competitive => (1100; "scanner-nullable", 65536usize, "unicode", "count-cps", true);
    scanner_nullable_selected_unicode_dense_65536, scanner_nullable_selected_unicode_dense_65536_competitive => (1101; "scanner-nullable", 65536usize, "unicode-dense", "selected", true);
    scanner_nullable_nfa_unicode_dense_65536, scanner_nullable_nfa_unicode_dense_65536_competitive => (1102; "scanner-nullable", 65536usize, "unicode-dense", "nfa", true);
    scanner_nullable_cps_unicode_dense_65536, scanner_nullable_cps_unicode_dense_65536_competitive => (1103; "scanner-nullable", 65536usize, "unicode-dense", "cps", true);
    scanner_nullable_count_cps_unicode_dense_65536, scanner_nullable_count_cps_unicode_dense_65536_competitive => (1104; "scanner-nullable", 65536usize, "unicode-dense", "count-cps", true);
    scanner_nullable_selected_prefix_only_65536, scanner_nullable_selected_prefix_only_65536_competitive => (1105; "scanner-nullable", 65536usize, "prefix-only", "selected", true);
    scanner_nullable_nfa_prefix_only_65536, scanner_nullable_nfa_prefix_only_65536_competitive => (1106; "scanner-nullable", 65536usize, "prefix-only", "nfa", true);
    scanner_nullable_cps_prefix_only_65536, scanner_nullable_cps_prefix_only_65536_competitive => (1107; "scanner-nullable", 65536usize, "prefix-only", "cps", true);
    scanner_nullable_count_cps_prefix_only_65536, scanner_nullable_count_cps_prefix_only_65536_competitive => (1108; "scanner-nullable", 65536usize, "prefix-only", "count-cps", true);
    scanner_nullable_selected_suffix_only_65536, scanner_nullable_selected_suffix_only_65536_competitive => (1109; "scanner-nullable", 65536usize, "suffix-only", "selected", true);
    scanner_nullable_nfa_suffix_only_65536, scanner_nullable_nfa_suffix_only_65536_competitive => (1110; "scanner-nullable", 65536usize, "suffix-only", "nfa", true);
    scanner_nullable_cps_suffix_only_65536, scanner_nullable_cps_suffix_only_65536_competitive => (1111; "scanner-nullable", 65536usize, "suffix-only", "cps", true);
    scanner_nullable_count_cps_suffix_only_65536, scanner_nullable_count_cps_suffix_only_65536_competitive => (1112; "scanner-nullable", 65536usize, "suffix-only", "count-cps", true);
    scanner_nullable_selected_failed_candidates_65536, scanner_nullable_selected_failed_candidates_65536_competitive => (1113; "scanner-nullable", 65536usize, "failed-candidates", "selected", true);
    scanner_nullable_nfa_failed_candidates_65536, scanner_nullable_nfa_failed_candidates_65536_competitive => (1114; "scanner-nullable", 65536usize, "failed-candidates", "nfa", true);
    scanner_nullable_cps_failed_candidates_65536, scanner_nullable_cps_failed_candidates_65536_competitive => (1115; "scanner-nullable", 65536usize, "failed-candidates", "cps", true);
    scanner_nullable_count_cps_failed_candidates_65536, scanner_nullable_count_cps_failed_candidates_65536_competitive => (1116; "scanner-nullable", 65536usize, "failed-candidates", "count-cps", true);
    scanner_nullable_selected_long_decoys_65536, scanner_nullable_selected_long_decoys_65536_competitive => (1117; "scanner-nullable", 65536usize, "long-decoys", "selected", true);
    scanner_nullable_nfa_long_decoys_65536, scanner_nullable_nfa_long_decoys_65536_competitive => (1118; "scanner-nullable", 65536usize, "long-decoys", "nfa", true);
    scanner_nullable_cps_long_decoys_65536, scanner_nullable_cps_long_decoys_65536_competitive => (1119; "scanner-nullable", 65536usize, "long-decoys", "cps", true);
    scanner_nullable_count_cps_long_decoys_65536, scanner_nullable_count_cps_long_decoys_65536_competitive => (1120; "scanner-nullable", 65536usize, "long-decoys", "count-cps", true);
    scanner_nullable_selected_mixed_decoys_65536, scanner_nullable_selected_mixed_decoys_65536_competitive => (1121; "scanner-nullable", 65536usize, "mixed-decoys", "selected", true);
    scanner_nullable_nfa_mixed_decoys_65536, scanner_nullable_nfa_mixed_decoys_65536_competitive => (1122; "scanner-nullable", 65536usize, "mixed-decoys", "nfa", true);
    scanner_nullable_cps_mixed_decoys_65536, scanner_nullable_cps_mixed_decoys_65536_competitive => (1123; "scanner-nullable", 65536usize, "mixed-decoys", "cps", true);
    scanner_nullable_count_cps_mixed_decoys_65536, scanner_nullable_count_cps_mixed_decoys_65536_competitive => (1124; "scanner-nullable", 65536usize, "mixed-decoys", "count-cps", true);
    scanner_positive_selected_background_256, scanner_positive_selected_background_256_competitive => (1125; "scanner-positive", 256usize, "background", "selected", true);
    scanner_positive_nfa_background_256, scanner_positive_nfa_background_256_competitive => (1126; "scanner-positive", 256usize, "background", "nfa", true);
    scanner_positive_cps_background_256, scanner_positive_cps_background_256_competitive => (1127; "scanner-positive", 256usize, "background", "cps", true);
    scanner_positive_count_cps_background_256, scanner_positive_count_cps_background_256_competitive => (1128; "scanner-positive", 256usize, "background", "count-cps", true);
    scanner_positive_selected_sparse_256, scanner_positive_selected_sparse_256_competitive => (1129; "scanner-positive", 256usize, "sparse", "selected", true);
    scanner_positive_nfa_sparse_256, scanner_positive_nfa_sparse_256_competitive => (1130; "scanner-positive", 256usize, "sparse", "nfa", true);
    scanner_positive_cps_sparse_256, scanner_positive_cps_sparse_256_competitive => (1131; "scanner-positive", 256usize, "sparse", "cps", true);
    scanner_positive_count_cps_sparse_256, scanner_positive_count_cps_sparse_256_competitive => (1132; "scanner-positive", 256usize, "sparse", "count-cps", true);
    scanner_positive_selected_dense_256, scanner_positive_selected_dense_256_competitive => (1133; "scanner-positive", 256usize, "dense", "selected", true);
    scanner_positive_nfa_dense_256, scanner_positive_nfa_dense_256_competitive => (1134; "scanner-positive", 256usize, "dense", "nfa", true);
    scanner_positive_cps_dense_256, scanner_positive_cps_dense_256_competitive => (1135; "scanner-positive", 256usize, "dense", "cps", true);
    scanner_positive_count_cps_dense_256, scanner_positive_count_cps_dense_256_competitive => (1136; "scanner-positive", 256usize, "dense", "count-cps", true);
    scanner_positive_selected_unicode_256, scanner_positive_selected_unicode_256_competitive => (1137; "scanner-positive", 256usize, "unicode", "selected", true);
    scanner_positive_nfa_unicode_256, scanner_positive_nfa_unicode_256_competitive => (1138; "scanner-positive", 256usize, "unicode", "nfa", true);
    scanner_positive_cps_unicode_256, scanner_positive_cps_unicode_256_competitive => (1139; "scanner-positive", 256usize, "unicode", "cps", true);
    scanner_positive_count_cps_unicode_256, scanner_positive_count_cps_unicode_256_competitive => (1140; "scanner-positive", 256usize, "unicode", "count-cps", true);
    scanner_positive_selected_unicode_dense_256, scanner_positive_selected_unicode_dense_256_competitive => (1141; "scanner-positive", 256usize, "unicode-dense", "selected", true);
    scanner_positive_nfa_unicode_dense_256, scanner_positive_nfa_unicode_dense_256_competitive => (1142; "scanner-positive", 256usize, "unicode-dense", "nfa", true);
    scanner_positive_cps_unicode_dense_256, scanner_positive_cps_unicode_dense_256_competitive => (1143; "scanner-positive", 256usize, "unicode-dense", "cps", true);
    scanner_positive_count_cps_unicode_dense_256, scanner_positive_count_cps_unicode_dense_256_competitive => (1144; "scanner-positive", 256usize, "unicode-dense", "count-cps", true);
    scanner_positive_selected_prefix_only_256, scanner_positive_selected_prefix_only_256_competitive => (1145; "scanner-positive", 256usize, "prefix-only", "selected", true);
    scanner_positive_nfa_prefix_only_256, scanner_positive_nfa_prefix_only_256_competitive => (1146; "scanner-positive", 256usize, "prefix-only", "nfa", true);
    scanner_positive_cps_prefix_only_256, scanner_positive_cps_prefix_only_256_competitive => (1147; "scanner-positive", 256usize, "prefix-only", "cps", true);
    scanner_positive_count_cps_prefix_only_256, scanner_positive_count_cps_prefix_only_256_competitive => (1148; "scanner-positive", 256usize, "prefix-only", "count-cps", true);
    scanner_positive_selected_suffix_only_256, scanner_positive_selected_suffix_only_256_competitive => (1149; "scanner-positive", 256usize, "suffix-only", "selected", true);
    scanner_positive_nfa_suffix_only_256, scanner_positive_nfa_suffix_only_256_competitive => (1150; "scanner-positive", 256usize, "suffix-only", "nfa", true);
    scanner_positive_cps_suffix_only_256, scanner_positive_cps_suffix_only_256_competitive => (1151; "scanner-positive", 256usize, "suffix-only", "cps", true);
    scanner_positive_count_cps_suffix_only_256, scanner_positive_count_cps_suffix_only_256_competitive => (1152; "scanner-positive", 256usize, "suffix-only", "count-cps", true);
    scanner_positive_selected_failed_candidates_256, scanner_positive_selected_failed_candidates_256_competitive => (1153; "scanner-positive", 256usize, "failed-candidates", "selected", true);
    scanner_positive_nfa_failed_candidates_256, scanner_positive_nfa_failed_candidates_256_competitive => (1154; "scanner-positive", 256usize, "failed-candidates", "nfa", true);
    scanner_positive_cps_failed_candidates_256, scanner_positive_cps_failed_candidates_256_competitive => (1155; "scanner-positive", 256usize, "failed-candidates", "cps", true);
    scanner_positive_count_cps_failed_candidates_256, scanner_positive_count_cps_failed_candidates_256_competitive => (1156; "scanner-positive", 256usize, "failed-candidates", "count-cps", true);
    scanner_positive_selected_long_decoys_256, scanner_positive_selected_long_decoys_256_competitive => (1157; "scanner-positive", 256usize, "long-decoys", "selected", true);
    scanner_positive_nfa_long_decoys_256, scanner_positive_nfa_long_decoys_256_competitive => (1158; "scanner-positive", 256usize, "long-decoys", "nfa", true);
    scanner_positive_cps_long_decoys_256, scanner_positive_cps_long_decoys_256_competitive => (1159; "scanner-positive", 256usize, "long-decoys", "cps", true);
    scanner_positive_count_cps_long_decoys_256, scanner_positive_count_cps_long_decoys_256_competitive => (1160; "scanner-positive", 256usize, "long-decoys", "count-cps", true);
    scanner_positive_selected_mixed_decoys_256, scanner_positive_selected_mixed_decoys_256_competitive => (1161; "scanner-positive", 256usize, "mixed-decoys", "selected", true);
    scanner_positive_nfa_mixed_decoys_256, scanner_positive_nfa_mixed_decoys_256_competitive => (1162; "scanner-positive", 256usize, "mixed-decoys", "nfa", true);
    scanner_positive_cps_mixed_decoys_256, scanner_positive_cps_mixed_decoys_256_competitive => (1163; "scanner-positive", 256usize, "mixed-decoys", "cps", true);
    scanner_positive_count_cps_mixed_decoys_256, scanner_positive_count_cps_mixed_decoys_256_competitive => (1164; "scanner-positive", 256usize, "mixed-decoys", "count-cps", true);
    scanner_positive_selected_background_257, scanner_positive_selected_background_257_competitive => (1165; "scanner-positive", 257usize, "background", "selected", true);
    scanner_positive_nfa_background_257, scanner_positive_nfa_background_257_competitive => (1166; "scanner-positive", 257usize, "background", "nfa", true);
    scanner_positive_cps_background_257, scanner_positive_cps_background_257_competitive => (1167; "scanner-positive", 257usize, "background", "cps", true);
    scanner_positive_count_cps_background_257, scanner_positive_count_cps_background_257_competitive => (1168; "scanner-positive", 257usize, "background", "count-cps", true);
    scanner_positive_selected_sparse_257, scanner_positive_selected_sparse_257_competitive => (1169; "scanner-positive", 257usize, "sparse", "selected", true);
    scanner_positive_nfa_sparse_257, scanner_positive_nfa_sparse_257_competitive => (1170; "scanner-positive", 257usize, "sparse", "nfa", true);
    scanner_positive_cps_sparse_257, scanner_positive_cps_sparse_257_competitive => (1171; "scanner-positive", 257usize, "sparse", "cps", true);
    scanner_positive_count_cps_sparse_257, scanner_positive_count_cps_sparse_257_competitive => (1172; "scanner-positive", 257usize, "sparse", "count-cps", true);
    scanner_positive_selected_dense_257, scanner_positive_selected_dense_257_competitive => (1173; "scanner-positive", 257usize, "dense", "selected", true);
    scanner_positive_nfa_dense_257, scanner_positive_nfa_dense_257_competitive => (1174; "scanner-positive", 257usize, "dense", "nfa", true);
    scanner_positive_cps_dense_257, scanner_positive_cps_dense_257_competitive => (1175; "scanner-positive", 257usize, "dense", "cps", true);
    scanner_positive_count_cps_dense_257, scanner_positive_count_cps_dense_257_competitive => (1176; "scanner-positive", 257usize, "dense", "count-cps", true);
    scanner_positive_selected_unicode_257, scanner_positive_selected_unicode_257_competitive => (1177; "scanner-positive", 257usize, "unicode", "selected", true);
    scanner_positive_nfa_unicode_257, scanner_positive_nfa_unicode_257_competitive => (1178; "scanner-positive", 257usize, "unicode", "nfa", true);
    scanner_positive_cps_unicode_257, scanner_positive_cps_unicode_257_competitive => (1179; "scanner-positive", 257usize, "unicode", "cps", true);
    scanner_positive_count_cps_unicode_257, scanner_positive_count_cps_unicode_257_competitive => (1180; "scanner-positive", 257usize, "unicode", "count-cps", true);
    scanner_positive_selected_unicode_dense_257, scanner_positive_selected_unicode_dense_257_competitive => (1181; "scanner-positive", 257usize, "unicode-dense", "selected", true);
    scanner_positive_nfa_unicode_dense_257, scanner_positive_nfa_unicode_dense_257_competitive => (1182; "scanner-positive", 257usize, "unicode-dense", "nfa", true);
    scanner_positive_cps_unicode_dense_257, scanner_positive_cps_unicode_dense_257_competitive => (1183; "scanner-positive", 257usize, "unicode-dense", "cps", true);
    scanner_positive_count_cps_unicode_dense_257, scanner_positive_count_cps_unicode_dense_257_competitive => (1184; "scanner-positive", 257usize, "unicode-dense", "count-cps", true);
    scanner_positive_selected_prefix_only_257, scanner_positive_selected_prefix_only_257_competitive => (1185; "scanner-positive", 257usize, "prefix-only", "selected", true);
    scanner_positive_nfa_prefix_only_257, scanner_positive_nfa_prefix_only_257_competitive => (1186; "scanner-positive", 257usize, "prefix-only", "nfa", true);
    scanner_positive_cps_prefix_only_257, scanner_positive_cps_prefix_only_257_competitive => (1187; "scanner-positive", 257usize, "prefix-only", "cps", true);
    scanner_positive_count_cps_prefix_only_257, scanner_positive_count_cps_prefix_only_257_competitive => (1188; "scanner-positive", 257usize, "prefix-only", "count-cps", true);
    scanner_positive_selected_suffix_only_257, scanner_positive_selected_suffix_only_257_competitive => (1189; "scanner-positive", 257usize, "suffix-only", "selected", true);
    scanner_positive_nfa_suffix_only_257, scanner_positive_nfa_suffix_only_257_competitive => (1190; "scanner-positive", 257usize, "suffix-only", "nfa", true);
    scanner_positive_cps_suffix_only_257, scanner_positive_cps_suffix_only_257_competitive => (1191; "scanner-positive", 257usize, "suffix-only", "cps", true);
    scanner_positive_count_cps_suffix_only_257, scanner_positive_count_cps_suffix_only_257_competitive => (1192; "scanner-positive", 257usize, "suffix-only", "count-cps", true);
    scanner_positive_selected_failed_candidates_257, scanner_positive_selected_failed_candidates_257_competitive => (1193; "scanner-positive", 257usize, "failed-candidates", "selected", true);
    scanner_positive_nfa_failed_candidates_257, scanner_positive_nfa_failed_candidates_257_competitive => (1194; "scanner-positive", 257usize, "failed-candidates", "nfa", true);
    scanner_positive_cps_failed_candidates_257, scanner_positive_cps_failed_candidates_257_competitive => (1195; "scanner-positive", 257usize, "failed-candidates", "cps", true);
    scanner_positive_count_cps_failed_candidates_257, scanner_positive_count_cps_failed_candidates_257_competitive => (1196; "scanner-positive", 257usize, "failed-candidates", "count-cps", true);
    scanner_positive_selected_long_decoys_257, scanner_positive_selected_long_decoys_257_competitive => (1197; "scanner-positive", 257usize, "long-decoys", "selected", true);
    scanner_positive_nfa_long_decoys_257, scanner_positive_nfa_long_decoys_257_competitive => (1198; "scanner-positive", 257usize, "long-decoys", "nfa", true);
    scanner_positive_cps_long_decoys_257, scanner_positive_cps_long_decoys_257_competitive => (1199; "scanner-positive", 257usize, "long-decoys", "cps", true);
    scanner_positive_count_cps_long_decoys_257, scanner_positive_count_cps_long_decoys_257_competitive => (1200; "scanner-positive", 257usize, "long-decoys", "count-cps", true);
    scanner_positive_selected_mixed_decoys_257, scanner_positive_selected_mixed_decoys_257_competitive => (1201; "scanner-positive", 257usize, "mixed-decoys", "selected", true);
    scanner_positive_nfa_mixed_decoys_257, scanner_positive_nfa_mixed_decoys_257_competitive => (1202; "scanner-positive", 257usize, "mixed-decoys", "nfa", true);
    scanner_positive_cps_mixed_decoys_257, scanner_positive_cps_mixed_decoys_257_competitive => (1203; "scanner-positive", 257usize, "mixed-decoys", "cps", true);
    scanner_positive_count_cps_mixed_decoys_257, scanner_positive_count_cps_mixed_decoys_257_competitive => (1204; "scanner-positive", 257usize, "mixed-decoys", "count-cps", true);
    scanner_positive_selected_background_4096, scanner_positive_selected_background_4096_competitive => (1205; "scanner-positive", 4096usize, "background", "selected", true);
    scanner_positive_nfa_background_4096, scanner_positive_nfa_background_4096_competitive => (1206; "scanner-positive", 4096usize, "background", "nfa", true);
    scanner_positive_cps_background_4096, scanner_positive_cps_background_4096_competitive => (1207; "scanner-positive", 4096usize, "background", "cps", true);
    scanner_positive_count_cps_background_4096, scanner_positive_count_cps_background_4096_competitive => (1208; "scanner-positive", 4096usize, "background", "count-cps", true);
    scanner_positive_selected_sparse_4096, scanner_positive_selected_sparse_4096_competitive => (1209; "scanner-positive", 4096usize, "sparse", "selected", true);
    scanner_positive_nfa_sparse_4096, scanner_positive_nfa_sparse_4096_competitive => (1210; "scanner-positive", 4096usize, "sparse", "nfa", true);
    scanner_positive_cps_sparse_4096, scanner_positive_cps_sparse_4096_competitive => (1211; "scanner-positive", 4096usize, "sparse", "cps", true);
    scanner_positive_count_cps_sparse_4096, scanner_positive_count_cps_sparse_4096_competitive => (1212; "scanner-positive", 4096usize, "sparse", "count-cps", true);
    scanner_positive_selected_dense_4096, scanner_positive_selected_dense_4096_competitive => (1213; "scanner-positive", 4096usize, "dense", "selected", true);
    scanner_positive_nfa_dense_4096, scanner_positive_nfa_dense_4096_competitive => (1214; "scanner-positive", 4096usize, "dense", "nfa", true);
    scanner_positive_cps_dense_4096, scanner_positive_cps_dense_4096_competitive => (1215; "scanner-positive", 4096usize, "dense", "cps", true);
    scanner_positive_count_cps_dense_4096, scanner_positive_count_cps_dense_4096_competitive => (1216; "scanner-positive", 4096usize, "dense", "count-cps", true);
    scanner_positive_selected_unicode_4096, scanner_positive_selected_unicode_4096_competitive => (1217; "scanner-positive", 4096usize, "unicode", "selected", true);
    scanner_positive_nfa_unicode_4096, scanner_positive_nfa_unicode_4096_competitive => (1218; "scanner-positive", 4096usize, "unicode", "nfa", true);
    scanner_positive_cps_unicode_4096, scanner_positive_cps_unicode_4096_competitive => (1219; "scanner-positive", 4096usize, "unicode", "cps", true);
    scanner_positive_count_cps_unicode_4096, scanner_positive_count_cps_unicode_4096_competitive => (1220; "scanner-positive", 4096usize, "unicode", "count-cps", true);
    scanner_positive_selected_unicode_dense_4096, scanner_positive_selected_unicode_dense_4096_competitive => (1221; "scanner-positive", 4096usize, "unicode-dense", "selected", true);
    scanner_positive_nfa_unicode_dense_4096, scanner_positive_nfa_unicode_dense_4096_competitive => (1222; "scanner-positive", 4096usize, "unicode-dense", "nfa", true);
    scanner_positive_cps_unicode_dense_4096, scanner_positive_cps_unicode_dense_4096_competitive => (1223; "scanner-positive", 4096usize, "unicode-dense", "cps", true);
    scanner_positive_count_cps_unicode_dense_4096, scanner_positive_count_cps_unicode_dense_4096_competitive => (1224; "scanner-positive", 4096usize, "unicode-dense", "count-cps", true);
    scanner_positive_selected_prefix_only_4096, scanner_positive_selected_prefix_only_4096_competitive => (1225; "scanner-positive", 4096usize, "prefix-only", "selected", true);
    scanner_positive_nfa_prefix_only_4096, scanner_positive_nfa_prefix_only_4096_competitive => (1226; "scanner-positive", 4096usize, "prefix-only", "nfa", true);
    scanner_positive_cps_prefix_only_4096, scanner_positive_cps_prefix_only_4096_competitive => (1227; "scanner-positive", 4096usize, "prefix-only", "cps", true);
    scanner_positive_count_cps_prefix_only_4096, scanner_positive_count_cps_prefix_only_4096_competitive => (1228; "scanner-positive", 4096usize, "prefix-only", "count-cps", true);
    scanner_positive_selected_suffix_only_4096, scanner_positive_selected_suffix_only_4096_competitive => (1229; "scanner-positive", 4096usize, "suffix-only", "selected", true);
    scanner_positive_nfa_suffix_only_4096, scanner_positive_nfa_suffix_only_4096_competitive => (1230; "scanner-positive", 4096usize, "suffix-only", "nfa", true);
    scanner_positive_cps_suffix_only_4096, scanner_positive_cps_suffix_only_4096_competitive => (1231; "scanner-positive", 4096usize, "suffix-only", "cps", true);
    scanner_positive_count_cps_suffix_only_4096, scanner_positive_count_cps_suffix_only_4096_competitive => (1232; "scanner-positive", 4096usize, "suffix-only", "count-cps", true);
    scanner_positive_selected_failed_candidates_4096, scanner_positive_selected_failed_candidates_4096_competitive => (1233; "scanner-positive", 4096usize, "failed-candidates", "selected", true);
    scanner_positive_nfa_failed_candidates_4096, scanner_positive_nfa_failed_candidates_4096_competitive => (1234; "scanner-positive", 4096usize, "failed-candidates", "nfa", true);
    scanner_positive_cps_failed_candidates_4096, scanner_positive_cps_failed_candidates_4096_competitive => (1235; "scanner-positive", 4096usize, "failed-candidates", "cps", true);
    scanner_positive_count_cps_failed_candidates_4096, scanner_positive_count_cps_failed_candidates_4096_competitive => (1236; "scanner-positive", 4096usize, "failed-candidates", "count-cps", true);
    scanner_positive_selected_long_decoys_4096, scanner_positive_selected_long_decoys_4096_competitive => (1237; "scanner-positive", 4096usize, "long-decoys", "selected", true);
    scanner_positive_nfa_long_decoys_4096, scanner_positive_nfa_long_decoys_4096_competitive => (1238; "scanner-positive", 4096usize, "long-decoys", "nfa", true);
    scanner_positive_cps_long_decoys_4096, scanner_positive_cps_long_decoys_4096_competitive => (1239; "scanner-positive", 4096usize, "long-decoys", "cps", true);
    scanner_positive_count_cps_long_decoys_4096, scanner_positive_count_cps_long_decoys_4096_competitive => (1240; "scanner-positive", 4096usize, "long-decoys", "count-cps", true);
    scanner_positive_selected_mixed_decoys_4096, scanner_positive_selected_mixed_decoys_4096_competitive => (1241; "scanner-positive", 4096usize, "mixed-decoys", "selected", true);
    scanner_positive_nfa_mixed_decoys_4096, scanner_positive_nfa_mixed_decoys_4096_competitive => (1242; "scanner-positive", 4096usize, "mixed-decoys", "nfa", true);
    scanner_positive_cps_mixed_decoys_4096, scanner_positive_cps_mixed_decoys_4096_competitive => (1243; "scanner-positive", 4096usize, "mixed-decoys", "cps", true);
    scanner_positive_count_cps_mixed_decoys_4096, scanner_positive_count_cps_mixed_decoys_4096_competitive => (1244; "scanner-positive", 4096usize, "mixed-decoys", "count-cps", true);
    scanner_positive_selected_background_4097, scanner_positive_selected_background_4097_competitive => (1245; "scanner-positive", 4097usize, "background", "selected", true);
    scanner_positive_nfa_background_4097, scanner_positive_nfa_background_4097_competitive => (1246; "scanner-positive", 4097usize, "background", "nfa", true);
    scanner_positive_cps_background_4097, scanner_positive_cps_background_4097_competitive => (1247; "scanner-positive", 4097usize, "background", "cps", true);
    scanner_positive_count_cps_background_4097, scanner_positive_count_cps_background_4097_competitive => (1248; "scanner-positive", 4097usize, "background", "count-cps", true);
    scanner_positive_selected_sparse_4097, scanner_positive_selected_sparse_4097_competitive => (1249; "scanner-positive", 4097usize, "sparse", "selected", true);
    scanner_positive_nfa_sparse_4097, scanner_positive_nfa_sparse_4097_competitive => (1250; "scanner-positive", 4097usize, "sparse", "nfa", true);
    scanner_positive_cps_sparse_4097, scanner_positive_cps_sparse_4097_competitive => (1251; "scanner-positive", 4097usize, "sparse", "cps", true);
    scanner_positive_count_cps_sparse_4097, scanner_positive_count_cps_sparse_4097_competitive => (1252; "scanner-positive", 4097usize, "sparse", "count-cps", true);
    scanner_positive_selected_dense_4097, scanner_positive_selected_dense_4097_competitive => (1253; "scanner-positive", 4097usize, "dense", "selected", true);
    scanner_positive_nfa_dense_4097, scanner_positive_nfa_dense_4097_competitive => (1254; "scanner-positive", 4097usize, "dense", "nfa", true);
    scanner_positive_cps_dense_4097, scanner_positive_cps_dense_4097_competitive => (1255; "scanner-positive", 4097usize, "dense", "cps", true);
    scanner_positive_count_cps_dense_4097, scanner_positive_count_cps_dense_4097_competitive => (1256; "scanner-positive", 4097usize, "dense", "count-cps", true);
    scanner_positive_selected_unicode_4097, scanner_positive_selected_unicode_4097_competitive => (1257; "scanner-positive", 4097usize, "unicode", "selected", true);
    scanner_positive_nfa_unicode_4097, scanner_positive_nfa_unicode_4097_competitive => (1258; "scanner-positive", 4097usize, "unicode", "nfa", true);
    scanner_positive_cps_unicode_4097, scanner_positive_cps_unicode_4097_competitive => (1259; "scanner-positive", 4097usize, "unicode", "cps", true);
    scanner_positive_count_cps_unicode_4097, scanner_positive_count_cps_unicode_4097_competitive => (1260; "scanner-positive", 4097usize, "unicode", "count-cps", true);
    scanner_positive_selected_unicode_dense_4097, scanner_positive_selected_unicode_dense_4097_competitive => (1261; "scanner-positive", 4097usize, "unicode-dense", "selected", true);
    scanner_positive_nfa_unicode_dense_4097, scanner_positive_nfa_unicode_dense_4097_competitive => (1262; "scanner-positive", 4097usize, "unicode-dense", "nfa", true);
    scanner_positive_cps_unicode_dense_4097, scanner_positive_cps_unicode_dense_4097_competitive => (1263; "scanner-positive", 4097usize, "unicode-dense", "cps", true);
    scanner_positive_count_cps_unicode_dense_4097, scanner_positive_count_cps_unicode_dense_4097_competitive => (1264; "scanner-positive", 4097usize, "unicode-dense", "count-cps", true);
    scanner_positive_selected_prefix_only_4097, scanner_positive_selected_prefix_only_4097_competitive => (1265; "scanner-positive", 4097usize, "prefix-only", "selected", true);
    scanner_positive_nfa_prefix_only_4097, scanner_positive_nfa_prefix_only_4097_competitive => (1266; "scanner-positive", 4097usize, "prefix-only", "nfa", true);
    scanner_positive_cps_prefix_only_4097, scanner_positive_cps_prefix_only_4097_competitive => (1267; "scanner-positive", 4097usize, "prefix-only", "cps", true);
    scanner_positive_count_cps_prefix_only_4097, scanner_positive_count_cps_prefix_only_4097_competitive => (1268; "scanner-positive", 4097usize, "prefix-only", "count-cps", true);
    scanner_positive_selected_suffix_only_4097, scanner_positive_selected_suffix_only_4097_competitive => (1269; "scanner-positive", 4097usize, "suffix-only", "selected", true);
    scanner_positive_nfa_suffix_only_4097, scanner_positive_nfa_suffix_only_4097_competitive => (1270; "scanner-positive", 4097usize, "suffix-only", "nfa", true);
    scanner_positive_cps_suffix_only_4097, scanner_positive_cps_suffix_only_4097_competitive => (1271; "scanner-positive", 4097usize, "suffix-only", "cps", true);
    scanner_positive_count_cps_suffix_only_4097, scanner_positive_count_cps_suffix_only_4097_competitive => (1272; "scanner-positive", 4097usize, "suffix-only", "count-cps", true);
    scanner_positive_selected_failed_candidates_4097, scanner_positive_selected_failed_candidates_4097_competitive => (1273; "scanner-positive", 4097usize, "failed-candidates", "selected", true);
    scanner_positive_nfa_failed_candidates_4097, scanner_positive_nfa_failed_candidates_4097_competitive => (1274; "scanner-positive", 4097usize, "failed-candidates", "nfa", true);
    scanner_positive_cps_failed_candidates_4097, scanner_positive_cps_failed_candidates_4097_competitive => (1275; "scanner-positive", 4097usize, "failed-candidates", "cps", true);
    scanner_positive_count_cps_failed_candidates_4097, scanner_positive_count_cps_failed_candidates_4097_competitive => (1276; "scanner-positive", 4097usize, "failed-candidates", "count-cps", true);
    scanner_positive_selected_long_decoys_4097, scanner_positive_selected_long_decoys_4097_competitive => (1277; "scanner-positive", 4097usize, "long-decoys", "selected", true);
    scanner_positive_nfa_long_decoys_4097, scanner_positive_nfa_long_decoys_4097_competitive => (1278; "scanner-positive", 4097usize, "long-decoys", "nfa", true);
    scanner_positive_cps_long_decoys_4097, scanner_positive_cps_long_decoys_4097_competitive => (1279; "scanner-positive", 4097usize, "long-decoys", "cps", true);
    scanner_positive_count_cps_long_decoys_4097, scanner_positive_count_cps_long_decoys_4097_competitive => (1280; "scanner-positive", 4097usize, "long-decoys", "count-cps", true);
    scanner_positive_selected_mixed_decoys_4097, scanner_positive_selected_mixed_decoys_4097_competitive => (1281; "scanner-positive", 4097usize, "mixed-decoys", "selected", true);
    scanner_positive_nfa_mixed_decoys_4097, scanner_positive_nfa_mixed_decoys_4097_competitive => (1282; "scanner-positive", 4097usize, "mixed-decoys", "nfa", true);
    scanner_positive_cps_mixed_decoys_4097, scanner_positive_cps_mixed_decoys_4097_competitive => (1283; "scanner-positive", 4097usize, "mixed-decoys", "cps", true);
    scanner_positive_count_cps_mixed_decoys_4097, scanner_positive_count_cps_mixed_decoys_4097_competitive => (1284; "scanner-positive", 4097usize, "mixed-decoys", "count-cps", true);
    scanner_positive_selected_background_65536, scanner_positive_selected_background_65536_competitive => (1285; "scanner-positive", 65536usize, "background", "selected", true);
    scanner_positive_nfa_background_65536, scanner_positive_nfa_background_65536_competitive => (1286; "scanner-positive", 65536usize, "background", "nfa", true);
    scanner_positive_cps_background_65536, scanner_positive_cps_background_65536_competitive => (1287; "scanner-positive", 65536usize, "background", "cps", true);
    scanner_positive_count_cps_background_65536, scanner_positive_count_cps_background_65536_competitive => (1288; "scanner-positive", 65536usize, "background", "count-cps", true);
    scanner_positive_selected_sparse_65536, scanner_positive_selected_sparse_65536_competitive => (1289; "scanner-positive", 65536usize, "sparse", "selected", true);
    scanner_positive_nfa_sparse_65536, scanner_positive_nfa_sparse_65536_competitive => (1290; "scanner-positive", 65536usize, "sparse", "nfa", true);
    scanner_positive_cps_sparse_65536, scanner_positive_cps_sparse_65536_competitive => (1291; "scanner-positive", 65536usize, "sparse", "cps", true);
    scanner_positive_count_cps_sparse_65536, scanner_positive_count_cps_sparse_65536_competitive => (1292; "scanner-positive", 65536usize, "sparse", "count-cps", true);
    scanner_positive_selected_dense_65536, scanner_positive_selected_dense_65536_competitive => (1293; "scanner-positive", 65536usize, "dense", "selected", true);
    scanner_positive_nfa_dense_65536, scanner_positive_nfa_dense_65536_competitive => (1294; "scanner-positive", 65536usize, "dense", "nfa", true);
    scanner_positive_cps_dense_65536, scanner_positive_cps_dense_65536_competitive => (1295; "scanner-positive", 65536usize, "dense", "cps", true);
    scanner_positive_count_cps_dense_65536, scanner_positive_count_cps_dense_65536_competitive => (1296; "scanner-positive", 65536usize, "dense", "count-cps", true);
    scanner_positive_selected_unicode_65536, scanner_positive_selected_unicode_65536_competitive => (1297; "scanner-positive", 65536usize, "unicode", "selected", true);
    scanner_positive_nfa_unicode_65536, scanner_positive_nfa_unicode_65536_competitive => (1298; "scanner-positive", 65536usize, "unicode", "nfa", true);
    scanner_positive_cps_unicode_65536, scanner_positive_cps_unicode_65536_competitive => (1299; "scanner-positive", 65536usize, "unicode", "cps", true);
    scanner_positive_count_cps_unicode_65536, scanner_positive_count_cps_unicode_65536_competitive => (1300; "scanner-positive", 65536usize, "unicode", "count-cps", true);
    scanner_positive_selected_unicode_dense_65536, scanner_positive_selected_unicode_dense_65536_competitive => (1301; "scanner-positive", 65536usize, "unicode-dense", "selected", true);
    scanner_positive_nfa_unicode_dense_65536, scanner_positive_nfa_unicode_dense_65536_competitive => (1302; "scanner-positive", 65536usize, "unicode-dense", "nfa", true);
    scanner_positive_cps_unicode_dense_65536, scanner_positive_cps_unicode_dense_65536_competitive => (1303; "scanner-positive", 65536usize, "unicode-dense", "cps", true);
    scanner_positive_count_cps_unicode_dense_65536, scanner_positive_count_cps_unicode_dense_65536_competitive => (1304; "scanner-positive", 65536usize, "unicode-dense", "count-cps", true);
    scanner_positive_selected_prefix_only_65536, scanner_positive_selected_prefix_only_65536_competitive => (1305; "scanner-positive", 65536usize, "prefix-only", "selected", true);
    scanner_positive_nfa_prefix_only_65536, scanner_positive_nfa_prefix_only_65536_competitive => (1306; "scanner-positive", 65536usize, "prefix-only", "nfa", true);
    scanner_positive_cps_prefix_only_65536, scanner_positive_cps_prefix_only_65536_competitive => (1307; "scanner-positive", 65536usize, "prefix-only", "cps", true);
    scanner_positive_count_cps_prefix_only_65536, scanner_positive_count_cps_prefix_only_65536_competitive => (1308; "scanner-positive", 65536usize, "prefix-only", "count-cps", true);
    scanner_positive_selected_suffix_only_65536, scanner_positive_selected_suffix_only_65536_competitive => (1309; "scanner-positive", 65536usize, "suffix-only", "selected", true);
    scanner_positive_nfa_suffix_only_65536, scanner_positive_nfa_suffix_only_65536_competitive => (1310; "scanner-positive", 65536usize, "suffix-only", "nfa", true);
    scanner_positive_cps_suffix_only_65536, scanner_positive_cps_suffix_only_65536_competitive => (1311; "scanner-positive", 65536usize, "suffix-only", "cps", true);
    scanner_positive_count_cps_suffix_only_65536, scanner_positive_count_cps_suffix_only_65536_competitive => (1312; "scanner-positive", 65536usize, "suffix-only", "count-cps", true);
    scanner_positive_selected_failed_candidates_65536, scanner_positive_selected_failed_candidates_65536_competitive => (1313; "scanner-positive", 65536usize, "failed-candidates", "selected", true);
    scanner_positive_nfa_failed_candidates_65536, scanner_positive_nfa_failed_candidates_65536_competitive => (1314; "scanner-positive", 65536usize, "failed-candidates", "nfa", true);
    scanner_positive_cps_failed_candidates_65536, scanner_positive_cps_failed_candidates_65536_competitive => (1315; "scanner-positive", 65536usize, "failed-candidates", "cps", true);
    scanner_positive_count_cps_failed_candidates_65536, scanner_positive_count_cps_failed_candidates_65536_competitive => (1316; "scanner-positive", 65536usize, "failed-candidates", "count-cps", true);
    scanner_positive_selected_long_decoys_65536, scanner_positive_selected_long_decoys_65536_competitive => (1317; "scanner-positive", 65536usize, "long-decoys", "selected", true);
    scanner_positive_nfa_long_decoys_65536, scanner_positive_nfa_long_decoys_65536_competitive => (1318; "scanner-positive", 65536usize, "long-decoys", "nfa", true);
    scanner_positive_cps_long_decoys_65536, scanner_positive_cps_long_decoys_65536_competitive => (1319; "scanner-positive", 65536usize, "long-decoys", "cps", true);
    scanner_positive_count_cps_long_decoys_65536, scanner_positive_count_cps_long_decoys_65536_competitive => (1320; "scanner-positive", 65536usize, "long-decoys", "count-cps", true);
    scanner_positive_selected_mixed_decoys_65536, scanner_positive_selected_mixed_decoys_65536_competitive => (1321; "scanner-positive", 65536usize, "mixed-decoys", "selected", true);
    scanner_positive_nfa_mixed_decoys_65536, scanner_positive_nfa_mixed_decoys_65536_competitive => (1322; "scanner-positive", 65536usize, "mixed-decoys", "nfa", true);
    scanner_positive_cps_mixed_decoys_65536, scanner_positive_cps_mixed_decoys_65536_competitive => (1323; "scanner-positive", 65536usize, "mixed-decoys", "cps", true);
    scanner_positive_count_cps_mixed_decoys_65536, scanner_positive_count_cps_mixed_decoys_65536_competitive => (1324; "scanner-positive", 65536usize, "mixed-decoys", "count-cps", true);
);
