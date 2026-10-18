use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{env, fs};

include!(concat!(env!("OUT_DIR"), "/native.rs"));

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Job {
    pub target: String,
    pub scope: String,
    pub name: String,
    pub length: usize,
    pub regime: String,
    pub variant: String,
    pub pointer_boundary: bool,
    pub operation: String,
    pub partition: String,
    pub reference_status: String,
}

impl Job {
    pub fn new(
        scope: &str,
        name: &str,
        length: usize,
        regime: &str,
        variant: &str,
        pointer_boundary: bool,
        operation: &str,
    ) -> Self {
        Self {
            target: env!("OFFICIAL_FAMILY_TARGET").to_owned(),
            scope: scope.to_owned(),
            name: name.to_owned(),
            length,
            regime: regime.to_owned(),
            variant: variant.to_owned(),
            pointer_boundary,
            operation: operation.to_owned(),
            partition: "attribution".to_owned(),
            reference_status: "gap-no-original-independent-reference".to_owned(),
        }
    }
}

pub fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

pub fn runtime_record(job: &Job, text: &str, pattern: &str) -> Value {
    json!({
        "job": job,
        "input_sha256": sha(text.as_bytes()),
        "actual_length": text.len(),
        "pattern": pattern,
        "pattern_sha256": sha(pattern.as_bytes()),
        "repetitions": 1,
        "temperature": "cold-first-operation",
        "setup_search_calls": 0,
        "input_drop": "outside-measured-region",
        "compiler_job": false
    })
}

pub fn job_from_file(path: &str) -> Job {
    serde_json::from_slice(&fs::read(path).expect("read committed-inventory job"))
        .expect("valid native family job")
}

pub fn setup() -> &'static native::Input {
    let job = job_from_file(&env::var("OFFICIAL_FAMILY_JOB").expect("OFFICIAL_FAMILY_JOB"));
    let input = native::prepare(&job);
    let bytes = native::text(&input).as_bytes();
    let path = env::var("OFFICIAL_FAMILY_INPUT").expect("OFFICIAL_FAMILY_INPUT");
    fs::write(path, bytes).expect("retain exact measured input");
    eprintln!("OFFICIAL_FAMILY_INPUT {} {}", bytes.len(), sha(bytes));
    // No operation, oracle, or warming call is allowed in measured-process setup.
    Box::leak(Box::new(input))
}
