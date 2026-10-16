use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-env-changed=FOCUSED_PATTERN");
    let pattern = env::var("FOCUSED_PATTERN").unwrap_or_else(|_| "a+".to_owned());
    let source = format!(
        "pub const PATTERN: &str = {pattern:?};\n\
         regexity::regex!(pub Focused, {pattern:?}, dialect = Rust);\n"
    );
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo supplies OUT_DIR"));
    fs::write(output.join("pattern.rs"), source).expect("write generated pattern");
}
