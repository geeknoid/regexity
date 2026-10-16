//! Faithful feature workloads with preparation outside the collected regions.

#[allow(dead_code)]
mod original {
    include!("../../../crates/regexity/benches/feature_cases.rs");
    include!(concat!(env!("OUT_DIR"), "/count_spans.rs"));
}

use original::{FEATURES, SET_FEATURES};
use std::hint::black_box;

include!(concat!(env!("OUT_DIR"), "/metadata.rs"));

enum Reference {
    Text(regex::Regex),
    Bytes(regex::bytes::Regex),
    Set(regex::RegexSet),
}

/// Prepared source workload and its independently compiled oracle.
pub struct Input {
    index: usize,
    reference: Result<Reference, String>,
}

impl Input {
    /// Materialize input, compile the oracle, and warm both exact workloads.
    pub fn setup(index: usize) -> Self {
        let input = Self {
            index,
            reference: compile_reference(index),
        };
        black_box(input.baseline());
        if input.reference.is_ok() {
            black_box(input.reference());
        }
        if let Some(actual) = original::count_spans(index) {
            assert_eq!(actual.len(), FEATURES[index].expected, "native Count/Find parity");
            if let Ok(reference) = &input.reference {
                let expected: Vec<_> = match reference {
                    Reference::Text(re) => re.find_iter(FEATURES[index].corpus.text())
                        .map(|matched| (matched.start(), matched.end())).collect(),
                    Reference::Bytes(re) => re.find_iter(FEATURES[index].corpus.bytes())
                        .map(|matched| (matched.start(), matched.end())).collect(),
                    Reference::Set(_) => unreachable!("Count source is not a set"),
                };
                assert_eq!(actual, expected, "native ordered Count spans differ");
            }
        }
        input
    }

    /// Execute the original API, reduction, corpus, and repetition count.
    pub fn baseline(&self) -> usize {
        if self.index >= FEATURES.len() {
            let case = &SET_FEATURES[self.index - FEATURES.len()];
            return (case.run)(black_box(case.corpus.text()));
        }
        let case = &FEATURES[self.index];
        let mut result = 0;
        for _ in 0..case.reps {
            result = (case.run)(black_box(case.corpus));
        }
        black_box(result)
    }

    /// Execute the same supported public operation through current `regex`.
    pub fn reference(&self) -> usize {
        let reference = self.reference.as_ref().expect("supported reference");
        if self.index >= FEATURES.len() {
            let case = &SET_FEATURES[self.index - FEATURES.len()];
            let Reference::Set(re) = reference else {
                unreachable!("set reference")
            };
            return if case.name == "set/is-match" {
                usize::from(re.is_match(black_box(case.corpus.text())))
            } else {
                re.matches(black_box(case.corpus.text())).iter().count()
            };
        }
        let case = &FEATURES[self.index];
        let mut result = 0;
        for _ in 0..case.reps {
            result = match reference {
                Reference::Bytes(re) => re.find_iter(black_box(case.corpus.bytes())).count(),
                Reference::Text(re) => {
                    let h = black_box(case.corpus.text());
                    match METADATA[self.index].0 {
                        "count" => re.find_iter(h).count(),
                        "is_match" => usize::from(re.is_match(h)),
                        "find_iter" => re.find_iter(h).map(|m| m.end() - m.start()).sum(),
                        "captures" => re
                            .captures_iter(h)
                            .map(|c| c.iter().flatten().count())
                            .sum(),
                        "captures_by_name" => re
                            .captures_iter(h)
                            .map(|c| {
                                c.name("id").map_or(0, |m| m.as_str().len())
                                    + c.name("status").map_or(0, |m| m.as_str().len())
                            })
                            .sum(),
                        "captures_read" => {
                            let mut locs = re.capture_locations();
                            let mut at = 0;
                            let mut total = 0;
                            while let Some(m) = re.captures_read_at(&mut locs, h, at) {
                                total += locs.len();
                                at = if m.end() == m.start() {
                                    m.end() + 1
                                } else {
                                    m.end()
                                };
                                if at > h.len() {
                                    break;
                                }
                            }
                            total
                        }
                        "replace" => re.replace_all(h, "<>").len(),
                        "replace_template" => re.replace_all(h, "<$2$1>").len(),
                        "split" => re.split(h).count(),
                        "validate" => h.lines().filter(|line| re.is_match(line)).count(),
                        work => panic!("unsupported reference workload {work}"),
                    }
                }
                Reference::Set(_) => unreachable!("text reference"),
            };
        }
        black_box(result)
    }
}

fn compile_reference(index: usize) -> Result<Reference, String> {
    let (work, flags, unsupported) = METADATA[index];
    if !unsupported.is_empty() {
        return Err(unsupported.to_owned());
    }
    if index >= FEATURES.len() {
        let name = SET_FEATURES[index - FEATURES.len()].name;
        let patterns: &[&str] = if name.contains("poor") {
            &[
                r"[a-z]{6}",
                r"[A-Z][a-z]+",
                r"\d+",
                r"[aeiou]{3}",
                r"[^ ]{9}",
            ]
        } else if name.contains("dense") {
            &["the", "and", "of", "to", "in"]
        } else {
            &["Sherlock", "Watson", "Baker", "Adler", "Lestrade"]
        };
        return regex::RegexSet::new(patterns)
            .map(Reference::Set)
            .map_err(|e| e.to_string());
    }
    let pattern = reference_pattern(index);
    if work == "byte_count" {
        return regex::bytes::RegexBuilder::new(&pattern)
            .unicode(false)
            .case_insensitive(flags.contains("case_insensitive"))
            .multi_line(flags.contains("multi_line"))
            .build()
            .map(Reference::Bytes)
            .map_err(|e| e.to_string());
    }
    regex::RegexBuilder::new(&pattern)
        .case_insensitive(flags.contains("case_insensitive"))
        .multi_line(flags.contains("multi_line"))
        .build()
        .map(Reference::Text)
        .map_err(|e| e.to_string())
}

fn reference_pattern(index: usize) -> String {
    if index >= FEATURES.len() {
        return String::new();
    }
    // Regexity's IsGreek is a block, whereas regex's accepted alias is a script.
    FEATURES[index]
        .pattern
        .replace(r"\p{IsGreek}", r"[\u{0370}-\u{03ff}]")
}

/// Inventory including exact corpus hashes and explicit unsupported oracle cells.
pub fn inventory() -> Vec<serde_json::Value> {
    inventory_for_indices(0..METADATA.len())
}

/// Prepare only selected original cases, leaving unrelated workloads unexecuted.
pub fn inventory_for_indices(indices: impl IntoIterator<Item = usize>) -> Vec<serde_json::Value> {
    use sha2::{Digest, Sha256};
    indices.into_iter().map(|index| {
        assert!(index < METADATA.len(), "feature case index out of range: {index}");
        let input = Input::setup(index);
        let (name, corpus, expected, pattern, reps, kind) = if index < FEATURES.len() {
            let case = &FEATURES[index];
            (case.name, case.corpus, case.expected, case.pattern, case.reps, "feature")
        } else {
            let case = &SET_FEATURES[index - FEATURES.len()];
            (case.name, case.corpus, case.expected, "", 1, "set")
        };
        let baseline = input.baseline();
        let reference = input.reference.as_ref().ok().map(|_| input.reference());
        let reference_status = match &input.reference {
            Ok(_) if reference == Some(baseline) => "parity",
            Ok(_) => "semantic-mismatch",
            Err(_) if METADATA[index].2.is_empty() => "compile-failure",
            Err(_) => "unsupported-semantic",
        };
        serde_json::json!({
            "index": index,
            "canonical_id": format!("features/features/{kind}/{name}"),
            "baseline_keys": [format!("features/features/{kind}/{name}")],
            "name": name, "operation": METADATA[index].0,
            "flags": METADATA[index].1, "pattern": pattern,
            "reference_pattern": reference_pattern(index),
            "reference_pattern_translation": if pattern.contains(r"\p{IsGreek}") {
                Some("IsGreek block -> exact U+0370..U+03FF range; not regex's Greek-script alias")
            } else { None },
            "corpus": format!("{corpus:?}"), "reps": reps,
            "input_bytes": corpus.bytes().len(),
            "input_sha256": format!("{:x}", Sha256::digest(corpus.bytes())),
            "input_recipe": "original Corpus::bytes/materialize in crates/regexity/benches/corpus.rs",
            "expected": expected, "baseline_answer": baseline,
            "baseline_status": if baseline == expected { "parity" } else { "semantic-mismatch" },
            "reference_answer": reference,
            "reference_status": reference_status,
            "reference_error": input.reference.as_ref().err(),
            "record_kind": "runtime"
        })
    }).collect()
}
