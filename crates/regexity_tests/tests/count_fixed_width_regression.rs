//! Count must enumerate the same non-overlapping matches as `find_iter`, including
//! fixed-width fields separated by literals. Patterns use the shared Rust dialect.

#![allow(missing_docs, reason = "integration test cases, not public API")]

use std::ops::Range;

use regexity::{Regex, regex};

fn haystacks(field: &str, separator: &str, repeats: usize, extra: &[&str]) -> Vec<String> {
    let valid = vec![field; repeats + 1].join(separator);
    let mut texts = vec![
        String::new(),
        valid.clone(),
        format!("!{valid}!"),
        format!("{valid}{valid}"),
        format!("{valid}!{valid}!{valid}"),
        format!("\u{e9}{valid}\u{1f642}{valid}"),
        format!("\n{valid}\n{valid}\n"),
        format!("{valid}!{field}"),
        format!("{}{valid}", "!".repeat(4095)),
        format!("{}{valid}", "!".repeat(4096)),
        format!("{}{valid}", "!".repeat(32 * 1024)),
    ];
    // Every shorter prefix and every one-character corruption is a near miss;
    // the oracle also covers unanchored matches that survive the corruption.
    texts.extend(valid.char_indices().map(|(end, _)| valid[..end].to_owned()));
    for (index, character) in valid.char_indices() {
        let mut corrupted = valid.clone();
        corrupted.replace_range(index..index + character.len_utf8(), "!");
        texts.push(corrupted);
    }
    texts.push(valid.replace(separator, "?"));
    for records in [8, 16, 17, 32] {
        texts.push(vec![valid.as_str(); records].join(separator));
        texts.push(vec![valid.as_str(); records].join("!"));
        if !separator.is_empty() {
            texts.push(format!("{}{valid}", separator.repeat(records)));
        }
    }
    texts.extend(extra.iter().map(|text| (*text).to_owned()));
    texts
}

fn check(
    pattern: &str,
    texts: &[String],
    count: impl Fn(&str) -> usize,
    spans: impl Fn(&str) -> Vec<Range<usize>>,
    find: impl Fn(&str) -> Option<Range<usize>>,
    is_match: impl Fn(&str) -> bool,
) {
    let reference = regex::Regex::new(pattern).expect("shared Rust pattern must compile");
    let mut failures = Vec::new();
    let mut matching_texts = 0;
    for text in texts {
        let expected: Vec<_> = reference.find_iter(text).map(|m| m.range()).collect();
        matching_texts += usize::from(!expected.is_empty());
        let actual_spans = spans(text);
        let actual_count = count(text);
        let actual_find = find(text);
        let actual_is_match = is_match(text);
        if actual_spans != expected
            || actual_count != expected.len()
            || actual_find.as_ref() != expected.first()
            || actual_is_match != !expected.is_empty()
        {
            let preview: String = text.chars().take(80).collect();
            failures.push(format!(
                "{pattern:?}, bytes={}, prefix={preview:?}: Count={actual_count}, \
                 find_iter={actual_spans:?}, Find={actual_find:?}, \
                 IsMatch={actual_is_match}, regex={expected:?}",
                text.len(),
            ));
        }
    }
    assert!(matching_texts > 0, "matrix must contain a positive match");
    assert!(
        failures.is_empty(),
        "{} of {} inputs disagree:\n{}",
        failures.len(),
        texts.len(),
        failures.join("\n"),
    );
}

macro_rules! fixed_fields {
    ($name:ident, $pattern:literal, $field:literal, $separator:literal, $repeats:literal
        $(, [$($extra:expr),* $(,)?])? $(,)?
    ) => {
        #[test]
        fn $name() {
            regex!(Matcher, $pattern, dialect = Rust);
            let texts = haystacks($field, $separator, $repeats, &[$($($extra),*)?]);
            let reference = regex::Regex::new($pattern).expect("valid matrix pattern");
            let valid = vec![$field; $repeats + 1].join($separator);
            assert_eq!(
                reference.find_iter(&valid).count(),
                1,
                "each matrix row must describe exactly one complete match",
            );
            check(
                $pattern,
                &texts,
                |text| Matcher.count(text),
                |text| Matcher.find_iter(text).map(|m| m.range()).collect(),
                |text| Matcher.find(text).map(|m| m.range()),
                |text| Matcher.is_match(text),
            );
        }
    };
}

fixed_fields!(width_one_repeat_one, r"(?:[ab]{1}:){1}[ab]{1}", "a", ":", 1);
fixed_fields!(width_one_repeat_two, r"(?:[ab]{1}:){2}[ab]{1}", "a", ":", 2);
fixed_fields!(
    width_one_repeat_three,
    r"(?:[ab]{1}:){3}[ab]{1}",
    "a",
    ":",
    3
);
fixed_fields!(
    width_two_repeat_zero,
    r"(?:[ab]{2}:){0}[ab]{2}",
    "ab",
    ":",
    0
);
fixed_fields!(
    width_two_repeat_one,
    r"(?:[ab]{2}:){1}[ab]{2}",
    "ab",
    ":",
    1
);
fixed_fields!(
    width_two_repeat_two,
    r"(?:[ab]{2}:){2}[ab]{2}",
    "ab",
    ":",
    2
);
fixed_fields!(
    width_two_repeat_three,
    r"(?:[ab]{2}:){3}[ab]{2}",
    "ab",
    ":",
    3
);
fixed_fields!(
    width_three_repeat_one,
    r"(?:[ab]{3}:){1}[ab]{3}",
    "aba",
    ":",
    1
);
fixed_fields!(
    width_three_repeat_two,
    r"(?:[ab]{3}:){2}[ab]{3}",
    "aba",
    ":",
    2
);
fixed_fields!(
    width_three_repeat_three,
    r"(?:[ab]{3}:){3}[ab]{3}",
    "aba",
    ":",
    3
);
fixed_fields!(
    width_four_repeat_three,
    r"(?:[ab]{4}:){3}[ab]{4}",
    "abba",
    ":",
    3
);

fixed_fields!(class_without_separator, r"[ab]{2}[ab]{2}", "ab", "", 1);
fixed_fields!(expanded_two_fields, r"[ab]{2}:[ab]{2}", "ab", ":", 1);
fixed_fields!(
    expanded_three_fields,
    r"[ab]{2}:[ab]{2}:[ab]{2}",
    "ab",
    ":",
    2
);
fixed_fields!(literal_fields, r"(?:ab:){2}ab", "ab", ":", 2);
fixed_fields!(digit_dash, r"(?:[0-9]{2}-){2}[0-9]{2}", "09", "-", 2);
fixed_fields!(upper_slash, r"(?:[A-Z]{2}/){2}[A-Z]{2}", "AZ", "/", 2);
fixed_fields!(
    mixed_underscore,
    r"(?:[a-z0-9]{2}_){2}[a-z0-9]{2}",
    "a9",
    "_",
    2
);
fixed_fields!(
    two_byte_separator,
    r"(?:[ab]{2}::){2}[ab]{2}",
    "ab",
    "::",
    2
);
fixed_fields!(
    escaped_dot_separator,
    r"(?:[ab]{2}\.){2}[ab]{2}",
    "ab",
    ".",
    2
);

fixed_fields!(
    original_hex_four_by_three,
    r"(?:[A-F0-9]{4}:){3}[A-F0-9]{4}",
    "A09F",
    ":",
    3,
    [" AB09:C1D2:E3F4:5678 ", "!A09F:09FC:9FC3:FC3E!"]
);
fixed_fields!(
    original_mixed_hex_class_spelling,
    r"(?:[0-9A-F]{4}:){3}[A-F0-9]{4}",
    "AB09",
    ":",
    3,
    [" AB09:C1D2:E3F4:5678 "]
);
fixed_fields!(
    captured_hex_three_by_four,
    r"((?:[A-F0-9]{3}:){4}[A-F0-9]{3})",
    "A09",
    ":",
    4
);
fixed_fields!(
    hex_three_by_four_without_capture,
    r"(?:[A-F0-9]{3}:){4}[A-F0-9]{3}",
    "A09",
    ":",
    4
);
fixed_fields!(capturing_wrapper, r"((?:[ab]{2}:){2}[ab]{2})", "ab", ":", 2);
fixed_fields!(
    named_wrapper,
    r"(?P<record>(?:[ab]{2}:){2}[ab]{2})",
    "ab",
    ":",
    2
);
fixed_fields!(
    noncapturing_wrapper,
    r"(?:(?:[ab]{2}:){2}[ab]{2})",
    "ab",
    ":",
    2
);
fixed_fields!(repeated_capture, r"([ab]{2}:){2}([ab]{2})", "ab", ":", 2);
fixed_fields!(
    repeated_named_capture,
    r"(?P<field>[ab]{2}:){2}(?P<last>[ab]{2})",
    "ab",
    ":",
    2
);
fixed_fields!(start_anchor, r"\A(?:[ab]{2}:){2}[ab]{2}", "ab", ":", 2);
fixed_fields!(end_anchor, r"(?:[ab]{2}:){2}[ab]{2}\z", "ab", ":", 2);
fixed_fields!(both_anchors, r"\A(?:[ab]{2}:){2}[ab]{2}\z", "ab", ":", 2);
fixed_fields!(
    multiline_anchors,
    r"(?m)^(?:[ab]{2}:){2}[ab]{2}$",
    "ab",
    ":",
    2
);

fixed_fields!(captured_width_one_repeat_one, r"([ab]:[ab])", "a", ":", 1);
fixed_fields!(
    captured_width_one_repeat_two,
    r"((?:[ab]:){2}[ab])",
    "a",
    ":",
    2
);
fixed_fields!(
    captured_width_two_repeat_one,
    r"([ab]{2}:[ab]{2})",
    "ab",
    ":",
    1
);
fixed_fields!(upper_width_one_repeat_one, r"[A-Z]:[A-Z]", "A", ":", 1);
fixed_fields!(
    upper_width_one_repeat_two,
    r"(?:[A-Z]:){2}[A-Z]",
    "A",
    ":",
    2
);
fixed_fields!(
    upper_width_two_repeat_one,
    r"[A-Z]{2}:[A-Z]{2}",
    "AZ",
    ":",
    1
);
fixed_fields!(
    captured_decimal_control,
    r"((?:[0-9]{2}:){2}[0-9]{2})",
    "09",
    ":",
    2
);
fixed_fields!(
    hex_decimal_only_control,
    r"(?:[A-F0-9]{4}:){3}[A-F0-9]{4}",
    "0909",
    ":",
    3
);
fixed_fields!(
    hex_initial_letter_final_digit,
    r"(?:[A-F0-9]{4}:){3}[A-F0-9]{4}",
    "A009",
    ":",
    3
);
fixed_fields!(
    hex_initial_digit_final_letter,
    r"(?:[A-F0-9]{4}:){3}[A-F0-9]{4}",
    "009F",
    ":",
    3
);
fixed_fields!(
    hex_all_letters,
    r"(?:[A-F0-9]{4}:){3}[A-F0-9]{4}",
    "ABCF",
    ":",
    3
);
fixed_fields!(
    utf8_separator,
    r"((?:[ab]{2}\x{e9}){2}[ab]{2})",
    "ab",
    "\u{e9}",
    2
);

fixed_fields!(
    segment_width_one_repeat_one_slash,
    r"(?:[A-F0-9]{1}/){1}[A-F0-9]{1}",
    "A",
    "/",
    1
);
fixed_fields!(
    segment_width_four_repeat_three_colon,
    r"(?:[A-F0-9]{4}:){3}[A-F0-9]{4}",
    "A09F",
    ":",
    3
);
fixed_fields!(
    segment_width_six_repeat_four_underscore,
    r"(?:[A-F0-9]{6}_){4}[A-F0-9]{6}",
    "A09F18",
    "_",
    4
);
fixed_fields!(
    segment_width_eight_repeat_nine_hyphen,
    r"(?:[A-F0-9]{8}-){9}[A-F0-9]{8}",
    "A09F18BC",
    "-",
    9
);
fixed_fields!(
    wider_class_fallback_control,
    r"(?:[A-Z0-9]{8}-){9}[A-Z0-9]{8}",
    "A09Z18BY",
    "-",
    9
);
