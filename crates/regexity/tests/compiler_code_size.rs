#![allow(
    clippy::cast_precision_loss,
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    clippy::unreadable_literal,
    clippy::field_reassign_with_default,
    clippy::too_long_first_doc_paragraph,
    clippy::missing_panics_doc,
    reason = "test/bench/example code"
)]
//! Checks deterministic code generation and bounded-repeat source growth.

include!("../benches/codegen_cases.rs");

fn generated_bytes(case: &CodegenCase) -> usize {
    case.build("Probe".to_owned())
        .unwrap_or_else(|e| panic!("{} failed to compile: {e:?}", case.name))
        .to_string()
        .len()
}

#[test]
fn codegen_is_deterministic() {
    for case in CODEGEN_CASES {
        assert_eq!(
            generated_bytes(case),
            generated_bytes(case),
            "`{}` generated different output on two consecutive runs",
            case.name
        );
    }
}

#[test]
fn mandatory_repeats_limit_generated_source_growth() {
    // The build budget must bound generated size independently of mandatory
    // repeat counts and nesting depth.
    let bytes = |pattern| {
        regexity_macros_impl::RegexBuilder::new("Probe", pattern)
            .build()
            .unwrap_or_else(|e| panic!("{pattern} failed to compile: {e:?}"))
            .to_string()
            .len()
    };
    let base = bytes("(?:abc){1000}");
    for pattern in [
        "(?:abc){100000}",
        "(?:abc){4294967295}",
        "(?:(?:abc){100}){100}",
        "(?:(?:abc){1000}){1000}",
    ] {
        let got = bytes(pattern);
        assert!(
            got <= base + base / 5,
            "`{pattern}` emits {got} bytes against {base} for `(?:abc){{1000}}`; \
             emitted size is growing in the repeat count again"
        );
    }
}

#[test]
fn counting_keeps_bounded_repeats_flat() {
    // Bounds above the unroll limit use a counter. Their emitted size must
    // stay flat and remain smaller than the smaller unrolled case.
    let by = |name| {
        generated_bytes(
            CODEGEN_CASES
                .iter()
                .find(|c| c.name == name)
                .expect("test fixture must compile or produce the expected match"),
        )
    };
    let (big, huge) = (by("unroll-64"), by("unroll-1000"));
    assert!(
        huge - big < big / 10,
        "counted repeats are no longer flat in the bound: {big} at 64 vs {huge} at 1000 bytes"
    );

    // The "smaller than a bound an eighth its size" half cannot be read off the
    // corpus any more, because the corpus shapes stopped unrolling altogether: a
    // greedy loop with nothing after it is made atomic, and the atomic driver
    // counts its iterations instead of emitting copies of the body. So the
    // comparison moves to a shape that still unrolls -- the same repeat with a
    // trailing anchor, which gives the loop a continuation and takes the ending
    // argument away.
    let bytes = |pattern| {
        regexity_macros_impl::RegexBuilder::new("Probe", pattern)
            .build()
            .unwrap_or_else(|e| panic!("{pattern} failed to compile: {e:?}"))
            .to_string()
            .len()
    };
    let (small, big, huge) = (
        bytes("^(?:abc){1,8}$"),
        bytes("^(?:abc){1,64}$"),
        bytes("^(?:abc){1,1000}$"),
    );
    assert!(
        big < small,
        "the counted repeat is no longer smaller than an unrolled one an eighth its bound: {small} -> {big} bytes"
    );
    assert!(
        huge <= big + big / 10,
        "anchored counted repeats are no longer flat in the bound: {big} at 64 vs {huge} at 1000 bytes"
    );
}
