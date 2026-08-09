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
    fn is_match_search(&self, haystack: &str) -> usize;
    fn find_search(&self, haystack: &str) -> usize;
    fn captures_search(&self, haystack: &str) -> usize;
    fn count_matches(&self, haystack: &str) -> usize;
    fn find_answer(&self, haystack: &str) -> String;
    fn captures_answer(&self, haystack: &str) -> String;
}

impl<T: Regex<str> + Sync> BenchRegex for T {
    fn is_match_search(&self, haystack: &str) -> usize {
        usize::from(self.is_match(haystack))
    }

    fn find_search(&self, haystack: &str) -> usize {
        self.find(haystack)
            .map_or(0, |matched| span_summary(matched.start(), matched.end()))
    }

    fn captures_search(&self, haystack: &str) -> usize {
        self.captures(haystack).map_or(0, |captures| {
            captures.iter().fold(1_usize, |summary, matched| {
                summary.wrapping_mul(1_000_003).wrapping_add(
                    matched.map_or(0, |matched| span_summary(matched.start(), matched.end())),
                )
            })
        })
    }

    fn count_matches(&self, haystack: &str) -> usize {
        self.count(haystack)
    }

    fn find_answer(&self, haystack: &str) -> String {
        format!(
            "{:?}",
            self.find(haystack)
                .map(|matched| (matched.start(), matched.end()))
        )
    }

    fn captures_answer(&self, haystack: &str) -> String {
        format!(
            "{:?}",
            self.captures(haystack).map(|captures| {
                captures
                    .iter()
                    .map(|matched| matched.map(|matched| (matched.start(), matched.end())))
                    .collect::<Vec<_>>()
            })
        )
    }
}

fn span_summary(start: usize, end: usize) -> usize {
    start
        .wrapping_add(1)
        .wrapping_mul(65_537)
        .wrapping_add(end.wrapping_add(1))
}

#[derive(Clone, Copy)]
enum MeasureOperation {
    IsMatch,
    Find,
    Captures,
    Count,
}

impl MeasureOperation {
    fn parse(value: &str) -> Self {
        match value {
            "is-match" => Self::IsMatch,
            "find" => Self::Find,
            "captures" => Self::Captures,
            "count" => Self::Count,
            other => panic!(
                "unknown operation {other:?}, expected `is-match`, `find`, `captures`, or `count`"
            ),
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::IsMatch => "is-match",
            Self::Find => "find",
            Self::Captures => "captures",
            Self::Count => "count",
        }
    }

    fn regexity(self, regex: &dyn BenchRegex, haystack: &str) -> usize {
        match self {
            Self::IsMatch => regex.is_match_search(haystack),
            Self::Find => regex.find_search(haystack),
            Self::Captures => regex.captures_search(haystack),
            Self::Count => regex.count_matches(haystack),
        }
    }

    fn reference(self, regex: &regex::Regex, haystack: &str) -> usize {
        match self {
            Self::IsMatch => usize::from(regex.is_match(haystack)),
            Self::Find => regex
                .find(haystack)
                .map_or(0, |matched| span_summary(matched.start(), matched.end())),
            Self::Captures => regex.captures(haystack).map_or(0, |captures| {
                captures.iter().fold(1_usize, |summary, matched| {
                    summary.wrapping_mul(1_000_003).wrapping_add(
                        matched.map_or(0, |matched| span_summary(matched.start(), matched.end())),
                    )
                })
            }),
            Self::Count => regex.find_iter(haystack).count(),
        }
    }

    fn regexity_answer(self, regex: &dyn BenchRegex, haystack: &str) -> String {
        match self {
            Self::IsMatch => (regex.is_match_search(haystack) != 0).to_string(),
            Self::Find => regex.find_answer(haystack),
            Self::Captures => regex.captures_answer(haystack),
            Self::Count => regex.count_matches(haystack).to_string(),
        }
    }

    fn reference_answer(self, regex: &regex::Regex, haystack: &str) -> String {
        match self {
            Self::IsMatch => regex.is_match(haystack).to_string(),
            Self::Find => format!(
                "{:?}",
                regex
                    .find(haystack)
                    .map(|matched| (matched.start(), matched.end()))
            ),
            Self::Captures => format!(
                "{:?}",
                regex.captures(haystack).map(|captures| {
                    captures
                        .iter()
                        .map(|matched| matched.map(|matched| (matched.start(), matched.end())))
                        .collect::<Vec<_>>()
                })
            ),
            Self::Count => regex.find_iter(haystack).count().to_string(),
        }
    }
}

pub struct Entry {
    index: usize,
    expression: &'static str,
    engine: &'static str,
    url: &'static str,
    dialect: &'static str,
    strategy: &'static str,
    count_plan: &'static str,
    operation_portfolios: &'static str,
    generated_bytes: usize,
    native: Option<&'static dyn BenchRegex>,
    native_error: Option<&'static str>,
    reference_accepts: bool,
    rust_strategy: &'static str,
    rust_count_plan: &'static str,
    rust_operation_portfolios: &'static str,
    rust: Option<&'static dyn BenchRegex>,
    rust_error: Option<&'static str>,
}

pub struct ForcedEntry {
    index: usize,
    local: usize,
    operation: &'static str,
    backend: &'static str,
    selected: bool,
    regex: &'static dyn BenchRegex,
    source_bytes: usize,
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
    count_plan: &'a str,
    operation_portfolios: &'a str,
    generated_bytes: usize,
    native_status: &'static str,
    native_error: Option<&'a str>,
    reference_accepts: bool,
    rust_regexity_status: &'static str,
    rust_regexity_error: Option<&'a str>,
    rust_strategy: &'a str,
    rust_count_plan: &'a str,
    rust_operation_portfolios: &'a str,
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
            count_plan: entry.count_plan,
            operation_portfolios: entry.operation_portfolios,
            generated_bytes: entry.generated_bytes,
            native_status: if entry.native.is_some() {
                "accepted"
            } else if entry.native_error == Some("native dialect not measured in Rust-only sweep") {
                "skipped"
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
            rust_strategy: entry.rust_strategy,
            rust_count_plan: entry.rust_count_plan,
            rust_operation_portfolios: entry.rust_operation_portfolios,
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

const DEFAULT_MEASUREMENT_BUDGET: Duration = Duration::from_millis(50);

fn measurement_budget() -> Option<Duration> {
    match env::var("EXPRESSION_BENCH_MEASUREMENT_BUDGET_MS") {
        Ok(value) => match value.parse::<u64>() {
            Ok(0) => None,
            Ok(milliseconds) => Some(Duration::from_millis(milliseconds)),
            Err(error) => panic!("EXPRESSION_BENCH_MEASUREMENT_BUDGET_MS is invalid: {error}"),
        },
        Err(env::VarError::NotPresent) => Some(DEFAULT_MEASUREMENT_BUDGET),
        Err(error) => panic!("cannot read EXPRESSION_BENCH_MEASUREMENT_BUDGET_MS: {error}"),
    }
}

fn planned_iterations(max_iterations: usize, warmup: Duration, budget: Option<Duration>) -> usize {
    let Some(budget) = budget else {
        return max_iterations;
    };
    if warmup.is_zero() {
        return max_iterations;
    }
    let affordable = budget.as_nanos() / warmup.as_nanos();
    usize::try_from(affordable)
        .unwrap_or(usize::MAX)
        .clamp(1, max_iterations)
}

fn measure(
    max_iterations: usize,
    budget: Option<Duration>,
    mut run: impl FnMut() -> usize,
) -> (u128, usize, usize) {
    let warmup_start = Instant::now();
    let count = black_box(run());
    let warmup = warmup_start.elapsed();
    let iterations = planned_iterations(max_iterations, warmup, budget);
    let start = Instant::now();
    for _ in 0..iterations {
        black_box(run());
    }
    (
        start.elapsed().as_nanos() / iterations as u128,
        count,
        iterations,
    )
}

fn run_case(local: usize) {
    let entry = &ENTRIES[local];
    let budget = measurement_budget();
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
            let (nanoseconds, count, iterations) =
                measure(runs, budget, || regex.count_matches(black_box(&haystack)));
            emit(&RuntimeRecord {
                kind: "runtime",
                index: entry.index,
                regime: name,
                implementation: "regexity-native",
                bytes: haystack.len(),
                iterations,
                nanoseconds_per_iteration: nanoseconds,
                count,
            });
        }
        if let Some(regex) = entry.rust {
            let (nanoseconds, count, iterations) =
                measure(runs, budget, || regex.count_matches(black_box(&haystack)));
            emit(&RuntimeRecord {
                kind: "runtime",
                index: entry.index,
                regime: name,
                implementation: "regexity-rust",
                bytes: haystack.len(),
                iterations,
                nanoseconds_per_iteration: nanoseconds,
                count,
            });
        }
        if let Some(regex) = &reference {
            let (nanoseconds, count, iterations) = measure(runs, budget, || {
                regex.find_iter(black_box(&haystack)).count()
            });
            emit(&RuntimeRecord {
                kind: "runtime",
                index: entry.index,
                regime: name,
                implementation: "rust-regex",
                bytes: haystack.len(),
                iterations,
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
    let executable = env::args_os()
        .next()
        .expect("expression-runner has an argv[0]");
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
fn measure_case(
    engine: &str,
    operation: MeasureOperation,
    local: usize,
    haystack: &str,
    empty: bool,
    answer: bool,
    forced: Option<usize>,
) {
    let entry = ENTRIES
        .get(local)
        .unwrap_or_else(|| panic!("expression-runner has no local case {local}"));
    let reference = entry
        .rust
        .is_some()
        .then(|| regex::Regex::new(entry.expression).expect("reference compiled in build.rs"));
    if empty {
        println!();
        return;
    }
    if answer {
        let answer = match engine {
            "regexity" => operation.regexity_answer(
                forced.map_or_else(
                    || {
                        entry
                            .rust
                            .unwrap_or_else(|| panic!("Regexity rejected the Rust-dialect pattern"))
                    },
                    |forced| {
                        FORCED_ENTRIES
                            .get(forced)
                            .unwrap_or_else(|| panic!("no forced entry {forced}"))
                            .regex
                    },
                ),
                haystack,
            ),
            "regex" => operation.reference_answer(
                reference
                    .as_ref()
                    .unwrap_or_else(|| panic!("the `regex` crate rejected the pattern")),
                haystack,
            ),
            other => panic!("unknown engine {other:?}, expected `regexity` or `regex`"),
        };
        println!("{answer}");
        return;
    }
    let result = match engine {
        "regexity" => operation.regexity(
            forced.map_or_else(
                || {
                    entry
                        .rust
                        .unwrap_or_else(|| panic!("Regexity rejected the Rust-dialect pattern"))
                },
                |forced| {
                    FORCED_ENTRIES
                        .get(forced)
                        .unwrap_or_else(|| panic!("no forced entry {forced}"))
                        .regex
                },
            ),
            black_box(haystack),
        ),
        "regex" => operation.reference(
            reference
                .as_ref()
                .unwrap_or_else(|| panic!("the `regex` crate rejected the pattern")),
            black_box(haystack),
        ),
        other => panic!("unknown engine {other:?}, expected `regexity` or `regex`"),
    };
    println!("{result}");
}

#[cfg(test)]
mod tests {
    use super::{DEFAULT_MEASUREMENT_BUDGET, planned_iterations};
    use std::time::Duration;

    #[test]
    fn constant_cost_family_keeps_the_requested_geometric_schedule() {
        let requested = [4096, 256, 16];
        let actual = requested.map(|limit| {
            planned_iterations(
                limit,
                Duration::from_micros(10),
                Some(DEFAULT_MEASUREMENT_BUDGET),
            )
        });
        assert_eq!(actual, requested);
    }

    #[test]
    fn linear_cost_family_hands_off_at_each_geometric_size() {
        let requested = [4096, 256, 16];
        let warmups = [10, 160, 2_560].map(Duration::from_micros);
        let actual = std::array::from_fn(|index| {
            planned_iterations(
                requested[index],
                warmups[index],
                Some(DEFAULT_MEASUREMENT_BUDGET),
            )
        });
        assert_eq!(actual, [4096, 256, 16]);
    }

    #[test]
    fn quadratic_cost_family_is_bounded_at_each_geometric_size() {
        let requested = [4096, 256, 16];
        let warmups = [10, 2_560, 655_360].map(Duration::from_micros);
        let actual = std::array::from_fn(|index| {
            planned_iterations(
                requested[index],
                warmups[index],
                Some(DEFAULT_MEASUREMENT_BUDGET),
            )
        });
        assert_eq!(actual, [4096, 19, 1]);
    }

    #[test]
    fn measurement_iterations_never_drop_below_one() {
        assert_eq!(
            planned_iterations(
                4096,
                DEFAULT_MEASUREMENT_BUDGET.saturating_mul(2),
                Some(DEFAULT_MEASUREMENT_BUDGET),
            ),
            1
        );
    }

    #[test]
    fn disabled_measurement_budget_preserves_the_requested_iterations() {
        assert_eq!(
            planned_iterations(4096, Duration::from_secs(60), None),
            4096
        );
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|argument| argument == "--list-forced") {
        println!("forced\tindex\tlocal\toperation\tbackend\tselected\tsource_bytes");
        for (forced, entry) in FORCED_ENTRIES.iter().enumerate() {
            println!(
                "{forced}\t{}\t{}\t{}\t{}\t{}\t{}",
                entry.index,
                entry.local,
                entry.operation,
                entry.backend,
                entry.selected,
                entry.source_bytes
            );
        }
    } else if args.iter().any(|argument| argument == "--compile-report") {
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
        let operation = args
            .iter()
            .any(|argument| argument == "--operation")
            .then(|| MeasureOperation::parse(&value_after(&args, "--operation")))
            .unwrap_or(MeasureOperation::Count);
        let local = args
            .iter()
            .any(|argument| argument == "--case")
            .then(|| {
                value_after(&args, "--case")
                    .parse()
                    .expect("--case must be an integer")
            })
            .unwrap_or(0);
        let haystack = if args.iter().any(|argument| argument == "--haystack-file") {
            fs::read_to_string(value_after(&args, "--haystack-file")).expect("read haystack file")
        } else {
            let regime = value_after(&args, "--regime");
            let entry = ENTRIES
                .get(local)
                .unwrap_or_else(|| panic!("expression-runner has no local case {local}"));
            haystacks(entry.expression)
                .into_iter()
                .find_map(|(name, haystack)| (name == regime).then_some(haystack))
                .unwrap_or_else(|| panic!("unknown regime {regime:?}"))
        };
        let empty = if args.iter().any(|argument| argument == "--mode") {
            match value_after(&args, "--mode").as_str() {
                "run" => false,
                "empty" => true,
                other => panic!("unknown measurement mode {other:?}, expected run|empty"),
            }
        } else {
            args.iter().any(|argument| argument == "--empty")
        };
        let answer = args.iter().any(|argument| argument == "--answer");
        let forced: Option<usize> = args.iter().any(|argument| argument == "--forced").then(|| {
            value_after(&args, "--forced")
                .parse()
                .expect("--forced must be an integer")
        });
        if let Some(forced) = forced {
            let forced_entry = FORCED_ENTRIES
                .get(forced)
                .unwrap_or_else(|| panic!("no forced entry {forced}"));
            assert_eq!(
                forced_entry.local, local,
                "forced entry {forced} belongs to local case {}, not {local}",
                forced_entry.local
            );
            assert_eq!(
                forced_entry.operation,
                operation.name(),
                "forced entry {forced} belongs to operation {}, not {}",
                forced_entry.operation,
                operation.name()
            );
        }
        measure_case(&engine, operation, local, &haystack, empty, answer, forced);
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
             \x20      | --list-forced\n\
             \x20      | --measure regexity|regex --operation is-match|find|captures|count \
                            (--haystack-file PATH | --case N --regime NAME) \
                            [--forced N] [--answer] [--mode run|empty]"
        );
        std::process::exit(2);
    }
}
