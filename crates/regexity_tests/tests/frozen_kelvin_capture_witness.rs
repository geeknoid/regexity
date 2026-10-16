//! Standalone public-API witness for historical capture-fold classification.

use regexity::{Regex, regex};

regex!(KelvinCapture, r"(?i:(sk!|sk\?|ss!|k!))", dialect = Rust);

#[test]
fn kelvin_question_capture_entries_agree_with_rust_regex() {
    let text = "s\u{212a}?";
    let reference = regex::Regex::new(KelvinCapture.as_str()).expect("valid Rust pattern");
    let expected = reference.captures(text).map(|captures| {
        captures
            .iter()
            .map(|m| m.map(|m| m.range()))
            .collect::<Vec<_>>()
    });
    assert_eq!(expected, Some(vec![Some(0..5), Some(0..5)]));
    assert_eq!(KelvinCapture.find(text).map(|m| m.range()), Some(0..5));
    assert!(KelvinCapture.is_match(text));
    assert_eq!(KelvinCapture.count(text), 1);
    assert_eq!(
        KelvinCapture
            .find_iter(text)
            .map(|m| m.range())
            .collect::<Vec<_>>(),
        vec![0..5]
    );
    let captures = KelvinCapture.captures(text).map(|c| {
        (0..c.len())
            .map(|i| c.get(i).map(|m| m.range()))
            .collect::<Vec<_>>()
    });
    let captures_at = KelvinCapture.captures_at(text, 0).map(|c| {
        (0..c.len())
            .map(|i| c.get(i).map(|m| m.range()))
            .collect::<Vec<_>>()
    });
    let iter = KelvinCapture
        .captures_iter(text)
        .map(|c| {
            (0..c.len())
                .map(|i| c.get(i).map(|m| m.range()))
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let expected_iter = reference
        .captures_iter(text)
        .map(|c| c.iter().map(|m| m.map(|m| m.range())).collect::<Vec<_>>())
        .collect::<Vec<_>>();
    assert_eq!(
        (captures, captures_at, iter),
        (expected.clone(), expected, expected_iter),
        "input bytes: {:02x?}",
        text.as_bytes()
    );
}
