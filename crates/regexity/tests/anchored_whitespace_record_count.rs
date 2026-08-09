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
    FourCustomFields,
    r"^\s*((?:\w|\.|-)+)\s+((?:\w|\.|-)+)\s+((?:\w|\.|-)+)\s+((?:\w|\.|-)+)\s*$",
    dialect = Rust
);

fn assert_parity<R: Regex<str>>(compiled: R, pattern: &str, haystacks: &[&str]) {
    let reference = regex::Regex::new(pattern).unwrap();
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
        .unwrap();
    assert_eq!(route.get(1).unwrap().as_str(), "source");
    assert_eq!(route.get(2).unwrap().as_str(), "table");

    let words = WordTailRecord.captures("alpha beta tail text").unwrap();
    assert_eq!(words.get(1).unwrap().as_str(), "alpha");
    assert_eq!(words.get(2).unwrap().as_str(), "beta");
    assert_eq!(words.get(3).unwrap().as_str(), "tail text");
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
