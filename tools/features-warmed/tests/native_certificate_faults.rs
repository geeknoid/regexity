use regexity::{regex, regex_set};
use regexity_features_warmed::parity::{
    OracleFailure, classify_operation, native_bytes, native_set, native_text, reference_bytes,
    reference_set, reference_text,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

regex!(Letters, r"a+");
regex!(Empty, r"(?:)");
regex!(Groups, r"(?<id>a)?(?<status>b)");
regex!(Start, r"\Aa");
regex!(Boundary, r"\ba");
regex!(Dollar, r"a$", dialect = DotNet);
regex!(RustDollar, r"a$");
regex!(HighBytes, r"[\x80-\xff]+", bytes);
regex_set!(Members, ["z", "a", "ab", "b"]);

fn at<'a>(snapshot: &'a Value, h: &str, start: usize) -> &'a Value {
    let hash = format!("{:x}", Sha256::digest(h.as_bytes()));
    let input = snapshot["search_probes"]
        .as_array()
        .expect("probe inputs")
        .iter()
        .find(|probe| probe["input_sha256"] == hash)
        .expect("requested probe input");
    &input["starts"]
        .as_array()
        .expect("probe starts")
        .iter()
        .find(|probe| probe["start"] == start)
        .expect("requested original-context start")["result"]
}

fn count_snapshot() -> Value {
    native_text(&Letters, "count", "aa a")
}

fn assert_observable_mismatch(native: &Value, oracle: &Value) {
    assert_eq!(
        classify_operation(2, 2, Ok((2, native, oracle))),
        "semantic-mismatch"
    );
}

#[test]
fn equivalent_count_values_with_different_object_insertion_order_pass() {
    let native = count_snapshot();
    let re = regex::Regex::new("a+").expect("valid oracle");
    let oracle = reference_text(&re, "count", "aa a");
    assert_eq!(
        native["observable"],
        json!({"spans": [[0, 2], [3, 4]], "span_bytes": 3, "count": 2})
    );
    assert_eq!(
        classify_operation(2, 2, Ok((2, &native, &oracle))),
        "parity"
    );
}

#[test]
fn count_only_fault_fails_when_find_spans_and_timed_scalar_still_agree() {
    let oracle = count_snapshot();
    let mut native = oracle.clone();
    native["observable"]["count"] = json!(1);
    assert_observable_mismatch(&native, &oracle);
}

#[test]
fn span_total_only_fault_fails_when_count_and_spans_still_agree() {
    let oracle = count_snapshot();
    let mut native = oracle.clone();
    native["observable"]["span_bytes"] = json!(2);
    assert_observable_mismatch(&native, &oracle);
}

#[test]
fn same_count_and_same_total_cannot_hide_wrong_match_positions() {
    let oracle = count_snapshot();
    let mut native = oracle.clone();
    native["observable"]["spans"] = json!([[1, 3], [3, 4]]);
    assert_observable_mismatch(&native, &oracle);
}

#[test]
fn same_spans_in_wrong_match_order_fail() {
    let oracle = count_snapshot();
    let mut native = oracle.clone();
    native["observable"]["spans"]
        .as_array_mut()
        .expect("span array")
        .reverse();
    assert_observable_mismatch(&native, &oracle);
}

#[test]
fn wrong_nonzero_probe_result_fails_even_with_identical_main_observable() {
    let oracle = count_snapshot();
    let mut native = oracle.clone();
    native["search_probes"][0]["starts"][1]["result"]["find"] = json!([0, 2]);
    assert_observable_mismatch(&native, &oracle);
}

#[test]
fn nullable_utf8_iteration_advances_by_character_without_losing_terminal_empty() {
    let h = "\u{e9}a";
    let native = native_text(&Empty, "count", h);
    let re = regex::Regex::new("(?:)").expect("valid empty oracle");
    let oracle = reference_text(&re, "count", h);
    assert_eq!(
        native["observable"],
        json!({"count": 3, "span_bytes": 0, "spans": [[0, 0], [2, 2], [3, 3]]})
    );
    assert_eq!(
        at(&native, h, 0)["iteration"],
        json!([[0, 0], [2, 2], [3, 3]])
    );
    assert_eq!(
        classify_operation(3, 3, Ok((3, &native, &oracle))),
        "parity"
    );
    let empty = native_text(&Empty, "count", "");
    assert_eq!(
        empty["observable"],
        json!({"count": 1, "span_bytes": 0, "spans": [[0, 0]]})
    );
}

#[test]
fn optional_groups_preserve_null_slots_and_named_group_identity() {
    let native = native_text(&Groups, "captures_by_name", "b ab");
    let re = regex::Regex::new("(?<id>a)?(?<status>b)").expect("valid oracle");
    let oracle = reference_text(&re, "captures_by_name", "b ab");
    assert_eq!(
        native["observable"],
        json!({
            "names": [null, "id", "status"],
            "groups": [[[0, 1], null, [0, 1]], [[2, 4], [2, 3], [3, 4]]],
            "named": [[null, [0, 1]], [[2, 3], [3, 4]]]
        })
    );
    assert_eq!(
        classify_operation(3, 3, Ok((3, &native, &oracle))),
        "parity"
    );
}

#[test]
fn group_value_fault_fails_without_changing_number_of_groups() {
    let oracle = native_text(&Groups, "captures", "ab");
    let mut native = oracle.clone();
    native["observable"]["groups"][0][1] = json!([1, 2]);
    assert_observable_mismatch(&native, &oracle);
}

#[test]
fn swapped_groups_fail_without_changing_whole_match_or_group_count() {
    let oracle = native_text(&Groups, "captures", "ab");
    let mut native = oracle.clone();
    native["observable"]["groups"][0] = json!([[0, 2], [1, 2], [0, 1]]);
    assert_observable_mismatch(&native, &oracle);
}

#[test]
fn absent_group_cannot_be_replaced_with_a_zero_length_group() {
    let oracle = native_text(&Groups, "captures", "b");
    let mut native = oracle.clone();
    native["observable"]["groups"][0][1] = json!([0, 0]);
    assert_observable_mismatch(&native, &oracle);
}

#[test]
fn named_capture_lookup_fault_is_visible_even_when_positional_groups_agree() {
    let oracle = native_text(&Groups, "captures_by_name", "ab");
    let mut native = oracle.clone();
    native["observable"]["named"][0] = json!([[1, 2], [0, 1]]);
    assert_observable_mismatch(&native, &oracle);
}

#[test]
fn captures_read_preserves_null_slots_at_each_match() {
    let native = native_text(&Groups, "captures_read", "b ab");
    let re = regex::Regex::new("(?<id>a)?(?<status>b)").expect("valid oracle");
    let oracle = reference_text(&re, "captures_read", "b ab");
    assert_eq!(
        native["observable"],
        json!([[[0, 1], null, [0, 1]], [[2, 4], [2, 3], [3, 4]]])
    );
    assert_eq!(native, oracle);
}

#[test]
fn strict_start_anchor_is_not_rebased_to_the_supplied_start() {
    let native = native_text(&Start, "find_iter", "ba");
    let re = regex::Regex::new(r"\Aa").expect("valid oracle");
    let oracle = reference_text(&re, "find_iter", "ba");
    assert_eq!(
        at(&native, "ba", 1),
        &json!({"is_match": false, "find": null, "iteration": null})
    );
    assert_eq!(native, oracle);
}

#[test]
fn word_boundary_keeps_the_character_before_supplied_start() {
    let native = native_text(&Boundary, "find_iter", "ba a");
    let re = regex::Regex::new(r"\ba").expect("valid oracle");
    let oracle = reference_text(&re, "find_iter", "ba a");
    assert_eq!(
        at(&native, "ba a", 1),
        &json!({"is_match": true, "find": [3, 4], "iteration": null})
    );
    assert_eq!(native, oracle);
}

#[test]
fn final_lf_difference_is_not_skipped_or_called_unsupported() {
    let native = native_text(&Dollar, "count", "a");
    let re = regex::Regex::new("a$").expect("valid oracle");
    let oracle = reference_text(&re, "count", "a");
    assert_eq!(native["observable"], oracle["observable"]);
    assert_eq!(at(&native, "a\n", 0)["find"], json!([0, 1]));
    assert_eq!(at(&oracle, "a\n", 0)["find"], Value::Null);
    assert_eq!(
        classify_operation(1, 1, Ok((1, &native, &oracle))),
        "semantic-mismatch"
    );
}

#[test]
fn equivalent_rust_dollar_anchor_passes_with_final_lf_probes_present() {
    let native = native_text(&RustDollar, "count", "a");
    let re = regex::Regex::new("a$").expect("valid Rust oracle");
    let oracle = reference_text(&re, "count", "a");
    assert_eq!(at(&native, "a\n", 0)["find"], Value::Null);
    assert_eq!(
        classify_operation(1, 1, Ok((1, &native, &oracle))),
        "parity"
    );
}

#[test]
fn byte_operations_keep_raw_invalid_utf8_offsets_and_values() {
    let h = b"\xffa\0b\x80\n";
    let native = native_bytes(&HighBytes, h);
    let re = regex::bytes::RegexBuilder::new(r"[\x80-\xff]+")
        .unicode(false)
        .build()
        .expect("valid bytes oracle");
    let oracle = reference_bytes(&re, h);
    assert_eq!(
        native["observable"],
        json!({"count": 2, "span_bytes": 2, "spans": [[0, 1], [4, 5]]})
    );
    assert_eq!(
        classify_operation(2, 2, Ok((2, &native, &oracle))),
        "parity"
    );
}

#[test]
fn set_membership_is_ids_not_just_cardinality_or_boolean() {
    let native = native_set(&Members, "ab");
    let re = regex::RegexSet::new(["z", "a", "ab", "b"]).expect("valid set oracle");
    let oracle = reference_set(&re, "ab");
    assert_eq!(native, json!({"is_match": true, "pattern_ids": [1, 2, 3]}));
    assert_eq!(
        classify_operation(3, 3, Ok((3, &native, &oracle))),
        "parity"
    );
    let mut wrong = native.clone();
    wrong["pattern_ids"] = json!([0, 2, 3]);
    assert_observable_mismatch(&wrong, &oracle);
    wrong["pattern_ids"] = json!([3, 2, 1]);
    assert_observable_mismatch(&wrong, &oracle);
}

#[test]
fn same_length_wrong_replacement_output_fails() {
    let native = native_text(&Groups, "replace_template", "ab b");
    let re = regex::Regex::new("(?<id>a)?(?<status>b)").expect("valid oracle");
    let oracle = reference_text(&re, "replace_template", "ab b");
    assert_eq!(native["observable"], "<ba> <b>");
    assert_eq!(native, oracle);
    let mut wrong = native.clone();
    wrong["observable"] = json!("<ab> <b>");
    assert_observable_mismatch(&wrong, &oracle);
}

#[test]
fn split_empty_fields_and_same_count_reordered_fields_are_distinct() {
    let native = native_text(&Letters, "split", "aa-x-a");
    let re = regex::Regex::new("a+").expect("valid oracle");
    let oracle = reference_text(&re, "split", "aa-x-a");
    assert_eq!(native["observable"], json!(["", "-x-", ""]));
    assert_eq!(native, oracle);
    let mut wrong = native.clone();
    wrong["observable"] = json!(["-x-", "", ""]);
    assert_observable_mismatch(&wrong, &oracle);
}

#[test]
fn scalar_or_expected_answer_faults_fail_even_with_equal_observables() {
    let snapshot = count_snapshot();
    assert_eq!(
        classify_operation(2, 2, Ok((1, &snapshot, &snapshot))),
        "semantic-mismatch"
    );
    assert_eq!(
        classify_operation(1, 2, Ok((2, &snapshot, &snapshot))),
        "semantic-mismatch"
    );
}

#[test]
fn known_wrong_native_answer_takes_priority_over_unavailable_oracle() {
    assert_eq!(
        classify_operation(1, 2, Err(OracleFailure::Unsupported)),
        "semantic-mismatch"
    );
    assert_eq!(
        classify_operation(1, 2, Err(OracleFailure::CompileFailure)),
        "semantic-mismatch"
    );
}

#[test]
fn unavailable_oracle_distinguishes_compilation_failure_from_nonintersection() {
    assert_eq!(
        classify_operation(0, 0, Err(OracleFailure::CompileFailure)),
        "compile-failure"
    );
    assert_eq!(
        classify_operation(0, 0, Err(OracleFailure::Unsupported)),
        "unsupported-semantic"
    );
    assert_eq!(
        classify_operation(0, 0, Ok((0, &json!([]), &json!([])))),
        "parity"
    );
}
