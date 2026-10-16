use regexity::Regex;
use std::{env, fs, hint::black_box};

include!(concat!(env!("OUT_DIR"), "/pattern.rs"));

#[derive(Clone, Copy, Debug)]
pub enum Operation {
    IsMatch,
    Find,
    Captures,
    Count,
}

pub struct Input {
    haystack: String,
    reference: regex::Regex,
    operation: Operation,
    iterations: usize,
}

impl Input {
    pub fn setup(operation: Operation) -> &'static Self {
        let path = env::var_os("FOCUSED_HAYSTACK").expect("set FOCUSED_HAYSTACK to a UTF-8 file");
        let haystack = fs::read_to_string(path).expect("read UTF-8 haystack");
        let reference = regex::Regex::new(PATTERN).expect("Rust regex accepts pattern");
        let iterations = env::var("FOCUSED_ITERATIONS")
            .unwrap_or_else(|_| "1".to_owned())
            .parse::<usize>()
            .expect("FOCUSED_ITERATIONS is a positive integer");
        assert!(iterations > 0, "iterations must be positive");
        let input = Self {
            haystack,
            reference,
            operation,
            iterations,
        };
        input.check();
        // Both engines' lazy initialization and compilation are outside collection.
        input.run_regexity();
        input.run_reference();
        Box::leak(Box::new(input))
    }

    fn check(&self) {
        let text = self.haystack.as_str();
        match self.operation {
            Operation::IsMatch => {
                assert_eq!(Focused.is_match(text), self.reference.is_match(text));
            }
            Operation::Find => {
                assert_eq!(
                    Focused.find(text).map(|m| (m.start(), m.end())),
                    self.reference.find(text).map(|m| (m.start(), m.end()))
                );
            }
            Operation::Captures => {
                let actual = Focused.captures(text).map(|captures| {
                    captures
                        .iter()
                        .map(|m| m.map(|m| (m.start(), m.end())))
                        .collect::<Vec<_>>()
                });
                let expected = self.reference.captures(text).map(|captures| {
                    captures
                        .iter()
                        .map(|m| m.map(|m| (m.start(), m.end())))
                        .collect::<Vec<_>>()
                });
                assert_eq!(actual, expected);
            }
            Operation::Count => {
                assert_eq!(Focused.count(text), self.reference.find_iter(text).count());
            }
        }
    }

    #[inline(never)]
    pub fn run_regexity(&self) {
        for _ in 0..black_box(self.iterations) {
            let text = black_box(self.haystack.as_str());
            match self.operation {
                Operation::IsMatch => {
                    black_box(Focused.is_match(text));
                }
                Operation::Find => {
                    black_box(Focused.find(text));
                }
                Operation::Captures => {
                    black_box(Focused.captures(text));
                }
                Operation::Count => {
                    black_box(Focused.count(text));
                }
            }
        }
    }

    #[inline(never)]
    pub fn run_reference(&self) {
        for _ in 0..black_box(self.iterations) {
            let text = black_box(self.haystack.as_str());
            match self.operation {
                Operation::IsMatch => {
                    black_box(self.reference.is_match(text));
                }
                Operation::Find => {
                    black_box(self.reference.find(text));
                }
                Operation::Captures => {
                    black_box(self.reference.captures(text));
                }
                Operation::Count => {
                    black_box(self.reference.find_iter(text).count());
                }
            }
        }
    }
}
