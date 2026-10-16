#![allow(dead_code, long_running_const_eval)]

use sha2::{Digest, Sha256};

fn attest(name: &str, bytes: &[u8], ours: usize, reference: usize, repetitions: usize) {
    assert_eq!(ours, reference, "original paired native oracle: {name}");
    eprintln!(
        "ORIGINAL_REGIMES {}",
        serde_json::json!({
            "name": name, "input_bytes": bytes.len(),
            "input_sha256": format!("{:x}", Sha256::digest(bytes)),
            "regexity": ours, "reference": reference, "iterations": repetitions,
        })
    );
}

#[cfg(feature = "performance")]
pub mod performance {
    use std::hint::black_box;

    include!(concat!(
        env!("REGEXITY_SOURCE_ROOT"),
        "/crates/regexity/benches/customer_suite.rs"
    ));
    include!(concat!(
        env!("REGEXITY_SOURCE_ROOT"),
        "/crates/regexity/benches/instruction_label.rs"
    ));
    include!(concat!(env!("OUT_DIR"), "/performance.rs"));

    pub struct Input {
        prepared: Option<Prepared>,
        binary: Option<&'static [u8]>,
    }

    pub fn warm(ours: bool) -> Input {
        let name = std::env::var("REGEXITY_ORIGINAL_CASE").expect("explicit original case");
        if name == "binary" {
            let input = setup_binary();
            let a = bench_regexity_binary(input);
            let b = bench_regex_crate_binary(input);
            super::attest("binary", input, a, b, 1);
            return Input {
                prepared: None,
                binary: Some(input),
            };
        }
        let index: usize = name.parse().expect("original performance scenario index");
        let scenario = all_scenarios()
            .get(index)
            .expect("original scenario exists");
        let a = setup_regexity(index);
        let b = setup_reference(index);
        super::attest(
            scenario.name,
            a.input.as_bytes(),
            bench_regexity(a),
            bench_regex_crate(b),
            1,
        );
        Input {
            prepared: Some(if ours { a } else { b }),
            binary: None,
        }
    }

    pub fn run(input: &Input, ours: bool) -> usize {
        match (input.prepared, input.binary, ours) {
            (Some(input), None, true) => bench_regexity(input),
            (Some(input), None, false) => bench_regex_crate(input),
            (None, Some(input), true) => bench_regexity_binary(input),
            (None, Some(input), false) => bench_regex_crate_binary(input),
            _ => panic!("original input variant"),
        }
    }
}

#[allow(
    clippy::int_plus_one,
    clippy::ptr_arg,
    clippy::needless_borrow,
    reason = "retain original source expressions and native loop operand types unchanged"
)]
pub mod regime {
    include!(concat!(env!("OUT_DIR"), "/regime.rs"));

    pub struct Input {
        pattern: &'static PatternCase,
        reference: regex::Regex,
        text: String,
        repetitions: usize,
        engine: String,
    }

    pub fn warm(ours: bool) -> Input {
        let name = std::env::var("REGEXITY_ORIGINAL_CASE").expect("explicit original regime");
        let repetitions = std::env::var("REGEXITY_ORIGINAL_REPETITIONS")
            .expect("explicit native repetitions")
            .parse()
            .expect("positive repetitions");
        assert!(repetitions > 0);
        let (pattern, regime) = parse_case(&name);
        let text = regime.materialize(pattern.sample);
        let reference = reference(pattern.pattern);
        let a = original_loop(pattern, &reference, &text, &"ours".to_owned(), repetitions);
        let b = original_loop(pattern, &reference, &text, &"regex".to_owned(), repetitions);
        super::attest(&name, text.as_bytes(), a, b, repetitions);
        Input {
            pattern,
            reference,
            text,
            repetitions,
            engine: if ours { "ours" } else { "regex" }.to_owned(),
        }
    }

    pub fn run(input: &Input) -> usize {
        original_loop(
            input.pattern,
            &input.reference,
            &input.text,
            &input.engine,
            input.repetitions,
        )
    }
}

pub enum Input {
    #[cfg(feature = "performance")]
    Performance(performance::Input),
    Regime(regime::Input),
}

pub fn warm(ours: bool) -> &'static Input {
    let input = match std::env::var("REGEXITY_ORIGINAL_SUITE")
        .expect("explicit original suite")
        .as_str()
    {
        #[cfg(feature = "performance")]
        "performance" => Input::Performance(performance::warm(ours)),
        "regime" => Input::Regime(regime::warm(ours)),
        other => panic!("unknown original suite: {other}"),
    };
    Box::leak(Box::new(input))
}

pub fn run(input: &Input, _ours: bool) -> usize {
    match input {
        #[cfg(feature = "performance")]
        Input::Performance(input) => performance::run(input, _ours),
        Input::Regime(input) => regime::run(input),
    }
}
