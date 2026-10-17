fn contract_root() -> PathBuf {
    PathBuf::from(env::var_os("SCHEMA_CONTRACT_ROOT").expect("external fixture root"))
}

fn contract_dependency(name: &str) -> PathBuf {
    let directory = PathBuf::from(env::var_os("SCHEMA_CONTRACT_DEPS").expect("Cargo deps"));
    let prefix = format!("lib{name}-");
    let paths = fs::read_dir(directory)
        .expect("read dependency directory")
        .map(|entry| entry.expect("dependency entry").path())
        .filter(|path| {
            path.file_name()
                .expect("filename")
                .to_string_lossy()
                .starts_with(&prefix)
                && path
                    .extension()
                    .is_some_and(|extension| extension == "rlib")
        })
        .collect::<Vec<_>>();
    assert_eq!(
        paths.len(),
        1,
        "ambiguous/missing dependency {name}: {paths:?}"
    );
    paths[0].clone()
}

fn contract_success(output: std::process::Output) -> std::process::Output {
    assert!(
        output.status.success(),
        "command failed:\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

fn contract_rustc(source: &std::path::Path, output: &std::path::Path) -> std::process::Command {
    let mut command = std::process::Command::new("rustc");
    command.args(["--edition=2024", "-Dwarnings"]);
    command.arg(source).arg("-o").arg(output);
    command.arg("-L").arg(format!(
        "dependency={}",
        env::var("SCHEMA_CONTRACT_DEPS").expect("Cargo deps")
    ));
    for name in ["regex", "regexity", "regexity_macros_impl", "serde_json"] {
        command
            .arg("--extern")
            .arg(format!("{name}={}", contract_dependency(name).display()));
    }
    command
}

fn contract_script() -> PathBuf {
    let binary = contract_root().join("build-script");
    if !binary.exists() {
        let manifest =
            PathBuf::from(env::var_os("SCHEMA_CONTRACT_MANIFEST").expect("source manifest"));
        contract_success(
            contract_rustc(&manifest.join("build.rs"), &binary)
                .env(
                    "CARGO_MANIFEST_DIR",
                    contract_root().join("tools/corpus-instructions"),
                )
                .output()
                .expect("compile exact build script"),
        );
    }
    binary
}

fn contract_generate(patterns: &[&str], indexes: &str) -> (Vec<Value>, String, PathBuf) {
    fs::write(
        contract_root().join("expressions.json"),
        serde_json::to_vec(
            &patterns
                .iter()
                .map(|pattern| json!({"expression": pattern}))
                .collect::<Vec<_>>(),
        )
        .expect("serialize fixture corpus"),
    )
    .expect("write fixture corpus");
    let output = contract_root().join("generated");
    fs::create_dir_all(&output).expect("generated fixture directory");
    contract_success(
        std::process::Command::new(contract_script())
            .env("CORPUS_INDEXES", indexes)
            .env("OUT_DIR", &output)
            .output()
            .expect("run exact build script"),
    );
    let metadata =
        serde_json::from_slice(&fs::read(output.join("cases.json")).expect("metadata must exist"))
            .expect("metadata must be valid JSON array");
    let generated = fs::read_to_string(output.join("generated.rs")).expect("generated Rust");
    (metadata, generated, output)
}

fn contract_compile_generated(output: &std::path::Path, suffix: &str) -> std::process::Output {
    let source = contract_root().join("generated-check.rs");
    fs::write(
        &source,
        format!(
            "pub struct Case {{ pub index: usize, pub pattern: &'static str, \
         pub count: fn(&str)->usize, pub spans: fn(&str)->Vec<(usize, usize)> }}\n\
         include!({:?});\nfn main() {{ {suffix} }}\n",
            output.join("generated.rs")
        ),
    )
    .expect("write generated compile witness");
    contract_rustc(&source, &contract_root().join("generated-check"))
        .output()
        .expect("compile generated Rust")
}

#[test]
fn classification_matrix_preserves_mismatches_and_resource_failures() {
    let parse = RegexBuilder::new("Bad", "[")
        .dialect(Dialect::Rust)
        .build_reporting()
        .expect_err("invalid syntax");
    let options = RegexBuilder::new("Bad", "a")
        .push(true)
        .right_to_left(true)
        .build_reporting()
        .expect_err("conflicting options");
    assert_eq!(parse.kind(), NativeCompileErrorKind::Parse);
    assert_eq!(options.kind(), NativeCompileErrorKind::Options);
    let syntax = regex::Error::Syntax("reference syntax evidence".into());
    let resource = regex::Error::CompiledTooBig(4096);
    let cases = [
        (None, None, ("applicable", "both_accepted")),
        (
            None,
            Some(&syntax),
            ("unresolved", "native_accepted_reference_syntax_rejected"),
        ),
        (
            None,
            Some(&resource),
            ("unresolved", "reference_resource_limit"),
        ),
        (
            Some(&parse),
            None,
            ("unresolved", "native_parse_reference_accepted"),
        ),
        (
            Some(&parse),
            Some(&syntax),
            ("outside_intersection", "both_syntax_rejected"),
        ),
        (
            Some(&parse),
            Some(&resource),
            ("unresolved", "reference_resource_limit"),
        ),
        (
            Some(&options),
            None,
            ("unresolved", "invalid_native_options"),
        ),
        (
            Some(&options),
            Some(&syntax),
            ("unresolved", "invalid_native_options"),
        ),
        (
            Some(&options),
            Some(&resource),
            ("unresolved", "invalid_native_options"),
        ),
    ];
    for (native, reference, expected) in cases {
        assert_eq!(applicability(native, reference), expected);
    }
}

#[test]
fn diagnostic_payloads_preserve_exact_engine_evidence() {
    let native = RegexBuilder::new("Bad", "a[")
        .dialect(Dialect::Rust)
        .build_reporting()
        .expect_err("invalid syntax");
    assert_eq!(
        native_diagnostic(&native),
        json!({
            "kind": "Parse", "message": native.message(), "display": native.to_string(),
            "position": native.pos(), "position_unit": "character_offset",
        })
    );
    let syntax = regex::Regex::new("[").expect_err("reference rejects class");
    let regex::Error::Syntax(message) = &syntax else {
        panic!("expected syntax diagnostic")
    };
    assert_eq!(
        reference_diagnostic(&syntax),
        json!({
            "kind": "Syntax", "message": message, "display": syntax.to_string(),
        })
    );
    let resource = regex::Error::CompiledTooBig(1234);
    assert_eq!(
        reference_diagnostic(&resource),
        json!({
            "kind": "CompiledTooBig", "limit_bytes": 1234, "display": resource.to_string(),
        })
    );
}

#[test]
fn selected_source_batch_keeps_exact_indices_patterns_and_rejection_offsets() {
    let manifest = PathBuf::from(env::var_os("SCHEMA_CONTRACT_MANIFEST").expect("manifest"));
    let corpus: Vec<Value> = serde_json::from_slice(
        &fs::read(manifest.join("../../expressions.json")).expect("exact corpus"),
    )
    .expect("corpus array");
    let records: Vec<Value> = serde_json::from_slice(
        &fs::read(env::var_os("SCHEMA_CONTRACT_METADATA").expect("batch metadata path"))
            .expect("batch metadata must exist"),
    )
    .expect("batch metadata array");
    assert!(
        !records.is_empty(),
        "finite selection must not silently disappear"
    );
    for record in records {
        let index = record["index"].as_u64().expect("source index") as usize;
        assert_eq!(record["pattern"], corpus[index]["expression"]);
        assert_eq!(record["schema_version"], 2);
        assert_eq!(record["harness_version"], "corpus-count-v2");
        assert_eq!(
            record["status"] == "compiled",
            record["native_compile"]["accepted"] == true
                && record["reference_compile"]["accepted"] == true
        );
        if index < 2 {
            assert_eq!(record["status"], "compiled", "source0/1 acceptance");
        } else if index < 8 {
            assert_eq!(record["native_compile"]["diagnostic"]["kind"], "Parse");
            assert_eq!(record["reference_compile"]["diagnostic"]["kind"], "Syntax");
            assert_eq!(
                record["native_compile"]["diagnostic"]["position"],
                [25, 44, 44, 24, 24, 21][index - 2]
            );
            assert_eq!(record["applicability"]["reason"], "both_syntax_rejected");
            assert_eq!(record["applicability"]["correctness_failure"], false);
        }
    }
}

#[test]
fn rejection_only_batch_retains_order_errors_and_compiles_without_trait_import() {
    let (records, generated, output) = contract_generate(&["[", "(", "(?<=a)b"], "2,0,1");
    assert_eq!(
        records
            .iter()
            .map(|row| row["index"].as_u64().expect("index"))
            .collect::<Vec<_>>(),
        [2, 0, 1]
    );
    for record in records {
        assert_eq!(record["status"], "compile_failure");
        assert_eq!(record["native_compile"]["accepted"], false);
        assert_eq!(record["reference_compile"]["accepted"], false);
        assert_eq!(record["native_compile"]["diagnostic"]["kind"], "Parse");
        assert_eq!(record["reference_compile"]["diagnostic"]["kind"], "Syntax");
        assert_eq!(
            record["error"],
            record["native_compile"]["diagnostic"]["display"]
        );
        assert_eq!(
            record["applicability"],
            json!({
                "status": "outside_intersection", "reason": "both_syntax_rejected",
                "correctness_failure": false,
            })
        );
    }
    assert!(!generated.contains("use regexity::Regex;"));
    contract_success(contract_compile_generated(
        &output,
        "assert!(CASES.is_empty());",
    ));
}

#[test]
fn legacy_compiled_status_requires_both_acceptance_records() {
    let (records, _, _) = contract_generate(&["a", "["], "1,0,1");
    assert_eq!(
        records.len(),
        3,
        "duplicates retain source selection provenance"
    );
    for record in records {
        assert_eq!(
            record["status"] == "compiled",
            record["native_compile"]["accepted"] == true
                && record["reference_compile"]["accepted"] == true,
        );
        assert_eq!(record["error"].is_null(), record["status"] == "compiled");
    }
}

#[test]
fn schema_contract_records_exact_count_semantics_and_default_flags() {
    let (records, _, _) = contract_generate(&["(?i:a)"], "0");
    let record = &records[0];
    assert_eq!(record["schema_version"], 2);
    assert_eq!(record["harness_version"], "corpus-count-v2");
    assert_eq!(
        record["pattern"], "(?i:a)",
        "inline flags must remain unmodified"
    );
    assert_eq!(record["operation"], "Count");
    assert_eq!(
        record["semantics"],
        json!({
            "input": "UTF-8 str", "matching": "leftmost-first non-overlapping",
            "result": "number_of_matches", "native_api": "Regex::count",
            "reference_api": "regex::Regex::find_iter(...).count()",
            "span_oracle": "ordered UTF-8 byte offsets from find_iter",
            "empty_matches": "iterator advancement at UTF-8 boundaries; adjacent empty suppression",
            "start_offset": 0, "scope": "Count only; not a proxy for other native operations",
        })
    );
    assert_eq!(
        record["compile_contract"]["native"],
        json!({
            "dialect": "Rust", "builder": "RegexBuilder::new(...).dialect(Dialect::Rust)",
            "features": ["unicode-properties"], "reduce": true, "heuristics": true,
            "dfa": true, "push": false, "forced_backend": null,
        })
    );
    assert_eq!(
        record["compile_contract"]["reference"],
        json!({
            "dialect": "regex Rust syntax", "crate_version": "1.13.1",
            "builder": "regex::Regex::new", "features": "default",
            "resource_limits": "regex::Regex::new defaults",
        })
    );
    assert_eq!(
        record["compile_contract"]["initial_flags"],
        json!({
            "case_insensitive": false, "multi_line": false, "dot_matches_new_line": false,
            "ignore_whitespace": false, "swap_greed": false, "crlf": false, "unicode": true,
            "octal": false, "line_terminator_byte": 10, "right_to_left": false,
            "bytes": false, "explicit_capture": false, "ecma_script": false,
            "culture_invariant": false,
        })
    );
    assert_eq!(
        record["compile_contract"]["corpus_external_flags"],
        "not applied"
    );
    assert_eq!(record["native_compile"]["stage"], "source_generation");
    assert_eq!(record["reference_compile"]["stage"], "regex_compilation");
    assert_eq!(
        record["generated_rust_validation"],
        "requires successful cargo build of this batch"
    );
    assert_eq!(record["find_plan_projection"], "operation_portfolio");
    assert!(
        record["generated_bytes"]
            .as_u64()
            .expect("native code size")
            > 0
    );
}

#[test]
fn generated_count_and_spans_cover_empty_unicode_and_nonoverlap() {
    let (_, _, output) = contract_generate(&["", "a*", "(?i:a)", "aba"], "0,1,2,3");
    contract_success(contract_compile_generated(
        &output,
        r#"
        for case in CASES {
            for text in ["", "a", "aa", "ababa", "\u{e9}a\u{1f642}", "A\na"] {
                let reference = regex::Regex::new(case.pattern).unwrap();
                assert_eq!((case.count)(text), reference.find_iter(text).count());
                assert_eq!((case.spans)(text), reference.find_iter(text)
                    .map(|m| (m.start(), m.end())).collect::<Vec<_>>());
            }
        }
    "#,
    ));
    contract_success(
        std::process::Command::new(contract_root().join("generated-check"))
            .output()
            .expect("execute small Count/span witnesses"),
    );
}

#[test]
fn public_setup_keeps_contract_and_legacy_parity_markers() {
    let (_, _, output) = contract_generate(&["a"], "0");
    let manifest = PathBuf::from(env::var_os("SCHEMA_CONTRACT_MANIFEST").expect("manifest"));
    let source = contract_root().join("setup-check.rs");
    fs::write(
        &source,
        format!(
            "include!({:?}); fn main() {{ let input = Input::setup(); \
         assert_eq!(input.run_regexity(), 2); assert_eq!(input.run_reference(), 2); }}",
            manifest.join("src/lib.rs")
        ),
    )
    .expect("write setup witness");
    contract_success(
        contract_rustc(&source, &contract_root().join("setup-check"))
            .env("OUT_DIR", &output)
            .env("CORPUS_HARNESS_VERSION", "corpus-count-v2")
            .output()
            .expect("compile real public setup"),
    );
    let haystack = contract_root().join("haystack.txt");
    fs::write(&haystack, "aba").expect("write exact input");
    let result = contract_success(
        std::process::Command::new(contract_root().join("setup-check"))
            .env("CORPUS_CASE", "0")
            .env("CORPUS_HAYSTACK", &haystack)
            .output()
            .expect("execute public setup"),
    );
    assert_eq!(
        String::from_utf8(result.stderr).expect("UTF-8 markers"),
        "CORPUS_CONTRACT harness=corpus-count-v2 operation=Count\n\
         CORPUS_PARITY Count regexity=2 reference=2\nCORPUS_SPANS matched=2\n"
    );
    let missing = std::process::Command::new(contract_root().join("setup-check"))
        .env("CORPUS_CASE", "1")
        .env("CORPUS_HAYSTACK", &haystack)
        .output()
        .expect("execute missing-case failure");
    assert!(!missing.status.success());
    assert!(
        String::from_utf8_lossy(&missing.stderr).contains(
            "requested source case accepted by both engines in this batch; see cases.json"
        )
    );
    for (path, bytes) in [
        ("absent-input.txt", None),
        ("invalid-utf8.txt", Some(&[0xff][..])),
    ] {
        let path = contract_root().join(path);
        if let Some(bytes) = bytes {
            fs::write(&path, bytes).expect("write invalid input witness");
        }
        let failure = std::process::Command::new(contract_root().join("setup-check"))
            .env("CORPUS_CASE", "0")
            .env("CORPUS_HAYSTACK", path)
            .output()
            .expect("execute input failure");
        assert!(!failure.status.success());
        let stderr = String::from_utf8_lossy(&failure.stderr);
        assert!(stderr.contains("read exact UTF-8 input"));
        assert!(
            !stderr.contains("CORPUS_PARITY"),
            "failed input cannot emit parity"
        );
    }
}

#[test]
fn reference_rejection_cannot_hide_invalid_native_generated_rust() {
    let root = contract_root();
    let stub = root.join("native-stub.rs");
    fs::write(&stub, include_str!("native_stub.rs")).expect("write native boundary stub");
    let stub_library = root.join("libnative_stub.rlib");
    contract_success(
        std::process::Command::new("rustc")
            .args([
                "--edition=2024",
                "--crate-type=rlib",
                "--crate-name=regexity_macros_impl",
            ])
            .arg(&stub)
            .arg("-o")
            .arg(&stub_library)
            .output()
            .expect("compile test-only native API stub"),
    );
    let manifest = PathBuf::from(env::var_os("SCHEMA_CONTRACT_MANIFEST").expect("manifest"));
    let mut compiler = std::process::Command::new("rustc");
    compiler
        .args(["--edition=2024"])
        .arg(manifest.join("build.rs"))
        .arg("-o")
        .arg(root.join("stub-build-script"))
        .arg("-L")
        .arg(format!(
            "dependency={}",
            env::var("SCHEMA_CONTRACT_DEPS").unwrap()
        ))
        .arg("--extern")
        .arg(format!("regexity_macros_impl={}", stub_library.display()))
        .env("CARGO_MANIFEST_DIR", root.join("tools/corpus-instructions"));
    for name in ["regex", "serde_json"] {
        compiler
            .arg("--extern")
            .arg(format!("{name}={}", contract_dependency(name).display()));
    }
    contract_success(
        compiler
            .output()
            .expect("compile exact script against native boundary stub"),
    );
    fs::write(
        root.join("expressions.json"),
        serde_json::to_vec(&[
            json!({"expression": "["}),
            json!({"expression": "UNSUPPORTED"}),
            json!({"expression": "(?=UNSUPPORTED)"}),
            json!({"expression": "PARSE"}),
            json!({"expression": "OPTIONS"}),
        ])
        .expect("boundary corpus"),
    )
    .expect("syntax fixture");
    let output = root.join("stub-generated");
    fs::create_dir_all(&output).expect("stub output");
    contract_success(
        std::process::Command::new(root.join("stub-build-script"))
            .env("CORPUS_INDEXES", "0,1,2,3,4")
            .env("OUT_DIR", &output)
            .output()
            .expect("run boundary witness"),
    );
    let records: Vec<Value> =
        serde_json::from_slice(&fs::read(output.join("cases.json")).expect("mandatory metadata"))
            .expect("metadata array");
    assert_eq!(records[0]["native_compile"]["accepted"], true);
    assert_eq!(records[0]["reference_compile"]["accepted"], false);
    assert_eq!(records[0]["status"], "compile_failure");
    assert_eq!(
        records[0]["applicability"],
        json!({
            "status": "unresolved", "reason": "native_accepted_reference_syntax_rejected",
            "correctness_failure": true,
        })
    );
    for (index, status, reason, correctness_failure) in [
        (
            1,
            "unsupported",
            "native_unsupported_reference_accepted",
            false,
        ),
        (2, "unresolved", "unclassified_compile_rejection", false),
        (3, "unresolved", "native_parse_reference_accepted", true),
        (4, "unresolved", "invalid_native_options", true),
    ] {
        assert_eq!(records[index]["status"], "compile_failure");
        assert_eq!(
            records[index]["applicability"],
            json!({
                "status": status, "reason": reason, "correctness_failure": correctness_failure,
            })
        );
        assert_eq!(
            records[index]["native_compile"]["diagnostic"]["message"],
            "native boundary rejection: exact reason"
        );
        assert_eq!(
            records[index]["error"],
            records[index]["native_compile"]["diagnostic"]["display"]
        );
    }
    let compiled = contract_compile_generated(&output, "");
    assert!(
        !compiled.status.success(),
        "invalid generated Rust was hidden"
    );
    assert!(String::from_utf8_lossy(&compiled.stderr).contains("NATIVE_EMISSION_MUST_COMPILE"));
}
