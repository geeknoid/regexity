use std::{
    env,
    error::Error,
    fs,
    io::{self, Write},
};

use regexity_macros_impl::{RegexBuilder, dialect::Dialect};
use serde::Serialize;
use serde_json::{Value, json};

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum Status {
    Accepted,
    SyntaxRejected,
    ResourceFailure,
    SourceGenerationRejected,
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = env::args().skip(1).collect();
    if args.len() != 4 {
        return Err("expected CORPUS ENGINE START LENGTH; ENGINE is reference or regexity".into());
    }
    let engine = args[1].as_str();
    if !matches!(engine, "reference" | "regexity") {
        return Err("ENGINE must be reference or regexity".into());
    }
    let corpus: Vec<Value> = serde_json::from_slice(&fs::read(&args[0])?)?;
    let start: usize = args[2].parse()?;
    let length: usize = args[3].parse()?;
    let end = start.checked_add(length).ok_or("range overflow")?;
    if start >= corpus.len() || end > corpus.len() || length == 0 {
        return Err("expected a nonempty in-bounds corpus range".into());
    }
    let mut output = io::BufWriter::new(io::stdout().lock());
    for (index, row) in corpus.iter().enumerate().take(end).skip(start) {
        let pattern = row["expression"]
            .as_str()
            .ok_or_else(|| format!("missing expression at index {index}"))?;
        let (status, diagnostic, stage) = if engine == "reference" {
            let (status, diagnostic) = match regex::RegexBuilder::new(pattern).build() {
                Ok(_) => (Status::Accepted, Value::Null),
                Err(regex::Error::Syntax(message)) => (
                    Status::SyntaxRejected,
                    json!({"kind": "Syntax", "message": message}),
                ),
                Err(regex::Error::CompiledTooBig(limit)) => (
                    Status::ResourceFailure,
                    json!({"kind": "CompiledTooBig", "limit_bytes": limit}),
                ),
                Err(error) => return Err(error.into()),
            };
            (status, diagnostic, "regex_compilation")
        } else {
            let (status, diagnostic) = match RegexBuilder::new(format!("Census{index}"), pattern)
                .dialect(Dialect::Rust)
                .build_reporting()
            {
                Ok(_) => (Status::Accepted, Value::Null),
                Err(error) => (
                    Status::SourceGenerationRejected,
                    json!({
                        "kind": format!("{:?}", error.kind()),
                        "message": error.message(), "display": error.to_string(),
                        "position": error.pos(), "position_unit": "character_offset",
                    }),
                ),
            };
            (status, diagnostic, "source_generation")
        };
        serde_json::to_writer(
            &mut output,
            &json!({
                "index": index, "pattern": pattern, "engine": engine,
                "status": status, "stage": stage, "diagnostic": diagnostic,
                "generated_rust_validation": "not_run",
            }),
        )?;
        writeln!(output)?;
        output.flush()?;
    }
    Ok(())
}
