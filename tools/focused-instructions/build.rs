use std::{env, fs, path::PathBuf};

fn main() {
    for key in [
        "FOCUSED_PATTERN",
        "FOCUSED_FORCE_BACKEND",
        "FOCUSED_FORCE_OPERATION",
        "FOCUSED_SOURCE_CONTRACT",
    ] {
        println!("cargo:rerun-if-env-changed={key}");
    }
    let pattern = env::var("FOCUSED_PATTERN").unwrap_or_else(|_| "a+".to_owned());
    let cps_bound_contract = match env::var("FOCUSED_SOURCE_CONTRACT").as_deref() {
        Ok("cps-bound") => true,
        Ok("") | Err(env::VarError::NotPresent) => false,
        other => panic!("unsupported FOCUSED_SOURCE_CONTRACT: {other:?}"),
    };
    let mut options = String::from("dialect = Rust");
    for (key, option) in [
        ("FOCUSED_FORCE_BACKEND", "force_backend"),
        ("FOCUSED_FORCE_OPERATION", "force_operation"),
    ] {
        if let Some(value) = env::var_os(key).filter(|value| !value.is_empty()) {
            let value = value.to_str().expect("backend name is UTF-8");
            assert!(
                value.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
                    && value.starts_with(|ch: char| ch.is_ascii_alphabetic()),
                "backend name must be a Rust identifier"
            );
            options.push_str(&format!(", {option} = {value}"));
        }
    }
    let source = format!(
        "pub const PATTERN: &str = {pattern:?};\n\
         pub const CPS_BOUND_CONTRACT: bool = {cps_bound_contract};\n\
         regexity::regex!(pub Focused, {pattern:?}, {options});\n"
    );
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo supplies OUT_DIR"));
    fs::write(output.join("pattern.rs"), source).expect("write generated pattern");
}
