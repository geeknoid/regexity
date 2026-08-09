//! Differential oracles that run in another language's regex engine.
//!
//! The `JavaScript`, `Python`, `DotNet` and `Java` dialects model engines that
//! cannot be linked into a Rust test, so their oracle is the real thing, driven
//! as a subprocess. Everything is sent in one batch — one process per engine per
//! test run, not one per case — because process startup dominates the actual
//! matching work.
//!
//! Two details make this comparison sound rather than approximate:
//!
//! * **Offset units differ.** `regexity` reports UTF-8 byte offsets, `CPython`
//!   reports code-point offsets, and JavaScript and .NET report UTF-16
//!   code-unit offsets. Every offset coming back from a subprocess is
//!   translated, so a mismatch means a real semantic difference and not an
//!   encoding artifact.
//! * **Absence is not failure.** If the interpreter is missing, or rejects a
//!   pattern it does not support, the case is skipped rather than failed. A
//!   missing oracle must not turn into a red test on a machine without Node,
//!   Python or the .NET SDK.

use std::io::{Read as _, Write as _};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::time::{Duration, Instant};
use std::{env, fmt, fs, thread};

use crate::{Case, Core};

/// The checked-in Java oracle, run straight from source.
const JAVA_DRIVER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/java_oracle/Oracle.java");

/// The checked-in .NET oracle project.
const DOTNET_PROJECT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/dotnet_oracle");

/// Where [`dotnet_assembly`] remembers the assembly `MSBuild` produced, so a run
/// that finds a fresh artefact never has to ask `MSBuild` anything.
const DOTNET_TARGET_CACHE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/dotnet_oracle/bin/.oracle-target-path"
);

/// Sources whose edit must invalidate a cached assembly.
const DOTNET_SOURCES: [&str; 2] = [
    concat!(env!("CARGO_MANIFEST_DIR"), "/dotnet_oracle/Program.cs"),
    concat!(env!("CARGO_MANIFEST_DIR"), "/dotnet_oracle/Oracle.csproj"),
];

/// Resolve the .NET oracle to a built assembly, building it at most once per
/// process.
///
/// `dotnet run --project` was measured at **1.95 s** per invocation against
/// **0.38 s** for `dotnet <assembly>`: five sixths of the oracle's cost was
/// `MSBuild` re-deciding, inside the timed test run, that nothing needed building.
/// This resolves the assembly once instead, and skips `MSBuild` entirely when the
/// cached artefact is newer than the project's sources — the ordinary case,
/// since `Program.cs` changes far less often than the suite runs.
///
/// `REGEXITY_DOTNET_ORACLE` overrides the whole dance: CI builds the project in
/// its own step and points this at the result, so the test run consumes an
/// artefact and charges nothing for it.
fn dotnet_assembly() -> Result<PathBuf, String> {
    static CELL: OnceLock<Result<PathBuf, String>> = OnceLock::new();
    CELL.get_or_init(|| {
        if let Some(p) = env::var_os("REGEXITY_DOTNET_ORACLE") {
            return Ok(PathBuf::from(p));
        }
        if let Some(p) = fresh_cached_assembly() {
            return Ok(p);
        }

        // `--getProperty:TargetPath` builds and then prints where the build
        // put the assembly, so the target framework and assembly name are read
        // off the project rather than duplicated here.
        let out = Command::new("dotnet")
            .args([
                "build",
                DOTNET_PROJECT,
                "--verbosity",
                "quiet",
                "--nologo",
                "--getProperty:TargetPath",
            ])
            .output()
            .map_err(|e| format!("building the .NET oracle: {e}"))?;
        if !out.status.success() {
            return Err(format!(
                "building the .NET oracle failed with {}: {}{}",
                out.status,
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            ));
        }
        let stdout = String::from_utf8_lossy(&out.stdout);
        let path = stdout
            .lines()
            .rfind(|l| !l.trim().is_empty())
            .ok_or("`dotnet build --getProperty:TargetPath` printed nothing")?
            .trim();
        let path = PathBuf::from(path);
        if !path.is_file() {
            return Err(format!(
                "the .NET oracle built but {} is not there",
                path.display()
            ));
        }
        // Best-effort: a cache that cannot be written costs a rebuild next
        // time, which is not worth failing a test run over.
        let _ = fs::write(DOTNET_TARGET_CACHE, path.to_string_lossy().as_bytes());
        Ok(path)
    })
    .clone()
}

/// The cached assembly, if it exists and is newer than every project source.
///
/// A stale artefact is worse than a slow build: it would oracle the suite
/// against a `Program.cs` nobody has any more, so the modification times are
/// checked rather than assumed.
fn fresh_cached_assembly() -> Option<PathBuf> {
    let path = PathBuf::from(fs::read_to_string(DOTNET_TARGET_CACHE).ok()?.trim());
    let built = fs::metadata(&path).ok()?.modified().ok()?;
    for src in DOTNET_SOURCES {
        if fs::metadata(src).ok()?.modified().ok()? > built {
            return None;
        }
    }
    Some(path)
}

/// What differentially checks a dialect's cases -- including, for two of them,
/// nothing.
///
/// The interesting variants are the last two. The suite's oracles are not all
/// the same kind of evidence, and until this existed the difference lived in
/// prose: the `Pcre` dialect is compared against `fancy-regex`, a third-party
/// Rust backtracker that is not PCRE, and the right-to-left pool is compared
/// against nothing at all. Both facts were true, both were load-bearing when
/// reading a failure, and neither was anywhere a reader would trip over.
///
/// So each pool's provenance is now a value. It is printed in every failure
/// report, so nobody reads a `Pcre` disagreement as "PCRE says otherwise", and
/// [`oracle_for`] is checked against an exhaustive match over `Dialect` in
/// `tests/oracle_provenance.rs`, so a new dialect cannot be added without
/// someone saying what oracles it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Oracle {
    /// The modelled engine itself, driven as a subprocess. The strongest
    /// evidence available: the thing the dialect claims to model is the thing
    /// answering.
    Subprocess(Engine),
    /// A Rust crate linked into the test binary which *is* the modelled engine
    /// -- `regex` for [`Dialect::Rust`](regexity::Dialect) and
    /// [`Go`](regexity::Dialect::Go), both of which are RE2 semantics.
    InProcess(&'static str),
    /// A Rust crate standing in for an engine that is not linked, with a note on
    /// what the substitution costs.
    StandIn {
        /// The crate actually answering.
        crate_name: &'static str,
        /// What it is standing in for, and where the two may part company.
        why: &'static str,
    },
    /// Nothing external, with a note on why not.
    Unoracled {
        /// Why no oracle exists, and what is checked in its place.
        why: &'static str,
    },
}

impl fmt::Display for Oracle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Subprocess(engine) => {
                write!(f, "oracle={} (the engine itself)", engine.program())
            }
            Self::InProcess(krate) => write!(f, "oracle={krate} crate"),
            Self::StandIn { crate_name, why } => {
                write!(f, "oracle={crate_name}, a stand-in: {why}")
            }
            Self::Unoracled { why } => write!(f, "no external oracle: {why}"),
        }
    }
}

/// The provenance of a dialect's differential oracle, or `None` for a dialect
/// name that has none declared.
///
/// Keyed on the `Debug` name rather than on `Dialect` itself, because
/// [`Case::dialect`](crate::Case::dialect) is a `&'static str` -- the library
/// deliberately keeps its dependency on the compiler crate out of the non-test
/// build. `tests/oracle_provenance.rs` closes that gap with an exhaustive match
/// over the real enum.
#[must_use]
pub fn oracle_for(dialect: &str) -> Option<Oracle> {
    Some(match dialect {
        // RE2 semantics, and `regex` is RE2. Go is spelled separately in the
        // dialect table for intent, but compiles to the same profile.
        "Rust" | "Go" => Oracle::InProcess("regex"),
        // The one stand-in. `pcre2-sys` needs a C toolchain in every CI image
        // and on every contributor's machine, which is a heavier dependency than
        // this pool is worth; `fancy-regex` parses and backtracks over the same
        // constructs. Where they can differ is exactly where PCRE is peculiar:
        // possessive quantifiers, conditionals, and the empty-loop and
        // backtracking-limit conventions. A disagreement here is therefore a
        // question, not a verdict -- read it as "regexity and `fancy-regex`
        // differ", never as "PCRE says otherwise".
        "Pcre" => Oracle::StandIn {
            crate_name: "fancy-regex",
            why: "a Rust backtracker, not PCRE; possessive quantifiers, conditionals and \
                  empty-loop conventions are where the two may legitimately part company",
        },
        "JavaScript" => Oracle::Subprocess(Engine::Node),
        "Python" => Oracle::Subprocess(Engine::Python),
        "DotNet" => Oracle::Subprocess(Engine::DotNet),
        "Java" => Oracle::Subprocess(Engine::Java),
        _ => return None,
    })
}

/// The right-to-left pool's provenance, which no dialect name can express.
///
/// The pool is compiled in [`Dialect::DotNet`](regexity::Dialect), whose forward
/// cases *are* oracled by .NET, but the .NET driver is forward-only.
pub const RTL_ORACLE: Oracle = Oracle::Unoracled {
    why: "neither `regex` nor `fancy-regex` has a right-to-left mode and the .NET driver is \
          forward-only, so reduce parity is the whole check",
};

/// The byte pool's provenance: `regex::bytes::Regex`, the same engine the
/// `Rust` dialect is compared against, over `&[u8]` instead of `&str`.
pub const BYTE_ORACLE: Oracle = Oracle::InProcess("regex::bytes");

/// An external regex engine used as an oracle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Engine {
    /// Node, driving a JavaScript `RegExp`. Oracles [`Dialect::JavaScript`](regexity::Dialect).
    Node,
    /// `CPython`, driving the `re` module. Oracles [`Dialect::Python`](regexity::Dialect).
    Python,
    /// .NET, driving `System.Text.RegularExpressions`. Oracles
    /// [`Dialect::DotNet`](regexity::Dialect).
    ///
    /// Unlike the other two this cannot be a string of source on the command
    /// line: `dotnet` has no `-e`/`-c`, so the driver is a checked-in project
    /// under `dotnet_oracle/`, built once by [`dotnet_assembly`] and then run
    /// as a plain assembly.
    DotNet,
    /// `java.util.regex`, driven through the single-file source launcher.
    /// Oracles [`Dialect::Java`](regexity::Dialect).
    ///
    /// No build step and no artefact: `java <file>` compiles the driver in
    /// memory on each run, which costs about a second once per test run. That is
    /// the opposite trade to [`DotNet`](Self::DotNet), which needs a checked-in
    /// project because `dotnet` has nothing like `node -e`.
    Java,
}

impl Engine {
    /// The interpreter's executable name, for diagnostics.
    #[must_use]
    pub fn program_name(self) -> &'static str {
        self.program()
    }

    fn program(self) -> &'static str {
        match self {
            Self::Node => "node",
            Self::Python => "python3",
            Self::DotNet => "dotnet",
            Self::Java => "java",
        }
    }

    /// The command that runs this engine's driver.
    ///
    /// # Errors
    ///
    /// Returns `Err` if the .NET assembly could not be resolved or built.
    pub fn driver(self) -> Result<Driver, String> {
        Ok(Driver {
            program: self.program().to_string(),
            args: self.args()?,
        })
    }

    /// The full argument list that puts the driver in front of the interpreter.
    ///
    /// The script cannot travel on stdin: `node -` and `python3 -` read *all* of
    /// stdin as source, so the request would be parsed as code. `dotnet` takes
    /// a built assembly instead of source.
    fn args(self) -> Result<Vec<String>, String> {
        Ok(match self {
            Self::Node => vec!["-e".into(), NODE_DRIVER.into()],
            Self::Python => vec!["-c".into(), PYTHON_DRIVER.into()],
            Self::DotNet => vec![dotnet_assembly()?.to_string_lossy().into_owned()],
            Self::Java => vec![JAVA_DRIVER.into()],
        })
    }

    /// Whether a verdict over this haystack can be compared at all.
    ///
    /// A JavaScript `RegExp` without the `u` flag matches per UTF-16 code unit,
    /// so `\D{2}` matches the two halves of an astral character and `.` matches
    /// one half. `regexity` matches over `char`s and cannot express either, so
    /// such a haystack compares two different questions rather than two answers.
    /// .NET strings are UTF-16 too and have the same problem. `CPython` indexes
    /// by code point and has none of it.
    #[must_use]
    fn is_comparable(self, haystack: &str) -> bool {
        match self {
            Self::Node | Self::DotNet | Self::Java => {
                haystack.chars().all(|c| (c as u32) <= 0xFFFF)
            }
            Self::Python => true,
        }
    }

    /// Whether the interpreter is present. Used to skip rather than fail on a
    /// machine that does not have it.
    #[must_use]
    pub fn available(self) -> bool {
        Command::new(self.program())
            .arg("--version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    }
}

/// The `is_match` / `find` / `find_iter` / `captures` results for one pattern
/// over one haystack, or `None` if the engine declined the pattern.
type CaseResults = Vec<Option<Core>>;

/// The command that answers an [`evaluate`] request.
///
/// Separating this from [`Engine`] is what makes the bridge testable. Every
/// error branch in [`evaluate`] -- a driver that will not launch, one that exits
/// non-zero, one that writes something other than the protocol, one that returns
/// the wrong number of rows or columns -- is unreachable while the only driver
/// is the real one, which is correct. So the driver became a parameter, and
/// tests hand [`evaluate_with`] a scripted stand-in that produces exactly the
/// malformed response the branch under test exists for.
///
/// This is not a `#[cfg(test)]` hook. The production path goes through the same
/// parameter, via [`Engine::driver`], so the tested code and the running code
/// are the same code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Driver {
    /// The executable to run.
    pub program: String,
    /// Its arguments, up to but not including the request, which always travels
    /// on stdin.
    pub args: Vec<String>,
}

impl Driver {
    /// A driver that runs `program` with `args`.
    pub fn new<S: Into<String>>(program: S, args: &[&str]) -> Self {
        Self {
            program: program.into(),
            args: args.iter().map(|a| (*a).to_string()).collect(),
        }
    }
}

/// Wall-clock budget for one oracle subprocess, in milliseconds.
///
/// Nothing bounded the child before this. The harness's own watchdog guards
/// *this* process; a child that never exits is invisible to it, and the failure
/// mode is a nightly job that hangs until the workflow's 90-minute timeout with
/// no diagnosis at all.
///
/// Ten minutes is deliberately far above any healthy run and far below that 90.
/// Measured, a full local sweep is 0.5-2.2 s per engine; the nightly pool is
/// larger but not three orders of magnitude larger. A limit tight enough to be
/// a performance gate would make this flaky on a loaded shared runner, and a
/// flaky hang detector gets disabled.
pub const ORACLE_TIMEOUT_MS: u64 = 600_000;

/// [`ORACLE_TIMEOUT_MS`], or the `REGEXITY_FUZZ_ORACLE_TIMEOUT_MS` override.
fn oracle_timeout() -> Duration {
    static VALUE: OnceLock<u64> = OnceLock::new();
    Duration::from_millis(*VALUE.get_or_init(|| {
        env::var("REGEXITY_FUZZ_ORACLE_TIMEOUT_MS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(ORACLE_TIMEOUT_MS)
    }))
}

/// How often [`wait_bounded`] checks on the child.
const CHILD_POLL: Duration = Duration::from_millis(20);

/// Whether a missing interpreter is a failure rather than a skip.
///
/// Skipping is right on a developer machine and wrong in CI, where a silently
/// absent oracle discards a whole dialect's differential coverage while the run
/// stays green. `ci.yml` and `nightly.yml` set `REGEXITY_REQUIRE_ORACLES=1`.
///
/// This replaces a shell step that ran `node --version`, which proved the binary
/// existed -- not that `sweep_external` compared a single cell. Making
/// `Engine::available()` return `false` unconditionally left that step, and the
/// whole suite, green.
#[must_use]
pub fn oracles_required() -> bool {
    env::var("REGEXITY_REQUIRE_ORACLES").is_ok_and(|v| v != "0" && !v.is_empty())
}

/// Wait for `child`, killing it and reporting if it outlives `budget`.
///
/// A timeout is a harness fault, not a skip: an oracle that hangs has stopped
/// oracling, and the whole point of the external sweep is that it does not
/// quietly check nothing.
fn wait_bounded(
    child: &mut std::process::Child,
    engine: Engine,
    budget: Duration,
) -> Result<std::process::ExitStatus, String> {
    let deadline = Instant::now() + budget;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status),
            Ok(None) => {}
            Err(e) => return Err(format!("waiting for {}: {e}", engine.program())),
        }
        if Instant::now() >= deadline {
            // Killed before reporting, so the reader threads see EOF and the
            // caller's `join` cannot itself hang on a child that is still alive.
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!(
                "{} did not finish within {} ms. This is a hang, not a slow \
                 machine: raise REGEXITY_FUZZ_ORACLE_TIMEOUT_MS only after \
                 confirming the driver makes progress.",
                engine.program(),
                budget.as_millis()
            ));
        }
        thread::sleep(CHILD_POLL);
    }
}

/// Evaluate every `(case, haystack)` pair in one subprocess.
///
/// Returns one entry per case, each holding one entry per haystack.
///
/// # Errors
///
/// Returns `Err` if the interpreter could not be launched, exited non-zero, or
/// produced output that does not match the protocol — all harness faults, which
/// must be loud rather than silently reducing coverage to nothing.
pub fn evaluate(
    engine: Engine,
    cases: &[Case],
    haystacks: &[&str],
) -> Result<Vec<CaseResults>, String> {
    evaluate_with(&engine.driver()?, engine, cases, haystacks)
}

/// [`evaluate`], against a driver the caller chooses.
///
/// `engine` still decides how the response is *interpreted* -- offset units and
/// haystack comparability are properties of the modelled engine, not of the
/// process that answered -- so a scripted driver stands in for the interpreter
/// without changing the protocol it is speaking.
///
/// # Errors
///
/// As [`evaluate`].
pub fn evaluate_with(
    driver: &Driver,
    engine: Engine,
    cases: &[Case],
    haystacks: &[&str],
) -> Result<Vec<CaseResults>, String> {
    let request = serde_json::json!({
        "cases": cases
            .iter()
            .map(|c| serde_json::json!({
                "pattern": c.pattern,
                "ignoreCase": c.case_insensitive,
                "multiLine": c.multi_line,
                "dotAll": c.dot_matches_new_line,
            }))
            .collect::<Vec<_>>(),
        "haystacks": haystacks,
    });

    let mut child = Command::new(&driver.program)
        .args(&driver.args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("spawning {}: {e}", driver.program))?;

    // Both output pipes are drained on their own threads, started *before* the
    // request is written.
    //
    // Writing the whole request and only then calling `wait_with_output` is a
    // deadlock waiting for a big enough pool. A pipe holds around 64 KiB; if the
    // child writes more than that before it finishes reading stdin, its write
    // blocks, so it stops reading, so the parent's write blocks, and neither
    // side can move. Nothing in the protocol forbids a child from writing early
    // -- .NET used to emit MSBuild diagnostics before the program ran, which is
    // why the response parser still takes the *last* line -- and the request
    // scales with the pool: `nightly.yml` sets `REGEXITY_FUZZ_PATTERNS: 500`,
    // which is over a thousand patterns times fifty-odd haystacks.
    //
    // Reasoned from pipe semantics rather than reproduced, and cheap either way:
    // two threads that do nothing but `read_to_end`.
    let mut stdout_pipe = child.stdout.take().ok_or("child stdout was not piped")?;
    let mut stderr_pipe = child.stderr.take().ok_or("child stderr was not piped")?;
    let stdout_reader = thread::spawn(move || {
        let mut buf = Vec::new();
        stdout_pipe.read_to_end(&mut buf).map(|_| buf)
    });
    let stderr_reader = thread::spawn(move || {
        let mut buf = Vec::new();
        stderr_pipe.read_to_end(&mut buf).map(|_| buf)
    });

    // The driver comes in on the command line, so stdin carries only the
    // request. It must be closed (dropped) before waiting, or the child blocks.
    //
    // The request is materialised and written in one `write_all` rather than
    // serialized straight into the pipe, which was measured and is the faster
    // of the two by a wide margin. `ChildStdin` is unbuffered, so
    // `serde_json::to_writer` turns every token into its own `write` syscall:
    // on a request the size of the .NET pool's (81 cases x 26 haystacks,
    // 7,496 bytes) that costs **2.5 ms** against **42 us** for one string and
    // one write -- 62x worse. Wrapping it in a `BufWriter` recovers it and then
    // some (19 us), but the 23 us it would save is 0.005% of the 380 ms the
    // subprocess costs, so the allocation is not worth removing.
    {
        let mut stdin = child.stdin.take().ok_or("child stdin was not piped")?;
        stdin
            .write_all(request.to_string().as_bytes())
            .map_err(|e| format!("writing to {}: {e}", engine.program()))?;
    }

    let status = wait_bounded(&mut child, engine, oracle_timeout())?;

    #[expect(
        clippy::map_err_ignore,
        reason = "the discarded value is a Box<dyn Any> panic payload, not an \
                  error: the panicking thread has already printed its own \
                  message to stderr, and there is nothing further to report \
                  beyond which pipe died"
    )]
    let joined = |h: thread::JoinHandle<std::io::Result<Vec<u8>>>, which: &str| {
        h.join()
            .map_err(|_| {
                format!(
                    "the {which} reader thread for {} panicked",
                    engine.program()
                )
            })?
            .map_err(|e| format!("reading {} {which}: {e}", engine.program()))
    };
    let stdout_bytes = joined(stdout_reader, "stdout")?;
    let stderr_bytes = joined(stderr_reader, "stderr")?;

    if !status.success() {
        return Err(format!(
            "{} exited with {status}: {}",
            engine.program(),
            String::from_utf8_lossy(&stderr_bytes)
        ));
    }

    // Every driver writes its response as one line, and this takes the last
    // one. It used to be load-bearing: `dotnet run` built before it ran and put
    // `MSBuild`'s diagnostics on stdout ahead of the program's own output, so a
    // single new compiler warning in the driver turned a passing sweep into an
    // unparseable one. Running a built assembly removed that source, but the
    // rule is kept -- it costs nothing, and it is the same rule for all three
    // engines.
    let stdout = String::from_utf8_lossy(&stdout_bytes);
    let response = stdout.lines().rfind(|l| !l.trim().is_empty());

    let raw: Vec<Vec<Option<RawSnap>>> = serde_json::from_str(response.unwrap_or_default())
        .map_err(|e| {
            format!(
                "parsing {} output: {e}\nstdout: {stdout}\nstderr: {}",
                engine.program(),
                String::from_utf8_lossy(&stderr_bytes)
            )
        })?;

    if raw.len() != cases.len() {
        return Err(format!(
            "{} returned {} case rows, expected {}",
            engine.program(),
            raw.len(),
            cases.len()
        ));
    }

    raw.into_iter()
        .map(|per_case| {
            if per_case.len() != haystacks.len() {
                return Err(format!(
                    "{} returned {} haystack columns, expected {}",
                    engine.program(),
                    per_case.len(),
                    haystacks.len()
                ));
            }
            Ok(per_case
                .into_iter()
                .zip(haystacks)
                .map(|(snap, h)| {
                    if engine.is_comparable(h) {
                        snap.and_then(|s| s.into_snap(engine, h))
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>())
        })
        .collect()
}

/// A result as the subprocess reports it, in that engine's own offset units.
#[derive(serde::Deserialize)]
struct RawSnap {
    #[serde(rename = "m")]
    is_match: bool,
    #[serde(rename = "f")]
    find: Option<(usize, usize)>,
    #[serde(rename = "i")]
    find_iter: Vec<(usize, usize)>,
    #[serde(rename = "c")]
    captures: Option<Vec<Option<(usize, usize)>>>,
}

impl RawSnap {
    fn into_snap(self, engine: Engine, haystack: &str) -> Option<Core> {
        let map = |(a, b): (usize, usize)| -> Option<(usize, usize)> {
            Some((
                to_byte_offset(engine, haystack, a)?,
                to_byte_offset(engine, haystack, b)?,
            ))
        };
        Some(Core {
            is_match: self.is_match,
            find: flip(self.find.map(map))?,
            find_iter: self.find_iter.into_iter().map(map).collect::<Option<_>>()?,
            captures: flip(self.captures.map(|groups| {
                groups
                    .into_iter()
                    .map(|g| flip(g.map(map)))
                    .collect::<Option<Vec<_>>>()
            }))?,
        })
    }
}

/// Turn "an absent value" and "a declined value" the right way round.
///
/// `Option::transpose` does this for `Option<Result<_>>`, but there is no
/// equivalent for `Option<Option<_>>` because the two nestings are
/// indistinguishable to the type system. Here the outer `Option` means "the
/// engine reported no such span" and the inner means "the span could not be
/// translated", so the flip has to be spelled out.
fn flip<T>(value: Option<Option<T>>) -> Option<Option<T>> {
    match value {
        None => Some(None),
        Some(None) => None,
        Some(Some(inner)) => Some(Some(inner)),
    }
}

/// Translate an offset in the engine's own units into a UTF-8 byte offset.
///
/// Node and .NET count UTF-16 code units and `CPython` counts code points;
/// `regexity` counts UTF-8 bytes. Without this, every haystack containing a non-ASCII
/// character would look like a mismatch.
///
/// Returns `None` when the offset lands strictly inside a character. A
/// JavaScript regexp without the `u` flag operates on UTF-16 code units and can
/// legitimately match one half of a surrogate pair, a result `regexity` cannot
/// even express because it matches over `char`s. Such a cell has no comparable
/// verdict, so it is declined rather than reported as a mismatch or a fault.
fn to_byte_offset(engine: Engine, haystack: &str, offset: usize) -> Option<usize> {
    let mut units = 0usize;
    for (byte_idx, ch) in haystack.char_indices() {
        if units == offset {
            return Some(byte_idx);
        }
        units += match engine {
            Engine::Node | Engine::DotNet | Engine::Java => ch.len_utf16(),
            Engine::Python => 1,
        };
    }
    if units == offset {
        Some(haystack.len())
    } else {
        None
    }
}

/// Reads the request on stdin and prints one result row per case.
///
/// `find_iter` deliberately re-implements the scan rather than using `matchAll`:
/// on an empty match `matchAll` advances `lastIndex` by one UTF-16 *code unit*,
/// which lands inside a surrogate pair, whereas `regexity` advances by a whole
/// character. Advancing by a code point keeps the two comparable.
const NODE_DRIVER: &str = r#"
let input = "";
process.stdin.on("data", (d) => (input += d));
process.stdin.on("end", () => {
  const req = JSON.parse(input);
  const out = req.cases.map((c) => {
    let flags = "g";
    if (c.ignoreCase) flags += "i";
    if (c.multiLine) flags += "m";
    if (c.dotAll) flags += "s";
    let re;
    try {
      re = new RegExp(c.pattern, flags);
    } catch (e) {
      return req.haystacks.map(() => null);
    }
    return req.haystacks.map((h) => {
      const all = [];
      let pos = 0;
      let first = null;
      let prevEnd = -1;
      while (pos <= h.length) {
        re.lastIndex = pos;
        const m = re.exec(h);
        if (m === null) break;
        if (first === null) {
          first = m;
        }
        const end = m.index + m[0].length;
        // Skip an empty match butted against the previous match, which is the
        // Rust `regex` iteration rule that `regexity` follows. JavaScript and
        // CPython both report it.
        if (m[0].length !== 0 || m.index !== prevEnd) {
          all.push([m.index, end]);
          prevEnd = end;
        }
        if (m[0].length === 0) {
          // Advance a whole code point, not a code unit.
          const cp = h.codePointAt(m.index);
          pos = m.index + (cp !== undefined && cp > 0xffff ? 2 : 1);
        } else {
          pos = end;
        }
      }
      let caps = null;
      if (first !== null) {
        // `exec` gives group text but not group offsets unless `d` is set, so
        // re-run with indices to get spans.
        const dre = new RegExp(c.pattern, flags + "d");
        dre.lastIndex = first.index;
        const dm = dre.exec(h);
        caps = dm === null ? null : dm.indices.map((p) => (p === undefined ? null : [p[0], p[1]]));
      }
      return {
        m: first !== null,
        f: first === null ? null : [first.index, first.index + first[0].length],
        i: all,
        c: caps,
      };
    });
  });
  process.stdout.write(JSON.stringify(out));
});
"#;

/// The `CPython` counterpart of [`NODE_DRIVER`]. `re.finditer` already advances by
/// a code point on an empty match, so no manual scan is needed; only the
/// empty-match reporting rule has to be reconciled.
const PYTHON_DRIVER: &str = r#"
import json, re, sys


def rust_iter(rx, h):
    """Scan `h` under the Rust `regex` iteration rule that regexity follows.

    `re.finditer` cannot be filtered into this: after an empty match at a
    position it retries the *same* position for a longer match, so it reports
    spans the Rust rule never produces at all. Driving `search(h, pos)` by hand
    reproduces the rule exactly: an empty match butted against the end of the
    previous match is dropped and the scan moves on one character.
    """
    out = []
    pos = 0
    last_end = -1
    while pos <= len(h):
        m = rx.search(h, pos)
        if m is None:
            break
        s, e = m.span()
        if s == e:
            if e != last_end:
                out.append([s, e])
                last_end = e
            pos = s + 1
        else:
            out.append([s, e])
            last_end = e
            pos = e
    return out


req = json.loads(sys.stdin.read())
out = []
for c in req["cases"]:
    flags = 0
    if c["ignoreCase"]:
        flags |= re.I
    if c["multiLine"]:
        flags |= re.M
    if c["dotAll"]:
        flags |= re.S
    try:
        rx = re.compile(c["pattern"], flags)
    except re.error:
        out.append([None] * len(req["haystacks"]))
        continue
    row = []
    for h in req["haystacks"]:
        first = rx.search(h)
        row.append({
            "m": first is not None,
            "f": None if first is None else [first.start(), first.end()],
            "i": rust_iter(rx, h),
            "c": None if first is None else [
                None if first.span(g)[0] < 0 else list(first.span(g))
                for g in range(rx.groups + 1)
            ],
        })
    out.append(row)
sys.stdout.write(json.dumps(out))
"#;

#[cfg(test)]
mod tests {
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    use super::{Engine, oracle_timeout, oracles_required, wait_bounded};

    /// The bound itself, on a child guaranteed to outlive it.
    ///
    /// Before this the child was unbounded, so a driver that hung took the
    /// nightly job to its 90-minute workflow timeout with no diagnosis. The
    /// three things that make the bound useful are all checked: it returns
    /// rather than hanging, it says why, and it *kills* the child -- which the
    /// caller depends on, since its stdout reader thread cannot see EOF while
    /// the child still holds the pipe.
    #[test]
    #[cfg_attr(not(unix), ignore = "needs a POSIX sleep")]
    fn a_child_that_outlives_its_budget_is_killed_and_reported() {
        let mut child = Command::new("sleep")
            .arg("60")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawning sleep should succeed");

        let started = Instant::now();
        let err = wait_bounded(&mut child, Engine::Node, Duration::from_millis(100))
            .expect_err("a 60-second child must not fit in a 100 ms budget");
        let took = started.elapsed();

        assert!(
            err.contains("did not finish within 100 ms"),
            "the report must name the budget it exceeded: {err}"
        );
        assert!(
            took < Duration::from_secs(10),
            "the bound took {took:?}, so it is not bounding anything"
        );
        assert!(
            child.try_wait().is_ok_and(|s| s.is_some()),
            "the child must be dead once the budget is reported, or the reader \
             threads never see EOF"
        );
    }

    /// A child that finishes inside its budget is not disturbed by the bound.
    #[test]
    #[cfg_attr(not(unix), ignore = "needs a POSIX true")]
    fn a_child_that_finishes_in_time_reports_its_own_status() {
        let mut child = Command::new("true")
            .spawn()
            .expect("spawning true should succeed");
        let status = wait_bounded(&mut child, Engine::Node, Duration::from_secs(30))
            .expect("a child that exits immediately must not time out");
        assert!(status.success());
    }

    /// The default is a real bound rather than an accidental zero, and the
    /// override is read at all.
    #[test]
    fn the_oracle_budget_is_generous_but_finite() {
        let budget = oracle_timeout();
        assert!(
            budget >= Duration::from_secs(30),
            "a budget of {budget:?} would make a loaded CI runner look like a hang"
        );
        assert!(
            budget <= Duration::from_secs(3600),
            "a budget of {budget:?} outlasts the workflow timeout it exists to \
             pre-empt"
        );
    }

    /// The gate that turns a silent skip into a failure. Asserted as a
    /// consequence of the environment rather than by mutating it, because
    /// `set_var` is unsound in a threaded test binary.
    #[test]
    fn requiring_oracles_follows_the_environment() {
        let set = std::env::var("REGEXITY_REQUIRE_ORACLES").ok();
        match set.as_deref() {
            None | Some("" | "0") => assert!(!oracles_required()),
            Some(_) => assert!(oracles_required()),
        }
    }
}
