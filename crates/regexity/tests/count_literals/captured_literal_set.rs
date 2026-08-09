#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PATTERN: &str = r" --(default-user|enable-wsl1|export|help|import|import-in-place|inbox|install|list|mount|no-distribution|no-launch|set-default|shutdown|status|terminate|uninstall|unmount|unregister|update|version|web-download)";

regex!(
    CapturedOptions,
    r" --(default-user|enable-wsl1|export|help|import|import-in-place|inbox|install|list|mount|no-distribution|no-launch|set-default|shutdown|status|terminate|uninstall|unmount|unregister|update|version|web-download)",
    dialect = Rust
);
regex!(
    CapturedTerminalCalls,
    r"(start|end|range|step)\(\)",
    dialect = Rust
);
regex!(CapturedTerminalPriority, r"(ab|cab|dcab)!", dialect = Rust);
regex!(
    CapturedTerminalWords,
    r"(alpha|beta|gamma|delta)!",
    dialect = Rust
);

fn assert_parity(haystack: &str) {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        CapturedOptions.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        CapturedOptions
            .find_iter(haystack)
            .map(|matched| matched.as_str())
            .collect::<Vec<_>>(),
        reference
            .find_iter(haystack)
            .map(|matched| matched.as_str())
            .collect::<Vec<_>>(),
        "{haystack:?}"
    );
    let ours = CapturedOptions.captures(haystack);
    let theirs = reference.captures(haystack);
    for group in 0..CapturedOptions.captures_len() {
        assert_eq!(
            ours.as_ref()
                .and_then(|captures| captures.get(group))
                .map(|matched| matched.as_str()),
            theirs
                .as_ref()
                .and_then(|captures| captures.get(group))
                .map(|matched| matched.as_str()),
            "{haystack:?}, group {group}"
        );
    }
}

#[test]
fn captured_options_preserve_order_priority_and_non_overlap() {
    for option in [
        "default-user",
        "enable-wsl1",
        "export",
        "help",
        "import",
        "import-in-place",
        "inbox",
        "install",
        "list",
        "mount",
        "no-distribution",
        "no-launch",
        "set-default",
        "shutdown",
        "status",
        "terminate",
        "uninstall",
        "unmount",
        "unregister",
        "update",
        "version",
        "web-download",
    ] {
        assert_parity(&format!(" --{option}"));
    }
    for haystack in [
        "",
        " --import-in-place",
        " --import --import-in-place --install",
        "prefix --status suffix",
        " --unknown",
        " --imported",
    ] {
        assert_parity(haystack);
    }
}

#[test]
fn dense_prefix_near_misses_preserve_parity() {
    let near_misses =
        " --unknown --imports --installer --unregistered --web-downloads ".repeat(4_096);
    assert_parity(&near_misses);
}

#[test]
fn captured_terminal_literals_preserve_priority_captures_and_short_long_dispatch() {
    #[expect(
        clippy::needless_pass_by_value,
        reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
    )]
    fn check<R: Regex<str>>(matcher: R, pattern: &str, samples: &[String]) {
        let reference = regex::Regex::new(pattern)
            .expect("test fixture must compile or produce the expected match");
        for haystack in samples {
            assert_eq!(
                matcher.count(haystack),
                reference.find_iter(haystack).count(),
                "{pattern:?} on {haystack:?}"
            );
            assert_eq!(
                matcher
                    .find_iter(haystack)
                    .map(|m| (m.start(), m.end()))
                    .collect::<Vec<_>>(),
                reference
                    .find_iter(haystack)
                    .map(|m| (m.start(), m.end()))
                    .collect::<Vec<_>>(),
                "{pattern:?} on {haystack:?}"
            );
            for offset in haystack
                .char_indices()
                .map(|(at, _)| at)
                .chain([haystack.len()])
            {
                let ours = matcher.captures_at(haystack, offset);
                let theirs = reference.captures_at(haystack, offset);
                for group in 0..matcher.captures_len() {
                    assert_eq!(
                        ours.as_ref()
                            .and_then(|caps| caps.get(group))
                            .map(|m| (m.start(), m.end())),
                        theirs
                            .as_ref()
                            .and_then(|caps| caps.get(group))
                            .map(|m| (m.start(), m.end())),
                        "{pattern:?} on {haystack:?}, offset {offset}, group {group}"
                    );
                }
            }
        }
    }

    let mut samples: Vec<String> = [
        "",
        ")",
        "()",
        "end()",
        "start()end()range()step()",
        "start(end())step()",
        "start()start()",
        ")foo) range( ) end(",
        "!",
        "ab!",
        "cab!",
        "dcab!",
        "dcab!cab!ab!",
        "abc!dcabb!",
        "alpha!beta!gamma!delta!",
        "\u{03bb}start()\u{96ea}cab!alpha!",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    for length in [
        0, 1, 2, 3, 7, 15, 16, 31, 32, 63, 64, 127, 128, 255, 256, 257, 511,
    ] {
        let padding = "z".repeat(length);
        samples.extend([
            padding.clone(),
            format!("{padding}start()end()range()step()"),
            format!("{padding}dcab!cab!ab!"),
            format!("{padding}alpha!beta!gamma!delta!"),
            format!("{padding})!)start(end())\u{03bb}cab!\u{96ea}alpha!"),
        ]);
    }
    check(
        CapturedTerminalCalls,
        r"(start|end|range|step)\(\)",
        &samples,
    );
    check(CapturedTerminalPriority, r"(ab|cab|dcab)!", &samples);
    check(
        CapturedTerminalWords,
        r"(alpha|beta|gamma|delta)!",
        &samples,
    );
}
