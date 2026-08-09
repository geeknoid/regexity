//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_nested_repeat_unicode_anchored_002";
regexity::regex!(
    Native0,
    "^[vV]?([0-9]+)(?:\\.([0-9]+))?(?:\\.([0-9]+))?(?:[-+].*)?$",
    dialect = Go
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^[vV]?([0-9]+)(?:\\.([0-9]+))?(?:\\.([0-9]+))?(?:[-+].*)?$",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^\\s?\\\\?\"?(?P<package>\\S+?)@(?:(?P<protocol>\\S+?):)?(?P<version>.+?)\\\\?\"?:?$",
    dialect = Go
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^\\s?\\\\?\"?(?P<package>\\S+?)@(?:(?P<protocol>\\S+?):)?(?P<version>.+?)\\\\?\"?:?$",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^v?(0|[1-9]\\d*)\\.(0|[1-9]\\d*)\\.(0|[1-9]\\d*)([-\\w.+]*)?$",
    dialect = Go
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^v?(0|[1-9]\\d*)\\.(0|[1-9]\\d*)\\.(0|[1-9]\\d*)([-\\w.+]*)?$",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^v?\\d+\\.\\d+\\.\\d+(-[\\w.]+)?$", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^v?\\d+\\.\\d+\\.\\d+(-[\\w.]+)?$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^-?(?:0|[1-9]\\d*)(?:\\.\\d+)?(?:[eE][+-]?\\d+)?$",
    dialect = Go
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^-?(?:0|[1-9]\\d*)(?:\\.\\d+)?(?:[eE][+-]?\\d+)?$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^(?:model\\.language_model\\.|language_model(?:\\.model)?\\.|model\\.)?layers\\.\\d+$",
    dialect = Go
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^(?:model\\.language_model\\.|language_model(?:\\.model)?\\.|model\\.)?layers\\.\\d+$",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^(?:model\\.language_model\\.backbone\\.|model\\.language_model\\.|language_model(?:\\.model)?\\.|language_model\\.backbone\\.|model\\.|backbone\\.|mtp\\.)?layers\\.\\d+$",
    dialect = Go
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "^(?:model\\.language_model\\.backbone\\.|model\\.language_model\\.|language_model(?:\\.model)?\\.|language_model\\.backbone\\.|model\\.|backbone\\.|mtp\\.)?layers\\.\\d+$",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^[^#*? ]([^*?]*[^*? ])?$", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^[^#*? ]([^*?]*[^*? ])?$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "\\A// swift-tools-version:(\\d+(?:\\.\\d+)?(?:\\.\\d+)?)",
    dialect = Go
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "\\A// swift-tools-version:(\\d+(?:\\.\\d+)?(?:\\.\\d+)?)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^go(\\d+\\.\\d+)(\\.\\d+|)((beta|rc|-pre)(\\d+))?$",
    dialect = Go
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^go(\\d+\\.\\d+)(\\.\\d+|)((beta|rc|-pre)(\\d+))?$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^/Date\\((-?\\d+)(?:[+-]\\d{4})?\\)/$",
    dialect = Go
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^/Date\\((-?\\d+)(?:[+-]\\d{4})?\\)/$",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^v([\\d]+)(?:(alpha|beta)([\\d]+))?$",
    dialect = Go
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^v([\\d]+)(?:(alpha|beta)([\\d]+))?$",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^v(?P<major>\\d+)(?:\\.(?P<minor>\\d+)(?:\\.(?P<point>\\d+))?)?$",
    dialect = Go
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^v(?P<major>\\d+)(?:\\.(?P<minor>\\d+)(?:\\.(?P<point>\\d+))?)?$",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^DELETE /api/collections/(?P<collection>[^\\/\\?]+)/records/(?P<id>[^\\/\\?]+)(\\?.*)?$",
    dialect = Go
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^DELETE /api/collections/(?P<collection>[^\\/\\?]+)/records/(?P<id>[^\\/\\?]+)(\\?.*)?$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^PATCH /api/collections/(?P<collection>[^\\/\\?]+)/records/(?P<id>[^\\/\\?]+)(\\?.*)?$",
    dialect = Go
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^PATCH /api/collections/(?P<collection>[^\\/\\?]+)/records/(?P<id>[^\\/\\?]+)(\\?.*)?$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^POST /api/collections/(?P<collection>[^\\/\\?]+)/records(\\?.*)?$",
    dialect = Go
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "^POST /api/collections/(?P<collection>[^\\/\\?]+)/records(\\?.*)?$",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^PUT /api/collections/(?P<collection>[^\\/\\?]+)/records(?P<query>\\?.*)?$",
    dialect = Go
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "^PUT /api/collections/(?P<collection>[^\\/\\?]+)/records(?P<query>\\?.*)?$",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^@import [\"'](.*?)[\"'];?\\s*(/\\*.*\\*/)?$",
    dialect = Go
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^@import [\"'](.*?)[\"'];?\\s*(/\\*.*\\*/)?$",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "(?si)\\A<\\?xml\\b.*?\\?>\\s*(?:(<!DOCTYPE\\s+svg([\\s:]+.*?>|>))\\s*)*<svg\\b",
    dialect = Go
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "(?si)\\A<\\?xml\\b.*?\\?>\\s*(?:(<!DOCTYPE\\s+svg([\\s:]+.*?>|>))\\s*)*<svg\\b",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "(?is)^<head(?:\\s[^>]*)?>", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "(?is)^<head(?:\\s[^>]*)?>", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "(?is)^<html(?:\\s[^>]*)?>", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "(?is)^<html(?:\\s[^>]*)?>", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^goroutine [0-9]+ \\[[^,]+(, ([0-9]+) minutes)?\\]:$",
    dialect = Go
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "^goroutine [0-9]+ \\[[^,]+(, ([0-9]+) minutes)?\\]:$",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^-\\s+([A-Z][A-Z0-9]*-\\d+)\\s*(?:\\(([^)]+)\\))?",
    dialect = Go
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^-\\s+([A-Z][A-Z0-9]*-\\d+)\\s*(?:\\(([^)]+)\\))?",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^-\\s+([A-Z][A-Z0-9]*-\\d+):([^(\\s]+)\\s*(?:\\(([^)]+)\\))?",
    dialect = Go
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^-\\s+([A-Z][A-Z0-9]*-\\d+):([^(\\s]+)\\s*(?:\\(([^)]+)\\))?",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^expect\\s+(ordered|fail|warn|no_warn|info|no_info)(?:\\s+(regex|msg):(.+))?$",
    dialect = Go
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^expect\\s+(ordered|fail|warn|no_warn|info|no_info)(?:\\s+(regex|msg):(.+))?$",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^\\[\\d+(,\\d+)*,?\\]$", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^\\[\\d+(,\\d+)*,?\\]$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^v\\d+([a-z]+\\d+)?$", dialect = Go);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^v\\d+([a-z]+\\d+)?$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^v\\d+(beta\\d+)?$", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^v\\d+(beta\\d+)?$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^v\\d+(alpha\\d+|beta\\d+)?$", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^v\\d+(alpha\\d+|beta\\d+)?$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^v\\d+\\.\\d+(\\.\\d+)?$", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^v\\d+\\.\\d+(\\.\\d+)?$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^v\\d+\\.\\d+\\.(\\d+)(?:-rc(\\d+))?$",
    dialect = Go
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "^v\\d+\\.\\d+\\.(\\d+)(?:-rc(\\d+))?$",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^v\\d+\\.\\d+\\.\\d+(-[a-z0-9]+)*(\\.\\d+)*(\\+\\d+-g[0-9a-f]+|\\+[0-9a-z]+)?(-[^\\s]+)?$",
    dialect = Go
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "^v\\d+\\.\\d+\\.\\d+(-[a-z0-9]+)*(\\.\\d+)*(\\+\\d+-g[0-9a-f]+|\\+[0-9a-z]+)?(-[^\\s]+)?$",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 16039usize,
        id: "ac2e481c5cbab2c3",
        pattern: "^[vV]?([0-9]+)(?:\\.([0-9]+))?(?:\\.([0-9]+))?(?:[-+].*)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aydabd/github-bootstrap/blob/e0b41e5019007348c75ff3d5aeea2e32fe201a7c/tools/pkg/toolinglib/risk.go#L10",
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
        index: 12284usize,
        id: "67c540912e112bb1",
        pattern: "^\\s?\\\\?\"?(?P<package>\\S+?)@(?:(?P<protocol>\\S+?):)?(?P<version>.+?)\\\\?\"?:?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/dependency/parser/nodejs/yarn/parse.go",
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
        index: 12916usize,
        id: "acb6ca977dd20a41",
        pattern: "^v?(0|[1-9]\\d*)\\.(0|[1-9]\\d*)\\.(0|[1-9]\\d*)([-\\w.+]*)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/cmd/kubeadm/app/util/version.go",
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
        index: 12923usize,
        id: "fd84096d4d328278",
        pattern: "^v?\\d+\\.\\d+\\.\\d+(-[\\w.]+)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cli/cli/blob/cc831722b71c3fc1603e6473bd1d9da27c0605e5/pkg/cmd/version/version.go",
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
        index: 16161usize,
        id: "08182f3d5c57259d",
        pattern: "^-?(?:0|[1-9]\\d*)(?:\\.\\d+)?(?:[eE][+-]?\\d+)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/thongtech/go-legacy-win7/blob/1b73f84876a874517b4eeaef7a0669d078a37acb/src/encoding/json/bench_test.go#L568",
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
        index: 16698usize,
        id: "a083a82f0b062b47",
        pattern: "^(?:model\\.language_model\\.|language_model(?:\\.model)?\\.|model\\.)?layers\\.\\d+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Mr-Nobody-Anonymous/Orion/blob/424b5f87c13850906a4facc47e6c7a23ef37ce7f/source_repositories/infrastructure/ollama/x/create/create.go#L317",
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
        index: 15722usize,
        id: "a202363d01b15022",
        pattern: "^(?:model\\.language_model\\.backbone\\.|model\\.language_model\\.|language_model(?:\\.model)?\\.|language_model\\.backbone\\.|model\\.|backbone\\.|mtp\\.)?layers\\.\\d+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ollama/ollama/blob/f96e7aa0513b9973a0ccc71be414c2ecb9d65b1a/x/create/create.go#L325",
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
        index: 16138usize,
        id: "58115a27abf998fd",
        pattern: "^[^#*? ]([^*?]*[^*? ])?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/SolaceProducts/terraform-provider-solacebroker/blob/84416f027e1f731cf0c24ed540ed206d5c073fbc/internal/broker/generated/MsgVpnTelemetryProfileTraceFilterSubscription.go#L115",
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
        index: 7064usize,
        id: "1273bd19df48ecfe",
        pattern: "\\A// swift-tools-version:(\\d+(?:\\.\\d+)?(?:\\.\\d+)?)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/packages/swift/metadata.go",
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
        index: 12549usize,
        id: "b9ee01722cc63b26",
        pattern: "^go(\\d+\\.\\d+)(\\.\\d+|)((beta|rc|-pre)(\\d+))?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-delve/delve/blob/3b77598674c20a03bdfa41a5d0e3f42943d532ac/pkg/internal/gosym/additions.go",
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
        index: 15898usize,
        id: "66c6dbcfd12c74cb",
        pattern: "^/Date\\((-?\\d+)(?:[+-]\\d{4})?\\)/$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mvanhorn/printing-press-library/blob/1af8d703aa36f1da832b5146e0948acfaa7620b9/library/ai/kie/internal/cliutil/odata_date.go#L16",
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
        index: 12910usize,
        id: "b7d76a355ad011b9",
        pattern: "^v([\\d]+)(?:(alpha|beta)([\\d]+))?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/apimachinery/pkg/version/helpers.go",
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
        index: 16699usize,
        id: "fee993363800b34a",
        pattern: "^v(?P<major>\\d+)(?:\\.(?P<minor>\\d+)(?:\\.(?P<point>\\d+))?)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cockroachdb/cockroach/blob/8812064a015d2faf99d3fc7e15880f94042954b0/pkg/cmd/roachtest/tests/gopg.go#L27",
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
        index: 10699usize,
        id: "8f355275f99d6bf6",
        pattern: "^DELETE /api/collections/(?P<collection>[^\\/\\?]+)/records/(?P<id>[^\\/\\?]+)(\\?.*)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pocketbase/pocketbase/blob/bc8ffed4e7265a70a6e8de76c0b0b48b945e19ef/apis/batch.go",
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
        index: 10814usize,
        id: "f917ecd356de3cbf",
        pattern: "^PATCH /api/collections/(?P<collection>[^\\/\\?]+)/records/(?P<id>[^\\/\\?]+)(\\?.*)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pocketbase/pocketbase/blob/bc8ffed4e7265a70a6e8de76c0b0b48b945e19ef/apis/batch.go",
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
        index: 10819usize,
        id: "5cc948f11449ede4",
        pattern: "^POST /api/collections/(?P<collection>[^\\/\\?]+)/records(\\?.*)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pocketbase/pocketbase/blob/bc8ffed4e7265a70a6e8de76c0b0b48b945e19ef/apis/batch.go",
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
        index: 10822usize,
        id: "d8af7d3eb64d4fb4",
        pattern: "^PUT /api/collections/(?P<collection>[^\\/\\?]+)/records(?P<query>\\?.*)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pocketbase/pocketbase/blob/bc8ffed4e7265a70a6e8de76c0b0b48b945e19ef/apis/batch.go",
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
        index: 10660usize,
        id: "29f2185fc6b9c485",
        pattern: "^@import [\"'](.*?)[\"'];?\\s*(/\\*.*\\*/)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/resources/resource_transformers/cssjs/inline_imports.go",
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
        index: 1747usize,
        id: "9118b5da16d41230",
        pattern: "(?si)\\A<\\?xml\\b.*?\\?>\\s*(?:(<!DOCTYPE\\s+svg([\\s:]+.*?>|>))\\s*)*<svg\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/typesniffer/typesniffer.go",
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
        index: 1631usize,
        id: "690e032ab111b155",
        pattern: "(?is)^<head(?:\\s[^>]*)?>",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/transform/livereloadinject/livereloadinject.go",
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
        index: 1632usize,
        id: "9a451c6e86b07268",
        pattern: "(?is)^<html(?:\\s[^>]*)?>",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/transform/livereloadinject/livereloadinject.go",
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
        index: 12552usize,
        id: "8382372c5e01913a",
        pattern: "^goroutine [0-9]+ \\[[^,]+(, ([0-9]+) minutes)?\\]:$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/minio/minio/blob/7aac2a2c5b7c882e68c1ce017d8256be2feea27f/docs/debugging/pprofgoparser/main.go",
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
        index: 15885usize,
        id: "2a41a10da4f63afb",
        pattern: "^-\\s+([A-Z][A-Z0-9]*-\\d+)\\s*(?:\\(([^)]+)\\))?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/devnw/canary/blob/7adb6f3e1024f33a2b3fc4d59b10060be5350622/pkg/specs/parser_dependency.go#L21",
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
        index: 15886usize,
        id: "6a9b5879f313cd9e",
        pattern: "^-\\s+([A-Z][A-Z0-9]*-\\d+):([^(\\s]+)\\s*(?:\\(([^)]+)\\))?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/devnw/canary/blob/7adb6f3e1024f33a2b3fc4d59b10060be5350622/pkg/specs/parser_dependency.go#L22",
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
        index: 12503usize,
        id: "85a0380307017d6e",
        pattern: "^expect\\s+(ordered|fail|warn|no_warn|info|no_info)(?:\\s+(regex|msg):(.+))?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/prometheus/prometheus/blob/439e705d3585fe6cdb0186ce1fb46130c08c5a1b/promql/promqltest/test.go",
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
        index: 11923usize,
        id: "b53058340102c961",
        pattern: "^\\[\\d+(,\\d+)*,?\\]$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/routers/web/user/home.go",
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
        index: 12926usize,
        id: "31d09200db312d86",
        pattern: "^v\\d+([a-z]+\\d+)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/code-generator/pkg/apidefinitions/lint.go",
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
        index: 12928usize,
        id: "5f9029dbe573f61f",
        pattern: "^v\\d+(beta\\d+)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/iac/adapters/terraform/kubernetes/adapt.go",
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
        index: 12927usize,
        id: "a3ef15226b91be00",
        pattern: "^v\\d+(alpha\\d+|beta\\d+)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/code-generator/cmd/validation-gen/test_targets.go",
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
        index: 12929usize,
        id: "df4b5421470bbf82",
        pattern: "^v\\d+\\.\\d+(\\.\\d+)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/cmd/selfupdate/selfupdate.go",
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
        index: 12930usize,
        id: "95d03fb43993751a",
        pattern: "^v\\d+\\.\\d+\\.(\\d+)(?:-rc(\\d+))?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/hack/get-previous-release/get-previous-version-for-release-notes.go",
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
        index: 12931usize,
        id: "f9f7242bb6cda4df",
        pattern: "^v\\d+\\.\\d+\\.\\d+(-[a-z0-9]+)*(\\.\\d+)*(\\+\\d+-g[0-9a-f]+|\\+[0-9a-z]+)?(-[^\\s]+)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/lib/build/build.go",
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
    fn setup_rust_ac2e481c5cbab2c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AC2E481C5CBAB2C3,
        GROUP_NAME,
        "count_rust_vv_0_9_0_ac2e481c5cbab2c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ac2e481c5cbab2c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ac2e481c5cbab2c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ac2e481c5cbab2c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ac2e481c5cbab2c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ac2e481c5cbab2c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ac2e481c5cbab2c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ac2e481c5cbab2c3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ac2e481c5cbab2c3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ac2e481c5cbab2c3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ac2e481c5cbab2c3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ac2e481c5cbab2c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ac2e481c5cbab2c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ac2e481c5cbab2c3)]
    fn rust_ac2e481c5cbab2c3(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ac2e481c5cbab2c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ac2e481c5cbab2c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AC2E481C5CBAB2C3,
        GROUP_NAME,
        "count_rust_vv_0_9_0_ac2e481c5cbab2c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ac2e481c5cbab2c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ac2e481c5cbab2c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ac2e481c5cbab2c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ac2e481c5cbab2c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ac2e481c5cbab2c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ac2e481c5cbab2c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ac2e481c5cbab2c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ac2e481c5cbab2c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ac2e481c5cbab2c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ac2e481c5cbab2c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ac2e481c5cbab2c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ac2e481c5cbab2c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ac2e481c5cbab2c3)]
    fn reference_ac2e481c5cbab2c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ac2e481c5cbab2c3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_67c540912e112bb1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_67C540912E112BB1,
        GROUP_NAME,
        "count_rust_s_p_package_s_67c540912e112bb1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_67c540912e112bb1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_67c540912e112bb1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_67c540912e112bb1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_67c540912e112bb1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_67c540912e112bb1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_67c540912e112bb1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_67c540912e112bb1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_67c540912e112bb1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_67c540912e112bb1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_67c540912e112bb1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_67c540912e112bb1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_67c540912e112bb1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_67c540912e112bb1)]
    fn rust_67c540912e112bb1(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_67c540912e112bb1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_67c540912e112bb1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_67C540912E112BB1,
        GROUP_NAME,
        "count_rust_s_p_package_s_67c540912e112bb1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_67c540912e112bb1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_67c540912e112bb1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_67c540912e112bb1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_67c540912e112bb1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_67c540912e112bb1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_67c540912e112bb1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_67c540912e112bb1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_67c540912e112bb1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_67c540912e112bb1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_67c540912e112bb1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_67c540912e112bb1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_67c540912e112bb1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_67c540912e112bb1)]
    fn reference_67c540912e112bb1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_67c540912e112bb1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_acb6ca977dd20a41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ACB6CA977DD20A41,
        GROUP_NAME,
        "count_rust_v_0_1_9_acb6ca977dd20a41"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_acb6ca977dd20a41)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_acb6ca977dd20a41)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_acb6ca977dd20a41)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_acb6ca977dd20a41)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_acb6ca977dd20a41)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_acb6ca977dd20a41)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_acb6ca977dd20a41)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_acb6ca977dd20a41)]
    #[bench::space_run(args = (8usize), setup = setup_rust_acb6ca977dd20a41)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_acb6ca977dd20a41)]
    #[bench::alternating(args = (10usize), setup = setup_rust_acb6ca977dd20a41)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_acb6ca977dd20a41)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_acb6ca977dd20a41)]
    fn rust_acb6ca977dd20a41(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_acb6ca977dd20a41"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_acb6ca977dd20a41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ACB6CA977DD20A41,
        GROUP_NAME,
        "count_rust_v_0_1_9_acb6ca977dd20a41"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_acb6ca977dd20a41)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_acb6ca977dd20a41)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_acb6ca977dd20a41)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_acb6ca977dd20a41)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_acb6ca977dd20a41)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_acb6ca977dd20a41)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_acb6ca977dd20a41)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_acb6ca977dd20a41)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_acb6ca977dd20a41)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_acb6ca977dd20a41)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_acb6ca977dd20a41)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_acb6ca977dd20a41)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_acb6ca977dd20a41)]
    fn reference_acb6ca977dd20a41(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_acb6ca977dd20a41"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fd84096d4d328278(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FD84096D4D328278,
        GROUP_NAME,
        "count_rust_v_d_d_d_fd84096d4d328278"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fd84096d4d328278)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fd84096d4d328278)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fd84096d4d328278)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fd84096d4d328278)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fd84096d4d328278)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fd84096d4d328278)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fd84096d4d328278)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fd84096d4d328278)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fd84096d4d328278)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fd84096d4d328278)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fd84096d4d328278)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fd84096d4d328278)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fd84096d4d328278)]
    fn rust_fd84096d4d328278(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fd84096d4d328278"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fd84096d4d328278(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FD84096D4D328278,
        GROUP_NAME,
        "count_rust_v_d_d_d_fd84096d4d328278"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fd84096d4d328278)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fd84096d4d328278)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fd84096d4d328278)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fd84096d4d328278)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fd84096d4d328278)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fd84096d4d328278)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fd84096d4d328278)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fd84096d4d328278)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fd84096d4d328278)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fd84096d4d328278)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fd84096d4d328278)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fd84096d4d328278)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fd84096d4d328278)]
    fn reference_fd84096d4d328278(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fd84096d4d328278"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_08182f3d5c57259d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_08182F3D5C57259D,
        GROUP_NAME,
        "count_rust_0_1_9_d_08182f3d5c57259d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_08182f3d5c57259d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08182f3d5c57259d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08182f3d5c57259d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08182f3d5c57259d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08182f3d5c57259d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08182f3d5c57259d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08182f3d5c57259d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08182f3d5c57259d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08182f3d5c57259d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08182f3d5c57259d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08182f3d5c57259d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08182f3d5c57259d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08182f3d5c57259d)]
    fn rust_08182f3d5c57259d(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08182f3d5c57259d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08182f3d5c57259d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08182F3D5C57259D,
        GROUP_NAME,
        "count_rust_0_1_9_d_08182f3d5c57259d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08182f3d5c57259d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08182f3d5c57259d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08182f3d5c57259d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08182f3d5c57259d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08182f3d5c57259d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08182f3d5c57259d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08182f3d5c57259d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08182f3d5c57259d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08182f3d5c57259d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08182f3d5c57259d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08182f3d5c57259d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08182f3d5c57259d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08182f3d5c57259d)]
    fn reference_08182f3d5c57259d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08182f3d5c57259d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a083a82f0b062b47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A083A82F0B062B47,
        GROUP_NAME,
        "count_rust_model_language_model_languag_a083a82f0b062b47"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a083a82f0b062b47)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a083a82f0b062b47)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a083a82f0b062b47)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a083a82f0b062b47)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a083a82f0b062b47)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a083a82f0b062b47)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a083a82f0b062b47)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a083a82f0b062b47)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a083a82f0b062b47)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a083a82f0b062b47)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a083a82f0b062b47)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a083a82f0b062b47)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a083a82f0b062b47)]
    fn rust_a083a82f0b062b47(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a083a82f0b062b47"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a083a82f0b062b47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A083A82F0B062B47,
        GROUP_NAME,
        "count_rust_model_language_model_languag_a083a82f0b062b47"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a083a82f0b062b47)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a083a82f0b062b47)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a083a82f0b062b47)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a083a82f0b062b47)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a083a82f0b062b47)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a083a82f0b062b47)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a083a82f0b062b47)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a083a82f0b062b47)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a083a82f0b062b47)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a083a82f0b062b47)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a083a82f0b062b47)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a083a82f0b062b47)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a083a82f0b062b47)]
    fn reference_a083a82f0b062b47(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a083a82f0b062b47"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a202363d01b15022(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A202363D01B15022,
        GROUP_NAME,
        "count_rust_model_language_model_backbon_a202363d01b15022"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a202363d01b15022)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a202363d01b15022)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a202363d01b15022)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a202363d01b15022)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a202363d01b15022)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a202363d01b15022)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a202363d01b15022)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a202363d01b15022)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a202363d01b15022)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a202363d01b15022)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a202363d01b15022)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a202363d01b15022)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a202363d01b15022)]
    fn rust_a202363d01b15022(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a202363d01b15022"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a202363d01b15022(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A202363D01B15022,
        GROUP_NAME,
        "count_rust_model_language_model_backbon_a202363d01b15022"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a202363d01b15022)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a202363d01b15022)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a202363d01b15022)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a202363d01b15022)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a202363d01b15022)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a202363d01b15022)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a202363d01b15022)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a202363d01b15022)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a202363d01b15022)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a202363d01b15022)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a202363d01b15022)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a202363d01b15022)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a202363d01b15022)]
    fn reference_a202363d01b15022(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a202363d01b15022"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_58115a27abf998fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_58115A27ABF998FD,
        GROUP_NAME,
        "count_rust_pattern_58115a27abf998fd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_58115a27abf998fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_58115a27abf998fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_58115a27abf998fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_58115a27abf998fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_58115a27abf998fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_58115a27abf998fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_58115a27abf998fd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_58115a27abf998fd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_58115a27abf998fd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_58115a27abf998fd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_58115a27abf998fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_58115a27abf998fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_58115a27abf998fd)]
    fn rust_58115a27abf998fd(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_58115a27abf998fd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_58115a27abf998fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_58115A27ABF998FD,
        GROUP_NAME,
        "count_rust_pattern_58115a27abf998fd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_58115a27abf998fd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_58115a27abf998fd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_58115a27abf998fd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_58115a27abf998fd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_58115a27abf998fd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_58115a27abf998fd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_58115a27abf998fd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_58115a27abf998fd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_58115a27abf998fd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_58115a27abf998fd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_58115a27abf998fd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_58115a27abf998fd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_58115a27abf998fd)]
    fn reference_58115a27abf998fd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_58115a27abf998fd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1273bd19df48ecfe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1273BD19DF48ECFE,
        GROUP_NAME,
        "count_rust_a_swift_tools_version_1273bd19df48ecfe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1273bd19df48ecfe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1273bd19df48ecfe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1273bd19df48ecfe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1273bd19df48ecfe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1273bd19df48ecfe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1273bd19df48ecfe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1273bd19df48ecfe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1273bd19df48ecfe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1273bd19df48ecfe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1273bd19df48ecfe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1273bd19df48ecfe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1273bd19df48ecfe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1273bd19df48ecfe)]
    fn rust_1273bd19df48ecfe(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1273bd19df48ecfe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1273bd19df48ecfe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1273BD19DF48ECFE,
        GROUP_NAME,
        "count_rust_a_swift_tools_version_1273bd19df48ecfe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1273bd19df48ecfe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1273bd19df48ecfe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1273bd19df48ecfe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1273bd19df48ecfe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1273bd19df48ecfe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1273bd19df48ecfe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1273bd19df48ecfe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1273bd19df48ecfe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1273bd19df48ecfe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1273bd19df48ecfe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1273bd19df48ecfe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1273bd19df48ecfe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1273bd19df48ecfe)]
    fn reference_1273bd19df48ecfe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1273bd19df48ecfe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b9ee01722cc63b26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B9EE01722CC63B26,
        GROUP_NAME,
        "count_rust_go_d_d_d_b9ee01722cc63b26"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b9ee01722cc63b26)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b9ee01722cc63b26)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b9ee01722cc63b26)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b9ee01722cc63b26)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b9ee01722cc63b26)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b9ee01722cc63b26)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b9ee01722cc63b26)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b9ee01722cc63b26)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b9ee01722cc63b26)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b9ee01722cc63b26)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b9ee01722cc63b26)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b9ee01722cc63b26)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b9ee01722cc63b26)]
    fn rust_b9ee01722cc63b26(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b9ee01722cc63b26"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b9ee01722cc63b26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B9EE01722CC63B26,
        GROUP_NAME,
        "count_rust_go_d_d_d_b9ee01722cc63b26"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b9ee01722cc63b26)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b9ee01722cc63b26)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b9ee01722cc63b26)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b9ee01722cc63b26)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b9ee01722cc63b26)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b9ee01722cc63b26)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b9ee01722cc63b26)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b9ee01722cc63b26)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b9ee01722cc63b26)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b9ee01722cc63b26)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b9ee01722cc63b26)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b9ee01722cc63b26)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b9ee01722cc63b26)]
    fn reference_b9ee01722cc63b26(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b9ee01722cc63b26"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_66c6dbcfd12c74cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_66C6DBCFD12C74CB,
        GROUP_NAME,
        "count_rust_date_d_d_4_66c6dbcfd12c74cb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_66c6dbcfd12c74cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_66c6dbcfd12c74cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_66c6dbcfd12c74cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_66c6dbcfd12c74cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_66c6dbcfd12c74cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_66c6dbcfd12c74cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_66c6dbcfd12c74cb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_66c6dbcfd12c74cb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_66c6dbcfd12c74cb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_66c6dbcfd12c74cb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_66c6dbcfd12c74cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_66c6dbcfd12c74cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_66c6dbcfd12c74cb)]
    fn rust_66c6dbcfd12c74cb(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_66c6dbcfd12c74cb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_66c6dbcfd12c74cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_66C6DBCFD12C74CB,
        GROUP_NAME,
        "count_rust_date_d_d_4_66c6dbcfd12c74cb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_66c6dbcfd12c74cb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_66c6dbcfd12c74cb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_66c6dbcfd12c74cb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_66c6dbcfd12c74cb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_66c6dbcfd12c74cb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_66c6dbcfd12c74cb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_66c6dbcfd12c74cb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_66c6dbcfd12c74cb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_66c6dbcfd12c74cb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_66c6dbcfd12c74cb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_66c6dbcfd12c74cb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_66c6dbcfd12c74cb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_66c6dbcfd12c74cb)]
    fn reference_66c6dbcfd12c74cb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_66c6dbcfd12c74cb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b7d76a355ad011b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B7D76A355AD011B9,
        GROUP_NAME,
        "count_rust_v_d_alpha_beta_b7d76a355ad011b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b7d76a355ad011b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b7d76a355ad011b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b7d76a355ad011b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b7d76a355ad011b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b7d76a355ad011b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b7d76a355ad011b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b7d76a355ad011b9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b7d76a355ad011b9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b7d76a355ad011b9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b7d76a355ad011b9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b7d76a355ad011b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b7d76a355ad011b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b7d76a355ad011b9)]
    fn rust_b7d76a355ad011b9(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b7d76a355ad011b9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b7d76a355ad011b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B7D76A355AD011B9,
        GROUP_NAME,
        "count_rust_v_d_alpha_beta_b7d76a355ad011b9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b7d76a355ad011b9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b7d76a355ad011b9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b7d76a355ad011b9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b7d76a355ad011b9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b7d76a355ad011b9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b7d76a355ad011b9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b7d76a355ad011b9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b7d76a355ad011b9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b7d76a355ad011b9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b7d76a355ad011b9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b7d76a355ad011b9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b7d76a355ad011b9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b7d76a355ad011b9)]
    fn reference_b7d76a355ad011b9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b7d76a355ad011b9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fee993363800b34a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FEE993363800B34A,
        GROUP_NAME,
        "count_rust_v_p_major_d_fee993363800b34a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fee993363800b34a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fee993363800b34a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fee993363800b34a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fee993363800b34a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fee993363800b34a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fee993363800b34a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fee993363800b34a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fee993363800b34a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fee993363800b34a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fee993363800b34a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fee993363800b34a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fee993363800b34a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fee993363800b34a)]
    fn rust_fee993363800b34a(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fee993363800b34a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fee993363800b34a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FEE993363800B34A,
        GROUP_NAME,
        "count_rust_v_p_major_d_fee993363800b34a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fee993363800b34a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fee993363800b34a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fee993363800b34a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fee993363800b34a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fee993363800b34a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fee993363800b34a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fee993363800b34a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fee993363800b34a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fee993363800b34a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fee993363800b34a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fee993363800b34a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fee993363800b34a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fee993363800b34a)]
    fn reference_fee993363800b34a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fee993363800b34a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8f355275f99d6bf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8F355275F99D6BF6,
        GROUP_NAME,
        "count_rust_delete_api_collections_p_8f355275f99d6bf6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8f355275f99d6bf6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8f355275f99d6bf6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8f355275f99d6bf6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8f355275f99d6bf6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8f355275f99d6bf6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8f355275f99d6bf6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8f355275f99d6bf6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8f355275f99d6bf6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8f355275f99d6bf6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8f355275f99d6bf6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8f355275f99d6bf6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8f355275f99d6bf6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8f355275f99d6bf6)]
    fn rust_8f355275f99d6bf6(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8f355275f99d6bf6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8f355275f99d6bf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8F355275F99D6BF6,
        GROUP_NAME,
        "count_rust_delete_api_collections_p_8f355275f99d6bf6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8f355275f99d6bf6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8f355275f99d6bf6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8f355275f99d6bf6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8f355275f99d6bf6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8f355275f99d6bf6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8f355275f99d6bf6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8f355275f99d6bf6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8f355275f99d6bf6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8f355275f99d6bf6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8f355275f99d6bf6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8f355275f99d6bf6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8f355275f99d6bf6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8f355275f99d6bf6)]
    fn reference_8f355275f99d6bf6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8f355275f99d6bf6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f917ecd356de3cbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F917ECD356DE3CBF,
        GROUP_NAME,
        "count_rust_patch_api_collections_p_f917ecd356de3cbf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f917ecd356de3cbf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f917ecd356de3cbf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f917ecd356de3cbf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f917ecd356de3cbf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f917ecd356de3cbf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f917ecd356de3cbf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f917ecd356de3cbf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f917ecd356de3cbf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f917ecd356de3cbf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f917ecd356de3cbf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f917ecd356de3cbf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f917ecd356de3cbf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f917ecd356de3cbf)]
    fn rust_f917ecd356de3cbf(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f917ecd356de3cbf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f917ecd356de3cbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F917ECD356DE3CBF,
        GROUP_NAME,
        "count_rust_patch_api_collections_p_f917ecd356de3cbf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f917ecd356de3cbf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f917ecd356de3cbf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f917ecd356de3cbf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f917ecd356de3cbf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f917ecd356de3cbf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f917ecd356de3cbf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f917ecd356de3cbf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f917ecd356de3cbf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f917ecd356de3cbf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f917ecd356de3cbf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f917ecd356de3cbf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f917ecd356de3cbf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f917ecd356de3cbf)]
    fn reference_f917ecd356de3cbf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f917ecd356de3cbf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5cc948f11449ede4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5CC948F11449EDE4,
        GROUP_NAME,
        "count_rust_post_api_collections_p_5cc948f11449ede4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5cc948f11449ede4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5cc948f11449ede4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5cc948f11449ede4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5cc948f11449ede4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5cc948f11449ede4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5cc948f11449ede4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5cc948f11449ede4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5cc948f11449ede4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5cc948f11449ede4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5cc948f11449ede4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5cc948f11449ede4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5cc948f11449ede4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5cc948f11449ede4)]
    fn rust_5cc948f11449ede4(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5cc948f11449ede4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5cc948f11449ede4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5CC948F11449EDE4,
        GROUP_NAME,
        "count_rust_post_api_collections_p_5cc948f11449ede4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5cc948f11449ede4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5cc948f11449ede4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5cc948f11449ede4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5cc948f11449ede4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5cc948f11449ede4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5cc948f11449ede4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5cc948f11449ede4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5cc948f11449ede4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5cc948f11449ede4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5cc948f11449ede4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5cc948f11449ede4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5cc948f11449ede4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5cc948f11449ede4)]
    fn reference_5cc948f11449ede4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5cc948f11449ede4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d8af7d3eb64d4fb4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D8AF7D3EB64D4FB4,
        GROUP_NAME,
        "count_rust_put_api_collections_p_d8af7d3eb64d4fb4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d8af7d3eb64d4fb4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d8af7d3eb64d4fb4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d8af7d3eb64d4fb4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d8af7d3eb64d4fb4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d8af7d3eb64d4fb4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d8af7d3eb64d4fb4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d8af7d3eb64d4fb4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d8af7d3eb64d4fb4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d8af7d3eb64d4fb4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d8af7d3eb64d4fb4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d8af7d3eb64d4fb4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d8af7d3eb64d4fb4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d8af7d3eb64d4fb4)]
    fn rust_d8af7d3eb64d4fb4(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d8af7d3eb64d4fb4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d8af7d3eb64d4fb4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D8AF7D3EB64D4FB4,
        GROUP_NAME,
        "count_rust_put_api_collections_p_d8af7d3eb64d4fb4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d8af7d3eb64d4fb4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d8af7d3eb64d4fb4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d8af7d3eb64d4fb4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d8af7d3eb64d4fb4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d8af7d3eb64d4fb4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d8af7d3eb64d4fb4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d8af7d3eb64d4fb4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d8af7d3eb64d4fb4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d8af7d3eb64d4fb4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d8af7d3eb64d4fb4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d8af7d3eb64d4fb4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d8af7d3eb64d4fb4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d8af7d3eb64d4fb4)]
    fn reference_d8af7d3eb64d4fb4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d8af7d3eb64d4fb4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29f2185fc6b9c485(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_29F2185FC6B9C485,
        GROUP_NAME,
        "count_rust_import_s_29f2185fc6b9c485"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_29f2185fc6b9c485)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29f2185fc6b9c485)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29f2185fc6b9c485)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29f2185fc6b9c485)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29f2185fc6b9c485)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29f2185fc6b9c485)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29f2185fc6b9c485)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29f2185fc6b9c485)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29f2185fc6b9c485)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29f2185fc6b9c485)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29f2185fc6b9c485)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29f2185fc6b9c485)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29f2185fc6b9c485)]
    fn rust_29f2185fc6b9c485(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29f2185fc6b9c485"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29f2185fc6b9c485(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29F2185FC6B9C485,
        GROUP_NAME,
        "count_rust_import_s_29f2185fc6b9c485"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29f2185fc6b9c485)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29f2185fc6b9c485)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29f2185fc6b9c485)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29f2185fc6b9c485)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29f2185fc6b9c485)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29f2185fc6b9c485)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29f2185fc6b9c485)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29f2185fc6b9c485)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29f2185fc6b9c485)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29f2185fc6b9c485)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29f2185fc6b9c485)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29f2185fc6b9c485)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29f2185fc6b9c485)]
    fn reference_29f2185fc6b9c485(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29f2185fc6b9c485"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9118b5da16d41230(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9118B5DA16D41230,
        GROUP_NAME,
        "count_rust_si_a_xml_b_9118b5da16d41230"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9118b5da16d41230)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9118b5da16d41230)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9118b5da16d41230)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9118b5da16d41230)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9118b5da16d41230)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9118b5da16d41230)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9118b5da16d41230)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9118b5da16d41230)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9118b5da16d41230)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9118b5da16d41230)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9118b5da16d41230)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9118b5da16d41230)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9118b5da16d41230)]
    fn rust_9118b5da16d41230(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9118b5da16d41230"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9118b5da16d41230(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9118B5DA16D41230,
        GROUP_NAME,
        "count_rust_si_a_xml_b_9118b5da16d41230"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9118b5da16d41230)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9118b5da16d41230)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9118b5da16d41230)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9118b5da16d41230)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9118b5da16d41230)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9118b5da16d41230)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9118b5da16d41230)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9118b5da16d41230)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9118b5da16d41230)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9118b5da16d41230)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9118b5da16d41230)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9118b5da16d41230)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9118b5da16d41230)]
    fn reference_9118b5da16d41230(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9118b5da16d41230"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_690e032ab111b155(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_690E032AB111B155,
        GROUP_NAME,
        "count_rust_is_head_s_690e032ab111b155"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_690e032ab111b155)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_690e032ab111b155)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_690e032ab111b155)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_690e032ab111b155)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_690e032ab111b155)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_690e032ab111b155)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_690e032ab111b155)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_690e032ab111b155)]
    #[bench::space_run(args = (8usize), setup = setup_rust_690e032ab111b155)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_690e032ab111b155)]
    #[bench::alternating(args = (10usize), setup = setup_rust_690e032ab111b155)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_690e032ab111b155)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_690e032ab111b155)]
    fn rust_690e032ab111b155(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_690e032ab111b155"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_690e032ab111b155(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_690E032AB111B155,
        GROUP_NAME,
        "count_rust_is_head_s_690e032ab111b155"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_690e032ab111b155)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_690e032ab111b155)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_690e032ab111b155)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_690e032ab111b155)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_690e032ab111b155)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_690e032ab111b155)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_690e032ab111b155)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_690e032ab111b155)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_690e032ab111b155)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_690e032ab111b155)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_690e032ab111b155)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_690e032ab111b155)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_690e032ab111b155)]
    fn reference_690e032ab111b155(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_690e032ab111b155"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9a451c6e86b07268(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9A451C6E86B07268,
        GROUP_NAME,
        "count_rust_is_html_s_9a451c6e86b07268"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9a451c6e86b07268)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9a451c6e86b07268)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9a451c6e86b07268)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9a451c6e86b07268)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9a451c6e86b07268)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9a451c6e86b07268)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9a451c6e86b07268)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9a451c6e86b07268)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9a451c6e86b07268)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9a451c6e86b07268)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9a451c6e86b07268)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9a451c6e86b07268)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9a451c6e86b07268)]
    fn rust_9a451c6e86b07268(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9a451c6e86b07268"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9a451c6e86b07268(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9A451C6E86B07268,
        GROUP_NAME,
        "count_rust_is_html_s_9a451c6e86b07268"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9a451c6e86b07268)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9a451c6e86b07268)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9a451c6e86b07268)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9a451c6e86b07268)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9a451c6e86b07268)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9a451c6e86b07268)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9a451c6e86b07268)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9a451c6e86b07268)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9a451c6e86b07268)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9a451c6e86b07268)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9a451c6e86b07268)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9a451c6e86b07268)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9a451c6e86b07268)]
    fn reference_9a451c6e86b07268(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9a451c6e86b07268"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8382372c5e01913a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8382372C5E01913A,
        GROUP_NAME,
        "count_rust_goroutine_0_9_0_8382372c5e01913a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8382372c5e01913a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8382372c5e01913a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8382372c5e01913a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8382372c5e01913a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8382372c5e01913a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8382372c5e01913a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8382372c5e01913a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8382372c5e01913a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8382372c5e01913a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8382372c5e01913a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8382372c5e01913a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8382372c5e01913a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8382372c5e01913a)]
    fn rust_8382372c5e01913a(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8382372c5e01913a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8382372c5e01913a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8382372C5E01913A,
        GROUP_NAME,
        "count_rust_goroutine_0_9_0_8382372c5e01913a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8382372c5e01913a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8382372c5e01913a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8382372c5e01913a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8382372c5e01913a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8382372c5e01913a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8382372c5e01913a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8382372c5e01913a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8382372c5e01913a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8382372c5e01913a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8382372c5e01913a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8382372c5e01913a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8382372c5e01913a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8382372c5e01913a)]
    fn reference_8382372c5e01913a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8382372c5e01913a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2a41a10da4f63afb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2A41A10DA4F63AFB,
        GROUP_NAME,
        "count_rust_s_a_z_a_2a41a10da4f63afb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2a41a10da4f63afb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2a41a10da4f63afb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2a41a10da4f63afb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2a41a10da4f63afb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2a41a10da4f63afb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2a41a10da4f63afb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2a41a10da4f63afb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2a41a10da4f63afb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2a41a10da4f63afb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2a41a10da4f63afb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2a41a10da4f63afb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2a41a10da4f63afb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2a41a10da4f63afb)]
    fn rust_2a41a10da4f63afb(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2a41a10da4f63afb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2a41a10da4f63afb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2A41A10DA4F63AFB,
        GROUP_NAME,
        "count_rust_s_a_z_a_2a41a10da4f63afb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2a41a10da4f63afb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2a41a10da4f63afb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2a41a10da4f63afb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2a41a10da4f63afb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2a41a10da4f63afb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2a41a10da4f63afb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2a41a10da4f63afb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2a41a10da4f63afb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2a41a10da4f63afb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2a41a10da4f63afb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2a41a10da4f63afb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2a41a10da4f63afb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2a41a10da4f63afb)]
    fn reference_2a41a10da4f63afb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2a41a10da4f63afb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a9b5879f313cd9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6A9B5879F313CD9E,
        GROUP_NAME,
        "count_rust_s_a_z_a_6a9b5879f313cd9e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6a9b5879f313cd9e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a9b5879f313cd9e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a9b5879f313cd9e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a9b5879f313cd9e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a9b5879f313cd9e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a9b5879f313cd9e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a9b5879f313cd9e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a9b5879f313cd9e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a9b5879f313cd9e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a9b5879f313cd9e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a9b5879f313cd9e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a9b5879f313cd9e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a9b5879f313cd9e)]
    fn rust_6a9b5879f313cd9e(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a9b5879f313cd9e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a9b5879f313cd9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A9B5879F313CD9E,
        GROUP_NAME,
        "count_rust_s_a_z_a_6a9b5879f313cd9e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a9b5879f313cd9e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a9b5879f313cd9e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a9b5879f313cd9e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a9b5879f313cd9e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a9b5879f313cd9e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a9b5879f313cd9e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a9b5879f313cd9e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a9b5879f313cd9e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a9b5879f313cd9e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a9b5879f313cd9e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a9b5879f313cd9e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a9b5879f313cd9e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a9b5879f313cd9e)]
    fn reference_6a9b5879f313cd9e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a9b5879f313cd9e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_85a0380307017d6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_85A0380307017D6E,
        GROUP_NAME,
        "count_rust_expect_s_ordered_fail_85a0380307017d6e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_85a0380307017d6e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_85a0380307017d6e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_85a0380307017d6e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_85a0380307017d6e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_85a0380307017d6e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_85a0380307017d6e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_85a0380307017d6e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_85a0380307017d6e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_85a0380307017d6e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_85a0380307017d6e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_85a0380307017d6e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_85a0380307017d6e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_85a0380307017d6e)]
    fn rust_85a0380307017d6e(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_85a0380307017d6e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_85a0380307017d6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_85A0380307017D6E,
        GROUP_NAME,
        "count_rust_expect_s_ordered_fail_85a0380307017d6e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_85a0380307017d6e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_85a0380307017d6e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_85a0380307017d6e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_85a0380307017d6e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_85a0380307017d6e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_85a0380307017d6e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_85a0380307017d6e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_85a0380307017d6e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_85a0380307017d6e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_85a0380307017d6e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_85a0380307017d6e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_85a0380307017d6e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_85a0380307017d6e)]
    fn reference_85a0380307017d6e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_85a0380307017d6e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b53058340102c961(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B53058340102C961, GROUP_NAME, "count_rust_d_d_b53058340102c961")]
    #[bench::empty(args = (0usize), setup = setup_rust_b53058340102c961)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b53058340102c961)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b53058340102c961)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b53058340102c961)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b53058340102c961)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b53058340102c961)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b53058340102c961)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b53058340102c961)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b53058340102c961)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b53058340102c961)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b53058340102c961)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b53058340102c961)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b53058340102c961)]
    fn rust_b53058340102c961(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b53058340102c961"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b53058340102c961(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B53058340102C961,
        GROUP_NAME,
        "count_rust_d_d_b53058340102c961"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b53058340102c961)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b53058340102c961)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b53058340102c961)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b53058340102c961)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b53058340102c961)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b53058340102c961)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b53058340102c961)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b53058340102c961)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b53058340102c961)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b53058340102c961)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b53058340102c961)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b53058340102c961)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b53058340102c961)]
    fn reference_b53058340102c961(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b53058340102c961"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_31d09200db312d86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_31D09200DB312D86,
        GROUP_NAME,
        "count_rust_v_d_a_z_31d09200db312d86"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_31d09200db312d86)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_31d09200db312d86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_31d09200db312d86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_31d09200db312d86)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_31d09200db312d86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_31d09200db312d86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_31d09200db312d86)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_31d09200db312d86)]
    #[bench::space_run(args = (8usize), setup = setup_rust_31d09200db312d86)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_31d09200db312d86)]
    #[bench::alternating(args = (10usize), setup = setup_rust_31d09200db312d86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_31d09200db312d86)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_31d09200db312d86)]
    fn rust_31d09200db312d86(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_31d09200db312d86"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_31d09200db312d86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_31D09200DB312D86,
        GROUP_NAME,
        "count_rust_v_d_a_z_31d09200db312d86"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_31d09200db312d86)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_31d09200db312d86)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_31d09200db312d86)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_31d09200db312d86)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_31d09200db312d86)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_31d09200db312d86)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_31d09200db312d86)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_31d09200db312d86)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_31d09200db312d86)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_31d09200db312d86)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_31d09200db312d86)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_31d09200db312d86)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_31d09200db312d86)]
    fn reference_31d09200db312d86(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_31d09200db312d86"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5f9029dbe573f61f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5F9029DBE573F61F,
        GROUP_NAME,
        "count_rust_v_d_beta_d_5f9029dbe573f61f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5f9029dbe573f61f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5f9029dbe573f61f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5f9029dbe573f61f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5f9029dbe573f61f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5f9029dbe573f61f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5f9029dbe573f61f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5f9029dbe573f61f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5f9029dbe573f61f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5f9029dbe573f61f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5f9029dbe573f61f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5f9029dbe573f61f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5f9029dbe573f61f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5f9029dbe573f61f)]
    fn rust_5f9029dbe573f61f(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5f9029dbe573f61f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f9029dbe573f61f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F9029DBE573F61F,
        GROUP_NAME,
        "count_rust_v_d_beta_d_5f9029dbe573f61f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f9029dbe573f61f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f9029dbe573f61f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f9029dbe573f61f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f9029dbe573f61f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f9029dbe573f61f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f9029dbe573f61f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f9029dbe573f61f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f9029dbe573f61f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f9029dbe573f61f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f9029dbe573f61f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f9029dbe573f61f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f9029dbe573f61f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f9029dbe573f61f)]
    fn reference_5f9029dbe573f61f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f9029dbe573f61f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a3ef15226b91be00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A3EF15226B91BE00,
        GROUP_NAME,
        "count_rust_v_d_alpha_d_a3ef15226b91be00"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a3ef15226b91be00)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a3ef15226b91be00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a3ef15226b91be00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a3ef15226b91be00)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a3ef15226b91be00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a3ef15226b91be00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a3ef15226b91be00)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a3ef15226b91be00)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a3ef15226b91be00)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a3ef15226b91be00)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a3ef15226b91be00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a3ef15226b91be00)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a3ef15226b91be00)]
    fn rust_a3ef15226b91be00(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a3ef15226b91be00"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a3ef15226b91be00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A3EF15226B91BE00,
        GROUP_NAME,
        "count_rust_v_d_alpha_d_a3ef15226b91be00"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a3ef15226b91be00)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a3ef15226b91be00)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a3ef15226b91be00)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a3ef15226b91be00)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a3ef15226b91be00)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a3ef15226b91be00)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a3ef15226b91be00)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a3ef15226b91be00)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a3ef15226b91be00)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a3ef15226b91be00)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a3ef15226b91be00)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a3ef15226b91be00)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a3ef15226b91be00)]
    fn reference_a3ef15226b91be00(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a3ef15226b91be00"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df4b5421470bbf82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DF4B5421470BBF82,
        GROUP_NAME,
        "count_rust_v_d_d_d_df4b5421470bbf82"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_df4b5421470bbf82)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df4b5421470bbf82)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df4b5421470bbf82)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df4b5421470bbf82)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df4b5421470bbf82)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df4b5421470bbf82)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df4b5421470bbf82)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df4b5421470bbf82)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df4b5421470bbf82)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df4b5421470bbf82)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df4b5421470bbf82)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df4b5421470bbf82)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df4b5421470bbf82)]
    fn rust_df4b5421470bbf82(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df4b5421470bbf82"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df4b5421470bbf82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF4B5421470BBF82,
        GROUP_NAME,
        "count_rust_v_d_d_d_df4b5421470bbf82"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df4b5421470bbf82)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df4b5421470bbf82)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df4b5421470bbf82)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df4b5421470bbf82)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df4b5421470bbf82)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df4b5421470bbf82)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df4b5421470bbf82)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df4b5421470bbf82)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df4b5421470bbf82)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df4b5421470bbf82)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df4b5421470bbf82)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df4b5421470bbf82)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df4b5421470bbf82)]
    fn reference_df4b5421470bbf82(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df4b5421470bbf82"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_95d03fb43993751a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_95D03FB43993751A,
        GROUP_NAME,
        "count_rust_v_d_d_d_95d03fb43993751a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_95d03fb43993751a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_95d03fb43993751a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_95d03fb43993751a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_95d03fb43993751a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_95d03fb43993751a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_95d03fb43993751a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_95d03fb43993751a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_95d03fb43993751a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_95d03fb43993751a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_95d03fb43993751a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_95d03fb43993751a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_95d03fb43993751a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_95d03fb43993751a)]
    fn rust_95d03fb43993751a(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_95d03fb43993751a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_95d03fb43993751a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_95D03FB43993751A,
        GROUP_NAME,
        "count_rust_v_d_d_d_95d03fb43993751a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_95d03fb43993751a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_95d03fb43993751a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_95d03fb43993751a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_95d03fb43993751a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_95d03fb43993751a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_95d03fb43993751a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_95d03fb43993751a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_95d03fb43993751a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_95d03fb43993751a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_95d03fb43993751a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_95d03fb43993751a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_95d03fb43993751a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_95d03fb43993751a)]
    fn reference_95d03fb43993751a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_95d03fb43993751a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f9f7242bb6cda4df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F9F7242BB6CDA4DF,
        GROUP_NAME,
        "count_rust_v_d_d_d_f9f7242bb6cda4df"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f9f7242bb6cda4df)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f9f7242bb6cda4df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f9f7242bb6cda4df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f9f7242bb6cda4df)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f9f7242bb6cda4df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f9f7242bb6cda4df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f9f7242bb6cda4df)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f9f7242bb6cda4df)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f9f7242bb6cda4df)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f9f7242bb6cda4df)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f9f7242bb6cda4df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f9f7242bb6cda4df)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f9f7242bb6cda4df)]
    fn rust_f9f7242bb6cda4df(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f9f7242bb6cda4df"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f9f7242bb6cda4df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F9F7242BB6CDA4DF,
        GROUP_NAME,
        "count_rust_v_d_d_d_f9f7242bb6cda4df"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f9f7242bb6cda4df)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f9f7242bb6cda4df)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f9f7242bb6cda4df)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f9f7242bb6cda4df)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f9f7242bb6cda4df)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f9f7242bb6cda4df)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f9f7242bb6cda4df)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f9f7242bb6cda4df)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f9f7242bb6cda4df)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f9f7242bb6cda4df)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f9f7242bb6cda4df)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f9f7242bb6cda4df)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f9f7242bb6cda4df)]
    fn reference_f9f7242bb6cda4df(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f9f7242bb6cda4df"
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
                criterion::BenchmarkId::new(RUST_AC2E481C5CBAB2C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ac2e481c5cbab2c3(regime);
                    bencher.iter(|| rust_ac2e481c5cbab2c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AC2E481C5CBAB2C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ac2e481c5cbab2c3(regime);
                    bencher.iter(|| reference_ac2e481c5cbab2c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_67C540912E112BB1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_67c540912e112bb1(regime);
                    bencher.iter(|| rust_67c540912e112bb1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_67C540912E112BB1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_67c540912e112bb1(regime);
                    bencher.iter(|| reference_67c540912e112bb1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ACB6CA977DD20A41.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_acb6ca977dd20a41(regime);
                    bencher.iter(|| rust_acb6ca977dd20a41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ACB6CA977DD20A41.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_acb6ca977dd20a41(regime);
                    bencher.iter(|| reference_acb6ca977dd20a41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FD84096D4D328278.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fd84096d4d328278(regime);
                    bencher.iter(|| rust_fd84096d4d328278(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FD84096D4D328278.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fd84096d4d328278(regime);
                    bencher.iter(|| reference_fd84096d4d328278(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_08182F3D5C57259D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08182f3d5c57259d(regime);
                    bencher.iter(|| rust_08182f3d5c57259d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08182F3D5C57259D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08182f3d5c57259d(regime);
                    bencher.iter(|| reference_08182f3d5c57259d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A083A82F0B062B47.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a083a82f0b062b47(regime);
                    bencher.iter(|| rust_a083a82f0b062b47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A083A82F0B062B47.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a083a82f0b062b47(regime);
                    bencher.iter(|| reference_a083a82f0b062b47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A202363D01B15022.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a202363d01b15022(regime);
                    bencher.iter(|| rust_a202363d01b15022(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A202363D01B15022.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a202363d01b15022(regime);
                    bencher.iter(|| reference_a202363d01b15022(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_58115A27ABF998FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_58115a27abf998fd(regime);
                    bencher.iter(|| rust_58115a27abf998fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_58115A27ABF998FD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_58115a27abf998fd(regime);
                    bencher.iter(|| reference_58115a27abf998fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1273BD19DF48ECFE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1273bd19df48ecfe(regime);
                    bencher.iter(|| rust_1273bd19df48ecfe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1273BD19DF48ECFE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1273bd19df48ecfe(regime);
                    bencher.iter(|| reference_1273bd19df48ecfe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B9EE01722CC63B26.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b9ee01722cc63b26(regime);
                    bencher.iter(|| rust_b9ee01722cc63b26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B9EE01722CC63B26.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b9ee01722cc63b26(regime);
                    bencher.iter(|| reference_b9ee01722cc63b26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_66C6DBCFD12C74CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_66c6dbcfd12c74cb(regime);
                    bencher.iter(|| rust_66c6dbcfd12c74cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_66C6DBCFD12C74CB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_66c6dbcfd12c74cb(regime);
                    bencher.iter(|| reference_66c6dbcfd12c74cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B7D76A355AD011B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b7d76a355ad011b9(regime);
                    bencher.iter(|| rust_b7d76a355ad011b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B7D76A355AD011B9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b7d76a355ad011b9(regime);
                    bencher.iter(|| reference_b7d76a355ad011b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FEE993363800B34A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fee993363800b34a(regime);
                    bencher.iter(|| rust_fee993363800b34a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FEE993363800B34A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fee993363800b34a(regime);
                    bencher.iter(|| reference_fee993363800b34a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8F355275F99D6BF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8f355275f99d6bf6(regime);
                    bencher.iter(|| rust_8f355275f99d6bf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8F355275F99D6BF6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8f355275f99d6bf6(regime);
                    bencher.iter(|| reference_8f355275f99d6bf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F917ECD356DE3CBF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f917ecd356de3cbf(regime);
                    bencher.iter(|| rust_f917ecd356de3cbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F917ECD356DE3CBF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f917ecd356de3cbf(regime);
                    bencher.iter(|| reference_f917ecd356de3cbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5CC948F11449EDE4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5cc948f11449ede4(regime);
                    bencher.iter(|| rust_5cc948f11449ede4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5CC948F11449EDE4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5cc948f11449ede4(regime);
                    bencher.iter(|| reference_5cc948f11449ede4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D8AF7D3EB64D4FB4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d8af7d3eb64d4fb4(regime);
                    bencher.iter(|| rust_d8af7d3eb64d4fb4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D8AF7D3EB64D4FB4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d8af7d3eb64d4fb4(regime);
                    bencher.iter(|| reference_d8af7d3eb64d4fb4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29F2185FC6B9C485.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29f2185fc6b9c485(regime);
                    bencher.iter(|| rust_29f2185fc6b9c485(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29F2185FC6B9C485.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29f2185fc6b9c485(regime);
                    bencher.iter(|| reference_29f2185fc6b9c485(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9118B5DA16D41230.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9118b5da16d41230(regime);
                    bencher.iter(|| rust_9118b5da16d41230(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9118B5DA16D41230.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9118b5da16d41230(regime);
                    bencher.iter(|| reference_9118b5da16d41230(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_690E032AB111B155.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_690e032ab111b155(regime);
                    bencher.iter(|| rust_690e032ab111b155(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_690E032AB111B155.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_690e032ab111b155(regime);
                    bencher.iter(|| reference_690e032ab111b155(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9A451C6E86B07268.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9a451c6e86b07268(regime);
                    bencher.iter(|| rust_9a451c6e86b07268(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9A451C6E86B07268.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9a451c6e86b07268(regime);
                    bencher.iter(|| reference_9a451c6e86b07268(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8382372C5E01913A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8382372c5e01913a(regime);
                    bencher.iter(|| rust_8382372c5e01913a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8382372C5E01913A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8382372c5e01913a(regime);
                    bencher.iter(|| reference_8382372c5e01913a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2A41A10DA4F63AFB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2a41a10da4f63afb(regime);
                    bencher.iter(|| rust_2a41a10da4f63afb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2A41A10DA4F63AFB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2a41a10da4f63afb(regime);
                    bencher.iter(|| reference_2a41a10da4f63afb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A9B5879F313CD9E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a9b5879f313cd9e(regime);
                    bencher.iter(|| rust_6a9b5879f313cd9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A9B5879F313CD9E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a9b5879f313cd9e(regime);
                    bencher.iter(|| reference_6a9b5879f313cd9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_85A0380307017D6E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_85a0380307017d6e(regime);
                    bencher.iter(|| rust_85a0380307017d6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_85A0380307017D6E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_85a0380307017d6e(regime);
                    bencher.iter(|| reference_85a0380307017d6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B53058340102C961.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b53058340102c961(regime);
                    bencher.iter(|| rust_b53058340102c961(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B53058340102C961.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b53058340102c961(regime);
                    bencher.iter(|| reference_b53058340102c961(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_31D09200DB312D86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_31d09200db312d86(regime);
                    bencher.iter(|| rust_31d09200db312d86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_31D09200DB312D86.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_31d09200db312d86(regime);
                    bencher.iter(|| reference_31d09200db312d86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5F9029DBE573F61F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5f9029dbe573f61f(regime);
                    bencher.iter(|| rust_5f9029dbe573f61f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F9029DBE573F61F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f9029dbe573f61f(regime);
                    bencher.iter(|| reference_5f9029dbe573f61f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A3EF15226B91BE00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a3ef15226b91be00(regime);
                    bencher.iter(|| rust_a3ef15226b91be00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A3EF15226B91BE00.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a3ef15226b91be00(regime);
                    bencher.iter(|| reference_a3ef15226b91be00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF4B5421470BBF82.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df4b5421470bbf82(regime);
                    bencher.iter(|| rust_df4b5421470bbf82(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF4B5421470BBF82.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df4b5421470bbf82(regime);
                    bencher.iter(|| reference_df4b5421470bbf82(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_95D03FB43993751A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_95d03fb43993751a(regime);
                    bencher.iter(|| rust_95d03fb43993751a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_95D03FB43993751A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_95d03fb43993751a(regime);
                    bencher.iter(|| reference_95d03fb43993751a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F9F7242BB6CDA4DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f9f7242bb6cda4df(regime);
                    bencher.iter(|| rust_f9f7242bb6cda4df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F9F7242BB6CDA4DF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f9f7242bb6cda4df(regime);
                    bencher.iter(|| reference_f9f7242bb6cda4df(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_AC2E481C5CBAB2C3 , REFERENCE_AC2E481C5CBAB2C3 , RUST_67C540912E112BB1 , REFERENCE_67C540912E112BB1 , RUST_ACB6CA977DD20A41 , REFERENCE_ACB6CA977DD20A41 , RUST_FD84096D4D328278 , REFERENCE_FD84096D4D328278 , RUST_08182F3D5C57259D , REFERENCE_08182F3D5C57259D , RUST_A083A82F0B062B47 , REFERENCE_A083A82F0B062B47 , RUST_A202363D01B15022 , REFERENCE_A202363D01B15022 , RUST_58115A27ABF998FD , REFERENCE_58115A27ABF998FD , RUST_1273BD19DF48ECFE , REFERENCE_1273BD19DF48ECFE , RUST_B9EE01722CC63B26 , REFERENCE_B9EE01722CC63B26 , RUST_66C6DBCFD12C74CB , REFERENCE_66C6DBCFD12C74CB , RUST_B7D76A355AD011B9 , REFERENCE_B7D76A355AD011B9 , RUST_FEE993363800B34A , REFERENCE_FEE993363800B34A , RUST_8F355275F99D6BF6 , REFERENCE_8F355275F99D6BF6 , RUST_F917ECD356DE3CBF , REFERENCE_F917ECD356DE3CBF , RUST_5CC948F11449EDE4 , REFERENCE_5CC948F11449EDE4 , RUST_D8AF7D3EB64D4FB4 , REFERENCE_D8AF7D3EB64D4FB4 , RUST_29F2185FC6B9C485 , REFERENCE_29F2185FC6B9C485 , RUST_9118B5DA16D41230 , REFERENCE_9118B5DA16D41230 , RUST_690E032AB111B155 , REFERENCE_690E032AB111B155 , RUST_9A451C6E86B07268 , REFERENCE_9A451C6E86B07268 , RUST_8382372C5E01913A , REFERENCE_8382372C5E01913A , RUST_2A41A10DA4F63AFB , REFERENCE_2A41A10DA4F63AFB , RUST_6A9B5879F313CD9E , REFERENCE_6A9B5879F313CD9E , RUST_85A0380307017D6E , REFERENCE_85A0380307017D6E , RUST_B53058340102C961 , REFERENCE_B53058340102C961 , RUST_31D09200DB312D86 , REFERENCE_31D09200DB312D86 , RUST_5F9029DBE573F61F , REFERENCE_5F9029DBE573F61F , RUST_A3EF15226B91BE00 , REFERENCE_A3EF15226B91BE00 , RUST_DF4B5421470BBF82 , REFERENCE_DF4B5421470BBF82 , RUST_95D03FB43993751A , REFERENCE_95D03FB43993751A , RUST_F9F7242BB6CDA4DF , REFERENCE_F9F7242BB6CDA4DF] , } , } ,);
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
