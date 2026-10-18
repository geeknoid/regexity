fn customer_oracle(index: usize, text: &str) -> serde_json::Value {
    macro_rules! compare {
        ($matcher:expr, $reference:expr) => {{
            let reference = regex::bytes::Regex::new($reference.as_str())
                .expect("same original customer reference pattern");
            crate::compare_str(&$matcher, &reference, text)
        }};
    }
    match index {
        0..=2 => {
            let certificate = compare!(Secret, control().secret);
            let mut pusher = Secret::pusher();
            let mut output = Vec::new();
            regexity::io::replace_all(
                &mut pusher, std::io::Cursor::new(text.as_bytes()), &mut output, "[REDACTED]",
            ).expect("in-memory streaming oracle");
            let expected = control().secret.replace_all(text, "[REDACTED]");
            assert_eq!(output, expected.as_bytes(), "complete streaming output");
            serde_json::json!({"matches": certificate, "output": output})
        }
        3..=4 => compare!(LogLine, control().log_line),
        5..=6 => compare!(Email, control().email),
        7..=8 => compare!(Uuid, control().uuid),
        9 => compare!(Url, control().url),
        10..=11 => compare!(Token, control().token),
        12..=13 => {
            let certificate = compare!(Template, control().template);
            assert_eq!(Template.replace_all(text, "<$1>"), control().template.replace_all(text, "<$1>"));
            certificate
        }
        14..=15 => {
            let certificate = compare!(Csv, control().csv);
            assert_eq!(Csv.split(text).collect::<Vec<_>>(), control().csv.split(text).collect::<Vec<_>>());
            certificate
        }
        16..=17 => {
            let actual = shared_oracles::native_set(&Routes, text);
            let expected = shared_oracles::reference_set(&control().routes, text);
            assert_eq!(actual, expected, "ordered complete routing pattern IDs");
            serde_json::json!({"actual_pattern_ids": actual, "reference_pattern_ids": expected})
        }
        _ => panic!("unknown original customer job"),
    }
}
