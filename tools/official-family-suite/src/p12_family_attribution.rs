use crate::{Job, runtime_record};
use serde_json::{Value, json};

include!(concat!(env!("OUT_DIR"), "/observations.rs"));

pub struct Input {
    case: &'static Case,
    text: String,
    variant: String,
}

pub fn prepare(job: &Job) -> Input {
    assert_eq!(job.target, "p12_family_attribution");
    assert!(!job.pointer_boundary);
    let case = case(&job.name);
    Input {
        case,
        text: materialize(case, job.length, InputRegime::parse(Some(&job.regime))),
        variant: job.variant.clone(),
    }
}

pub fn text(input: &Input) -> &str {
    &input.text
}

#[inline(never)]
#[unsafe(export_name = "regexity_official_family_measure_boundary")]
pub fn measure(input: &Input) -> usize {
    match input.variant.as_str() {
        "selected" => (input.case.selected)(std::hint::black_box(&input.text)),
        "forced" => (input.case.forced)(std::hint::black_box(&input.text)),
        other => panic!("unknown variant `{other}`"),
    }
}

pub fn oracle(input: &Input) -> usize {
    let selected = (input.case.selected)(&input.text);
    assert_eq!(selected, (input.case.forced)(&input.text));
    selected
}

pub fn observations(input: &Input) -> Value {
    observe_original(input.case.name, &input.text)
}

fn record(job: &Job, input: &Input) -> Value {
    let mut row = runtime_record(job, &input.text, input.case.pattern);
    row["bytes"] = json!(input.case.bytes);
    row["dialect"] = json!(format!("{:?}", input.case.dialect));
    row["native_callback"] = json!("original Case selected/forced function pointer and closure");
    row
}

pub fn inventory() -> Value {
    assert_eq!(CASES.len(), 72, "current registry, never legacy 42");
    assert_eq!(LITERAL_MISS_HOLDOUTS.len(), 7);
    let mut runtime = Vec::new();
    let mut compiler = Vec::new();
    let mut operations = std::collections::BTreeMap::new();
    for case in CASES {
        let operation = format!("{:?}", operation(case));
        *operations.entry(operation.clone()).or_insert(0_usize) += 1;
        for &(length, partition) in LENGTHS {
            for density in ["sparse", "dense"] {
                for variant in ["selected", "forced"] {
                    let mut job = Job::new(
                        "core", case.name, length, density, variant, false, &operation,
                    );
                    job.partition = partition.to_owned();
                    let input = prepare(&job);
                    runtime.push(record(&job, &input));
                }
            }
        }
        for variant in ["selected", "forced"] {
            compiler.push(json!({
                "name": case.name, "variant": variant, "compiler_job": true,
                "status": "compiler-job-retained-not-runtime-Ir",
                "original_argv": ["--codegen", case.name, variant],
                "empty_argv": ["--codegen-empty"],
                "metrics": ["macro_instructions", "source_bytes",
                            "benchmark_text_data_bytes", "benchmark_file_bytes"],
                "matching_runtime_ir": false
            }));
        }
    }
    for case in std::iter::once(case("primary-exact-literal")).chain(LITERAL_MISS_HOLDOUTS) {
        for length in [256, 257, 4096, 4097, 8192, 8193] {
            let mut job = Job::new(
                "literal-miss",
                case.name,
                length,
                "miss",
                "selected",
                false,
                "Find",
            );
            job.partition = if case.name == "primary-exact-literal"
                && matches!(length, 256 | 4096)
            {
                "calibration"
            } else {
                "held-out"
            }
            .to_owned();
            let input = prepare(&job);
            runtime.push(record(&job, &input));
        }
    }
    assert_eq!(runtime.len(), 1200);
    assert_eq!(compiler.len(), 144);
    assert_eq!(operations.get("Count"), Some(&23));
    assert_eq!(operations.get("Find"), Some(&47));
    assert_eq!(operations.get("Captures"), Some(&1));
    assert_eq!(operations.get("IsMatch"), Some(&1));
    json!({
        "runtime": runtime, "compiler": compiler, "core_operations": operations,
        "reference": "selected/forced controls are not independent references",
        "correctness_controls": {"literal_miss_sparse_dense": 32, "measured": false}
    })
}
