use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

fn successful(output: Output) -> Output {
    assert!(
        output.status.success(),
        "command failed:\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

fn dependency(directory: &Path, name: &str) -> PathBuf {
    let prefix = format!("lib{name}-");
    let mut matches = fs::read_dir(directory)
        .expect("Cargo dependency directory")
        .map(|entry| entry.expect("dependency entry").path())
        .filter(|path| {
            path.file_name()
                .expect("dependency filename")
                .to_string_lossy()
                .starts_with(&prefix)
                && path
                    .extension()
                    .is_some_and(|extension| extension == "rlib")
        })
        .collect::<Vec<_>>();
    matches.sort();
    // Cargo can emit host and target copies of the same locked dependency.
    matches
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("missing Cargo-built dependency {name}"))
}

#[test]
fn external_build_script_contract() {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let deps = std::env::current_exe()
        .expect("test executable")
        .parent()
        .expect("Cargo deps directory")
        .to_path_buf();
    let root = deps
        .parent()
        .expect("profile directory")
        .join(format!("schema2-contract-{}", std::process::id()));
    fs::create_dir_all(root.join("tools/corpus-instructions")).expect("fixture workspace");
    let wrapper = root.join("contract.rs");
    fs::write(
        &wrapper,
        format!(
            "include!({:?});\ninclude!({:?});\n",
            manifest.join("build.rs"),
            manifest.join("tests/support/build_contract.rs")
        ),
    )
    .expect("write external test wrapper");
    let mut compiler = Command::new("rustc");
    compiler
        .arg("--edition=2024")
        .arg("--test")
        .arg(&wrapper)
        .arg("-L")
        .arg(format!("dependency={}", deps.display()))
        .arg("-o")
        .arg(root.join("contract-tests"))
        .env("CARGO_MANIFEST_DIR", &manifest);
    let mut runner = Command::new(root.join("contract-tests"));
    for name in ["regex", "regexity", "regexity_macros_impl", "serde_json"] {
        let artifact = dependency(&deps, name);
        compiler
            .arg("--extern")
            .arg(format!("{name}={}", artifact.display()));
        runner.env(format!("SCHEMA_CONTRACT_DEP_{name}"), artifact);
    }
    successful(
        compiler
            .output()
            .expect("compile real build.rs test harness"),
    );
    let output = successful(
        runner
            .args(["--test-threads=1", "--nocapture"])
            .env("SCHEMA_CONTRACT_ROOT", &root)
            .env("SCHEMA_CONTRACT_DEPS", &deps)
            .env("SCHEMA_CONTRACT_MANIFEST", &manifest)
            .env(
                "SCHEMA_CONTRACT_METADATA",
                concat!(env!("OUT_DIR"), "/cases.json"),
            )
            .output()
            .expect("run contract tests"),
    );
    print!("{}", String::from_utf8_lossy(&output.stdout));
    eprint!("{}", String::from_utf8_lossy(&output.stderr));
    fs::remove_dir_all(root).expect("remove successful external fixtures");
}
