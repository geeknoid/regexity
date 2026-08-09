#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(
    WebpackModules,
    r"node_modules[/\\]webpack|node_modules[/\\]css-loader",
    dialect = Rust
);
regex!(Colon, r":", dialect = Python);
regex!(Comma, r",", dialect = Python);
regex!(QuotedLine, r"(?m)^>(?:[^\n]*)", dialect = Go);
regex!(
    SemanticVersion,
    r"-[v]?\d+\.\d+\.\d+([0-9A-Za-z-]+(\.[0-9A-Za-z-]+)*)?",
    dialect = Go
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
            compiled.find_iter(haystack).count(),
            reference.find_iter(haystack).count(),
            "find parity for {pattern:?} on {haystack:?}"
        );
    }
}

#[test]
fn common_prefix_class_suffixes_preserve_priority_and_non_overlap() {
    assert_parity(
        WebpackModules,
        r"node_modules[/\\]webpack|node_modules[/\\]css-loader",
        &[
            "",
            "node_modules/webpack",
            r"node_modules\css-loader",
            "node_modules/webpacknode_modules/css-loader",
            "node_modules|webpack node_modules/css",
            &" node_modules/webpack node_modules\\css-loader".repeat(2_048),
        ],
    );
}

#[test]
fn exact_bytes_use_stable_counts() {
    let dense = ":,,::,x".repeat(8_192);
    assert_parity(Colon, r":", &["", ":", "::", ",:x:", dense.as_str(), "é："]);
    assert_parity(Comma, r",", &["", ",", ",,", ":,x,", dense.as_str(), "é，"]);
}

#[test]
fn multiline_maximal_tail_preserves_line_semantics() {
    assert_parity(
        QuotedLine,
        r"(?m)^>(?:[^\n]*)",
        &[
            "",
            ">",
            ">\n>",
            "x\n>quoted\nplain\n>\r\n",
            "x>not-a-line\n>>nested",
            &">quoted\nplain\n".repeat(4_096),
        ],
    );
    assert_eq!(QuotedLine.find("x\n>quoted\n").unwrap().as_str(), ">quoted");
}

#[test]
fn semver_counts_preserve_unicode_and_captures() {
    assert_parity(
        SemanticVersion,
        r"-[v]?\d+\.\d+\.\d+([0-9A-Za-z-]+(\.[0-9A-Za-z-]+)*)?",
        &[
            "",
            "-1.2.3",
            "-v١.٢.٣",
            "-1.2.3-alpha.beta",
            "-v1.2 -1.2.3.",
            &"-v1.2.3-alpha.beta ".repeat(2_048),
        ],
    );
    let captures = SemanticVersion.captures("-v1.2.3-alpha.beta").unwrap();
    assert_eq!(captures.get(1).unwrap().as_str(), "-alpha.beta");
    assert_eq!(captures.get(2).unwrap().as_str(), ".beta");
}
