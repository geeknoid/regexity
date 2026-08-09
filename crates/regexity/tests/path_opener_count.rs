#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const OPENERS_PATTERN: &str = r"(/Users/|/home/|~/|[A-Za-z]:\\)";
const HOME_PATTERN: &str = r"(?:[A-Za-z]:[/\\]+(?i:Users)[/\\]+|/(?:home|Users)/+)[^/\\]+";
const LOOSE_PATTERN: &str = r#"(?:/|~/?|[A-Za-z]:\\)[^\s`'")\]}<>]+"#;
const KNOWN_PATTERN: &str = r"[A-Za-z]:[/\\](?:Code|Users|home|tmp|Projects|Work|Data|Documents|Desktop)[/\\\w.\-]*|/(?:home|Users|tmp)/[\w.\-/]*";

regex!(
    PathOpeners,
    r"(/Users/|/home/|~/|[A-Za-z]:\\)",
    dialect = Rust
);
regex!(
    HomePath,
    r"(?:[A-Za-z]:[/\\]+(?i:Users)[/\\]+|/(?:home|Users)/+)[^/\\]+",
    dialect = Rust
);
regex!(
    LoosePath,
    r#"(?:/|~/?|[A-Za-z]:\\)[^\s`'")\]}<>]+"#,
    dialect = Rust
);
regex!(
    KnownDirectoryPath,
    r"[A-Za-z]:[/\\](?:Code|Users|home|tmp|Projects|Work|Data|Documents|Desktop)[/\\\w.\-]*|/(?:home|Users|tmp)/[\w.\-/]*",
    dialect = Rust
);

fn assert_parity(matcher: &impl Regex, pattern: &str, haystack: &str) {
    let reference = regex::Regex::new(pattern).unwrap();
    assert_eq!(
        matcher.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        matcher
            .find_iter(haystack)
            .map(|matched| matched.as_str())
            .collect::<Vec<_>>(),
        reference
            .find_iter(haystack)
            .map(|matched| matched.as_str())
            .collect::<Vec<_>>(),
        "{haystack:?}"
    );
}

#[test]
fn finite_path_openers_preserve_priority_and_captures() {
    for haystack in [
        "",
        "/Users/",
        "/home/",
        "~/",
        r"C:\",
        r"z:\",
        "/users/",
        "C:/",
        "/home/~/D:\\",
    ] {
        assert_parity(&PathOpeners, OPENERS_PATTERN, haystack);
    }
    assert_parity(&PathOpeners, OPENERS_PATTERN, &"/x".repeat(2048));
    assert_eq!(
        PathOpeners
            .captures("prefix /home/")
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some("/home/")
    );
}

#[test]
fn home_paths_preserve_separator_runs_folding_and_unicode_tails() {
    for haystack in [
        r"C:\Users\alice",
        "d:/users/名字",
        r"E:/\USERS\\name",
        "/home/alice",
        "/Users/名字",
        "/home/a/Users/b",
        "/HOME/alice",
        "/home/",
        r"C:\Users\",
    ] {
        assert_parity(&HomePath, HOME_PATTERN, haystack);
    }
    assert_parity(&HomePath, HOME_PATTERN, &"a".repeat(65_536));
}

#[test]
fn loose_paths_preserve_optional_tilde_and_greedy_tails() {
    for haystack in [
        "/alpha/beta",
        "~/alpha",
        "~alpha",
        r"C:\alpha",
        "/名字",
        "/a ~/b C:\\c",
        "/",
        "~",
        r"C:\",
        "/alpha`tail",
    ] {
        assert_parity(&LoosePath, LOOSE_PATTERN, haystack);
    }
    assert_parity(&LoosePath, LOOSE_PATTERN, &":/".repeat(4096));
}

#[test]
fn known_directory_paths_preserve_keywords_and_tail_classes() {
    for haystack in [
        r"C:\Code\src",
        "d:/Users/name",
        "/home/名字/project",
        "/tmp/a-b.c",
        "C:/Unknown/file",
        "/Home/name",
        "/home/",
        "x:/Documents/a y:/Work/b",
    ] {
        assert_parity(&KnownDirectoryPath, KNOWN_PATTERN, haystack);
    }
    assert_parity(&KnownDirectoryPath, KNOWN_PATTERN, &"/false".repeat(4096));
}
