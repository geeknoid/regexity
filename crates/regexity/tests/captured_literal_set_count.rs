#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PATTERN: &str = r" --(default-user|enable-wsl1|export|help|import|import-in-place|inbox|install|list|mount|no-distribution|no-launch|set-default|shutdown|status|terminate|uninstall|unmount|unregister|update|version|web-download)";

regex!(
    CapturedOptions,
    r" --(default-user|enable-wsl1|export|help|import|import-in-place|inbox|install|list|mount|no-distribution|no-launch|set-default|shutdown|status|terminate|uninstall|unmount|unregister|update|version|web-download)",
    dialect = Rust
);

fn assert_parity(haystack: &str) {
    let reference = regex::Regex::new(PATTERN).unwrap();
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
