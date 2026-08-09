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
//! runs. Every shared initializer the emitter generates is a single call to a runtime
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

use regexity_macros_impl::proc_macro2::{Delimiter, TokenStream, TokenTree};
use regexity_macros_impl::{CountKernel, PlanBackend, RegexBuilder, RegexOperation};

#[path = "../support/selected_count.rs"]
mod selected_count;

/// Call sites that interpolate a constructor built elsewhere instead of spelling
/// it inline. The source scan cannot follow these, so they are covered by
/// `every_generated_initializer_is_a_single_constructor_call` instead.
///
/// An allowlist rather than a blanket exemption: adding another indirect call
/// site is then a deliberate act, and one that has to say so here.
const INDIRECT: &[&str] = &[
    // emit/emitter/emitter.rs: `#init` is a parameter of `push_static_scanner`.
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
    // emit/emit_context.rs: `EmitContext::cps_bound`, the work bound computed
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
        if path.is_dir() && path.file_name().is_none_or(|name| name != "tests") {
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
    /// The tokens between `get_or_init(` and its matching `)`.
    body: String,
    /// A lexically enclosing, invocation-local `core::cell::OnceCell` binding.
    invocation_local: bool,
}

fn token_text(src: &str) -> String {
    src.parse::<TokenStream>()
        .expect("valid Rust tokens")
        .to_string()
}

/// Visit real calls, including inside `quote!`, but not comments or literals.
fn initializers(src: &str) -> Vec<Initializer> {
    let mut out = Vec::new();
    collect_initializers(
        src.parse::<TokenStream>()
            .expect("valid Rust source tokens"),
        &mut out,
        &BTreeSet::new(),
    );
    out
}

fn collect_initializers(
    stream: TokenStream,
    out: &mut Vec<Initializer>,
    inherited_locals: &BTreeSet<String>,
) {
    let tokens = stream.into_iter().collect::<Vec<_>>();
    let mut locals = inherited_locals.clone();
    for (index, token) in tokens.iter().enumerate() {
        if let Some(
            [
                TokenTree::Ident(keyword),
                TokenTree::Ident(name),
                TokenTree::Punct(eq),
            ],
        ) = tokens.get(index..index + 3)
            && keyword == "let"
            && eq.as_char() == '='
        {
            locals.remove(&name.to_string());
            let initializer = tokens[index + 3..]
                .iter()
                .take_while(|token| !matches!(token, TokenTree::Punct(p) if p.as_char() == ';'))
                .cloned()
                .collect::<TokenStream>()
                .to_string();
            if initializer == token_text("::core::cell::OnceCell::new()") {
                locals.insert(name.to_string());
            }
        }
        if let Some([TokenTree::Ident(method), TokenTree::Group(arguments)]) =
            tokens.get(index..index + 2)
            && method == "get_or_init"
            && arguments.delimiter() == Delimiter::Parenthesis
        {
            let cell = match index.checked_sub(2).map(|start| &tokens[start..index]) {
                Some([cell, TokenTree::Punct(dot)]) if dot.as_char() == '.' => {
                    let interpolated = index.checked_sub(3).is_some_and(|before| {
                        matches!(&tokens[before], TokenTree::Punct(mark) if mark.as_char() == '#')
                    });
                    if interpolated {
                        format!("#{cell}")
                    } else {
                        cell.to_string()
                    }
                }
                // Keep all arguments: the closure-only guard must reject
                // unsupported qualified/function calls, not silently omit them.
                _ => "<qualified or function call>".to_owned(),
            };
            out.push(Initializer {
                invocation_local: locals.contains(&cell),
                cell,
                body: arguments.stream().to_string(),
            });
        }
        if let TokenTree::Group(group) = token {
            collect_initializers(group.stream(), out, &locals);
        }
    }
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
            if init.invocation_local {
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

            if INDIRECT.iter().any(|indirect| token_text(indirect) == body) {
                continue;
            }

            let direct_constructor = body.starts_with("# rt ::")
                || body.starts_with(":: std :: vec !")
                || body == token_text("[ #(#rt::Substring::new(#needles)),* ]");
            assert!(
                direct_constructor,
                "{}: an initializer must construct a runtime type directly, found `{body}`",
                path.display()
            );
            assert!(
                body.contains(":: new") || body.starts_with(":: std :: vec !"),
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
            if init.invocation_local {
                continue;
            }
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
            r"(?i-u:(\x80x|\x81y|\x82z))",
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
    }
    .to_string();
    let flat = flatten(&sites[0].body);
    assert_eq!(
        expression_body(flat.strip_prefix("|| ").expect("closure")),
        expected
    );
}

/// A guard on the guard: the source scan above is worthless if `initializers`
/// silently finds nothing, so this pins its behaviour on known input, including
/// the multi-line case that a line-based scan would truncate.
#[test]
fn local_once_cell_guards_do_not_exempt_nested_shared_initializers() {
    let sites = initializers(
        r"quote! {
            let selected = ::core::cell::OnceCell::new();
            move |bytes: &[u8]| {
                selected.get_or_init(|| {
                    if guard(bytes) {
                        Some(SHARED.get_or_init(|| #rt::X::new(1)))
                    } else {
                        None
                    }
                })
            }
        }",
    );
    assert_eq!(sites.len(), 2);
    assert_eq!(sites[0].cell, "selected");
    assert!(sites[0].invocation_local);
    assert_eq!(sites[1].cell, "SHARED");
    assert!(!sites[1].invocation_local);
    for constructor in ["#rt::OnceLock::new()", "::std::sync::OnceLock::new()"] {
        let sites = initializers(&format!(
            "let selected = {constructor}; selected.get_or_init(|| side_effect());"
        ));
        assert_eq!(sites.len(), 1);
        assert!(!sites[0].invocation_local);
    }
    let shadowed = initializers(
        "let selected = ::core::cell::OnceCell::new(); \
         { let selected = shared(); selected.get_or_init(|| side_effect()); }",
    );
    assert_eq!(shadowed.len(), 1);
    assert!(!shadowed[0].invocation_local);
}

#[test]
fn the_scanner_reads_whole_multi_line_initializers() {
    let src = "a.get_or_init(|| #rt::X::new(\n    1,\n    (2, 3),\n))";
    let found = initializers(src);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].cell, "a");
    assert_eq!(
        flatten(&found[0].body),
        token_text("|| #rt::X::new( 1, (2, 3), )")
    );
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

#[test]
fn the_scanner_distinguishes_source_literals_from_quoted_code() {
    let src = r##"
        // FAKE.get_or_init(|| side_effect())
        /* OUTER /* NESTED.get_or_init(|| side_effect()) */ */
        let ordinary = "FAKE.get_or_init(|| ::regexity::LiteralSet::new(&[\"*\"], false))";
        let raw = r#"FAKE.get_or_init(|| side_effect())"#;
        let bytes = b"FAKE.get_or_init(|| side_effect())";
        let character = ')';
        longer_get_or_init(|| side_effect());
        quote! {
            #cell.get_or_init(|| #rt::X::new(")", r#"("#, b")", '('));
            BAD.get_or_init(|| { side_effect(); #rt::X::new(1) });
            OTHER.get_or_init(|| { state = 1; #rt::X::new(2) });
            LOCAL.get_or_init(|| { let value = 1; #rt::X::new(value) });
            factory().get_or_init(|| side_effect());
        }
    "##;
    let found = initializers(src);
    assert_eq!(found.len(), 5, "{found:?}");
    assert_eq!(found[0].cell, "#cell");
    assert_eq!(
        found[0].body,
        token_text(r##"|| #rt::X::new(")", r#"("#, b")", '(')"##)
    );
    for (site, cell, forbidden) in [
        (&found[1], "BAD", ";"),
        (&found[2], "OTHER", " = "),
        (&found[3], "LOCAL", "let "),
    ] {
        assert_eq!(site.cell, cell);
        assert!(site.body.contains(forbidden), "{site:?}");
    }
    assert_eq!(found[4].cell, "()");
    assert_eq!(found[4].body, token_text("|| side_effect()"));
}

#[test]
fn the_scanner_keeps_qualified_calls_for_fail_closed_validation() {
    for callee in [
        "#rt::OnceLock::get_or_init",
        "::std::sync::OnceLock::get_or_init",
        "<OnceLock<X>>::get_or_init",
        "get_or_init",
    ] {
        for closure in ["|| #rt::X::new(1)", "|| { side_effect(); #rt::X::new(1) }"] {
            let arguments = format!("&CELL, {closure}");
            let found = initializers(&format!("quote! {{ {callee}({arguments}); }}"));
            assert_eq!(found.len(), 1, "{callee}: {found:?}");
            assert_eq!(found[0].cell, "<qualified or function call>");
            assert_eq!(found[0].body, token_text(&arguments));
            assert!(!flatten(&found[0].body).starts_with("||"));
        }
    }
    for receiver in ["(CELL)", "CELLS[0]", "factory()"] {
        let found = initializers(&format!("{receiver}.get_or_init(|| #rt::X::new(1))"));
        assert_eq!(found.len(), 1, "{receiver}: {found:?}");
        assert_eq!(found[0].body, token_text("|| #rt::X::new(1)"));
    }
}

#[test]
#[should_panic(expected = "valid Rust source tokens")]
fn the_scanner_rejects_unbalanced_source() {
    initializers("CELL.get_or_init(|| #rt::X::new(1)");
}
