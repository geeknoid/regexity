use regexity::Regex;
#[allow(unused_imports, reason = "generated native cases select different backend enums")]
use regexity_macros_impl::{CountKernel, PlanBackend, RegexBuilder, RegexOperation};
use std::{env, hint::black_box};

include!(concat!(env!("OUT_DIR"), "/native.rs"));

pub struct Input {
    text: String,
    reference: Option<regex::bytes::Regex>,
}

impl Input {
    pub fn setup() -> &'static Self {
        let length: usize = env::var("P12_LENGTH").expect("P12_LENGTH").parse().expect("length");
        let regime = env::var("P12_REGIME").expect("P12_REGIME");
        // This is the original materialize recipe, including its short dense tail.
        let text = if regime == "dense" {
            let mut text = String::with_capacity(length);
            while text.len() + SAMPLE.len() < length {
                text.push_str(SAMPLE);
                text.push('~');
            }
            text
        } else {
            assert!(regime == "sparse" || regime == "miss");
            let mut text = "~".repeat(length);
            if regime == "sparse" && SAMPLE.len() <= length {
                let at = (length - SAMPLE.len()) / 2;
                text.replace_range(at..at + SAMPLE.len(), SAMPLE);
            }
            text
        };
        let reference = if PCRE {
            None
        } else {
            Some(regex::bytes::RegexBuilder::new(PATTERN)
                .unicode(!BYTES)
                .build()
                .expect("reference accepts original Rust pattern"))
        };
        let input = Self { text, reference };
        let selected = selected_value(black_box(&input.text));
        let forced = forced_value(black_box(&input.text));
        eprintln!("P12_PARITY selected={selected} forced={forced}");
        assert_eq!(selected, forced, "original selected/forced operation differs");
        if let Some(reference) = &input.reference {
            let expected = input.reference_value(reference);
            eprintln!("P12_REFERENCE value={expected}");
            assert_eq!(selected, expected, "original operation differs from regex");
            let actual = selected_spans(&input.text);
            let alternate = forced_spans(&input.text);
            let expected: Vec<_> = reference.find_iter(input.text.as_bytes())
                .map(|m| (m.start(), m.end())).collect();
            eprintln!("P12_SPANS selected={actual:?} forced={alternate:?} reference={expected:?}");
            assert_eq!(actual, expected);
            assert_eq!(alternate, expected);
            if OPERATION == "captures" {
                let expected = reference.captures(input.text.as_bytes()).map(|c| {
                    c.iter().map(|m| m.map(|m| (m.start(), m.end()))).collect::<Vec<_>>()
                });
                assert_eq!(selected_captures(&input.text), expected);
                assert_eq!(forced_captures(&input.text), expected);
            }
        } else {
            eprintln!("P12_REFERENCE unsupported=PCRE_backreference");
            assert_eq!(selected_spans(&input.text), forced_spans(&input.text));
        }
        for _ in 0..3 {
            black_box(input.run_selected());
            black_box(input.run_forced());
            if input.reference.is_some() {
                black_box(input.run_reference());
            }
        }
        Box::leak(Box::new(input))
    }

    fn reference_value(&self, reference: &regex::bytes::Regex) -> usize {
        let text = black_box(self.text.as_bytes());
        match OPERATION {
            "count" => reference.find_iter(text).count(),
            "find" => reference.find(text).map_or(0, |m| m.end() + 1),
            "is_match" => usize::from(reference.is_match(text)),
            "captures" => reference.captures(text).map_or(0, |c| c.len()),
            other => panic!("unknown native operation {other}"),
        }
    }

    pub fn run_selected(&self) -> usize {
        selected_value(black_box(&self.text))
    }

    pub fn run_forced(&self) -> usize {
        forced_value(black_box(&self.text))
    }

    pub fn run_reference(&self) -> usize {
        self.reference_value(self.reference.as_ref().expect("reference supported"))
    }
}

pub fn compile_setup(forced: bool) -> bool {
    black_box(RegexBuilder::new("Warm", "warm").build().expect("warm compiler"));
    let bytes = compile(forced);
    eprintln!("P12_STATIC source_bytes={bytes}");
    forced
}

pub fn compile(forced: bool) -> usize {
    native_builder(forced).build().expect("native codegen").to_string().len()
}
