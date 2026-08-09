#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(
    Expression3107,
    r"(image/*|audio/*|video/*|application/octet-stream|multipart/form-data)",
    dialect = DotNet
);
regex!(
    Expression7541,
    r"\\u+(00[0-1][\dA-Fa-f]|00[8-9][\dA-Fa-f]|00[aA][dD]|034[fF]|070[fF]|180[eE]|200[b-fB-F]|202[a-eA-E]|206[0-4a-fA-F]|[fF]{3}[9a-bA-B]|[fF][eE][fF]{2})",
    dialect = Java
);
regex!(
    Expression712,
    r"(.+)\[([^\]]+)\]\.?(.*)$",
    dialect = JavaScript
);
regex!(Expression2569, r"([a-z]+?){1}", dialect = Pcre);
regex!(
    Expression5334,
    r#"["'“”‘’][^"'“”‘’]*["'“”‘’]"#,
    dialect = Rust
);

fn spans<R: Regex>(regex: &R, haystack: &str) -> Vec<(usize, usize)> {
    regex
        .find_iter(haystack)
        .map(|m| (m.start(), m.end()))
        .collect()
}

fn oracle_spans(regex: &regex::Regex, haystack: &str) -> Vec<(usize, usize)> {
    regex
        .find_iter(haystack)
        .map(|m| (m.start(), m.end()))
        .collect()
}

#[test]
fn total_compilation_witnesses_execute() {
    assert!(Expression3107.is_match("image/png"));
    assert!(Expression7541.is_match(r"\u00ad"));
}

#[test]
fn specialized_count_witnesses_match_regex_1_12_4_spans_and_captures() {
    fn assert_case<R: Regex>(ours: &R, pattern: &str, haystacks: &[&str]) {
        let oracle = regex::Regex::new(pattern).unwrap();
        for &haystack in haystacks {
            assert_eq!(
                spans(ours, haystack),
                oracle_spans(&oracle, haystack),
                "{pattern:?} on {haystack:?}"
            );
            assert_eq!(
                ours.count(haystack),
                oracle.find_iter(haystack).count(),
                "{pattern:?} on {haystack:?}"
            );
            let got = ours.captures(haystack).map(|captures| {
                (0..captures.len())
                    .map(|index| captures.get(index).map(|m| (m.start(), m.end())))
                    .collect::<Vec<_>>()
            });
            let want = oracle.captures(haystack).map(|captures| {
                (0..captures.len())
                    .map(|index| captures.get(index).map(|m| (m.start(), m.end())))
                    .collect::<Vec<_>>()
            });
            assert_eq!(got, want, "{pattern:?} captures on {haystack:?}");
        }
    }

    assert_case(
        &Expression712,
        r"(.+)\[([^\]]+)\]\.?(.*)$",
        &[r"(.+)\[([^\]]+)\]\.?(.*)$", "prefix[field].tail"],
    );
    assert_case(
        &Expression2569,
        r"([a-z]+?){1}",
        &["abcdefghijklmnopqrstuvwxyz", "a1bc2def"],
    );
    assert_case(
        &Expression5334,
        r#"["'“”‘’][^"'“”‘’]*["'“”‘’]"#,
        &[r#"["'“”‘’][^"'“”‘’]*["'“”‘’]"#, r#""a" 'b' “c”"#],
    );
}
