#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(
    ListeningUrl,
    r"listening on (https?://[^\s]+)",
    dialect = Go
);
regex!(
    InstallUrl,
    r"install (?P<url>https?://\S+)",
    dialect = Python
);
regex!(
    ExtensionHost,
    r"Extension host agent listening on (.+)",
    dialect = Rust
);

fn assert_parity<R: Regex>(compiled: R, pattern: &str, haystacks: &[&str]) {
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
            "{pattern:?} on {haystack:?}"
        );
        let ours = compiled.captures(haystack);
        let theirs = reference.captures(haystack);
        for group in 0..compiled.captures_len() {
            assert_eq!(
                ours.as_ref()
                    .and_then(|captures| captures.get(group))
                    .map(|matched| matched.as_str()),
                theirs
                    .as_ref()
                    .and_then(|captures| captures.get(group))
                    .map(|matched| matched.as_str()),
                "{pattern:?} on {haystack:?}, group {group}"
            );
        }
    }
}

#[test]
fn url_tails_preserve_optional_scheme_and_unicode_whitespace() {
    let cases = [
        "",
        "listening on (http://example.test)",
        "listening on (https://例.example/δ)",
        "listening on (https://example.test/path rest",
        "listening on (https://example.test/path\u{2003}rest",
        "listening on (http://",
        "listening on (ftp://example.test)",
        "listening on (httpsx://example.test)",
        "listening on (http://one) listening on (https://two)",
    ];
    assert_parity(ListeningUrl, r"listening on (https?://[^\s]+)", &cases);

    let install_cases = [
        "",
        "install http://example.test",
        "install https://例.example/δ",
        "install https://example.test\nnext",
        "install https://example.test\u{2003}next",
        "install http://",
        "install ftp://example.test",
        "install http://one install https://two",
    ];
    assert_parity(InstallUrl, r"install (?P<url>https?://\S+)", &install_cases);
}

#[test]
fn dot_tail_preserves_newline_and_nonempty_semantics() {
    assert_parity(
        ExtensionHost,
        r"Extension host agent listening on (.+)",
        &[
            "",
            "Extension host agent listening on address",
            "Extension host agent listening on адрес 世界",
            "Extension host agent listening on ",
            "Extension host agent listening on first\nsecond",
            "Extension host agent listening on one Extension host agent listening on two",
        ],
    );
}

#[test]
fn dense_false_prefixes_preserve_parity() {
    let listening = "listening on (ftp://x listening on (httpsx://y ".repeat(4_096);
    assert_parity(
        ListeningUrl,
        r"listening on (https?://[^\s]+)",
        &[&listening],
    );
    let install = "install ftp://x install httpsx://y ".repeat(4_096);
    assert_parity(InstallUrl, r"install (?P<url>https?://\S+)", &[&install]);
}
