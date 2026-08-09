#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    reason = "test/bench/example code"
)]
//! Conventions this crate's documentation keeps, checked mechanically.
//!
//! Both rules here were broken the same way: not by anyone deciding against
//! them, but by a type moving between files and its attributes not travelling
//! with it. A convention nothing checks is a convention that decays one
//! refactor at a time, so these read the source and assert the rule instead of
//! trusting review to catch the next move.

use std::fs;
use std::path::{Path, PathBuf};

/// `crates/regexity/src`, resolved from this test's own manifest so the test
/// works from any working directory.
fn src_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

/// Every `.rs` file under `crates/regexity/src`, recursively.
fn source_files() -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![src_dir()];
    while let Some(dir) = stack.pop() {
        for entry in
            fs::read_dir(&dir).expect("the crate's own source directory should be readable")
        {
            let path = entry.expect("directory entries should be readable").path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                out.push(path);
            }
        }
    }
    assert!(!out.is_empty(), "found no source files to check");
    out.sort();
    out
}

/// Own-crate re-exports must say how they render.
///
/// `#[doc(inline)]` puts the item on the crate root's page where a reader will
/// find it; `#[doc(hidden)]` says it is generated-code plumbing rather than
/// surface. Silence is neither, and renders an opaque re-export stub that
/// documents nothing.
///
/// This is the rule `pub use self::window::Window;` broke when `Window` was
/// split out of `push.rs` into `window.rs` and its attribute stayed behind.
#[test]
fn every_own_crate_re_export_says_how_it_renders() {
    let lib = fs::read_to_string(src_dir().join("lib.rs")).expect("lib.rs should be readable");
    let lines: Vec<&str> = lib.lines().collect();

    let mut bare = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        if !line.starts_with("pub use self::") {
            continue;
        }
        // Attributes sit directly above, possibly with `cfg` between them and
        // the `use`, so look back over the contiguous run of attribute lines.
        let documented = lines[..i]
            .iter()
            .rev()
            .take_while(|l| l.starts_with("#["))
            .any(|l| l.starts_with("#[doc("));
        if !documented {
            bare.push(format!("  lib.rs:{}: {line}", i + 1));
        }
    }

    assert!(
        bare.is_empty(),
        "these own-crate re-exports carry neither `#[doc(inline)]` nor \
         `#[doc(hidden)]`, so rustdoc renders them as opaque stubs:\n{}",
        bare.join("\n")
    );
}

/// A runnable example on an item is introduced by `# Examples`.
///
/// This is the canonical rustdoc shape, and the crate already keeps the two
/// headings beside it — `# Panics` and `# Errors` — so the examples were the
/// odd ones out rather than a house style. The sibling `regexity_macros` crate
/// used `# Examples`, so a reader moving between the two met two conventions.
///
/// Only *runnable* fences count. A ```` ```text ```` block is an illustration,
/// not an example, and putting it under a heading that promises code the reader
/// can run would be worse than leaving it bare.
///
/// Module-level `//!` documentation is out of scope: the guideline is about the
/// sections of an item's documentation, and a module's prose is free to
/// introduce code however it reads best.
#[test]
fn every_item_example_is_introduced_by_an_examples_heading() {
    let mut bare = Vec::new();
    for path in source_files() {
        let text = fs::read_to_string(&path).expect("source files should be readable");
        let lines: Vec<&str> = text.lines().collect();
        let mut i = 0;
        while i < lines.len() {
            if !lines[i].trim_start().starts_with("///") {
                i += 1;
                continue;
            }
            // One doc block: the contiguous run of `///` lines, allowing the
            // attributes that may sit between the docs and the item.
            let mut end = i;
            while end < lines.len() {
                let t = lines[end].trim_start();
                if t.starts_with("///") || t.starts_with("#[") {
                    end += 1;
                } else {
                    break;
                }
            }
            let block = &lines[i..end];
            if block_opens_a_runnable_example(block)
                && !block
                    .iter()
                    .any(|l| l.trim_start().trim_start_matches("///").trim() == "# Examples")
            {
                bare.push(format!(
                    "  {}:{}",
                    path.strip_prefix(src_dir()).unwrap_or(&path).display(),
                    i + 1
                ));
            }
            i = end;
        }
    }

    assert!(
        bare.is_empty(),
        "these item doc blocks open a runnable example with no `# Examples` \
         heading above it:\n{}",
        bare.join("\n")
    );
}

/// Whether a doc block contains a fence that rustdoc will compile and run.
///
/// Fences alternate open/close, so only every other one is an opening, and the
/// info string on an opening fence says whether it is Rust. An empty info
/// string means Rust, as do `rust`, `no_run`, `should_panic`, `compile_fail`,
/// `ignore` and `edition20xx`; anything else (`text`, `console`) is prose.
fn block_opens_a_runnable_example(block: &[&str]) -> bool {
    let mut in_fence = false;
    for line in block {
        let Some(doc) = line.trim_start().strip_prefix("///") else {
            continue;
        };
        let doc = doc.trim();
        let Some(info) = doc.strip_prefix("```") else {
            continue;
        };
        if in_fence {
            in_fence = false;
            continue;
        }
        in_fence = true;
        let info = info.trim();
        if info.is_empty()
            || info.split(',').all(|tag| {
                matches!(
                    tag.trim(),
                    "rust" | "no_run" | "should_panic" | "compile_fail" | "ignore"
                ) || tag.trim().starts_with("edition")
            })
        {
            return true;
        }
    }
    false
}
