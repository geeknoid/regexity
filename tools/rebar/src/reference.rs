use std::io::Write;

use anyhow::Context;
use bstr::ByteSlice;
use lexopt::Arg;
use regex_automata::{Input, meta::Regex};

fn compile(benchmark: &klv::Benchmark) -> anyhow::Result<Regex> {
    let config = Regex::config()
        .utf8_empty(false)
        .nfa_size_limit(Some((1 << 20) * 100));
    let syntax = regex_automata::util::syntax::Config::new()
        .utf8(false)
        .unicode(benchmark.regex.unicode)
        .case_insensitive(benchmark.regex.case_insensitive);
    Ok(Regex::builder()
        .configure(config)
        .syntax(syntax)
        .build_many(&benchmark.regex.patterns)?)
}

fn count(regex: &Regex, haystack: &[u8]) -> usize {
    regex.find_iter(haystack).count()
}

fn count_spans(regex: &Regex, haystack: &[u8]) -> usize {
    regex.find_iter(haystack).map(|matched| matched.len()).sum()
}

fn count_captures(regex: &Regex, haystack: &[u8]) -> usize {
    let mut input = Input::new(haystack);
    let mut captures = regex.create_captures();
    let mut count = 0;
    while let Some(matched) = {
        regex.search_captures(&input, &mut captures);
        captures.get_match()
    } {
        count += (0..captures.group_len())
            .filter(|&group| captures.get_group(group).is_some())
            .count();
        input.set_start(matched.end());
    }
    count
}

fn grep(regex: &Regex, haystack: &[u8]) -> usize {
    haystack
        .lines()
        .filter(|line| regex.is_match(*line))
        .count()
}

fn grep_captures(regex: &Regex, haystack: &[u8]) -> usize {
    let mut captures = regex.create_captures();
    let mut count = 0;
    for line in haystack.lines() {
        let mut input = Input::new(line);
        while let Some(matched) = {
            regex.search_captures(&input, &mut captures);
            captures.get_match()
        } {
            count += (0..captures.group_len())
                .filter(|&group| captures.get_group(group).is_some())
                .count();
            input.set_start(matched.end());
        }
    }
    count
}

fn execute(regex: &Regex, benchmark: &klv::Benchmark) -> anyhow::Result<usize> {
    let haystack = &benchmark.haystack;
    match benchmark.model.as_str() {
        "count" => Ok(count(regex, haystack)),
        "count-spans" => Ok(count_spans(regex, haystack)),
        "count-captures" => Ok(count_captures(regex, haystack)),
        "grep" => Ok(grep(regex, haystack)),
        "grep-captures" => Ok(grep_captures(regex, haystack)),
        model => anyhow::bail!("unsupported model {model:?}"),
    }
}

fn main() -> anyhow::Result<()> {
    let mut parser = lexopt::Parser::from_env();
    let (mut quiet, mut version) = (false, false);
    while let Some(arg) = parser.next()? {
        match arg {
            Arg::Short('q') | Arg::Long("quiet") => quiet = true,
            Arg::Long("version") => version = true,
            Arg::Short('h') | Arg::Long("help") => {
                eprintln!("regex-reference [--quiet | --version]");
                return Ok(());
            }
            _ => return Err(arg.unexpected().into()),
        }
    }
    if version {
        println!("1.12.4");
        return Ok(());
    }

    let benchmark =
        klv::Benchmark::read(std::io::stdin()).context("failed to read benchmark KLV")?;
    let regex = compile(&benchmark)?;
    let _ = execute(&regex, &benchmark)?;
    crabgrind::callgrind::start_instrumentation();
    let samples = timer::run(&benchmark, || execute(&regex, &benchmark))?;
    crabgrind::callgrind::stop_instrumentation();

    if !quiet {
        let mut stdout = std::io::stdout().lock();
        for sample in samples {
            writeln!(stdout, "{},{}", sample.duration.as_nanos(), sample.count)?;
        }
    }
    Ok(())
}
