//! Every `OnceLock::get_or_init` initializer the emitter writes must be pure.
//!
//! `regexity` resolves `OnceLock` to `std::sync::OnceLock` under `std` and to a
//! lock-free `OnceBox` shim otherwise, and the two do not make the same promise:
//! the shim lets several threads run the initializer concurrently, keeps the
//! first result installed and drops the rest. An initializer that counts, logs,
//! registers or mutates anything reachable would therefore be correct under
//! `std` and wrong under `no_std` -- and the `no_std` build has no test suite
//! that could catch it, being compile-only.
//!
//! So the rule is enforced where the code is *written* rather than where it
//! runs. Every initializer the emitter generates is a single call to a runtime
//! constructor over literal arguments, and this file holds it to that: a call
//! site that grows a statement, an assignment or a second effect fails here, in
//! the crate that introduced it, on a `cargo test` that needs no feature flags.
//!
//! Compared at the source level because the alternative -- inspecting the
//! generated `TokenStream` -- would only see the call sites some pattern happens
//! to reach, and the point is to cover all of them.

#![allow(clippy::panic, reason = "test code: a panic is the intended report")]

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use regexity_macros_impl::{CountKernel, PlanBackend, RegexBuilder, RegexOperation};

#[path = "support/selected_count.rs"]
mod selected_count;

/// Call sites that interpolate a constructor built elsewhere instead of spelling
/// it inline. The source scan cannot follow these, so they are covered by
/// `every_generated_initializer_is_a_single_constructor_call` instead.
///
/// An allowlist rather than a blanket exemption: adding a third indirect call
/// site is then a deliberate act, and one that has to say so here.
const INDIRECT: &[&str] = &[
    // emit/emitter/state.rs -- `#init` is a parameter of `push_static_scanner`.
    "#init",
    // emit/regex.rs -- `#set_new` is destructured from `ci_teddy_ok`'s branches.
    "#set_new",
    // emit/regex.rs -- captured exact literals choose one of three constructors.
    "#initializer",
];

/// The emitter's *own* memoization cells, which this rule is not about.
///
/// [`std::cell::OnceCell`] is also how the compiler avoids asking one expensive
/// question of one AST twice, and those initializers run once, on one thread,
/// inside a proc macro. Naming them by receiver is what keeps the scan below
/// honest: an emitted cell is a generated `OnceLock` static the emitter names
/// (`#cell`, `LINE_SUBSTR`), never a `snake_case` local or field, so a call site
/// that does not appear here is checked as an emitted one whatever it looks
/// like. An allowlist rather than a blanket exemption, exactly as `INDIRECT`
/// is: adding a third compiler-side cell has to say so here.
const COMPILER_CELLS: &[&str] = &[
    // emit/regex.rs -- `EmitContext::cps_bound`, the P14 work bound computed
    // once per pattern rather than once per reporting site.
    "cps_bound",
    // emit/regex.rs -- `select_primary_family`'s shared structural question,
    // asked once for the three primary families that need it.
    "deterministic_numeric_sequence",
];

/// A hard floor, so that moving or renaming call sites cannot make this test
/// pass by finding nothing. Raise it deliberately when a call site is added.
const EXPECTED_CALL_SITES: usize = 10;

fn emit_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/emit")
}

fn rust_sources(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let entries = fs::read_dir(dir).unwrap_or_else(|e| panic!("reading {}: {e}", dir.display()));
    for entry in entries {
        let path = entry.expect("a readable directory entry").path();
        if path.is_dir() {
            out.extend(rust_sources(&path));
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
    out.sort();
    out
}

/// One `get_or_init` call site: the cell it is called on, and its initializer.
#[derive(Debug, PartialEq, Eq)]
struct Initializer {
    /// The receiver the call was made on, so that the emitter's own
    /// memoization cells can be told apart from the ones it generates. See
    /// [`COMPILER_CELLS`].
    cell: String,
    /// The text between `get_or_init(` and its matching `)`.
    body: String,
}

/// The cell a `get_or_init` at `end` is called on: the identifier immediately
/// before it, with the `#` of a `quote!` interpolation kept.
fn receiver(before: &str) -> String {
    let head = before.trim_end().trim_end_matches('.').trim_end();
    let start = head
        .rfind(|c: char| !c.is_alphanumeric() && c != '_')
        .map_or(0, |at| {
            at + head[at..].chars().next().map_or(0, char::len_utf8)
        });
    let name = &head[start..];
    if head[..start].ends_with('#') {
        format!("#{name}")
    } else {
        name.to_string()
    }
}

/// Every `get_or_init(` occurrence, with its receiver and its paren-balanced
/// initializer.
///
/// Paren-balanced rather than line-based: `emit/set.rs` spells its initializer
/// across five lines, and a line-based scan would silently see only the first.
fn initializers(src: &str) -> Vec<Initializer> {
    let mut out = Vec::new();
    let mut consumed = 0usize;
    let mut rest = src;
    while let Some(at) = rest.find("get_or_init") {
        let cell = receiver(&src[..consumed + at]);
        // `TokenStream::to_string` writes `get_or_init (||`, with a space; the
        // hand-written `quote!` sources write `get_or_init(||` without one.
        let skipped = at + "get_or_init".len();
        let after = rest[skipped..].trim_start();
        let Some(body) = after.strip_prefix('(') else {
            consumed += skipped;
            rest = &rest[skipped..];
            continue;
        };
        let body_at = src.len() - body.len();
        let mut depth = 1usize;
        let mut end = None;
        for (i, c) in body.char_indices() {
            match c {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        end = Some(i);
                        break;
                    }
                }
                _ => {}
            }
        }
        let end = end.unwrap_or_else(|| panic!("unbalanced get_or_init( in:\n{body}"));
        out.push(Initializer {
            cell,
            body: body[..end].to_string(),
        });
        consumed = body_at + end;
        rest = &body[end..];
    }
    out
}

/// Collapses whitespace so a multi-line `quote!` compares as one expression.
fn flatten(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn expression_body(body: &str) -> &str {
    body.strip_prefix("{ ")
        .and_then(|body| body.strip_suffix(" }"))
        .unwrap_or(body)
        .trim()
}

#[test]
fn every_emitted_initializer_is_a_single_constructor_call() {
    let mut sites = 0usize;
    for path in rust_sources(&emit_dir()) {
        let src = fs::read_to_string(&path).unwrap_or_else(|e| panic!("reading {path:?}: {e}"));
        for init in initializers(&src) {
            // The emitter's own memoization of its own analysis: one thread,
            // one run, nothing generated. See `COMPILER_CELLS`.
            if COMPILER_CELLS.contains(&init.cell.as_str()) {
                continue;
            }
            sites += 1;
            let flat = flatten(&init.body);
            let body = flat
                .strip_prefix("|| ")
                .or_else(|| flat.strip_prefix("||"))
                .unwrap_or_else(|| {
                    panic!(
                        "{}: get_or_init must take a closure, found `{flat}`",
                        path.display()
                    )
                })
                .trim();
            let body = expression_body(body);

            if INDIRECT.contains(&body) {
                continue;
            }

            let direct_constructor = body.starts_with("#rt::")
                || body.starts_with("::std::vec![")
                || body == "[ #(#rt::Substring::new(#needles)),* ]";
            assert!(
                direct_constructor,
                "{}: an initializer must construct a runtime type directly, found `{body}`",
                path.display()
            );
            assert!(
                body.contains("::new") || body.starts_with("::std::vec!["),
                "{}: an initializer must be a constructor call, found `{body}`",
                path.display()
            );
            // A pure initializer is one expression. A `;` means a statement ran,
            // a bare `=` means something outside the closure was written to, and
            // `let` means state was threaded through -- each of which could make
            // a discarded race loser observable.
            for forbidden in [";", " = ", "let "] {
                assert!(
                    !body.contains(forbidden),
                    "{}: `{forbidden}` in an initializer means it is not a single \
                     pure expression, and the no_std cell may run it more than \
                     once and drop the result: `{body}`",
                    path.display()
                );
            }
        }
    }

    assert!(
        sites >= EXPECTED_CALL_SITES,
        "found only {sites} get_or_init call sites, expected at least \
         {EXPECTED_CALL_SITES}; if one was deliberately removed, lower \
         EXPECTED_CALL_SITES in the same commit"
    );
}

/// The source scan cannot see through `#init` and `#set_new`, so those two call
/// sites are checked at the other end: in the code the emitter actually
/// produces, over a corpus chosen to reach each family of scanner.
///
/// This is the weaker test of the two -- it only sees the call sites these
/// patterns happen to reach -- which is exactly why it is the *second* test and
/// not the only one.
#[test]
fn every_generated_initializer_is_a_single_constructor_call() {
    // One pattern per shape that installs a cell: a class run, a trailing
    // literal, a literal alternation, a case-folded literal, a plain literal,
    // and a bounded class repeat.
    const PATTERNS: &[&str] = &[
        "[a-z]+x",
        "foo|bar|baz",
        "(?i)hello world",
        "abcdef",
        r"\d{3,}",
        "(alpha|beta)gamma",
        r"[[:alnum:]]+@[[:alnum:]]+",
    ];

    let mut constructors = BTreeSet::new();
    for pattern in PATTERNS {
        let code = RegexBuilder::new("T", *pattern)
            .build()
            .unwrap_or_else(|e| panic!("{pattern} must compile: {e}"))
            .to_string();

        for init in initializers(&code) {
            let body = flatten(&init.body);
            let body = body
                .strip_prefix("|| ")
                .unwrap_or_else(|| panic!("{pattern}: expected a closure, found `{body}`"));
            let body = expression_body(body);
            assert!(
                body.starts_with(":: regexity ::") || body.starts_with(":: core ::"),
                "{pattern}: an initializer must name a runtime constructor, found `{body}`"
            );
            assert!(
                !body.contains(';'),
                "{pattern}: a statement in an initializer means it is not a single \
                 pure expression, and the no_std cell may run it twice: `{body}`"
            );
            let name = body
                .split(" :: new (")
                .next()
                .and_then(|head| head.rsplit(" :: ").next())
                .unwrap_or_else(|| panic!("{pattern}: no constructor in `{body}`"));
            constructors.insert(name.to_string());
        }
    }

    // A floor on distinct constructors prevents vacuous generated coverage.
    assert!(
        constructors.len() >= 4,
        "the corpus reached only {constructors:?}; it must exercise several \
         scanner families for this test to mean anything"
    );
}

    #[test]
    fn captured_literal_initializer_branches_are_single_pure_constructors() {
        for (pattern, bytes, constructor, arguments) in [
            (
                "(\u{e9}x|\u{e8}|x\u{e9}|\u{1f642}!)",
                true,
                "AhoLiteralSet :: new_bytes",
                r#"b"\xC3\xA9x""#,
            ),
            (
                r"(?i-u:(\xE9x|\xFFy|\x80z))",
                true,
                "AhoLiteralSet :: new_bytes",
                ", true",
            ),
            (
                "(\u{3b1}\u{3b2}|\u{3b1}\u{3b3}|\u{3b4})",
                false,
                "MergedLiteralSet :: new",
                "\"\u{3b1}\u{3b2}\"",
            ),
            (
                r"(?i:(alpha!|alpha\?|alpha#))",
                false,
                "LiteralSet :: new",
                ", true",
            ),
        ] {
            let generated = RegexBuilder::new("PureCaptured", pattern)
                .bytes(bytes)
                .force_operation_backend(
                    RegexOperation::Count,
                    PlanBackend::CountKernel(CountKernel::LiteralSet),
                )
                .build()
                .expect("captured constructor fixture compiles");
        let generated = selected_count::body(generated, "PureCaptured");
            let sites: Vec<_> = initializers(&generated)
                .into_iter()
                .filter(|site| site.cell == "COUNT_LITERALS")
                .collect();
            assert_eq!(sites.len(), 1, "{pattern}: {generated}");
            let flat = flatten(&sites[0].body);
            let body = expression_body(flat.strip_prefix("|| ").expect("initializer closure"));
            assert!(
                body.starts_with(&format!(":: regexity :: {constructor} (")),
                "{pattern}: {body}"
            );
            assert!(body.contains(arguments), "{pattern}: {body}");
            for forbidden in [";", " = ", "let ", "get_or_init"] {
                assert!(!body.contains(forbidden), "{pattern}: {body}");
            }
            if bytes {
                assert!(!body.contains(r"\xC3\x83\xC2\xA9"), "{body}");
            }
        }
    }

#[test]
fn greedy_chain_initializer_is_exactly_an_array_of_literal_constructors() {
    let generated = RegexBuilder::new("PureChain", r".*ax.*long_marker")
        .build()
        .expect("greedy chain compiles")
        .to_string();
    let sites: Vec<_> = initializers(&generated)
        .into_iter()
        .filter(|site| site.cell == "GREEDY_CHAIN_FINDERS")
        .collect();
    assert_eq!(sites.len(), 1, "{generated}");
    let expected = quote::quote! {
        [::regexity::Substring::new(b"ax"), ::regexity::Substring::new(b"long_marker")]
    }.to_string();
    let flat = flatten(&sites[0].body);
    assert_eq!(expression_body(flat.strip_prefix("|| ").expect("closure")), expected);
}

/// A guard on the guard: the source scan above is worthless if `initializers`
/// silently finds nothing, so this pins its behaviour on known input, including
/// the multi-line case that a line-based scan would truncate.
#[test]
fn the_scanner_reads_whole_multi_line_initializers() {
    let src = "a.get_or_init(|| #rt::X::new(\n    1,\n    (2, 3),\n))";
    let found = initializers(src);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].cell, "a");
    assert_eq!(flatten(&found[0].body), "|| #rt::X::new( 1, (2, 3), )");
    assert!(initializers("nothing here").is_empty());

    // The receiver is what tells an emitted cell from one of the emitter's
    // own, so the two shapes it can take are pinned here too: a `quote!`
    // interpolation keeps its `#`, and a multi-line call still names the cell
    // above it rather than the whitespace between them.
    let interpolated = initializers("#cell\n    .get_or_init(|| #rt::X::new(1))");
    assert_eq!(interpolated.len(), 1);
    assert_eq!(interpolated[0].cell, "#cell");
    let field = initializers("self.own_cell.get_or_init(|| f(x))");
    assert_eq!(field.len(), 1);
    assert_eq!(field[0].cell, "own_cell");

    // Two call sites in one file are attributed to their own receivers, which
    // a scan that only ever looked backwards from the start of the file
    // would get wrong for the second.
    let pair = initializers("A.get_or_init(|| p(1)); B.get_or_init(|| q(2));");
    assert_eq!(pair.len(), 2);
    assert_eq!(pair[0].cell, "A");
    assert_eq!(pair[1].cell, "B");
}
