use sha2::{Digest, Sha256};

fn input_hash(input: &[u8]) -> String {
    format!("{:x}", Sha256::digest(input))
}

#[allow(
    dead_code,
    reason = "retain original generated members without deleting aliases"
)]
mod original {
    include!(concat!(env!("OUT_DIR"), "/oracle.rs"));
}

pub fn oracle() -> Vec<serde_json::Value> {
    original::oracle_records()
}

pub fn native_source() -> &'static str {
    include_str!(concat!(env!("OUT_DIR"), "/native.rs"))
}

pub fn oracle_source() -> &'static str {
    include_str!(concat!(env!("OUT_DIR"), "/oracle.rs"))
}
