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

    fn attest(
        index: usize,
        name: &str,
        pattern: &str,
        ours_count: usize,
        reference: &ReferenceInput,
    ) {
        let reference_count = reference.regex.find_iter(reference.haystack).count();
        assert_eq!(ours_count, reference.expected, "original regexity oracle");
        assert_eq!(reference_count, reference.expected, "original regex oracle");
        eprintln!(
            "ORIGINAL_STRESS {}",
            serde_json::json!({
                "index": index, "name": name, "pattern": pattern,
                "case_insensitive": false, "unicode": true,
                "iterations": reference.reps, "expected": reference.expected,
                "regexity": ours_count, "reference": reference_count,
                "input_bytes": reference.haystack.len(),
                "input_sha256": format!("{:x}", Sha256::digest(reference.haystack.as_bytes())),
            })
        );
    }

    fn warm() -> (RegexityInput, ReferenceInput) {
        let index = case_index();
        assert_ne!(index, LARGE_LITERAL_INDEX);
        let case = case(index);
        let ours = setup_regexity(index);
        let reference = setup_reference(index);
        attest(
            index,
            case.name,
            case.pattern,
            (ours.run)(ours.haystack),
            &reference,
        );
        (ours, reference)
    }

    fn warm_literal() -> (LiteralSetInput, ReferenceInput) {
        assert_eq!(case_index(), LARGE_LITERAL_INDEX);
        let ours = setup_literal_set();
        let reference = setup_literal_reference();
        attest(
            LARGE_LITERAL_INDEX,
            "large_literal_set",
            large_literal_pattern(),
            ours.set.count(ours.haystack.as_bytes()),
            &reference,
        );
        (ours, reference)
    }

    #[must_use]
    pub fn warmed_regexity() -> RegexityInput {
        warm().0
    }

    #[must_use]
    pub fn warmed_reference() -> ReferenceInput {
        warm().1
    }

    #[must_use]
    pub fn warmed_literal_regexity() -> LiteralSetInput {
        warm_literal().0
    }

    #[must_use]
    pub fn warmed_literal_reference() -> ReferenceInput {
        warm_literal().1
    }
}
