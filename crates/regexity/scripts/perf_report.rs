#!/usr/bin/env -S rust-script --toolchain 1.95.0
//! Run timing and instruction measurements for `performance` and rebuild `docs/PERF.md`.
//!
//! ```cargo
//! [package]
//! edition = "2024"
//! rust-version = "1.95"
//! [dependencies]
//! serde_json = "=1.0.157"
//! tempfile = "3"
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
//! This script runs `cargo bench` with Criterion and Gungraun.
//! It reads Criterion's median timings and metabench's JSON instruction counts.
//!
//! Wall-clock numbers are only trustworthy on an idle machine — a loaded host
//! moves even the `regex` control arms by more than 100%. Run this on a quiet
//! machine. Callgrind counts executed instructions (`Ir`) for every supported
//! engine in the build (`regexity`, `regex`, `PCRE2`, and `RE2` when enabled).
//!
//! Usage (from the crate root, `crates/regexity`):
//!   scripts/perf_report.rs                          full run (50 samples, 2s)
//!   scripts/perf_report.rs --fast                   fewer timing samples (10 samples, 1s)
//!   scripts/perf_report.rs --samples 80 --measurement-time 3
//!   scripts/perf_report.rs --stdout                 also print the report

use std::env::{args, consts};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, exit};

// Valgrind Callgrind does not decode AMD SSE4a (`insertq`/`extrq`) or AVX-512;
// disabling those keeps native AVX2/BMI2/FMA/POPCNT/LZCNT while letting both
// Criterion and Gungraun share one compiled benchmark binary.
#[cfg(target_arch = "x86_64")]
const BENCH_RUSTFLAGS: &str = "-C target-cpu=native -C target-feature=-sse4a,-avx512f";
#[cfg(not(target_arch = "x86_64"))]
const BENCH_RUSTFLAGS: &str = "-C target-cpu=native";

fn scenario_case_name(label: &str) -> String {
    let mut name = String::new();
    for character in label.chars() {
        if character.is_ascii_alphanumeric() {
            name.push(character.to_ascii_lowercase());
        } else if !name.is_empty() && !name.ends_with('_') {
            name.push('_');
        }
    }
    let name = name.trim_end_matches('_');
    if name.as_bytes().first().is_some_and(u8::is_ascii_digit) {
        format!("corpus_{name}")
    } else {
        name.to_owned()
    }
}

/// One scenario as reported by the benchmark binary.
struct Scenario {
    group: String,
    name: String,
    about: String,
    /// `"n/a"`, `"supported"`, or `"unsupported: <reason>"`.
    pcre2: String,
    /// Same shape as `pcre2`, for RE2.
    re2: String,
}

impl Scenario {
    fn arm_supported(status: &str) -> bool {
        status == "supported"
    }

    fn supported_engines(&self) -> Vec<&'static str> {
        let mut engines = vec!["regexity", "regex-crate"];
        if Self::arm_supported(&self.pcre2) {
            engines.push("pcre2");
        }
        if Self::arm_supported(&self.re2) {
            engines.push("re2");
        }
        engines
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
    // Under `rust-script`, CARGO_MANIFEST_DIR points into the script cache;
    // RUST_SCRIPT_PATH holds the script's real path (`crates/regexity/scripts/perf_report.rs`).
    if let Some(script) = std::env::var_os("RUST_SCRIPT_PATH")
        && !script.is_empty()
    {
        let resolved = fs::canonicalize(&script).unwrap_or_else(|_| PathBuf::from(&script));
        if let Some(root) = resolved.parent().and_then(Path::parent)
            && !root.as_os_str().is_empty()
        {
            return root.to_path_buf();
        }
    }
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

fn run_instruction_bench(
    root: &Path,
    scenarios: &[Scenario],
) -> Result<Vec<(String, u64)>, String> {
    eprintln!("==> cargo bench --bench performance -- --gungraun");
    let directory =
        tempfile::tempdir().map_err(|e| format!("create instruction report directory: {e}"))?;
    let path = directory.path().join("performance.json");
    let status = Command::new("cargo")
        .current_dir(root)
        .args([
            "bench",
            "--features",
            "bench-re2",
            "--bench",
            "performance",
            "--",
            "--gungraun",
            "--no-baseline",
            "--show-engine-output",
            "--export-json",
        ])
        .arg(&path)
        .env("RUSTFLAGS", BENCH_RUSTFLAGS)
        .status()
        .map_err(|e| format!("failed to run instruction benchmarks: {e}"))?;
    if !status.success() {
        return Err(format!("instruction benchmarks failed: {status}"));
    }
    let text = fs::read_to_string(&path).map_err(|e| format!("read instruction report: {e}"))?;
    parse_instructions(&text, scenarios)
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
    let text = String::from_utf8_lossy(&out.stdout);
    let mut scenarios = Vec::new();
    for line in text.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() == 6 {
            scenarios.push(Scenario {
                group: f[0].to_owned(),
                name: f[1].to_owned(),
                about: f[3].to_owned(),
                pcre2: f[4].to_owned(),
                re2: f[5].to_owned(),
            });
        }
    }
    let stderr = String::from_utf8_lossy(&out.stderr);
    let expected_empty_criterion =
        !scenarios.is_empty() && stderr.contains("criterion produced no benchmark measurements");
    if !out.status.success() && !expected_empty_criterion {
        return Err(format!("listing scenarios failed:\n{stderr}"));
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
                out.push((normalize_identity(&n, scenarios), ns));
            }
        } else if id(line.trim()) {
            pending = Some(line.trim().to_string());
        }
    }
    out
}

fn normalize_identity(name: &str, scenarios: &[Scenario]) -> String {
    let mut parts = name.split('/');
    match (parts.next(), parts.next(), parts.next()) {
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
                    .find(|scenario| scenario_case_name(&scenario.name) == case)
                    .map_or_else(
                        || name.to_owned(),
                        |scenario| format!("performance/{engine}/{}", scenario.name),
                    )
            }
        }
        (Some("performance"), Some(engine), Some("binary")) => {
            format!("performance/{engine}/bytes/png-signature")
        }
        (Some("performance"), Some(engine), Some(case)) if case.starts_with("scenarios_") => {
            let index = case["scenarios_".len()..].parse::<usize>().ok();
            index.and_then(|index| scenarios.get(index)).map_or_else(
                || name.to_owned(),
                |scenario| format!("performance/{engine}/{}", scenario.name),
            )
        }
        _ => name.to_owned(),
    }
}

fn parse_instructions(text: &str, scenarios: &[Scenario]) -> Result<Vec<(String, u64)>, String> {
    let report: serde_json::Value =
        serde_json::from_str(text).map_err(|e| format!("invalid instruction report JSON: {e}"))?;
    if report["schema_version"].as_u64() != Some(9) {
        return Err("unsupported metabench instruction report schema; expected 9".to_owned());
    }
    if report["metadata"]["measured_backends"] != serde_json::json!(["gungraun"]) {
        return Err("instruction report must contain a Gungraun measurement".to_owned());
    }
    let entries = report["entries"]
        .as_array()
        .ok_or("instruction report has no entries array")?;
    let mut instructions = Vec::new();
    for entry in entries {
        let identity = entry["identity"]
            .as_str()
            .ok_or("instruction report entry has no identity")?;
        let key = normalize_identity(identity, scenarios);
        let expected_key = scenarios.iter().any(|scenario| {
            scenario
                .supported_engines()
                .into_iter()
                .any(|engine| key == format!("performance/{engine}/{}", scenario.name))
        });
        if !expected_key {
            return Err(format!("unexpected instruction benchmark {identity}"));
        }
        if instructions.iter().any(|(existing, _)| existing == &key) {
            return Err(format!("duplicate instruction measurement for {key}"));
        }
        let metric = &entry["results"]["gungraun.callgrind"]["metrics"]["Ir"];
        let value = metric["value"]
            .as_u64()
            .ok_or_else(|| format!("missing or invalid instruction count for {key}"))?;
        if metric["direction"].as_str() != Some("lower_is_better") || !metric["unit"].is_null() {
            return Err(format!("invalid instruction metric for {key}"));
        }
        instructions.push((key, value));
    }
    for scenario in scenarios {
        for engine in scenario.supported_engines() {
            let key = format!("performance/{engine}/{}", scenario.name);
            if lookup_instructions(&instructions, &key).is_none() {
                return Err(format!(
                    "the benchmark produced no instruction count for {key}"
                ));
            }
        }
    }
    Ok(instructions)
}

fn lookup_instructions(instructions: &[(String, u64)], key: &str) -> Option<u64> {
    instructions.iter().find(|(k, _)| k == key).map(|(_, v)| *v)
}

fn lookup(crit: &[(String, f64)], key: &str) -> Option<f64> {
    crit.iter().find(|(k, _)| k == key).map(|(_, v)| *v)
}

fn validate_measurements(crit: &[(String, f64)], scenarios: &[Scenario]) -> Result<(), String> {
    for scenario in scenarios {
        for engine in scenario.supported_engines() {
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

fn fmt_ir(value: u64) -> String {
    let digits = value.to_string();
    let len = digits.len();
    let mut out = String::with_capacity(len + len / 3);
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (len - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn fmt_ratio(ratio: f64) -> String {
    if ratio >= 1.0 {
        format!("**{ratio:.2}\u{d7}**")
    } else {
        format!("{ratio:.2}\u{d7}")
    }
}

fn fmt_engine_cell(time: Option<f64>, ir: Option<u64>, apply_floor: bool) -> String {
    let time_str = match time {
        Some(ns) if apply_floor && ns < RESOLUTION_NS => format!("<{RESOLUTION_NS:.0} ns"),
        Some(ns) => fmt_time(ns),
        None => "\u{2014}".to_owned(),
    };
    let ir_str = ir.map_or_else(|| "\u{2014}".to_owned(), fmt_ir);
    format!("{time_str} / {ir_str}")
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

/// The system RE2 C++ library's version, best-effort.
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
    "unknown".to_owned()
}

fn engine_versions(root: &Path, show_pcre2: bool, show_re2: bool) -> String {
    let regex_crate = cargo_lock_version(root, "regex").unwrap_or_else(|| "unknown".to_owned());
    let mut parts = vec![format!("`regex` {regex_crate}")];
    if show_pcre2 {
        let pcre2_crate = cargo_lock_version(root, "pcre2").unwrap_or_else(|| "unknown".to_owned());
        let pcre2_sys =
            cargo_lock_version(root, "pcre2-sys").unwrap_or_else(|| "unknown".to_owned());
        parts.push(format!(
            "`pcre2` {pcre2_crate} (`pcre2-sys` {pcre2_sys}, vendored static C + JIT)"
        ));
    }
    if show_re2 {
        parts.push(format!(
            "`RE2` {} (FFI shim in `benches/corpus/re2_shim/`)",
            re2_library_version()
        ));
    } else {
        parts.push(
            "`RE2` not enabled in this build (install `libre2-dev` and build with `--features bench-re2`)"
                .to_owned(),
        );
    }
    parts.join(" · ")
}

#[derive(Default)]
struct EngineStats {
    time_ratios: Vec<(String, f64)>,
    time_excluded: usize,
    ir_ratios: Vec<(String, f64)>,
}

impl EngineStats {
    fn record(
        &mut self,
        about: &str,
        ours_time: Option<f64>,
        theirs_time: Option<f64>,
        ours_ir: Option<u64>,
        theirs_ir: Option<u64>,
    ) {
        if let (Some(o), Some(t)) = (ours_time, theirs_time) {
            if o < RESOLUTION_NS {
                self.time_excluded += 1;
            } else {
                self.time_ratios.push((about.to_owned(), t / o));
            }
        }
        if let (Some(o), Some(t)) = (ours_ir, theirs_ir)
            && o > 0
        {
            self.ir_ratios.push((about.to_owned(), t as f64 / o as f64));
        }
    }
}

fn write_summary_row(
    out: &mut String,
    engine: &str,
    metric: &str,
    ratios: &[(String, f64)],
    excluded: usize,
) {
    if ratios.is_empty() {
        return;
    }
    let mut sorted = ratios.iter().map(|(_, ratio)| *ratio).collect::<Vec<_>>();
    sorted.sort_by(f64::total_cmp);
    let middle = sorted.len() / 2;
    let median = if sorted.len().is_multiple_of(2) {
        (sorted[middle - 1] + sorted[middle]) / 2.0
    } else {
        sorted[middle]
    };
    let wins = sorted.iter().filter(|ratio| **ratio >= 1.0).count();
    let best = ratios
        .iter()
        .reduce(|left, right| if right.1 > left.1 { right } else { left });
    let worst = ratios
        .iter()
        .reduce(|left, right| if right.1 < left.1 { right } else { left });

    let wins_cell = if excluded > 0 {
        format!("{wins} / {} ({excluded} \u{2020})", sorted.len())
    } else {
        format!("{wins} / {}", sorted.len())
    };
    let best_cell = best.map_or_else(
        || "\u{2014}".to_owned(),
        |(label, ratio)| format!("{ratio:.2}\u{d7} ({label})"),
    );
    let worst_cell = worst.map_or_else(
        || "\u{2014}".to_owned(),
        |(label, ratio)| format!("{ratio:.2}\u{d7} ({label})"),
    );
    let _ = writeln!(
        out,
        "| {engine} | {metric} | {wins_cell} | {} | {best_cell} | {worst_cell} |",
        fmt_ratio(median),
    );
}

/// Records `reason` in `footnotes` (deduplicated) and returns its 1-based marker.
fn footnote_for(footnotes: &mut Vec<String>, reason: &str) -> usize {
    if let Some(pos) = footnotes.iter().position(|r| r == reason) {
        return pos + 1;
    }
    footnotes.push(reason.to_owned());
    footnotes.len()
}

#[allow(clippy::too_many_arguments)]
fn comparison_cell(
    crit: &[(String, f64)],
    instructions: &[(String, u64)],
    ours_time: Option<f64>,
    ours_ir: Option<u64>,
    status: &str,
    engine: &str,
    name: &str,
    about: &str,
    stats: &mut EngineStats,
    footnotes: &mut Vec<String>,
) -> String {
    if let Some(reason) = status.strip_prefix("unsupported: ") {
        let marker = footnote_for(footnotes, reason);
        return format!("unsupported[^{marker}]");
    }
    if !Scenario::arm_supported(status) {
        return "\u{2014}".to_owned();
    }
    let key = format!("performance/{engine}/{name}");
    let theirs_time = lookup(crit, &key);
    let theirs_ir = lookup_instructions(instructions, &key);
    stats.record(about, ours_time, theirs_time, ours_ir, theirs_ir);
    fmt_engine_cell(theirs_time, theirs_ir, false)
}

fn build_report(
    crit: &[(String, f64)],
    instructions: &[(String, u64)],
    scenarios: &[Scenario],
    args: &Args,
    root: &Path,
) -> String {
    let show_pcre2 = scenarios.iter().any(|s| Scenario::arm_supported(&s.pcre2));
    let show_re2 = scenarios.iter().any(|s| Scenario::arm_supported(&s.re2));

    let mut out = String::new();
    out.push_str("# Regexity Performance Report\n\n");
    out.push_str(
        "Generated by `scripts/perf_report.rs` from `benches/performance.rs` using \
Criterion (wall-clock time) and Gungraun/Callgrind (executed instructions). \
Every engine compiles its matcher once outside the measured loop and is verified \
to produce the identical answer before measurement.\n\n",
    );
    out.push_str("- **Cells:** median wall-clock time / executed instructions (`Ir`).\n");
    let _ = writeln!(
        out,
        "- **Engines:** {}.",
        engine_versions(root, show_pcre2, show_re2)
    );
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

    let mut regex_stats = EngineStats::default();
    let mut pcre2_stats = EngineStats::default();
    let mut re2_stats = EngineStats::default();
    let mut footnotes = Vec::new();

    let mut groups: Vec<&str> = Vec::new();
    for s in scenarios {
        if !groups.contains(&s.group.as_str()) {
            groups.push(&s.group);
        }
    }

    let mut header = String::from("| Scenario | regexity | regex |");
    let mut sep = String::from("|---|---:|---:|");
    if show_pcre2 {
        header.push_str(" PCRE2 |");
        sep.push_str("---:|");
    }
    if show_re2 {
        header.push_str(" RE2 |");
        sep.push_str("---:|");
    }
    header.push('\n');
    sep.push('\n');

    for group in groups {
        let _ = writeln!(out, "## {group}\n");
        out.push_str(&header);
        out.push_str(&sep);
        for s in scenarios.iter().filter(|s| s.group == group) {
            let ours_key = format!("performance/regexity/{}", s.name);
            let regex_key = format!("performance/regex-crate/{}", s.name);
            let ours_time = lookup(crit, &ours_key);
            let regex_time = lookup(crit, &regex_key);
            let ours_ir = lookup_instructions(instructions, &ours_key);
            let regex_ir = lookup_instructions(instructions, &regex_key);

            regex_stats.record(&s.about, ours_time, regex_time, ours_ir, regex_ir);

            let ours_cell = fmt_engine_cell(ours_time, ours_ir, true);
            let regex_cell = fmt_engine_cell(regex_time, regex_ir, false);

            let _ = write!(out, "| {} | {ours_cell} | {regex_cell} |", s.about);
            if show_pcre2 {
                let pcre2_cell = comparison_cell(
                    crit,
                    instructions,
                    ours_time,
                    ours_ir,
                    &s.pcre2,
                    "pcre2",
                    &s.name,
                    &s.about,
                    &mut pcre2_stats,
                    &mut footnotes,
                );
                let _ = write!(out, " {pcre2_cell} |");
            }
            if show_re2 {
                let re2_cell = comparison_cell(
                    crit,
                    instructions,
                    ours_time,
                    ours_ir,
                    &s.re2,
                    "re2",
                    &s.name,
                    &s.about,
                    &mut re2_stats,
                    &mut footnotes,
                );
                let _ = write!(out, " {re2_cell} |");
            }
            out.push('\n');
        }
        out.push('\n');
    }

    out.push_str("## Summary\n\n");
    out.push_str(
        "| Comparison | Metric | regexity faster/fewer | Median | Best | Worst |\n\
         |---|---|---:|---:|---|---|\n",
    );
    write_summary_row(
        &mut out,
        "vs. regex",
        "Wall-clock time",
        &regex_stats.time_ratios,
        regex_stats.time_excluded,
    );
    write_summary_row(
        &mut out,
        "vs. regex",
        "Instructions (`Ir`)",
        &regex_stats.ir_ratios,
        0,
    );
    if show_pcre2 {
        write_summary_row(
            &mut out,
            "vs. PCRE2",
            "Wall-clock time",
            &pcre2_stats.time_ratios,
            pcre2_stats.time_excluded,
        );
        write_summary_row(
            &mut out,
            "vs. PCRE2",
            "Instructions (`Ir`)",
            &pcre2_stats.ir_ratios,
            0,
        );
    }
    if show_re2 {
        write_summary_row(
            &mut out,
            "vs. RE2",
            "Wall-clock time",
            &re2_stats.time_ratios,
            re2_stats.time_excluded,
        );
        write_summary_row(
            &mut out,
            "vs. RE2",
            "Instructions (`Ir`)",
            &re2_stats.ir_ratios,
            0,
        );
    }
    out.push('\n');

    if !footnotes.is_empty() {
        for (index, reason) in footnotes.iter().enumerate() {
            let _ = writeln!(out, "[^{}]: {reason}", index + 1);
        }
        out.push('\n');
    }

    out.push_str(
        "> Read each median and its extremes together: scenarios span several orders of magnitude.\n>\n",
    );
    let _ = writeln!(
        out,
        "> \u{2020} Wall-clock ratios below the {RESOLUTION_NS:.0} ns reporting floor are omitted \
(instruction ratios have no floor).\n>"
    );
    out.push_str(
        "> Wall-clock medians need a quiet machine. Instruction counts measure executed work, not \
elapsed time, and do not replace the checked-in regression gates.\n\
> Regenerate this file with `scripts/perf_report.rs`.\n",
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
    let instructions = run_instruction_bench(&root, &scenarios)?;
    let report = build_report(&crit, &instructions, &scenarios, &args, &root);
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
            about: format!("about {name}"),
            pcre2: "supported".to_owned(),
            re2: "supported".to_owned(),
        }
    }

    fn scenario_with_status(name: &str, pcre2: &str, re2: &str) -> Scenario {
        Scenario {
            group: "test".to_owned(),
            name: name.to_owned(),
            about: format!("about {name}"),
            pcre2: pcre2.to_owned(),
            re2: re2.to_owned(),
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
    performance/pcre2/png_signature_64k time: [7 ns 8 ns 9 ns]
    performance/re2/png_signature_64k time: [8 ns 9 ns 10 ns]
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
        assert_eq!(
            lookup(&measurements, "performance/pcre2/bytes/png-signature"),
            Some(8.0)
        );
        assert_eq!(
            lookup(&measurements, "performance/re2/bytes/png-signature"),
            Some(9.0)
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

    fn instruction_report(entries: &[(&str, u64)]) -> serde_json::Value {
        serde_json::json!({
            "schema_version": 9,
            "metadata": { "measured_backends": ["gungraun"] },
            "entries": entries.iter().map(|(identity, value)| serde_json::json!({
                "identity": identity,
                "results": {
                    "gungraun.callgrind": { "metrics": {
                        "Ir": { "value": value, "unit": null, "direction": "lower_is_better" },
                        "Dr": { "value": 999, "unit": null, "direction": "lower_is_better" }
                    }}
                }
            })).collect::<Vec<_>>()
        })
    }

    #[test]
    fn instruction_counts_cover_all_supported_engines_and_binary_cases() {
        let scenarios = [
            scenario_with_status("01/apache-log", "supported", "unsupported: no RE2"),
            scenario_with_status("bytes/png-signature", "supported", "unsupported: no RE2"),
        ];
        let report = instruction_report(&[
            ("performance/workload/corpus_01_apache_log", 100),
            ("performance/workload/corpus_01_apache_log_competitive", 250),
            ("performance/pcre2/corpus_01_apache_log", 300),
            ("performance/workload/png_signature_64k", u64::MAX),
            ("performance/workload/png_signature_64k_competitive", 400),
            ("performance/pcre2/png_signature_64k", 500),
        ]);
        let instructions = parse_instructions(&report.to_string(), &scenarios).unwrap();
        assert_eq!(
            instructions,
            [
                ("performance/regexity/01/apache-log".to_owned(), 100),
                ("performance/regex-crate/01/apache-log".to_owned(), 250),
                ("performance/pcre2/01/apache-log".to_owned(), 300),
                (
                    "performance/regexity/bytes/png-signature".to_owned(),
                    u64::MAX
                ),
                (
                    "performance/regex-crate/bytes/png-signature".to_owned(),
                    400
                ),
                ("performance/pcre2/bytes/png-signature".to_owned(), 500),
            ]
        );
    }

    #[test]
    fn instruction_reports_reject_missing_duplicate_and_unexpected_cases() {
        let scenarios = [scenario_with_status(
            "01/apache-log",
            "supported",
            "unsupported: no RE2",
        )];
        let ours = ("performance/workload/corpus_01_apache_log", 100);
        let theirs = ("performance/workload/corpus_01_apache_log_competitive", 250);
        let pcre2 = ("performance/pcre2/corpus_01_apache_log", 300);
        for (entries, expected) in [
            (vec![ours, theirs], "no instruction count"),
            (
                vec![ours, theirs, pcre2, ours],
                "duplicate instruction measurement",
            ),
            (
                vec![
                    ours,
                    theirs,
                    pcre2,
                    ("performance/re2/corpus_01_apache_log", 1),
                ],
                "unexpected instruction benchmark",
            ),
            (
                vec![ours, theirs, pcre2, ("performance/workload/unknown", 1)],
                "unexpected instruction benchmark",
            ),
        ] {
            let report = instruction_report(&entries);
            let error = parse_instructions(&report.to_string(), &scenarios).unwrap_err();
            assert!(error.contains(expected), "{error}");
        }
    }

    #[test]
    fn instruction_reports_reject_invalid_metrics_and_measurement_modes() {
        let scenarios = [scenario_with_status(
            "01/apache-log",
            "unsupported: too large",
            "unsupported: no RE2",
        )];
        let report = instruction_report(&[
            ("performance/workload/corpus_01_apache_log", 100),
            ("performance/workload/corpus_01_apache_log_competitive", 250),
        ]);
        for value in [
            serde_json::json!(-1),
            serde_json::json!(1.5),
            serde_json::json!("100"),
            serde_json::Value::Null,
        ] {
            let mut invalid = report.clone();
            invalid["entries"][0]["results"]["gungraun.callgrind"]["metrics"]["Ir"]["value"] =
                value;
            let error = parse_instructions(&invalid.to_string(), &scenarios).unwrap_err();
            assert!(
                error.contains("missing or invalid instruction count"),
                "{error}"
            );
        }
        for (field, value) in [
            ("direction", serde_json::json!("higher_is_better")),
            ("unit", serde_json::json!("ns")),
        ] {
            let mut invalid = report.clone();
            invalid["entries"][0]["results"]["gungraun.callgrind"]["metrics"]["Ir"][field] = value;
            let error = parse_instructions(&invalid.to_string(), &scenarios).unwrap_err();
            assert!(error.contains("invalid instruction metric"), "{error}");
        }
        let mut invalid = report.clone();
        invalid["schema_version"] = serde_json::json!(8);
        assert!(
            parse_instructions(&invalid.to_string(), &scenarios)
                .unwrap_err()
                .contains("unsupported metabench")
        );
        let mut invalid = report;
        invalid["metadata"]["measured_backends"] = serde_json::json!(["criterion"]);
        assert!(
            parse_instructions(&invalid.to_string(), &scenarios)
                .unwrap_err()
                .contains("must contain a Gungraun measurement")
        );
    }

    #[test]
    fn unified_tables_combine_time_and_ir_without_input_column() {
        let scenarios = [
            scenario_with_status("01/apache-log", "supported", "unsupported: no RE2"),
            scenario_with_status(
                "route/hit",
                "unsupported: PCRE2 has no multi-pattern RegexSet API.",
                "unsupported: no RE2",
            ),
        ];
        let crit = vec![
            ("performance/regexity/01/apache-log".to_owned(), 200.0),
            ("performance/regex-crate/01/apache-log".to_owned(), 500.0),
            ("performance/pcre2/01/apache-log".to_owned(), 800.0),
            ("performance/regexity/route/hit".to_owned(), 5.0),
            ("performance/regex-crate/route/hit".to_owned(), 20.0),
        ];
        let instructions = vec![
            ("performance/regexity/01/apache-log".to_owned(), 1_000),
            ("performance/regex-crate/01/apache-log".to_owned(), 2_500),
            ("performance/pcre2/01/apache-log".to_owned(), 4_000),
            ("performance/regexity/route/hit".to_owned(), 100),
            ("performance/regex-crate/route/hit".to_owned(), 300),
        ];
        let args = Args {
            samples: 50,
            measurement_time: 2,
            warm_up_time: 1,
            stdout: false,
            fast: false,
        };
        let report = build_report(&crit, &instructions, &scenarios, &args, Path::new("."));
        assert!(
            report.contains("| Scenario | regexity | regex | PCRE2 |\n"),
            "{report}"
        );
        assert!(!report.contains("| Input |"), "{report}");
        assert!(!report.contains("Delta vs. regex"), "{report}");
        assert!(!report.contains("| RE2 |"), "{report}");
        assert!(!report.contains("## Instruction counts"), "{report}");
        assert!(!report.contains("## Comparison engines"), "{report}");
        assert!(
            report.contains(
                "| about 01/apache-log | 200 ns / 1,000 | 500 ns / 2,500 | 800 ns / 4,000 |\n"
            ),
            "{report}"
        );
        assert!(
            report.contains("| about route/hit | <10 ns / 100 | 20 ns / 300 | unsupported[^1] |\n"),
            "{report}"
        );
        assert!(
            report.contains("[^1]: PCRE2 has no multi-pattern RegexSet API."),
            "{report}"
        );
        assert!(
            report.contains("| vs. regex | Wall-clock time |"),
            "{report}"
        );
        assert!(
            report.contains("| vs. regex | Instructions (`Ir`) |"),
            "{report}"
        );
        assert!(
            report.contains("| vs. PCRE2 | Wall-clock time |"),
            "{report}"
        );
        assert!(
            report.contains("| vs. PCRE2 | Instructions (`Ir`) |"),
            "{report}"
        );
        assert!(!report.contains("NaN"));
        assert!(!report.contains("inf"));
    }
}
