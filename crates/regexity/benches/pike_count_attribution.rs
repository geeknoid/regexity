#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::panic,
    clippy::unwrap_used,
    reason = "benchmark harness"
)]

//! Attribute public Count implementations before changing capture tracking.

use regexity::{Regex, regex};
use regexity_macros_impl::{PlanBackend, RegexBuilder, RegexOperation};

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
    text.extend(std::iter::repeat_n('~', len - text.len()));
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

pub fn native_input(name: &str, len: usize, regime: &str) -> (String, &'static str) {
    let case = case(name);
    (materialize(case, len, regime), case.pattern)
}

pub fn native_function(name: &str, variant: &str) -> fn(&str) -> usize {
    count_function(case(name), variant)
}

pub fn native_plan(name: &str, variant: &str) -> Result<String, String> {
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
    let text = std::hint::black_box(text);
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
    count(std::hint::black_box(text))
}

fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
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
                        assert!(text.chars().any(|ch| !ch.is_ascii()));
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
