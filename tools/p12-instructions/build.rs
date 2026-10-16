use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-env-changed=P12_GENERATED_SOURCE");
    let source = env::var("P12_GENERATED_SOURCE").expect("collector supplies exact native case");
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo supplies OUT_DIR"));
    fs::write(output.join("native.rs"), source).expect("write generated native matcher");
}
