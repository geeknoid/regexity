#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(
    RouteAllFwmark,
    r"^\s*.*\s+from\s+all\s+fwmark\s+(\S+)\s+lookup\s+(\S+)\s*$",
    dialect = Go
);
regex!(
    RouteLookup,
    r"^\s*.*\s+from\s+(\S+)\s+lookup\s+(\S+)\s*$",
    dialect = Go
);
regex!(NumericRecord, r"^\s*(\d+)\s+(\S+)\s*$", dialect = Go);
regex!(WordTailRecord, r"^\s*(\w+)\s+(\w+)\s+(.+)$", dialect = Go);
regex!(
    UnicodeNumberToken,
    r"\A\s*(\d+)\s+(\S+)\s*\z",
    dialect = Rust
);
regex!(
    UnicodeWordNumberTail,
    r"\A\s*(\w+)\s+(\d+)\s+(.+)\z",
    dialect = Rust
);
regex!(
    FourCustomFields,
    r"^\s*((?:\w|\.|-)+)\s+((?:\w|\.|-)+)\s+((?:\w|\.|-)+)\s+((?:\w|\.|-)+)\s*$",
    dialect = Rust
);

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn assert_parity<R: Regex<str>>(compiled: R, pattern: &str, haystacks: &[&str]) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    for haystack in haystacks {
        assert_eq!(
            compiled.count(haystack),
            reference.find_iter(haystack).count(),
            "{pattern:?} on {haystack:?}"
        );
        assert_eq!(
            compiled.count(haystack),
            compiled.find_iter(haystack).count(),
            "count/find parity for {pattern:?} on {haystack:?}"
        );
    }
}

#[test]
fn anchored_whitespace_records_match_reference() {
    assert_parity(
        RouteLookup,
        r"^\s*.*\s+from\s+(\S+)\s+lookup\s+(\S+)\s*$",
        &[
            "",
            " from all lookup main",
            "prefix text from 10.0.0.0/8 lookup main",
            "\u{2003}prefix\tfrom\u{2002}α\u{2003}lookup\tβ\u{2009}",
            "from source lookup table",
            "x from source lookup",
            "x from source lookup table extra",
            "x\nfrom source lookup table",
            "\n\tfrom source lookup table",
        ],
    );
    assert_parity(
        RouteAllFwmark,
        r"^\s*.*\s+from\s+all\s+fwmark\s+(\S+)\s+lookup\s+(\S+)\s*$",
        &[
            " rule from all fwmark 0x1 lookup main ",
            "\tfrom all fwmark α lookup β\u{2003}",
            "rule from all fwmark lookup main",
            "rule from fwmark 1 lookup main",
            "rule from all fwmark 1 lookup main\n",
            "not whitespace\nfrom all fwmark 1 lookup main",
        ],
    );
    assert_parity(
        NumericRecord,
        r"^\s*(\d+)\s+(\S+)\s*$",
        &[
            "123 value",
            "\u{2003}١٢٣\tα\u{2009}",
            "\n42 item\n",
            "42",
            "x value",
            "42 two fields",
        ],
    );
    assert_parity(
        WordTailRecord,
        r"^\s*(\w+)\s+(\w+)\s+(.+)$",
        &[
            "alpha beta tail",
            "\u{2003}αβ\tγδ\u{2002}tail text",
            "\nalpha beta tail",
            "alpha beta ",
            "alpha beta  ",
            "alpha beta tail\n",
            "alpha\nbeta\ntail",
            "alpha beta",
        ],
    );
    assert_parity(
        FourCustomFields,
        r"^\s*((?:\w|\.|-)+)\s+((?:\w|\.|-)+)\s+((?:\w|\.|-)+)\s+((?:\w|\.|-)+)\s*$",
        &[
            "a b c d",
            "\u{2003}α.beta c-d _e f.9\u{2009}",
            "\na b c d\n",
            "a b c",
            "a b c d e",
            "a/b c d e",
        ],
    );
}

#[test]
fn captures_remain_on_the_generic_matcher() {
    let route = RouteLookup
        .captures("prefix from source lookup table")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        route
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "source"
    );
    assert_eq!(
        route
            .get(2)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "table"
    );

    let words = WordTailRecord
        .captures("alpha beta tail text")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        words
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "alpha"
    );
    assert_eq!(
        words
            .get(2)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "beta"
    );
    assert_eq!(
        words
            .get(3)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "tail text"
    );
}

#[test]
fn greedy_record_prefix_preserves_line_horizons_and_separator_boundaries() {
    for padding in [0, 1, 31, 32, 63, 64, 255, 256, 4096] {
        let prefix = "x".repeat(padding);
        for leading in ["", " ", "\n\t", "\u{2003}\n"] {
            for separator in [" ", "\n", "\n\t ", "\u{2003}", "\n\u{2003}"] {
                for record in [
                    "from source lookup table",
                    "from all fwmark 1 lookup main",
                    "fromx source lookup table",
                    "xfrom source lookup table",
                    "from source lookup table extra",
                ] {
                    let text = format!("{leading}{prefix}{separator}{record}");
                    assert_parity(RouteLookup, RouteLookup.as_str(), &[&text]);
                    assert_parity(RouteAllFwmark, RouteAllFwmark.as_str(), &[&text]);
                }
            }
        }
        let texts = [
            format!("{prefix}\nnot-prefix from source lookup table"),
            format!("{prefix}\nx from source lookup table"),
            format!("{prefix}\nfromx from source lookup table"),
            format!("{prefix}\nfrom source lookup table\n"),
            format!("{prefix}\n"),
        ];
        for text in &texts {
            assert_parity(RouteLookup, RouteLookup.as_str(), &[text]);
            assert_parity(RouteAllFwmark, RouteAllFwmark.as_str(), &[text]);
        }
    }
}

#[test]
fn bulk_record_runs_preserve_unicode_boundaries_and_tail_whitespace() {
    for length in [0, 1, 15, 16, 17, 31, 32, 63, 64, 255, 256, 257, 4096] {
        let word = "x".repeat(length);
        let digits = "7".repeat(length);
        let inputs = [
            word.clone(),
            digits.clone(),
            " ".repeat(length),
            "\n".repeat(length),
            format!("{word}α\u{2003}٣\t尾"),
            format!("{word}\u{301}\t3  "),
            format!("{word} 3 "),
            format!("{word} 3 \n"),
            format!("{word} 3 tail\n"),
            format!("{digits}٣\u{2003}value\u{2009}"),
            format!("{digits}\t{word}β\u{2003}"),
            format!("{digits}\t{word}β extra"),
            format!("{}\u{2003}٣ token", " ".repeat(length)),
            format!("\u{2003}{word}\u{2002}٣\u{2009}tail text"),
        ];
        let haystacks = inputs.iter().map(String::as_str).collect::<Vec<_>>();
        assert_parity(UnicodeNumberToken, r"\A\s*(\d+)\s+(\S+)\s*\z", &haystacks);
        assert_parity(
            UnicodeWordNumberTail,
            r"\A\s*(\w+)\s+(\d+)\s+(.+)\z",
            &haystacks,
        );
    }
}

#[test]
fn randomized_and_long_records_preserve_parity() {
    let alphabet = [
        "a", "β", "١", ".", "-", "/", " ", "\t", "\u{2003}", "\n", "from", "lookup", "fwmark",
        "all",
    ];
    let mut state = 0x9e37_79b9_u32;
    for _ in 0..384 {
        let mut haystack = String::new();
        for _ in 0..96 {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            haystack.push_str(alphabet[(state as usize) % alphabet.len()]);
        }
        assert_parity(
            RouteLookup,
            r"^\s*.*\s+from\s+(\S+)\s+lookup\s+(\S+)\s*$",
            &[&haystack],
        );
        assert_parity(NumericRecord, r"^\s*(\d+)\s+(\S+)\s*$", &[&haystack]);
        assert_parity(WordTailRecord, r"^\s*(\w+)\s+(\w+)\s+(.+)$", &[&haystack]);
        assert_parity(
            FourCustomFields,
            r"^\s*((?:\w|\.|-)+)\s+((?:\w|\.|-)+)\s+((?:\w|\.|-)+)\s+((?:\w|\.|-)+)\s*$",
            &[&haystack],
        );
    }

    let long_route = format!(
        "{} from all fwmark {} lookup {}",
        "prefix ".repeat(16_384),
        "α".repeat(32_768),
        "β".repeat(32_768)
    );
    assert_parity(
        RouteAllFwmark,
        r"^\s*.*\s+from\s+all\s+fwmark\s+(\S+)\s+lookup\s+(\S+)\s*$",
        &[&long_route],
    );
}
