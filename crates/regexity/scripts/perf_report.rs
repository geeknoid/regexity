#!/usr/bin/env -S cargo +nightly -Zscript
---
[package]
edition = "2024"
---

//! Run the customer-facing criterion benchmark and rebuild `docs/PERF.md`.
//!
//! The report covers whole jobs a caller would actually ask for — validating an
//! address, extracting fields from a log line, routing a request — each with a
//! `regex`-crate arm doing the identical work. It deliberately does *not* cover
//! the feature-level suite: those numbers exist to attribute an optimisation,
//! not to be published, and reporting them alongside customer scenarios invites
//! reading a microbenchmark as a general claim.
//!
//! The scenario list is read from the benchmark binary (`--list-scenarios`)
//! rather than restated here, so this script cannot drift out of step with the
//! suite it reports on.
//!
//! A single-file cargo script in the spirit of microsoft/oxidizer's `multitude`
//! perf report: it shells out to `cargo bench` and parses criterion's median
//! timings, so it stays dependency-free.
//!
//! Wall-clock numbers are only trustworthy on an idle machine — a loaded host
//! moves even the `regex` control arms by more than 100%. Run this on a quiet
//! machine; use `benches/icount_baseline.sh` to judge a code change.
//!
//! Usage (from the crate root, `crates/regexity`):
//!   scripts/perf_report.rs                          full run (50 samples, 2s)
//!   scripts/perf_report.rs --fast                   quick (10 samples, 1s)
//!   scripts/perf_report.rs --samples 80 --measurement-time 3
//!   scripts/perf_report.rs --stdout                 also print the report

use std::env::{args, consts};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, exit};

/// One scenario as reported by the benchmark binary.
struct Scenario {
    group: String,
    name: String,
    size: String,
    about: String,
}

/// Below this median time the matcher is effectively constant-time; its ratio
/// versus a scanning engine is not a like-for-like comparison.
const RESOLUTION_NS: f64 = 10.0;

struct Args {
    samples: u32,
    measurement_time: u32,
    warm_up_time: u32,
    stdout: bool,
}

fn parse_args() -> Args {
    let mut a = Args { samples: 50, measurement_time: 2, warm_up_time: 1, stdout: false };
    let mut it = args().skip(1);
    while let Some(arg) = it.next() {
        let mut val = |flag: &str| -> u32 {
            it.next().and_then(|s| s.parse().ok()).unwrap_or_else(|| {
                eprintln!("{flag} needs a number");
                exit(2);
            })
        };
        match arg.as_str() {
            "--" => {}
            "--fast" => { a.samples = 10; a.measurement_time = 1; }
            "--samples" => a.samples = val("--samples"),
            "--measurement-time" => a.measurement_time = val("--measurement-time"),
            "--warm-up-time" => a.warm_up_time = val("--warm-up-time"),
            "--stdout" => a.stdout = true,
            "-h" | "--help" => {
                eprintln!("perf_report: --fast | --samples N | --measurement-time S | --warm-up-time S | --stdout");
                exit(0);
            }
            other => { eprintln!("unknown arg {other}"); exit(2); }
        }
    }
    a
}

fn crate_root() -> PathBuf {
    // CARGO_MANIFEST_DIR is the script's directory: crates/regexity/scripts.
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

fn run_bench(root: &Path, args: &Args) -> Result<String, String> {
    eprintln!(
        "==> cargo bench --bench customer ({} samples, {}s measurement)…",
        args.samples, args.measurement_time
    );
    let out = Command::new("cargo")
        .current_dir(root)
        .args(["bench", "--bench", "customer", "--"])
        .arg("--sample-size").arg(args.samples.to_string())
        .arg("--measurement-time").arg(args.measurement_time.to_string())
        .arg("--warm-up-time").arg(args.warm_up_time.to_string())
        .output()
        .map_err(|e| format!("failed to run cargo bench: {e}"))?;
    if !out.status.success() {
        return Err(format!("cargo bench failed:\n{}", String::from_utf8_lossy(&out.stderr)));
    }
    Ok(format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
}

/// Ask the benchmark binary for its scenario registry.
///
/// Deriving the report's structure from the suite is the whole point: the
/// previous version of this script kept its own copy of every case name, which
/// had to be updated by hand and silently reported nothing when it was not.
fn list_scenarios(root: &Path) -> Result<Vec<Scenario>, String> {
    let out = Command::new("cargo")
        .current_dir(root)
        .args(["bench", "--bench", "customer", "--", "--list-scenarios"])
        .output()
        .map_err(|e| format!("failed to list scenarios: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "listing scenarios failed:\n{}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut scenarios = Vec::new();
    for line in text.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() == 4 {
            scenarios.push(Scenario {
                group: f[0].to_owned(),
                name: f[1].to_owned(),
                size: f[2].to_owned(),
                about: f[3].to_owned(),
            });
        }
    }
    if scenarios.is_empty() {
        return Err("the benchmark reported no scenarios".into());
    }
    Ok(scenarios)
}

fn unit_ns(u: &str) -> Option<f64> {
    Some(match u { "ps" => 1e-3, "ns" => 1.0, "µs" | "us" => 1e3, "ms" => 1e6, "s" => 1e9, _ => return None })
}

/// Parse criterion `time:   [low <u> median <u> high <u>]` -> median ns.
fn parse_time(line: &str) -> Option<f64> {
    let rest = &line[line.find("time:")? + 5..];
    let inside = &rest[rest.find('[')? + 1..rest.find(']')?];
    let t: Vec<&str> = inside.split_whitespace().collect();
    if t.len() != 6 { return None; }
    Some(t[2].parse::<f64>().ok()? * unit_ns(t[3])?)
}

/// Map of `customer/<kind>/<name>` -> median ns.
fn parse_criterion(text: &str) -> Vec<(String, f64)> {
    let mut out = Vec::new();
    let mut pending: Option<String> = None;
    for line in text.lines() {
        let id = |s: &str| s.starts_with("customer/") && !s.contains(' ');
        if let Some(t) = line.find("time:") {
            let head = line[..t].trim();
            let name = if id(head) { Some(head.to_string()) } else { pending.take() };
            if let (Some(n), Some(ns)) = (name, parse_time(line)) { out.push((n, ns)); }
        } else if id(line.trim()) {
            pending = Some(line.trim().to_string());
        }
    }
    out
}

fn lookup(crit: &[(String, f64)], key: &str) -> Option<f64> {
    crit.iter().find(|(k, _)| k == key).map(|(_, v)| *v)
}

fn fmt_time(ns: f64) -> String {
    if ns < 1e3 { format!("{ns:.0} ns") } else if ns < 1e6 { format!("{:.2} µs", ns / 1e3) } else { format!("{:.2} ms", ns / 1e6) }
}



fn machine() -> String {
    let cpu = fs::read_to_string("/proc/cpuinfo").ok()
        .and_then(|s| s.lines().find(|l| l.starts_with("model name")).and_then(|l| l.split(':').nth(1)).map(|v| v.trim().to_string()))
        .unwrap_or_else(|| "unknown CPU".into());
    let rustc = Command::new("rustc").arg("--version").output().ok()
        .and_then(|o| String::from_utf8(o.stdout).ok()).map(|s| s.trim().to_string()).unwrap_or_default();
    format!("{cpu} · {rustc} · {} ({})", consts::OS, consts::ARCH)
}

fn build_report(crit: &[(String, f64)], scenarios: &[Scenario], args: &Args) -> String {
    let mut out = String::new();
    out.push_str("# Regexity Performance Report\n\n");
    out.push_str("Generated by `scripts/perf_report.rs` (`cargo bench --bench customer`).\n\n");
    out.push_str(
        "Each scenario is a whole job a caller would actually ask for. `regexity` compiles \
its matcher at build time, with no runtime engine; the [`regex`](https://docs.rs/regex) crate \
arm does the *identical* work on the *identical* input, with its own compilation done once, \
outside the timing loop.\n\n",
    );
    out.push_str(
        "Both short and long inputs are measured. A validator called on a 20-byte string is a \
per-call-overhead measurement and is much closer to what most callers do than a throughput \
number taken over a novel.\n\n",
    );
    out.push_str("- **Metric:** criterion median wall-clock time. **Speedup:** regex ÷ regexity (>1 ⇒ regexity faster).\n");
    let _ = writeln!(out, "- **Environment:** {}.", machine());
    let _ = writeln!(
        out,
        "- **Sampling:** {} samples, {}s measurement, {}s warm-up.\n",
        args.samples, args.measurement_time, args.warm_up_time
    );

    let mut speedups = Vec::new();
    let mut const_ct = 0;
    let mut groups: Vec<&str> = Vec::new();
    for s in scenarios {
        if !groups.contains(&s.group.as_str()) {
            groups.push(&s.group);
        }
    }

    for group in groups {
        let _ = writeln!(out, "## {group}\n");
        out.push_str("| Scenario | Input | regexity | regex | Speedup |\n|---|---|---:|---:|---:|\n");
        for s in scenarios.iter().filter(|s| s.group == group) {
            let ours = lookup(crit, &format!("customer/regexity/{}", s.name));
            let theirs = lookup(crit, &format!("customer/regex-crate/{}", s.name));
            let (Some(o), Some(t)) = (ours, theirs) else {
                let _ = writeln!(out, "| {} | {} | — | — | — |", s.about, s.size);
                continue;
            };
            let speed = if o < RESOLUTION_NS {
                const_ct += 1;
                "**\u{226b}1000\u{d7}** \u{2020}".to_owned()
            } else {
                let r = t / o;
                speedups.push((s.about.clone(), r));
                if r >= 1.0 {
                    format!("**{r:.2}\u{d7}**")
                } else {
                    format!("{r:.2}\u{d7}")
                }
            };
            let shown = if o < RESOLUTION_NS {
                format!("<{RESOLUTION_NS:.0} ns")
            } else {
                fmt_time(o)
            };
            let _ = writeln!(
                out,
                "| {} | {} | {} | {} | {} |",
                s.about,
                s.size,
                shown,
                fmt_time(t),
                speed
            );
        }
        out.push('\n');
    }

    // A geometric mean over a set spanning several orders of magnitude is a
    // number that describes no scenario in the set, and averaging it with the
    // rest hides both the wins and the losses. So the summary reports the
    // *distribution* instead: a median, which no single outlier can move, and
    // the two extremes named, so the worst case is stated rather than diluted.
    let mut sorted: Vec<f64> = speedups.iter().map(|&(_, r)| r).collect();
    sorted.sort_by(f64::total_cmp);
    let median = if sorted.is_empty() {
        0.0
    } else {
        let m = sorted.len() / 2;
        if sorted.len() % 2 == 0 {
            (sorted[m - 1] + sorted[m]) / 2.0
        } else {
            sorted[m]
        }
    };
    let wins = sorted.iter().filter(|s| **s >= 1.0).count();
    let extreme = |best: bool| {
        speedups
            .iter()
            .reduce(|a, b| if (b.1 > a.1) == best { b } else { a })
    };

    out.push_str("## Summary\n\n");
    let _ = writeln!(
        out,
        "- **regexity faster or equal:** {wins} of {} measurable scenarios",
        sorted.len()
    );
    let _ = writeln!(out, "- **Median speedup:** {median:.2}\u{d7}");
    if let (Some((worst, wr)), Some((best, br))) = (extreme(false), extreme(true)) {
        let _ = writeln!(out, "- **Best:** {br:.2}\u{d7} ({best})");
        let _ = writeln!(out, "- **Worst:** {wr:.2}\u{d7} ({worst})");
    }
    if const_ct > 0 {
        let _ = writeln!(
            out,
            "- **Constant-time (\u{2020}):** {const_ct} below the {RESOLUTION_NS:.0} ns timer \
resolution, excluded from the summary"
        );
    }
    out.push_str(
        "\n> Read the median and the extremes together, not a single average: the scenarios span \
several orders of magnitude, and any one number over that spread describes none of them.\n\
>\n\
> Wall-clock numbers are only meaningful from a quiet machine, and every figure here is a \
median with no tail reported. To judge a code change, use `benches/icount_baseline.sh`, whose \
instruction counts are load-independent. Regenerate this file with `scripts/perf_report.rs`.\n",
    );
    out
}

fn run() -> Result<(), String> {
    let args = parse_args();
    let root = crate_root();
    let scenarios = list_scenarios(&root)?;
    let log = run_bench(&root, &args)?;
    let crit = parse_criterion(&log);
    let report = build_report(&crit, &scenarios, &args);
    let docs = root.join("docs");
    fs::create_dir_all(&docs).map_err(|e| e.to_string())?;
    let out = docs.join("PERF.md");
    fs::write(&out, &report).map_err(|e| e.to_string())?;
    if args.stdout { print!("{report}"); }
    eprintln!("Wrote {}", out.display());
    Ok(())
}

fn main() -> ExitCode {
    match run() { Ok(()) => ExitCode::SUCCESS, Err(e) => { eprintln!("error: {e}"); ExitCode::FAILURE } }
}
