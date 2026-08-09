#!/usr/bin/env -S rust-script --toolchain 1.95.0
//! Run the complete wall-clock benchmark suite and rebuild `docs/PERF.md`.
//!
//! ```cargo
//! [package]
//! edition = "2024"
//! rust-version = "1.95"
//! ```
//!
//! There is one benchmark suite here, and it produces one report. The suite
//! (`benches/performance.rs`) contains every end-to-end and curated corpus
//! workload in one metabench target. Every entry has the same
//! `Scenario` shape and a `regex`-crate arm doing identical work on identical
//! input. This script runs that one benchmark target and reports all results.
//!
//! The scenario list is read from the benchmark binary's Criterion callback
//! rather than restated here, so this script cannot drift out of step with the
//! suite it reports on. Every workload is compiled into one benchmark binary.
//!
//! This dependency-free Rust script runs `cargo bench` and reads Criterion's
//! median timings.
//!
//! Wall-clock numbers are only trustworthy on an idle machine — a loaded host
//! moves even the `regex` control arms by more than 100%. Run this on a quiet
//! machine; use the same target's `--gungraun` engine to judge instruction cost.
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

const BENCH_RUSTFLAGS: &str = "-C target-cpu=native";

#[path = "../benches/benchmark_case.rs"]
#[allow(
    dead_code,
    reason = "the report uses case names but not benchmark input caches"
)]
mod benchmark_case;

/// One scenario as reported by the benchmark binary.
struct Scenario {
    group: String,
    name: String,
    size: String,
    about: String,
    /// `"n/a"` (not a curated corpus case), `"supported"`, or
    /// `"unsupported: <reason>"`.
    pcre2: String,
    /// Same shape as `pcre2`, for RE2.
    re2: String,
}

impl Scenario {
    fn arm_supported(status: &str) -> bool {
        status == "supported"
    }
}

/// Below this median time the matcher is beneath the report's comparison floor.
const RESOLUTION_NS: f64 = 10.0;

struct Args {
    samples: u32,
    measurement_time: u32,
    warm_up_time: u32,
    stdout: bool,
    fast: bool,
}

fn parse_args() -> Args {
    let mut a = Args {
        samples: 50,
        measurement_time: 2,
        warm_up_time: 1,
        stdout: false,
        fast: false,
    };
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
            "--fast" => {
                a.samples = 10;
                a.measurement_time = 1;
                a.fast = true;
            }
            "--samples" => a.samples = val("--samples"),
            "--measurement-time" => a.measurement_time = val("--measurement-time"),
            "--warm-up-time" => a.warm_up_time = val("--warm-up-time"),
            "--stdout" => a.stdout = true,
            "-h" | "--help" => {
                eprintln!(
                    "perf_report: --fast | --samples N | --measurement-time S | --warm-up-time S | --stdout"
                );
                exit(0);
            }
            other => {
                eprintln!("unknown arg {other}");
                exit(2);
            }
        }
    }
    a
}

fn crate_root() -> PathBuf {
    // CARGO_MANIFEST_DIR is the script's directory: crates/regexity/scripts.
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

fn run_bench(root: &Path, args: &Args) -> Result<String, String> {
    eprintln!(
        "==> cargo bench --bench performance ({} samples, {}s measurement)…",
        args.samples, args.measurement_time
    );
    let out = Command::new("cargo")
        .current_dir(root)
        .args([
            "bench",
            "--features",
            "bench-re2",
            "--bench",
            "performance",
            "--",
            "--criterion",
            "--no-output",
            "--show-engine-output",
            "--",
        ])
        .arg("--sample-size")
        .arg(args.samples.to_string())
        .arg("--measurement-time")
        .arg(args.measurement_time.to_string())
        .arg("--warm-up-time")
        .arg(args.warm_up_time.to_string())
        .env("RUSTFLAGS", BENCH_RUSTFLAGS)
        .output()
        .map_err(|e| format!("failed to run cargo bench: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "cargo bench failed:\n{}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    ))
}

/// Ask the benchmark binary for its scenario registry.
///
/// Deriving the report's structure from the suite is the whole point: keeping
/// a second copy of every case name here would drift, silently, the moment
/// either registry the suite chains together (customer or corpus) changed.
fn list_scenarios(root: &Path) -> Result<Vec<Scenario>, String> {
    let out = Command::new("cargo")
        .current_dir(root)
        .args([
            "bench",
            "--features",
            "bench-re2",
            "--bench",
            "performance",
            "--",
            "--criterion",
            "--no-output",
            "--show-engine-output",
        ])
        .env("REGEXITY_LIST_SCENARIOS", "1")
        .env("RUSTFLAGS", BENCH_RUSTFLAGS)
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
        if f.len() == 6 {
            scenarios.push(Scenario {
                group: f[0].to_owned(),
                name: f[1].to_owned(),
                size: f[2].to_owned(),
                about: f[3].to_owned(),
                pcre2: f[4].to_owned(),
                re2: f[5].to_owned(),
            });
        }
    }
    if scenarios.is_empty() {
        return Err("the benchmark reported no scenarios".into());
    }
    Ok(scenarios)
}

fn unit_ns(u: &str) -> Option<f64> {
    Some(match u {
        "ps" => 1e-3,
        "ns" => 1.0,
        "µs" | "us" => 1e3,
        "ms" => 1e6,
        "s" => 1e9,
        _ => return None,
    })
}

/// Parse criterion `time:   [low <u> median <u> high <u>]` -> median ns.
fn parse_time(line: &str) -> Option<f64> {
    let rest = &line[line.find("time:")? + 5..];
    let inside = &rest[rest.find('[')? + 1..rest.find(']')?];
    let t: Vec<&str> = inside.split_whitespace().collect();
    if t.len() != 6 {
        return None;
    }
    Some(t[2].parse::<f64>().ok()? * unit_ns(t[3])?)
}

/// Map of `performance/<kind>/<name>` -> median ns.
fn parse_criterion(text: &str, scenarios: &[Scenario]) -> Vec<(String, f64)> {
    let mut out = Vec::new();
    let mut pending: Option<String> = None;
    for line in text.lines() {
        let id = |s: &str| s.starts_with("performance/") && !s.contains(' ');
        if let Some(t) = line.find("time:") {
            let head = line[..t].trim();
            let name = if id(head) {
                Some(head.to_string())
            } else {
                pending.take()
            };
            if let (Some(n), Some(ns)) = (name, parse_time(line)) {
                let mut parts = n.split('/');
                let group = parts.next();
                let engine = parts.next();
                let case = parts.next();
                let normalized = match (group, engine, case) {
                    (Some("performance"), Some(engine), Some(case))
                        if (engine == "workload" || engine == "pcre2" || engine == "re2")
                            && case != "binary"
                            && !case.starts_with("scenarios_") =>
                    {
                        let (case, competitive) = case
                            .strip_suffix("_competitive")
                            .map_or((case, false), |case| (case, true));
                        let engine = if engine == "workload" {
                            if competitive {
                                "regex-crate"
                            } else {
                                "regexity"
                            }
                        } else {
                            engine
                        };
                        if case == "png_signature_64k" {
                            format!("performance/{engine}/bytes/png-signature")
                        } else {
                            scenarios
                                .iter()
                                .find(|scenario| benchmark_case::name(&scenario.name) == case)
                                .map_or_else(
                                    || n.clone(),
                                    |scenario| format!("performance/{engine}/{}", scenario.name),
                                )
                        }
                    }
                    (Some("performance"), Some(engine), Some("binary")) => {
                        format!("performance/{engine}/bytes/png-signature")
                    }
                    (Some("performance"), Some(engine), Some(case))
                        if case.starts_with("scenarios_") =>
                    {
                        let index = case["scenarios_".len()..].parse::<usize>().ok();
                        index.and_then(|index| scenarios.get(index)).map_or_else(
                            || n.clone(),
                            |scenario| format!("performance/{engine}/{}", scenario.name),
                        )
                    }
                    _ => n,
                };
                out.push((normalized, ns));
            }
        } else if id(line.trim()) {
            pending = Some(line.trim().to_string());
        }
    }
    out
}

fn lookup(crit: &[(String, f64)], key: &str) -> Option<f64> {
    crit.iter().find(|(k, _)| k == key).map(|(_, v)| *v)
}

fn validate_measurements(crit: &[(String, f64)], scenarios: &[Scenario]) -> Result<(), String> {
    for scenario in scenarios {
        for engine in ["regexity", "regex-crate"] {
            let key = format!("performance/{engine}/{}", scenario.name);
            if lookup(crit, &key).is_none() {
                return Err(format!("the benchmark produced no measurement for {key}"));
            }
        }
        for (engine, status) in [("pcre2", &scenario.pcre2), ("re2", &scenario.re2)] {
            if !Scenario::arm_supported(status) {
                continue;
            }
            let key = format!("performance/{engine}/{}", scenario.name);
            if lookup(crit, &key).is_none() {
                return Err(format!("the benchmark produced no measurement for {key}"));
            }
        }
    }
    Ok(())
}

fn fmt_time(ns: f64) -> String {
    if ns < 1e3 {
        format!("{ns:.0} ns")
    } else if ns < 1e6 {
        format!("{:.2} µs", ns / 1e3)
    } else if ns < 1e9 {
        format!("{:.2} ms", ns / 1e6)
    } else {
        format!("{:.2} s", ns / 1e9)
    }
}

fn machine() -> String {
    let cpu = fs::read_to_string("/proc/cpuinfo")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("model name"))
                .and_then(|l| l.split(':').nth(1))
                .map(|v| v.trim().to_string())
        })
        .unwrap_or_else(|| "unknown CPU".into());
    let rustc = Command::new("rustc")
        .arg("--version")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .unwrap_or_default();
    format!("{cpu} · {rustc} · {} ({})", consts::OS, consts::ARCH)
}

/// Reads the pinned version of `package` from the workspace's `Cargo.lock`.
fn cargo_lock_version(root: &Path, package: &str) -> Option<String> {
    // `root` is `crates/regexity`; the workspace root (and its `Cargo.lock`)
    // is two levels up.
    let lock_path = root.parent()?.parent()?.join("Cargo.lock");
    let lock = fs::read_to_string(lock_path).ok()?;
    let mut lines = lock.lines();
    while let Some(line) = lines.next() {
        if line.trim() != format!("name = \"{package}\"") {
            continue;
        }
        for next in lines.by_ref() {
            let trimmed = next.trim();
            if let Some(v) = trimmed.strip_prefix("version = \"") {
                return v.strip_suffix('"').map(str::to_owned);
            }
            if trimmed.is_empty() {
                break;
            }
        }
    }
    None
}

/// The system RE2 C++ library's version, best-effort: `pkg-config`'s
/// `Version:` field if the `.pc` file is installed, else the first
/// `libre2-*` Debian/Ubuntu package version `dpkg-query` reports, else a
/// plain statement that the version could not be determined.
fn re2_library_version() -> String {
    if let Some(v) = Command::new("pkg-config")
        .args(["--modversion", "re2"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
    {
        return v;
    }
    if let Some(v) = Command::new("dpkg-query")
        .args(["-W", "-f=${Version}\n", "libre2-*"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .and_then(|s| s.lines().next().map(str::to_owned))
        .filter(|s| !s.is_empty())
    {
        return v;
    }
    "unknown (consult your package manager for the installed libre2-dev version)".to_owned()
}

/// A short description of the versions of PCRE2 and RE2 this run compared
/// against, for `PERF.md`'s reproducibility.
fn engine_versions(root: &Path) -> String {
    let pcre2_crate = cargo_lock_version(root, "pcre2").unwrap_or_else(|| "unknown".to_owned());
    let pcre2_sys = cargo_lock_version(root, "pcre2-sys").unwrap_or_else(|| "unknown".to_owned());
    format!(
        "PCRE2: `pcre2` crate {pcre2_crate} (`pcre2-sys` {pcre2_sys}), vendored PCRE2 C source \
built statically with JIT (`PCRE2_SYS_STATIC=1`; see `.cargo/config.toml`), so the PCRE2 *library* \
version tracks whatever `pcre2-sys` {pcre2_sys} vendors, not any system package. \
RE2: system library {re2} via a hand-rolled FFI shim (`benches/corpus/re2_shim/`); \
no maintained lightweight Rust binding exists (see `benches/corpus/PROVENANCE.md`).",
        re2 = re2_library_version()
    )
}

fn write_summary(out: &mut String, title: &str, speedups: &[(String, f64)], excluded: usize) {
    let mut sorted = speedups.iter().map(|(_, ratio)| *ratio).collect::<Vec<_>>();
    sorted.sort_by(f64::total_cmp);
    let median = if sorted.is_empty() {
        0.0
    } else {
        let middle = sorted.len() / 2;
        if sorted.len() % 2 == 0 {
            (sorted[middle - 1] + sorted[middle]) / 2.0
        } else {
            sorted[middle]
        }
    };
    let wins = sorted.iter().filter(|ratio| **ratio >= 1.0).count();
    let extreme = |best: bool| {
        speedups.iter().reduce(|left, right| {
            if (right.1 > left.1) == best {
                right
            } else {
                left
            }
        })
    };

    let _ = writeln!(out, "### {title}\n");
    let _ = writeln!(
        out,
        "- **regexity faster or equal:** {wins} of {} measurable scenarios",
        sorted.len()
    );
    let _ = writeln!(out, "- **Median speedup:** {median:.2}\u{d7}");
    if let (Some((worst, worst_ratio)), Some((best, best_ratio))) = (extreme(false), extreme(true))
    {
        let _ = writeln!(out, "- **Best:** {best_ratio:.2}\u{d7} ({best})");
        let _ = writeln!(out, "- **Worst:** {worst_ratio:.2}\u{d7} ({worst})");
    }
    if excluded > 0 {
        let _ = writeln!(
            out,
            "- **Excluded from ratios:** {excluded} below the reporting floor"
        );
    }
    out.push('\n');
}

/// Records `reason` in `footnotes` (deduplicated) and returns its 1-based
/// marker, so cases sharing identical wording (e.g. the two Russian
/// word-boundary cases) share one footnote instead of repeating it.
fn footnote_for(footnotes: &mut Vec<String>, reason: &str) -> usize {
    if let Some(pos) = footnotes.iter().position(|r| r == reason) {
        return pos + 1;
    }
    footnotes.push(reason.to_owned());
    footnotes.len()
}

/// Builds the `## Comparison engines: PCRE2 and RE2` section: one table per
/// curated corpus group (customer-suite groups have no comparison
/// arms and are skipped), an unsupported-case footnote list with the exact
/// recorded reasons, engine versions, and PCRE2/RE2-specific wins/losses.
fn write_comparison_section(crit: &[(String, f64)], scenarios: &[Scenario], root: &Path) -> String {
    let mut out = String::new();
    out.push_str("## Comparison engines: PCRE2 and RE2\n\n");
    out.push_str(
        "Scope: curated corpus's own cases only (B1). The hand-written \
`customer_suite.rs` scenarios in the tables above have no PCRE2/RE2 arm and are not repeated \
here. **Speedup:** engine ÷ regexity (>1 ⇒ regexity faster). Compilation cost is excluded from \
every timed closure, exactly as for the `regex` crate above.\n\n",
    );
    let _ = writeln!(out, "{}\n", engine_versions(root));

    let mut pcre2_speedups = Vec::new();
    let mut re2_speedups = Vec::new();
    let mut pcre2_excluded = 0;
    let mut re2_excluded = 0;
    let mut footnotes = Vec::new();

    let mut groups: Vec<&str> = Vec::new();
    for s in scenarios.iter().filter(|s| s.pcre2 != "n/a") {
        if !groups.contains(&s.group.as_str()) {
            groups.push(&s.group);
        }
    }

    /// Renders one engine's `(shown time, speedup cell)` pair for a single
    /// scenario row, recording the speedup ratio or the unsupported reason's
    /// footnote as a side effect.
    #[allow(clippy::too_many_arguments)]
    fn engine_cell(
        crit: &[(String, f64)],
        ours: Option<f64>,
        status: &str,
        engine: &str,
        name: &str,
        about: &str,
        speedups: &mut Vec<(String, f64)>,
        excluded: &mut usize,
        footnotes: &mut Vec<String>,
    ) -> (String, String) {
        if let Some(reason) = status.strip_prefix("unsupported: ") {
            let marker = footnote_for(footnotes, reason);
            return (format!("unsupported[^{marker}]"), "—".to_owned());
        }
        let (Some(o), Some(t)) = (ours, lookup(crit, &format!("performance/{engine}/{name}")))
        else {
            return ("—".to_owned(), "—".to_owned());
        };
        if o < RESOLUTION_NS {
            *excluded += 1;
            return (fmt_time(t), "\u{2014} \u{2020}".to_owned());
        }
        let r = t / o;
        speedups.push((about.to_owned(), r));
        let ratio = if r >= 1.0 {
            format!("**{r:.2}\u{d7}**")
        } else {
            format!("{r:.2}\u{d7}")
        };
        (fmt_time(t), ratio)
    }

    for group in groups {
        let _ = writeln!(out, "### {group}\n");
        out.push_str(
            "| Scenario | Input | regexity | PCRE2 | Speedup | RE2 | Speedup |\n\
             |---|---|---:|---:|---:|---:|---:|\n",
        );
        for s in scenarios.iter().filter(|s| s.group == group) {
            let ours = lookup(crit, &format!("performance/regexity/{}", s.name));

            let (pcre2_time, pcre2_speed) = engine_cell(
                crit,
                ours,
                &s.pcre2,
                "pcre2",
                &s.name,
                &s.about,
                &mut pcre2_speedups,
                &mut pcre2_excluded,
                &mut footnotes,
            );
            let (re2_time, re2_speed) = engine_cell(
                crit,
                ours,
                &s.re2,
                "re2",
                &s.name,
                &s.about,
                &mut re2_speedups,
                &mut re2_excluded,
                &mut footnotes,
            );

            let ours_shown = ours.map_or_else(|| "—".to_owned(), fmt_time);
            let _ = writeln!(
                out,
                "| {} | {} | {ours_shown} | {pcre2_time} | {pcre2_speed} | {re2_time} | {re2_speed} |",
                s.about, s.size,
            );
        }
        out.push('\n');
    }

    if !footnotes.is_empty() {
        out.push_str(
            "Unsupported cases, with the exact recorded reason (a compile-time \
rejection or a genuine semantic gap versus the recorded answer -- never a changed pattern, \
flags, haystack, or silently omitted case):\n\n",
        );
        for (index, reason) in footnotes.iter().enumerate() {
            let _ = writeln!(out, "[^{}]: {reason}", index + 1);
        }
        out.push('\n');
    }

    write_summary(
        &mut out,
        "PCRE2 (curated corpus)",
        &pcre2_speedups,
        pcre2_excluded,
    );
    write_summary(
        &mut out,
        "RE2 (curated corpus)",
        &re2_speedups,
        re2_excluded,
    );
    out
}

fn build_report(
    crit: &[(String, f64)],
    scenarios: &[Scenario],
    args: &Args,
    root: &Path,
) -> String {
    let mut out = String::new();
    out.push_str("# Regexity Performance Report\n\n");
    out.push_str(
        "Generated by `scripts/perf_report.rs` from the unified metabench target \
(`benches/performance.rs`) using `--criterion`. Every scenario is measured by the same process and estimator, with \
both engines compiled once outside the timing loop and verified to agree before timing.\n\n",
    );
    out.push_str(
        "Each scenario is a whole job a caller would actually ask for. `regexity` compiles \
its matcher at build time, with no runtime engine; the [`regex`](https://docs.rs/regex) crate \
arm does the *identical* work on the *identical* input, with its own compilation done once, \
outside the timing loop.\n\n",
    );
    out.push_str(
        "Haystack sizes span per-call-overhead validators a few bytes long up to complete \
multi-megabyte source corpora; a number taken over one size cannot stand in for the rest.\n\n",
    );
    out.push_str("- **Metric:** median wall-clock time (Criterion). **Speedup:** regex ÷ regexity (>1 ⇒ regexity faster).\n");
    let _ = writeln!(out, "- **Environment:** {}.", machine());
    let _ = writeln!(out, "- **Compiler flags:** `{BENCH_RUSTFLAGS}`.");
    let _ = writeln!(
        out,
        "- **Sampling:** {} Criterion samples, {}s measurement, {}s warm-up{}.\n",
        args.samples,
        args.measurement_time,
        args.warm_up_time,
        if args.fast {
            " (fast/validation settings, not a publishable run)"
        } else {
            ""
        }
    );

    let mut speedups = Vec::new();
    let mut excluded = 0;
    let mut groups: Vec<&str> = Vec::new();
    for s in scenarios {
        if !groups.contains(&s.group.as_str()) {
            groups.push(&s.group);
        }
    }

    for group in groups {
        let _ = writeln!(out, "## {group}\n");
        out.push_str(
            "| Scenario | Input | regexity | regex | Speedup |\n|---|---|---:|---:|---:|\n",
        );
        for s in scenarios.iter().filter(|s| s.group == group) {
            let ours = lookup(crit, &format!("performance/regexity/{}", s.name));
            let theirs = lookup(crit, &format!("performance/regex-crate/{}", s.name));
            let (Some(o), Some(t)) = (ours, theirs) else {
                let _ = writeln!(out, "| {} | {} | — | — | — |", s.about, s.size);
                continue;
            };
            let speed = if o < RESOLUTION_NS {
                excluded += 1;
                "\u{2014} \u{2020}".to_owned()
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

    out.push_str(&write_comparison_section(crit, scenarios, root));

    out.push_str("## Summary\n\n");
    write_summary(&mut out, "All scenarios", &speedups, excluded);
    out.push_str(
        "> Read each median and its extremes together: the scenarios span \
several orders of magnitude, and any one number over that spread describes none of them.\n>\n",
    );
    let _ = writeln!(
        out,
        "> \u{2020} Ratios below the {RESOLUTION_NS:.0} ns reporting floor are omitted rather \
than presented as stable comparisons.\n>"
    );
    out.push_str(
        "> Wall-clock numbers are only meaningful from a quiet machine, and every figure here is a \
median with no tail reported. The checked-in instruction-count gates remain the \
load-independent way to judge a code change. Regenerate this file with `scripts/perf_report.rs`.\n",
    );
    out
}

fn run() -> Result<(), String> {
    let args = parse_args();
    let root = crate_root();
    let scenarios = list_scenarios(&root)?;
    let log = run_bench(&root, &args)?;
    let crit = parse_criterion(&log, &scenarios);
    validate_measurements(&crit, &scenarios)?;
    let report = build_report(&crit, &scenarios, &args, &root);
    let docs = root.join("docs");
    fs::create_dir_all(&docs).map_err(|e| e.to_string())?;
    let out = docs.join("PERF.md");
    fs::write(&out, &report).map_err(|e| e.to_string())?;
    if args.stdout {
        print!("{report}");
    }
    eprintln!("Wrote {}", out.display());
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scenario(name: &str) -> Scenario {
        Scenario {
            group: "test".to_owned(),
            name: name.to_owned(),
            size: "small".to_owned(),
            about: "test input".to_owned(),
            pcre2: "supported".to_owned(),
            re2: "supported".to_owned(),
        }
    }

    #[test]
    fn named_cases_preserve_report_engine_and_scenario_keys() {
        let scenarios = [scenario("01/apache-log"), scenario("bytes/png-signature")];
        let text = "\
    performance/workload/corpus_01_apache_log time: [1 ns 2 ns 3 ns]
    performance/workload/corpus_01_apache_log_competitive
                            time: [2 ns 3 ns 4 ns]
    performance/pcre2/corpus_01_apache_log time: [3 ns 4 ns 5 ns]
    performance/re2/corpus_01_apache_log time: [4 ns 5 ns 6 ns]
    performance/workload/png_signature_64k time: [5 ns 6 ns 7 ns]
    performance/workload/png_signature_64k_competitive time: [6 ns 7 ns 8 ns]
    ";
        let measurements = parse_criterion(text, &scenarios);
        assert_eq!(
            lookup(&measurements, "performance/regexity/01/apache-log"),
            Some(2.0)
        );
        assert_eq!(
            lookup(&measurements, "performance/regex-crate/01/apache-log"),
            Some(3.0)
        );
        assert_eq!(
            lookup(&measurements, "performance/pcre2/01/apache-log"),
            Some(4.0)
        );
        assert_eq!(
            lookup(&measurements, "performance/re2/01/apache-log"),
            Some(5.0)
        );
        assert_eq!(
            lookup(&measurements, "performance/regexity/bytes/png-signature"),
            Some(6.0)
        );
        assert_eq!(
            lookup(&measurements, "performance/regex-crate/bytes/png-signature"),
            Some(7.0)
        );
    }

    #[test]
    fn historical_numeric_and_binary_paths_still_parse() {
        let scenarios = [scenario("01/apache-log")];
        let text = "\
    performance/regexity/scenarios_0 time: [1 ns 2 ns 3 ns]
    performance/regex-crate/scenarios_0 time: [2 ns 3 ns 4 ns]
    performance/pcre2/scenarios_0 time: [3 ns 4 ns 5 ns]
    performance/re2/scenarios_0 time: [4 ns 5 ns 6 ns]
    performance/regexity/binary time: [5 ns 6 ns 7 ns]
    ";
        let measurements = parse_criterion(text, &scenarios);
        for (engine, expected) in [
            ("regexity", 2.0),
            ("regex-crate", 3.0),
            ("pcre2", 4.0),
            ("re2", 5.0),
        ] {
            assert_eq!(
                lookup(
                    &measurements,
                    &format!("performance/{engine}/01/apache-log")
                ),
                Some(expected)
            );
        }
        assert_eq!(
            lookup(&measurements, "performance/regexity/bytes/png-signature"),
            Some(6.0)
        );
    }
}
