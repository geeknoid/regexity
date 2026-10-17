#![allow(long_running_const_eval)]

#[allow(
    dead_code,
    reason = "retain unchanged original benchmark suite declarations"
)]
pub mod original {
    use sha2::{Digest, Sha256};

    include!(concat!(
        env!("REGEXITY_SOURCE_ROOT"),
        "/crates/regexity/benches/instruction_label.rs"
    ));
    include!(concat!(env!("OUT_DIR"), "/original_functions.rs"));

    fn case_index() -> usize {
        let index: usize = std::env::var("REGEXITY_ORIGINAL_STRESS_INDEX")
            .expect("explicit original stress case index")
            .parse()
            .expect("numeric original stress case index");
        assert!(index <= LARGE_LITERAL_INDEX, "original stress case exists");
        index
    }

    fn metadata(
        index: usize,
        haystack: &str,
        expected: usize,
        iterations: usize,
    ) -> serde_json::Value {
        let (name, pattern) = if index == LARGE_LITERAL_INDEX {
            ("large_literal_set", large_literal_pattern())
        } else {
            let case = case(index);
            (case.name, case.pattern)
        };
        serde_json::json!({
            "index": index, "name": name, "pattern": pattern,
            "case_insensitive": false, "unicode": true,
            "iterations": iterations, "expected": expected,
            "input_bytes": haystack.len(),
            "input_sha256": format!("{:x}", Sha256::digest(haystack.as_bytes())),
        })
    }

    fn attest_setup(engine: &str, metadata: serde_json::Value) {
        eprintln!(
            "ORIGINAL_STRESS_SETUP {}",
            serde_json::json!({"engine": engine, "contract": metadata})
        );
    }

    #[must_use]
    pub fn original_regexity() -> RegexityInput {
        let index = case_index();
        assert_ne!(index, LARGE_LITERAL_INDEX);
        let input = setup_regexity(index);
        attest_setup(
            "regexity",
            metadata(index, input.haystack, input.expected, input.reps),
        );
        input
    }

    #[must_use]
    pub fn original_reference() -> ReferenceInput {
        let index = case_index();
        assert_ne!(index, LARGE_LITERAL_INDEX);
        let input = setup_reference(index);
        attest_setup(
            "reference",
            metadata(index, input.haystack, input.expected, input.reps),
        );
        input
    }

    #[must_use]
    pub fn original_literal_regexity() -> LiteralSetInput {
        assert_eq!(case_index(), LARGE_LITERAL_INDEX);
        let input = setup_literal_set();
        attest_setup(
            "regexity",
            metadata(
                LARGE_LITERAL_INDEX,
                input.haystack,
                input.expected,
                reps(LARGE_LITERAL_INDEX),
            ),
        );
        input
    }

    #[must_use]
    pub fn original_literal_reference() -> ReferenceInput {
        assert_eq!(case_index(), LARGE_LITERAL_INDEX);
        let input = setup_literal_reference();
        attest_setup(
            "reference",
            metadata(
                LARGE_LITERAL_INDEX,
                input.haystack,
                input.expected,
                input.reps,
            ),
        );
        input
    }

    // This oracle runs only in a separate process, never in a profiling setup.
    #[must_use]
    pub fn native_parity() -> serde_json::Value {
        let index = case_index();
        let (ours, reference, mut parity) = if index == LARGE_LITERAL_INDEX {
            let ours = original_literal_regexity();
            let reference = original_literal_reference();
            let parity = metadata(index, ours.haystack, ours.expected, reference.reps);
            (
                regexity_literal_set(ours),
                regex_crate_literal_set(reference),
                parity,
            )
        } else {
            let ours = original_regexity();
            let reference = original_reference();
            let parity = metadata(index, ours.haystack, ours.expected, ours.reps);
            (bench_regexity(ours), bench_regex_crate(reference), parity)
        };
        assert_eq!(ours, reference, "original repeated native reductions");
        let iterations = parity["iterations"].as_u64().expect("original repetitions");
        assert!(iterations > 0);
        let ours = u64::try_from(ours).expect("native reduction fits u64");
        let reference = u64::try_from(reference).expect("native reduction fits u64");
        assert_eq!(ours % iterations, 0);
        assert_eq!(reference % iterations, 0);
        parity["regexity"] = serde_json::json!(ours / iterations);
        parity["reference"] = serde_json::json!(reference / iterations);
        parity
    }
}
