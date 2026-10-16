use std::{env, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=generate.py");
    println!("cargo:rerun-if-changed=../../crates/regexity/benches/feature_cases.rs");
    println!("cargo:rerun-if-changed=../../crates/regexity/benches/corpus.rs");
    assert!(
        Command::new("python3")
            .args(["generate.py", &env::var("OUT_DIR").expect("Cargo OUT_DIR")])
            .status()
            .expect("run source-table generator")
            .success(),
        "source-table generation failed"
    );
}
