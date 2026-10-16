use gungraun::prelude::*;
use sha2::{Digest, Sha256};
use std::hint::black_box;

#[cfg(not(feature = "corpus"))]
#[allow(dead_code)]
#[path = "../../../crates/regexity/examples/cmp_set.rs"]
mod cmp_set;

struct Prepared {
    input: &'static str,
    ours: fn(&str) -> usize,
    reference: Box<dyn Fn(&str) -> usize>,
}

#[cfg(feature = "corpus")]
fn prepare() -> Prepared {
    use regexity_bench_corpus::{MEASUREMENT_RECIPES, SCENARIOS};
    assert_eq!(SCENARIOS.len(), 1, "select exactly one source case");
    let source = &SCENARIOS[0];
    let recipe = &MEASUREMENT_RECIPES[0];
    let input = (source.input)();
    let ours = source.ours;
    let theirs = source.theirs;
    let ours_answer = ours(input);
    let reference_answer = theirs(input);
    emit(
        serde_json::json!({
            "name": source.name, "pattern": recipe.pattern, "model": recipe.model,
            "unicode": recipe.unicode, "case_insensitive": recipe.case_insensitive,
            "input_recipe": recipe.input_recipe, "expected": recipe.expected,
            "ours_answer": ours_answer, "reference_answer": reference_answer,
            "parity": ours_answer == reference_answer && reference_answer == recipe.expected,
            "source": "crates/regexity_bench_corpus/fixtures/manifest.rs",
        }),
        input,
    );
    Prepared {
        input,
        ours,
        reference: Box::new(theirs),
    }
}

#[cfg(not(feature = "corpus"))]
fn prepare() -> Prepared {
    let selected: usize = std::env::var("GAP_CASE")
        .expect("GAP_CASE")
        .parse()
        .expect("case index");
    let mut cases = Vec::new();
    cmp_set::visit_cases(|name, patterns, matches, is_match| {
        cases.push((
            name.to_owned(),
            patterns.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>(),
            matches,
            is_match,
        ));
    });
    let (name, patterns, matches, is_match) = &cases[selected / 2];
    let input = include_str!("../../../crates/regexity/benches/sherlock.txt");
    let set = regex::RegexSet::new(patterns).expect("source oracle set");
    let ours = if selected.is_multiple_of(2) {
        *matches
    } else {
        *is_match
    };
    let operation = if selected.is_multiple_of(2) {
        "matches"
    } else {
        "is_match"
    };
    let reference: Box<dyn Fn(&str) -> usize> = if selected.is_multiple_of(2) {
        Box::new(move |h| set.matches(h).into_iter().count())
    } else {
        Box::new(move |h| usize::from(set.is_match(h)))
    };
    let ours_answer = ours(input);
    let reference_answer = reference(input);
    emit(
        serde_json::json!({
            "name": name, "patterns": patterns, "model": operation,
            "input_recipe": "include_str crates/regexity/benches/sherlock.txt; unchanged whole file",
            "ours_answer": ours_answer, "reference_answer": reference_answer,
            "parity": ours_answer == reference_answer,
            "source": "crates/regexity/examples/cmp_set.rs::visit_cases",
            "native_set_api": true,
        }),
        input,
    );
    Prepared {
        input,
        ours,
        reference,
    }
}

fn emit(mut value: serde_json::Value, input: &str) {
    value["input_bytes"] = input.len().into();
    value["input_sha256"] = format!("{:x}", Sha256::digest(input.as_bytes())).into();
    println!("GAP_METADATA={value}");
}

fn setup() -> &'static Prepared {
    let prepared = prepare();
    // Resolve lazy engines and touch both native handlers before collection.
    for _ in 0..3 {
        black_box((prepared.ours)(prepared.input));
        black_box((prepared.reference)(prepared.input));
    }
    Box::leak(Box::new(prepared))
}

#[library_benchmark(setup = setup)]
fn baseline(prepared: &'static Prepared) -> usize {
    black_box((prepared.ours)(black_box(prepared.input)))
}

#[library_benchmark(setup = setup)]
fn reference(prepared: &'static Prepared) -> usize {
    black_box((prepared.reference)(black_box(prepared.input)))
}

library_benchmark_group!(name = native; benchmarks = baseline, reference);
main!(
    config = LibraryBenchmarkConfig::default()
        .pass_through_envs(["GAP_CASE"])
        .tool(gungraun::Callgrind::default()),
    library_benchmark_groups = native
);
