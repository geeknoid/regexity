#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(
    SshHost,
    r"ssh\s+(?:-\w+\s+\S+\s+)*(?:\S+@)?([a-zA-Z0-9][\w.-]+)",
    dialect = Rust
);
regex!(BracketField, r"\[[^]]*\]", dialect = Python);
regex!(
    CredentialsPath,
    r".*/credentials/all/?(\?.*)?$",
    dialect = Python
);
regex!(
    HostPorts,
    r"[\w./\\+@-]*[A-Za-z][\w./\\+@-]*:\d+(?::\d+)?",
    dialect = Go
);
regex!(
    NamespaceFind,
    r"(/apis/scope.grafana.app/v0alpha1/namespaces/.*/)find/(.*)$",
    dialect = Go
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
            compiled.find(haystack).map(|matched| matched.as_str()),
            reference.find(haystack).map(|matched| matched.as_str()),
            "find parity for {pattern:?} on {haystack:?}"
        );
    }
}

#[test]
fn command_context_preserves_unicode_fields_and_dense_rejection() {
    let pattern = r"ssh\s+(?:-\w+\s+\S+\s+)*(?:\S+@)?([a-zA-Z0-9][\w.-]+)";
    let dense = "ssh".repeat(32_768);
    assert_parity(
        SshHost,
        pattern,
        &[
            "",
            "ssh host.example",
            "ssh\u{2003}-опция\u{2003}значение\u{2003}user@host.example",
            "ssh -p 22 host",
            "ssh -p host",
            "ssh user@h",
            "ssh user@host",
            "prefix ssh\t-a\t世界\tuser@host-name.example suffix",
            &dense,
        ],
    );
    assert_eq!(
        SshHost
            .captures("ssh -p 22 user@host.example")
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some("host.example")
    );
}

#[test]
fn delimited_fields_preserve_empty_nested_dense_and_unicode_bodies() {
    let pattern = r"\[[^]]*\]";
    let dense = "[][\u{3b1}\u{3b2}][open".repeat(8_192);
    assert_parity(
        BracketField,
        pattern,
        &[
            "",
            "[]",
            "[abc][\u{3b1}\u{3b2}]",
            "[[nested]",
            "[open",
            "closed]",
            "[line\nbreak]",
            &dense,
        ],
    );
}

#[test]
fn greedy_credentials_suffix_preserves_end_z_and_optional_query() {
    let pattern = r".*/credentials/all/?(\?.*)?$";
    assert_parity(
        CredentialsPath,
        pattern,
        &[
            "",
            "/credentials/all",
            "/credentials/all/",
            "/credentials/all?x=1",
            "/credentials/all/?x=1",
            "/credentials/all/extra",
            "/credentials/all first /credentials/all?last=yes",
            "/credentials/all\r\n",
            "/credentials/all?unicode=\u{4e16}\u{754c}",
        ],
    );
    assert_eq!(
        CredentialsPath.count("old /credentials/all\nnew /credentials/all/\n"),
        1
    );
    assert_eq!(
        CredentialsPath
            .captures("/credentials/all?x=1")
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some("?x=1")
    );
}

#[test]
fn host_port_tokens_preserve_unicode_word_and_digit_semantics() {
    let pattern = r"[\w./\\+@-]*[A-Za-z][\w./\\+@-]*:\d+(?::\d+)?";
    let dense = "----:123 ".repeat(16_384);
    assert_parity(
        HostPorts,
        pattern,
        &[
            "",
            "host:80",
            "user@host-name.example:443:8443",
            "123:80",
            "----:123",
            "a:",
            "a:12:34:56",
            "x a:1 b:2",
            &dense,
        ],
    );
    assert_eq!(
        HostPorts.count("\u{3b1}host\u{3b2}:\u{661}\u{662}"),
        usize::from(
            HostPorts
                .find("\u{3b1}host\u{3b2}:\u{661}\u{662}")
                .is_some()
        )
    );
    assert_eq!(
        HostPorts.count("\u{3b1}host\u{3b2}:12"),
        usize::from(HostPorts.find("\u{3b1}host\u{3b2}:12").is_some())
    );
    assert_eq!(
        HostPorts.count("host:\u{661}\u{662}"),
        usize::from(HostPorts.find("host:\u{661}\u{662}").is_some())
    );
}

#[test]
fn greedy_namespace_path_preserves_wildcards_captures_and_exact_end() {
    let pattern = r"(/apis/scope.grafana.app/v0alpha1/namespaces/.*/)find/(.*)$";
    assert_parity(
        NamespaceFind,
        pattern,
        &[
            "",
            "/apis/scope.grafana.app/v0alpha1/namespaces/ns/find/item",
            "/apis/scopeXgrafanaYapp/v0alpha1/namespaces/ns/find/item",
            "/apis/scope\u{1f980}grafana\u{4e16}app/v0alpha1/namespaces/ns/find/item",
            "/apis/scope.grafana.app/v0alpha1/namespaces/a/find/b/find/c",
            "/apis/scope.grafana.app/v0alpha1/namespaces/ns/find/item\n",
            "old\n/apis/scope.grafana.app/v0alpha1/namespaces/ns/find/item",
            "/apis/scope\ngrafana.app/v0alpha1/namespaces/ns/find/item",
        ],
    );
    let captures = NamespaceFind
        .captures("/apis/scope.grafana.app/v0alpha1/namespaces/a/find/b/find/c")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        captures.get(1).map(|matched| matched.as_str()),
        Some("/apis/scope.grafana.app/v0alpha1/namespaces/a/find/b/")
    );
    assert_eq!(captures.get(2).map(|matched| matched.as_str()), Some("c"));
}
