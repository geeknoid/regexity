#![allow(
    dead_code,
    unused_imports,
    missing_docs,
    reason = "original benchmark AST"
)]
#![allow(
    clippy::possible_missing_else,
    reason = "quote serializes unchanged original multi-line statements onto one line"
)]

fn certificate(bytes: &[u8]) -> serde_json::Value {
    use sha2::{Digest, Sha256};
    serde_json::json!({
        "target": env!("API_SUITE_TARGET"),
        "index": env!("API_SUITE_INDEX"),
        "input_bytes": bytes.len(),
        "input_sha256": format!("{:x}", Sha256::digest(bytes)),
    })
}

pub fn input_certificate() -> serde_json::Value {
    certificate(&input_bytes())
}

#[cfg(all(not(feature = "operation"), not(feature = "features")))]
pub fn prepared_certificate(input: &Input) -> serde_json::Value {
    certificate(prepared_bytes(input))
}

include!(concat!(env!("OUT_DIR"), "/original.rs"));
