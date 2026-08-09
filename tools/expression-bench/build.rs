use std::{
    env, fs,
    panic::{AssertUnwindSafe, catch_unwind},
    path::PathBuf,
};

use regexity::{Dialect, RegexBuilder};
use serde::Deserialize;

#[derive(Deserialize)]
struct Source {
    expression: String,
    engine: String,
    url: String,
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
) -> Result<(String, String, usize), String> {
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
                source.len(),
            ))
        }
        Ok(Err(error)) => Err(error.to_string()),
        Err(_) => Err("Regexity panicked while compiling the expression".to_owned()),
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
    let native = compile(&native_name, &source.expression, native_dialect);
    let reference_accepts = regex::Regex::new(&source.expression).is_ok();
    let rust = if reference_accepts {
        Some(compile(&rust_name, &source.expression, Dialect::Rust))
    } else {
        None
    };

    let (native_value, native_error, strategy, generated_bytes) = match native {
        Ok((tokens, strategy, bytes)) => {
            definitions.push_str(&tokens);
            definitions.push('\n');
            (
                format!("Some(&{native_name})"),
                "None".to_owned(),
                strategy,
                bytes,
            )
        }
        Err(error) => (
            "None".to_owned(),
            format!("Some({error:?})"),
            "Rejected".to_owned(),
            0,
        ),
    };
    let (rust_value, rust_error) = match rust {
        Some(Ok((tokens, _, _))) => {
            definitions.push_str(&tokens);
            definitions.push('\n');
            (format!("Some(&{rust_name})"), "None".to_owned())
        }
        Some(Err(error)) => ("None".to_owned(), format!("Some({error:?})")),
        None => ("None".to_owned(), "None".to_owned()),
    };

    entries.push_str(&format!(
        "Entry {{ index: {local}, expression: {:?}, engine: {:?}, url: {:?}, \
         dialect: {dialect_name:?}, strategy: {strategy:?}, generated_bytes: \
         {generated_bytes}, native: {native_value}, native_error: {native_error}, \
         reference_accepts: {reference_accepts}, rust: {rust_value}, \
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
    for (local, source) in selected {
        write_entry(&mut definitions, &mut entries, local, source);
    }
    entries.push_str("];\n");
    definitions.push_str(&entries);

    let output = PathBuf::from(env::var("OUT_DIR").unwrap());
    fs::write(output.join("generated.rs"), definitions).expect("write generated matcher shard");
}
