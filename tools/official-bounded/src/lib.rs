use sha2::{Digest, Sha256};

mod original {
    include!(concat!(env!("OUT_DIR"), "/original.rs"));

    #[cfg(any(feature = "backend", feature = "alternation"))]
    fn arguments(selector: usize, engine: &str) -> &'static [String] {
        Box::leak(vec![selector.to_string(), engine.to_owned()].into_boxed_slice())
    }

    #[cfg(any(feature = "backend", feature = "alternation"))]
    pub fn warm() -> Input {
        let index: usize = std::env::var("REGEXITY_OFFICIAL_CASE_INDEX")
            .expect("explicit original case index")
            .parse()
            .expect("numeric original case index");
        assert_eq!(
            index.to_string(),
            env!("REGEXITY_OFFICIAL_COMPILED_INDEX"),
            "runtime case must match the compiled original AST shard"
        );
        let entry = CASES.first().expect("original selected case exists");
        #[cfg(feature = "backend")]
        let (selector, bytes) = (entry.groups, entry.haystack.as_bytes());
        #[cfg(feature = "alternation")]
        let (selector, bytes) = (entry.branches, haystack());
        let ours = run(prepare(arguments(selector, "ours")));
        let reference = run(prepare(arguments(selector, "regex")));
        assert_eq!(ours, reference, "original native reduction parity");
        #[cfg(feature = "alternation")]
        let forced = run(prepare(arguments(selector, "forced-cps")));
        #[cfg(feature = "alternation")]
        assert_eq!(forced, reference, "original forced CPS reduction parity");
        let mut parity = serde_json::json!({
            "target": env!("REGEXITY_OFFICIAL_TARGET"),
            "index": index, "selector": selector,
            "pattern": entry.pattern,
            "input_bytes": bytes.len(),
            "input_sha256": super::input_sha256(bytes),
            "iterations": ITERATIONS,
            "regexity": ours, "reference": reference,
        });
        #[cfg(feature = "alternation")]
        {
            parity["forced-cps"] = serde_json::json!(forced);
        }
        // Retain one stable attestation schema across the two target features.
        #[cfg(feature = "backend")]
        {
            parity["forced-cps"] = serde_json::Value::Null;
        }
        eprintln!("ORIGINAL_OFFICIAL {parity}");
        let engine = std::env::var("REGEXITY_OFFICIAL_ENGINE").expect("explicit native engine");
        assert!(
            matches!(engine.as_str(), "ours" | "regex")
                || cfg!(feature = "alternation") && engine == "forced-cps",
            "unknown original engine"
        );
        prepare(arguments(selector, &engine))
    }

    #[cfg(feature = "reduced")]
    pub fn warm() -> Input {
        let index: usize = std::env::var("REGEXITY_OFFICIAL_CASE_INDEX")
            .expect("explicit original case index")
            .parse()
            .expect("numeric original case index");
        assert_eq!(index.to_string(), env!("REGEXITY_OFFICIAL_COMPILED_INDEX"));
        let fixture = FIXTURES.first().expect("original selected fixture");
        let operation = ["is-match", "find", "captures", "count"][index % 4];
        let args = |engine: &str| -> &'static [String] {
            Box::leak(
                vec![
                    fixture.name.to_owned(),
                    engine.to_owned(),
                    operation.to_owned(),
                ]
                .into_boxed_slice(),
            )
        };
        let ours = run(prepare(args("ours")));
        let reference = run(prepare(args("regex")));
        assert_eq!(
            ours, reference,
            "original native operation reduction parity"
        );
        let engine = std::env::var("REGEXITY_OFFICIAL_ENGINE").expect("explicit native engine");
        assert!(
            matches!(engine.as_str(), "ours" | "regex"),
            "unknown original engine"
        );
        let input = prepare(args(&engine));
        let parity = serde_json::json!({
            "target": env!("REGEXITY_OFFICIAL_TARGET"),
            "index": index, "selector": format!("{}/{}", fixture.name, operation),
            "pattern": fixture.pattern, "operation": operation,
            "input_bytes": input.haystack.len(),
            "input_sha256": super::input_sha256(input.haystack.as_bytes()),
            "iterations": input.repetitions,
            "regexity": ours, "reference": reference, "forced-cps": null,
        });
        eprintln!("ORIGINAL_OFFICIAL {parity}");
        input
    }

    #[cfg(feature = "bounded-cps")]
    pub fn warm() -> Input {
        let index: usize = std::env::var("REGEXITY_OFFICIAL_CASE_INDEX")
            .expect("explicit original case index")
            .parse()
            .expect("numeric original case index");
        assert_eq!(index.to_string(), env!("REGEXITY_OFFICIAL_COMPILED_INDEX"));
        let case = CASES.first().expect("original selected case");
        let length = [256, 257, 4096][index % 12 / 4];
        let regime = ["background", "sparse", "dense", "unicode"][index % 4];
        let args = |engine: &str| -> &'static [String] {
            Box::leak(
                vec![
                    case.name.to_owned(),
                    length.to_string(),
                    regime.to_owned(),
                    engine.to_owned(),
                ]
                .into_boxed_slice(),
            )
        };
        let ours = run(prepare(args("ours")));
        let reference = run(prepare(args("regex")));
        assert_eq!(ours, reference, "original bounded CPS Count parity");
        let engine = std::env::var("REGEXITY_OFFICIAL_ENGINE").expect("explicit native engine");
        assert!(
            matches!(engine.as_str(), "ours" | "regex"),
            "unknown original engine"
        );
        let input = prepare(args(&engine));
        let parity = serde_json::json!({
            "target": env!("REGEXITY_OFFICIAL_TARGET"),
            "index": index, "selector": format!("{}/{length}/{regime}", case.name),
            "pattern": case.pattern, "operation": "count",
            "input_bytes": input.text.len(),
            "input_sha256": super::input_sha256(input.text.as_bytes()),
            "iterations": 1, "regexity": ours, "reference": reference, "forced-cps": null,
        });
        eprintln!("ORIGINAL_OFFICIAL {parity}");
        input
    }
}

fn input_sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

pub use original::{Input, run, warm};
