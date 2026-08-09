#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    dead_code,
    unreachable_pub,
    reason = "benchmark harness"
)]
//! Retired-instruction harness for the 30 adversarial matchers.

use std::sync::OnceLock;

use regexity::LiteralSet;
use regexity_macros_impl::{RegexBuilder, dialect::Dialect};

mod first {
    include!("stress_suite.rs");
}
mod second {
    include!("stress2_suite.rs");
}
mod third {
    include!("stress3_suite.rs");
}

const LARGE_LITERAL_NAME: &str = "large-literal-set";

fn reps(name: &str) -> usize {
    match name {
        "credential-alternation"
        | "alternating-unicode-classes"
        | "unicode-word-boundaries"
        | "colon-hex-structure"
        | "bounded-lazy-log-prefix"
        | "long-fixed-ascii"
        | "multiline-record"
        | "shared-prefix-boundaries"
        | "captured-assignments"
        | LARGE_LITERAL_NAME => 4,
        _ => 512,
    }
}

fn large_literal_patterns() -> &'static Vec<String> {
    static PATTERNS: OnceLock<Vec<String>> = OnceLock::new();
    PATTERNS.get_or_init(|| {
        (0..2_048)
            .map(|index| format!("stressword{index:04}suffix"))
            .collect()
    })
}

fn large_literal_pattern() -> &'static str {
    static PATTERN: OnceLock<String> = OnceLock::new();
    PATTERN
        .get_or_init(|| large_literal_patterns().join("|"))
        .as_str()
}

fn large_literal_haystack() -> &'static str {
    static HAYSTACK: OnceLock<String> = OnceLock::new();
    HAYSTACK
        .get_or_init(|| {
            let seed = "ordinary prose stressword1024suffix stressword2047suffiy \
                        stressword0001suffix more ordinary prose ";
            let mut text = String::with_capacity(64 * 1024 + seed.len());
            while text.len() < 64 * 1024 {
                text.push_str(seed);
            }
            text
        })
        .as_str()
}

fn large_literal_set() -> &'static LiteralSet {
    static SET: OnceLock<LiteralSet> = OnceLock::new();
    SET.get_or_init(|| {
        let patterns = large_literal_patterns();
        let references: Vec<&str> = patterns.iter().map(String::as_str).collect();
        LiteralSet::new(&references, false)
    })
}

fn cases() -> impl Iterator<Item = (&'static str, &'static str, &'static str, fn(&str) -> usize)> {
    first::CASES
        .iter()
        .map(|case| (case.name, case.pattern, (case.haystack)(), case.regexity))
        .chain(
            second::CASES
                .iter()
                .map(|case| (case.name, case.pattern, (case.haystack)(), case.regexity)),
        )
        .chain(
            third::CASES
                .iter()
                .map(|case| (case.name, case.pattern, (case.haystack)(), case.regexity)),
        )
}

fn prepare(name: &str) -> usize {
    if name == LARGE_LITERAL_NAME {
        let haystack = large_literal_haystack();
        let expected = regex::Regex::new(large_literal_pattern())
            .unwrap()
            .find_iter(haystack)
            .count();
        let _ = large_literal_set();
        return expected;
    }
    let (_, pattern, haystack, _) = cases()
        .find(|(case_name, ..)| *case_name == name)
        .unwrap_or_else(|| panic!("no such case: {name}"));
    regex::Regex::new(pattern)
        .unwrap()
        .find_iter(haystack)
        .count()
}

fn run(name: &str, reps: usize) -> usize {
    if name == LARGE_LITERAL_NAME {
        let set = large_literal_set();
        let haystack = large_literal_haystack().as_bytes();
        let mut total = 0;
        for _ in 0..reps {
            total += set.count(std::hint::black_box(haystack));
        }
        return total;
    }
    let (_, _, haystack, matcher) = cases()
        .find(|(case_name, ..)| *case_name == name)
        .unwrap_or_else(|| panic!("no such case: {name}"));
    let mut total = 0;
    for _ in 0..reps {
        total += matcher(std::hint::black_box(haystack));
    }
    total
}

fn list() {
    for (name, ..) in cases() {
        println!("{name}");
    }
    #[cfg(any(not(icount_isolate), icount_case = "large-literal-set"))]
    println!("{LARGE_LITERAL_NAME}");
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(want) = args.first().map(String::as_str) else {
        eprintln!("usage: stress_icount <case-name> | --list");
        std::process::exit(2);
    };

    match want {
        "--list" => {
            list();
            return;
        }
        "--strategies" => {
            for (name, pattern, ..) in cases() {
                let facts = RegexBuilder::new("Probe", pattern.to_owned())
                    .dialect(Dialect::Rust)
                    .codegen_facts()
                    .unwrap();
                println!("{name}\t{:?}", facts.strategy);
            }
            println!("{LARGE_LITERAL_NAME}\tLiteralSet");
            return;
        }
        "--isolation" => {
            let mode = if cfg!(icount_isolate) {
                "isolated"
            } else {
                "shared"
            };
            let mut count = cases().count();
            #[cfg(any(not(icount_isolate), icount_case = "large-literal-set"))]
            {
                count += 1;
            }
            println!("{mode} {count}");
            return;
        }
        "--empty" => {
            let name = args.get(1).expect("--empty needs a case name");
            println!("{name} {}", prepare(name) * reps(name));
            return;
        }
        "--raw" => {
            let name = args.get(1).expect("--raw needs a case name");
            println!("{name} {}", run(name, reps(name)));
            return;
        }
        _ => {}
    }

    let count = reps(want);
    let expected = prepare(want) * count;
    let got = run(want, count);
    assert_eq!(got, expected, "{want} produced {got}, expected {expected}");
    println!("{want} {got}");
}
