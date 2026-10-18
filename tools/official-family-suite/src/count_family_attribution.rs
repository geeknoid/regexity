use crate::{Job, runtime_record};
use serde_json::{Value, json};

pub struct Input {
    family: &'static Family,
    text: String,
    variant: String,
}

pub fn prepare(job: &Job) -> Input {
    assert_eq!(job.target, "count_family_attribution");
    assert!(!job.pointer_boundary);
    let family = family(&job.name);
    let dense = match job.regime.as_str() {
        "sparse" => false,
        "dense" => true,
        other => panic!("invalid density {other}"),
    };
    Input {
        family,
        text: materialize(family, job.length, dense),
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
        "selected" => (input.family.selected)(std::hint::black_box(&input.text)),
        "fixed-4096" => {
            if input.text.len() <= 4_096 {
                (input.family.common)(std::hint::black_box(&input.text))
            } else {
                (input.family.literal)(std::hint::black_box(&input.text))
            }
        }
        "common-prefix" => (input.family.common)(std::hint::black_box(&input.text)),
        "literal-set" => (input.family.literal)(std::hint::black_box(&input.text)),
        other => panic!("unknown variant `{other}`"),
    }
}

pub fn oracle(input: &Input) -> usize {
    let selected = (input.family.selected)(&input.text);
    assert_eq!(selected, (input.family.common)(&input.text));
    assert_eq!(selected, (input.family.literal)(&input.text));
    selected
}

pub fn inventory() -> Value {
    let mut runtime = Vec::new();
    let mut compiler = Vec::new();
    let mut thresholds = Vec::new();
    for family in FAMILIES {
        let facts = RegexBuilder::new("CountFamilyPlan", family.pattern)
            .codegen_facts()
            .expect("selected planner");
        let dispatch = facts.operations.count().dispatch;
        let bounds: Vec<_> = dispatch.thresholds().collect();
        let (low, high) = match (bounds.first(), bounds.last()) {
            (Some(low), Some(high)) => (*low, *high),
            _ => (
                dispatch.cost.proposed_low_threshold,
                dispatch.cost.proposed_high_threshold,
            ),
        };
        assert!(high > low, "family did not derive a crossover");
        let p = low.max(1);
        let mut points = vec![
            (p / 2).max(1),
            p.saturating_sub(1).max(1),
            p,
            p + 1,
            low + (high - low) / 2,
            high - 1,
            high,
            high + 1,
            high * 2,
        ];
        points.sort_unstable();
        points.dedup();
        thresholds.push(json!({"name": family.name, "low": low, "high": high, "points": points}));
        for length in points {
            for density in ["sparse", "dense"] {
                for variant in ["selected", "fixed-4096", "common-prefix", "literal-set"] {
                    let mut job = Job::new(
                        "threshold-matrix",
                        family.name,
                        usize::try_from(length).expect("length"),
                        density,
                        variant,
                        false,
                        "Count",
                    );
                    job.partition = if [(p / 2).max(1), p, high, high * 2].contains(&length) {
                        "calibration"
                    } else {
                        "held-out"
                    }
                    .to_owned();
                    let input = prepare(&job);
                    runtime.push(runtime_record(&job, &input.text, family.pattern));
                }
            }
        }
        for variant in ["selected", "common-prefix", "literal-set"] {
            compiler.push(json!({
                "name": family.name, "variant": variant, "compiler_job": true,
                "status": "compiler-job-retained-not-runtime-Ir",
                "original_argv": ["--codegen", family.name, variant],
                "empty_argv": ["--codegen-empty"],
                "metrics": ["macro_instructions", "source_bytes", "binary_text_data_bytes",
                            "binary_file_bytes", "emitted_functions", "generated_units",
                            "descriptor_bytes"],
                "matching_runtime_ir": false
            }));
        }
    }
    assert_eq!(runtime.len(), 288, "complete original threshold matrix");
    assert_eq!(compiler.len(), 12);
    json!({"runtime": runtime, "compiler": compiler, "thresholds": thresholds})
}
