//! Compile and execute forced Count routes with invocation-relative anchors.

#![allow(missing_docs, reason = "native generated matcher regressions")]

use std::env;
use std::fmt::Write as _;
use std::fs;
use std::io::ErrorKind;
use std::thread;

use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{CountKernel, PlanBackend, RegexBuilder, RegexOperation};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Barrier;
use std::sync::atomic::{AtomicUsize, Ordering};

type Case<'a> = (&'a str, &'a [(usize, usize)]);

#[path = "../../support/native_runtime.rs"]
mod native_runtime;

use native_runtime::{library, runtime_fingerprint};

#[test]
fn identical_cargo_self_dependency_edges_bind_the_same_runtime() {
    assert_eq!(
        runtime_fingerprint(
            r#"{"deps":[[17359692378444952829,"regexity",false,16110273981863936776],
                       [17359692378444952829,"regexity",false,16110273981863936776]]}"#
        ),
        16_110_273_981_863_936_776
    );
    assert_eq!(
        format!("{:016x}", 16_110_273_981_863_936_776_u64.swap_bytes()),
        "08c337a3d43093df"
    );
}

#[test]
#[should_panic(expected = "expected one distinct runtime dependency")]
fn differing_cargo_runtime_fingerprints_are_not_silently_selected() {
    runtime_fingerprint(r#"{"deps":[[1,"regexity",false,2],[1,"regexity",false,3]]}"#);
}

#[test]
#[should_panic(expected = "expected one distinct runtime dependency")]
fn differing_cargo_package_ids_are_not_deduplicated() {
    runtime_fingerprint(r#"{"deps":[[1,"regexity",false,2],[3,"regexity",false,2]]}"#);
}

#[test]
#[should_panic(expected = "expected one distinct runtime dependency")]
fn missing_cargo_runtime_dependency_is_not_a_fallback() {
    runtime_fingerprint(r#"{"deps":[[1,"regexity_macros",false,2]]}"#);
}

#[expect(
    clippy::panic,
    reason = "a missing or invalid test witness must fail explicitly"
)]
fn native_output_dir() -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/g-anchor-count-context");
    fs::create_dir_all(&root).expect("native output root");
    loop {
        let invocation = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = root.join(format!("{}-{invocation}", std::process::id()));
        match fs::create_dir(&dir) {
            Ok(()) => return dir,
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
            Err(error) => panic!("create {}: {error}", dir.display()),
        }
    }
}

#[test]
fn renamed_test_targets_select_their_linked_runtime_not_stale_variants() {
    let dir = native_output_dir();
    let deps = dir.join("deps");
    let fingerprints = dir.join(".fingerprint");
    fs::create_dir(&deps).expect("fixture dependencies");
    for (hash, fingerprint) in [("a_stale", 3_u64), ("z_selected", 2)] {
        let folder = fingerprints.join(format!("regexity-{hash}"));
        fs::create_dir_all(&folder).expect("fixture fingerprint directory");
        fs::write(
            folder.join("lib-regexity"),
            format!("{:016x}", fingerprint.swap_bytes()),
        )
        .expect("fixture runtime fingerprint");
        fs::write(deps.join(format!("libregexity-{hash}.rlib")), []).expect("fixture runtime file");
    }
    for target in ["count_anchors", "semantics_atomicity"] {
        let folder = fingerprints.join(format!("regexity-{target}"));
        fs::create_dir(&folder).expect("fixture test fingerprint directory");
        fs::write(
            folder.join(format!("test-integration-test-{target}.json")),
            r#"{"deps":[[1,"regexity",false,2]]}"#,
        )
        .expect("fixture test dependency");
        assert_eq!(
            library(&deps.join(format!("{target}-{target}"))),
            deps.join("libregexity-z_selected.rlib")
        );
    }
    fs::remove_dir_all(dir).expect("remove runtime selection fixture");
}

fn pcre_spans(pattern: &str, haystack: &str) -> Vec<(usize, usize)> {
    let reference = pcre2::bytes::Regex::new(pattern).expect("PCRE2 reference syntax");
    reference
        .find_iter(haystack.as_bytes())
        .map(|matched| {
            let matched = matched.expect("PCRE2 reference match");
            (matched.start(), matched.end())
        })
        .collect()
}

fn native(pattern: &str, backend: PlanBackend, cases: &[Case<'_>]) {
    native_with_dialect(pattern, Dialect::Pcre, pattern, backend, cases);
}

fn native_with_dialect(
    pattern: &str,
    dialect: Dialect,
    oracle_pattern: &str,
    backend: PlanBackend,
    cases: &[Case<'_>],
) {
    let dir = native_output_dir();
    native_in_directory(pattern, dialect, oracle_pattern, backend, cases, &dir);
}

fn native_in_directory(
    pattern: &str,
    dialect: Dialect,
    oracle_pattern: &str,
    backend: PlanBackend,
    cases: &[Case<'_>],
    dir: &Path,
) {
    let (forced, facts) = RegexBuilder::new("Forced", pattern)
        .dialect(dialect)
        .force_operation_backend(RegexOperation::Count, backend)
        .build_reporting()
        .expect("forced route is admitted");
    assert_eq!(facts.operations.count().plan.backend, backend, "{pattern}");
    let default = RegexBuilder::new("DefaultControl", pattern)
        .dialect(dialect)
        .build()
        .expect("default control compiles");
    let mut source = format!("use regexity::Regex;\n{forced}\n{default}\nfn main() {{\n");
    for &(haystack, spans) in cases {
        assert_eq!(
            pcre_spans(oracle_pattern, haystack),
            spans,
            "{pattern:?} {haystack:?}"
        );
        write!(source,
            "for _ in 0..2 {{
                let haystack = {haystack:?};
                assert_eq!(Forced.count(haystack), {count}, \"forced Count\");
                assert_eq!(DefaultControl.count(haystack), {count}, \"default Count\");
                assert_eq!(Forced.find_iter(haystack).map(|m| (m.start(), m.end())).collect::<Vec<_>>(), {spans:?}, \"forced spans\");
                assert_eq!(DefaultControl.find_iter(haystack).map(|m| (m.start(), m.end())).collect::<Vec<_>>(), {spans:?}, \"default spans\");
            }}\n",
            count = spans.len(),
        ).expect("writing to a String cannot fail");
    }
    let marker = dir.to_str().expect("UTF-8 native output directory");
    write!(source, "println!(\"{{}}\", {marker:?});\n}}\n")
        .expect("writing to a String cannot fail");
    let executable = env::current_exe().expect("test executable");
    let runtime = library(&executable);
    let deps = env::var_os("REGEXITY_NATIVE_DEPS").map_or_else(
        || {
            executable
                .parent()
                .expect("test executable directory")
                .to_path_buf()
        },
        PathBuf::from,
    );
    let input = dir.join("matcher.rs");
    let binary = dir.join("matcher");
    fs::write(&input, source).expect("generated source");
    let compile = Command::new("rustc")
        .args(["--edition=2024", "-C", "target-cpu=x86-64-v3"])
        .arg(&input)
        .arg("--extern")
        .arg(format!("regexity={}", runtime.display()))
        .arg("-L")
        .arg(format!("dependency={}", deps.display()))
        .arg("-o")
        .arg(&binary)
        .output()
        .expect("compile generated Rust");
    assert!(
        compile.status.success(),
        "{pattern:?}: {}",
        String::from_utf8_lossy(&compile.stderr)
    );
    let run = Command::new(&binary)
        .output()
        .expect("run generated matcher");
    assert!(
        run.status.success(),
        "{pattern:?}: {}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(
        run.stdout,
        format!("{marker}\n").as_bytes(),
        "{pattern:?}: executed another invocation's generated matcher"
    );
    fs::remove_dir_all(dir).expect("remove native output");
}

#[test]
fn concurrent_same_backend_native_matchers_are_isolated() {
    let first = native_output_dir();
    let second = native_output_dir();
    assert_ne!(
        first, second,
        "concurrent invocations must not share outputs"
    );
    let ready = Barrier::new(2);
    thread::scope(|scope| {
        for (dir, pattern, spans) in [
            (&first, r"\G[a-z]+\z", &[][..]),
            (&second, r"\G[a-z]+\Z", &[(0, 3)][..]),
        ] {
            let ready = &ready;
            scope.spawn(move || {
                ready.wait();
                native_in_directory(
                    pattern,
                    Dialect::Pcre,
                    pattern,
                    PlanBackend::CountKernel(CountKernel::Reverse),
                    &[("abc\n", spans), ("!abc\n", &[])],
                    dir,
                );
            });
        }
    });
}

#[test]
fn record_count_keeps_origin_across_failed_candidates() {
    native(
        r"ab.*\Gcd|ef.*gh",
        PlanBackend::CountKernel(CountKernel::Record),
        &[
            ("abZZcd", &[]),
            ("", &[]),
            ("abZZcd efXXgh", &[(7, 13)]),
            ("efgh\nefgh", &[(0, 4), (5, 9)]),
        ],
    );
    native(
        r"ab(?<=\Gab).*cd|ef.*gh",
        PlanBackend::CountKernel(CountKernel::Record),
        &[
            ("!!abcd", &[]),
            ("abcd\nabcd", &[(0, 4)]),
            ("abcdefXXgh", &[(0, 4), (4, 10)]),
        ],
    );
}

#[test]
fn prefix_record_verifier_keeps_origin_across_candidate_retries() {
    native(
        r"abc\G.*|efg.*",
        PlanBackend::CountKernel(CountKernel::Record),
        &[
            ("abc", &[]),
            ("abc efg", &[(4, 7)]),
            ("efg\nefg", &[(0, 3), (4, 7)]),
        ],
    );
}

#[test]
fn boundary_literal_verifier_keeps_origin_across_candidate_retries() {
    native(
        r"\b(?:ab\G[a-z]+|ef[a-z]+)\b",
        PlanBackend::CountKernel(CountKernel::Literal),
        &[("abxx efgh", &[(5, 9)]), ("abxx", &[])],
    );
    native(
        r"\b(?:ab(?<=\Gab)[a-z]+|ef[a-z]+)\b",
        PlanBackend::CountKernel(CountKernel::Literal),
        &[("abxx abyy", &[(0, 4)]), ("abxx efyy", &[(0, 4), (5, 9)])],
    );
}

#[test]
fn reverse_count_seeds_forward_origin_for_end_and_end_z() {
    for pattern in [r"\G[a-z]+\z", r"\G[a-z]+\Z"] {
        native(
            pattern,
            PlanBackend::CountKernel(CountKernel::Reverse),
            &[("abc", &[(0, 3)]), ("!abc", &[]), ("abc!", &[]), ("", &[])],
        );
    }
    native(
        r"\G[a-z]+\Z",
        PlanBackend::CountKernel(CountKernel::Reverse),
        &[
            ("abc\n", &[(0, 3)]),
            ("!abc\n", &[]),
            ("abc\r\n", &[]),
            ("abc\n\n", &[]),
            ("\n", &[]),
        ],
    );
    native(
        r"\G[a-z\r]+\Z",
        PlanBackend::CountKernel(CountKernel::Reverse),
        &[("abc\r\n", &[(0, 4)]), ("!abc\r\n", &[])],
    );
}

#[test]
fn nested_g_and_changing_origins_keep_count_memos_separate() {
    for pattern in [r"(?=\G[a-z])[a-z]", r"(?:a\G|b)", r"\G[a-z]"] {
        let cases: &[Case<'_>] = if pattern == r"(?:a\G|b)" {
            &[("abbb", &[(1, 2), (2, 3), (3, 4)]), ("aaa", &[])]
        } else {
            &[("abc!", &[(0, 1), (1, 2), (2, 3)]), ("!abc", &[])]
        };
        native(pattern, PlanBackend::Cps, cases);
    }
}

#[test]
fn reverse_count_checks_dialect_terminal_positions_without_truncation() {
    let backend = PlanBackend::CountKernel(CountKernel::Reverse);
    native(r"\G[a-z]+\z", backend, &[("abc\n", &[]), ("abc\r\n", &[])]);
    native(
        r"\G[a-z]+\z\Z",
        backend,
        &[("abc\n", &[]), ("abc", &[(0, 3)])],
    );
    native_with_dialect(
        r"\G[\x{00e9}]+\Z",
        Dialect::Pcre,
        r"(*UTF)\G[\x{00e9}]+\Z",
        backend,
        &[("\u{00e9}\u{00e9}\n", &[(0, 4)]), ("!\u{00e9}\n", &[])],
    );
    native_with_dialect(
        r"\G[a-z]+\Z",
        Dialect::DotNet,
        r"\G[a-z]+\Z",
        backend,
        &[("abc\n", &[(0, 3)]), ("abc\r\n", &[]), ("abc\r", &[])],
    );
    // ANY supplies Java's terminators; the guard excludes the middle of CRLF.
    native_with_dialect(
        r"\G[a-z]+\Z",
        Dialect::Java,
        r"(*UTF)(*ANY)\G[a-z]+(?!(?<=\r)\n)\Z",
        backend,
        &[
            ("abc\n", &[(0, 3)]),
            ("abc\r", &[(0, 3)]),
            ("abc\r\n", &[(0, 3)]),
            ("abc\u{0085}", &[(0, 3)]),
            ("abc\u{2028}", &[(0, 3)]),
            ("abc\u{2029}", &[(0, 3)]),
            ("!abc\r\n", &[]),
            ("abc\n\n", &[]),
            ("abc\r\n\n", &[]),
        ],
    );
    native_with_dialect(
        r"\G[a-z\r]+\Z",
        Dialect::Java,
        r"(*UTF)(*ANY)\G[a-z\r]+(?!(?<=\r)\n)\Z",
        backend,
        &[("abc\r\n", &[(0, 3)]), ("abc\r", &[(0, 4)])],
    );
}
