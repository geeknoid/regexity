use std::{
    env, fs,
    panic::{AssertUnwindSafe, catch_unwind},
    path::PathBuf,
};

use regexity::{Dialect, RegexBuilder};
use regexity_macros_impl::RegexOperation;
use serde::Deserialize;

#[derive(Deserialize)]
struct Source {
    expression: String,
    engine: String,
    url: String,
}

fn identifier_fragment(value: &str) -> String {
    value
        .split(|character: char| !character.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut characters = part.chars();
            characters
                .next()
                .into_iter()
                .flat_map(char::to_uppercase)
                .chain(characters)
                .collect::<String>()
        })
        .collect()
}

fn dialect(engine: &str) -> (Dialect, &'static str) {
    match engine {
        ".NET Regex" => (Dialect::DotNet, "DotNet"),
        "ECMAScript RegExp" | "Rust regress" => (Dialect::JavaScript, "JavaScript"),
        "Go regexp (RE2)" | "RE2 (Prometheus relabeling)" => (Dialect::Go, "Go"),
        "Java Pattern" | "Kotlin Regex (Java Pattern)" => (Dialect::Java, "Java"),
        "Python re" | "Python regex" => (Dialect::Python, "Python"),
        "Rust regex" => (Dialect::Rust, "Rust"),
        "Rust fancy-regex" => (Dialect::Pcre, "Pcre"),
        _ => (Dialect::Pcre, "Pcre"),
    }
}

fn compile(
    type_name: &str,
    expression: &str,
    dialect: Dialect,
) -> Result<(String, String, String, String, usize), String> {
    match catch_unwind(AssertUnwindSafe(|| {
        RegexBuilder::new(type_name, expression)
            .dialect(dialect)
            .build_reporting()
    })) {
        Ok(Ok((tokens, facts))) => {
            let source = tokens.to_string();
            Ok((
                source.clone(),
                format!("{:?}", facts.strategy),
                format!("{:?}", facts.plans.count),
                format!("{:?}", facts.operations),
                source.len(),
            ))
        }

        Ok(Err(error)) => Err(error.to_string()),
        Err(_) => Err("Regexity panicked while compiling the expression".to_owned()),
    }
}

fn write_forced_entries(
    definitions: &mut String,
    entries: &mut String,
    index: usize,
    local: usize,
    source: &Source,
) {
    let operations = [
        (RegexOperation::IsMatch, "is-match"),
        (RegexOperation::Find, "find"),
        (RegexOperation::Captures, "captures"),
        (RegexOperation::Count, "count"),
    ];
    let (_, facts) = RegexBuilder::new(format!("ForcedInventory{local}"), &source.expression)
        .dialect(Dialect::Rust)
        .build_reporting()
        .expect("Rust-compatible forced-matrix expression compiles");
    for (operation, operation_name) in operations {
        let portfolio = facts.operations.get(operation).backends;
        for attempt in portfolio.iter().filter(|attempt| attempt.outcome.is_ok()) {
            let backend = attempt.backend;
            let backend_name = format!("{backend:?}");
            let forced_name = format!(
                "Forced{index}{}{}",
                identifier_fragment(operation_name),
                identifier_fragment(&backend_name)
            );
            let (tokens, forced_facts) = RegexBuilder::new(&forced_name, &source.expression)
                .dialect(Dialect::Rust)
                .force_operation_backend(operation, backend)
                .build_reporting()
                .unwrap_or_else(|error| {
                    panic!(
                        "eligible {operation:?}/{backend:?} failed to compile for {:?}: {error}",
                        source.expression
                    )
                });
            let forced_portfolio = forced_facts.operations.get(operation).backends;
            assert_eq!(
                forced_portfolio.chosen, backend,
                "eligible {operation:?}/{backend:?} was not forced for {:?}",
                source.expression
            );
            let source_bytes = tokens.to_string().len();
            definitions.push_str(&tokens.to_string());
            definitions.push('\n');
            entries.push_str(&format!(
                "ForcedEntry {{ index: {index}, local: {local}, operation: \
                 {operation_name:?}, backend: {backend_name:?}, selected: {}, regex: \
                 &{forced_name}, source_bytes: {source_bytes} }},\n",
                backend == portfolio.chosen
            ));
        }
    }
}

/// Compiles one corpus (or ad hoc) [`Source`] and appends its generated
/// matcher tokens to `definitions` and its `Entry {...}` literal to `entries`.
/// Shared by the ordinary corpus loop and the reducer's ad hoc single-pattern
/// path so both go through identical compilation and formatting.
fn write_entry(definitions: &mut String, entries: &mut String, local: usize, source: &Source) {
    let (native_dialect, dialect_name) = dialect(&source.engine);
    let native_name = format!("Native{local}");
    let rust_name = format!("Rust{local}");
    let rust_only = env::var_os("EXPRESSION_BENCH_RUST_ONLY").is_some();
    let native = if rust_only {
        Err("native dialect not measured in Rust-only sweep".to_owned())
    } else {
        compile(&native_name, &source.expression, native_dialect)
    };
    let reference_accepts = regex::Regex::new(&source.expression).is_ok();
    let rust = if reference_accepts {
        Some(compile(&rust_name, &source.expression, Dialect::Rust))
    } else {
        None
    };

    let (native_value, native_error, strategy, count_plan, operation_portfolios, generated_bytes) =
        match native {
            Ok((tokens, strategy, count_plan, operation_portfolios, bytes)) => {
                definitions.push_str(&tokens);
                definitions.push('\n');
                (
                    format!("Some(&{native_name})"),
                    "None".to_owned(),
                    strategy,
                    count_plan,
                    operation_portfolios,
                    bytes,
                )
            }
            Err(error) => (
                "None".to_owned(),
                format!("Some({error:?})"),
                "Rejected".to_owned(),
                "Rejected".to_owned(),
                "Rejected".to_owned(),
                0,
            ),
        };
    let (rust_value, rust_error, rust_strategy, rust_count_plan, rust_operation_portfolios) =
        match rust {
            Some(Ok((tokens, strategy, count_plan, operation_portfolios, _))) => {
                definitions.push_str(&tokens);
                definitions.push('\n');
                (
                    format!("Some(&{rust_name})"),
                    "None".to_owned(),
                    strategy,
                    count_plan,
                    operation_portfolios,
                )
            }
            Some(Err(error)) => (
                "None".to_owned(),
                format!("Some({error:?})"),
                "Rejected".to_owned(),
                "Rejected".to_owned(),
                "Rejected".to_owned(),
            ),
            None => (
                "None".to_owned(),
                "None".to_owned(),
                "NotApplicable".to_owned(),
                "NotApplicable".to_owned(),
                "NotApplicable".to_owned(),
            ),
        };

    entries.push_str(&format!(
        "Entry {{ index: {local}, expression: {:?}, engine: {:?}, url: {:?}, \
         dialect: {dialect_name:?}, strategy: {strategy:?}, count_plan: \
         {count_plan:?}, operation_portfolios: {operation_portfolios:?}, generated_bytes: \
         {generated_bytes}, native: {native_value}, native_error: {native_error}, \
         reference_accepts: {reference_accepts}, rust_strategy: {rust_strategy:?}, \
         rust_count_plan: {rust_count_plan:?}, rust_operation_portfolios: \
         {rust_operation_portfolios:?}, rust: {rust_value}, \
         rust_error: {rust_error} }},\n",
        source.expression, source.engine, source.url,
    ));
}

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let corpus = manifest.join("../../expressions.json");
    println!("cargo:rerun-if-changed={}", corpus.display());
    println!("cargo:rerun-if-env-changed=EXPRESSION_BENCH_START");
    println!("cargo:rerun-if-env-changed=EXPRESSION_BENCH_LEN");
    println!("cargo:rerun-if-env-changed=EXPRESSION_BENCH_INDEXES");
    println!("cargo:rerun-if-env-changed=EXPRESSION_BENCH_AD_HOC_PATTERN");
    println!("cargo:rerun-if-env-changed=EXPRESSION_BENCH_FORCE_MATRIX");
    println!("cargo:rerun-if-env-changed=EXPRESSION_BENCH_RUST_ONLY");

    // B5's differential reducer (`reduce.py`) recompiles this binary once per
    // shrink candidate, and its candidates are not in `expressions.json` --
    // they are the pattern under active reduction. This bypasses the corpus
    // entirely for exactly that one caller: a single ad hoc pattern, always
    // compiled with the Rust dialect, because the reducer only ever handles
    // patterns both Regexity's Rust dialect and the `regex` crate accept (its
    // "Rust-compatible" precondition). `expression-runner`'s ordinary corpus
    // path (`EXPRESSION_BENCH_START`/`LEN`/`INDEXES`) is untouched below.
    if let Ok(pattern) = env::var("EXPRESSION_BENCH_AD_HOC_PATTERN") {
        let source = Source {
            expression: pattern,
            engine: "Rust regex".to_owned(),
            url: "tools/expression-bench/reduce.py ad hoc candidate".to_owned(),
        };
        let mut definitions = String::new();
        let mut entries = String::from("pub static ENTRIES: &[Entry] = &[\n");
        write_entry(&mut definitions, &mut entries, 0, &source);
        entries.push_str("];\n");
        definitions.push_str(&entries);
        definitions.push_str("pub static FORCED_ENTRIES: &[ForcedEntry] = &[];\n");
        let output = PathBuf::from(env::var("OUT_DIR").unwrap());
        fs::write(output.join("generated.rs"), definitions).expect("write generated matcher shard");
        return;
    }

    let start: usize = env::var("EXPRESSION_BENCH_START")
        .unwrap_or_else(|_| "0".to_owned())
        .parse()
        .expect("EXPRESSION_BENCH_START must be an integer");
    let len: usize = env::var("EXPRESSION_BENCH_LEN")
        .unwrap_or_else(|_| "1".to_owned())
        .parse()
        .expect("EXPRESSION_BENCH_LEN must be an integer");
    let indexes = env::var("EXPRESSION_BENCH_INDEXES").ok().map(|value| {
        value
            .split(',')
            .map(|index| {
                index
                    .trim()
                    .parse::<usize>()
                    .expect("EXPRESSION_BENCH_INDEXES entries must be integers")
            })
            .collect::<Vec<_>>()
    });
    let sources: Vec<Source> =
        serde_json::from_slice(&fs::read(&corpus).expect("read expressions.json"))
            .expect("parse expressions.json");

    let mut definitions = String::new();
    let mut entries = String::from("pub static ENTRIES: &[Entry] = &[\n");
    let selected: Vec<_> = if let Some(indexes) = indexes {
        indexes
            .into_iter()
            .map(|index| {
                (
                    index,
                    sources
                        .get(index)
                        .unwrap_or_else(|| panic!("expression index {index} is out of range")),
                )
            })
            .collect()
    } else {
        sources.iter().enumerate().skip(start).take(len).collect()
    };
    for (index, source) in &selected {
        write_entry(&mut definitions, &mut entries, *index, source);
    }
    entries.push_str("];\n");
    definitions.push_str(&entries);
    let mut forced_entries = String::from("pub static FORCED_ENTRIES: &[ForcedEntry] = &[\n");
    if env::var_os("EXPRESSION_BENCH_FORCE_MATRIX").is_some() {
        for (local, (index, source)) in selected.iter().enumerate() {
            write_forced_entries(&mut definitions, &mut forced_entries, *index, local, source);
        }
    }
    forced_entries.push_str("];\n");
    definitions.push_str(&forced_entries);

    let output = PathBuf::from(env::var("OUT_DIR").unwrap());
    fs::write(output.join("generated.rs"), definitions).expect("write generated matcher shard");
}
