#![allow(
    missing_docs,
    clippy::panic,
    clippy::unwrap_used,
    reason = "bounded public-operation attribution"
)]

use regexity::{Regex, regex};
use regexity_macros_impl::{PlanBackend, RegexBuilder};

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
    (case.count)(std::hint::black_box(text))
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
        text.extend(std::iter::repeat_n('~', len - text.len()));
    } else {
        text.truncate(len);
    }
    assert_eq!(text.len(), len);
    text
}

fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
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
