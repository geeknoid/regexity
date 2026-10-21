//! Compile and execute forced Count routes with invocation-relative anchors.

#![allow(missing_docs, reason = "native generated matcher regressions")]

use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{CountKernel, PlanBackend, RegexBuilder, RegexOperation};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Barrier;
use std::sync::atomic::{AtomicUsize, Ordering};

type Case<'a> = (&'a str, &'a [(usize, usize)]);

fn runtime_fingerprint(metadata: &str) -> u64 {
    let dependency = regex::Regex::new(
        r#"\[\s*(\d+)\s*,\s*"regexity"\s*,\s*(true|false)\s*,\s*(\d+)\s*\]"#,
    )
    .expect("Cargo dependency fingerprint syntax");
    let mut dependencies: Vec<_> = dependency
        .captures_iter(metadata)
        .map(|record| {
            (
                record[1].parse::<u64>().expect("Cargo dependency package ID"),
                record[2].parse::<bool>().expect("Cargo dependency flag"),
                record[3].parse::<u64>().expect("Cargo dependency fingerprint"),
            )
        })
        .collect();
    // Cargo can record the normal and self dev-dependency as identical edges.
    dependencies.sort_unstable();
    dependencies.dedup();
    assert_eq!(
        dependencies.len(),
        1,
        "expected one distinct runtime dependency: {dependencies:?}"
    );
    dependencies[0].2
}

#[test]
fn identical_cargo_self_dependency_edges_bind_the_same_runtime() {
    assert_eq!(
        runtime_fingerprint(
            r#"{"deps":[[17359692378444952829,"regexity",false,16110273981863936776],
                       [17359692378444952829,"regexity",false,16110273981863936776]]}"#
        ),
        16110273981863936776
    );
    assert_eq!(
        format!("{:016x}", 16110273981863936776_u64.swap_bytes()),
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

fn library(executable: &Path) -> PathBuf {
    let deps = executable.parent().expect("test executable directory");
    let test_hash = executable
        .file_stem()
        .and_then(|name| name.to_str())
        .and_then(|name| name.strip_prefix("g_anchor_count_context-"))
        .expect("Cargo test executable hash");
    let fingerprints = deps
        .parent()
        .expect("Cargo profile directory")
        .join(".fingerprint");
    let test_metadata = fingerprints
        .join(format!("regexity-{test_hash}"))
        .join("test-integration-test-g_anchor_count_context.json");
    let metadata = std::fs::read_to_string(&test_metadata)
        .unwrap_or_else(|error| panic!("read {}: {error}", test_metadata.display()));
    let hash = runtime_fingerprint(&metadata);
    // Cargo writes the dependency's u64 fingerprint as little-endian hex.
    let expected = format!("{:016x}", hash.swap_bytes());
    let mut paths = Vec::new();
    for entry in std::fs::read_dir(&fingerprints).expect("Cargo fingerprints") {
        let entry = entry.expect("Cargo fingerprint entry");
        let name = entry.file_name();
        let Some(hash) = name.to_str().and_then(|name| name.strip_prefix("regexity-")) else {
            continue;
        };
        let fingerprint = entry.path().join("lib-regexity");
        let actual = match std::fs::read_to_string(&fingerprint) {
            Ok(actual) => actual,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => panic!("read {}: {error}", fingerprint.display()),
        };
        if actual.trim() == expected {
            let path = deps.join(format!("libregexity-{hash}.rlib"));
            assert!(path.is_file(), "missing Cargo runtime: {}", path.display());
            paths.push(path);
        }
    }
    assert_eq!(
        paths.len(),
        1,
        "expected one Cargo-bound runtime for {} ({expected}): {paths:?}",
        executable.display()
    );
    paths.remove(0)
}

fn native_output_dir() -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/g-anchor-count-context");
    std::fs::create_dir_all(&root).expect("native output root");
    loop {
        let invocation = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = root.join(format!("{}-{invocation}", std::process::id()));
        match std::fs::create_dir(&dir) {
            Ok(()) => return dir,
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => panic!("create {}: {error}", dir.display()),
        }
    }
}

fn pcre_count(pattern: &str, haystack: &str) -> usize {
    let mut child = Command::new("pcre2test")
        .arg("-q")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("PCRE2 oracle must be available");
    // PCRE2's input format uses an empty line to terminate a pattern.
    let subject = if haystack.is_empty() {
        "\\=no_jit".to_owned()
    } else {
        haystack
            .replace('\\', "\\\\")
            .replace('\r', "\\r")
            .replace('\n', "\\n")
    };
    writeln!(
        child.stdin.take().expect("oracle stdin"),
        "/{pattern}/g\n{subject}\n"
    )
    .expect("write oracle input");
    let output = child.wait_with_output().expect("PCRE2 result");
    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8(output.stdout).expect("PCRE2 UTF-8");
    assert!(!stdout.contains("**"), "{stdout}");
    stdout
        .lines()
        .filter(|line| line.starts_with(" 0:"))
        .count()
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
            pcre_count(oracle_pattern, haystack),
            spans.len(),
            "{pattern:?} {haystack:?}"
        );
        source.push_str(&format!(
            "for _ in 0..2 {{
                let haystack = {haystack:?};
                assert_eq!(Forced.count(haystack), {count}, \"forced Count\");
                assert_eq!(DefaultControl.count(haystack), {count}, \"default Count\");
                assert_eq!(Forced.find_iter(haystack).map(|m| (m.start(), m.end())).collect::<Vec<_>>(), {spans:?}, \"forced spans\");
                assert_eq!(DefaultControl.find_iter(haystack).map(|m| (m.start(), m.end())).collect::<Vec<_>>(), {spans:?}, \"default spans\");
            }}\n",
            count = spans.len(),
        ));
    }
    let marker = dir.to_str().expect("UTF-8 native output directory");
    source.push_str(&format!("println!(\"{{}}\", {marker:?});\n}}\n"));
    let executable = std::env::current_exe().expect("test executable");
    let runtime = library(&executable);
    let deps = std::env::var_os("REGEXITY_NATIVE_DEPS").map_or_else(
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
    std::fs::write(&input, source).expect("generated source");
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
    std::fs::remove_dir_all(dir).expect("remove native output");
}

#[test]
fn concurrent_same_backend_native_matchers_are_isolated() {
    let first = native_output_dir();
    let second = native_output_dir();
    assert_ne!(first, second, "concurrent invocations must not share outputs");
    let ready = Barrier::new(2);
    std::thread::scope(|scope| {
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
    // PCRE2's ANY newline mode supplies Java's terminators for these subjects.
    native_with_dialect(
        r"\G[a-z]+\Z",
        Dialect::Java,
        r"(*UTF)(*ANY)\G[a-z]+\Z",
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
        r"(*UTF)(*ANY)\G[a-z\r]+\Z",
        backend,
        &[("abc\r\n", &[(0, 3)]), ("abc\r", &[(0, 4)])],
    );
}
