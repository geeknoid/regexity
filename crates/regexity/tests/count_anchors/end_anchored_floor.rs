#![allow(missing_docs, missing_debug_implementations, reason = "test code")]

use regexity::{Regex, regex};

regex!(
    ReleaseSuffix,
    r"(\w+)[-_](release|version)$",
    dialect = Rust
);
regex!(TagSuffix, r"([a-z]+)[._](alpha|beta)$", dialect = Rust);

#[test]
fn end_anchored_count_and_search_match_the_reference() {
    fn check<R: Regex>(ours: &R, pattern: &str) {
        let reference = regex::Regex::new(pattern)
            .expect("test fixture must compile or produce the expected match");
        let long = "a_".repeat(4096);
        for input in [
            "",
            "foo-release",
            "foo_version\n",
            "zz_alpha",
            "zz.beta",
            "abc-def-alpha",
            long.as_str(),
        ] {
            assert_eq!(
                ours.find(input).map(|m| (m.start(), m.end())),
                reference.find(input).map(|m| (m.start(), m.end())),
                "{pattern}: {input:?}",
            );
            assert_eq!(
                ours.count(input),
                reference.find_iter(input).count(),
                "{pattern}"
            );
            assert_eq!(ours.is_match(input), reference.is_match(input), "{pattern}");
        }
    }
    check(&ReleaseSuffix, r"(\w+)[-_](release|version)$");
    check(&TagSuffix, r"([a-z]+)[._](alpha|beta)$");
}

regex!(
    DotNetCsvEndZ,
    r"^\s*(?:[a-z0-9-]+)(?:\s*,\s*[a-z0-9-]+)*\s*$",
    dialect = DotNet
);
regex!(DotNetBlankOrEndZ, r"^\s*(\n|$)", dialect = DotNet);
regex!(DotNetSpaceOrBacktickEndZ, r"(\s|`)*$", dialect = DotNet);
regex!(
    DotNetLazyPathEndZ,
    r"[^\/\\]+?(\.[^\/\\\n.]+)?$",
    dialect = DotNet
);
regex!(DotNetMixedEndZ, r"^a\z?$", dialect = DotNet);
regex!(DotNetOptionalAEndZ, r"a*$", dialect = DotNet);
regex!(
    JavaPythonVersionEndZAny,
    r"python3(\.[0-9]+)?$",
    dialect = Java
);
regex!(
    JavaConnectionEndZAny,
    r"^.*(?:connection.*(?:reset|closed|abort|broken)|broken.*pipe).*$",
    dialect = Java
);

#[test]
fn end_z_and_end_z_any_count_matches_find_iter_across_terminators() {
    fn check<R: Regex>(ours: &R, name: &str, inputs: &[&str]) {
        for &input in inputs {
            let expected = ours.find_iter(input).count();
            assert_eq!(ours.count(input), expected, "{name}: {input:?}");
        }
    }

    let long_a = "a".repeat(1024);
    let long_nl = "\n".repeat(1024);
    let common = [
        "",
        "\n",
        "\n\n",
        "a",
        "a\n",
        "a\n\n",
        "a, b, c",
        "a, b, c\n",
        "   ",
        "   \n",
        "` \n",
        "The quick brown fox.\n",
        "\u{00e9} quick brown fox.\n",
        "foo.txt\n",
        "foo\nbar\n",
        "\u{00e9}\n",
        "\u{00e9}.\n",
        "\u{2003}a\n",
        "\u{2003}a\u{2003}\n",
        long_a.as_str(),
        long_nl.as_str(),
    ];

    check(&DotNetCsvEndZ, "DotNetCsvEndZ", &common);
    check(&DotNetBlankOrEndZ, "DotNetBlankOrEndZ", &common);
    check(
        &DotNetSpaceOrBacktickEndZ,
        "DotNetSpaceOrBacktickEndZ",
        &common,
    );
    check(&DotNetLazyPathEndZ, "DotNetLazyPathEndZ", &common);
    check(&DotNetMixedEndZ, "DotNetMixedEndZ", &common);
    check(&DotNetOptionalAEndZ, "DotNetOptionalAEndZ", &common);

    // Explicit multi-match checks on trailing newline.
    assert_eq!(DotNetOptionalAEndZ.count("a\n"), 2);
    assert_eq!(DotNetLazyPathEndZ.count("\n\n"), 2);
    assert_eq!(DotNetSpaceOrBacktickEndZ.count("\n\n"), 1);
    assert_eq!(DotNetMixedEndZ.count("a\n"), 1);

    let java_inputs = [
        "",
        "python3",
        "python3\n",
        "python3\r\n",
        "python3.11\r",
        "python3.11\u{0085}",
        "python3\u{2028}",
        "python3\u{2029}",
        "python3\n\n",
        "python3\r\n\r\n",
        "connection reset by peer\r\n",
        "broken pipe\u{2028}",
        "connection closed\n\n",
        "no match here\r\n",
        long_a.as_str(),
    ];
    check(
        &JavaPythonVersionEndZAny,
        "JavaPythonVersionEndZAny",
        &java_inputs,
    );
    check(
        &JavaConnectionEndZAny,
        "JavaConnectionEndZAny",
        &java_inputs,
    );
    assert_eq!(JavaPythonVersionEndZAny.count("python3\r\n"), 1);
    assert_eq!(JavaPythonVersionEndZAny.count("python3\u{2028}"), 1);
    assert_eq!(JavaPythonVersionEndZAny.count("python3\n\n"), 0);
}
