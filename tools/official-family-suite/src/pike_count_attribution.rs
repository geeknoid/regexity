use crate::{Job, runtime_record};
use serde_json::{Value, json};

pub struct Input {
    case: &'static Case,
    text: String,
    variant: String,
    pointer: bool,
    count: Option<fn(&str) -> usize>,
    reference: Option<regex::Regex>,
}

pub fn prepare(job: &Job) -> Input {
    assert_eq!(job.target, "pike_count_attribution");
    let case = case(&job.name);
    let pointer = job.pointer_boundary || job.variant == "count-cps";
    Input {
        case,
        text: materialize(case, job.length, &job.regime),
        variant: job.variant.clone(),
        pointer,
        count: pointer.then(|| count_function(case, &job.variant)),
        reference: (job.variant == "regex").then(|| regex::Regex::new(case.pattern).unwrap()),
    }
}

pub fn text(input: &Input) -> &str {
    &input.text
}

#[inline(never)]
pub fn measure(input: &Input) -> usize {
    if input.pointer {
        count_cps_measure_boundary(
            input.count.expect("original generated pointer"),
            &input.text,
            false,
        )
    } else {
        count_measure_boundary(
            input.case,
            &input.text,
            &input.variant,
            input.reference.as_ref(),
            false,
        )
    }
}

pub fn oracle(input: &Input) -> usize {
    let expected = regex::Regex::new(input.case.pattern)
        .unwrap()
        .find_iter(&input.text)
        .count();
    assert_eq!((input.case.selected)(&input.text), expected);
    assert_eq!((input.case.nfa)(&input.text), expected);
    assert_eq!((input.case.cps)(&input.text), expected);
    expected
}

pub fn inventory() -> Value {
    let mut runtime = Vec::new();
    let mut scopes = Vec::new();
    for scope in [
        "default",
        "floor",
        "unbanded",
        "scanner",
        "scanner-alternatives",
        "scanner-normalized",
        "scanner-rejections",
    ] {
        let cases = match scope {
            "default" => CASES,
            "floor" => FLOOR_CASES,
            "unbanded" => UNBANDED_CASES,
            _ => SCANNER_CASES,
        };
        let scanner = scope.starts_with("scanner");
        let pointer = matches!(scope, "scanner-normalized" | "scanner-rejections");
        let lengths: &[usize] = if scanner {
            &[256, 257, 4096, 8192]
        } else if scope == "unbanded" {
            &[9, 41, 256, 4096]
        } else {
            &[256, 257, 4096, 4097]
        };
        let regimes: &[&str] = if scope == "scanner-rejections" {
            SCANNER_REJECTION_REGIMES
        } else if scanner {
            &["background", "sparse", "dense", "unicode", "unicode-dense"]
        } else {
            &["background", "sparse", "dense", "unicode"]
        };
        let variants: &[&str] = if pointer {
            &["selected", "nfa", "cps", "count-cps"]
        } else if scope == "scanner-alternatives" {
            &["selected", "nfa", "cps", "regex", "count-cps"]
        } else if scope == "unbanded" {
            &["selected", "nfa", "requested-cps", "regex"]
        } else {
            &["selected", "nfa", "cps", "regex"]
        };
        let start = runtime.len();
        for case in cases {
            for &length in lengths {
                for &regime in regimes {
                    for &variant in variants {
                        let mut job = Job::new(
                            scope,
                            case.name,
                            length,
                            regime,
                            variant,
                            pointer || variant == "count-cps",
                            "Count",
                        );
                        job.reference_status = if job.pointer_boundary {
                            "gap-no-original-matching-pointer-reference"
                        } else {
                            "original-independent-rust-regex"
                        }
                        .to_owned();
                        let input = prepare(&job);
                        runtime.push(runtime_record(&job, &input.text, case.pattern));
                    }
                }
            }
        }
        scopes.push(json!({"scope": scope, "memberships": runtime.len() - start}));
    }
    assert_eq!(runtime.len(), 1872);
    json!({"runtime": runtime, "compiler": [], "scopes": scopes,
           "prefix_check": "correctness-only; not a measured membership"})
}
