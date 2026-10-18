fn stream_reference(input: &Input) -> Option<usize> {
    let work = METADATA[input.index].0;
    if !work.starts_with("push_") && !work.starts_with("io_") {
        return None;
    }
    let Reference::Text(re) = input.reference.as_ref().expect("stream reference") else {
        panic!("stream needs a text reference");
    };
    let case = &FEATURES[input.index];
    let h = black_box(case.corpus.text());
    let mut answer = 0;
    for _ in 0..case.reps {
        answer = if work == "push_blocks" {
            re.find_iter(h).count()
        } else if work.contains("replace") {
            if work.starts_with("io_") {
                let mut out = Vec::new();
                out.extend_from_slice(re.replace_all(h, "<>").as_bytes());
                out.len()
            } else {
                let mut out = String::with_capacity(h.len());
                out.push_str(&re.replace_all(h, "<>"));
                out.len()
            }
        } else if work.starts_with("io_") {
            let mut out = Vec::with_capacity(h.len());
            for piece in re.split(h) {
                out.extend_from_slice(piece.as_bytes());
            }
            out.len()
        } else {
            let mut out = String::with_capacity(h.len());
            for piece in re.split(h) {
                out.push_str(piece);
            }
            out.len()
        };
    }
    Some(black_box(answer))
}

fn rtl_certificate(input: &Input) -> serde_json::Value {
    let case = &FEATURES[input.index];
    assert!(matches!(case.pattern, "y" | "the" | "(y)" | "(the)"));
    let Reference::Text(re) = input.reference.as_ref().expect("audited literal RTL reference") else {
        panic!("RTL literal requires text regex");
    };
    let work = METADATA[input.index].0;
    let native = original::native_snapshot(input.index)["observable"].clone();
    let oracle = parity::reference_text(re, work, case.corpus.text())["observable"].clone();
    match work {
        "find_iter" | "captures" | "replace" => {}
        _ => panic!("unaudited literal RTL operation"),
    }
    assert_eq!(native, oracle, "exact original RTL ordered output");
    let actual = input.baseline();
    let expected = input.reference();
    assert_eq!(actual, expected);
    assert_eq!(actual, case.expected);
    serde_json::json!({
        "reference_status": "parity", "baseline_answer": actual, "reference_answer": expected,
        "scope": "original corpus and operation; not a general RTL search API equivalence",
        "normalization": "non-self-overlapping fixed literals y/the; original public iterators and constant replacement preserve text order; no reverse, sort, or span normalization",
        "baseline_signature_sha256": parity::signature(&native),
        "reference_signature_sha256": parity::signature(&oracle),
    })
}
