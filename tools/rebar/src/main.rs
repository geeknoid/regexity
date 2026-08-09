use std::io::Write;

use anyhow::Context;
use bstr::ByteSlice;
use lexopt::Arg;
use regexity::{CaptureLocations, Regex};

pub struct Entry {
    pub name: &'static str,
    pub model: &'static str,
    pub pattern: &'static str,
    pub case_insensitive: bool,
    pub unicode: bool,
    pub expected_count: usize,
    pub strategy: &'static str,
    pub generated_bytes: usize,
    pub memoized: bool,
    pub fused_leading_run: bool,
    pub emitted_funcs: usize,
    pub alternation_switches: usize,
    pub regex: &'static dyn Runner,
}

#[derive(Clone, Copy)]
pub struct Input<'a> {
    bytes: &'a [u8],
    text: Option<&'a str>,
}

impl<'a> Input<'a> {
    fn text(self) -> &'a str {
        self.text
            .expect("a Unicode benchmark requires a valid UTF-8 haystack")
    }
}

pub trait Runner: Sync {
    fn count(&self, haystack: Input<'_>) -> usize;
    fn count_spans(&self, haystack: Input<'_>) -> usize;
    fn count_captures(&self, haystack: Input<'_>) -> usize;
    fn grep(&self, haystack: Input<'_>) -> usize;
    fn grep_captures(&self, haystack: Input<'_>) -> usize;
}

pub struct BytesRe<R>(pub R);
pub struct StrRe<R>(pub R);

fn next_byte_match_start(bytes: &[u8], at: usize, end: usize) -> Option<usize> {
    if end > at {
        Some(end)
    } else {
        (at < bytes.len()).then_some(at + 1)
    }
}

fn next_str_match_start(text: &str, at: usize, end: usize) -> Option<usize> {
    if end > at {
        return Some(end);
    }
    text[at..]
        .chars()
        .next()
        .map(|character| at + character.len_utf8())
}

fn count_captures<R, T>(regex: &R, haystack: &T) -> usize
where
    R: Regex<T>,
    T: ?Sized + Progress + regexity::Haystack,
{
    let mut locations = regex.capture_locations();
    count_captures_with_locations(regex, &mut locations, haystack)
}

fn count_captures_with_locations<R, T>(
    regex: &R,
    locations: &mut CaptureLocations,
    haystack: &T,
) -> usize
where
    R: Regex<T>,
    T: ?Sized + Progress + regexity::Haystack,
{
    let groups = regex.captures_len();
    let mut total = 0;
    let mut at = 0;
    while let Some(matched) = regex.captures_read_at(locations, haystack, at) {
        total += (0..groups)
            .filter(|&group| locations.get(group).is_some())
            .count();
        let Some(next) = haystack.next_match_start(at, matched.end()) else {
            break;
        };
        at = next;
    }
    total
}

trait Progress {
    fn next_match_start(&self, at: usize, end: usize) -> Option<usize>;
}

impl Progress for [u8] {
    fn next_match_start(&self, at: usize, end: usize) -> Option<usize> {
        next_byte_match_start(self, at, end)
    }
}

impl Progress for str {
    fn next_match_start(&self, at: usize, end: usize) -> Option<usize> {
        next_str_match_start(self, at, end)
    }
}

impl<R: Regex<str> + Sync> Runner for StrRe<R> {
    fn count(&self, haystack: Input<'_>) -> usize {
        self.0.count(haystack.text())
    }

    fn count_spans(&self, haystack: Input<'_>) -> usize {
        self.0.count_span_bytes(haystack.text())
    }

    fn count_captures(&self, haystack: Input<'_>) -> usize {
        count_captures(&self.0, haystack.text())
    }

    fn grep(&self, haystack: Input<'_>) -> usize {
        haystack
            .bytes
            .lines()
            .filter(|line| self.0.is_match(std::str::from_utf8(line).unwrap()))
            .count()
    }

    fn grep_captures(&self, haystack: Input<'_>) -> usize {
        let mut locations = self.0.capture_locations();
        haystack
            .bytes
            .lines()
            .map(|line| {
                count_captures_with_locations(
                    &self.0,
                    &mut locations,
                    std::str::from_utf8(line).unwrap(),
                )
            })
            .sum()
    }
}

impl<R: Regex<[u8]> + Sync> Runner for BytesRe<R> {
    fn count(&self, haystack: Input<'_>) -> usize {
        self.0.count(haystack.bytes)
    }

    fn count_spans(&self, haystack: Input<'_>) -> usize {
        self.0.count_span_bytes(haystack.bytes)
    }

    fn count_captures(&self, haystack: Input<'_>) -> usize {
        count_captures(&self.0, haystack.bytes)
    }

    fn grep(&self, haystack: Input<'_>) -> usize {
        haystack
            .bytes
            .lines()
            .filter(|line| self.0.is_match(*line))
            .count()
    }

    fn grep_captures(&self, haystack: Input<'_>) -> usize {
        let mut locations = self.0.capture_locations();
        haystack
            .bytes
            .lines()
            .map(|line| count_captures_with_locations(&self.0, &mut locations, line))
            .sum()
    }
}

include!(concat!(env!("OUT_DIR"), "/generated.rs"));

fn lookup(benchmark: &klv::Benchmark) -> anyhow::Result<&'static Entry> {
    anyhow::ensure!(
        benchmark.regex.patterns.len() == 1,
        "Regexity supports one pattern, got {}",
        benchmark.regex.patterns.len()
    );
    TABLE
        .iter()
        .find(|entry| {
            entry.name == benchmark.name
                && entry.pattern == benchmark.regex.patterns[0]
                && entry.model == benchmark.model
                && entry.case_insensitive == benchmark.regex.case_insensitive
                && entry.unicode == benchmark.regex.unicode
        })
        .with_context(|| format!("benchmark {:?} was not generated", benchmark.name))
}

fn execute(regex: &dyn Runner, model: &str, haystack: Input<'_>) -> anyhow::Result<usize> {
    match model {
        "count" => Ok(regex.count(haystack)),
        "count-spans" => Ok(regex.count_spans(haystack)),
        "count-captures" => Ok(regex.count_captures(haystack)),
        "grep" => Ok(regex.grep(haystack)),
        "grep-captures" => Ok(regex.grep_captures(haystack)),
        _ => anyhow::bail!("unsupported model {model:?}"),
    }
}

fn main() -> anyhow::Result<()> {
    let mut parser = lexopt::Parser::from_env();
    let (mut quiet, mut version, mut inventory) = (false, false, false);
    while let Some(arg) = parser.next()? {
        match arg {
            Arg::Short('q') | Arg::Long("quiet") => quiet = true,
            Arg::Long("version") => version = true,
            Arg::Long("inventory") => inventory = true,
            Arg::Short('h') | Arg::Long("help") => {
                eprintln!("regexity-rebar [--quiet | --version | --inventory]");
                return Ok(());
            }
            _ => return Err(arg.unexpected().into()),
        }
    }
    if version {
        println!("{}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if inventory {
        println!(
            "benchmark\tmodel\tstrategy\tgenerated_bytes\tmemoized\tfused_leading_run\
             \temitted_funcs\talternation_switches"
        );
        for entry in TABLE {
            println!(
                "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                entry.name,
                entry.model,
                entry.strategy,
                entry.generated_bytes,
                entry.memoized,
                entry.fused_leading_run,
                entry.emitted_funcs,
                entry.alternation_switches,
            );
        }
        print!(
            "{}",
            include_str!(concat!(env!("OUT_DIR"), "/unsupported.tsv"))
        );
        return Ok(());
    }

    let benchmark =
        klv::Benchmark::read(std::io::stdin()).context("failed to read benchmark KLV")?;
    let entry = lookup(&benchmark)?;
    let haystack = Input {
        bytes: &benchmark.haystack,
        text: std::str::from_utf8(&benchmark.haystack).ok(),
    };

    let actual = execute(entry.regex, &benchmark.model, haystack)?;
    anyhow::ensure!(
        actual == entry.expected_count,
        "{} produced {actual}, expected {}",
        entry.name,
        entry.expected_count
    );
    crabgrind::callgrind::start_instrumentation();
    let samples = timer::run(&benchmark, || {
        execute(entry.regex, &benchmark.model, haystack)
    })?;
    crabgrind::callgrind::stop_instrumentation();

    if !quiet {
        let mut stdout = std::io::stdout().lock();
        for sample in samples {
            writeln!(stdout, "{},{}", sample.duration.as_nanos(), sample.count)?;
        }
    }
    Ok(())
}
