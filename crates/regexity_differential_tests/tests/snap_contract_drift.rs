//! A drift detector between the two harnesses' snapshot contracts.
//!
//! `regexity_fuzz_tests` and `regexity_differential_tests` each define `Snap` and `BSnap` with the
//! same fields and the same `REPL` template, and they stay independent
//! deliberately: consolidating them was considered and declined. What was
//! missing is anything that *notices* when they stop agreeing.
//!
//! The scenario the rest of the estate cannot see: a new API surface is added,
//! `regexity_differential_tests::Snap` gains a field and the ~185K-line differential corpus
//! starts checking it, while `regexity_fuzz_tests::Snap` does not -- and every fuzz
//! sweep, including the nightly deep run, keeps reporting large green comparison
//! counts over a silently narrower contract. Both crates' `Snap` doc comments
//! state that adding a field widens every harness that snapshots, but only
//! within their own crate; nothing propagated it across the boundary.
//!
//! Compared at the source level rather than through the types, because `REPL` is
//! private in both crates and a drift detector is not a reason to widen a
//! published API.

#![allow(clippy::panic, reason = "test code: a panic is the intended report")]

use std::fs;
use std::path::PathBuf;

fn source(crate_name: &str, file_name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join(crate_name)
        .join("src")
        .join(file_name);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("reading {}: {e}", path.display()))
}

/// The field list of `pub struct <name>`, as `(field, type)` pairs.
///
/// Doc comments are dropped: the two crates explain the same fields in their own
/// words, and requiring identical prose would make this fail for a reason nobody
/// should act on.
fn fields(src: &str, name: &str) -> Vec<(String, String)> {
    let head = format!("pub struct {name} {{");
    let start = src
        .find(&head)
        .unwrap_or_else(|| panic!("no `{head}` in the source"))
        + head.len();
    let end = start
        + src[start..]
            .find("\n}")
            .unwrap_or_else(|| panic!("unterminated `{name}`"));

    src[start..end]
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("//"))
        .map(|l| {
            let l = l.trim_end_matches(',');
            let (field, ty) = l
                .split_once(':')
                .unwrap_or_else(|| panic!("unparsed field line in {name}: {l:?}"));
            (
                field.trim().trim_start_matches("pub ").to_owned(),
                ty.trim().to_owned(),
            )
        })
        .collect()
}

/// The `REPL` replacement template, as written.
fn repl(src: &str) -> String {
    let line = src
        .lines()
        .find(|l| {
            l.trim_start()
                .trim_start_matches("pub(super) ")
                .starts_with("const REPL:")
        })
        .expect("no `const REPL` in the source");
    line.split_once('=')
        .expect("malformed REPL")
        .1
        .trim()
        .trim_end_matches(';')
        .to_owned()
}

#[test]
fn the_two_harnesses_snapshot_the_same_fields() {
    for (name, file) in [("Snap", "snap.rs"), ("BSnap", "b_snap.rs")] {
        let fuzz = source("regexity_fuzz_tests", file);
        let tests = source("regexity_differential_tests", file);
        let a = fields(&fuzz, name);
        let b = fields(&tests, name);
        assert_eq!(
            a, b,
            "regexity_fuzz_tests::{name} and regexity_differential_tests::{name} have diverged. \
             Whichever crate gained a field, the other now compares a narrower \
             contract while still reporting green counts. Widen both."
        );

        // Non-vacuity: an extraction that silently matched nothing would make
        // the comparison above trivially true.
        assert!(
            a.len() >= 10,
            "{name} extraction found only {} fields; the detector has stopped \
             reading the source it is meant to compare",
            a.len()
        );
    }
}

#[test]
fn the_two_harnesses_use_the_same_replacement_template() {
    let a = repl(&source("regexity_fuzz_tests", "snap.rs"));
    let b = repl(&source("regexity_differential_tests", "snap.rs"));
    assert_eq!(
        a, b,
        "the replacement templates have diverged, so the two harnesses exercise \
         different expansion behaviour while both claiming to check `replace`"
    );
    // The template's whole point is that it expands more than one thing: a
    // literal with no `${...}` would make every `replace` comparison blind to
    // capture expansion.
    assert!(
        a.contains("${0}") && a.contains("${1}"),
        "the shared template {a} no longer expands both the whole match and a \
         capture group"
    );
}
