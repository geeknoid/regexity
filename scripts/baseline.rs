#!/usr/bin/env -S rust-script --toolchain 1.95.0
//! Manage approved benchmark snapshots in `perf_baselines`.
//!
//! ```cargo
//! [package]
//! edition = "2024"
//! rust-version = "1.95"
//! [dependencies]
//! serde = { version = "=1.0.230", features = ["derive"] }
//! serde_json = "=1.0.157"
//! sha2 = "=0.10.9"
//! toml = "=0.9.5"
//! ```

use serde::{Deserialize, Serialize};
use serde_json::{Number, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::env;
use std::error::Error;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard, mpsc};
use std::thread;

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const MAX_JSON_BYTES: u64 = 64 * 1024 * 1024;
const HELP: &str = "\
Run from the repository with scripts/baseline.rs:
  list
  record NAME [--bench TARGET ...] [--resume] [--jobs N] [--build-jobs N]
  partial SOURCE NAME
  compare NAME [--baseline NAME]
  promote NAME [--partial] [--accept-regressions]

Configuration: perf_baselines/config.json
Candidates:    perf_baselines/runs/NAME
Approved:      perf_baselines/snapshots/NAME

Record defaults to every workload target.
Measurement defaults to available CPUs (--jobs) and Cargo builds default to min(jobs, 8) (--build-jobs).
Partial extracts only completed targets into a new candidate, preserving SOURCE.
Resume requires unchanged source, configuration, and measurement tools.
Compare exits 1 for regressions or coverage changes; errors exit 2.
Promotion is explicit, immutable, and selects a baseline for its environment.
Partial promotion requires --partial and never replaces a full-suite baseline.
Partial baselines are selected only for captures of the same target subset.
An explicit --baseline NAME can reference an approved snapshot or a candidate.
";

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Config {
    schema_version: u32,
    package: String,
    features: Vec<String>,
    engines: Vec<String>,
    timeout: String,
    instruction_threshold_percent: f64,
    allocation_threshold_percent: f64,
    excluded_targets: BTreeMap<String, String>,
}

impl Config {
    fn validate(&self) -> Result<()> {
        if self.schema_version != 1 || self.package.is_empty() || self.timeout.is_empty() {
            return Err("invalid baseline configuration".into());
        }
        if self.engines.is_empty()
            || self.engines.iter().collect::<BTreeSet<_>>().len() != self.engines.len()
            || self
                .engines
                .iter()
                .any(|engine| !matches!(engine.as_str(), "gungraun" | "allocations"))
        {
            return Err(
                "engines must be a nonempty, unique selection of gungraun and allocations".into(),
            );
        }
        for threshold in [
            self.instruction_threshold_percent,
            self.allocation_threshold_percent,
        ] {
            if !threshold.is_finite() || threshold < 0.0 {
                return Err("regression thresholds must be finite and nonnegative".into());
            }
        }
        Ok(())
    }

    fn threshold(&self, engine: &str, metric: &str) -> Option<f64> {
        match (engine, metric) {
            ("gungraun.callgrind", "Ir") => Some(self.instruction_threshold_percent),
            ("alloc_tracker", "Allocations" | "Allocated bytes") => {
                Some(self.allocation_threshold_percent)
            }
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
struct Target {
    name: String,
    required_features: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
struct Source {
    commit: String,
    tree_sha256: String,
    workloads_sha256: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
struct Environment {
    target_triple: String,
    rustc_version: String,
    host_cpu: String,
    profile: String,
    compiler_flags: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ReportMetadata {
    #[serde(flatten)]
    environment: Environment,
    measured_backends: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct Report {
    schema_version: u32,
    metadata: ReportMetadata,
    entries: Vec<Entry>,
}

#[derive(Debug, Deserialize)]
struct Entry {
    identity: String,
    results: BTreeMap<String, EngineResult>,
}

#[derive(Debug, Deserialize)]
struct EngineResult {
    metrics: BTreeMap<String, Metric>,
}

#[derive(Clone, Debug, Deserialize)]
struct Metric {
    value: Number,
    unit: Option<String>,
    direction: String,
}

impl Metric {
    fn number(&self) -> Result<f64> {
        let value = self.value.as_f64().ok_or("metric is not numeric")?;
        if !value.is_finite() || value < 0.0 {
            return Err("metric must be finite and nonnegative".into());
        }
        Ok(value)
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct Capture {
    target: Target,
    cases: Vec<String>,
    report_sha256: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct Manifest {
    schema_version: u32,
    name: String,
    config: Config,
    features: Vec<String>,
    source: Source,
    tools: BTreeMap<String, String>,
    build_environment: BTreeMap<String, String>,
    environment: Option<Environment>,
    suite: Vec<Target>,
    captures: BTreeMap<String, Capture>,
    complete: bool,
    full_suite: bool,
}

impl Manifest {
    fn profile_key(&self) -> Result<String> {
        if self.environment.is_none() {
            return Err("snapshot has no measured environment".into());
        }
        Ok(digest(&serde_json::to_vec(&(
            &self.features,
            &self.config.engines,
            &self.tools,
            &self.build_environment,
            &self.environment,
        ))?))
    }

    fn partial_profile_key(&self) -> Result<String> {
        Ok(digest(&serde_json::to_vec(&(
            self.profile_key()?,
            self.captures.keys().collect::<Vec<_>>(),
        ))?))
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct Approved {
    name: String,
    manifest_sha256: String,
}

#[derive(Default, Debug, Deserialize, Serialize)]
struct Index {
    schema_version: u32,
    profiles: BTreeMap<String, Approved>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    partial_profiles: BTreeMap<String, Approved>,
}

#[derive(Debug, Serialize)]
struct Change {
    target: String,
    case: String,
    engine: String,
    metric: String,
    previous: Number,
    current: Number,
    change_percent: Option<f64>,
    regressed: bool,
}

#[derive(Debug, Serialize)]
struct CompetitiveRatio {
    target: String,
    case: String,
    engine: String,
    metric: String,
    previous_regexity_over_regex: Option<f64>,
    current_regexity_over_regex: Option<f64>,
}

#[derive(Debug, Serialize)]
struct Comparison {
    candidate: String,
    baseline: String,
    issues: Vec<String>,
    changes: Vec<Change>,
    competitive_ratios: Vec<CompetitiveRatio>,
}

impl Comparison {
    fn passed(&self) -> bool {
        self.issues.is_empty() && !self.changes.iter().any(|change| change.regressed)
    }
}

struct StoreLock(PathBuf);

impl StoreLock {
    fn acquire(store: &Path) -> Result<Self> {
        fs::create_dir_all(store)?;
        let path = store.join(".lock");
        let mut file = OpenOptions::new().write(true).create_new(true).open(&path)
            .map_err(|error| format!(
                "cannot lock {}: {error}; if a previous run stopped abruptly, remove this file only after confirming no baseline manager is running",
                path.display()
            ))?;
        writeln!(file, "{}", std::process::id())?;
        Ok(Self(path))
    }
}

impl Drop for StoreLock {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_file(&self.0) {
            eprintln!("cannot remove lock {}: {error}", self.0.display());
        }
    }
}

fn valid_name(name: &str) -> Result<()> {
    if name.is_empty()
        || name.len() > 100
        || !name
            .bytes()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, b'_' | b'-'))
    {
        return Err(format!(
            "invalid name {name:?}; use ASCII letters, digits, underscores, and hyphens"
        )
        .into());
    }
    Ok(())
}

fn read_json<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T> {
    let mut marker = path.as_os_str().to_owned();
    marker.push(".metabench-incomplete");
    if Path::new(&marker).try_exists()? {
        return Err(format!("incomplete metabench publication: {}", path.display()).into());
    }
    if fs::metadata(path)?.len() > MAX_JSON_BYTES {
        return Err(format!("{} exceeds the JSON size limit", path.display()).into());
    }
    serde_json::from_reader(BufReader::new(File::open(path)?))
        .map_err(|error| format!("read {}: {error}", path.display()).into())
}

fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    let temporary = path.with_extension(format!("tmp-{}", std::process::id()));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)?;
    let outcome = (|| -> Result<()> {
        serde_json::to_writer_pretty(&mut file, value)?;
        file.write_all(b"\n")?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temporary, path)?;
        Ok(())
    })();
    if outcome.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    outcome
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn file_digest(path: &Path) -> Result<String> {
    let mut hash = Sha256::new();
    let mut file = File::open(path)?;
    let mut buffer = [0; 64 * 1024];
    loop {
        let count = file.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        hash.update(&buffer[..count]);
    }
    Ok(format!("{:x}", hash.finalize()))
}

fn output(command: &mut Command) -> Result<String> {
    let result = command.output()?;
    if !result.status.success() {
        return Err(format!(
            "{command:?} failed ({}): {}",
            result.status,
            String::from_utf8_lossy(&result.stderr)
        )
        .into());
    }
    Ok(String::from_utf8(result.stdout)?)
}

fn repository() -> Result<PathBuf> {
    let base = match env::var_os("RUST_SCRIPT_PATH") {
        Some(script) if !script.is_empty() => PathBuf::from(script)
            .parent()
            .ok_or("script has no directory")?
            .to_path_buf(),
        _ => env::current_dir()?,
    };
    Ok(PathBuf::from(
        output(
            Command::new("git")
                .arg("-C")
                .arg(base)
                .args(["rev-parse", "--show-toplevel"]),
        )?
        .trim(),
    ))
}

fn source(root: &Path) -> Result<Source> {
    let commit = output(
        Command::new("git")
            .current_dir(root)
            .args(["rev-parse", "HEAD"]),
    )?;
    let files = output(Command::new("git").current_dir(root).args([
        "ls-files",
        "--cached",
        "--others",
        "--exclude-standard",
        "-z",
    ]))?;
    let mut tree = Sha256::new();
    let mut workloads = Sha256::new();
    for name in files
        .split('\0')
        .filter(|name| !name.is_empty())
        .collect::<BTreeSet<_>>()
    {
        if name.starts_with("perf_baselines/") {
            continue;
        }
        let path = root.join(name);
        let metadata = match fs::symlink_metadata(&path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error.into()),
        };
        let content = if metadata.file_type().is_symlink() {
            digest(fs::read_link(&path)?.as_os_str().as_encoded_bytes())
        } else if metadata.is_file() {
            file_digest(&path)?
        } else {
            return Err(format!("unsupported source entry {}", path.display()).into());
        };
        let mut record = Vec::from(name.as_bytes());
        record.push(0);
        record.extend_from_slice(content.as_bytes());
        record.push(0);
        tree.update(&record);
        if name.starts_with("crates/regexity/benches/")
            || name.starts_with("crates/regexity_benches/benches/")
        {
            workloads.update(record);
        }
    }
    Ok(Source {
        commit: commit.trim().to_owned(),
        tree_sha256: format!("{:x}", tree.finalize()),
        workloads_sha256: format!("{:x}", workloads.finalize()),
    })
}

fn discover(root: &Path, config: &Config) -> Result<Vec<Target>> {
    let metadata: Value =
        serde_json::from_str(&output(Command::new("cargo").current_dir(root).args([
            "metadata",
            "--offline",
            "--locked",
            "--no-deps",
            "--format-version=1",
        ]))?)?;
    let package = metadata["packages"]
        .as_array()
        .ok_or("Cargo packages are missing")?
        .iter()
        .find(|package| package["name"].as_str() == Some(&config.package))
        .ok_or("configured benchmark package is missing")?;
    let mut suite = BTreeMap::new();
    for target in package["targets"]
        .as_array()
        .ok_or("Cargo targets are missing")?
    {
        if !target["kind"]
            .as_array()
            .ok_or("Cargo target kind is missing")?
            .iter()
            .any(|kind| kind.as_str() == Some("bench"))
        {
            continue;
        }
        let name = target["name"]
            .as_str()
            .ok_or("Cargo target name is missing")?
            .to_owned();
        valid_name(&name)?;
        let required_features = match target.get("required-features") {
            Some(value) => serde_json::from_value(value.clone())?,
            None => Vec::new(),
        };
        suite.insert(
            name.clone(),
            Target {
                name,
                required_features,
            },
        );
    }
    for (name, reason) in &config.excluded_targets {
        if reason.trim().is_empty() || suite.remove(name).is_none() {
            return Err(format!("invalid or stale benchmark exclusion: {name}").into());
        }
    }
    if suite.is_empty() {
        return Err("no benchmark workloads discovered".into());
    }
    Ok(suite.into_values().collect())
}

fn build_configuration(root: &Path) -> Result<String> {
    let manifest: toml::Value = toml::from_str(&fs::read_to_string(root.join("Cargo.toml"))?)?;
    let mut build_config = BTreeMap::new();
    if let Some(profiles) = manifest.get("profile") {
        build_config.insert("profiles", serde_json::to_value(profiles)?);
    }
    for name in [".cargo/config", ".cargo/config.toml"] {
        let path = root.join(name);
        if path.try_exists()? {
            let config: toml::Value = toml::from_str(&fs::read_to_string(path)?)?;
            build_config.insert(name, serde_json::to_value(config)?);
        }
    }
    Ok(digest(&serde_json::to_vec(&build_config)?))
}

fn tools(root: &Path, config: &Config) -> Result<BTreeMap<String, String>> {
    let mut versions = BTreeMap::from([
        (
            "cargo".to_owned(),
            output(Command::new("cargo").arg("--version"))?
                .trim()
                .to_owned(),
        ),
        (
            "rustc".to_owned(),
            output(Command::new("rustc").arg("-Vv"))?.trim().to_owned(),
        ),
        (
            "Cargo.lock".to_owned(),
            file_digest(&root.join("Cargo.lock"))?,
        ),
        ("build configuration".to_owned(), build_configuration(root)?),
    ]);
    if config.engines.iter().any(|engine| engine == "gungraun") {
        for tool in ["valgrind", "gungraun-runner"] {
            versions.insert(
                tool.to_owned(),
                output(Command::new(tool).arg("--version"))?
                    .trim()
                    .to_owned(),
            );
        }
    }
    Ok(versions)
}

fn build_environment() -> BTreeMap<String, String> {
    env::vars()
        .filter(|(key, _)| {
            matches!(
                key.as_str(),
                "RUSTFLAGS"
                    | "CARGO_ENCODED_RUSTFLAGS"
                    | "CARGO_BUILD_TARGET"
                    | "RUSTUP_TOOLCHAIN"
                    | "RUSTC"
                    | "RUSTC_WRAPPER"
                    | "RUSTC_WORKSPACE_WRAPPER"
                    | "VALGRIND_OPTS"
                    | "GUNGRAUN_CALLGRIND_ARGS"
                    | "GUNGRAUN_CACHEGRIND_ARGS"
                    | "GUNGRAUN_DHAT_ARGS"
                    | "GUNGRAUN_CALLGRIND_METRICS"
                    | "GUNGRAUN_CALLGRIND_LIMITS"
            ) || key.starts_with("CARGO_PROFILE_RELEASE_")
                || key.starts_with("CARGO_TARGET_")
        })
        .collect()
}

fn default_jobs() -> usize {
    thread::available_parallelism().map_or(1, NonZeroUsize::get)
}

fn default_build_jobs(jobs: usize) -> usize {
    jobs.clamp(1, 8)
}

fn parse_positive_usize(flag: &str, value: &str) -> Result<usize> {
    let parsed = value
        .parse::<usize>()
        .map_err(|error| format!("invalid {flag} value {value:?}: {error}"))?;
    if parsed == 0 {
        return Err(format!("{flag} must be at least 1").into());
    }
    Ok(parsed)
}

fn lock_unpoisoned<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    match mutex.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

struct QueueState {
    ready: VecDeque<(usize, String, PathBuf)>,
    closed: bool,
}

struct ReadyQueue {
    state: Mutex<QueueState>,
    changed: Condvar,
}

impl ReadyQueue {
    const fn new() -> Self {
        Self {
            state: Mutex::new(QueueState {
                ready: VecDeque::new(),
                closed: false,
            }),
            changed: Condvar::new(),
        }
    }

    fn push(&self, index: usize, target: String, executable: PathBuf) {
        let mut state = lock_unpoisoned(&self.state);
        state.ready.push_back((index, target, executable));
        self.changed.notify_one();
    }

    fn pop(&self, abort: &AtomicBool) -> Option<(usize, String, PathBuf)> {
        let mut state = lock_unpoisoned(&self.state);
        loop {
            if abort.load(Ordering::Acquire) {
                return None;
            }
            if let Some(item) = state.ready.pop_front() {
                self.changed.notify_all();
                return Some(item);
            }
            if state.closed {
                return None;
            }
            state = match self.changed.wait(state) {
                Ok(guard) => guard,
                Err(poisoned) => poisoned.into_inner(),
            };
        }
    }

    fn wait_for_low_water(&self, max_queued: usize, abort: &AtomicBool) -> bool {
        let mut state = lock_unpoisoned(&self.state);
        loop {
            if abort.load(Ordering::Acquire) {
                return false;
            }
            if state.ready.len() <= max_queued {
                return true;
            }
            state = match self.changed.wait(state) {
                Ok(guard) => guard,
                Err(poisoned) => poisoned.into_inner(),
            };
        }
    }

    fn close(&self) {
        let mut state = lock_unpoisoned(&self.state);
        state.closed = true;
        self.changed.notify_all();
    }

    fn wake_all(&self) {
        let _state = lock_unpoisoned(&self.state);
        self.changed.notify_all();
    }
}

fn parse_bench_artifact(
    line: &str,
    expected: &BTreeMap<String, usize>,
) -> Result<Option<(usize, String, PathBuf)>> {
    let message: Value = serde_json::from_str(line)?;
    if message["reason"] != "compiler-artifact" {
        return Ok(None);
    }
    let is_bench = message["target"]["kind"]
        .as_array()
        .is_some_and(|kinds| kinds.iter().any(|kind| kind == "bench"));
    if !is_bench {
        return Ok(None);
    }
    let Some(name) = message["target"]["name"].as_str() else {
        return Ok(None);
    };
    let Some(&index) = expected.get(name) else {
        return Ok(None);
    };
    let Some(executable) = message["executable"].as_str() else {
        return Ok(None);
    };
    Ok(Some((index, name.to_owned(), PathBuf::from(executable))))
}

#[expect(
    clippy::too_many_arguments,
    reason = "batch compilation threads paths, manifest settings, queue, and abort state"
)]
fn compile_batch(
    root: &Path,
    directory: &Path,
    package: &str,
    features: &[String],
    build_jobs: usize,
    batch: &[(usize, String)],
    queue: &ReadyQueue,
    abort: &AtomicBool,
) -> Result<()> {
    let log = directory.join("build.log");
    let mut command = Command::new("cargo");
    command.current_dir(root).args([
        "bench",
        "--offline",
        "--locked",
        "--no-run",
        "--message-format=json",
        "--jobs",
        &build_jobs.to_string(),
        "-p",
        package,
    ]);
    let mut expected = BTreeMap::new();
    for (index, target) in batch {
        command.args(["--bench", target]);
        expected.insert(target.clone(), *index);
    }
    if !features.is_empty() {
        command.arg("--features").arg(features.join(","));
    }
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(File::create(&log)?)
        .spawn()?;
    let stdout = child
        .stdout
        .take()
        .ok_or("cargo stdout pipe is unavailable")?;
    let mut produced = BTreeMap::<String, PathBuf>::new();
    for line in BufReader::new(stdout).lines() {
        if abort.load(Ordering::Acquire) {
            let _ = child.kill();
            let _ = child.wait();
            return Ok(());
        }
        let line = line?;
        if let Some((index, name, executable)) = parse_bench_artifact(&line, &expected)? {
            if let Some(previous) = produced.insert(name.clone(), executable.clone()) {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!(
                    "expected one executable for {name}: [{previous:?}, {executable:?}]"
                )
                .into());
            }
            queue.push(index, name, executable);
        }
    }
    let status = child.wait()?;
    if abort.load(Ordering::Acquire) {
        return Ok(());
    }
    if !status.success() {
        return Err(format!("build batch failed ({status}); see {}", log.display()).into());
    }
    let missing = expected
        .keys()
        .filter(|name| !produced.contains_key(*name))
        .cloned()
        .collect::<Vec<_>>();
    if !missing.is_empty() {
        return Err(format!(
            "missing benchmark executable(s): {}; see {}",
            missing.join(", "),
            log.display()
        )
        .into());
    }
    Ok(())
}

struct Measured {
    target: String,
    cases: Vec<String>,
    environment: Environment,
    report_sha256: String,
}

enum WorkerEvent {
    Measured(Measured),
    Error(String),
}

fn measure_target(
    root: &Path,
    directory: &Path,
    config: &Config,
    target: &str,
    executable: &Path,
) -> Result<Measured> {
    let cases = registry(executable, root)?;
    let log_path = directory.join(format!("{target}.log"));
    let log = File::create(&log_path)?;
    let mut command = Command::new(executable);
    command
        .current_dir(root)
        .args(["--no-baseline", "--output"])
        .arg(directory.join("reports").join(target))
        .args(["--timeout", &config.timeout]);
    for engine in &config.engines {
        command.arg(format!("--{engine}"));
    }
    let status = command
        .stdin(Stdio::null())
        .stdout(log.try_clone()?)
        .stderr(log)
        .status()?;
    if !status.success() {
        return Err(format!(
            "measurement {target} failed ({status}); see {}",
            log_path.display()
        )
        .into());
    }
    let path = report_path(directory, target);
    let report: Report = read_json(&path)?;
    check_report(&report, &cases, config)?;
    let report_sha256 = file_digest(&path)?;
    Ok(Measured {
        target: target.to_owned(),
        cases,
        environment: report.metadata.environment,
        report_sha256,
    })
}

fn registry(executable: &Path, root: &Path) -> Result<Vec<String>> {
    let listing = output(
        Command::new(executable)
            .current_dir(root)
            .args(["--allocations", "--list"]),
    )?;
    let mut cases = BTreeSet::new();
    for case in listing
        .lines()
        .filter_map(|line| line.strip_suffix(": benchmark"))
    {
        if case.is_empty() || !cases.insert(case.to_owned()) {
            return Err(format!("empty or duplicate benchmark identity: {case:?}").into());
        }
    }
    if cases.is_empty() {
        return Err(format!("{} listed no benchmark cases", executable.display()).into());
    }
    Ok(cases.into_iter().collect())
}

fn check_report(report: &Report, cases: &[String], config: &Config) -> Result<()> {
    if report.schema_version != 9 {
        return Err(format!(
            "unsupported metabench schema {}; expected 9",
            report.schema_version
        )
        .into());
    }
    let measured = report
        .metadata
        .measured_backends
        .iter()
        .collect::<BTreeSet<_>>();
    if measured.len() != report.metadata.measured_backends.len()
        || measured != config.engines.iter().collect::<BTreeSet<_>>()
    {
        return Err("report does not contain every requested measurement engine".into());
    }
    let expected = cases.iter().collect::<BTreeSet<_>>();
    if expected.is_empty() || expected.len() != cases.len() {
        return Err("benchmark registry must be nonempty and unique".into());
    }
    let mut actual = BTreeSet::new();
    for entry in &report.entries {
        if !actual.insert(&entry.identity) || !expected.contains(&entry.identity) {
            return Err(format!("duplicate or unexpected report case {}", entry.identity).into());
        }
        for result in entry.results.values() {
            if result.metrics.is_empty() {
                return Err(format!("empty metrics for {}", entry.identity).into());
            }
            for metric in result.metrics.values() {
                metric.number()?;
                if !matches!(
                    metric.direction.as_str(),
                    "lower_is_better" | "higher_is_better" | "unknown"
                ) {
                    return Err("unknown metric direction".into());
                }
            }
        }
        for engine in &config.engines {
            let (source, required): (&str, &[&str]) = match engine.as_str() {
                "gungraun" => ("gungraun.callgrind", &["Ir"]),
                "allocations" => ("alloc_tracker", &["Allocations", "Allocated bytes"]),
                _ => return Err("unsupported measurement engine".into()),
            };
            for name in required {
                let metric = entry
                    .results
                    .get(source)
                    .and_then(|result| result.metrics.get(*name))
                    .ok_or_else(|| format!("{} is missing {source}/{name}", entry.identity))?;
                if metric.direction != "lower_is_better" || metric.value.as_u64().is_none() {
                    return Err(
                        format!("invalid counter {source}/{name} for {}", entry.identity).into(),
                    );
                }
            }
        }
    }
    if actual != expected {
        return Err("report is missing registered benchmark cases".into());
    }
    Ok(())
}

fn report_path(directory: &Path, target: &str) -> PathBuf {
    directory.join("reports").join(format!("{target}.json"))
}

fn load_snapshot(directory: &Path, complete: bool) -> Result<Manifest> {
    let manifest: Manifest = read_json(&directory.join("manifest.json"))?;
    valid_name(&manifest.name)?;
    manifest.config.validate()?;
    if manifest.schema_version != 1 || manifest.captures.is_empty() {
        return Err("invalid snapshot manifest".into());
    }
    let suite = manifest
        .suite
        .iter()
        .map(|target| target.name.as_str())
        .collect::<BTreeSet<_>>();
    if suite.len() != manifest.suite.len()
        || manifest
            .captures
            .keys()
            .any(|name| !suite.contains(name.as_str()))
        || (manifest.full_suite && suite.len() != manifest.captures.len())
        || (complete && !manifest.complete)
    {
        return Err("snapshot is incomplete or has inconsistent suite coverage".into());
    }
    for (name, capture) in &manifest.captures {
        valid_name(name)?;
        if name != &capture.target.name
            || !manifest.suite.contains(&capture.target)
            || capture.cases.iter().collect::<BTreeSet<_>>().len() != capture.cases.len()
        {
            return Err("invalid benchmark capture manifest".into());
        }
        if let Some(expected) = &capture.report_sha256 {
            let path = report_path(directory, name);
            if file_digest(&path)? != *expected {
                return Err(format!("report checksum mismatch: {}", path.display()).into());
            }
            let report: Report = read_json(&path)?;
            check_report(&report, &capture.cases, &manifest.config)?;
            if manifest.environment.as_ref() != Some(&report.metadata.environment) {
                return Err("snapshot contains mixed measurement environments".into());
            }
        } else if complete {
            return Err(format!("snapshot is missing {name}").into());
        }
    }
    Ok(manifest)
}

#[expect(
    clippy::too_many_arguments,
    reason = "CLI record options stay explicit at the top-level entry point"
)]
fn record(
    root: &Path,
    store: &Path,
    config: Config,
    name: &str,
    selected: &[String],
    resume: bool,
    jobs: usize,
    build_jobs: usize,
) -> Result<()> {
    valid_name(name)?;
    let suite = discover(root, &config)?;
    let selected = selected.iter().collect::<BTreeSet<_>>();
    if selected
        .iter()
        .any(|name| !suite.iter().any(|target| &target.name == *name))
    {
        return Err("selection contains an unknown or excluded benchmark target".into());
    }
    let features = config
        .features
        .iter()
        .cloned()
        .chain(
            suite
                .iter()
                .flat_map(|target| target.required_features.iter().cloned()),
        )
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    let captures = suite
        .iter()
        .filter(|target| selected.is_empty() || selected.contains(&target.name))
        .map(|target| {
            (
                target.name.clone(),
                Capture {
                    target: target.clone(),
                    cases: Vec::new(),
                    report_sha256: None,
                },
            )
        })
        .collect::<BTreeMap<_, _>>();
    let captured_source = source(root)?;
    let versions = tools(root, &config)?;
    let environment = build_environment();
    let directory = store.join("runs").join(name);
    let mut manifest = if resume {
        let previous = load_snapshot(&directory, false)?;
        if previous.source != captured_source
            || previous.config != config
            || previous.features != features
            || previous.tools != versions
            || previous.build_environment != environment
            || previous.suite != suite
            || previous.captures.keys().ne(captures.keys())
        {
            return Err(
                "cannot resume: source, configuration, environment, or selection changed".into(),
            );
        }
        previous
    } else {
        fs::create_dir_all(store.join("runs"))?;
        fs::create_dir(&directory).map_err(|error| {
            format!(
                "cannot create {}: {error}; use a new name or --resume",
                directory.display()
            )
        })?;
        fs::create_dir(directory.join("reports"))?;
        let manifest = Manifest {
            schema_version: 1,
            name: name.to_owned(),
            config,
            features,
            source: captured_source,
            tools: versions,
            build_environment: environment,
            environment: None,
            full_suite: captures.len() == suite.len(),
            suite,
            captures,
            complete: false,
        };
        write_json(&directory.join("manifest.json"), &manifest)?;
        manifest
    };
    let targets = manifest.captures.keys().cloned().collect::<Vec<_>>();
    let total = targets.len();
    let mut pending = Vec::new();
    let mut completed = 0usize;
    for (index, target) in targets.iter().enumerate() {
        if manifest.captures[target].report_sha256.is_some() {
            completed += 1;
            println!("Reuse {target} ({}/{total})", index + 1);
        } else {
            pending.push((index + 1, target.clone()));
        }
    }
    if !pending.is_empty() {
        if source(root)? != manifest.source {
            return Err("source changed during capture; start a new snapshot".into());
        }
        let worker_count = jobs.min(pending.len());
        let batch_size = jobs.max(1);
        let low_water = jobs / 2;
        println!(
            "Recording {} pending target(s) with {worker_count} measurement worker(s) and {build_jobs} Cargo build job(s)",
            pending.len()
        );
        let queue = ReadyQueue::new();
        let abort = AtomicBool::new(false);
        let (done_tx, done_rx) = mpsc::channel::<WorkerEvent>();
        let package = manifest.config.package.clone();
        let features = manifest.features.clone();
        let measure_config = manifest.config.clone();
        let mut first_error = None::<String>;
        thread::scope(|scope| {
            let compiler_tx = done_tx.clone();
            let pending_ref = &pending;
            let queue_ref = &queue;
            let abort_ref = &abort;
            let directory_ref = &directory;
            let package_ref = &package;
            let features_ref = &features;
            let measure_config_ref = &measure_config;
            scope.spawn(move || {
                for (batch_index, batch) in pending_ref.chunks(batch_size).enumerate() {
                    if batch_index > 0 && !queue_ref.wait_for_low_water(low_water, abort_ref) {
                        break;
                    }
                    if let Err(error) = compile_batch(
                        root,
                        directory_ref,
                        package_ref,
                        features_ref,
                        build_jobs,
                        batch,
                        queue_ref,
                        abort_ref,
                    ) {
                        abort_ref.store(true, Ordering::Release);
                        let _ = compiler_tx.send(WorkerEvent::Error(error.to_string()));
                        break;
                    }
                }
                queue_ref.close();
            });
            for _ in 0..worker_count {
                let worker_tx = done_tx.clone();
                scope.spawn(move || {
                    while let Some((index, target, executable)) = queue_ref.pop(abort_ref) {
                        println!("Record {target} ({index}/{total})");
                        match measure_target(
                            root,
                            directory_ref,
                            measure_config_ref,
                            &target,
                            &executable,
                        ) {
                            Ok(measured) => {
                                if worker_tx.send(WorkerEvent::Measured(measured)).is_err() {
                                    break;
                                }
                            }
                            Err(error) => {
                                abort_ref.store(true, Ordering::Release);
                                queue_ref.wake_all();
                                let _ = worker_tx.send(WorkerEvent::Error(error.to_string()));
                                break;
                            }
                        }
                    }
                });
            }
            drop(done_tx);
            let mut remaining = pending.len();
            while remaining > 0 {
                let Ok(event) = done_rx.recv() else {
                    if first_error.is_none() {
                        first_error =
                            Some("worker pool stopped before completing all targets".into());
                    }
                    break;
                };
                match event {
                    WorkerEvent::Error(message) => {
                        abort.store(true, Ordering::Release);
                        queue.wake_all();
                        first_error = Some(message);
                        break;
                    }
                    WorkerEvent::Measured(measured) => {
                        if let Some(environment) = &manifest.environment {
                            if *environment != measured.environment {
                                abort.store(true, Ordering::Release);
                                queue.wake_all();
                                first_error =
                                    Some("measurement environment changed during capture".into());
                                break;
                            }
                        } else {
                            manifest.environment = Some(measured.environment);
                        }
                        match source(root) {
                            Ok(current_source) if current_source == manifest.source => {}
                            Ok(_) => {
                                abort.store(true, Ordering::Release);
                                queue.wake_all();
                                first_error = Some(
                                    "source changed during measurement; start a new snapshot"
                                        .into(),
                                );
                                break;
                            }
                            Err(error) => {
                                abort.store(true, Ordering::Release);
                                queue.wake_all();
                                first_error = Some(error.to_string());
                                break;
                            }
                        }
                        let Some(capture) = manifest.captures.get_mut(&measured.target) else {
                            abort.store(true, Ordering::Release);
                            queue.wake_all();
                            first_error = Some("capture disappeared".into());
                            break;
                        };
                        capture.cases = measured.cases;
                        capture.report_sha256 = Some(measured.report_sha256);
                        if let Err(error) = write_json(&directory.join("manifest.json"), &manifest)
                        {
                            abort.store(true, Ordering::Release);
                            queue.wake_all();
                            first_error = Some(error.to_string());
                            break;
                        }
                        completed += 1;
                        remaining -= 1;
                        println!("Complete {} ({completed}/{total})", measured.target);
                    }
                }
            }
            drop(done_rx);
        });
        if let Some(error) = first_error {
            return Err(error.into());
        }
    }
    manifest.complete = true;
    write_json(&directory.join("manifest.json"), &manifest)?;
    load_snapshot(&directory, true)?;
    println!(
        "Recorded {} targets in {}{}",
        targets.len(),
        directory.display(),
        if manifest.full_suite {
            ""
        } else {
            " (targeted capture; cannot promote)"
        }
    );
    Ok(())
}

fn partial(store: &Path, source_name: &str, name: &str) -> Result<()> {
    valid_name(source_name)?;
    valid_name(name)?;
    let source_dir = store.join("runs").join(source_name);
    let mut manifest = load_snapshot(&source_dir, false)?;
    manifest
        .captures
        .retain(|_, capture| capture.report_sha256.is_some());
    if manifest.captures.is_empty() {
        return Err("source has no completed benchmark targets".into());
    }
    if manifest.captures.len() == manifest.suite.len() {
        return Err("source already has full-suite results; promote it instead".into());
    }
    manifest.name = name.to_owned();
    manifest.complete = true;
    manifest.full_suite = false;
    let directory = store.join("runs").join(name);
    fs::create_dir(&directory)?;
    fs::create_dir(directory.join("reports"))?;
    for target in manifest.captures.keys() {
        fs::copy(
            report_path(&source_dir, target),
            report_path(&directory, target),
        )?;
    }
    write_json(&directory.join("manifest.json"), &manifest)?;
    load_snapshot(&directory, true)?;
    println!(
        "Extracted partial capture: {}/{} targets in {}",
        manifest.captures.len(),
        manifest.suite.len(),
        directory.display()
    );
    Ok(())
}

fn current(store: &Path, manifest: &Manifest) -> Result<Option<Approved>> {
    let path = store.join("current.json");
    match fs::metadata(&path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
        Ok(_) => {}
    }
    let index: Index = read_json(&path)?;
    if index.schema_version != 1 {
        return Err("unsupported approved-baseline index".into());
    }
    if !manifest.full_suite
        && let Some(approved) = index.partial_profiles.get(&manifest.partial_profile_key()?)
    {
        return Ok(Some(approved.clone()));
    }
    Ok(index.profiles.get(&manifest.profile_key()?).cloned())
}

fn approved_manifest(store: &Path, approved: &Approved) -> Result<Manifest> {
    valid_name(&approved.name)?;
    let directory = store.join("snapshots").join(&approved.name);
    if file_digest(&directory.join("manifest.json"))? != approved.manifest_sha256 {
        return Err("approved baseline manifest checksum mismatch".into());
    }
    load_snapshot(&directory, true)
}

fn shifted(previous: f64, current: f64) -> Option<f64> {
    (previous != 0.0).then(|| (current - previous) / previous * 100.0)
}

fn metric_shift(previous: &Metric, current: &Metric) -> Result<Option<f64>> {
    // Subtract integer counters before conversion so small changes remain visible.
    if let (Some(old), Some(new)) = (previous.value.as_u64(), current.value.as_u64()) {
        return Ok((old != 0).then(|| {
            let delta = if new >= old {
                (new - old) as f64
            } else {
                -((old - new) as f64)
            };
            delta / old as f64 * 100.0
        }));
    }
    Ok(shifted(previous.number()?, current.number()?))
}

fn regression(previous: &Metric, current: &Metric, threshold: f64) -> Result<bool> {
    let old = previous.number()?;
    let new = current.number()?;
    // Compare integers before converting to floating point, including zero-to-one.
    let increased = match (previous.value.as_u64(), current.value.as_u64()) {
        (Some(old), Some(new)) => new > old,
        _ => new > old,
    };
    Ok(increased
        && (old == 0.0
            || threshold == 0.0
            || metric_shift(previous, current)?.ok_or("missing nonzero percentage")? > threshold))
}

type MetricKey = (String, String, String);

fn metric_index(report: &Report) -> BTreeMap<MetricKey, &Metric> {
    report
        .entries
        .iter()
        .flat_map(|entry| {
            entry.results.iter().flat_map(move |(engine, result)| {
                result.metrics.iter().map(move |(name, metric)| {
                    (
                        (entry.identity.clone(), engine.clone(), name.clone()),
                        metric,
                    )
                })
            })
        })
        .collect()
}

fn counterpart(case: &str) -> Option<String> {
    let plain = case
        .split('/')
        .map(|part| part.strip_suffix("_competitive").unwrap_or(part))
        .collect::<Vec<_>>()
        .join("/");
    (plain != case).then_some(plain)
}

fn ratio(ours: f64, competitor: f64) -> Option<f64> {
    (competitor != 0.0).then(|| ours / competitor)
}

fn compare_snapshots(candidate_dir: &Path, baseline_dir: &Path) -> Result<Comparison> {
    let candidate = load_snapshot(candidate_dir, true)?;
    let baseline = load_snapshot(baseline_dir, true)?;
    if candidate.profile_key()? != baseline.profile_key()? {
        return Err("incompatible compiler, dependencies, flags, CPU, features, or measurement engines; select a compatible baseline or record a new one".into());
    }
    let mut result = Comparison {
        candidate: candidate.name.clone(),
        baseline: baseline.name.clone(),
        issues: Vec::new(),
        changes: Vec::new(),
        competitive_ratios: Vec::new(),
    };
    if candidate.source.workloads_sha256 != baseline.source.workloads_sha256 {
        result.issues.push(
            "benchmark definitions or inputs changed; measurements require explicit review"
                .to_owned(),
        );
    }
    for target in candidate
        .captures
        .keys()
        .chain(baseline.captures.keys())
        .collect::<BTreeSet<_>>()
    {
        if !candidate.captures.contains_key(target) {
            if candidate.full_suite || !baseline.full_suite {
                result.issues.push(format!("removed target {target}"));
            }
            continue;
        }
        if !baseline.captures.contains_key(target) {
            result.issues.push(format!("new target {target}"));
            continue;
        }
        let new: Report = read_json(&report_path(candidate_dir, target))?;
        let old: Report = read_json(&report_path(baseline_dir, target))?;
        let new = metric_index(&new);
        let old = metric_index(&old);
        for key in new.keys().chain(old.keys()).collect::<BTreeSet<_>>() {
            let (case, engine, name) = key;
            let (Some(current), Some(previous)) = (new.get(key), old.get(key)) else {
                result
                    .issues
                    .push(format!("changed coverage {target}/{case}/{engine}/{name}"));
                continue;
            };
            if current.unit != previous.unit || current.direction != previous.direction {
                result.issues.push(format!(
                    "incompatible metric {target}/{case}/{engine}/{name}"
                ));
                continue;
            }
            if let Some(threshold) = candidate.config.threshold(engine, name) {
                result.changes.push(Change {
                    target: target.clone(),
                    case: case.clone(),
                    engine: engine.clone(),
                    metric: name.clone(),
                    previous: previous.value.clone(),
                    current: current.value.clone(),
                    change_percent: metric_shift(previous, current)?,
                    regressed: regression(previous, current, threshold)?,
                });
                if let Some(plain) = counterpart(case) {
                    let plain_key = (plain.clone(), engine.clone(), name.clone());
                    if let (Some(ours), Some(prior_ours)) =
                        (new.get(&plain_key), old.get(&plain_key))
                    {
                        result.competitive_ratios.push(CompetitiveRatio {
                            target: target.clone(),
                            case: plain,
                            engine: engine.clone(),
                            metric: name.clone(),
                            previous_regexity_over_regex: ratio(
                                prior_ours.number()?,
                                previous.number()?,
                            ),
                            current_regexity_over_regex: ratio(ours.number()?, current.number()?),
                        });
                    } else {
                        result.issues.push(format!(
                            "unpaired competitive case {target}/{case}/{engine}/{name}"
                        ));
                    }
                }
            }
        }
    }
    if result.changes.is_empty() {
        result
            .issues
            .push("no comparable instruction or allocation measurements".to_owned());
    }
    Ok(result)
}

fn comparison(store: &Path, name: &str, baseline_name: Option<&str>) -> Result<Comparison> {
    let directory = store.join("runs").join(name);
    let manifest = load_snapshot(&directory, true)?;
    let baseline = match baseline_name {
        Some(name) => {
            valid_name(name)?;
            let approved = store.join("snapshots").join(name);
            if approved.try_exists()? {
                approved
            } else {
                store.join("runs").join(name)
            }
        }
        None => {
            let approved = current(store, &manifest)?.ok_or("no approved baseline for this environment and target scope; promote a compatible capture or use --baseline NAME")?;
            approved_manifest(store, &approved)?;
            store.join("snapshots").join(approved.name)
        }
    };
    let result = compare_snapshots(&directory, &baseline)?;
    write_json(&directory.join("comparison.json"), &result)?;
    for issue in &result.issues {
        println!("REVIEW: {issue}");
    }
    for change in result.changes.iter().filter(|change| change.regressed) {
        println!(
            "REGRESSED: {}/{}/{}/{}: {} -> {}",
            change.target,
            change.case,
            change.engine,
            change.metric,
            change.previous,
            change.current
        );
    }
    println!(
        "{}: {} gated metrics, {} regressions, {} coverage or workload issues. {} competitive ratios. Report: {}",
        if result.passed() { "PASS" } else { "FAIL" },
        result.changes.len(),
        result
            .changes
            .iter()
            .filter(|change| change.regressed)
            .count(),
        result.issues.len(),
        result.competitive_ratios.len(),
        directory.join("comparison.json").display()
    );
    Ok(result)
}

fn promote(store: &Path, name: &str, accept: bool, allow_partial: bool) -> Result<()> {
    let candidate_dir = store.join("runs").join(name);
    let manifest = load_snapshot(&candidate_dir, true)?;
    if !manifest.full_suite && !allow_partial {
        return Err(
            "targeted captures require --partial and cannot replace the full-suite baseline".into(),
        );
    }
    if manifest.full_suite && allow_partial {
        return Err("--partial requires a partial capture".into());
    }
    if let Some(approved) = current(store, &manifest)? {
        approved_manifest(store, &approved)?;
        let result = comparison(store, name, None)?;
        if !result.passed() && !accept {
            return Err(
                "promotion requires --accept-regressions after reviewing the comparison".into(),
            );
        }
    }
    let snapshots = store.join("snapshots");
    fs::create_dir_all(&snapshots)?;
    let destination = snapshots.join(name);
    if destination.exists() {
        return Err("approved snapshots are immutable; use a new capture name".into());
    }
    let staging = snapshots.join(format!(".{name}-{}", std::process::id()));
    fs::create_dir(&staging)?;
    fs::create_dir(staging.join("reports"))?;
    for target in manifest.captures.keys() {
        fs::copy(
            report_path(&candidate_dir, target),
            report_path(&staging, target),
        )?;
    }
    fs::copy(
        candidate_dir.join("manifest.json"),
        staging.join("manifest.json"),
    )?;
    load_snapshot(&staging, true)?;
    fs::rename(&staging, &destination)?;
    let path = store.join("current.json");
    let mut index: Index = if path.exists() {
        read_json(&path)?
    } else {
        Index {
            schema_version: 1,
            profiles: BTreeMap::new(),
            partial_profiles: BTreeMap::new(),
        }
    };
    if index.schema_version != 1 {
        return Err("unsupported approved-baseline index".into());
    }
    let approved = Approved {
        name: name.to_owned(),
        manifest_sha256: file_digest(&destination.join("manifest.json"))?,
    };
    if manifest.full_suite {
        index.profiles.insert(manifest.profile_key()?, approved);
    } else {
        index
            .partial_profiles
            .insert(manifest.partial_profile_key()?, approved);
    }
    write_json(&path, &index)?;
    println!(
        "Approved {} ({}/{} targets{}). Snapshot data and current.json are ready to check in.",
        destination.display(),
        manifest.captures.len(),
        manifest.suite.len(),
        if manifest.full_suite { "" } else { ", partial" }
    );
    Ok(())
}

fn execute(args: &[String]) -> Result<i32> {
    if args.is_empty() || matches!(args[0].as_str(), "--help" | "-h") {
        print!("{HELP}");
        return Ok(0);
    }
    let root = repository()?;
    let store = root.join("perf_baselines");
    let config: Config = read_json(&store.join("config.json"))?;
    config.validate()?;
    if args[0] == "list" {
        if args.len() != 1 {
            return Err("list takes no arguments".into());
        }
        let suite = discover(&root, &config)?;
        for target in &suite {
            println!(
                "{}{}",
                target.name,
                if target.required_features.is_empty() {
                    String::new()
                } else {
                    format!(" (requires {})", target.required_features.join(","))
                }
            );
        }
        println!(
            "{} workload targets; {} excluded utility targets",
            suite.len(),
            config.excluded_targets.len()
        );
        return Ok(0);
    }
    let name = args.get(1).ok_or("snapshot name is required")?;
    valid_name(name)?;
    let _lock = StoreLock::acquire(&store)?;
    if args[0] == "partial" {
        if args.len() != 3 {
            return Err("partial requires SOURCE and NAME".into());
        }
        partial(&store, name, &args[2])?;
        return Ok(0);
    }
    let mut selected = Vec::new();
    let mut resume = false;
    let mut jobs = None;
    let mut build_jobs = None;
    let mut baseline = None;
    let mut accept = false;
    let mut allow_partial = false;
    let mut index = 2;
    while index < args.len() {
        match (args[0].as_str(), args[index].as_str()) {
            ("record", "--bench") => {
                index += 1;
                selected.push(args.get(index).ok_or("--bench requires a target")?.clone());
            }
            ("record", "--resume") if !resume => resume = true,
            ("record", "--jobs") if jobs.is_none() => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or("--jobs requires a positive integer")?;
                jobs = Some(parse_positive_usize("--jobs", value)?);
            }
            ("record", "--build-jobs") if build_jobs.is_none() => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or("--build-jobs requires a positive integer")?;
                build_jobs = Some(parse_positive_usize("--build-jobs", value)?);
            }
            ("compare", "--baseline") if baseline.is_none() => {
                index += 1;
                baseline = Some(
                    args.get(index)
                        .ok_or("--baseline requires a name")?
                        .as_str(),
                );
            }
            ("promote", "--accept-regressions") if !accept => accept = true,
            ("promote", "--partial") if !allow_partial => allow_partial = true,
            _ => return Err(format!("unknown or repeated argument {}", args[index]).into()),
        }
        index += 1;
    }
    match args[0].as_str() {
        "record" => {
            let jobs = jobs.unwrap_or_else(default_jobs);
            let build_jobs = build_jobs.unwrap_or_else(|| default_build_jobs(jobs));
            record(
                &root, &store, config, name, &selected, resume, jobs, build_jobs,
            )?;
        }
        "compare" => {
            return Ok(if comparison(&store, name, baseline)?.passed() {
                0
            } else {
                1
            });
        }
        "promote" => promote(&store, name, accept, allow_partial)?,
        _ => return Err(format!("unknown command {}", args[0]).into()),
    }
    Ok(0)
}

fn main() {
    let args = env::args().skip(1).collect::<Vec<_>>();
    match execute(&args) {
        Ok(code) => std::process::exit(code),
        Err(error) => {
            eprintln!("baseline: {error}");
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    struct Fixture(PathBuf);
    impl Fixture {
        fn new() -> Self {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let path = env::temp_dir().join(format!(
                "regexity-baseline-test-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&path).unwrap();
            Self(path)
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }

    fn config() -> Config {
        Config {
            schema_version: 1,
            package: "regexity".into(),
            features: vec![],
            engines: vec!["gungraun".into(), "allocations".into()],
            timeout: "30m".into(),
            instruction_threshold_percent: 1.0,
            allocation_threshold_percent: 0.0,
            excluded_targets: BTreeMap::new(),
        }
    }

    fn report(ir: u64, allocations: u64) -> Value {
        serde_json::json!({
            "schema_version": 9,
            "metadata": {
                "target_triple": "x86_64-unknown-linux-gnu", "rustc_version": "test compiler",
                "host_cpu": "test CPU", "profile": "release", "compiler_flags": null,
                "measured_backends": ["gungraun", "allocations"]
            },
            "entries": (["dictionary", "dictionary_competitive"].map(|case| serde_json::json!({
                "identity": format!("literal_set/{case}"),
                "results": {
                    "gungraun.callgrind": {"metrics": {"Ir": {
                        "value": ir, "unit": null, "direction": "lower_is_better"
                    }}},
                    "alloc_tracker": {"metrics": {
                        "Allocations": {"value": allocations, "unit": null, "direction": "lower_is_better"},
                        "Allocated bytes": {"value": allocations * 8, "unit": null, "direction": "lower_is_better"}
                    }}
                }
            })))
        })
    }

    fn snapshot(store: &Path, name: &str, ir: u64, allocations: u64, full: bool) -> PathBuf {
        let directory = store.join("runs").join(name);
        fs::create_dir_all(directory.join("reports")).unwrap();
        let value = report(ir, allocations);
        let path = report_path(&directory, "literal_set");
        write_json(&path, &value).unwrap();
        let report: Report = serde_json::from_value(value).unwrap();
        let target = Target {
            name: "literal_set".into(),
            required_features: vec![],
        };
        let manifest = Manifest {
            schema_version: 1,
            name: name.into(),
            config: config(),
            features: vec![],
            source: Source {
                commit: "test".into(),
                tree_sha256: name.into(),
                workloads_sha256: "same".into(),
            },
            tools: BTreeMap::new(),
            build_environment: BTreeMap::new(),
            environment: Some(report.metadata.environment),
            suite: vec![target.clone()],
            captures: BTreeMap::from([(
                "literal_set".into(),
                Capture {
                    target,
                    cases: vec![
                        "literal_set/dictionary".into(),
                        "literal_set/dictionary_competitive".into(),
                    ],
                    report_sha256: Some(file_digest(&path).unwrap()),
                },
            )]),
            complete: true,
            full_suite: full,
        };
        write_json(&directory.join("manifest.json"), &manifest).unwrap();
        directory
    }

    #[test]
    fn rejects_partial_duplicate_missing_and_invalid_engine_results() {
        let cases = vec![
            "literal_set/dictionary".into(),
            "literal_set/dictionary_competitive".into(),
        ];
        for mutation in 0..6 {
            let mut value = report(100, 0);
            match mutation {
                0 => {
                    value["metadata"]["measured_backends"] = serde_json::json!(["gungraun"]);
                }
                1 => {
                    value["entries"].as_array_mut().unwrap().pop();
                }
                2 => {
                    value["entries"][1] = value["entries"][0].clone();
                }
                3 => {
                    value["entries"][0]["results"]
                        .as_object_mut()
                        .unwrap()
                        .remove("alloc_tracker");
                }
                4 => {
                    value["entries"][0]["results"]["gungraun.callgrind"]["metrics"]["Ir"]["value"] =
                        serde_json::json!(-1);
                }
                5 => {
                    value["schema_version"] = serde_json::json!(8);
                }
                _ => unreachable!(),
            }
            let parsed = serde_json::from_value(value).unwrap();
            assert!(
                check_report(&parsed, &cases, &config()).is_err(),
                "{mutation}"
            );
        }
    }

    #[test]
    fn percentages_do_not_hide_zero_to_one_or_large_integer_allocation_regressions() {
        let metric = |value| Metric {
            value: Number::from(value),
            unit: None,
            direction: "lower_is_better".into(),
        };
        assert!(regression(&metric(0_u64), &metric(1), 100.0).unwrap());
        assert!(regression(&metric(u64::MAX - 1), &metric(u64::MAX), 0.0).unwrap());
        assert!(regression(&metric(u64::MAX - 1), &metric(u64::MAX), 1e-18).unwrap());
        assert!(!regression(&metric(100), &metric(101), 1.0).unwrap());
        assert!(regression(&metric(100), &metric(102), 1.0).unwrap());
    }

    #[test]
    fn comparison_detects_regressions_without_competitive_ratios_hiding_them() {
        let fixture = Fixture::new();
        let old = snapshot(&fixture.0, "old", 100, 0, true);
        let new = snapshot(&fixture.0, "new", 110, 1, true);
        let comparison = compare_snapshots(&new, &old).unwrap();
        assert!(!comparison.passed());
        assert_eq!(
            comparison
                .changes
                .iter()
                .filter(|change| change.regressed)
                .count(),
            6
        );
        let ratio = comparison
            .competitive_ratios
            .iter()
            .find(|ratio| ratio.metric == "Ir")
            .unwrap();
        assert_eq!(ratio.previous_regexity_over_regex, Some(1.0));
        assert_eq!(ratio.current_regexity_over_regex, Some(1.0));
    }

    #[test]
    fn promotion_preserves_the_approved_pointer_until_explicit_acceptance() {
        let fixture = Fixture::new();
        snapshot(&fixture.0, "old", 100, 0, true);
        promote(&fixture.0, "old", false, false).unwrap();
        let pointer = fs::read(fixture.0.join("current.json")).unwrap();
        snapshot(&fixture.0, "new", 110, 0, true);
        assert!(promote(&fixture.0, "new", false, false).is_err());
        assert_eq!(fs::read(fixture.0.join("current.json")).unwrap(), pointer);
        promote(&fixture.0, "new", true, false).unwrap();
        assert_ne!(fs::read(fixture.0.join("current.json")).unwrap(), pointer);
        assert!(promote(&fixture.0, "new", true, false).is_err());
    }

    #[test]
    fn rejects_targeted_promotion_and_tampered_reports_or_manifests() {
        let fixture = Fixture::new();
        let directory = snapshot(&fixture.0, "subset", 100, 0, false);
        assert!(promote(&fixture.0, "subset", true, false).is_err());
        fs::write(report_path(&directory, "literal_set"), b"{}").unwrap();
        assert!(load_snapshot(&directory, true).is_err());
        let directory = snapshot(&fixture.0, "approved", 100, 0, true);
        promote(&fixture.0, "approved", false, false).unwrap();
        let manifest = load_snapshot(&directory, true).unwrap();
        let approved = current(&fixture.0, &manifest).unwrap().unwrap();
        fs::write(fixture.0.join("snapshots/approved/manifest.json"), b"{}").unwrap();
        assert!(approved_manifest(&fixture.0, &approved).is_err());
    }

    #[test]
    fn changed_workloads_metrics_and_environments_cannot_compare_green() {
        let fixture = Fixture::new();
        let old = snapshot(&fixture.0, "old", 100, 0, true);
        let new = snapshot(&fixture.0, "new", 100, 0, true);
        let path = new.join("manifest.json");
        let mut manifest = load_snapshot(&new, true).unwrap();
        manifest.source.workloads_sha256 = "changed".into();
        write_json(&path, &manifest).unwrap();
        assert!(!compare_snapshots(&new, &old).unwrap().passed());
        manifest.source.workloads_sha256 = "same".into();
        let report_path = report_path(&new, "literal_set");
        let mut report: Value = read_json(&report_path).unwrap();
        report["entries"][0]["results"]["gungraun.callgrind"]["metrics"]["Ir"]["unit"] =
            serde_json::json!("different");
        write_json(&report_path, &report).unwrap();
        manifest
            .captures
            .get_mut("literal_set")
            .unwrap()
            .report_sha256 = Some(file_digest(&report_path).unwrap());
        write_json(&path, &manifest).unwrap();
        assert!(!compare_snapshots(&new, &old).unwrap().passed());
        manifest.tools.insert("compiler".into(), "different".into());
        write_json(&path, &manifest).unwrap();
        assert!(compare_snapshots(&new, &old).is_err());
    }

    #[test]
    fn partial_extraction_preserves_source_and_rejects_tampered_reports() {
        let fixture = Fixture::new();
        let source = snapshot(&fixture.0, "source", 100, 0, true);
        let mut manifest = load_snapshot(&source, true).unwrap();
        let pending = Target {
            name: "pending".into(),
            required_features: vec![],
        };
        manifest.suite.push(pending.clone());
        manifest.captures.insert(
            pending.name.clone(),
            Capture {
                target: pending,
                cases: vec![],
                report_sha256: None,
            },
        );
        manifest.complete = false;
        write_json(&source.join("manifest.json"), &manifest).unwrap();
        let original = fs::read(source.join("manifest.json")).unwrap();
        partial(&fixture.0, "source", "subset").unwrap();
        let subset_dir = fixture.0.join("runs/subset");
        let subset = load_snapshot(&subset_dir, true).unwrap();
        assert!(!subset.full_suite);
        assert_eq!(subset.captures.len(), 1);
        assert_eq!(subset.suite.len(), 2);
        assert_eq!(subset.source, manifest.source);
        assert_eq!(fs::read(source.join("manifest.json")).unwrap(), original);
        assert_eq!(
            fs::read(report_path(&source, "literal_set")).unwrap(),
            fs::read(report_path(&subset_dir, "literal_set")).unwrap()
        );
        assert!(partial(&fixture.0, "source", "subset").is_err());
        fs::write(report_path(&source, "literal_set"), b"{}").unwrap();
        assert!(partial(&fixture.0, "source", "tampered").is_err());
        assert!(!fixture.0.join("runs/tampered").exists());
    }

    #[test]
    fn partial_promotion_is_explicit_scoped_and_keeps_regression_gates() {
        let fixture = Fixture::new();
        let full_dir = snapshot(&fixture.0, "full", 100, 0, true);
        promote(&fixture.0, "full", false, false).unwrap();
        let full = load_snapshot(&full_dir, true).unwrap();
        let full_pointer = current(&fixture.0, &full).unwrap().unwrap();
        let subset_dir = snapshot(&fixture.0, "subset", 100, 0, false);
        assert!(promote(&fixture.0, "subset", false, false).is_err());
        assert!(promote(&fixture.0, "full", false, true).is_err());
        promote(&fixture.0, "subset", false, true).unwrap();
        let subset = load_snapshot(&subset_dir, true).unwrap();
        assert_eq!(
            current(&fixture.0, &subset).unwrap().unwrap().name,
            "subset"
        );
        let regressed_dir = snapshot(&fixture.0, "regressed", 110, 0, false);
        assert!(promote(&fixture.0, "regressed", false, true).is_err());
        assert_eq!(
            current(&fixture.0, &subset).unwrap().unwrap().name,
            "subset"
        );
        promote(&fixture.0, "regressed", true, true).unwrap();
        let regressed = load_snapshot(&regressed_dir, true).unwrap();
        assert_eq!(
            current(&fixture.0, &regressed).unwrap().unwrap().name,
            "regressed"
        );
        let unchanged = current(&fixture.0, &full).unwrap().unwrap();
        assert_eq!(unchanged.name, full_pointer.name);
        assert_eq!(unchanged.manifest_sha256, full_pointer.manifest_sha256);
    }

    #[test]
    fn partial_comparisons_reject_removed_targets() {
        let fixture = Fixture::new();
        let old = snapshot(&fixture.0, "old", 100, 0, false);
        let new = snapshot(&fixture.0, "new", 100, 0, false);
        let mut manifest = load_snapshot(&old, true).unwrap();
        let mut value = report(100, 0);
        for entry in value["entries"].as_array_mut().unwrap() {
            entry["identity"] = Value::String(
                entry["identity"]
                    .as_str()
                    .unwrap()
                    .replace("literal_set/", "extra/"),
            );
        }
        let path = report_path(&old, "extra");
        write_json(&path, &value).unwrap();
        let target = Target {
            name: "extra".into(),
            required_features: vec![],
        };
        manifest.suite.push(target.clone());
        manifest.captures.insert(
            target.name.clone(),
            Capture {
                target,
                cases: vec![
                    "extra/dictionary".into(),
                    "extra/dictionary_competitive".into(),
                ],
                report_sha256: Some(file_digest(&path).unwrap()),
            },
        );
        write_json(&old.join("manifest.json"), &manifest).unwrap();
        let comparison = compare_snapshots(&new, &old).unwrap();
        assert!(!comparison.passed());
        assert!(
            comparison
                .issues
                .iter()
                .any(|issue| issue == "removed target extra")
        );
        manifest.full_suite = true;
        write_json(&old.join("manifest.json"), &manifest).unwrap();
        assert!(compare_snapshots(&new, &old).unwrap().passed());
    }

    #[test]
    fn incomplete_publications_and_incomplete_checkpoint_manifests_are_rejected() {
        let fixture = Fixture::new();
        let directory = snapshot(&fixture.0, "partial", 100, 0, true);
        let path = directory.join("manifest.json");
        let mut manifest = load_snapshot(&directory, true).unwrap();
        manifest.complete = false;
        write_json(&path, &manifest).unwrap();
        assert!(load_snapshot(&directory, true).is_err());
        assert!(load_snapshot(&directory, false).is_ok());
        manifest.complete = true;
        write_json(&path, &manifest).unwrap();
        let mut marker = report_path(&directory, "literal_set").into_os_string();
        marker.push(".metabench-incomplete");
        fs::write(marker, []).unwrap();
        assert!(load_snapshot(&directory, true).is_err());
    }

    #[test]
    fn build_profiles_and_cargo_flags_are_bound_without_binding_benchmark_declarations() {
        let fixture = Fixture::new();
        let path = fixture.0.join("Cargo.toml");
        let profiles = "[workspace]\n[profile.release]\nlto = true\n";
        fs::write(&path, profiles).unwrap();
        let initial = build_configuration(&fixture.0).unwrap();
        fs::write(&path, format!("{profiles}[[bench]]\nname = 'new_case'\n")).unwrap();
        assert_eq!(build_configuration(&fixture.0).unwrap(), initial);
        fs::write(&path, "[workspace]\n[profile.release]\nlto = false\n").unwrap();
        assert_ne!(build_configuration(&fixture.0).unwrap(), initial);
        fs::write(&path, profiles).unwrap();
        fs::create_dir(fixture.0.join(".cargo")).unwrap();
        fs::write(
            fixture.0.join(".cargo/config.toml"),
            "[build]\nrustflags = ['-Ctarget-cpu=native']\n",
        )
        .unwrap();
        assert_ne!(build_configuration(&fixture.0).unwrap(), initial);
    }

    #[test]
    fn names_and_store_lock_prevent_path_traversal_and_concurrent_updates() {
        for name in ["", "../outside", "/absolute", "a/b", ".", "a b"] {
            assert!(valid_name(name).is_err());
        }
        let fixture = Fixture::new();
        let lock = StoreLock::acquire(&fixture.0).unwrap();
        assert!(StoreLock::acquire(&fixture.0).is_err());
        drop(lock);
        assert!(StoreLock::acquire(&fixture.0).is_ok());
    }

    #[test]
    fn write_json_removes_temporary_file_on_rename_error() {
        let fixture = Fixture::new();
        let target_dir = fixture.0.join("existing-dir.json");
        fs::create_dir(&target_dir).unwrap();
        assert!(write_json(&target_dir, &serde_json::json!({"ok": true})).is_err());
        let expected_tmp = target_dir.with_extension(format!("tmp-{}", std::process::id()));
        assert!(
            !expected_tmp.exists(),
            "failed write_json must clean up temporary file {}",
            expected_tmp.display()
        );
    }

    #[test]
    fn parses_parallel_job_counts_and_bench_artifacts() {
        assert_eq!(parse_positive_usize("--jobs", "16").unwrap(), 16);
        assert!(parse_positive_usize("--jobs", "0").is_err());
        assert!(parse_positive_usize("--jobs", "abc").is_err());
        assert_eq!(default_build_jobs(1), 1);
        assert_eq!(default_build_jobs(16), 8);

        let expected = BTreeMap::from([("literal_set".to_owned(), 3)]);
        let lib_line = r#"{"reason":"compiler-artifact","target":{"kind":["lib"],"name":"literal_set"},"executable":null}"#;
        assert!(parse_bench_artifact(lib_line, &expected).unwrap().is_none());
        let other_bench = r#"{"reason":"compiler-artifact","target":{"kind":["bench"],"name":"other"},"executable":"/tmp/other"}"#;
        assert!(
            parse_bench_artifact(other_bench, &expected)
                .unwrap()
                .is_none()
        );
        let bench_line = r#"{"reason":"compiler-artifact","target":{"kind":["bench"],"name":"literal_set"},"executable":"/tmp/literal_set"}"#;
        assert_eq!(
            parse_bench_artifact(bench_line, &expected).unwrap(),
            Some((
                3,
                "literal_set".to_owned(),
                PathBuf::from("/tmp/literal_set")
            ))
        );
    }

    #[test]
    fn ready_queue_streams_respects_backpressure_and_aborts_cleanly() {
        let queue = ReadyQueue::new();
        let abort = AtomicBool::new(false);
        queue.push(1, "a".into(), PathBuf::from("/bin/a"));
        queue.push(2, "b".into(), PathBuf::from("/bin/b"));
        assert!(queue.wait_for_low_water(2, &abort));
        assert_eq!(
            queue.pop(&abort),
            Some((1, "a".to_owned(), PathBuf::from("/bin/a")))
        );
        assert_eq!(
            queue.pop(&abort),
            Some((2, "b".to_owned(), PathBuf::from("/bin/b")))
        );
        queue.close();
        assert_eq!(queue.pop(&abort), None);

        let queue = ReadyQueue::new();
        queue.push(1, "c".into(), PathBuf::from("/bin/c"));
        abort.store(true, Ordering::Release);
        assert!(!queue.wait_for_low_water(0, &abort));
        assert_eq!(queue.pop(&abort), None);
    }
}
