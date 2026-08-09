#![allow(
    missing_docs,
    missing_debug_implementations,
    dead_code,
    clippy::panic,
    clippy::unwrap_used,
    reason = "benchmark harness"
)]

use regexity_macros_impl::{RegexBuilder, dialect::Dialect};
use std::hint::black_box;

#[path = "matcher_loss_families/fixtures.rs"]
mod matcher_loss_fixtures;
use matcher_loss_fixtures::*;
use std::env;
use std::sync::OnceLock;

include!("support/gungraun_config.rs");

const CELLS: &[(&Fixture, &str)] = &[
    (&ERROR, "a-run-256"),
    (&ERROR, "a-run-1024"),
    (&END, "a-run-65536"),
    (&ALTERNATION, "literal-dense"),
    (&ALTERNATION, "zero-run"),
    (&ALTERNATION, "empty"),
    (&SEMVER, "ascii-prose"),
    (&VERSION, "ascii-prose"),
    (&INTEGER, "literal-sparse"),
    (&ERROR, "valid"),
    (&END, "unicode-valid"),
    (&ALTERNATION, "valid"),
    (&SEMVER, "valid"),
    (&VERSION, "unicode-valid"),
    (&INTEGER, "valid"),
    (&ERROR, "near-miss"),
    (&SEMVER, "near-miss"),
    (&VERSION, "near-miss"),
    (&ERROR, "a-run-65536"),
    (&ERROR, "unicode-miss-65536"),
    (&END, "bounded-end-ascii-65536"),
    (&END, "bounded-end-unicode-65536"),
    (&END, "unicode-short-end"),
    (&VERSION, "version-dense"),
    (&VERSION, "version-punctuation"),
    (&VERSION, "version-digit-near"),
    (&VERSION, "version-boundary-near"),
    (&VERSION, "version-chain"),
    (&VERSION, "version-unicode-prose"),
    (&SEMVER, "semver-dense"),
    (&SEMVER, "semver-dots"),
    (&SEMVER, "semver-incomplete"),
    (&SEMVER, "semver-chain"),
    (&SEMVER, "semver-suffix"),
    (&SEMVER, "semver-suffix-near"),
    (&SEMVER, "semver-unicode"),
    (&SEMVER, "semver-unicode-prose"),
    (&SEMVER, "semver-suffix-unbroken"),
    (&ERROR, "error-mixed-letters"),
    (&ERROR, "error-suffix-dense"),
    (&ERROR, "error-suffix-near"),
    (&ERROR, "error-prefix-long"),
    (&ERROR, "error-branches"),
    (&ERROR, "error-unicode-folded"),
    (&ERROR, "error-unicode-prose"),
    (&ERROR, "error-unicode-hit"),
    (&ERROR, "error-unicode-near"),
    (&ERROR, "error-minimal-prefix"),
    (&ERROR, "error-punctuation-hit"),
    (&ERROR, "error-delayed-punctuation"),
    (&INTEGER, "integer-dense"),
    (&INTEGER, "integer-long-decimal"),
    (&INTEGER, "integer-long-hex"),
    (&INTEGER, "integer-long-binary"),
    (&INTEGER, "integer-invalid-prefix"),
    (&INTEGER, "integer-overlap"),
    (&INTEGER, "integer-signs"),
    (&INTEGER, "integer-unicode"),
    (&INTEGER, "integer-near"),
    (&INTEGER, "integer-minimal"),
    (&ALTERNATION, "alternation-long-digits"),
    (&ALTERNATION, "alternation-date-prefix"),
    (&ALTERNATION, "alternation-escaped-long"),
    (&ALTERNATION, "alternation-dash-long"),
    (&ALTERNATION, "alternation-dense-dates"),
    (&ALTERNATION, "alternation-widths"),
    (&ALTERNATION, "alternation-unicode"),
    (&ALTERNATION, "alternation-ordinary-dots"),
    (&ALTERNATION, "alternation-boundary"),
    (&ALTERNATION, "alternation-unicode-long"),
];

struct Input {
    fixture: &'static Fixture,
    text: String,
    reference: regex::Regex,
}

fn setup(index: usize) -> &'static Input {
    static INPUTS: [OnceLock<Input>; CELLS.len()] = [const { OnceLock::new() }; CELLS.len()];
    INPUTS[index].get_or_init(|| prepare(index))
}

fn prepare(index: usize) -> Input {
    let (fixture, regime) = CELLS[index];
    let text = input(fixture, regime);
    let reference = regex::Regex::new(fixture.pattern).unwrap();
    assert_eq!((fixture.count)(&text), reference.find_iter(&text).count());
    Input {
        fixture,
        text,
        reference,
    }
}

#[metabench::benchmark(LOSSES, "matcher", "losses")]
#[bench::error_256(args = (0usize), setup = setup)]
#[bench::error_1024(args = (1usize), setup = setup)]
#[bench::end_65536(args = (2usize), setup = setup)]
#[bench::alternation_dense(args = (3usize), setup = setup)]
#[bench::alternation_zeros(args = (4usize), setup = setup)]
#[bench::alternation_empty(args = (5usize), setup = setup)]
#[bench::semver_prose(args = (6usize), setup = setup)]
#[bench::version_prose(args = (7usize), setup = setup)]
#[bench::integer_sparse(args = (8usize), setup = setup)]
#[bench::error_valid(args = (9usize), setup = setup)]
#[bench::end_unicode(args = (10usize), setup = setup)]
#[bench::alternation_valid(args = (11usize), setup = setup)]
#[bench::semver_valid(args = (12usize), setup = setup)]
#[bench::version_unicode(args = (13usize), setup = setup)]
#[bench::integer_valid(args = (14usize), setup = setup)]
#[bench::error_near(args = (15usize), setup = setup)]
#[bench::semver_near(args = (16usize), setup = setup)]
#[bench::version_near(args = (17usize), setup = setup)]
#[bench::version_dense(args = (23usize), setup = setup)]
#[bench::version_punctuation(args = (24usize), setup = setup)]
#[bench::version_digit_near(args = (25usize), setup = setup)]
#[bench::version_boundary_near(args = (26usize), setup = setup)]
#[bench::version_chain(args = (27usize), setup = setup)]
#[bench::version_unicode_prose(args = (28usize), setup = setup)]
#[bench::semver_dense(args = (29usize), setup = setup)]
#[bench::semver_dots(args = (30usize), setup = setup)]
#[bench::semver_incomplete(args = (31usize), setup = setup)]
#[bench::semver_chain(args = (32usize), setup = setup)]
#[bench::semver_suffix(args = (33usize), setup = setup)]
#[bench::semver_suffix_near(args = (34usize), setup = setup)]
#[bench::semver_unicode(args = (35usize), setup = setup)]
#[bench::semver_unicode_prose(args = (36usize), setup = setup)]
#[bench::semver_suffix_unbroken(args = (37usize), setup = setup)]
#[bench::error_mixed_letters(args = (38usize), setup = setup)]
#[bench::error_suffix_dense(args = (39usize), setup = setup)]
#[bench::error_suffix_near(args = (40usize), setup = setup)]
#[bench::error_prefix_long(args = (41usize), setup = setup)]
#[bench::error_branches(args = (42usize), setup = setup)]
#[bench::error_unicode_folded(args = (43usize), setup = setup)]
#[bench::error_unicode_prose(args = (44usize), setup = setup)]
#[bench::error_unicode_hit(args = (45usize), setup = setup)]
#[bench::error_unicode_near(args = (46usize), setup = setup)]
#[bench::error_minimal_prefix(args = (47usize), setup = setup)]
#[bench::error_punctuation_hit(args = (48usize), setup = setup)]
#[bench::error_delayed_punctuation(args = (49usize), setup = setup)]
#[bench::integer_dense(args = (50usize), setup = setup)]
#[bench::integer_long_decimal(args = (51usize), setup = setup)]
#[bench::integer_long_hex(args = (52usize), setup = setup)]
#[bench::integer_long_binary(args = (53usize), setup = setup)]
#[bench::integer_invalid_prefix(args = (54usize), setup = setup)]
#[bench::integer_overlap(args = (55usize), setup = setup)]
#[bench::integer_signs(args = (56usize), setup = setup)]
#[bench::integer_unicode(args = (57usize), setup = setup)]
#[bench::integer_near(args = (58usize), setup = setup)]
#[bench::integer_minimal(args = (59usize), setup = setup)]
#[bench::alternation_long_digits(args = (60usize), setup = setup)]
#[bench::alternation_date_prefix(args = (61usize), setup = setup)]
#[bench::alternation_escaped_long(args = (62usize), setup = setup)]
#[bench::alternation_dash_long(args = (63usize), setup = setup)]
#[bench::alternation_dense_dates(args = (64usize), setup = setup)]
#[bench::alternation_widths(args = (65usize), setup = setup)]
#[bench::alternation_unicode(args = (66usize), setup = setup)]
#[bench::alternation_ordinary_dots(args = (67usize), setup = setup)]
#[bench::alternation_boundary(args = (68usize), setup = setup)]
#[bench::alternation_unicode_long(args = (69usize), setup = setup)]
fn count(input: &'static Input) -> usize {
    (input.fixture.count)(black_box(&input.text))
}

#[metabench::benchmark(REFERENCE, "matcher", "reference")]
#[bench::error_256(args = (0usize), setup = setup)]
#[bench::error_1024(args = (1usize), setup = setup)]
#[bench::end_65536(args = (2usize), setup = setup)]
#[bench::alternation_dense(args = (3usize), setup = setup)]
#[bench::alternation_zeros(args = (4usize), setup = setup)]
#[bench::alternation_empty(args = (5usize), setup = setup)]
#[bench::semver_prose(args = (6usize), setup = setup)]
#[bench::version_prose(args = (7usize), setup = setup)]
#[bench::integer_sparse(args = (8usize), setup = setup)]
#[bench::error_valid(args = (9usize), setup = setup)]
#[bench::end_unicode(args = (10usize), setup = setup)]
#[bench::alternation_valid(args = (11usize), setup = setup)]
#[bench::semver_valid(args = (12usize), setup = setup)]
#[bench::version_unicode(args = (13usize), setup = setup)]
#[bench::integer_valid(args = (14usize), setup = setup)]
#[bench::error_near(args = (15usize), setup = setup)]
#[bench::semver_near(args = (16usize), setup = setup)]
#[bench::version_near(args = (17usize), setup = setup)]
#[bench::version_dense(args = (23usize), setup = setup)]
#[bench::version_punctuation(args = (24usize), setup = setup)]
#[bench::version_digit_near(args = (25usize), setup = setup)]
#[bench::version_boundary_near(args = (26usize), setup = setup)]
#[bench::version_chain(args = (27usize), setup = setup)]
#[bench::version_unicode_prose(args = (28usize), setup = setup)]
#[bench::semver_dense(args = (29usize), setup = setup)]
#[bench::semver_dots(args = (30usize), setup = setup)]
#[bench::semver_incomplete(args = (31usize), setup = setup)]
#[bench::semver_chain(args = (32usize), setup = setup)]
#[bench::semver_suffix(args = (33usize), setup = setup)]
#[bench::semver_suffix_near(args = (34usize), setup = setup)]
#[bench::semver_unicode(args = (35usize), setup = setup)]
#[bench::semver_unicode_prose(args = (36usize), setup = setup)]
#[bench::semver_suffix_unbroken(args = (37usize), setup = setup)]
#[bench::error_mixed_letters(args = (38usize), setup = setup)]
#[bench::error_suffix_dense(args = (39usize), setup = setup)]
#[bench::error_suffix_near(args = (40usize), setup = setup)]
#[bench::error_prefix_long(args = (41usize), setup = setup)]
#[bench::error_branches(args = (42usize), setup = setup)]
#[bench::error_unicode_folded(args = (43usize), setup = setup)]
#[bench::error_unicode_prose(args = (44usize), setup = setup)]
#[bench::error_unicode_hit(args = (45usize), setup = setup)]
#[bench::error_unicode_near(args = (46usize), setup = setup)]
#[bench::error_minimal_prefix(args = (47usize), setup = setup)]
#[bench::error_punctuation_hit(args = (48usize), setup = setup)]
#[bench::error_delayed_punctuation(args = (49usize), setup = setup)]
#[bench::integer_dense(args = (50usize), setup = setup)]
#[bench::integer_long_decimal(args = (51usize), setup = setup)]
#[bench::integer_long_hex(args = (52usize), setup = setup)]
#[bench::integer_long_binary(args = (53usize), setup = setup)]
#[bench::integer_invalid_prefix(args = (54usize), setup = setup)]
#[bench::integer_overlap(args = (55usize), setup = setup)]
#[bench::integer_signs(args = (56usize), setup = setup)]
#[bench::integer_unicode(args = (57usize), setup = setup)]
#[bench::integer_near(args = (58usize), setup = setup)]
#[bench::integer_minimal(args = (59usize), setup = setup)]
#[bench::alternation_long_digits(args = (60usize), setup = setup)]
#[bench::alternation_date_prefix(args = (61usize), setup = setup)]
#[bench::alternation_escaped_long(args = (62usize), setup = setup)]
#[bench::alternation_dash_long(args = (63usize), setup = setup)]
#[bench::alternation_dense_dates(args = (64usize), setup = setup)]
#[bench::alternation_widths(args = (65usize), setup = setup)]
#[bench::alternation_unicode(args = (66usize), setup = setup)]
#[bench::alternation_ordinary_dots(args = (67usize), setup = setup)]
#[bench::alternation_boundary(args = (68usize), setup = setup)]
#[bench::alternation_unicode_long(args = (69usize), setup = setup)]
fn reference_count(input: &'static Input) -> usize {
    input.reference.find_iter(black_box(&input.text)).count()
}

#[metabench::benchmark(LARGE, "matcher", "large")]
#[bench::error_ascii_65536(args = (18usize), setup = setup)]
#[bench::error_unicode_65536(args = (19usize), setup = setup)]
#[bench::end_ascii_65536(args = (20usize), setup = setup)]
#[bench::end_unicode_65536(args = (21usize), setup = setup)]
#[bench::end_unicode_short(args = (22usize), setup = setup)]
fn large_count(input: &'static Input) -> usize {
    (input.fixture.count)(black_box(&input.text))
}

#[metabench::benchmark(LARGE_REFERENCE, "matcher", "large_reference")]
#[bench::error_ascii_65536(args = (18usize), setup = setup)]
#[bench::error_unicode_65536(args = (19usize), setup = setup)]
#[bench::end_ascii_65536(args = (20usize), setup = setup)]
#[bench::end_unicode_65536(args = (21usize), setup = setup)]
#[bench::end_unicode_short(args = (22usize), setup = setup)]
fn large_reference_count(input: &'static Input) -> usize {
    input.reference.find_iter(black_box(&input.text)).count()
}

fn no_timing(_: &mut criterion::Criterion) {
    panic!("use --gungraun: this target measures only instruction counts");
}

mod runner {
    use super::*;
    metabench::main!(
        criterion = no_timing,
        gungraun = {
            config = instruction_config();
        },
        benchmarks = [LOSSES, REFERENCE, LARGE, LARGE_REFERENCE]
    );
    pub(super) fn run() {
        main();
    }
}

fn main() {
    if env::args().nth(1).as_deref() == Some("--plans") {
        for fixture in ORDINARY {
            let (_, facts) = RegexBuilder::new(fixture.name, fixture.pattern)
                .dialect(Dialect::Rust)
                .build_reporting()
                .unwrap();
            println!("{}:\n{facts:#?}", fixture.name);
        }
    } else {
        runner::run();
    }
}
