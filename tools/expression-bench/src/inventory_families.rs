use std::{
    env,
    error::Error,
    fs,
    io::{self, Write},
};

use regex_syntax::{
    Parser,
    hir::{Class, Hir, HirKind},
};
use serde::Serialize;
use serde_json::Value;

const SCHEMA: &str = "rust-hir-coarse-tree-v1";

#[derive(Serialize)]
struct Tree(String, Vec<Tree>);

fn tree(hir: &Hir) -> Tree {
    let (label, children) = match hir.kind() {
        HirKind::Empty => ("empty".to_owned(), Vec::new()),
        HirKind::Literal(literal) => (
            format!(
                "literal:{}",
                if literal.0.is_ascii() {
                    "ascii"
                } else {
                    "utf8"
                }
            ),
            Vec::new(),
        ),
        HirKind::Class(class) => {
            let (kind, ascii, non_ascii) = match class {
                Class::Unicode(class) => (
                    "unicode",
                    class.iter().any(|range| range.start() <= '\u{7f}'),
                    class.iter().any(|range| range.end() > '\u{7f}'),
                ),
                Class::Bytes(class) => (
                    "bytes",
                    class.iter().any(|range| range.start() <= 0x7f),
                    class.iter().any(|range| range.end() > 0x7f),
                ),
            };
            (format!("class:{kind}:{ascii}:{non_ascii}"), Vec::new())
        }
        HirKind::Look(look) => (format!("look:{}", *look as u32), Vec::new()),
        HirKind::Repetition(repeat) => (
            format!(
                "repeat:{}:{}:{}",
                repeat.min == 0,
                repeat.max.is_some(),
                repeat.greedy,
            ),
            vec![tree(&repeat.sub)],
        ),
        HirKind::Capture(capture) => ("capture".to_owned(), vec![tree(&capture.sub)]),
        HirKind::Concat(children) => ("concat".to_owned(), children.iter().map(tree).collect()),
        HirKind::Alternation(children) => (
            "alternation".to_owned(),
            children.iter().map(tree).collect(),
        ),
    };
    Tree(label, children)
}

fn export(corpus: &Value, output: &mut impl Write) -> Result<(), Box<dyn Error>> {
    let rows = corpus.as_array().ok_or("corpus must be an array")?;
    serde_json::to_writer(
        &mut *output,
        &serde_json::json!({
            "kind": "provenance",
            "schema": SCHEMA,
            "parser": "regex-syntax",
            "parser_version": "0.8.11",
            "parser_configuration": "Parser::new defaults; UTF-8, Unicode",
        }),
    )?;
    writeln!(output)?;
    for (index, row) in rows.iter().enumerate() {
        let expression = row["expression"]
            .as_str()
            .ok_or_else(|| format!("missing expression at index {index}"))?;
        let result = match Parser::new().parse(expression) {
            Ok(hir) => serde_json::json!({
                "kind": "family", "index": index, "expression": expression,
                "status": "parsed", "tree": tree(&hir),
            }),
            Err(error) => serde_json::json!({
                "kind": "family", "index": index, "expression": expression,
                "status": "parse_failure", "error": error.to_string(),
            }),
        };
        serde_json::to_writer(&mut *output, &result)?;
        writeln!(output)?;
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let path = args.next().ok_or("expected corpus pathname")?;
    if args.next().is_some() {
        return Err("expected exactly one corpus pathname".into());
    }
    let corpus: Value = serde_json::from_slice(&fs::read(path)?)?;
    let mut output = io::BufWriter::new(io::stdout().lock());
    export(&corpus, &mut output)?;
    output.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shape(pattern: &str) -> String {
        serde_json::to_string(&tree(&Parser::new().parse(pattern).unwrap())).unwrap()
    }

    #[test]
    fn preserves_obligations_but_discards_literal_identity_and_repeat_values() {
        for (left, right) in [
            ("foo42", "bar17"),
            ("foo", "(?:foo)"),
            ("a", r"\x61"),
            (r"(?P<name>a+)", r"(?P<other>b+)"),
            (r"[a-z]{2,4}", r"[A-Z]{3,9}"),
        ] {
            assert_eq!(shape(left), shape(right), "{left}/{right}");
        }
        for (left, right) in [
            ("foo", "foo+"),
            ("a*", "a+"),
            ("a+", "a+?"),
            ("(a)", "(?:a)"),
            (r"\b", r"\B"),
            (r"\w+", "[a-z]+"),
            ("é", "a"),
            ("a+", "a{1,4}"),
            ("[a-z]", "(?-u:[a-z])"),
        ] {
            assert_ne!(shape(left), shape(right), "{left}/{right}");
        }
    }

    #[test]
    fn exports_every_parse_failure_without_discarding_its_corpus_binding() {
        let mut bytes = Vec::new();
        export(
            &serde_json::json!([
                {"expression": "foo"}, {"expression": "("}, {"expression": r"(a)\1"}
            ]),
            &mut bytes,
        )
        .unwrap();
        let rows: Vec<Value> = std::str::from_utf8(&bytes)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0]["schema"], SCHEMA);
        assert_eq!(rows[1]["status"], "parsed");
        for (index, row) in rows[2..].iter().enumerate() {
            assert_eq!(row["status"], "parse_failure");
            assert_eq!(row["index"], index + 1);
            assert!(!row["error"].as_str().unwrap().is_empty());
        }
    }
}
