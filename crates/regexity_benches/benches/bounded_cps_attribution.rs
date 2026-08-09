#![allow(
    missing_docs,
    clippy::panic,
    clippy::unwrap_used,
    reason = "bounded public-operation attribution"
)]

use std::env;
use std::hint;

use regexity::{Regex, regex};
use regexity_macros_impl::{PlanBackend, RegexBuilder};
use std::iter;

struct Case {
    name: &'static str,
    pattern: &'static str,
    sample: &'static str,
    count: fn(&str) -> usize,
}

macro_rules! case {
    ($constant:ident, $matcher:ident, $name:literal, $pattern:literal) => {
        regex!($matcher, $pattern, dialect = Rust, force_backend = Cps);
        const $constant: Case = Case {
            name: $name,
            pattern: $pattern,
            sample: "aaaX",
            count: |text| $matcher.count(text),
        };
    };
}

case!(NEGATIVE, Negative, "negative", r"([^/]{1,50})X");
case!(STOPS, Stops, "stops", r"([^,/]{0,50})X");
case!(POSITIVE, Positive, "positive", r"([a-z]{1,50})X");
case!(OPTIONAL, Optional, "optional", r"([a-z]{0,4})X");
case!(ENDING, Ending, "ending", r"([^/]{1,4})\z");
case!(BOUNDARY, Boundary, "boundary", r"([^/]{1,4})\b");
case!(UNBOUNDED, Unbounded, "unbounded", r"([a-z]+)X");

const CASES: &[Case] = &[
    NEGATIVE, STOPS, POSITIVE, OPTIONAL, ENDING, BOUNDARY, UNBOUNDED,
];

#[unsafe(export_name = "regexity_bench_bounded_cps_measure_boundary")]
#[inline(never)]
fn measure_boundary(case: &Case, text: &str, empty: bool) -> usize {
    if empty {
        return 0;
    }
    (case.count)(hint::black_box(text))
}

fn case(name: &str) -> &'static Case {
    CASES.iter().find(|case| case.name == name).unwrap()
}

fn text(case: &Case, len: usize, regime: &str) -> String {
    let mut text = match regime {
        "background" => "~".repeat(len),
        "dense" => "aaaX~".repeat(len.div_ceil(5)),
        "unicode" => "\u{1f603}".repeat(len.div_ceil(4)),
        "sparse" => {
            let prefix = len.checked_sub(case.sample.len()).unwrap();
            format!("{}{sample}", "~".repeat(prefix), sample = case.sample)
        }
        other => panic!("unknown regime {other}"),
    };
    if regime == "unicode" {
        while text.len() > len {
            text.pop();
        }
        text.extend(iter::repeat_n('~', len - text.len()));
    } else {
        text.truncate(len);
    }
    assert_eq!(text.len(), len);
    text
}

fn profile_main() {
    let args = env::args().skip(1).collect::<Vec<_>>();
    match args.first().map(String::as_str) {
        Some("--profile-symbol") => {
            println!("regexity_bench_bounded_cps_measure_boundary");
            return;
        }
        Some("--cases") => {
            for case in CASES {
                println!("{}", case.name);
            }
            return;
        }
        Some("--plans") => {
            println!("family\tprimary\tcount\tdispatch\tsource_bytes");
            for case in CASES {
                let (tokens, facts) = RegexBuilder::new("BoundedAttribution", case.pattern)
                    .dialect(regexity_macros_impl::dialect::Dialect::Rust)
                    .force_backend(PlanBackend::Cps)
                    .build_reporting()
                    .unwrap();
                assert_eq!(facts.backends.chosen, PlanBackend::Cps, "{}", case.name);
                assert!(!facts.operations.find().dispatch.banded, "{}", case.name);
                println!(
                    "{}\t{:?}\t{:?}\t{:?}\t{}",
                    case.name,
                    facts.backends.chosen,
                    facts.operations.count().backends.chosen,
                    facts.operations.find().dispatch,
                    tokens.to_string().len()
                );
            }
            return;
        }
        Some("--sample-check") => {
            for case in CASES {
                let reference = regex::Regex::new(case.pattern).unwrap();
                let expected = reference.find_iter(case.sample).count();
                assert!(expected > 0, "{}", case.name);
                assert_eq!((case.count)(case.sample), expected, "{}", case.name);
            }
            return;
        }
        _ => {}
    }
    let case = case(&args[0]);
    let len = args[1].parse().unwrap();
    let text = text(case, len, &args[2]);
    if args.get(3).is_some_and(|arg| arg == "--check") {
        let reference = regex::Regex::new(case.pattern).unwrap();
        assert_eq!(
            (case.count)(&text),
            reference.find_iter(&text).count(),
            "{}/{}",
            case.name,
            args[2]
        );
        return;
    }
    let count = measure_boundary(case, &text, args.get(3).is_some_and(|arg| arg == "--empty"));
    println!("{}\t{}\t{}\t{count}", case.name, len, args[2]);
}

include!("support/attribution_benchmark.rs");

struct AttributionInput {
    run: fn(&str) -> usize,
    reference_run: fn(&regex::Regex, &str) -> usize,
    reference: regex::Regex,
    text: String,
    repetitions: usize,
}

fn finish_attribution(input: AttributionInput) -> AttributionInput {
    assert_eq!(
        run_attribution(&input),
        run_attribution_competitive(&input),
        "competitive operation disagrees"
    );
    input
}

fn run_attribution(input: &AttributionInput) -> usize {
    (0..input.repetitions)
        .map(|_| (input.run)(hint::black_box(&input.text)))
        .sum()
}

fn run_attribution_competitive(input: &AttributionInput) -> usize {
    (0..input.repetitions)
        .map(|_| (input.reference_run)(&input.reference, hint::black_box(&input.text)))
        .sum()
}

fn prepare_attribution(index: usize, length: usize, regime: &str) -> AttributionInput {
    let case = &CASES[index];
    finish_attribution(AttributionInput {
        run: case.count,
        reference_run: |reference, text| reference.find_iter(text).count(),
        reference: regex::Regex::new(case.pattern).expect("competitive bounded pattern compiles"),
        text: text(case, length, regime),
        repetitions: 1,
    })
}

paired_attribution_benchmarks!("bounded_cps_attribution", "count", AttributionInput, prepare_attribution, run_attribution, run_attribution_competitive;
    negative_background_256, negative_background_256_competitive => (0; 0usize, 256usize, "background");
    negative_sparse_256, negative_sparse_256_competitive => (1; 0usize, 256usize, "sparse");
    negative_dense_256, negative_dense_256_competitive => (2; 0usize, 256usize, "dense");
    negative_unicode_256, negative_unicode_256_competitive => (3; 0usize, 256usize, "unicode");
    negative_background_4096, negative_background_4096_competitive => (4; 0usize, 4096usize, "background");
    negative_sparse_4096, negative_sparse_4096_competitive => (5; 0usize, 4096usize, "sparse");
    negative_dense_4096, negative_dense_4096_competitive => (6; 0usize, 4096usize, "dense");
    negative_unicode_4096, negative_unicode_4096_competitive => (7; 0usize, 4096usize, "unicode");
    negative_background_65536, negative_background_65536_competitive => (8; 0usize, 65536usize, "background");
    negative_sparse_65536, negative_sparse_65536_competitive => (9; 0usize, 65536usize, "sparse");
    negative_dense_65536, negative_dense_65536_competitive => (10; 0usize, 65536usize, "dense");
    negative_unicode_65536, negative_unicode_65536_competitive => (11; 0usize, 65536usize, "unicode");
    stops_background_256, stops_background_256_competitive => (12; 1usize, 256usize, "background");
    stops_sparse_256, stops_sparse_256_competitive => (13; 1usize, 256usize, "sparse");
    stops_dense_256, stops_dense_256_competitive => (14; 1usize, 256usize, "dense");
    stops_unicode_256, stops_unicode_256_competitive => (15; 1usize, 256usize, "unicode");
    stops_background_4096, stops_background_4096_competitive => (16; 1usize, 4096usize, "background");
    stops_sparse_4096, stops_sparse_4096_competitive => (17; 1usize, 4096usize, "sparse");
    stops_dense_4096, stops_dense_4096_competitive => (18; 1usize, 4096usize, "dense");
    stops_unicode_4096, stops_unicode_4096_competitive => (19; 1usize, 4096usize, "unicode");
    stops_background_65536, stops_background_65536_competitive => (20; 1usize, 65536usize, "background");
    stops_sparse_65536, stops_sparse_65536_competitive => (21; 1usize, 65536usize, "sparse");
    stops_dense_65536, stops_dense_65536_competitive => (22; 1usize, 65536usize, "dense");
    stops_unicode_65536, stops_unicode_65536_competitive => (23; 1usize, 65536usize, "unicode");
    positive_background_256, positive_background_256_competitive => (24; 2usize, 256usize, "background");
    positive_sparse_256, positive_sparse_256_competitive => (25; 2usize, 256usize, "sparse");
    positive_dense_256, positive_dense_256_competitive => (26; 2usize, 256usize, "dense");
    positive_unicode_256, positive_unicode_256_competitive => (27; 2usize, 256usize, "unicode");
    positive_background_4096, positive_background_4096_competitive => (28; 2usize, 4096usize, "background");
    positive_sparse_4096, positive_sparse_4096_competitive => (29; 2usize, 4096usize, "sparse");
    positive_dense_4096, positive_dense_4096_competitive => (30; 2usize, 4096usize, "dense");
    positive_unicode_4096, positive_unicode_4096_competitive => (31; 2usize, 4096usize, "unicode");
    positive_background_65536, positive_background_65536_competitive => (32; 2usize, 65536usize, "background");
    positive_sparse_65536, positive_sparse_65536_competitive => (33; 2usize, 65536usize, "sparse");
    positive_dense_65536, positive_dense_65536_competitive => (34; 2usize, 65536usize, "dense");
    positive_unicode_65536, positive_unicode_65536_competitive => (35; 2usize, 65536usize, "unicode");
    optional_background_256, optional_background_256_competitive => (36; 3usize, 256usize, "background");
    optional_sparse_256, optional_sparse_256_competitive => (37; 3usize, 256usize, "sparse");
    optional_dense_256, optional_dense_256_competitive => (38; 3usize, 256usize, "dense");
    optional_unicode_256, optional_unicode_256_competitive => (39; 3usize, 256usize, "unicode");
    optional_background_4096, optional_background_4096_competitive => (40; 3usize, 4096usize, "background");
    optional_sparse_4096, optional_sparse_4096_competitive => (41; 3usize, 4096usize, "sparse");
    optional_dense_4096, optional_dense_4096_competitive => (42; 3usize, 4096usize, "dense");
    optional_unicode_4096, optional_unicode_4096_competitive => (43; 3usize, 4096usize, "unicode");
    optional_background_65536, optional_background_65536_competitive => (44; 3usize, 65536usize, "background");
    optional_sparse_65536, optional_sparse_65536_competitive => (45; 3usize, 65536usize, "sparse");
    optional_dense_65536, optional_dense_65536_competitive => (46; 3usize, 65536usize, "dense");
    optional_unicode_65536, optional_unicode_65536_competitive => (47; 3usize, 65536usize, "unicode");
    ending_background_256, ending_background_256_competitive => (48; 4usize, 256usize, "background");
    ending_sparse_256, ending_sparse_256_competitive => (49; 4usize, 256usize, "sparse");
    ending_dense_256, ending_dense_256_competitive => (50; 4usize, 256usize, "dense");
    ending_unicode_256, ending_unicode_256_competitive => (51; 4usize, 256usize, "unicode");
    ending_background_4096, ending_background_4096_competitive => (52; 4usize, 4096usize, "background");
    ending_sparse_4096, ending_sparse_4096_competitive => (53; 4usize, 4096usize, "sparse");
    ending_dense_4096, ending_dense_4096_competitive => (54; 4usize, 4096usize, "dense");
    ending_unicode_4096, ending_unicode_4096_competitive => (55; 4usize, 4096usize, "unicode");
    ending_background_65536, ending_background_65536_competitive => (56; 4usize, 65536usize, "background");
    ending_sparse_65536, ending_sparse_65536_competitive => (57; 4usize, 65536usize, "sparse");
    ending_dense_65536, ending_dense_65536_competitive => (58; 4usize, 65536usize, "dense");
    ending_unicode_65536, ending_unicode_65536_competitive => (59; 4usize, 65536usize, "unicode");
    boundary_background_256, boundary_background_256_competitive => (60; 5usize, 256usize, "background");
    boundary_sparse_256, boundary_sparse_256_competitive => (61; 5usize, 256usize, "sparse");
    boundary_dense_256, boundary_dense_256_competitive => (62; 5usize, 256usize, "dense");
    boundary_unicode_256, boundary_unicode_256_competitive => (63; 5usize, 256usize, "unicode");
    boundary_background_4096, boundary_background_4096_competitive => (64; 5usize, 4096usize, "background");
    boundary_sparse_4096, boundary_sparse_4096_competitive => (65; 5usize, 4096usize, "sparse");
    boundary_dense_4096, boundary_dense_4096_competitive => (66; 5usize, 4096usize, "dense");
    boundary_unicode_4096, boundary_unicode_4096_competitive => (67; 5usize, 4096usize, "unicode");
    boundary_background_65536, boundary_background_65536_competitive => (68; 5usize, 65536usize, "background");
    boundary_sparse_65536, boundary_sparse_65536_competitive => (69; 5usize, 65536usize, "sparse");
    boundary_dense_65536, boundary_dense_65536_competitive => (70; 5usize, 65536usize, "dense");
    boundary_unicode_65536, boundary_unicode_65536_competitive => (71; 5usize, 65536usize, "unicode");
    unbounded_background_256, unbounded_background_256_competitive => (72; 6usize, 256usize, "background");
    unbounded_sparse_256, unbounded_sparse_256_competitive => (73; 6usize, 256usize, "sparse");
    unbounded_dense_256, unbounded_dense_256_competitive => (74; 6usize, 256usize, "dense");
    unbounded_unicode_256, unbounded_unicode_256_competitive => (75; 6usize, 256usize, "unicode");
    unbounded_background_4096, unbounded_background_4096_competitive => (76; 6usize, 4096usize, "background");
    unbounded_sparse_4096, unbounded_sparse_4096_competitive => (77; 6usize, 4096usize, "sparse");
    unbounded_dense_4096, unbounded_dense_4096_competitive => (78; 6usize, 4096usize, "dense");
    unbounded_unicode_4096, unbounded_unicode_4096_competitive => (79; 6usize, 4096usize, "unicode");
    unbounded_background_65536, unbounded_background_65536_competitive => (80; 6usize, 65536usize, "background");
    unbounded_sparse_65536, unbounded_sparse_65536_competitive => (81; 6usize, 65536usize, "sparse");
    unbounded_dense_65536, unbounded_dense_65536_competitive => (82; 6usize, 65536usize, "dense");
    unbounded_unicode_65536, unbounded_unicode_65536_competitive => (83; 6usize, 65536usize, "unicode");
);
