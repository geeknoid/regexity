#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(Unauthorized, r"\bunauthorized\b", dialect = Go);
regex!(Forbidden, r"\bforbidden\b", dialect = Go);
regex!(
    MockSearch,
    r"Tool `mock_mcp_mock_search` returned:|The mock_mcp_mock_search tool returned:",
    dialect = Python
);
regex!(
    Gmail,
    r"Tool `gmail` returned:|The gmail tool returned:",
    dialect = Python
);
regex!(
    Notion,
    r"Tool `notion_notion_search` returned:",
    dialect = Python
);
regex!(Phrase, r"reborn parallel echo and time", dialect = Python);
regex!(SetMessage, r"is NOT in set ", dialect = Go);
regex!(Device, r"DEVICE_DT_INST_DEFINE", dialect = Python);
regex!(CapturedDevice, r"(DEVICE_DT_INST_DEFINE)", dialect = Python);

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn assert_parity<R: Regex>(compiled: R, pattern: &str, haystacks: &[&str]) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    for haystack in haystacks {
        assert_eq!(
            compiled.count(haystack),
            reference.find_iter(haystack).count(),
            "{pattern:?} on {haystack:?}"
        );
        assert_eq!(
            compiled.find(haystack).map(|matched| matched.as_str()),
            reference.find(haystack).map(|matched| matched.as_str()),
            "{pattern:?} on {haystack:?}"
        );
    }
}

fn assert_single_literal_parity<R: Regex>(compiled: R, pattern: &str, dense: &str, no_match: &str) {
    let doubled = format!("{pattern}{pattern}");
    assert_parity(
        compiled,
        pattern,
        &["", pattern, doubled.as_str(), dense, no_match],
    );
}

#[test]
fn exact_literals_and_alternatives_preserve_priority_and_non_overlap() {
    let dense_mock = "mock_mcp_mock_search ".repeat(8_192);
    let no_match = "ab01_- ".repeat(8_192);
    assert_parity(
        MockSearch,
        r"Tool `mock_mcp_mock_search` returned:|The mock_mcp_mock_search tool returned:",
        &[
            "",
            "Tool `mock_mcp_mock_search` returned:",
            "The mock_mcp_mock_search tool returned:",
            "Tool `mock_mcp_mock_search` returned:The mock_mcp_mock_search tool returned:",
            dense_mock.as_str(),
            no_match.as_str(),
        ],
    );
    assert_parity(
        Gmail,
        r"Tool `gmail` returned:|The gmail tool returned:",
        &[
            "",
            "Tool `gmail` returned:",
            "The gmail tool returned:",
            "The gmail tool returned:Tool `gmail` returned:",
            no_match.as_str(),
        ],
    );
    assert_single_literal_parity(
        Notion,
        r"Tool `notion_notion_search` returned:",
        &dense_mock,
        &no_match,
    );
    assert_single_literal_parity(
        Phrase,
        r"reborn parallel echo and time",
        &dense_mock,
        &no_match,
    );
    assert_single_literal_parity(SetMessage, r"is NOT in set ", &dense_mock, &no_match);
    assert_single_literal_parity(Device, r"DEVICE_DT_INST_DEFINE", &dense_mock, &no_match);
    assert_single_literal_parity(
        CapturedDevice,
        r"(DEVICE_DT_INST_DEFINE)",
        &dense_mock,
        &no_match,
    );
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn assert_go_boundaries<R: Regex>(compiled: R, word: &str) {
    for (haystack, expected) in [
        (word.to_owned(), 1),
        (format!(" {word} "), 1),
        (format!("x{word}"), 0),
        (format!("{word}_"), 0),
        (format!("é{word}世界"), 0),
        (format!("é {word} 世界"), 1),
        (format!("{word}{word}"), 0),
    ] {
        assert_eq!(compiled.count(&haystack), expected, "{haystack:?}");
        assert_eq!(
            compiled.find_iter(&haystack).count(),
            expected,
            "{haystack:?}"
        );
    }
}

#[test]
fn go_word_boundaries_remain_ascii_aware() {
    assert_go_boundaries(Unauthorized, "unauthorized");
    assert_go_boundaries(Forbidden, "forbidden");
}
