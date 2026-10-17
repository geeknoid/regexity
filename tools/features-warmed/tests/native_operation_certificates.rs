use regexity_features_warmed::{Input, inventory_for_indices};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

#[allow(dead_code)]
#[path = "../../../crates/regexity/benches/corpus.rs"]
mod corpus;

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn record(index: usize, name: &str) -> Value {
    let mut rows = inventory_for_indices([index]);
    assert_eq!(rows.len(), 1);
    let row = rows.remove(0);
    assert_eq!(row["index"], index);
    assert_eq!(row["name"], name);
    row
}

fn certificate(row: &Value) -> &Value {
    let cert = &row["parity_certificate"];
    assert_eq!(cert["schema"], "regexity-native-parity-v1");
    assert_eq!(cert["index"], row["index"]);
    assert_eq!(cert["operation"], row["operation"]);
    assert_eq!(cert["input_sha256"], row["input_sha256"]);
    assert_eq!(cert["expected"], row["expected"]);
    assert_eq!(cert["baseline_answer"], row["baseline_answer"]);
    cert
}

fn assert_parity(cert: &Value) {
    assert_eq!(cert["reference_status"], "parity");
    assert_eq!(cert["baseline_answer"], cert["expected"]);
    assert_eq!(cert["baseline_answer"], cert["reference_answer"]);
    assert!(!cert["baseline_observable"].is_null());
    assert_eq!(cert["baseline_observable"], cert["reference_observable"]);
    for engine in ["baseline", "reference"] {
        let observable = &cert[format!("{engine}_observable")];
        assert_eq!(
            cert[format!("{engine}_signature_sha256")],
            digest(&serde_json::to_vec(observable).expect("serialize snapshot"))
        );
    }
}

fn probe<'a>(snapshot: &'a Value, input: &[u8], start: usize) -> &'a Value {
    let hash = digest(input);
    let input = snapshot["search_probes"]
        .as_array()
        .expect("probe inputs")
        .iter()
        .find(|probe| probe["input_sha256"] == hash)
        .expect("required input is probed");
    &input["starts"]
        .as_array()
        .expect("original-context starts")
        .iter()
        .find(|probe| probe["start"] == start)
        .expect("required start is probed")["result"]
}

#[test]
fn count_retains_independently_ordered_spans_and_byte_total() {
    let row = record(71, "surface/count");
    let cert = certificate(&row);
    assert_parity(cert);
    let re = regex::Regex::new("[a-z]+").expect("valid oracle");
    let h = corpus::Corpus::Prose.text();
    let spans: Vec<_> = re.find_iter(h).map(|m| (m.start(), m.end())).collect();
    assert_eq!(
        cert["baseline_observable"]["observable"],
        json!({"count": 11776, "span_bytes": 48216, "spans": spans})
    );
    assert_eq!(cert["input_sha256"], digest(h.as_bytes()));
}

#[test]
fn empty_match_collection_is_present_not_unsupported() {
    let row = record(1, "prefilter/substring-miss");
    let cert = certificate(&row);
    assert_parity(cert);
    assert_eq!(
        cert["baseline_observable"]["observable"],
        json!({"count": 0, "span_bytes": 0, "spans": []})
    );
    assert_eq!(cert["timed_pair_applicability"], "applicable");
}

#[test]
fn is_match_and_find_are_not_only_scalar_reductions() {
    let matched = record(72, "surface/is-match");
    assert_parity(certificate(&matched));
    assert_eq!(
        matched["parity_certificate"]["baseline_observable"]["observable"],
        true
    );
    let found = record(73, "surface/find-iter");
    let cert = certificate(&found);
    assert_parity(cert);
    let re = regex::Regex::new("[a-z]+").expect("valid oracle");
    let spans: Vec<_> = re
        .find_iter(corpus::Corpus::Prose.text())
        .map(|m| (m.start(), m.end()))
        .collect();
    assert_eq!(cert["baseline_observable"]["observable"], json!(spans));
}

#[test]
fn captures_retain_group_positions_in_match_and_group_order() {
    let row = record(74, "surface/captures");
    let cert = certificate(&row);
    assert_parity(cert);
    let re = regex::Regex::new("([a-z]+) ([a-z]+)").expect("valid oracle");
    let groups: Vec<Vec<_>> = re
        .captures_iter(corpus::Corpus::Prose.text())
        .map(|caps| {
            caps.iter()
                .map(|m| m.map(|m| (m.start(), m.end())))
                .collect()
        })
        .collect();
    assert_eq!(
        cert["baseline_observable"]["observable"],
        json!({"names": [null, null, null], "groups": groups, "named": null})
    );
}

#[test]
fn captures_read_preserves_slots_not_just_slot_count() {
    let row = record(75, "surface/captures-read");
    let cert = certificate(&row);
    assert_parity(cert);
    let re = regex::Regex::new("([a-z]+) ([a-z]+)").expect("valid oracle");
    let groups: Vec<Vec<_>> = re
        .captures_iter(corpus::Corpus::Prose.text())
        .map(|caps| {
            caps.iter()
                .map(|m| m.map(|m| (m.start(), m.end())))
                .collect()
        })
        .collect();
    assert_eq!(cert["baseline_observable"]["observable"], json!(groups));
}

#[test]
fn named_captures_retain_names_and_requested_group_values() {
    let row = record(76, "surface/captures-by-name");
    let cert = certificate(&row);
    assert_parity(cert);
    let re =
        regex::Regex::new(r"(?<id>\d+) (?<kind>[a-z]+) path=(?<path>\S+) status=(?<status>\d+)")
            .expect("valid oracle");
    let h = corpus::Corpus::Logs.text();
    let named: Vec<_> = re
        .captures_iter(h)
        .map(|caps| ["id", "status"].map(|name| caps.name(name).map(|m| (m.start(), m.end()))))
        .collect();
    assert_eq!(
        cert["baseline_observable"]["observable"]["names"],
        json!([null, "id", "kind", "path", "status"])
    );
    assert_eq!(
        cert["baseline_observable"]["observable"]["named"],
        json!(named)
    );
}

#[test]
fn replacements_retain_actual_output_not_just_length() {
    let h = corpus::Corpus::Prose.text();
    for (index, name, pattern, replacement) in [
        (77, "surface/replace-all", "[a-z]+", "<>"),
        (78, "surface/replace-template", "([a-z])([a-z]*)", "<$2$1>"),
    ] {
        let row = record(index, name);
        let cert = certificate(&row);
        assert_parity(cert);
        let re = regex::Regex::new(pattern).expect("valid oracle");
        assert_eq!(
            cert["baseline_observable"]["observable"],
            json!(re.replace_all(h, replacement))
        );
    }
}

#[test]
fn split_retains_empty_fields_and_field_order() {
    let row = record(79, "surface/split");
    let cert = certificate(&row);
    assert_parity(cert);
    let re = regex::Regex::new("[a-z]+").expect("valid oracle");
    let fields: Vec<_> = re.split(corpus::Corpus::Prose.text()).collect();
    assert_eq!(cert["baseline_observable"]["observable"], json!(fields));
    assert_eq!(fields.len(), 11777);
}

#[test]
fn sets_retain_exact_pattern_ids_not_just_cardinality() {
    for (index, name, ids) in [
        (151, "set/literal-rich-hit", vec![0, 1, 2, 3]),
        (152, "set/literal-rich-miss", vec![]),
        (153, "set/literal-poor-hit", vec![0, 1, 2, 3, 4]),
        (154, "set/literal-poor-miss", vec![]),
        (155, "set/literal-dense", vec![0, 1, 2, 3, 4]),
        (156, "set/is-match", vec![0, 1, 2, 3]),
    ] {
        let row = record(index, name);
        let cert = certificate(&row);
        assert_parity(cert);
        assert_eq!(
            cert["baseline_observable"],
            json!({"is_match": !ids.is_empty(), "pattern_ids": ids})
        );
    }
}

#[test]
fn invalid_utf8_binary_workload_retains_byte_offsets_and_probe() {
    let row = record(116, "bytes/binary-signature");
    let cert = certificate(&row);
    assert_parity(cert);
    let h = corpus::Corpus::Binary.bytes();
    assert!(std::str::from_utf8(h).is_err());
    let re = regex::bytes::RegexBuilder::new(r"\x89PNG\r\n\x1a\n")
        .unicode(false)
        .build()
        .expect("valid byte oracle");
    let spans: Vec<_> = re.find_iter(h).map(|m| (m.start(), m.end())).collect();
    assert_eq!(
        cert["baseline_observable"]["observable"],
        json!({"count": 1, "span_bytes": 8, "spans": spans})
    );
    assert_eq!(
        probe(&cert["baseline_observable"], b"\xffa\0b\x80\n", 1),
        &json!({"is_match": false, "find": null, "iteration": null})
    );
}

#[test]
fn fixed_probes_preserve_nonzero_starts_and_utf8_boundaries() {
    let row = record(71, "surface/count");
    let cert = certificate(&row);
    let snapshot = &cert["baseline_observable"];
    assert_eq!(
        probe(snapshot, b"ab a\n", 1),
        &json!({"is_match": true, "find": [1, 2], "iteration": null})
    );
    assert_eq!(
        probe(snapshot, "a\u{e9} a\n".as_bytes(), 1),
        &json!({"is_match": true, "find": [4, 5], "iteration": null})
    );
    assert_eq!(
        probe(snapshot, b"", 0),
        &json!({"is_match": false, "find": null, "iteration": []})
    );
}

#[test]
fn multiline_anchor_keeps_original_input_at_nonzero_start() {
    let row = record(103, "anchor/multiline");
    let cert = certificate(&row);
    assert_parity(cert);
    assert_eq!(
        probe(&cert["baseline_observable"], b"\nA\n", 1),
        &json!({"is_match": true, "find": [1, 2], "iteration": null})
    );
    assert_eq!(
        probe(&cert["baseline_observable"], b"\nA\n", 2),
        &json!({"is_match": false, "find": null, "iteration": null})
    );
}

#[test]
fn final_lf_dollar_probe_is_retained_for_equivalent_rust_anchors() {
    let row = record(131, "length/uuid-accept");
    let cert = certificate(&row);
    assert_eq!(cert["timed_pair_applicability"], "applicable");
    assert!(cert["intersection_reason"].is_null());
    let line = corpus::Corpus::Uuids.text().lines().next().expect("UUID");
    let final_lf = format!("{line}\n");
    let native = probe(&cert["baseline_observable"], final_lf.as_bytes(), 0);
    let oracle = probe(&cert["reference_observable"], final_lf.as_bytes(), 0);
    assert_eq!(native["find"], Value::Null);
    assert_eq!(oracle["find"], Value::Null);
    assert_parity(cert);
    assert_eq!(row["reference_status"], "parity");
}

#[test]
fn setup_certifies_equivalent_dollar_anchors_without_blanket_exclusion() {
    let row = record(131, "length/uuid-accept");
    assert_eq!(
        Input::setup(131).parity_certificate(),
        row["parity_certificate"]
    );
}

#[test]
fn missing_cold_constructor_does_not_exclude_warm_operation() {
    let row = record(15, "prefilter/substring-short");
    let cert = certificate(&row);
    assert_parity(cert);
    assert_eq!(cert["cold_constructor"]["status"], "not-covered");
    assert!(
        !cert["cold_constructor"]["reason"]
            .as_str()
            .expect("cold reason")
            .is_empty()
    );
    assert_eq!(cert["timed_pair_applicability"], "applicable");
}

#[test]
fn unsupported_constructs_have_reasons_and_no_fake_oracle_signatures() {
    let row = record(63, "backtrack/backref");
    let cert = certificate(&row);
    assert_eq!(cert["reference_status"], "unsupported-semantic");
    assert_eq!(cert["timed_pair_applicability"], "not-applicable");
    assert!(
        cert["intersection_reason"]
            .as_str()
            .expect("construct reason")
            .contains("backreference")
    );
    assert!(cert["reference_observable"].is_null());
    assert!(cert["reference_signature_sha256"].is_null());
}

#[test]
fn push_spans_are_certified_without_claiming_a_streaming_timed_counterpart() {
    let row = record(117, "push/narrow-window");
    let cert = certificate(&row);
    assert_parity(cert);
    let re = regex::Regex::new("[a-z]{4,8}").expect("valid oracle");
    let spans: Vec<_> = re
        .find_iter(corpus::Corpus::Prose.text())
        .map(|m| (m.start(), m.end()))
        .collect();
    assert_eq!(cert["baseline_observable"], json!(spans));
    assert_eq!(cert["timed_pair_applicability"], "not-applicable");
    assert!(
        cert["oracle_scope"]
            .as_str()
            .expect("stream scope")
            .contains("whole-buffer")
    );
}

#[test]
fn stream_replace_and_split_retain_whole_output_bytes() {
    let h = corpus::Corpus::Stream.text();
    for (index, name, pattern, replace) in [
        (119, "io/push-replace-4k", "[a-z]{4,8}", true),
        (123, "split-stream/push-dense-4k", " ", false),
        (129, "split-stream/io-sparse-4k", "Sherlock", false),
    ] {
        let row = record(index, name);
        let cert = certificate(&row);
        assert_parity(cert);
        let re = regex::Regex::new(pattern).expect("valid oracle");
        let expected = if replace {
            re.replace_all(h, "<>").into_owned()
        } else {
            re.split(h).collect::<String>()
        };
        assert_eq!(cert["baseline_observable"], expected);
        assert_eq!(cert["timed_pair_applicability"], "not-applicable");
    }
}

#[test]
fn selected_inventory_is_order_preserving_and_empty_selection_is_empty() {
    assert!(inventory_for_indices([]).is_empty());
    let rows = inventory_for_indices([15, 1, 15]);
    assert_eq!(
        rows.iter().map(|row| &row["index"]).collect::<Vec<_>>(),
        vec![&json!(15), &json!(1), &json!(15)]
    );
    assert_eq!(rows[0], rows[2]);
}

#[test]
#[should_panic(expected = "feature case index out of range")]
fn invalid_inventory_index_is_explicitly_rejected() {
    inventory_for_indices([usize::MAX]);
}

#[test]
fn repeated_certification_does_not_change_the_measured_operation() {
    let input = Input::setup(15);
    let before = input.baseline();
    let first = input.parity_certificate();
    for _ in 0..3 {
        assert_eq!(input.baseline(), before);
        assert_eq!(input.reference(), before);
        assert_eq!(input.parity_certificate(), first);
    }
    assert_eq!(before, 1);
}

#[test]
fn concurrent_preparation_retains_the_same_input_identity_and_certificate() {
    let rows = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..4)
            .map(|_| scope.spawn(|| record(15, "prefilter/substring-short")))
            .collect();
        workers
            .into_iter()
            .map(|worker| worker.join().expect("preparation worker"))
            .collect::<Vec<_>>()
    });
    for row in &rows {
        assert_parity(certificate(row));
        assert_eq!(row, &rows[0]);
    }
}
