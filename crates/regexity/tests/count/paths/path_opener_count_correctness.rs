#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const IP4_PATTERN: &str = r"/ip4/(?P<host>.*)/tcp/(?P<port>.*)/p2p/(?P<host_id>.*)";
const DNS4_PATTERN: &str = r"/dns4/(?P<container>.*)/tcp/(?P<port>.*)";
const RECENT_APPS_PATTERN: &str = r"<CCM_RecentlyUsedApps><AdditionalProductCodes>(?P<additional_product_codes>.*?)</AdditionalProductCodes><CompanyName>(?P<company_name>.*?)</CompanyName><ExplorerFileName>(?P<explorer_file_name>.*?)</ExplorerFileName><FileDescription>(?P<file_description>.*?)</FileDescription><FilePropertiesHash>(?P<file_properties_hash>.*?)</FilePropertiesHash><FileSize>(?P<file_size>.*?)</FileSize><FileVersion>(?P<file_version>.*?)</FileVersion><FolderPath>(?P<folder_path>.*?)</FolderPath><LastUsedTime>(?P<last_used_time>.*?)</LastUsedTime><LastUserName>(?P<last_user_name>.*?)</LastUserName><msiDisplayName>(?P<msi_display_name>.*?)</msiDisplayName><msiPublisher>(?P<msi_publisher>.*?)</msiPublisher><msiVersion>(?P<msi_version>.*?)</msiVersion><OriginalFileName>(?P<original_file_name>.*?)</OriginalFileName><ProductCode>(?P<product_code>.*?)</ProductCode><ProductLanguage>(?P<product_language>.*?)</ProductLanguage><ProductName>(?P<product_name>.*?)</ProductName><ProductVersion>(?P<product_version>.*?)</ProductVersion><SoftwarePropertiesHash>(?P<software_properties_hash>.*?)</SoftwarePropertiesHash></CCM_RecentlyUsedApps>";

regex!(
    Ip4Address,
    r"/ip4/(?P<host>.*)/tcp/(?P<port>.*)/p2p/(?P<host_id>.*)",
    dialect = Rust
);
regex!(
    Dns4Address,
    r"/dns4/(?P<container>.*)/tcp/(?P<port>.*)",
    dialect = Rust
);
regex!(
    RecentApps,
    r"<CCM_RecentlyUsedApps><AdditionalProductCodes>(?P<additional_product_codes>.*?)</AdditionalProductCodes><CompanyName>(?P<company_name>.*?)</CompanyName><ExplorerFileName>(?P<explorer_file_name>.*?)</ExplorerFileName><FileDescription>(?P<file_description>.*?)</FileDescription><FilePropertiesHash>(?P<file_properties_hash>.*?)</FilePropertiesHash><FileSize>(?P<file_size>.*?)</FileSize><FileVersion>(?P<file_version>.*?)</FileVersion><FolderPath>(?P<folder_path>.*?)</FolderPath><LastUsedTime>(?P<last_used_time>.*?)</LastUsedTime><LastUserName>(?P<last_user_name>.*?)</LastUserName><msiDisplayName>(?P<msi_display_name>.*?)</msiDisplayName><msiPublisher>(?P<msi_publisher>.*?)</msiPublisher><msiVersion>(?P<msi_version>.*?)</msiVersion><OriginalFileName>(?P<original_file_name>.*?)</OriginalFileName><ProductCode>(?P<product_code>.*?)</ProductCode><ProductLanguage>(?P<product_language>.*?)</ProductLanguage><ProductName>(?P<product_name>.*?)</ProductName><ProductVersion>(?P<product_version>.*?)</ProductVersion><SoftwarePropertiesHash>(?P<software_properties_hash>.*?)</SoftwarePropertiesHash></CCM_RecentlyUsedApps>",
    dialect = Python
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
            compiled.find(haystack).map(|matched| matched.as_str()),
            reference.find(haystack).map(|matched| matched.as_str()),
            "{pattern:?} on {haystack:?}"
        );
    }
}

#[test]
fn shared_openers_preserve_branch_priority_and_unicode_tails() {
    regex!(
        SharedOpener,
        r"\\k[D-J]{3}|\\q[3-7]{2}|\\[^kq]",
        dialect = Rust
    );
    let cases = [
        "",
        r"\kDDD",
        r"\q345",
        r"\kDD",
        r"\q3",
        r"\q345\kGGG\!",
        "\\\u{3a9}\\\u{1f600}",
        r"\\kDDD",
        r"prefix\kDDD\q34\kDD\end",
    ];
    assert_parity(SharedOpener, SharedOpener.as_str(), &cases);
    let dense = "qkqk\u{3a9}".repeat(4096);
    assert_parity(SharedOpener, SharedOpener.as_str(), &[&dense]);
    let mixed = format!("{dense}\\q345\\kGGG\\\u{3a9}");
    assert_parity(SharedOpener, SharedOpener.as_str(), &[&mixed]);
}

#[test]
fn greedy_path_fields_backtrack_to_required_separators() {
    assert_parity(
        Ip4Address,
        IP4_PATTERN,
        &[
            IP4_PATTERN,
            "/ip4/example.com/tcp/443/p2p/peer-id",
            "/ip4/a/b/tcp/1/2/p2p/final",
            "prefix /ip4/host/tcp/80/p2p/id suffix",
            "/ip4/unterminated/tcp/80",
        ],
    );
    assert_parity(
        Dns4Address,
        DNS4_PATTERN,
        &[
            DNS4_PATTERN,
            "/dns4/container/tcp/8080",
            "/dns4/a/b/tcp/1/2",
            "prefix /dns4/name/tcp/443 suffix",
            "/dns4/unterminated",
        ],
    );
}

#[test]
fn lazy_xml_fields_stop_at_each_required_closer() {
    let populated = RECENT_APPS_PATTERN
        .replace("(?P<additional_product_codes>.*?)", "codes")
        .replace("(?P<company_name>.*?)", "company");
    assert_parity(
        RecentApps,
        RECENT_APPS_PATTERN,
        &[
            RECENT_APPS_PATTERN,
            populated.as_str(),
            "prefix only",
            "<CCM_RecentlyUsedApps><AdditionalProductCodes>missing closer",
        ],
    );
}
