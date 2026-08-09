#![allow(
    dead_code,
    reason = "generated shards retain the shared interface even when no matcher is admitted"
)]

use std::{
    env,
    io::Read,
    process::{Command, Stdio},
    sync::OnceLock,
    thread,
    time::{Duration, Instant},
};

#[path = "haystacks.rs"]
mod inputs;
pub(super) use inputs::haystacks;

pub(super) const CASE_IDS: [&str; 13] = [
    "empty",
    "pattern_text",
    "ascii_prose",
    "unicode_prose",
    "a_run_256",
    "a_run_4096",
    "a_run_65536",
    "zero_run",
    "space_run",
    "newline_run",
    "alternating",
    "literal_sparse",
    "literal_dense",
];

pub(super) struct Compilation {
    pub(super) status: &'static str,
    pub(super) error: Option<&'static str>,
}

pub(super) struct Entry {
    pub(super) local: usize,
    pub(super) index: usize,
    pub(super) id: &'static str,
    pub(super) pattern: &'static str,
    pub(super) engine: &'static str,
    pub(super) url: &'static str,
    pub(super) dialect: &'static str,
    pub(super) native: Option<fn(&str) -> usize>,
    pub(super) rust: Option<fn(&str) -> usize>,
    pub(super) native_compilation: Compilation,
    pub(super) rust_compilation: Compilation,
    pub(super) reference_error: Option<&'static str>,
    pub(super) inputs: OnceLock<Vec<(&'static str, String)>>,
    pub(super) reference: OnceLock<Option<regex::Regex>>,
}

impl Entry {
    pub(super) fn haystacks(&self) -> &[(&'static str, String)] {
        self.inputs.get_or_init(|| haystacks(self.pattern))
    }

    fn reference(&self) -> Option<&regex::Regex> {
        self.reference
            .get_or_init(|| {
                if self.reference_error.is_some() {
                    None
                } else {
                    Some(regex::Regex::new(self.pattern).expect("compile accepted Rust reference"))
                }
            })
            .as_ref()
    }

    #[expect(
        clippy::panic,
        reason = "invalid benchmark selectors must fail explicitly"
    )]
    fn count(&self, implementation: &str, text: &str) -> usize {
        match implementation {
            "native" => self.native.expect("accepted native matcher")(text),
            "rust" => self.rust.expect("accepted Rust matcher")(text),
            "reference" => self
                .reference()
                .expect("accepted reference")
                .find_iter(text)
                .count(),
            other => panic!("unknown expression benchmark implementation: {other}"),
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Input {
    pub(super) text: &'static str,
    pub(super) reference: Option<&'static regex::Regex>,
    pub(super) expected: usize,
}

pub(super) fn probe(command: &mut Command, timeout: Duration) -> Result<String, String> {
    let mut child = command
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|error| error.to_string())?;
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let mut output = String::new();
                child
                    .stdout
                    .take()
                    .expect("piped probe stdout")
                    .read_to_string(&mut output)
                    .map_err(|error| error.to_string())?;
                return if status.success() {
                    Ok(output)
                } else {
                    Err(format!("probe exited {status}"))
                };
            }
            Ok(None) if started.elapsed() >= timeout => {
                child.kill().map_err(|error| error.to_string())?;
                child.wait().map_err(|error| error.to_string())?;
                return Err(format!(
                    "count probe timed out after {} ms",
                    timeout.as_millis()
                ));
            }
            Ok(None) => thread::sleep(Duration::from_millis(10)),
            Err(error) => {
                child.kill().expect("terminate failed probe");
                child.wait().expect("reap failed probe");
                return Err(error.to_string());
            }
        }
    }
}

#[expect(
    clippy::panic,
    reason = "invalid configuration and failed probes must abort measurement"
)]
pub(super) fn setup(entry: &'static Entry, implementation: &str, regime: usize) -> Input {
    let timeout = env::var("REGEXITY_EXPRESSION_PROBE_TIMEOUT_MS").map_or_else(
        |error| match error {
            env::VarError::NotPresent => 10_000,
            env::VarError::NotUnicode(_) => {
                panic!("REGEXITY_EXPRESSION_PROBE_TIMEOUT_MS must be UTF-8")
            }
        },
        |value| {
            value
                .parse::<u64>()
                .expect("REGEXITY_EXPRESSION_PROBE_TIMEOUT_MS must be an integer")
        },
    );
    assert!(timeout > 0, "expression probe timeout must be positive");
    let mut command = Command::new(env::current_exe().expect("locate expression benchmark binary"));
    command.args([
        "--expression-probe",
        &entry.local.to_string(),
        implementation,
        &regime.to_string(),
    ]);
    let answer = probe(&mut command, Duration::from_millis(timeout)).unwrap_or_else(|error| {
        panic!(
            "expression {} (index {}), {implementation}, {}: {error}",
            entry.id, entry.index, CASE_IDS[regime]
        )
    });
    let probed = answer
        .trim()
        .parse::<usize>()
        .expect("expression probe returned a count");
    let text = &entry.haystacks()[regime].1;
    // Warm process-local search caches after the bounded probe.
    let actual = entry.count(implementation, text);
    assert_eq!(
        actual, probed,
        "count changed during setup: {}, {}",
        entry.id, CASE_IDS[regime]
    );
    let input = Input {
        text,
        reference: entry.reference(),
        expected: actual,
    };
    if implementation == "rust"
        || (implementation == "native"
            && entry.dialect == "rust"
            && entry.reference_error.is_none())
    {
        let expected = input
            .reference
            .expect("Rust matcher has reference")
            .find_iter(input.text)
            .count();
        assert_eq!(
            actual, expected,
            "Rust count parity: {}, {}",
            entry.id, CASE_IDS[regime]
        );
    }
    input
}

fn compilation(compilation: &Compilation) -> serde_json::Value {
    serde_json::json!({
        "status": compilation.status, "error": compilation.error,
    })
}

pub(super) fn print_inventory(group: &str, entries: &[Entry]) {
    let rows = entries
        .iter()
        .map(|entry| {
            serde_json::json!({
                "index": entry.index, "id": entry.id, "expression": entry.pattern,
                "engine": entry.engine, "url": entry.url, "dialect": entry.dialect,
                "native": compilation(&entry.native_compilation),
                "rust": compilation(&entry.rust_compilation),
                "reference": {
                    "status": if entry.reference_error.is_some() { "not-compiled" } else { "accepted" },
                    "error": entry.reference_error,
                },
            })
        })
        .collect::<Vec<_>>();
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::json!({
            "group": group, "expressions": rows, "regimes": CASE_IDS,
        }))
        .expect("serialize expression inventory")
    );
}

pub(super) fn handle_command(group: &str, entries: &[Entry]) -> bool {
    let args = env::args().skip(1).collect::<Vec<_>>();
    match args.first().map(String::as_str) {
        Some("--expression-probe") => {
            assert_eq!(
                args.len(),
                4,
                "usage: --expression-probe LOCAL IMPLEMENTATION REGIME"
            );
            let local = args[1].parse::<usize>().expect("expression index");
            let regime = args[3].parse::<usize>().expect("regime index");
            let entry = &entries[local];
            println!("{}", entry.count(&args[2], &entry.haystacks()[regime].1));
            true
        }

        Some("--expression-inventory") => {
            assert_eq!(args.len(), 1, "usage: --expression-inventory");
            print_inventory(group, entries);
            true
        }
        _ => {
            if args
                .first()
                .is_none_or(|argument| argument != "--gungraun-run")
            {
                let mut compiler_panicked = false;
                for entry in entries {
                    for (name, status) in [
                        ("native", &entry.native_compilation),
                        ("rust", &entry.rust_compilation),
                    ] {
                        compiler_panicked |= status.status == "compiler-panic";
                        if let Some(error) = status.error {
                            eprintln!("{group}: {} {name} {}: {error}", entry.id, status.status);
                        }
                    }
                    if entry.native.is_none()
                        && entry.rust.is_none()
                        && entry.reference_error.is_some()
                    {
                        eprintln!(
                            "{group}: {} has no accepted runtime implementation",
                            entry.id
                        );
                    }
                }
                assert!(
                    !compiler_panicked,
                    "{group}: compiler panic prevents measurement"
                );
            }
            false
        }
    }
}
