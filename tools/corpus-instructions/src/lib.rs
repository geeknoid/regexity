use std::{env, fs, hint::black_box};

pub const HARNESS_VERSION: &str = env!("CORPUS_HARNESS_VERSION");
pub const CASES_METADATA: &str = include_str!(concat!(env!("OUT_DIR"), "/cases.json"));

pub struct Case {
    pub index: usize,
    pub pattern: &'static str,
    pub count: fn(&str) -> usize,
    pub spans: fn(&str) -> Vec<(usize, usize)>,
}

include!(concat!(env!("OUT_DIR"), "/generated.rs"));

pub struct Input {
    text: String,
    reference: regex::Regex,
    count: fn(&str) -> usize,
}

impl Input {
    pub fn setup() -> &'static Self {
        let index = env::var("CORPUS_CASE")
            .expect("set CORPUS_CASE")
            .parse::<usize>()
            .expect("CORPUS_CASE is a source index");
        let case = CASES
            .iter()
            .find(|case| case.index == index)
            .expect("requested source case accepted by both engines in this batch; see cases.json");
        let text = fs::read_to_string(env::var_os("CORPUS_HAYSTACK").expect("set CORPUS_HAYSTACK"))
            .expect("read exact UTF-8 input");
        let reference =
            regex::Regex::new(case.pattern).expect("reference acceptance recorded at build time");
        eprintln!("CORPUS_CONTRACT harness={HARNESS_VERSION} operation=Count");
        let actual = (case.count)(&text);
        let expected = reference.find_iter(&text).count();
        eprintln!("CORPUS_PARITY Count regexity={actual} reference={expected}");
        assert_eq!(actual, expected, "native Count public answer differs");
        let actual = (case.spans)(&text);
        let expected = reference
            .find_iter(&text)
            .map(|matched| (matched.start(), matched.end()))
            .collect::<Vec<_>>();
        assert_eq!(actual, expected, "ordered native spans differ");
        eprintln!("CORPUS_SPANS matched={}", actual.len());
        let input = Self {
            text,
            reference,
            count: case.count,
        };
        // Compilation, pattern selection, oracle checks and lazy warmup are excluded.
        input.run_regexity();
        input.run_reference();
        Box::leak(Box::new(input))
    }

    #[inline(never)]
    pub fn run_regexity(&self) -> usize {
        (self.count)(black_box(self.text.as_str()))
    }

    #[inline(never)]
    pub fn run_reference(&self) -> usize {
        self.reference
            .find_iter(black_box(self.text.as_str()))
            .count()
    }
}
