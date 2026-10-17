#![allow(long_running_const_eval)]

pub mod original {
    use sha2::{Digest, Sha256};
    use std::hint::black_box;

    // Resolve only the original fixture's manifest-relative include, not the tool's manifest.
    macro_rules! env {
        ("CARGO_MANIFEST_DIR") => {
            concat!(::std::env!("REGEXITY_SOURCE_ROOT"), "/crates/regexity")
        };
        ($name:literal) => {
            ::std::env!($name)
        };
    }

    include!(concat!(
        ::std::env!("REGEXITY_SOURCE_ROOT"),
        "/crates/regexity/benches/suite.rs"
    ));
    include!(concat!(
        ::std::env!("REGEXITY_SOURCE_ROOT"),
        "/crates/regexity/benches/instruction_label.rs"
    ));
    include!(concat!(::std::env!("OUT_DIR"), "/original_functions.rs"));

    fn warm() -> (RegexityInput, ReferenceInput) {
        let index: usize = std::env::var("REGEXITY_ORIGINAL_SHERLOCK_INDEX")
            .expect("explicit original Sherlock case index")
            .parse()
            .expect("numeric original Sherlock case index");
        let case = BENCHES.get(index).expect("original Sherlock case exists");
        let ours = setup_regexity(index);
        let reference = setup_reference(index);
        let ours_count = (ours.run)(HAYSTACK);
        let reference_count = reference.regex.find_iter(HAYSTACK).count();
        assert_eq!(ours_count, case.recorded, "original regexity oracle");
        assert_eq!(reference_count, case.recorded, "original regex oracle");
        eprintln!(
            "ORIGINAL_SHERLOCK {}",
            serde_json::json!({
                "index": index,
                "name": case.name,
                "pattern": case.pattern,
                "case_insensitive": case.case_insensitive,
                "unicode": true,
                "iterations": 1,
                "expected": case.recorded,
                "regexity": ours_count,
                "reference": reference_count,
                "input_bytes": HAYSTACK.len(),
                "input_sha256": format!("{:x}", Sha256::digest(HAYSTACK.as_bytes())),
            })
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

    static BORROWED_INPUTS: std::sync::LazyLock<(RegexityInput, ReferenceInput)> =
        std::sync::LazyLock::new(warm);

    #[must_use]
    pub fn warmed_regexity_borrowed() -> &'static RegexityInput {
        &BORROWED_INPUTS.0
    }

    #[must_use]
    pub fn warmed_reference_borrowed() -> &'static ReferenceInput {
        &BORROWED_INPUTS.1
    }
}
