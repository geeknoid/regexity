use regexity_macros_impl::{RegexBuilder, RegexOperation, dialect::Dialect};
use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-env-changed=CORPUS_INDEXES");
    println!("cargo:rerun-if-changed=../../expressions.json");
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let corpus: Vec<serde_json::Value> =
        serde_json::from_slice(&fs::read(root.join("expressions.json")).expect("read corpus"))
            .expect("parse corpus");
    let indexes = env::var("CORPUS_INDEXES").expect("set finite CORPUS_INDEXES batch");
    let mut definitions = String::from("use regexity::Regex;\n");
    let mut entries = String::from("pub static CASES: &[Case] = &[\n");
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
        match RegexBuilder::new(&name, pattern)
            .dialect(Dialect::Rust)
            .build_reporting()
        {
            Ok((tokens, facts)) => {
                definitions.push_str(&tokens.to_string());
                definitions.push('\n');
                entries.push_str(&format!(
                    "Case {{ index: {index}, pattern: {pattern:?}, \
                     count: |text| {name}.count(text), \
                     spans: |text| {name}.find_iter(text).map(|m| (m.start(), m.end())).collect() }},\n"
                ));
                metadata.push(serde_json::json!({
                    "index": index, "status": "compiled",
                    "count_plan": format!("{:?}", facts.plans.count),
                    "count_backend": format!("{:?}", facts.operations.get(RegexOperation::Count).backends.chosen),
                    "find_plan": format!("{:?}", facts.operations.get(RegexOperation::Find).plan),
                    "find_plan_projection": "operation_portfolio",
                    "primary_backend": format!("{:?}", facts.backends.chosen),
                    "generated_bytes": tokens.to_string().len(),
                }));
            }
            Err(error) => metadata.push(serde_json::json!({
                "index": index, "status": "compile_failure", "error": error.to_string(),
            })),
        }
    }
    entries.push_str("];\n");
    definitions.push_str(&entries);
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo supplies OUT_DIR"));
    fs::write(output.join("generated.rs"), definitions).expect("write finite matcher batch");
    fs::write(
        output.join("cases.json"),
        serde_json::to_vec(&metadata).expect("serialize compile outcomes"),
    )
    .expect("write explicit compile outcomes");
}
