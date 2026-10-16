use sha2::{Digest, Sha256};

#[cfg(not(feature = "corpus"))]
#[allow(dead_code)]
#[path = "../../../crates/regexity/examples/cmp_set.rs"]
mod cmp_set;

#[cfg(feature = "corpus")]
fn cells() -> Vec<serde_json::Value> {
    regexity_bench_corpus::MEASUREMENT_RECIPES.iter().map(|recipe| {
        let input = (recipe.input)();
        serde_json::json!({
            "id": format!("curated_runtime/{}", recipe.name),
            "name": recipe.name, "pattern": recipe.pattern,
            "pattern_sha256": hash(recipe.pattern.as_bytes()),
            "model": recipe.model, "unicode": recipe.unicode,
            "case_insensitive": recipe.case_insensitive,
            "expected": recipe.expected, "input_recipe": recipe.input_recipe,
            "input_sha256": hash(input.as_bytes()), "input_bytes": input.len(),
            "pcre2_unsupported": recipe.pcre2_unsupported,
            "re2_unsupported": recipe.re2_unsupported,
            "source": "crates/regexity_bench_corpus/fixtures/manifest.rs",
            "native_handler": "Scenario::{ours,theirs}; original run_str/run_bytes/run_reference model dispatcher",
        })
    }).collect()
}

#[cfg(not(feature = "corpus"))]
fn cells() -> Vec<serde_json::Value> {
    let mut cells = Vec::new();
    let input = include_bytes!("../../../crates/regexity/benches/sherlock.txt");
    cmp_set::visit_cases(|name, patterns, _, _| {
        for operation in ["matches", "is_match"] {
            cells.push(serde_json::json!({
                "id": format!("cmp_set/{name}/{operation}"), "name": name,
                "patterns": patterns, "patterns_sha256": hash(serde_json::to_string(patterns).expect("patterns").as_bytes()),
                "model": operation, "unicode": true, "case_insensitive": false,
                "input_recipe": "file:crates/regexity/benches/sherlock.txt; unchanged whole file",
                "input_sha256": hash(input), "input_bytes": input.len(),
                "source": "crates/regexity/examples/cmp_set.rs::visit_cases",
                "native_handler": "original report function-pointer closures; RegexSet::matches/is_match",
                "set_index": cells.len(),
            }));
        }
    });
    cells
}

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn main() {
    for mut cell in cells() {
        cell["iterations"] = 1.into();
        cell["owner"] = "01a142f6-db20-75a3-842c-eab351016fd1".into();
        cell["regime"] = "exact-original-source".into();
        cell["status"] = "awaiting-native-measurement".into();
        println!("GAP_CELL={cell}");
    }
}
