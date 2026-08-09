#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const OPENERS_PATTERN: &str = r"(/Users/|/home/|~/|[A-Za-z]:\\)";
const HOME_PATTERN: &str = r"(?:[A-Za-z]:[/\\]+(?i:Users)[/\\]+|/(?:home|Users)/+)[^/\\]+";
const LOOSE_PATTERN: &str = r#"(?:/|~/?|[A-Za-z]:\\)[^\s`'")\]}<>]+"#;
const MEDIA_TYPE_PATTERN: &str = r"[/+]json($|;)";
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

regex!(MediaTypeSuffix, r"[/+]json($|;)", dialect = Rust);
regex!(
    OptionalProtocolPath,
    r#"https?://[^\s<>"'`]+"#,
    dialect = Rust
);
regex!(OptionalProtocolSpace, r"https?://[^\s>]+", dialect = Rust);
regex!(
    OptionalProtocolWide,
    r#"https?://[^\s<>"'\x{3000}-\x{303F}\x{FF00}-\x{FFEF}]+"#,
    dialect = Rust
);
regex!(
    HeldOutOptionalProtocol,
    r"sftps?://[^\s<>]+",
    dialect = Rust
);
regex!(
    AtomicOptionalProtocol,
    r"(?>https?)://[^ ]+",
    dialect = DotNet
);
regex!(
    AtomicOverlappingOptional,
    r"(?>abx?)x//[^ ]+",
    dialect = DotNet
);
regex!(
    PackageClassHeader,
    r"[/\\]packages[/\\](playwright|playwright-core|utils|isomorphic|injected)[/\\]",
    dialect = Rust
);
regex!(
    HeldOutClassHeader,
    r"[/\\]artifacts[/\\](alpha|alphanumeric|beta|gamma|delta)[/\\]",
    dialect = Rust
);
regex!(
    ThreeSeparatorClassHeader,
    r"[:/\\]artifacts[/\\](alpha|alphanumeric|beta|gamma|delta)[/\\]",
    dialect = Rust
);

fn assert_parity(matcher: &impl Regex, pattern: &str, haystack: &str) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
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
fn optional_protocol_candidates_preserve_widths_unicode_tails_and_atomic_rejection() {
    for length in [0, 1, 15, 16, 31, 32, 63, 64, 255, 256, 257] {
        let decoys = "http https sftp sftps http:/ https// ".repeat(length);
        for suffix in [
            "",
            "http://one https://two sftp://three sftps://four",
            "http://é/名字 https://🦀/x sftps://é/last",
            "http://a>https://b`http://c",
            "http://a https://b http://c http://",
            "httpss://bad http://ok https://last\u{3000}after",
        ] {
            let text = format!("{decoys}{suffix}");
            assert_parity(&OptionalProtocolPath, OptionalProtocolPath.as_str(), &text);
            assert_parity(
                &OptionalProtocolSpace,
                OptionalProtocolSpace.as_str(),
                &text,
            );
            assert_parity(&OptionalProtocolWide, OptionalProtocolWide.as_str(), &text);
            assert_parity(
                &HeldOutOptionalProtocol,
                HeldOutOptionalProtocol.as_str(),
                &text,
            );
            assert_parity(&AtomicOptionalProtocol, r"https?://[^ ]+", &text);
        }
    }
    for (text, expected) in [
        ("abx//a", 0),
        ("abxx//a", 1),
        ("abxxx//a", 0),
        ("abx//a abxx//b abxxx//c", 1),
    ] {
        assert_eq!(AtomicOverlappingOptional.count(text), expected, "{text}");
    }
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

#[test]
fn dense_candidates_hand_over_to_opener_pairs() {
    let decoys = "json".repeat(600);
    for haystack in [
        format!("{decoys}/json;{decoys}+json;x/json"),
        format!("{decoys}+json;/json;{decoys}j+/json;jj"),
        format!("{decoys}+/json;{}/json", "j".repeat(5_000)),
        format!("{decoys}/jsonx+json;{decoys}"),
    ] {
        assert_parity(&MediaTypeSuffix, MEDIA_TYPE_PATTERN, &haystack);
    }
}

#[test]
fn shared_class_path_headers_preserve_starts_priority_captures_and_boundaries() {
    fn check(matcher: &impl Regex<str>) {
        let reference = regex::Regex::new(matcher.as_str())
            .expect("test fixture must compile or produce the expected match");
        let pieces = [
            "",
            "/packages/utils/",
            r"\packages\playwright-core\",
            r"/packages\injected/",
            "/packages/playwright/not",
            "xpackages/utils/",
            "/Packages/isomorphic/",
            "/paCKages/utils/",
            "/PACKAGES/utils/",
            "/packages/utils/packages/injected/",
            "/artifacts/alpha/",
            ":artifacts/beta/",
            r"\artifacts\alphanumeric\",
            "/artifacts/beta/artifacts/delta/",
            "/artifacts/gamma/λ/packages/isomorphic/",
            "/packages/",
        ];
        for padding in [0, 1, 15, 16, 31, 32, 63, 64, 127, 128, 255, 256, 257] {
            for piece in pieces {
                let text = format!("{}λ{piece}{piece}", "k".repeat(padding));
                assert_parity(matcher, matcher.as_str(), &text);
                assert_eq!(
                    matcher
                        .find_iter(&text)
                        .map(|matched| (matched.start(), matched.end()))
                        .collect::<Vec<_>>(),
                    reference
                        .find_iter(&text)
                        .map(|matched| (matched.start(), matched.end()))
                        .collect::<Vec<_>>(),
                    "{text:?}"
                );
                for offset in text.char_indices().map(|(at, _)| at).chain([text.len()]) {
                    let ours = matcher.captures_at(&text, offset);
                    let theirs = reference.captures_at(&text, offset);
                    for group in 0..matcher.captures_len() {
                        assert_eq!(
                            ours.as_ref()
                                .and_then(|caps| caps.get(group))
                                .map(|matched| (matched.start(), matched.end())),
                            theirs
                                .as_ref()
                                .and_then(|caps| caps.get(group))
                                .map(|matched| (matched.start(), matched.end())),
                            "{text:?}, offset {offset}, group {group}"
                        );
                    }
                }
            }
        }
        let decoys = "packages/ packages\\ packagej/-".repeat(256);
        assert_parity(
            matcher,
            matcher.as_str(),
            &format!("{decoys}/packages/utils//artifacts/alphanumeric/"),
        );
    }
    check(&PackageClassHeader);
    check(&HeldOutClassHeader);
    check(&ThreeSeparatorClassHeader);
}
