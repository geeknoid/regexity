//! Nested repeats must retain repartitioning unless commitment is explicit.
#![allow(missing_docs, reason = "test-only generated matcher contracts")]

use regexity::{Regex, regex};
use regexity_macros_impl::RegexBuilder;
use regexity_macros_impl::dialect::Dialect;
use std::fmt::Write;
use std::path::Path;
use std::process::Command;

include!("support/nested_repeat_snapshot.rs");

regex!(BoundedInner, r"\A(?:a{2,3})+b", dialect = Rust);
regex!(CapturedInner, r"\A(a{2,3})+b", dialect = Rust);
regex!(LazyInner, r"\A(?:a+?){1,2}b", dialect = Rust);
regex!(MandatoryIterations, r"\A(a+){2}b", dialect = Rust);
regex!(SafeCapturedRun, r"\A(a+)+b", dialect = Rust);
regex!(PossessiveInner, r"\A(?:a{2,3}+)+b", dialect = Pcre);
regex!(PossessiveOuter, r"\A(?:a{2,3})++b", dialect = Pcre);
regex!(AtomicInner, r"\A(?:(?>a{2,3}))+b", dialect = Pcre);
regex!(AtomicOuter, r"\A(?>(?:a{2,3})+)b", dialect = Pcre);

fn rust_parity<R: Regex>(matcher: &R, text: &str) {
    let reference = regex::Regex::new(matcher.as_str()).expect("Rust oracle syntax");
    assert_eq!(
        operations_snapshot!(matcher, text),
        operations_snapshot!(&reference, text),
        "{} on {text:?}",
        matcher.as_str()
    );
    let expected = reference.find_iter(text).collect::<Vec<_>>();
    assert_eq!(matcher.count(text), expected.len(), "{text:?}");
    assert_eq!(
        matcher.count_span_bytes(text),
        expected.iter().map(regex::Match::len).sum::<usize>(),
        "{text:?}"
    );
}

#[test]
fn bounded_inner_repartitions_and_reports_the_last_capture() {
    assert_eq!(BoundedInner.find("aaaab").map(|m| m.range()), Some(0..5));
    let captures = CapturedInner.captures("aaaab").expect("two aa iterations");
    assert_eq!(captures.get(0).map(|m| m.range()), Some(0..5));
    assert_eq!(captures.get(1).map(|m| m.range()), Some(2..4));
    for count in 0..=16 {
        for suffix in ["", "b", "bb", "bc", "\u{e9}b"] {
            let text = format!("{}{suffix}", "a".repeat(count));
            rust_parity(&BoundedInner, &text);
            rust_parity(&CapturedInner, &text);
        }
    }
    for text in ["!aaaab", "\u{e9}aaaab", "aaaabaaaab", "\naaaab"] {
        rust_parity(&BoundedInner, text);
        rust_parity(&CapturedInner, text);
    }
}

#[test]
fn lazy_inner_expands_within_the_bounded_outer_loop() {
    assert_eq!(LazyInner.find("aaab").map(|m| m.range()), Some(0..4));
    for count in 0..=16 {
        for suffix in ["", "b", "bb", "c", "\u{e9}b"] {
            rust_parity(&LazyInner, &format!("{}{suffix}", "a".repeat(count)));
        }
    }
}

#[test]
fn maximal_runs_keep_captures_and_mandatory_iteration_counts() {
    assert_eq!(
        MandatoryIterations
            .captures("aab")
            .and_then(|c| c.get(1))
            .map(|m| m.range()),
        Some(1..2)
    );
    assert_eq!(
        SafeCapturedRun
            .captures("aaaab")
            .and_then(|c| c.get(1))
            .map(|m| m.range()),
        Some(0..4)
    );
    for count in 0..=12 {
        for suffix in ["", "b", "bc"] {
            let text = format!("{}{suffix}", "a".repeat(count));
            rust_parity(&MandatoryIterations, &text);
            rust_parity(&SafeCapturedRun, &text);
        }
    }
}

fn commitment_contract<R: Regex>(matcher: &R) {
    // Native-only syntax: explicit commitments are not regex-crate comparisons.
    for (text, expected) in [
        ("", None),
        ("b", None),
        ("ab", None),
        ("aab", Some(0..3)),
        ("aaab", Some(0..4)),
        ("aaaab", None),
        ("aaaaab", Some(0..6)),
        ("aaaaaab", Some(0..7)),
        ("aaaaaaab", None),
        ("!aab", None),
    ] {
        assert_eq!(matcher.find(text).map(|m| m.range()), expected, "{text:?}");
        assert_eq!(matcher.is_match(text), expected.is_some(), "{text:?}");
        assert_eq!(
            matcher.count(text),
            usize::from(expected.is_some()),
            "{text:?}"
        );
        assert_eq!(
            matcher.captures(text).map(|c| c.overall().range()),
            expected
        );
    }
}

#[test]
fn explicit_possessive_and_atomic_commitments_are_not_relaxed() {
    commitment_contract(&PossessiveInner);
    commitment_contract(&PossessiveOuter);
    commitment_contract(&AtomicInner);
    commitment_contract(&AtomicOuter);
}

#[test]
fn generated_optimized_and_unreduced_matchers_agree_on_all_operations() {
    let mut source = format!(
        "use regexity::Regex;\n{}\nfn check<A: Regex, B: Regex>(a: &A, b: &B, text: &str) {{
            assert_eq!(operations_snapshot!(a, text), operations_snapshot!(b, text), \"{{}} on {{text:?}}\", a.as_str());
            assert_eq!(a.count(text), b.count(text));
            assert_eq!(a.count_span_bytes(text), b.count_span_bytes(text));
        }}\n",
        include_str!("support/nested_repeat_snapshot.rs")
    );
    let fixtures = [
        (r"\A(?:a{2,3})+b", Dialect::Rust),
        (r"\A(a{2,3})+b", Dialect::Rust),
        (r"\A(?:a+?){1,2}b", Dialect::Rust),
        (r"\A(a+){2}b", Dialect::Rust),
        (r"\A(a+)+b", Dialect::Rust),
        (r"\A(?:a{2,3}+)+b", Dialect::Pcre),
        (r"\A(?:a{2,3})++b", Dialect::Pcre),
        (r"\A(?:(?>a{2,3}))+b", Dialect::Pcre),
        (r"\A(?>(?:a{2,3})+)b", Dialect::Pcre),
    ];
    for (id, (pattern, dialect)) in fixtures.iter().enumerate() {
        for reduce in [true, false] {
            let name = format!("Matcher{id}{}", if reduce { "Optimized" } else { "Raw" });
            let tokens = RegexBuilder::new(name, *pattern)
                .dialect(*dialect)
                .reduce(reduce)
                .build()
                .expect("nested repeat compiles");
            writeln!(source, "{tokens}").expect("source string");
        }
    }
    source.push_str("fn main() {\n");
    for id in 0..fixtures.len() {
        writeln!(
            source,
            "for n in 0..=16 {{
                for suffix in [\"\", \"b\", \"bb\", \"c\", \"\\u{{e9}}b\"] {{
                    let text = format!(\"{{}}{{suffix}}\", \"a\".repeat(n));
                    check(&Matcher{id}Optimized, &Matcher{id}Raw, &text);
                }}
            }}
            for text in [\"!aaaab\", \"\\u{{e9}}aaaab\", \"aaaabaaaab\"] {{
                check(&Matcher{id}Optimized, &Matcher{id}Raw, text);
            }}"
        )
        .expect("source string");
    }
    source.push_str("}\n");
    let executable = std::env::current_exe().expect("test executable");
    let deps = executable.parent().expect("dependency directory");
    let output = deps.join(format!("nested-repeat-{}", std::process::id()));
    std::fs::create_dir_all(&output).expect("generated test directory");
    let input = output.join("matcher.rs");
    let binary = output.join("matcher");
    std::fs::write(&input, source).expect("generated test source");
    let mut libraries = std::fs::read_dir(deps)
        .expect("dependencies")
        .map(|entry| entry.expect("dependency entry").path())
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("libregexity-") && name.ends_with(".rlib"))
        })
        .collect::<Vec<_>>();
    libraries.sort();
    assert!(!libraries.is_empty(), "regexity runtime library exists");
    // Cargo can retain multiple feature builds; exercise every available variant
    // rather than guess which one the test executable linked.
    for library in &libraries {
        compile_and_run(&input, &binary, deps, library);
    }
    std::fs::remove_dir_all(output).expect("remove generated test artifacts");
}

fn compile_and_run(input: &Path, binary: &Path, deps: &Path, library: &Path) {
    let compile = Command::new("rustc")
        .args(["--edition=2024", "--crate-name", "nested_repeat_control"])
        .arg(input)
        .arg("--extern")
        .arg(format!("regexity={}", library.display()))
        .arg("-L")
        .arg(format!("dependency={}", deps.display()))
        .arg("-o")
        .arg(binary)
        .output()
        .expect("compile reduce(false) control");
    assert!(
        compile.status.success(),
        "{}",
        String::from_utf8_lossy(&compile.stderr)
    );
    let run = Command::new(binary)
        .output()
        .expect("run reduce(false) control");
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
}
