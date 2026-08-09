#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(BoundedHeading, r"\n#{1,6}\s", dialect = Rust);
regex!(GoLineRecord, r"(?m)^>> begin log \d+ <<\n", dialect = Go);
regex!(
    UnicodeLineRecord,
    r"(?m)^>> begin log \d+ <<\n",
    dialect = Rust
);

fn reference_count(pattern: &str, haystack: &str) -> usize {
    regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match")
        .find_iter(haystack)
        .count()
}

#[test]
fn bounded_heading_preserves_bounds_whitespace_and_consumed_newline() {
    let pattern = r"\n#{1,6}\s";
    let haystack = "start\n# \n######\u{2003}\n####### \n#x\n##\t\n";
    assert_eq!(BoundedHeading.count(haystack), 3);
    assert_eq!(
        BoundedHeading.count(haystack),
        reference_count(pattern, haystack)
    );
    assert_eq!(
        BoundedHeading
            .find(haystack)
            .map(|matched| matched.as_str()),
        Some("\n# ")
    );
    assert_eq!(BoundedHeading.count("\n# \n## \n### "), 3);
}

#[test]
fn line_digit_record_preserves_line_starts_and_digit_dialects() {
    let pattern = r"(?m)^>> begin log \d+ <<\n";
    let ascii = ">> begin log 1 <<\nnoise >> begin log 2 <<\n>> begin log 345 <<\n";
    assert_eq!(GoLineRecord.count(ascii), reference_count(pattern, ascii));
    assert_eq!(
        UnicodeLineRecord.count(ascii),
        reference_count(pattern, ascii)
    );
    assert_eq!(GoLineRecord.count(ascii), 2);

    let unicode = ">> begin log ١٢ <<\n>> begin log 42 <<\n";
    assert_eq!(GoLineRecord.count(unicode), 2);
    assert_eq!(UnicodeLineRecord.count(unicode), 2);
}

#[test]
fn dense_newlines_and_prefix_near_misses_match_reference() {
    let heading_pattern = r"\n#{1,6}\s";
    let line_pattern = r"(?m)^>> begin log \d+ <<\n";
    let headings = format!("{}\n###### ", "\n#######x\n#x\n######## ".repeat(2048));
    let lines = format!(
        "{}>> begin log 99 <<\n",
        ">> begin logs 1 <<\n>> begin log x <<\n> begin log 2 <<\n".repeat(2048)
    );
    assert_eq!(
        BoundedHeading.count(&headings),
        reference_count(heading_pattern, &headings)
    );
    assert_eq!(
        GoLineRecord.count(&lines),
        reference_count(line_pattern, &lines)
    );
}

#[test]
fn randomized_candidate_streams_match_reference() {
    let mut state = 0x9e37_79b9_u32;
    let alphabet = [
        "\n", "#", " ", "\t", ">", "<", "b", "e", "g", "i", "n", "l", "o", "1", "٩",
    ];
    for _ in 0..256 {
        let mut haystack = String::new();
        for _ in 0..96 {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            haystack.push_str(alphabet[(state as usize) % alphabet.len()]);
        }
        assert_eq!(
            BoundedHeading.count(&haystack),
            reference_count(r"\n#{1,6}\s", &haystack),
            "{haystack:?}"
        );
        assert_eq!(
            GoLineRecord.count(&haystack),
            reference_count(r"(?m)^>> begin log \d+ <<\n", &haystack),
            "{haystack:?}"
        );
    }
}
