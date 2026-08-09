#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(SqlRoute, r"/v2/sql/?");
regex!(LoginRoute, r"/auth/login/?");
regex!(RegisterRoute, r"/auth/register/?");
regex!(RefreshRoute, r"/auth/refresh/?");
regex!(LogoutRoute, r"/auth/logout(?:-all)?/?");
regex!(
    DoorbotHistory,
    r"https:\/\/api\.ring\.com\/clients_api\/doorbots\/\d+\/history"
);
regex!(
    DoorbotHealth,
    r"https:\/\/api\.ring\.com\/clients_api\/doorbots\/\d+\/health"
);
regex!(
    ChimeHealth,
    r"https:\/\/api\.ring\.com\/clients_api\/chimes\/\d+\/health"
);
regex!(
    DingShare,
    r"https:\/\/api\.ring\.com\/clients_api\/dings\/\d+\/share/play"
);
regex!(
    ReviewChange,
    r"https:\/\/go-review\.googlesource\.com\/c\/go\/\+\/(\d+)"
);
regex!(ReleaseTag, r#"/releases/tag/([^/?#"]+)"#);
regex!(IommuGroup, r"/iommu_groups/(\d+)(/|$)");
regex!(SessionRoute, r"/v1/sessions(\?.*)?$", dialect = Python);
regex!(
    StrictSessionRoute,
    r"/v1/sessions(?:\?.*)?\z",
    dialect = Rust
);

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn assert_parity<R: Regex>(compiled: R, pattern: &str, haystacks: &[&str]) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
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
fn optional_route_slashes_preserve_greediness_and_non_overlap() {
    let cases = [
        "",
        "/v2/sql",
        "/v2/sql/",
        "/v2/sql//",
        "x/v2/sql y/v2/sql/",
        "/v2/sq",
        "/v2/sql/v2/sql",
    ];
    assert_parity(SqlRoute, r"/v2/sql/?", &cases);
    assert_parity(
        LoginRoute,
        r"/auth/login/?",
        &["/auth/login", "/auth/login/", "/auth/login//auth/login"],
    );
    assert_parity(
        RegisterRoute,
        r"/auth/register/?",
        &["/auth/register", "/auth/register/", "/auth/registerx"],
    );
    assert_parity(
        RefreshRoute,
        r"/auth/refresh/?",
        &["/auth/refresh", "/auth/refresh/", "/auth/refres"],
    );
    assert_parity(
        LogoutRoute,
        r"/auth/logout(?:-all)?/?",
        &[
            "/auth/logout",
            "/auth/logout/",
            "/auth/logout-all",
            "/auth/logout-all/",
            "/auth/logout-all//auth/logout",
            "/auth/logout-al",
            "/auth/logout-allx",
        ],
    );
}

#[test]
fn optional_query_routes_preserve_dot_and_end_anchor_semantics() {
    let cases = [
        "",
        "/v1/sessions",
        "/v1/sessions?",
        "/v1/sessions?user=1",
        "/v1/sessions?a?b=c",
        "/v1/sessions?user=1\nnext",
        "/v1/sessionsx",
        "/v1/sessions/path",
        "/v1/sessions old /v1/sessions?last=true",
    ];
    assert_parity(SessionRoute, r"/v1/sessions(\?.*)?$", &cases);
    for (haystack, expected) in [
        ("/v1/sessions\n", "/v1/sessions"),
        ("/v1/sessions?user=1\n", "/v1/sessions?user=1"),
    ] {
        assert_eq!(SessionRoute.count(haystack), 1);
        assert_eq!(
            SessionRoute
                .find(haystack)
                .expect("test fixture must compile or produce the expected match")
                .as_str(),
            expected
        );
    }
    assert_parity(
        StrictSessionRoute,
        r"/v1/sessions(?:\?.*)?\z",
        &[
            "/v1/sessions",
            "/v1/sessions?user=1",
            "/v1/sessions\n",
            "/v1/sessions?user=1\n",
        ],
    );
}

#[test]
fn numeric_route_fields_preserve_unicode_digits_and_suffixes() {
    assert_parity(
        DoorbotHistory,
        r"https:\/\/api\.ring\.com\/clients_api\/doorbots\/\d+\/history",
        &[
            "",
            "https://api.ring.com/clients_api/doorbots/123/history",
            "https://api.ring.com/clients_api/doorbots/١٢٣/history",
            "https://api.ring.com/clients_api/doorbots//history",
            "https://api.ring.com/clients_api/doorbots/123/health",
        ],
    );
    assert_parity(
        DoorbotHealth,
        r"https:\/\/api\.ring\.com\/clients_api\/doorbots\/\d+\/health",
        &["https://api.ring.com/clients_api/doorbots/१२३/health"],
    );
    assert_parity(
        ChimeHealth,
        r"https:\/\/api\.ring\.com\/clients_api\/chimes\/\d+\/health",
        &["https://api.ring.com/clients_api/chimes/42/health"],
    );
    assert_parity(
        DingShare,
        r"https:\/\/api\.ring\.com\/clients_api\/dings\/\d+\/share/play",
        &["https://api.ring.com/clients_api/dings/42/share/play"],
    );
    assert_parity(
        ReviewChange,
        r"https:\/\/go-review\.googlesource\.com\/c\/go\/\+\/(\d+)",
        &[
            "https://go-review.googlesource.com/c/go/+/123",
            "https://go-review.googlesource.com/c/go/+/١٢٣",
            "https://go-review.googlesource.com/c/go/+/",
        ],
    );
}

#[test]
fn segment_and_finite_endings_preserve_capture_semantics() {
    assert_parity(
        ReleaseTag,
        r#"/releases/tag/([^/?#"]+)"#,
        &[
            "/releases/tag/v1.2.3",
            "/releases/tag/版本-α?query",
            "/releases/tag/",
            "/releases/tag/a/b",
            r#"/releases/tag/a"b"#,
        ],
    );
    assert_parity(
        IommuGroup,
        r"/iommu_groups/(\d+)(/|$)",
        &[
            "/iommu_groups/12",
            "/iommu_groups/12/",
            "/iommu_groups/١٢/",
            "/iommu_groups/12x",
            "/iommu_groups//",
            "x/iommu_groups/1/ y/iommu_groups/2",
        ],
    );
}

#[test]
fn dense_route_prefixes_preserve_linear_retry_semantics() {
    let malformed = "https://api.ring.com/clients_api/doorbots/x/history ".repeat(8_192);
    assert_parity(
        DoorbotHistory,
        r"https:\/\/api\.ring\.com\/clients_api\/doorbots\/\d+\/history",
        &[&malformed],
    );
    let routes = "/releases/tag/? /releases/tag/# /releases/tag/ok ".repeat(8_192);
    assert_parity(ReleaseTag, r#"/releases/tag/([^/?#"]+)"#, &[&routes]);
}
