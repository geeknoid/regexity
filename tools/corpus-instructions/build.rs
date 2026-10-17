use regexity_macros_impl::{
    CompileError, CompileErrorKind as NativeCompileErrorKind, RegexBuilder, RegexOperation,
    dialect::Dialect,
};
use serde_json::{Value, json};
use std::{env, fs, path::PathBuf};

const HARNESS_VERSION: &str = "corpus-count-v2";

fn native_diagnostic(error: &CompileError) -> Value {
    json!({
        "kind": format!("{:?}", error.kind()),
        "message": error.message(),
        "display": error.to_string(),
        "position": error.pos(),
        "position_unit": "character_offset",
    })
}

fn reference_diagnostic(error: &regex::Error) -> Value {
    match error {
        regex::Error::Syntax(message) => json!({
            "kind": "Syntax", "message": message, "display": error.to_string(),
        }),
        regex::Error::CompiledTooBig(limit) => json!({
            "kind": "CompiledTooBig", "limit_bytes": limit, "display": error.to_string(),
        }),
        _ => json!({ "kind": "Unknown", "display": error.to_string() }),
    }
}

fn applicability(
    native: Option<&CompileError>,
    reference: Option<&regex::Error>,
) -> (&'static str, &'static str) {
    match (native.map(CompileError::kind), reference) {
        (Some(NativeCompileErrorKind::Options), _) => ("unresolved", "invalid_native_options"),
        (_, Some(regex::Error::CompiledTooBig(_))) => ("unresolved", "reference_resource_limit"),
        (None, None) => ("applicable", "both_accepted"),
        (Some(NativeCompileErrorKind::Parse), Some(regex::Error::Syntax(_))) => {
            ("outside_intersection", "both_syntax_rejected")
        }
        (Some(NativeCompileErrorKind::Unsupported), None) => {
            ("unsupported", "native_unsupported_reference_accepted")
        }
        (Some(NativeCompileErrorKind::Parse), None) => {
            ("unresolved", "native_parse_reference_accepted")
        }
        (None, Some(regex::Error::Syntax(_))) => {
            ("unresolved", "native_accepted_reference_syntax_rejected")
        }
        _ => ("unresolved", "unclassified_compile_rejection"),
    }
}

fn main() {
    println!("cargo:rustc-env=CORPUS_HARNESS_VERSION={HARNESS_VERSION}");
    println!("cargo:rerun-if-env-changed=CORPUS_INDEXES");
    println!("cargo:rerun-if-changed=../../expressions.json");
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let corpus: Vec<serde_json::Value> =
        serde_json::from_slice(&fs::read(root.join("expressions.json")).expect("read corpus"))
            .expect("parse corpus");
    let indexes = env::var("CORPUS_INDEXES").expect("set finite CORPUS_INDEXES batch");
    let mut definitions = String::new();
    let mut entries = String::from("pub static CASES: &[Case] = &[\n");
    let mut has_cases = false;
    let mut metadata = Vec::new();
    for index in indexes.split(',').map(|index| {
        index
            .parse::<usize>()
            .expect("CORPUS_INDEXES contains integer source indices")
    }) {
        let pattern = corpus[index]["expression"]
            .as_str()
            .expect("corpus expression is a string");
        let name = format!("Corpus{index}");
        let reference = regex::Regex::new(pattern);
        let native = RegexBuilder::new(&name, pattern)
            .dialect(Dialect::Rust)
            .build_reporting();
        let (classification, reason) =
            applicability(native.as_ref().err(), reference.as_ref().err());
        let mut record = json!({
            "schema_version": 2,
            "harness_version": HARNESS_VERSION,
            "index": index,
            "pattern": pattern,
            "status": if classification == "applicable" { "compiled" } else { "compile_failure" },
            "error": null,
            "operation": "Count",
            "semantics": {
                "input": "UTF-8 str",
                "matching": "leftmost-first non-overlapping",
                "result": "number_of_matches",
                "native_api": "Regex::count",
                "reference_api": "regex::Regex::find_iter(...).count()",
                "span_oracle": "ordered UTF-8 byte offsets from find_iter",
                "empty_matches": "iterator advancement at UTF-8 boundaries; adjacent empty suppression",
                "start_offset": 0,
                "scope": "Count only; not a proxy for other native operations",
            },
            "compile_contract": {
                "native": {
                    "dialect": "Rust",
                    "builder": "RegexBuilder::new(...).dialect(Dialect::Rust)",
                    "features": ["unicode-properties"],
                    "reduce": true, "heuristics": true, "dfa": true, "push": false,
                    "forced_backend": null,
                },
                "reference": {
                    "dialect": "regex Rust syntax",
                    "crate_version": "1.13.1",
                    "builder": "regex::Regex::new",
                    "features": "default",
                    "resource_limits": "regex::Regex::new defaults",
                },
                "initial_flags": {
                    "case_insensitive": false, "multi_line": false,
                    "dot_matches_new_line": false, "ignore_whitespace": false,
                    "swap_greed": false, "crlf": false, "unicode": true,
                    "octal": false, "line_terminator_byte": 10,
                    "right_to_left": false, "bytes": false,
                    "explicit_capture": false, "ecma_script": false,
                    "culture_invariant": false,
                },
                "inline_flags": "interpreted from the exact unmodified pattern by each engine",
                "corpus_external_flags": "not applied",
            },
            "native_compile": {
                "accepted": native.is_ok(),
                "stage": "source_generation",
                "diagnostic": native.as_ref().err().map(native_diagnostic),
            },
            "reference_compile": {
                "accepted": reference.is_ok(),
                "stage": "regex_compilation",
                "diagnostic": reference.as_ref().err().map(reference_diagnostic),
            },
            "generated_rust_validation": "requires successful cargo build of this batch",
            "applicability": {
                "status": classification, "reason": reason,
                "correctness_failure": matches!(
                    reason,
                    "invalid_native_options"
                        | "native_parse_reference_accepted"
                        | "native_accepted_reference_syntax_rejected"
                ),
            },
        });
        match native {
            Ok((tokens, facts)) => {
                // Reference rejection must never mask invalid generated Rust.
                definitions.push_str(&tokens.to_string());
                definitions.push('\n');
                if reference.is_ok() {
                    has_cases = true;
                    entries.push_str(&format!(
                        "Case {{ index: {index}, pattern: {pattern:?}, \
                         count: |text| {name}.count(text), \
                         spans: |text| {name}.find_iter(text).map(|m| (m.start(), m.end())).collect() }},\n"
                    ));
                }
                let plans = json!({
                    "count_plan": format!("{:?}", facts.plans.count),
                    "count_backend": format!("{:?}", facts.operations.get(RegexOperation::Count).backends.chosen),
                    "find_plan": format!("{:?}", facts.operations.get(RegexOperation::Find).plan),
                    "find_plan_projection": "operation_portfolio",
                    "primary_backend": format!("{:?}", facts.backends.chosen),
                    "generated_bytes": tokens.to_string().len(),
                });
                record
                    .as_object_mut()
                    .expect("case metadata is an object")
                    .extend(
                        plans
                            .as_object()
                            .expect("plan metadata is an object")
                            .clone(),
                    );
            }
            Err(error) => record["error"] = json!(error.to_string()),
        }
        if record["error"].is_null()
            && let Err(error) = reference
        {
            record["error"] = json!(error.to_string());
        }
        metadata.push(record);
    }
    entries.push_str("];\n");
    if has_cases {
        definitions.push_str("use regexity::Regex;\n");
    }
    definitions.push_str(&entries);
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo supplies OUT_DIR"));
    fs::write(output.join("generated.rs"), definitions).expect("write finite matcher batch");
    fs::write(
        output.join("cases.json"),
        serde_json::to_vec(&metadata).expect("serialize compile outcomes"),
    )
    .expect("write explicit compile outcomes");
}
