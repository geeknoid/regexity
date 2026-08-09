#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const NEXT_PATTERN: &str = r"(?x)
    [/\\]next[/\\]dist[/\\]compiled[/\\](?:react|react-dom|react-server-dom-webpack|react-server-dom-turbopack|scheduler)[/\\]
    | node_modules[/\\](?:react|react-dom|scheduler)[/\\]
    | node_modules[/\\]next[/\\]
    | [/\\]\.next[/\\]static[/\\]chunks[/\\]webpack\.js$
    | edge-runtime-webpack\.js$
    | webpack-runtime\.js$";
const EDGE_PATTERN: &str = r#"^[\[\]{}&*!|>%@`#'"-]|:\s|:$|\s#|^\s|\s$"#;

regex!(
    NextPaths,
    r"(?x)
        [/\\]next[/\\]dist[/\\]compiled[/\\](?:react|react-dom|react-server-dom-webpack|react-server-dom-turbopack|scheduler)[/\\]
        | node_modules[/\\](?:react|react-dom|scheduler)[/\\]
        | node_modules[/\\]next[/\\]
        | [/\\]\.next[/\\]static[/\\]chunks[/\\]webpack\.js$
        | edge-runtime-webpack\.js$
        | webpack-runtime\.js$",
    dialect = Rust
);
regex!(Birthday, r"生快", dialect = Go);
regex!(ErrorString, r"Error<string>", dialect = Python);
regex!(LongAsciiRun, r"[A-Za-z0-9+/=_-]{32,}", dialect = Go);
regex!(
    EdgePairs,
    r#"^[\[\]{}&*!|>%@`#'"-]|:\s|:$|\s#|^\s|\s$"#,
    dialect = Python
);

fn assert_reference_parity<R: Regex<str>>(compiled: R, pattern: &str, haystacks: &[&str]) {
    let reference = regex::Regex::new(pattern).unwrap();
    for haystack in haystacks {
        assert_eq!(
            compiled.count(haystack),
            reference.find_iter(haystack).count(),
            "{pattern:?} on {haystack:?}"
        );
        assert_eq!(
            compiled
                .find_iter(haystack)
                .map(|matched| matched.as_str())
                .collect::<Vec<_>>(),
            reference
                .find_iter(haystack)
                .map(|matched| matched.as_str())
                .collect::<Vec<_>>(),
            "find parity for {pattern:?} on {haystack:?}"
        );
    }
}

#[test]
fn finite_path_alternatives_preserve_priority_and_end_anchors() {
    let dense_misses =
        "node_modules/reactx/webpack-runtime.jsx/next/dist/compiled/reactx/".repeat(2_048);
    assert_reference_parity(
        NextPaths,
        NEXT_PATTERN,
        &[
            "",
            "/next/dist/compiled/react/",
            r"\next\dist\compiled\react-dom\",
            "/next/dist/compiled/react-server-dom-webpack/",
            "/next/dist/compiled/react-server-dom-turbopack/",
            "node_modules/react/",
            r"node_modules\scheduler\",
            "node_modules/next/",
            "prefix/.next/static/chunks/webpack.js",
            "prefix/.next/static/chunks/webpack.js suffix",
            "prefix edge-runtime-webpack.js",
            "webpack-runtime.js",
            "webpack-runtime.jsx",
            &dense_misses,
        ],
    );
}

#[test]
fn exact_literals_preserve_utf8_and_non_overlapping_counts() {
    let unicode_dense = "生生日快生快快".repeat(8_192);
    assert_reference_parity(
        Birthday,
        r"生快",
        &[
            "",
            "生快",
            "生日快乐",
            "生快生快",
            "生生快",
            "é生快世界",
            &unicode_dense,
        ],
    );

    let ascii_dense = "Error<strinG>Error<stringx>".repeat(8_192);
    assert_reference_parity(
        ErrorString,
        r"Error<string>",
        &[
            "",
            "Error<string>",
            "xError<string>yError<string>",
            "error<string>",
            "Error<string",
            "Error<string>>",
            &ascii_dense,
        ],
    );
}

#[test]
fn long_ascii_class_runs_preserve_maximal_extent_and_threshold() {
    let below = "A".repeat(31);
    let exact = "A".repeat(32);
    let long = "A+/=_-z09".repeat(8_192);
    let split = format!("{exact}é{exact}!{below}");
    assert_reference_parity(
        LongAsciiRun,
        r"[A-Za-z0-9+/=_-]{32,}",
        &["", &below, &exact, &long, &split, "ordinary short tokens"],
    );
}

#[test]
fn mixed_edge_alternatives_preserve_python_whitespace_and_priority() {
    let dense_pairs = ":# \t".repeat(16_384);
    let dense_misses = "ordinary alpha numeric prose".repeat(4_096);
    for haystack in [
        "",
        "[text",
        ": ",
        ":\t",
        ":\u{2003}",
        "text:",
        "text #",
        " #",
        " text",
        "text ",
        "x:\u{00a0}y",
        "x\u{2003}#y",
        "x:\n",
        "x \n",
        "x:\n\n",
        &dense_pairs,
        &dense_misses,
    ] {
        assert_eq!(
            EdgePairs.count(haystack),
            EdgePairs.find_iter(haystack).count(),
            "{EDGE_PATTERN:?} on {haystack:?}"
        );
    }
}
