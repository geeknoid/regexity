#![allow(missing_docs, unused_macros, reason = "benchmark CLI regression tests")]

include!("../../benches/support/attribution_benchmark.rs");

#[test]
fn normal_measurement_arguments_do_not_select_legacy_profiling() {
    for (argument, next) in [
        ("--bench", None),
        ("--criterion", Some("literal")),
        ("--gungraun", Some("literal")),
        ("--gungraun-run", Some("literal")),
        ("--test", None),
        ("literal", None),
        ("literal", Some("--test")),
    ] {
        assert!(
            !profile_argument(argument, next, false),
            "{argument} {next:?}"
        );
    }
}

#[test]
fn legacy_diagnostic_arguments_keep_their_original_entry_point() {
    for (argument, next) in [
        ("literal", Some("ours")),
        ("literal", Some("regex")),
        ("16", Some("selected")),
        ("16", Some("forced-cps")),
        ("bounded", Some("4096")),
        ("--literal-miss-cases", None),
        ("--prefix-check", None),
        ("--work", None),
        ("--geometric-check", Some("literal")),
        ("--plans", None),
    ] {
        assert!(
            profile_argument(argument, next, false),
            "{argument} {next:?}"
        );
    }
}

#[test]
fn measurement_workers_bypass_legacy_argument_handling() {
    for (argument, next) in [
        ("--list", None),
        ("--plans", None),
        ("literal", Some("ours")),
        ("bounded", Some("4096")),
    ] {
        assert!(
            !profile_argument(argument, next, true),
            "{argument} {next:?}"
        );
    }
}
