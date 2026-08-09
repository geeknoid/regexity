use std::{
    env, fs,
    hint::black_box,
    io::{Read, Write},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use regexity::Regex;
use serde::Serialize;

trait BenchRegex: Sync {
    fn count_matches(&self, haystack: &str) -> usize;
}

impl<T: Regex<str> + Sync> BenchRegex for T {
    fn count_matches(&self, haystack: &str) -> usize {
        self.count(haystack)
    }
}

pub struct Entry {
    index: usize,
    expression: &'static str,
    engine: &'static str,
    url: &'static str,
    dialect: &'static str,
    strategy: &'static str,
    generated_bytes: usize,
    native: Option<&'static dyn BenchRegex>,
    native_error: Option<&'static str>,
    reference_accepts: bool,
    rust: Option<&'static dyn BenchRegex>,
    rust_error: Option<&'static str>,
}

include!(concat!(env!("OUT_DIR"), "/generated.rs"));

#[derive(Serialize)]
struct CompileRecord<'a> {
    kind: &'static str,
    index: usize,
    expression: &'a str,
    engine: &'a str,
    url: &'a str,
    dialect: &'a str,
    strategy: &'a str,
    generated_bytes: usize,
    native_status: &'static str,
    native_error: Option<&'a str>,
    reference_accepts: bool,
    rust_regexity_status: &'static str,
    rust_regexity_error: Option<&'a str>,
}

#[derive(Serialize)]
struct CaseMarker<'a> {
    kind: &'static str,
    index: usize,
    regime: Option<&'a str>,
}

#[derive(Serialize)]
struct RuntimeRecord<'a> {
    kind: &'static str,
    index: usize,
    regime: &'a str,
    implementation: &'static str,
    bytes: usize,
    iterations: usize,
    nanoseconds_per_iteration: u128,
    count: usize,
}

#[derive(Serialize)]
struct TimeoutRecord {
    kind: &'static str,
    index: usize,
    timeout_ms: u64,
}

#[derive(Serialize)]
struct FailureRecord {
    kind: &'static str,
    index: usize,
    exit_code: Option<i32>,
}

fn emit(value: &impl Serialize) {
    serde_json::to_writer(std::io::stdout().lock(), value).expect("serialize benchmark record");
    println!();
    std::io::stdout().flush().expect("flush benchmark record");
}

fn compile_report() {
    for entry in ENTRIES {
        emit(&CompileRecord {
            kind: "compile",
            index: entry.index,
            expression: entry.expression,
            engine: entry.engine,
            url: entry.url,
            dialect: entry.dialect,
            strategy: entry.strategy,
            generated_bytes: entry.generated_bytes,
            native_status: if entry.native.is_some() {
                "accepted"
            } else {
                "rejected"
            },
            native_error: entry.native_error,
            reference_accepts: entry.reference_accepts,
            rust_regexity_status: if entry.rust.is_some() {
                "accepted"
            } else if entry.reference_accepts {
                "rejected"
            } else {
                "not_applicable"
            },
            rust_regexity_error: entry.rust_error,
        });
    }
}

fn capped(text: &str, bytes: usize) -> String {
    let mut end = text.len().min(bytes);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    text[..end].to_owned()
}

fn longest_literal(expression: &str) -> String {
    expression
        .split(|character: char| !character.is_ascii_alphanumeric())
        .max_by_key(|literal| literal.len())
        .filter(|literal| literal.len() >= 2)
        .unwrap_or("match")
        .chars()
        .take(64)
        .collect()
}

fn haystacks(expression: &str) -> Vec<(&'static str, String)> {
    let literal = longest_literal(expression);
    let sparse = format!("{}{}{}", "x".repeat(4096), literal, "y".repeat(4096));
    let dense = literal.repeat((8192 / literal.len()).max(1));
    vec![
        ("empty", String::new()),
        ("pattern-text", capped(expression, 65_536)),
        (
            "ascii-prose",
            "The quick brown fox jumps over 13 lazy dogs. status=200 path=/api/v1/users\n"
                .repeat(256),
        ),
        (
            "unicode-prose",
            "Шерлок Холмс 世界 αβγ café naïve 12345 — ordinary text.\n".repeat(256),
        ),
        ("a-run-256", "a".repeat(256)),
        ("a-run-4096", "a".repeat(4096)),
        ("a-run-65536", "a".repeat(65_536)),
        ("zero-run", "0".repeat(8192)),
        ("space-run", " ".repeat(8192)),
        ("newline-run", "\n".repeat(8192)),
        ("alternating", "ab01_- ".repeat(4096)),
        ("literal-sparse", sparse),
        ("literal-dense", dense),
    ]
}

fn iterations(bytes: usize) -> usize {
    (1_048_576 / bytes.max(64)).clamp(1, 4096)
}

fn measure(iterations: usize, mut run: impl FnMut() -> usize) -> (u128, usize) {
    let mut count = black_box(run());
    let start = Instant::now();
    for _ in 0..iterations {
        count = count.wrapping_add(black_box(run()));
    }
    (
        start.elapsed().as_nanos() / iterations as u128,
        count / (iterations + 1),
    )
}

fn run_case(local: usize) {
    let entry = &ENTRIES[local];
    emit(&CaseMarker {
        kind: "case_start",
        index: entry.index,
        regime: None,
    });
    let reference = entry
        .rust
        .is_some()
        .then(|| regex::Regex::new(entry.expression).expect("reference compiled in build.rs"));

    for (name, haystack) in haystacks(entry.expression) {
        emit(&CaseMarker {
            kind: "regime_start",
            index: entry.index,
            regime: Some(name),
        });
        let runs = iterations(haystack.len());
        if let Some(regex) = entry.native {
            let (nanoseconds, count) = measure(runs, || regex.count_matches(black_box(&haystack)));
            emit(&RuntimeRecord {
                kind: "runtime",
                index: entry.index,
                regime: name,
                implementation: "regexity-native",
                bytes: haystack.len(),
                iterations: runs,
                nanoseconds_per_iteration: nanoseconds,
                count,
            });
        }
        if let Some(regex) = entry.rust {
            let (nanoseconds, count) = measure(runs, || regex.count_matches(black_box(&haystack)));
            emit(&RuntimeRecord {
                kind: "runtime",
                index: entry.index,
                regime: name,
                implementation: "regexity-rust",
                bytes: haystack.len(),
                iterations: runs,
                nanoseconds_per_iteration: nanoseconds,
                count,
            });
        }
        if let Some(regex) = &reference {
            let (nanoseconds, count) =
                measure(runs, || regex.find_iter(black_box(&haystack)).count());
            emit(&RuntimeRecord {
                kind: "runtime",
                index: entry.index,
                regime: name,
                implementation: "rust-regex",
                bytes: haystack.len(),
                iterations: runs,
                nanoseconds_per_iteration: nanoseconds,
                count,
            });
        }
    }
    emit(&CaseMarker {
        kind: "case_end",
        index: entry.index,
        regime: None,
    });
}

fn read_pipe(mut pipe: impl Read) -> String {
    let mut output = String::new();
    pipe.read_to_string(&mut output).expect("read child output");
    output
}

fn run_shard(timeout_ms: u64) {
    let executable = env::current_exe().expect("resolve expression-runner");
    for (local, entry) in ENTRIES.iter().enumerate() {
        if entry.native.is_none() && entry.rust.is_none() {
            continue;
        }
        let mut child = Command::new(&executable)
            .args(["--case", &local.to_string()])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn expression case");
        let deadline = Instant::now() + Duration::from_millis(timeout_ms);
        let (timed_out, status) = loop {
            if let Some(status) = child.try_wait().expect("poll expression case") {
                break (false, Some(status));
            }
            if Instant::now() >= deadline {
                child.kill().expect("kill timed-out expression case");
                child.wait().expect("reap timed-out expression case");
                break (true, None);
            }
            thread::sleep(Duration::from_millis(10));
        };
        let stdout = read_pipe(child.stdout.take().expect("child stdout"));
        print!("{stdout}");
        if timed_out {
            emit(&TimeoutRecord {
                kind: "timeout",
                index: entry.index,
                timeout_ms,
            });
        } else {
            let stderr = read_pipe(child.stderr.take().expect("child stderr"));
            if !stderr.is_empty() {
                eprintln!("case {} stderr:\n{stderr}", entry.index);
            }
            if status.is_some_and(|status| !status.success()) {
                emit(&FailureRecord {
                    kind: "case_failure",
                    index: entry.index,
                    exit_code: status.and_then(|status| status.code()),
                });
            }
        }
    }
}

fn value_after(args: &[String], option: &str) -> String {
    let index = args
        .iter()
        .position(|argument| argument == option)
        .unwrap_or_else(|| panic!("missing {option}"));
    args.get(index + 1)
        .unwrap_or_else(|| panic!("{option} needs a value"))
        .clone()
}

#[derive(Serialize)]
struct SeedRecord<'a> {
    pattern: &'a str,
    haystack: String,
}

/// B5's reducer bootstrap: prints the exact original pattern and the exact
/// bytes of one named runtime regime's haystack for one corpus entry, so a
/// reduction can start from precisely the pair that `results/outliers.json`
/// measured rather than a hand-reconstructed approximation of it. Reuses
/// `haystacks()`, the same regime generator `run_case` measures with, so a
/// seed can never silently diverge from what the sweep actually ran.
fn dump_seed(local: usize, regime: &str) {
    let entry = &ENTRIES[local];
    let haystack = haystacks(entry.expression)
        .into_iter()
        .find(|(name, _)| *name == regime)
        .unwrap_or_else(|| {
            let available: Vec<_> = haystacks(entry.expression)
                .into_iter()
                .map(|(name, _)| name)
                .collect();
            panic!("unknown regime {regime:?}, expected one of {available:?}")
        })
        .1;
    emit(&SeedRecord {
        pattern: entry.expression,
        haystack,
    });
}

/// B5's reducer measurement primitive: runs exactly one engine over exactly
/// one haystack file and prints its match count, so `reduce.py` can check
/// answer parity cheaply (no Callgrind) before spending a Gungraun run, and
/// wraps this same invocation with `command_gungraun`/`gungraun_measure.sh`
/// (see `crates/regexity/benches/`) to turn it into a retired-instruction
/// count. `--empty` skips the match itself -- mirroring `regime_matrix.rs`'s
/// own `--empty` baseline -- so the reducer can subtract process startup and
/// haystack/reference-regex construction from the workload's own cost.
fn measure_case(engine: &str, haystack_path: &str, empty: bool) {
    let haystack = fs::read_to_string(haystack_path).expect("read haystack file");
    let entry = ENTRIES
        .first()
        .expect("expression-runner built with EXPRESSION_BENCH_AD_HOC_PATTERN");
    let reference = entry
        .rust
        .is_some()
        .then(|| regex::Regex::new(entry.expression).expect("reference compiled in build.rs"));
    if empty {
        println!("{}", haystack.len());
        return;
    }
    let count = match engine {
        "regexity" => entry
            .native
            .unwrap_or_else(|| panic!("Regexity rejected the ad hoc pattern"))
            .count_matches(black_box(&haystack)),
        "regex" => reference
            .as_ref()
            .unwrap_or_else(|| panic!("the `regex` crate rejected the ad hoc pattern"))
            .find_iter(black_box(&haystack))
            .count(),
        other => panic!("unknown engine {other:?}, expected `regexity` or `regex`"),
    };
    println!("{count}");
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|argument| argument == "--compile-report") {
        compile_report();
    } else if args.iter().any(|argument| argument == "--shard") {
        let timeout_ms = value_after(&args, "--timeout-ms")
            .parse()
            .expect("--timeout-ms must be an integer");
        run_shard(timeout_ms);
    } else if args.iter().any(|argument| argument == "--dump-seed") {
        let local = value_after(&args, "--case")
            .parse()
            .expect("--case must be an integer");
        let regime = value_after(&args, "--regime");
        dump_seed(local, &regime);
    } else if args.iter().any(|argument| argument == "--measure") {
        let engine = value_after(&args, "--measure");
        let haystack_path = value_after(&args, "--haystack-file");
        let empty = args.iter().any(|argument| argument == "--empty");
        measure_case(&engine, &haystack_path, empty);
    } else if args.iter().any(|argument| argument == "--case") {
        let local = value_after(&args, "--case")
            .parse()
            .expect("--case must be an integer");
        run_case(local);
    } else {
        eprintln!(
            "usage: expression-runner --compile-report\n\
             \x20      | --shard --timeout-ms N\n\
             \x20      | --case N\n\
             \x20      | --dump-seed --case N --regime NAME\n\
             \x20      | --measure regexity|regex --haystack-file PATH [--empty]"
        );
        std::process::exit(2);
    }
}
