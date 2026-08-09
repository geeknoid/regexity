//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_alternation_ascii_anchored_000";
regexity::regex!(
    Native0,
    "(\\:(owner|repo|branch)\\b|\\{[a-z]+\\})",
    dialect = Go
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(\\:(owner|repo|branch)\\b|\\{[a-z]+\\})",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(^|/)", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(^|/)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "([\\?&])(?:tls=custom)($|&)", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "([\\?&])(?:tls=custom)($|&)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(^|\\.)(kubernetes|k8s)\\.io/", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(^|\\.)(kubernetes|k8s)\\.io/", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(^|\\n)repository=", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(^|\\n)repository=", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^([0-9]|[1-9][0-9]|100)%$", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^([0-9]|[1-9][0-9]|100)%$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^([a-z]+|Mask)([0-9]*)$", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^([a-z]+|Mask)([0-9]*)$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^(baseurl|gpgkey)=https://pkgs\\.tailscale\\.com/(stable|unstable|release-candidate)",
    dialect = Go
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^(baseurl|gpgkey)=https://pkgs\\.tailscale\\.com/(stable|unstable|release-candidate)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^(application|text)/(x-)?(java|ecma)script$",
    dialect = Go
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "^(application|text)/(x-)?(java|ecma)script$",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^(application|text)/(x-|(ld|manifest)\\+)?json$",
    dialect = Go
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^(application|text)/(x-|(ld|manifest)\\+)?json$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^(unchecked|checked|indeterminate)$",
    dialect = Go
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^(unchecked|checked|indeterminate)$",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^(video|audio|image)/", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^(video|audio|image)/", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^(babel|postcss|tailwind)\\.config\\.(c|m)?js$",
    dialect = Go
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^(babel|postcss|tailwind)\\.config\\.(c|m)?js$",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^(di|ke|se|me|ter|ber|per)[A-Z]", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^(di|ke|se|me|ter|ber|per)[A-Z]", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^(Namespace|Deployment|EndpointSlice|Node|Service|ConfigMap|Ingress|IngressRoute|IngressRouteTCP|IngressRouteUDP|Middleware|MiddlewareTCP|Secret|TLSOption|TLSStore|TraefikService|IngressClass|ServersTransport|ServersTransportTCP|GatewayClass|Gateway|GRPCRoute|HTTPRoute|TCPRoute|TLSRoute|ReferenceGrant|BackendTLSPolicy)$",
    dialect = Go
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^(Namespace|Deployment|EndpointSlice|Node|Service|ConfigMap|Ingress|IngressRoute|IngressRouteTCP|IngressRouteUDP|Middleware|MiddlewareTCP|Secret|TLSOption|TLSStore|TraefikService|IngressClass|ServersTransport|ServersTransportTCP|GatewayClass|Gateway|GRPCRoute|HTTPRoute|TCPRoute|TLSRoute|ReferenceGrant|BackendTLSPolicy)$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "(?i)^GIT(EA|HUB)_", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "(?i)^GIT(EA|HUB)_", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^v1\\.([0-9]|[1-9][0-9]*)$", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^v1\\.([0-9]|[1-9][0-9]*)$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^#([0-9A-Fa-f]{3}|[0-9A-Fa-f]{6}|[0-9A-Fa-f]{8})$",
    dialect = Go
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^#([0-9A-Fa-f]{3}|[0-9A-Fa-f]{6}|[0-9A-Fa-f]{8})$",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^~(0|[1-9][0-9]*)$", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^~(0|[1-9][0-9]*)$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^nolint( |:|$)", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^nolint( |:|$)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^\\$sha(1|256|512)\\$", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^\\$sha(1|256|512)\\$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^\\$hmac-(md4|md5|sha1|sha224|sha256|sha384|sha512)\\$",
    dialect = Go
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "^\\$hmac-(md4|md5|sha1|sha224|sha256|sha384|sha512)\\$",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^Temporal(Bool|Datetime|Int|Double|Text|Keyword|LowCardinalityKeyword|KeywordList)(0[1-9]|[1-9][0-9])$",
    dialect = Go
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^Temporal(Bool|Datetime|Int|Double|Text|Keyword|LowCardinalityKeyword|KeywordList)(0[1-9]|[1-9][0-9])$",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^/[a-zA-Z]\\:($|/)", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^/[a-zA-Z]\\:($|/)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^\\$(?:([A-Za-z_][A-Za-z0-9_]*)|\\{([A-Za-z_][A-Za-z0-9_]*)\\})$",
    dialect = Go
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^\\$(?:([A-Za-z_][A-Za-z0-9_]*)|\\{([A-Za-z_][A-Za-z0-9_]*)\\})$",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^SET (?:last_insert_id|insert_id|timestamp)",
    dialect = Go
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^SET (?:last_insert_id|insert_id|timestamp)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^(?i:con|prn|aux|nul|com[1-9]|lpt[1-9])(?:\\.|$)",
    dialect = Go
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^(?i:con|prn|aux|nul|com[1-9]|lpt[1-9])(?:\\.|$)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^[a-fA-F0-9]{64}$|^restic-check-cache-[0-9]+$",
    dialect = Go
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^[a-fA-F0-9]{64}$|^restic-check-cache-[0-9]+$",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "\\A(?:[a-zA-Z0-9]|[a-zA-Z0-9][a-zA-Z0-9\\.\\-_]*[a-zA-Z0-9])\\z",
    dialect = Go
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "\\A(?:[a-zA-Z0-9]|[a-zA-Z0-9][a-zA-Z0-9\\.\\-_]*[a-zA-Z0-9])\\z",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "(?i)^(?:[0-9a-f]{32}|[0-9a-f]{8}-[0-9a-f]{4}-[1-5][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12})\\.bin$",
    dialect = Go
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "(?i)^(?:[0-9a-f]{32}|[0-9a-f]{8}-[0-9a-f]{4}-[1-5][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12})\\.bin$",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\b(((?:19[0-9]|20[0-9])[0-9]))\\b", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\b(((?:19[0-9]|20[0-9])[0-9]))\\b", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "(?i)\\b((xvid|[hx]\\.?26[45]))\\b", dialect = Go);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "(?i)\\b((xvid|[hx]\\.?26[45]))\\b", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2641usize,
        id: "dded5aeb9573ca1b",
        pattern: "(\\:(owner|repo|branch)\\b|\\{[a-z]+\\})",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cli/cli/blob/cc831722b71c3fc1603e6473bd1d9da27c0605e5/pkg/cmd/api/api.go",
        dialect: "go",
        native: Some(native_count_0),
        rust: Some(rust_count_0),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 2935usize,
        id: "9a7098804dc9fce5",
        pattern: "(^|/)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/pkg/util/procfs/procfs_linux.go",
        dialect: "go",
        native: Some(native_count_1),
        rust: Some(rust_count_1),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 2402usize,
        id: "4a53be225dc708cf",
        pattern: "([\\?&])(?:tls=custom)($|&)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/mysql/mysql.go",
        dialect: "go",
        native: Some(native_count_2),
        rust: Some(rust_count_2),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 2955usize,
        id: "fc0af5dd6fbac4f4",
        pattern: "(^|\\.)(kubernetes|k8s)\\.io/",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/cloud-provider/controllers/node/node_controller.go",
        dialect: "go",
        native: Some(native_count_3),
        rust: Some(rust_count_3),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 16178usize,
        id: "9d2b8c0e4788a4cd",
        pattern: "(^|\\n)repository=",
        engine: "Go regexp (RE2)",
        url: "https://github.com/github/codeql/blob/fa8a2870208efa9356e13adef583e9ef43c70717/go/extractor/cli/go-bootstrap/go-bootstrap.go#L28",
        dialect: "go",
        native: Some(native_count_4),
        rust: Some(rust_count_4),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 9679usize,
        id: "c291bf456996bc0b",
        pattern: "^([0-9]|[1-9][0-9]|100)%$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/setting/git.go",
        dialect: "go",
        native: Some(native_count_5),
        rust: Some(rust_count_5),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 15723usize,
        id: "df899725f803a236",
        pattern: "^([a-z]+|Mask)([0-9]*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golang/go/blob/603439a1c6f2d37c7f02e246342847056ed04c21/src/simd/archsimd/_gen/specgen/types.go#L118",
        dialect: "go",
        native: Some(native_count_6),
        rust: Some(rust_count_6),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 10117usize,
        id: "35a7cd95f9cab3b5",
        pattern: "^(baseurl|gpgkey)=https://pkgs\\.tailscale\\.com/(stable|unstable|release-candidate)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tailscale/tailscale/blob/af4b7b03633a5fe06e6fc274e27fc369007a0e66/clientupdate/clientupdate.go",
        dialect: "go",
        native: Some(native_count_7),
        rust: Some(rust_count_7),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 10101usize,
        id: "449087e73d4997b3",
        pattern: "^(application|text)/(x-)?(java|ecma)script$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/minifiers/minifiers.go",
        dialect: "go",
        native: Some(native_count_8),
        rust: Some(rust_count_8),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 10102usize,
        id: "617106cd732c20b6",
        pattern: "^(application|text)/(x-|(ld|manifest)\\+)?json$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/minifiers/minifiers.go",
        dialect: "go",
        native: Some(native_count_9),
        rust: Some(rust_count_9),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 10276usize,
        id: "2670b8afb6e0fa96",
        pattern: "^(unchecked|checked|indeterminate)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/markup/sanitizer_default.go",
        dialect: "go",
        native: Some(native_count_10),
        rust: Some(rust_count_10),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 10282usize,
        id: "39632b5686bc686d",
        pattern: "^(video|audio|image)/",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/cmd/serve/dlna/cds.go",
        dialect: "go",
        native: Some(native_count_11),
        rust: Some(rust_count_11),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 10116usize,
        id: "9112432f87e22fe8",
        pattern: "^(babel|postcss|tailwind)\\.config\\.(c|m)?js$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/modules/collect.go",
        dialect: "go",
        native: Some(native_count_12),
        rust: Some(rust_count_12),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 16696usize,
        id: "5d310ecdcee27f8c",
        pattern: "^(di|ke|se|me|ter|ber|per)[A-Z]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/faridzy09/doc-analyzer/blob/fb0a7812101348915724e4da171cbeb438d0126b/prd-analyzer/internal/syncgap/contract.go#L78",
        dialect: "go",
        native: Some(native_count_13),
        rust: Some(rust_count_13),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 9578usize,
        id: "d11f5635e0e9b6a3",
        pattern: "^(Namespace|Deployment|EndpointSlice|Node|Service|ConfigMap|Ingress|IngressRoute|IngressRouteTCP|IngressRouteUDP|Middleware|MiddlewareTCP|Secret|TLSOption|TLSStore|TraefikService|IngressClass|ServersTransport|ServersTransportTCP|GatewayClass|Gateway|GRPCRoute|HTTPRoute|TCPRoute|TLSRoute|ReferenceGrant|BackendTLSPolicy)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/traefik/traefik/blob/f2d0794417e4d06343e6e7c4722143f5b34bee45/pkg/provider/kubernetes/k8s/parser.go",
        dialect: "go",
        native: Some(native_count_14),
        rust: Some(rust_count_14),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 1567usize,
        id: "2698b339f7a66de5",
        pattern: "(?i)^GIT(EA|HUB)_",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/services/secrets/validation.go",
        dialect: "go",
        native: Some(native_count_15),
        rust: Some(rust_count_15),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 12913usize,
        id: "99e1092c5dfbcebc",
        pattern: "^v1\\.([0-9]|[1-9][0-9]*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/pod-security-admission/api/helpers.go",
        dialect: "go",
        native: Some(native_count_16),
        rust: Some(rust_count_16),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 16481usize,
        id: "1d4adce48dfe1624",
        pattern: "^#([0-9A-Fa-f]{3}|[0-9A-Fa-f]{6}|[0-9A-Fa-f]{8})$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/bnema/dumber/blob/42243bbbdd07cbb2fc47ebc40cf29e876e4b2836/internal/ui/theme/palette.go#L168",
        dialect: "go",
        native: Some(native_count_17),
        rust: Some(rust_count_17),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 12968usize,
        id: "71e4e94ab0b9061b",
        pattern: "^~(0|[1-9][0-9]*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/junegunn/fzf/blob/f7ae439ff5b2f8298716d39783a546db793b0625/src/options.go",
        dialect: "go",
        native: Some(native_count_18),
        rust: Some(rust_count_18),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 12738usize,
        id: "75999560c33c7168",
        pattern: "^nolint( |:|$)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golangci/golangci-lint/blob/f34e0bb6c3f4a48513018de81894f5bca1e186c1/pkg/result/processors/nolint_filter.go",
        dialect: "go",
        native: Some(native_count_19),
        rust: Some(rust_count_19),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 11717usize,
        id: "62ffc76247da6a62",
        pattern: "^\\$sha(1|256|512)\\$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ory/kratos/blob/b86338da04a040247a07f46100a86dcfb3875909/hash/hash_comparator.go",
        dialect: "go",
        native: Some(native_count_20),
        rust: Some(rust_count_20),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 11710usize,
        id: "df03d287dd3213a8",
        pattern: "^\\$hmac-(md4|md5|sha1|sha224|sha256|sha384|sha512)\\$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ory/kratos/blob/b86338da04a040247a07f46100a86dcfb3875909/hash/hash_comparator.go",
        dialect: "go",
        native: Some(native_count_21),
        rust: Some(rust_count_21),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 10863usize,
        id: "3463cb6388cbb55c",
        pattern: "^Temporal(Bool|Datetime|Int|Double|Text|Keyword|LowCardinalityKeyword|KeywordList)(0[1-9]|[1-9][0-9])$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/temporalio/temporal/blob/30e0884ac084ecb923b717c3f3f446f72d615e4d/common/searchattribute/sadefs/constants.go",
        dialect: "go",
        native: Some(native_count_22),
        rust: Some(rust_count_22),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 10455usize,
        id: "8ac4575f14e4cbd8",
        pattern: "^/[a-zA-Z]\\:($|/)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/backend/sftp/sftp.go",
        dialect: "go",
        native: Some(native_count_23),
        rust: Some(rust_count_23),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 15937usize,
        id: "54f836e6333c2a37",
        pattern: "^\\$(?:([A-Za-z_][A-Za-z0-9_]*)|\\{([A-Za-z_][A-Za-z0-9_]*)\\})$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/dgrieser/nickpit/blob/386b977bfe51b3f583cca0f9120efbaf2de3ee59/internal/config/config.go#L44",
        dialect: "go",
        native: Some(native_count_24),
        rust: Some(rust_count_24),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 16568usize,
        id: "5f57e398d926aaf8",
        pattern: "^SET (?:last_insert_id|insert_id|timestamp)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/TencentBlueKing/blueking-dbm/blob/7d0aa32bbc1512879f81e6166edcfcf540495fb7/dbm-services/common/db-event-consumer/pkg/model/mysql_slow_log_extractor.go#L38",
        dialect: "go",
        native: Some(native_count_25),
        rust: Some(rust_count_25),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 9515usize,
        id: "7efd9fddab203354",
        pattern: "^(?i:con|prn|aux|nul|com[1-9]|lpt[1-9])(?:\\.|$)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/lib/file/file_windows.go",
        dialect: "go",
        native: Some(native_count_26),
        rust: Some(rust_count_26),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 11430usize,
        id: "4969eadd2b1dcbcf",
        pattern: "^[a-fA-F0-9]{64}$|^restic-check-cache-[0-9]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/restic/restic/blob/a80be1478a4c537f8396e0db2b05120aa78f11e0/internal/backend/cache/cache.go",
        dialect: "go",
        native: Some(native_count_27),
        rust: Some(rust_count_27),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 6994usize,
        id: "80ce5f5c49b0b284",
        pattern: "\\A(?:[a-zA-Z0-9]|[a-zA-Z0-9][a-zA-Z0-9\\.\\-_]*[a-zA-Z0-9])\\z",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/routers/api/packages/pypi/pypi.go",
        dialect: "go",
        native: Some(native_count_28),
        rust: Some(rust_count_28),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 29usize,
        index: 16576usize,
        id: "3419c8dc3500fdc0",
        pattern: "(?i)^(?:[0-9a-f]{32}|[0-9a-f]{8}-[0-9a-f]{4}-[1-5][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12})\\.bin$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/magic-cucumber/SYLU-Educational-Office-Accesser/blob/ed12ae8d49e6a4f0bb4bc0638c6f87c6dcd4b89b/crashApp/server/router/report.go#L19",
        dialect: "go",
        native: Some(native_count_29),
        rust: Some(rust_count_29),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 15903usize,
        id: "1477c669d73cf4e5",
        pattern: "\\b(((?:19[0-9]|20[0-9])[0-9]))\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Xe/x/blob/f93457850bd91d7c0a47d061363242c82f014758/web/parsetorrentname/patterns.go#L23",
        dialect: "go",
        native: Some(native_count_30),
        rust: Some(rust_count_30),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 31usize,
        index: 15906usize,
        id: "8fb89032a90976ed",
        pattern: "(?i)\\b((xvid|[hx]\\.?26[45]))\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Xe/x/blob/f93457850bd91d7c0a47d061363242c82f014758/web/parsetorrentname/patterns.go#L27",
        dialect: "go",
        native: Some(native_count_31),
        rust: Some(rust_count_31),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_rust_dded5aeb9573ca1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DDED5AEB9573CA1B,
        GROUP_NAME,
        "count_rust_owner_repo_branch_b_dded5aeb9573ca1b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dded5aeb9573ca1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dded5aeb9573ca1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dded5aeb9573ca1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dded5aeb9573ca1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dded5aeb9573ca1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dded5aeb9573ca1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dded5aeb9573ca1b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dded5aeb9573ca1b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dded5aeb9573ca1b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dded5aeb9573ca1b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dded5aeb9573ca1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dded5aeb9573ca1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dded5aeb9573ca1b)]
    fn rust_dded5aeb9573ca1b(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dded5aeb9573ca1b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dded5aeb9573ca1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DDED5AEB9573CA1B,
        GROUP_NAME,
        "count_rust_owner_repo_branch_b_dded5aeb9573ca1b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dded5aeb9573ca1b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dded5aeb9573ca1b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dded5aeb9573ca1b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dded5aeb9573ca1b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dded5aeb9573ca1b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dded5aeb9573ca1b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dded5aeb9573ca1b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dded5aeb9573ca1b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dded5aeb9573ca1b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dded5aeb9573ca1b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dded5aeb9573ca1b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dded5aeb9573ca1b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dded5aeb9573ca1b)]
    fn reference_dded5aeb9573ca1b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dded5aeb9573ca1b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9a7098804dc9fce5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9A7098804DC9FCE5,
        GROUP_NAME,
        "count_rust_pattern_9a7098804dc9fce5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9a7098804dc9fce5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9a7098804dc9fce5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9a7098804dc9fce5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9a7098804dc9fce5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9a7098804dc9fce5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9a7098804dc9fce5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9a7098804dc9fce5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9a7098804dc9fce5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9a7098804dc9fce5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9a7098804dc9fce5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9a7098804dc9fce5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9a7098804dc9fce5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9a7098804dc9fce5)]
    fn rust_9a7098804dc9fce5(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9a7098804dc9fce5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9a7098804dc9fce5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9A7098804DC9FCE5,
        GROUP_NAME,
        "count_rust_pattern_9a7098804dc9fce5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9a7098804dc9fce5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9a7098804dc9fce5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9a7098804dc9fce5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9a7098804dc9fce5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9a7098804dc9fce5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9a7098804dc9fce5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9a7098804dc9fce5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9a7098804dc9fce5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9a7098804dc9fce5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9a7098804dc9fce5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9a7098804dc9fce5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9a7098804dc9fce5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9a7098804dc9fce5)]
    fn reference_9a7098804dc9fce5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9a7098804dc9fce5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4a53be225dc708cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4A53BE225DC708CF,
        GROUP_NAME,
        "count_rust_tls_custom_4a53be225dc708cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4a53be225dc708cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4a53be225dc708cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4a53be225dc708cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4a53be225dc708cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4a53be225dc708cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4a53be225dc708cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4a53be225dc708cf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4a53be225dc708cf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4a53be225dc708cf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4a53be225dc708cf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4a53be225dc708cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4a53be225dc708cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4a53be225dc708cf)]
    fn rust_4a53be225dc708cf(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4a53be225dc708cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4a53be225dc708cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4A53BE225DC708CF,
        GROUP_NAME,
        "count_rust_tls_custom_4a53be225dc708cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4a53be225dc708cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4a53be225dc708cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4a53be225dc708cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4a53be225dc708cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4a53be225dc708cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4a53be225dc708cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4a53be225dc708cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4a53be225dc708cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4a53be225dc708cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4a53be225dc708cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4a53be225dc708cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4a53be225dc708cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4a53be225dc708cf)]
    fn reference_4a53be225dc708cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4a53be225dc708cf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fc0af5dd6fbac4f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FC0AF5DD6FBAC4F4,
        GROUP_NAME,
        "count_rust_kubernetes_k8s_io_fc0af5dd6fbac4f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fc0af5dd6fbac4f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fc0af5dd6fbac4f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fc0af5dd6fbac4f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fc0af5dd6fbac4f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fc0af5dd6fbac4f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fc0af5dd6fbac4f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fc0af5dd6fbac4f4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fc0af5dd6fbac4f4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fc0af5dd6fbac4f4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fc0af5dd6fbac4f4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fc0af5dd6fbac4f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fc0af5dd6fbac4f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fc0af5dd6fbac4f4)]
    fn rust_fc0af5dd6fbac4f4(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fc0af5dd6fbac4f4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc0af5dd6fbac4f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC0AF5DD6FBAC4F4,
        GROUP_NAME,
        "count_rust_kubernetes_k8s_io_fc0af5dd6fbac4f4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc0af5dd6fbac4f4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc0af5dd6fbac4f4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc0af5dd6fbac4f4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc0af5dd6fbac4f4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc0af5dd6fbac4f4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc0af5dd6fbac4f4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc0af5dd6fbac4f4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc0af5dd6fbac4f4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc0af5dd6fbac4f4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc0af5dd6fbac4f4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc0af5dd6fbac4f4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc0af5dd6fbac4f4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc0af5dd6fbac4f4)]
    fn reference_fc0af5dd6fbac4f4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc0af5dd6fbac4f4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9d2b8c0e4788a4cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9D2B8C0E4788A4CD,
        GROUP_NAME,
        "count_rust_n_repository_9d2b8c0e4788a4cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9d2b8c0e4788a4cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d2b8c0e4788a4cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d2b8c0e4788a4cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d2b8c0e4788a4cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d2b8c0e4788a4cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d2b8c0e4788a4cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d2b8c0e4788a4cd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d2b8c0e4788a4cd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d2b8c0e4788a4cd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d2b8c0e4788a4cd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d2b8c0e4788a4cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d2b8c0e4788a4cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d2b8c0e4788a4cd)]
    fn rust_9d2b8c0e4788a4cd(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d2b8c0e4788a4cd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d2b8c0e4788a4cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D2B8C0E4788A4CD,
        GROUP_NAME,
        "count_rust_n_repository_9d2b8c0e4788a4cd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d2b8c0e4788a4cd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d2b8c0e4788a4cd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d2b8c0e4788a4cd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d2b8c0e4788a4cd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d2b8c0e4788a4cd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d2b8c0e4788a4cd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d2b8c0e4788a4cd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d2b8c0e4788a4cd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d2b8c0e4788a4cd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d2b8c0e4788a4cd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d2b8c0e4788a4cd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d2b8c0e4788a4cd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d2b8c0e4788a4cd)]
    fn reference_9d2b8c0e4788a4cd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d2b8c0e4788a4cd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c291bf456996bc0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C291BF456996BC0B,
        GROUP_NAME,
        "count_rust_0_9_1_9_c291bf456996bc0b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c291bf456996bc0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c291bf456996bc0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c291bf456996bc0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c291bf456996bc0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c291bf456996bc0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c291bf456996bc0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c291bf456996bc0b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c291bf456996bc0b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c291bf456996bc0b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c291bf456996bc0b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c291bf456996bc0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c291bf456996bc0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c291bf456996bc0b)]
    fn rust_c291bf456996bc0b(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c291bf456996bc0b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c291bf456996bc0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C291BF456996BC0B,
        GROUP_NAME,
        "count_rust_0_9_1_9_c291bf456996bc0b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c291bf456996bc0b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c291bf456996bc0b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c291bf456996bc0b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c291bf456996bc0b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c291bf456996bc0b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c291bf456996bc0b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c291bf456996bc0b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c291bf456996bc0b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c291bf456996bc0b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c291bf456996bc0b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c291bf456996bc0b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c291bf456996bc0b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c291bf456996bc0b)]
    fn reference_c291bf456996bc0b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c291bf456996bc0b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df899725f803a236(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DF899725F803A236,
        GROUP_NAME,
        "count_rust_a_z_mask_0_df899725f803a236"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_df899725f803a236)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df899725f803a236)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df899725f803a236)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df899725f803a236)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df899725f803a236)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df899725f803a236)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df899725f803a236)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df899725f803a236)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df899725f803a236)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df899725f803a236)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df899725f803a236)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df899725f803a236)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df899725f803a236)]
    fn rust_df899725f803a236(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df899725f803a236"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df899725f803a236(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF899725F803A236,
        GROUP_NAME,
        "count_rust_a_z_mask_0_df899725f803a236"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df899725f803a236)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df899725f803a236)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df899725f803a236)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df899725f803a236)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df899725f803a236)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df899725f803a236)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df899725f803a236)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df899725f803a236)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df899725f803a236)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df899725f803a236)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df899725f803a236)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df899725f803a236)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df899725f803a236)]
    fn reference_df899725f803a236(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df899725f803a236"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_35a7cd95f9cab3b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_35A7CD95F9CAB3B5,
        GROUP_NAME,
        "count_rust_baseurl_gpgkey_https_pkgs_35a7cd95f9cab3b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_35a7cd95f9cab3b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_35a7cd95f9cab3b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_35a7cd95f9cab3b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_35a7cd95f9cab3b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_35a7cd95f9cab3b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_35a7cd95f9cab3b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_35a7cd95f9cab3b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_35a7cd95f9cab3b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_35a7cd95f9cab3b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_35a7cd95f9cab3b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_35a7cd95f9cab3b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_35a7cd95f9cab3b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_35a7cd95f9cab3b5)]
    fn rust_35a7cd95f9cab3b5(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_35a7cd95f9cab3b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_35a7cd95f9cab3b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_35A7CD95F9CAB3B5,
        GROUP_NAME,
        "count_rust_baseurl_gpgkey_https_pkgs_35a7cd95f9cab3b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_35a7cd95f9cab3b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_35a7cd95f9cab3b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_35a7cd95f9cab3b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_35a7cd95f9cab3b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_35a7cd95f9cab3b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_35a7cd95f9cab3b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_35a7cd95f9cab3b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_35a7cd95f9cab3b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_35a7cd95f9cab3b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_35a7cd95f9cab3b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_35a7cd95f9cab3b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_35a7cd95f9cab3b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_35a7cd95f9cab3b5)]
    fn reference_35a7cd95f9cab3b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_35a7cd95f9cab3b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_449087e73d4997b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_449087E73D4997B3,
        GROUP_NAME,
        "count_rust_application_text_x_java_449087e73d4997b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_449087e73d4997b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_449087e73d4997b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_449087e73d4997b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_449087e73d4997b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_449087e73d4997b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_449087e73d4997b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_449087e73d4997b3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_449087e73d4997b3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_449087e73d4997b3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_449087e73d4997b3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_449087e73d4997b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_449087e73d4997b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_449087e73d4997b3)]
    fn rust_449087e73d4997b3(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_449087e73d4997b3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_449087e73d4997b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_449087E73D4997B3,
        GROUP_NAME,
        "count_rust_application_text_x_java_449087e73d4997b3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_449087e73d4997b3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_449087e73d4997b3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_449087e73d4997b3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_449087e73d4997b3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_449087e73d4997b3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_449087e73d4997b3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_449087e73d4997b3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_449087e73d4997b3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_449087e73d4997b3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_449087e73d4997b3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_449087e73d4997b3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_449087e73d4997b3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_449087e73d4997b3)]
    fn reference_449087e73d4997b3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_449087e73d4997b3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_617106cd732c20b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_617106CD732C20B6,
        GROUP_NAME,
        "count_rust_application_text_x_ld_617106cd732c20b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_617106cd732c20b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_617106cd732c20b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_617106cd732c20b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_617106cd732c20b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_617106cd732c20b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_617106cd732c20b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_617106cd732c20b6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_617106cd732c20b6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_617106cd732c20b6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_617106cd732c20b6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_617106cd732c20b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_617106cd732c20b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_617106cd732c20b6)]
    fn rust_617106cd732c20b6(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_617106cd732c20b6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_617106cd732c20b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_617106CD732C20B6,
        GROUP_NAME,
        "count_rust_application_text_x_ld_617106cd732c20b6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_617106cd732c20b6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_617106cd732c20b6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_617106cd732c20b6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_617106cd732c20b6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_617106cd732c20b6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_617106cd732c20b6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_617106cd732c20b6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_617106cd732c20b6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_617106cd732c20b6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_617106cd732c20b6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_617106cd732c20b6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_617106cd732c20b6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_617106cd732c20b6)]
    fn reference_617106cd732c20b6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_617106cd732c20b6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2670b8afb6e0fa96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2670B8AFB6E0FA96,
        GROUP_NAME,
        "count_rust_unchecked_checked_indetermin_2670b8afb6e0fa96"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2670b8afb6e0fa96)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2670b8afb6e0fa96)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2670b8afb6e0fa96)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2670b8afb6e0fa96)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2670b8afb6e0fa96)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2670b8afb6e0fa96)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2670b8afb6e0fa96)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2670b8afb6e0fa96)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2670b8afb6e0fa96)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2670b8afb6e0fa96)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2670b8afb6e0fa96)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2670b8afb6e0fa96)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2670b8afb6e0fa96)]
    fn rust_2670b8afb6e0fa96(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2670b8afb6e0fa96"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2670b8afb6e0fa96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2670B8AFB6E0FA96,
        GROUP_NAME,
        "count_rust_unchecked_checked_indetermin_2670b8afb6e0fa96"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2670b8afb6e0fa96)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2670b8afb6e0fa96)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2670b8afb6e0fa96)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2670b8afb6e0fa96)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2670b8afb6e0fa96)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2670b8afb6e0fa96)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2670b8afb6e0fa96)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2670b8afb6e0fa96)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2670b8afb6e0fa96)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2670b8afb6e0fa96)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2670b8afb6e0fa96)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2670b8afb6e0fa96)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2670b8afb6e0fa96)]
    fn reference_2670b8afb6e0fa96(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2670b8afb6e0fa96"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_39632b5686bc686d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_39632B5686BC686D,
        GROUP_NAME,
        "count_rust_video_audio_image_39632b5686bc686d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_39632b5686bc686d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_39632b5686bc686d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_39632b5686bc686d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_39632b5686bc686d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_39632b5686bc686d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_39632b5686bc686d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_39632b5686bc686d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_39632b5686bc686d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_39632b5686bc686d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_39632b5686bc686d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_39632b5686bc686d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_39632b5686bc686d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_39632b5686bc686d)]
    fn rust_39632b5686bc686d(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_39632b5686bc686d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_39632b5686bc686d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_39632B5686BC686D,
        GROUP_NAME,
        "count_rust_video_audio_image_39632b5686bc686d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_39632b5686bc686d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_39632b5686bc686d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_39632b5686bc686d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_39632b5686bc686d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_39632b5686bc686d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_39632b5686bc686d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_39632b5686bc686d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_39632b5686bc686d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_39632b5686bc686d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_39632b5686bc686d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_39632b5686bc686d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_39632b5686bc686d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_39632b5686bc686d)]
    fn reference_39632b5686bc686d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_39632b5686bc686d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9112432f87e22fe8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9112432F87E22FE8,
        GROUP_NAME,
        "count_rust_babel_postcss_tailwind_confi_9112432f87e22fe8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9112432f87e22fe8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9112432f87e22fe8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9112432f87e22fe8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9112432f87e22fe8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9112432f87e22fe8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9112432f87e22fe8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9112432f87e22fe8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9112432f87e22fe8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9112432f87e22fe8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9112432f87e22fe8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9112432f87e22fe8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9112432f87e22fe8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9112432f87e22fe8)]
    fn rust_9112432f87e22fe8(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9112432f87e22fe8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9112432f87e22fe8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9112432F87E22FE8,
        GROUP_NAME,
        "count_rust_babel_postcss_tailwind_confi_9112432f87e22fe8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9112432f87e22fe8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9112432f87e22fe8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9112432f87e22fe8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9112432f87e22fe8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9112432f87e22fe8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9112432f87e22fe8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9112432f87e22fe8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9112432f87e22fe8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9112432f87e22fe8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9112432f87e22fe8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9112432f87e22fe8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9112432f87e22fe8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9112432f87e22fe8)]
    fn reference_9112432f87e22fe8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9112432f87e22fe8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5d310ecdcee27f8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5D310ECDCEE27F8C,
        GROUP_NAME,
        "count_rust_di_ke_se_me_5d310ecdcee27f8c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5d310ecdcee27f8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5d310ecdcee27f8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5d310ecdcee27f8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5d310ecdcee27f8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5d310ecdcee27f8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5d310ecdcee27f8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5d310ecdcee27f8c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5d310ecdcee27f8c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5d310ecdcee27f8c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5d310ecdcee27f8c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5d310ecdcee27f8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5d310ecdcee27f8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5d310ecdcee27f8c)]
    fn rust_5d310ecdcee27f8c(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5d310ecdcee27f8c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5d310ecdcee27f8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5D310ECDCEE27F8C,
        GROUP_NAME,
        "count_rust_di_ke_se_me_5d310ecdcee27f8c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5d310ecdcee27f8c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5d310ecdcee27f8c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5d310ecdcee27f8c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5d310ecdcee27f8c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5d310ecdcee27f8c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5d310ecdcee27f8c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5d310ecdcee27f8c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5d310ecdcee27f8c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5d310ecdcee27f8c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5d310ecdcee27f8c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5d310ecdcee27f8c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5d310ecdcee27f8c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5d310ecdcee27f8c)]
    fn reference_5d310ecdcee27f8c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5d310ecdcee27f8c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d11f5635e0e9b6a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D11F5635E0E9B6A3,
        GROUP_NAME,
        "count_rust_namespace_deployment_endpoin_d11f5635e0e9b6a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d11f5635e0e9b6a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d11f5635e0e9b6a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d11f5635e0e9b6a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d11f5635e0e9b6a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d11f5635e0e9b6a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d11f5635e0e9b6a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d11f5635e0e9b6a3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d11f5635e0e9b6a3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d11f5635e0e9b6a3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d11f5635e0e9b6a3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d11f5635e0e9b6a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d11f5635e0e9b6a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d11f5635e0e9b6a3)]
    fn rust_d11f5635e0e9b6a3(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d11f5635e0e9b6a3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d11f5635e0e9b6a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D11F5635E0E9B6A3,
        GROUP_NAME,
        "count_rust_namespace_deployment_endpoin_d11f5635e0e9b6a3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d11f5635e0e9b6a3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d11f5635e0e9b6a3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d11f5635e0e9b6a3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d11f5635e0e9b6a3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d11f5635e0e9b6a3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d11f5635e0e9b6a3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d11f5635e0e9b6a3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d11f5635e0e9b6a3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d11f5635e0e9b6a3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d11f5635e0e9b6a3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d11f5635e0e9b6a3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d11f5635e0e9b6a3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d11f5635e0e9b6a3)]
    fn reference_d11f5635e0e9b6a3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d11f5635e0e9b6a3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2698b339f7a66de5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2698B339F7A66DE5,
        GROUP_NAME,
        "count_rust_i_git_ea_hub_2698b339f7a66de5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2698b339f7a66de5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2698b339f7a66de5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2698b339f7a66de5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2698b339f7a66de5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2698b339f7a66de5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2698b339f7a66de5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2698b339f7a66de5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2698b339f7a66de5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2698b339f7a66de5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2698b339f7a66de5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2698b339f7a66de5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2698b339f7a66de5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2698b339f7a66de5)]
    fn rust_2698b339f7a66de5(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2698b339f7a66de5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2698b339f7a66de5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2698B339F7A66DE5,
        GROUP_NAME,
        "count_rust_i_git_ea_hub_2698b339f7a66de5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2698b339f7a66de5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2698b339f7a66de5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2698b339f7a66de5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2698b339f7a66de5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2698b339f7a66de5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2698b339f7a66de5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2698b339f7a66de5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2698b339f7a66de5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2698b339f7a66de5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2698b339f7a66de5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2698b339f7a66de5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2698b339f7a66de5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2698b339f7a66de5)]
    fn reference_2698b339f7a66de5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2698b339f7a66de5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_99e1092c5dfbcebc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_99E1092C5DFBCEBC,
        GROUP_NAME,
        "count_rust_v1_0_9_1_99e1092c5dfbcebc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_99e1092c5dfbcebc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_99e1092c5dfbcebc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_99e1092c5dfbcebc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_99e1092c5dfbcebc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_99e1092c5dfbcebc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_99e1092c5dfbcebc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_99e1092c5dfbcebc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_99e1092c5dfbcebc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_99e1092c5dfbcebc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_99e1092c5dfbcebc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_99e1092c5dfbcebc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_99e1092c5dfbcebc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_99e1092c5dfbcebc)]
    fn rust_99e1092c5dfbcebc(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_99e1092c5dfbcebc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_99e1092c5dfbcebc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_99E1092C5DFBCEBC,
        GROUP_NAME,
        "count_rust_v1_0_9_1_99e1092c5dfbcebc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_99e1092c5dfbcebc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_99e1092c5dfbcebc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_99e1092c5dfbcebc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_99e1092c5dfbcebc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_99e1092c5dfbcebc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_99e1092c5dfbcebc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_99e1092c5dfbcebc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_99e1092c5dfbcebc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_99e1092c5dfbcebc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_99e1092c5dfbcebc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_99e1092c5dfbcebc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_99e1092c5dfbcebc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_99e1092c5dfbcebc)]
    fn reference_99e1092c5dfbcebc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_99e1092c5dfbcebc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1d4adce48dfe1624(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1D4ADCE48DFE1624,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_1d4adce48dfe1624"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1d4adce48dfe1624)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1d4adce48dfe1624)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1d4adce48dfe1624)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1d4adce48dfe1624)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1d4adce48dfe1624)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1d4adce48dfe1624)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1d4adce48dfe1624)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1d4adce48dfe1624)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1d4adce48dfe1624)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1d4adce48dfe1624)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1d4adce48dfe1624)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1d4adce48dfe1624)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1d4adce48dfe1624)]
    fn rust_1d4adce48dfe1624(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1d4adce48dfe1624"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1d4adce48dfe1624(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1D4ADCE48DFE1624,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_1d4adce48dfe1624"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1d4adce48dfe1624)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1d4adce48dfe1624)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1d4adce48dfe1624)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1d4adce48dfe1624)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1d4adce48dfe1624)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1d4adce48dfe1624)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1d4adce48dfe1624)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1d4adce48dfe1624)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1d4adce48dfe1624)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1d4adce48dfe1624)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1d4adce48dfe1624)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1d4adce48dfe1624)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1d4adce48dfe1624)]
    fn reference_1d4adce48dfe1624(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1d4adce48dfe1624"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_71e4e94ab0b9061b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_71E4E94AB0B9061B,
        GROUP_NAME,
        "count_rust_0_1_9_0_71e4e94ab0b9061b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_71e4e94ab0b9061b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_71e4e94ab0b9061b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_71e4e94ab0b9061b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_71e4e94ab0b9061b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_71e4e94ab0b9061b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_71e4e94ab0b9061b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_71e4e94ab0b9061b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_71e4e94ab0b9061b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_71e4e94ab0b9061b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_71e4e94ab0b9061b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_71e4e94ab0b9061b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_71e4e94ab0b9061b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_71e4e94ab0b9061b)]
    fn rust_71e4e94ab0b9061b(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_71e4e94ab0b9061b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_71e4e94ab0b9061b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_71E4E94AB0B9061B,
        GROUP_NAME,
        "count_rust_0_1_9_0_71e4e94ab0b9061b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_71e4e94ab0b9061b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_71e4e94ab0b9061b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_71e4e94ab0b9061b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_71e4e94ab0b9061b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_71e4e94ab0b9061b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_71e4e94ab0b9061b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_71e4e94ab0b9061b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_71e4e94ab0b9061b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_71e4e94ab0b9061b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_71e4e94ab0b9061b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_71e4e94ab0b9061b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_71e4e94ab0b9061b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_71e4e94ab0b9061b)]
    fn reference_71e4e94ab0b9061b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_71e4e94ab0b9061b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_75999560c33c7168(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_75999560C33C7168,
        GROUP_NAME,
        "count_rust_nolint_75999560c33c7168"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_75999560c33c7168)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_75999560c33c7168)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_75999560c33c7168)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_75999560c33c7168)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_75999560c33c7168)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_75999560c33c7168)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_75999560c33c7168)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_75999560c33c7168)]
    #[bench::space_run(args = (8usize), setup = setup_rust_75999560c33c7168)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_75999560c33c7168)]
    #[bench::alternating(args = (10usize), setup = setup_rust_75999560c33c7168)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_75999560c33c7168)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_75999560c33c7168)]
    fn rust_75999560c33c7168(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_75999560c33c7168"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_75999560c33c7168(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_75999560C33C7168,
        GROUP_NAME,
        "count_rust_nolint_75999560c33c7168"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_75999560c33c7168)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_75999560c33c7168)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_75999560c33c7168)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_75999560c33c7168)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_75999560c33c7168)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_75999560c33c7168)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_75999560c33c7168)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_75999560c33c7168)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_75999560c33c7168)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_75999560c33c7168)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_75999560c33c7168)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_75999560c33c7168)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_75999560c33c7168)]
    fn reference_75999560c33c7168(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_75999560c33c7168"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_62ffc76247da6a62(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_62FFC76247DA6A62,
        GROUP_NAME,
        "count_rust_sha_1_256_512_62ffc76247da6a62"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_62ffc76247da6a62)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_62ffc76247da6a62)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_62ffc76247da6a62)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_62ffc76247da6a62)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_62ffc76247da6a62)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_62ffc76247da6a62)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_62ffc76247da6a62)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_62ffc76247da6a62)]
    #[bench::space_run(args = (8usize), setup = setup_rust_62ffc76247da6a62)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_62ffc76247da6a62)]
    #[bench::alternating(args = (10usize), setup = setup_rust_62ffc76247da6a62)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_62ffc76247da6a62)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_62ffc76247da6a62)]
    fn rust_62ffc76247da6a62(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_62ffc76247da6a62"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_62ffc76247da6a62(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_62FFC76247DA6A62,
        GROUP_NAME,
        "count_rust_sha_1_256_512_62ffc76247da6a62"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_62ffc76247da6a62)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_62ffc76247da6a62)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_62ffc76247da6a62)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_62ffc76247da6a62)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_62ffc76247da6a62)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_62ffc76247da6a62)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_62ffc76247da6a62)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_62ffc76247da6a62)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_62ffc76247da6a62)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_62ffc76247da6a62)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_62ffc76247da6a62)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_62ffc76247da6a62)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_62ffc76247da6a62)]
    fn reference_62ffc76247da6a62(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_62ffc76247da6a62"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df03d287dd3213a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DF03D287DD3213A8,
        GROUP_NAME,
        "count_rust_hmac_md4_md5_sha1_df03d287dd3213a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_df03d287dd3213a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df03d287dd3213a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df03d287dd3213a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df03d287dd3213a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df03d287dd3213a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df03d287dd3213a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df03d287dd3213a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df03d287dd3213a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df03d287dd3213a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df03d287dd3213a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df03d287dd3213a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df03d287dd3213a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df03d287dd3213a8)]
    fn rust_df03d287dd3213a8(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df03d287dd3213a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df03d287dd3213a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF03D287DD3213A8,
        GROUP_NAME,
        "count_rust_hmac_md4_md5_sha1_df03d287dd3213a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df03d287dd3213a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df03d287dd3213a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df03d287dd3213a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df03d287dd3213a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df03d287dd3213a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df03d287dd3213a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df03d287dd3213a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df03d287dd3213a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df03d287dd3213a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df03d287dd3213a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df03d287dd3213a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df03d287dd3213a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df03d287dd3213a8)]
    fn reference_df03d287dd3213a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df03d287dd3213a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3463cb6388cbb55c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3463CB6388CBB55C,
        GROUP_NAME,
        "count_rust_temporal_bool_datetime_int_3463cb6388cbb55c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3463cb6388cbb55c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3463cb6388cbb55c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3463cb6388cbb55c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3463cb6388cbb55c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3463cb6388cbb55c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3463cb6388cbb55c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3463cb6388cbb55c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3463cb6388cbb55c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3463cb6388cbb55c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3463cb6388cbb55c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3463cb6388cbb55c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3463cb6388cbb55c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3463cb6388cbb55c)]
    fn rust_3463cb6388cbb55c(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3463cb6388cbb55c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3463cb6388cbb55c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3463CB6388CBB55C,
        GROUP_NAME,
        "count_rust_temporal_bool_datetime_int_3463cb6388cbb55c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3463cb6388cbb55c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3463cb6388cbb55c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3463cb6388cbb55c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3463cb6388cbb55c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3463cb6388cbb55c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3463cb6388cbb55c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3463cb6388cbb55c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3463cb6388cbb55c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3463cb6388cbb55c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3463cb6388cbb55c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3463cb6388cbb55c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3463cb6388cbb55c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3463cb6388cbb55c)]
    fn reference_3463cb6388cbb55c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3463cb6388cbb55c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8ac4575f14e4cbd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8AC4575F14E4CBD8,
        GROUP_NAME,
        "count_rust_a_za_z_8ac4575f14e4cbd8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8ac4575f14e4cbd8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8ac4575f14e4cbd8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8ac4575f14e4cbd8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8ac4575f14e4cbd8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8ac4575f14e4cbd8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8ac4575f14e4cbd8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8ac4575f14e4cbd8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8ac4575f14e4cbd8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8ac4575f14e4cbd8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8ac4575f14e4cbd8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8ac4575f14e4cbd8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8ac4575f14e4cbd8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8ac4575f14e4cbd8)]
    fn rust_8ac4575f14e4cbd8(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8ac4575f14e4cbd8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8ac4575f14e4cbd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8AC4575F14E4CBD8,
        GROUP_NAME,
        "count_rust_a_za_z_8ac4575f14e4cbd8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8ac4575f14e4cbd8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8ac4575f14e4cbd8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8ac4575f14e4cbd8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8ac4575f14e4cbd8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8ac4575f14e4cbd8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8ac4575f14e4cbd8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8ac4575f14e4cbd8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8ac4575f14e4cbd8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8ac4575f14e4cbd8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8ac4575f14e4cbd8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8ac4575f14e4cbd8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8ac4575f14e4cbd8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8ac4575f14e4cbd8)]
    fn reference_8ac4575f14e4cbd8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8ac4575f14e4cbd8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_54f836e6333c2a37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_54F836E6333C2A37,
        GROUP_NAME,
        "count_rust_a_za_z_a_54f836e6333c2a37"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_54f836e6333c2a37)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_54f836e6333c2a37)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_54f836e6333c2a37)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_54f836e6333c2a37)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_54f836e6333c2a37)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_54f836e6333c2a37)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_54f836e6333c2a37)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_54f836e6333c2a37)]
    #[bench::space_run(args = (8usize), setup = setup_rust_54f836e6333c2a37)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_54f836e6333c2a37)]
    #[bench::alternating(args = (10usize), setup = setup_rust_54f836e6333c2a37)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_54f836e6333c2a37)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_54f836e6333c2a37)]
    fn rust_54f836e6333c2a37(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_54f836e6333c2a37"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_54f836e6333c2a37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_54F836E6333C2A37,
        GROUP_NAME,
        "count_rust_a_za_z_a_54f836e6333c2a37"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_54f836e6333c2a37)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_54f836e6333c2a37)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_54f836e6333c2a37)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_54f836e6333c2a37)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_54f836e6333c2a37)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_54f836e6333c2a37)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_54f836e6333c2a37)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_54f836e6333c2a37)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_54f836e6333c2a37)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_54f836e6333c2a37)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_54f836e6333c2a37)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_54f836e6333c2a37)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_54f836e6333c2a37)]
    fn reference_54f836e6333c2a37(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_54f836e6333c2a37"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5f57e398d926aaf8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5F57E398D926AAF8,
        GROUP_NAME,
        "count_rust_set_last_insert_id_5f57e398d926aaf8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5f57e398d926aaf8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5f57e398d926aaf8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5f57e398d926aaf8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5f57e398d926aaf8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5f57e398d926aaf8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5f57e398d926aaf8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5f57e398d926aaf8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5f57e398d926aaf8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5f57e398d926aaf8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5f57e398d926aaf8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5f57e398d926aaf8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5f57e398d926aaf8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5f57e398d926aaf8)]
    fn rust_5f57e398d926aaf8(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5f57e398d926aaf8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f57e398d926aaf8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F57E398D926AAF8,
        GROUP_NAME,
        "count_rust_set_last_insert_id_5f57e398d926aaf8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f57e398d926aaf8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f57e398d926aaf8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f57e398d926aaf8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f57e398d926aaf8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f57e398d926aaf8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f57e398d926aaf8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f57e398d926aaf8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f57e398d926aaf8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f57e398d926aaf8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f57e398d926aaf8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f57e398d926aaf8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f57e398d926aaf8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f57e398d926aaf8)]
    fn reference_5f57e398d926aaf8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f57e398d926aaf8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7efd9fddab203354(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7EFD9FDDAB203354,
        GROUP_NAME,
        "count_rust_i_con_prn_aux_7efd9fddab203354"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7efd9fddab203354)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7efd9fddab203354)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7efd9fddab203354)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7efd9fddab203354)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7efd9fddab203354)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7efd9fddab203354)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7efd9fddab203354)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7efd9fddab203354)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7efd9fddab203354)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7efd9fddab203354)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7efd9fddab203354)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7efd9fddab203354)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7efd9fddab203354)]
    fn rust_7efd9fddab203354(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7efd9fddab203354"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7efd9fddab203354(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7EFD9FDDAB203354,
        GROUP_NAME,
        "count_rust_i_con_prn_aux_7efd9fddab203354"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7efd9fddab203354)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7efd9fddab203354)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7efd9fddab203354)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7efd9fddab203354)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7efd9fddab203354)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7efd9fddab203354)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7efd9fddab203354)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7efd9fddab203354)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7efd9fddab203354)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7efd9fddab203354)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7efd9fddab203354)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7efd9fddab203354)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7efd9fddab203354)]
    fn reference_7efd9fddab203354(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7efd9fddab203354"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4969eadd2b1dcbcf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4969EADD2B1DCBCF,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_4969eadd2b1dcbcf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4969eadd2b1dcbcf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4969eadd2b1dcbcf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4969eadd2b1dcbcf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4969eadd2b1dcbcf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4969eadd2b1dcbcf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4969eadd2b1dcbcf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4969eadd2b1dcbcf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4969eadd2b1dcbcf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4969eadd2b1dcbcf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4969eadd2b1dcbcf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4969eadd2b1dcbcf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4969eadd2b1dcbcf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4969eadd2b1dcbcf)]
    fn rust_4969eadd2b1dcbcf(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4969eadd2b1dcbcf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4969eadd2b1dcbcf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4969EADD2B1DCBCF,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_4969eadd2b1dcbcf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4969eadd2b1dcbcf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4969eadd2b1dcbcf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4969eadd2b1dcbcf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4969eadd2b1dcbcf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4969eadd2b1dcbcf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4969eadd2b1dcbcf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4969eadd2b1dcbcf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4969eadd2b1dcbcf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4969eadd2b1dcbcf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4969eadd2b1dcbcf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4969eadd2b1dcbcf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4969eadd2b1dcbcf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4969eadd2b1dcbcf)]
    fn reference_4969eadd2b1dcbcf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4969eadd2b1dcbcf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_80ce5f5c49b0b284(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_80CE5F5C49B0B284,
        GROUP_NAME,
        "count_rust_a_a_za_z0_80ce5f5c49b0b284"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_80ce5f5c49b0b284)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_80ce5f5c49b0b284)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_80ce5f5c49b0b284)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_80ce5f5c49b0b284)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_80ce5f5c49b0b284)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_80ce5f5c49b0b284)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_80ce5f5c49b0b284)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_80ce5f5c49b0b284)]
    #[bench::space_run(args = (8usize), setup = setup_rust_80ce5f5c49b0b284)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_80ce5f5c49b0b284)]
    #[bench::alternating(args = (10usize), setup = setup_rust_80ce5f5c49b0b284)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_80ce5f5c49b0b284)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_80ce5f5c49b0b284)]
    fn rust_80ce5f5c49b0b284(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_80ce5f5c49b0b284"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_80ce5f5c49b0b284(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_80CE5F5C49B0B284,
        GROUP_NAME,
        "count_rust_a_a_za_z0_80ce5f5c49b0b284"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_80ce5f5c49b0b284)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_80ce5f5c49b0b284)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_80ce5f5c49b0b284)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_80ce5f5c49b0b284)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_80ce5f5c49b0b284)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_80ce5f5c49b0b284)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_80ce5f5c49b0b284)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_80ce5f5c49b0b284)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_80ce5f5c49b0b284)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_80ce5f5c49b0b284)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_80ce5f5c49b0b284)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_80ce5f5c49b0b284)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_80ce5f5c49b0b284)]
    fn reference_80ce5f5c49b0b284(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_80ce5f5c49b0b284"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3419c8dc3500fdc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3419C8DC3500FDC0,
        GROUP_NAME,
        "count_rust_i_0_9a_f_3419c8dc3500fdc0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3419c8dc3500fdc0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3419c8dc3500fdc0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3419c8dc3500fdc0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3419c8dc3500fdc0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3419c8dc3500fdc0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3419c8dc3500fdc0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3419c8dc3500fdc0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3419c8dc3500fdc0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3419c8dc3500fdc0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3419c8dc3500fdc0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3419c8dc3500fdc0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3419c8dc3500fdc0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3419c8dc3500fdc0)]
    fn rust_3419c8dc3500fdc0(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3419c8dc3500fdc0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3419c8dc3500fdc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3419C8DC3500FDC0,
        GROUP_NAME,
        "count_rust_i_0_9a_f_3419c8dc3500fdc0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3419c8dc3500fdc0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3419c8dc3500fdc0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3419c8dc3500fdc0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3419c8dc3500fdc0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3419c8dc3500fdc0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3419c8dc3500fdc0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3419c8dc3500fdc0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3419c8dc3500fdc0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3419c8dc3500fdc0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3419c8dc3500fdc0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3419c8dc3500fdc0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3419c8dc3500fdc0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3419c8dc3500fdc0)]
    fn reference_3419c8dc3500fdc0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3419c8dc3500fdc0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1477c669d73cf4e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1477C669D73CF4E5,
        GROUP_NAME,
        "count_rust_b_19_0_9_1477c669d73cf4e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1477c669d73cf4e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1477c669d73cf4e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1477c669d73cf4e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1477c669d73cf4e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1477c669d73cf4e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1477c669d73cf4e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1477c669d73cf4e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1477c669d73cf4e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1477c669d73cf4e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1477c669d73cf4e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1477c669d73cf4e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1477c669d73cf4e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1477c669d73cf4e5)]
    fn rust_1477c669d73cf4e5(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1477c669d73cf4e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1477c669d73cf4e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1477C669D73CF4E5,
        GROUP_NAME,
        "count_rust_b_19_0_9_1477c669d73cf4e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1477c669d73cf4e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1477c669d73cf4e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1477c669d73cf4e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1477c669d73cf4e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1477c669d73cf4e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1477c669d73cf4e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1477c669d73cf4e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1477c669d73cf4e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1477c669d73cf4e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1477c669d73cf4e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1477c669d73cf4e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1477c669d73cf4e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1477c669d73cf4e5)]
    fn reference_1477c669d73cf4e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1477c669d73cf4e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8fb89032a90976ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8FB89032A90976ED,
        GROUP_NAME,
        "count_rust_i_b_xvid_hx_8fb89032a90976ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8fb89032a90976ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8fb89032a90976ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8fb89032a90976ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8fb89032a90976ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8fb89032a90976ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8fb89032a90976ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8fb89032a90976ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8fb89032a90976ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8fb89032a90976ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8fb89032a90976ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8fb89032a90976ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8fb89032a90976ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8fb89032a90976ed)]
    fn rust_8fb89032a90976ed(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8fb89032a90976ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8fb89032a90976ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8FB89032A90976ED,
        GROUP_NAME,
        "count_rust_i_b_xvid_hx_8fb89032a90976ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8fb89032a90976ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8fb89032a90976ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8fb89032a90976ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8fb89032a90976ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8fb89032a90976ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8fb89032a90976ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8fb89032a90976ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8fb89032a90976ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8fb89032a90976ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8fb89032a90976ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8fb89032a90976ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8fb89032a90976ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8fb89032a90976ed)]
    fn reference_8fb89032a90976ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8fb89032a90976ed"
        );
        std::hint::black_box(result)
    }
    #[expect(
        clippy::too_many_lines,
        reason = "registers each fixed comparison separately"
    )]
    fn criterion_benchmarks(criterion: &mut criterion::Criterion) {
        let mut group = criterion.benchmark_group(GROUP_NAME);
        group.sample_size(20);
        group.warm_up_time(std::time::Duration::from_millis(500));
        group.measurement_time(std::time::Duration::from_secs(2));
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DDED5AEB9573CA1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dded5aeb9573ca1b(regime);
                    bencher.iter(|| rust_dded5aeb9573ca1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DDED5AEB9573CA1B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dded5aeb9573ca1b(regime);
                    bencher.iter(|| reference_dded5aeb9573ca1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9A7098804DC9FCE5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9a7098804dc9fce5(regime);
                    bencher.iter(|| rust_9a7098804dc9fce5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9A7098804DC9FCE5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9a7098804dc9fce5(regime);
                    bencher.iter(|| reference_9a7098804dc9fce5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4A53BE225DC708CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4a53be225dc708cf(regime);
                    bencher.iter(|| rust_4a53be225dc708cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4A53BE225DC708CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4a53be225dc708cf(regime);
                    bencher.iter(|| reference_4a53be225dc708cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FC0AF5DD6FBAC4F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fc0af5dd6fbac4f4(regime);
                    bencher.iter(|| rust_fc0af5dd6fbac4f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC0AF5DD6FBAC4F4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc0af5dd6fbac4f4(regime);
                    bencher.iter(|| reference_fc0af5dd6fbac4f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9D2B8C0E4788A4CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d2b8c0e4788a4cd(regime);
                    bencher.iter(|| rust_9d2b8c0e4788a4cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D2B8C0E4788A4CD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d2b8c0e4788a4cd(regime);
                    bencher.iter(|| reference_9d2b8c0e4788a4cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C291BF456996BC0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c291bf456996bc0b(regime);
                    bencher.iter(|| rust_c291bf456996bc0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C291BF456996BC0B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c291bf456996bc0b(regime);
                    bencher.iter(|| reference_c291bf456996bc0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF899725F803A236.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df899725f803a236(regime);
                    bencher.iter(|| rust_df899725f803a236(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF899725F803A236.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df899725f803a236(regime);
                    bencher.iter(|| reference_df899725f803a236(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_35A7CD95F9CAB3B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_35a7cd95f9cab3b5(regime);
                    bencher.iter(|| rust_35a7cd95f9cab3b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_35A7CD95F9CAB3B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_35a7cd95f9cab3b5(regime);
                    bencher.iter(|| reference_35a7cd95f9cab3b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_449087E73D4997B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_449087e73d4997b3(regime);
                    bencher.iter(|| rust_449087e73d4997b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_449087E73D4997B3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_449087e73d4997b3(regime);
                    bencher.iter(|| reference_449087e73d4997b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_617106CD732C20B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_617106cd732c20b6(regime);
                    bencher.iter(|| rust_617106cd732c20b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_617106CD732C20B6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_617106cd732c20b6(regime);
                    bencher.iter(|| reference_617106cd732c20b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2670B8AFB6E0FA96.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2670b8afb6e0fa96(regime);
                    bencher.iter(|| rust_2670b8afb6e0fa96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2670B8AFB6E0FA96.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2670b8afb6e0fa96(regime);
                    bencher.iter(|| reference_2670b8afb6e0fa96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_39632B5686BC686D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_39632b5686bc686d(regime);
                    bencher.iter(|| rust_39632b5686bc686d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_39632B5686BC686D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_39632b5686bc686d(regime);
                    bencher.iter(|| reference_39632b5686bc686d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9112432F87E22FE8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9112432f87e22fe8(regime);
                    bencher.iter(|| rust_9112432f87e22fe8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9112432F87E22FE8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9112432f87e22fe8(regime);
                    bencher.iter(|| reference_9112432f87e22fe8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5D310ECDCEE27F8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5d310ecdcee27f8c(regime);
                    bencher.iter(|| rust_5d310ecdcee27f8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5D310ECDCEE27F8C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5d310ecdcee27f8c(regime);
                    bencher.iter(|| reference_5d310ecdcee27f8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D11F5635E0E9B6A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d11f5635e0e9b6a3(regime);
                    bencher.iter(|| rust_d11f5635e0e9b6a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D11F5635E0E9B6A3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d11f5635e0e9b6a3(regime);
                    bencher.iter(|| reference_d11f5635e0e9b6a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2698B339F7A66DE5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2698b339f7a66de5(regime);
                    bencher.iter(|| rust_2698b339f7a66de5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2698B339F7A66DE5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2698b339f7a66de5(regime);
                    bencher.iter(|| reference_2698b339f7a66de5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_99E1092C5DFBCEBC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_99e1092c5dfbcebc(regime);
                    bencher.iter(|| rust_99e1092c5dfbcebc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_99E1092C5DFBCEBC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_99e1092c5dfbcebc(regime);
                    bencher.iter(|| reference_99e1092c5dfbcebc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1D4ADCE48DFE1624.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1d4adce48dfe1624(regime);
                    bencher.iter(|| rust_1d4adce48dfe1624(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1D4ADCE48DFE1624.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1d4adce48dfe1624(regime);
                    bencher.iter(|| reference_1d4adce48dfe1624(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_71E4E94AB0B9061B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_71e4e94ab0b9061b(regime);
                    bencher.iter(|| rust_71e4e94ab0b9061b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_71E4E94AB0B9061B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_71e4e94ab0b9061b(regime);
                    bencher.iter(|| reference_71e4e94ab0b9061b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_75999560C33C7168.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_75999560c33c7168(regime);
                    bencher.iter(|| rust_75999560c33c7168(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_75999560C33C7168.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_75999560c33c7168(regime);
                    bencher.iter(|| reference_75999560c33c7168(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_62FFC76247DA6A62.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_62ffc76247da6a62(regime);
                    bencher.iter(|| rust_62ffc76247da6a62(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_62FFC76247DA6A62.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_62ffc76247da6a62(regime);
                    bencher.iter(|| reference_62ffc76247da6a62(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF03D287DD3213A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df03d287dd3213a8(regime);
                    bencher.iter(|| rust_df03d287dd3213a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF03D287DD3213A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df03d287dd3213a8(regime);
                    bencher.iter(|| reference_df03d287dd3213a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3463CB6388CBB55C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3463cb6388cbb55c(regime);
                    bencher.iter(|| rust_3463cb6388cbb55c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3463CB6388CBB55C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3463cb6388cbb55c(regime);
                    bencher.iter(|| reference_3463cb6388cbb55c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8AC4575F14E4CBD8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8ac4575f14e4cbd8(regime);
                    bencher.iter(|| rust_8ac4575f14e4cbd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8AC4575F14E4CBD8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8ac4575f14e4cbd8(regime);
                    bencher.iter(|| reference_8ac4575f14e4cbd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_54F836E6333C2A37.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_54f836e6333c2a37(regime);
                    bencher.iter(|| rust_54f836e6333c2a37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_54F836E6333C2A37.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_54f836e6333c2a37(regime);
                    bencher.iter(|| reference_54f836e6333c2a37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5F57E398D926AAF8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5f57e398d926aaf8(regime);
                    bencher.iter(|| rust_5f57e398d926aaf8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F57E398D926AAF8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f57e398d926aaf8(regime);
                    bencher.iter(|| reference_5f57e398d926aaf8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7EFD9FDDAB203354.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7efd9fddab203354(regime);
                    bencher.iter(|| rust_7efd9fddab203354(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7EFD9FDDAB203354.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7efd9fddab203354(regime);
                    bencher.iter(|| reference_7efd9fddab203354(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4969EADD2B1DCBCF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4969eadd2b1dcbcf(regime);
                    bencher.iter(|| rust_4969eadd2b1dcbcf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4969EADD2B1DCBCF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4969eadd2b1dcbcf(regime);
                    bencher.iter(|| reference_4969eadd2b1dcbcf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_80CE5F5C49B0B284.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_80ce5f5c49b0b284(regime);
                    bencher.iter(|| rust_80ce5f5c49b0b284(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_80CE5F5C49B0B284.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_80ce5f5c49b0b284(regime);
                    bencher.iter(|| reference_80ce5f5c49b0b284(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3419C8DC3500FDC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3419c8dc3500fdc0(regime);
                    bencher.iter(|| rust_3419c8dc3500fdc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3419C8DC3500FDC0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3419c8dc3500fdc0(regime);
                    bencher.iter(|| reference_3419c8dc3500fdc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1477C669D73CF4E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1477c669d73cf4e5(regime);
                    bencher.iter(|| rust_1477c669d73cf4e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1477C669D73CF4E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1477c669d73cf4e5(regime);
                    bencher.iter(|| reference_1477c669d73cf4e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8FB89032A90976ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8fb89032a90976ed(regime);
                    bencher.iter(|| rust_8fb89032a90976ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8FB89032A90976ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8fb89032a90976ed(regime);
                    bencher.iter(|| reference_8fb89032a90976ed(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_DDED5AEB9573CA1B , REFERENCE_DDED5AEB9573CA1B , RUST_9A7098804DC9FCE5 , REFERENCE_9A7098804DC9FCE5 , RUST_4A53BE225DC708CF , REFERENCE_4A53BE225DC708CF , RUST_FC0AF5DD6FBAC4F4 , REFERENCE_FC0AF5DD6FBAC4F4 , RUST_9D2B8C0E4788A4CD , REFERENCE_9D2B8C0E4788A4CD , RUST_C291BF456996BC0B , REFERENCE_C291BF456996BC0B , RUST_DF899725F803A236 , REFERENCE_DF899725F803A236 , RUST_35A7CD95F9CAB3B5 , REFERENCE_35A7CD95F9CAB3B5 , RUST_449087E73D4997B3 , REFERENCE_449087E73D4997B3 , RUST_617106CD732C20B6 , REFERENCE_617106CD732C20B6 , RUST_2670B8AFB6E0FA96 , REFERENCE_2670B8AFB6E0FA96 , RUST_39632B5686BC686D , REFERENCE_39632B5686BC686D , RUST_9112432F87E22FE8 , REFERENCE_9112432F87E22FE8 , RUST_5D310ECDCEE27F8C , REFERENCE_5D310ECDCEE27F8C , RUST_D11F5635E0E9B6A3 , REFERENCE_D11F5635E0E9B6A3 , RUST_2698B339F7A66DE5 , REFERENCE_2698B339F7A66DE5 , RUST_99E1092C5DFBCEBC , REFERENCE_99E1092C5DFBCEBC , RUST_1D4ADCE48DFE1624 , REFERENCE_1D4ADCE48DFE1624 , RUST_71E4E94AB0B9061B , REFERENCE_71E4E94AB0B9061B , RUST_75999560C33C7168 , REFERENCE_75999560C33C7168 , RUST_62FFC76247DA6A62 , REFERENCE_62FFC76247DA6A62 , RUST_DF03D287DD3213A8 , REFERENCE_DF03D287DD3213A8 , RUST_3463CB6388CBB55C , REFERENCE_3463CB6388CBB55C , RUST_8AC4575F14E4CBD8 , REFERENCE_8AC4575F14E4CBD8 , RUST_54F836E6333C2A37 , REFERENCE_54F836E6333C2A37 , RUST_5F57E398D926AAF8 , REFERENCE_5F57E398D926AAF8 , RUST_7EFD9FDDAB203354 , REFERENCE_7EFD9FDDAB203354 , RUST_4969EADD2B1DCBCF , REFERENCE_4969EADD2B1DCBCF , RUST_80CE5F5C49B0B284 , REFERENCE_80CE5F5C49B0B284 , RUST_3419C8DC3500FDC0 , REFERENCE_3419C8DC3500FDC0 , RUST_1477C669D73CF4E5 , REFERENCE_1477C669D73CF4E5 , RUST_8FB89032A90976ED , REFERENCE_8FB89032A90976ED] , } , } ,);
    fn instruction_config() -> gungraun::LibraryBenchmarkConfig {
        let mut config = gungraun::LibraryBenchmarkConfig::default();
        config.tool(
            gungraun::Callgrind::default()
                .soft_limits([(gungraun::EventKind::Ir, 1.0)])
                .fail_fast(false),
        );
        config
    }
    pub(super) fn run() {
        main();
    }
}
fn run_benchmarks() {
    measurements::run();
}
fn main() {
    if !support::handle_command(GROUP_NAME, &ENTRIES) {
        run_benchmarks();
    }
}
