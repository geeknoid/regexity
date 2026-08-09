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
//! Pins the size of the code `regexity` generates.
//!
//! Emitted bytes are what actually drive a user's build time — for a hundred
//! realistic patterns, our own analysis is 1.3% of a release build and the
//! generated Rust is the rest. Size creep is therefore a real regression, and it
//! is invisible in every other test: generated code that is 30% larger behaves
//! identically.
//!
//! Unlike a timing, this is deterministic, so it can be pinned rather than
//! merely reported. Regenerate the baseline with
//! `cargo bench --bench compile_time --features codegen -- --write`, in the same
//! commit as the change that moved it, and say why.

use std::fs;

use regexity_macros_impl::RegexBuilder;

include!("../benches/codegen_cases.rs");

fn baseline() -> Vec<(String, usize)> {
    let path = baseline_path();
    let text = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("could not read {}: {e}", path.display()));
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| parse_baseline_line(l).expect("malformed baseline line"))
        .collect()
}

fn generated_bytes(case: &CodegenCase) -> usize {
    RegexBuilder::new("Probe", case.pattern)
        .build()
        .unwrap_or_else(|e| panic!("{} failed to compile: {e:?}", case.name))
        .to_string()
        .len()
}

#[test]
fn generated_code_has_not_grown() {
    let base = baseline();
    let mut failures = Vec::new();
    for case in CODEGEN_CASES {
        let Some((_, want)) = base.iter().find(|(k, _)| k == case.name) else {
            failures.push(format!(
                "`{}` has no baseline entry; regenerate with `--write`",
                case.name
            ));
            continue;
        };
        let got = generated_bytes(case);
        let pct = (got as f64 - *want as f64) * 100.0 / *want as f64;
        if pct.abs() > TOLERANCE_PCT {
            failures.push(format!(
                "`{}` ({}): {want} -> {got} bytes ({pct:+.1}%)",
                case.name, case.about
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "generated code size moved by more than {TOLERANCE_PCT}% for {} pattern(s):\n{}\n\n\
         If this is intended, regenerate with `cargo bench --bench compile_time \
--features codegen -- --write` and explain the change in the commit message.",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn codegen_is_deterministic() {
    // The baseline is only worth pinning if the same input gives the same
    // output; a hash-ordered iteration somewhere in codegen would make every
    // comparison above a coin toss.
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
fn mandatory_repeats_are_bounded() {
    // The size baseline pins the corpus; this pins the property behind it.
    // Mandatory copies used to be emitted straight-line however many there were,
    // so `(?:abc){1000}` cost 272 404 bytes, `(?:(?:abc){100}){100}` cost
    // 2 729 367, and the million-copy nesting one integer further on was a rustc
    // invocation that does not return. The emitter's build budget caps all of
    // them at the same ceiling now, so the assertion is that the count and the
    // nesting no longer appear in the size at all.
    let bytes = |pattern| {
        RegexBuilder::new("Probe", pattern)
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
        "(?:abc){1000,}",
    ] {
        let got = bytes(pattern);
        assert!(
            got <= base + base / 10,
            "`{pattern}` emits {got} bytes against {base} for `(?:abc){{1000}}`; \
             emitted size is growing in the repeat count again"
        );
    }
}

#[test]
fn counting_keeps_bounded_repeats_flat() {
    // This case used to pin the opposite property: `(?:abc){1,64}` unrolled to
    // 36 527 bytes, six times the {1,8} case, and that was the evidence that
    // emitted size was unbounded in the repeat count. Bounds past the unroll
    // limit are now emitted as a counter, so the corpus has to pin the property
    // that replaced it -- flat in the bound, and smaller than a bound an eighth
    // its size.
    let by = |name| generated_bytes(CODEGEN_CASES.iter().find(|c| c.name == name).unwrap());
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
        RegexBuilder::new("Probe", pattern)
            .build()
            .unwrap_or_else(|e| panic!("{pattern} failed to compile: {e:?}"))
            .to_string()
            .len()
    };
    let (small, big) = (bytes("^(?:abc){1,8}$"), bytes("^(?:abc){1,64}$"));
    assert!(
        big < small,
        "the counted repeat is no longer smaller than an unrolled one an eighth its bound: {small} -> {big} bytes"
    );
}
