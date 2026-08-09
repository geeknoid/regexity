use std::{
    env,
    error::Error,
    fs,
    io::{self, Write},
};

use regex_syntax::ast::{
    Ast, Flags, FlagsItemKind, RepetitionKind, RepetitionRange, parse::Parser,
};
use serde::Serialize;
use serde_json::Value;

const SCHEMA: &str = "rust-ast-coarse-tree-v1";

#[derive(Serialize)]
struct Tree(String, Vec<Tree>);

fn flags(flags: &Flags) -> String {
    let mut negated = false;
    let mut values = Vec::new();
    for item in &flags.items {
        match item.kind {
            FlagsItemKind::Negation => negated = true,
            FlagsItemKind::Flag(flag) => values.push((flag as u32, !negated)),
        }
    }
    values.sort_unstable();
    values
        .iter()
        .map(|(flag, enabled)| format!("{flag}:{enabled}"))
        .collect::<Vec<_>>()
        .join(",")
}

fn tree(ast: &Ast) -> Tree {
    let (label, children) = match ast {
        Ast::Empty(_) => ("empty".to_owned(), Vec::new()),
        Ast::Flags(value) => (format!("flags:{}", flags(&value.flags)), Vec::new()),
        Ast::Literal(value) => (
            format!(
                "literal:{}",
                if value.c.is_ascii() {
                    "ascii"
                } else {
                    "unicode"
                },
            ),
            Vec::new(),
        ),
        Ast::Dot(_) => ("dot".to_owned(), Vec::new()),
        Ast::Assertion(value) => (
            format!("assertion:{}", value.kind.clone() as u32),
            Vec::new(),
        ),
        Ast::ClassUnicode(value) => (format!("unicode-class:{}", value.negated), Vec::new()),
        Ast::ClassPerl(value) => (
            format!("perl-class:{}:{}", value.kind.clone() as u32, value.negated),
            Vec::new(),
        ),
        Ast::ClassBracketed(value) => (format!("bracketed-class:{}", value.negated), Vec::new()),
        Ast::Repetition(value) => {
            let (nullable, finite) = match value.op.kind {
                RepetitionKind::ZeroOrOne => (true, true),
                RepetitionKind::ZeroOrMore => (true, false),
                RepetitionKind::OneOrMore => (false, false),
                RepetitionKind::Range(RepetitionRange::Exactly(n)) => (n == 0, true),
                RepetitionKind::Range(RepetitionRange::AtLeast(n)) => (n == 0, false),
                RepetitionKind::Range(RepetitionRange::Bounded(n, _)) => (n == 0, true),
            };
            (
                format!("repeat:{nullable}:{finite}:{}", value.greedy),
                vec![tree(&value.ast)],
            )
        }
        Ast::Group(value) => (
            if value.is_capturing() {
                "capture".to_owned()
            } else {
                format!("scope:{}", flags(value.flags().unwrap()))
            },
            vec![tree(&value.ast)],
        ),
        Ast::Alternation(value) => (
            "alternation".to_owned(),
            value.asts.iter().map(tree).collect(),
        ),
        Ast::Concat(value) => ("concat".to_owned(), value.asts.iter().map(tree).collect()),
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
            "parser_configuration": "ast::parse::Parser::new defaults; semantic Parser::new defaults; UTF-8, Unicode",
        }),
    )?;
    writeln!(output)?;
    for (index, row) in rows.iter().enumerate() {
        let expression = row["expression"]
            .as_str()
            .ok_or_else(|| format!("missing expression at index {index}"))?;
        let result = match Parser::new().parse(expression) {
            Ok(ast) => match regex_syntax::Parser::new().parse(expression) {
                Ok(_) => serde_json::json!({
                    "kind": "family", "index": index, "expression": expression,
                    "status": "parsed", "tree": tree(&ast),
                }),
                Err(error) => serde_json::json!({
                    "kind": "family", "index": index, "expression": expression,
                    "status": "semantic_failure", "tree": tree(&ast),
                    "error": error.to_string(),
                }),
            },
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
    fn preserves_syntactic_obligations_but_discards_names_and_spellings() {
        for (left, right) in [
            ("foo42", "bar17"),
            ("a", r"\x61"),
            (r"(?P<name>a+)", r"(?P<other>b+)"),
            (r"[a-z]{2,4}", r"[A-Z]{3,9}"),
            ("(?mi:a)", "(?im:b)"),
        ] {
            assert_eq!(shape(left), shape(right), "{left}/{right}");
        }
        for (left, right) in [
            ("foo", "fo"),
            ("a*", "a+"),
            ("a+", "a+?"),
            ("(a)", "(?:a)"),
            ("(?i:a)", "(?-i:a)"),
            ("(?u:a)", "(?-u:a)"),
            (r"\b", r"\B"),
            ("é", "a"),
            ("a+", "a{1,4}"),
        ] {
            assert_ne!(shape(left), shape(right), "{left}/{right}");
        }
    }

    #[test]
    fn distinguishes_syntax_and_semantic_failures_and_keeps_every_binding() {
        let mut bytes = Vec::new();
        export(
            &serde_json::json!([
                {"expression": "foo"}, {"expression": "("},
                {"expression": r"(a)\1"}, {"expression": r"(?-u:\xFF)"},
            ]),
            &mut bytes,
        )
        .unwrap();
        let rows: Vec<Value> = std::str::from_utf8(&bytes)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert_eq!(rows.len(), 5);
        assert_eq!(rows[0]["schema"], SCHEMA);
        assert_eq!(rows[1]["status"], "parsed");
        for (index, row) in rows[1..].iter().enumerate() {
            assert_eq!(row["index"], index);
        }
        for row in &rows[2..4] {
            assert_eq!(row["status"], "parse_failure");
            assert!(!row["error"].as_str().unwrap().is_empty());
            assert!(row.get("tree").is_none());
        }
        assert_eq!(rows[4]["status"], "semantic_failure");
        assert!(!rows[4]["error"].as_str().unwrap().is_empty());
        assert!(rows[4].get("tree").is_some());
    }

    #[test]
    fn malformed_corpus_records_fail_explicitly() {
        assert!(export(&Value::Null, &mut Vec::new()).is_err());
        assert!(export(&serde_json::json!([{}]), &mut Vec::new()).is_err());
    }
}
