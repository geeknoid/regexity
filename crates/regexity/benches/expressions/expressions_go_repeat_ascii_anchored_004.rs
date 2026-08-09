//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_ascii_anchored_004";
regexity::regex!(Native0, "^[a-zA-Z0-9-_]{1,128}$", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^[a-zA-Z0-9-_]{1,128}$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^[a-z0-9]{20}$", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^[a-z0-9]{20}$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^[A-Za-z0-9._-]{1,100}$", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^[A-Za-z0-9._-]{1,100}$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^[a-zA-Z0-9_.-]{1,100}$", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^[a-zA-Z0-9_.-]{1,100}$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^[a-zA-Z0-9-_*]{1,128}$", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^[a-zA-Z0-9-_*]{1,128}$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^[0-9a-zA-Z-_]{1,60}$", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^[0-9a-zA-Z-_]{1,60}$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^[A-Za-z\\.\\-_0-9+]{1,14}$", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^[A-Za-z\\.\\-_0-9+]{1,14}$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^[A-Za-z0-9._:-]{8,64}$", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^[A-Za-z0-9._:-]{8,64}$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^[a-f0-9]{64}(-init)?$", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^[a-f0-9]{64}(-init)?$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^[a-z]{2}-[A-Z]{2}$", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^[a-z]{2}-[A-Z]{2}$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^[0-9a-fA-F]{4}:[0-9a-fA-F]{2}:[0-9a-fA-F]{2}\\.[0-7]$",
    dialect = Go
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^[0-9a-fA-F]{4}:[0-9a-fA-F]{2}:[0-9a-fA-F]{2}\\.[0-7]$",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^[0-9a-f]{4}:[0-9a-f]{2}:[0-9a-f]{2}\\.[0-9a-f]$",
    dialect = Go
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^[0-9a-f]{4}:[0-9a-f]{2}:[0-9a-f]{2}\\.[0-9a-f]$",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^[0-9a-fA-F]{4}:[0-9a-fA-F]{2}:[0-9a-fA-F]{2}\\.[0-9a-fA-F]$",
    dialect = Go
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^[0-9a-fA-F]{4}:[0-9a-fA-F]{2}:[0-9a-fA-F]{2}\\.[0-9a-fA-F]$",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^[a-f0-9]{8}-[a-f0-9]{4}-4[a-f0-9]{3}-[8|9|a|b][a-f0-9]{3}-[a-f0-9]{12}$",
    dialect = Go
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^[a-f0-9]{8}-[a-f0-9]{4}-4[a-f0-9]{3}-[8|9|a|b][a-f0-9]{3}-[a-f0-9]{12}$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^[A-Z0-9]{5}-[A-Z0-9]{5}-[A-Z0-9]{5}-[A-Z0-9]{5}-[A-Z0-9]{5}$",
    dialect = Go
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^[A-Z0-9]{5}-[A-Z0-9]{5}-[A-Z0-9]{5}-[A-Z0-9]{5}-[A-Z0-9]{5}$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^0{4,64}$", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^0{4,64}$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^[0-9a-zA-Z.]*$", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^[0-9a-zA-Z.]*$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^[A-Za-z0-9-]*$", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^[A-Za-z0-9-]*$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^(sha256:)?([a-f0-9]{4,64})$", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^(sha256:)?([a-f0-9]{4,64})$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^(\\*\\.)?[[:word:]\\.\\-\\:]+$", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^(\\*\\.)?[[:word:]\\.\\-\\:]+$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "(?i)^(?:enode://)?([0-9a-f]+)$", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "(?i)^(?:enode://)?([0-9a-f]+)$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\Av?", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\Av?", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^/?[-._~a-zA-Z0-9/$:]*$", dialect = Go);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^/?[-._~a-zA-Z0-9/$:]*$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^v?1\\.", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^v?1\\.", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^/?plugins$", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^/?plugins$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^/?dashboards$", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^/?dashboards$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^\\tA([A-Za-z0-9]+)", dialect = Go);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^\\tA([A-Za-z0-9]+)", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^gpg: Signature made ([a-zA-Z0-9\\ :]+)$",
    dialect = Go
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^gpg: Signature made ([a-zA-Z0-9\\ :]+)$",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^\\{([A-Za-z0-9:._+-]+)\\}", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^\\{([A-Za-z0-9:._+-]+)\\}", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^C([0-9]+)_", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^C([0-9]+)_", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^CHA([0-9]+)_", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^CHA([0-9]+)_", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^\\\\\\\\\\?\\\\(Volume)\\{{0,1}[0-9a-fA-F]{8}\\-[0-9a-fA-F]{4}\\-[0-9a-fA-F]{4}\\-[0-9a-fA-F]{4}\\-[0-9a-fA-F]{12}(\\}){0,1}\\}\\\\$",
    dialect = Go
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "^\\\\\\\\\\?\\\\(Volume)\\{{0,1}[0-9a-fA-F]{8}\\-[0-9a-fA-F]{4}\\-[0-9a-fA-F]{4}\\-[0-9a-fA-F]{4}\\-[0-9a-fA-F]{12}(\\}){0,1}\\}\\\\$",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 11499usize,
        id: "9845543a00f7b04f",
        pattern: "^[a-zA-Z0-9-_]{1,128}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/nomad/structs/consul.go",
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
        index: 11468usize,
        id: "d1e378c95d70ba8b",
        pattern: "^[a-z0-9]{20}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/projectdiscovery/nuclei/blob/84b464e6bdc2e9e964d4be19b1a603b2483f79fb/internal/pdcp/writer.go",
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
        index: 15896usize,
        id: "d51a8b8c933cb4fb",
        pattern: "^[A-Za-z0-9._-]{1,100}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/entireio/cli/blob/60773bd4b89e487a897958b00a1d168a7ea5aa01/cmd/entire/cli/dispatch/repo_url.go#L10",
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
        index: 16663usize,
        id: "e3d9e6ae3a2ded01",
        pattern: "^[a-zA-Z0-9_.-]{1,100}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Automaat/sybra/blob/6ebf5299729ebde8a21bc1169116dea61ed6e6a4/internal/project/git.go#L26",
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
        index: 11496usize,
        id: "e4dcc8cf905c88e9",
        pattern: "^[a-zA-Z0-9-_*]{1,128}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/acl/policy.go",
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
        index: 16412usize,
        id: "f0a068651aea8602",
        pattern: "^[0-9a-zA-Z-_]{1,60}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/terraform-provider-azurerm/blob/5ca05159fefa703288a5eeeabcd8bbac690c4bd9/internal/services/appservice/validate/service_plan_name.go#L14",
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
        index: 11188usize,
        id: "f507aa7685484e46",
        pattern: "^[A-Za-z\\.\\-_0-9+]{1,14}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/pkg/apis/batch/validation/validation.go",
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
        index: 16586usize,
        id: "fce5b288c0075735",
        pattern: "^[A-Za-z0-9._:-]{8,64}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pedroiriano/teman-belajar/blob/d100719e0ca4f519d2ff0d72c288536fee412e23/services/portal-api/internal/domain/webinar/service.go#L13",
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
        index: 15756usize,
        id: "e8a65b16126736c8",
        pattern: "^[a-f0-9]{64}(-init)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/moby/moby/blob/007054c0ca4ac76866686e4473cfa196731d19d2/daemon/internal/layer/filestore.go#L432",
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
        index: 11658usize,
        id: "0a7b6ae02ec7d9ec",
        pattern: "^[a-z]{2}-[A-Z]{2}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/routers/web/admin/auths.go",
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
        index: 15684usize,
        id: "6d5d919c40996b0f",
        pattern: "^[0-9a-fA-F]{4}:[0-9a-fA-F]{2}:[0-9a-fA-F]{2}\\.[0-7]$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ollama/ollama/blob/f96e7aa0513b9973a0ccc71be414c2ecb9d65b1a/discover/amd.go#L34",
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
        index: 15798usize,
        id: "769edd9febd44875",
        pattern: "^[0-9a-f]{4}:[0-9a-f]{2}:[0-9a-f]{2}\\.[0-9a-f]$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/containers/nri-plugins/blob/1adfeb7a3f5287530e6e5ee8096b35979c960283/pkg/topology/topology.go#L231",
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
        index: 16126usize,
        id: "f7b5f239fb409bbd",
        pattern: "^[0-9a-fA-F]{4}:[0-9a-fA-F]{2}:[0-9a-fA-F]{2}\\.[0-9a-fA-F]$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/liken-sh/liken/blob/f2098f5535d8172c927f74bfe7ff36b7ebbbe479/init/diskpaths.go#L35",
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
        index: 15968usize,
        id: "d333325cbbb6104e",
        pattern: "^[a-f0-9]{8}-[a-f0-9]{4}-4[a-f0-9]{3}-[8|9|a|b][a-f0-9]{3}-[a-f0-9]{12}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mccutchen/go-httpbin/blob/697b6e3b326edfd8915a3b1c36c4a43f367ea3ac/httpbin/handlers_test.go#L3257",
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
        index: 16486usize,
        id: "2ec3dd631e424166",
        pattern: "^[A-Z0-9]{5}-[A-Z0-9]{5}-[A-Z0-9]{5}-[A-Z0-9]{5}-[A-Z0-9]{5}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Infernoken76/evcc/blob/e34d9819714cf223bad499de9bbd5a0afa25e28b/server/http_config_site_other_handler.go#L16",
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
        index: 16042usize,
        id: "7648dfacdc79ae63",
        pattern: "^0{4,64}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/nvmtamm/EduSphereIELTS/blob/8a097e4e97eb3d88b82bdb67057fcba33237211d/agentic/harness/harness-core/git/sha/sha.go#L38",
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
        index: 11114usize,
        id: "588b3c36b3e3db57",
        pattern: "^[0-9a-zA-Z.]*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/open-telemetry/opentelemetry-collector/blob/6e4169a9935304a8722aff6b451b291cd1b721a6/cmd/mdatagen/internal/metadata.go",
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
        index: 16087usize,
        id: "853e8ddc780a74b4",
        pattern: "^[A-Za-z0-9-]*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/terraform-provider-azurerm/blob/5ca05159fefa703288a5eeeabcd8bbac690c4bd9/internal/services/network/validate/virtual_network_rule_name.go#L15",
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
        index: 15735usize,
        id: "95ddcd6fd4fed3ab",
        pattern: "^(sha256:)?([a-f0-9]{4,64})$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/moby/moby/blob/007054c0ca4ac76866686e4473cfa196731d19d2/daemon/containerd/image.go#L399",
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
        index: 9886usize,
        id: "f3d2d3bdd5a515d1",
        pattern: "^(\\*\\.)?[[:word:]\\.\\-\\:]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/traefik/traefik/blob/f2d0794417e4d06343e6e7c4722143f5b34bee45/pkg/muxer/tcp/matcher.go",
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
        index: 1525usize,
        id: "091cdf46eea12662",
        pattern: "(?i)^(?:enode://)?([0-9a-f]+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ethereum/go-ethereum/blob/af7c0fd8ee09de71b1034dbe6d1112556b49b59f/p2p/enode/urlv4.go",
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
        index: 7268usize,
        id: "ebf7193d1b8f9fb5",
        pattern: "\\Av?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/routers/api/packages/pypi/pypi.go",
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
        index: 10445usize,
        id: "2300cea84f1b6484",
        pattern: "^/?[-._~a-zA-Z0-9/$:]*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/traefik/traefik/blob/f2d0794417e4d06343e6e7c4722143f5b34bee45/pkg/provider/kubernetes/ingress-nginx/kubernetes.go",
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
        index: 15958usize,
        id: "554963447a3add67",
        pattern: "^v?1\\.",
        engine: "Go regexp (RE2)",
        url: "https://github.com/akuity/kargo/blob/5b02ab5e39c81f603bd0d8833dddc4ead7711ea8/pkg/controller/git/commit/semver_selector_test.go#L195",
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
        index: 15624usize,
        id: "2fa4f095d0984f13",
        pattern: "^/?plugins$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/grafana/grafana/blob/5e3a02f81d2aadf4bf24fe49ed97d872556f5bf9/pkg/api/grafana_com_proxy.go#L20",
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
        index: 15632usize,
        id: "c00e59a983c3ecee",
        pattern: "^/?dashboards$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/grafana/grafana/blob/5e3a02f81d2aadf4bf24fe49ed97d872556f5bf9/pkg/api/grafana_com_proxy.go#L28",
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
        index: 15621usize,
        id: "797112fb2cf4f528",
        pattern: "^\\tA([A-Za-z0-9]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golang/go/blob/603439a1c6f2d37c7f02e246342847056ed04c21/src/cmd/internal/obj/stringer.go#L29",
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
        index: 12555usize,
        id: "da30f607ba44bcee",
        pattern: "^gpg: Signature made ([a-zA-Z0-9\\ :]+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/util/sourceintegrity/gpg.go",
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
        index: 16538usize,
        id: "0d21fdb564bd5112",
        pattern: "^\\{([A-Za-z0-9:._+-]+)\\}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/vale-cli/vale/blob/5d338235328cccff03a0758d0bc692f35428bed8/internal/lint/myst.go#L49",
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
        index: 10684usize,
        id: "827c8e68f04e458f",
        pattern: "^C([0-9]+)_",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/intel_pmt/tags_extraction.go",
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
        index: 10685usize,
        id: "9ee2c6720df825b2",
        pattern: "^CHA([0-9]+)_",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/intel_pmt/tags_extraction.go",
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
        index: 11944usize,
        id: "cc371869894ac0fa",
        pattern: "^\\\\\\\\\\?\\\\(Volume)\\{{0,1}[0-9a-fA-F]{8}\\-[0-9a-fA-F]{4}\\-[0-9a-fA-F]{4}\\-[0-9a-fA-F]{4}\\-[0-9a-fA-F]{12}(\\}){0,1}\\}\\\\$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/moby/moby/blob/dbce273b35867b1559301d5b72dc1d557264ec1b/daemon/internal/libcontainerd/local/local_windows.go",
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
    fn setup_rust_9845543a00f7b04f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9845543A00F7B04F,
        GROUP_NAME,
        "count_rust_a_za_z0_9_9845543a00f7b04f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9845543a00f7b04f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9845543a00f7b04f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9845543a00f7b04f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9845543a00f7b04f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9845543a00f7b04f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9845543a00f7b04f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9845543a00f7b04f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9845543a00f7b04f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9845543a00f7b04f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9845543a00f7b04f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9845543a00f7b04f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9845543a00f7b04f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9845543a00f7b04f)]
    fn rust_9845543a00f7b04f(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9845543a00f7b04f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9845543a00f7b04f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9845543A00F7B04F,
        GROUP_NAME,
        "count_rust_a_za_z0_9_9845543a00f7b04f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9845543a00f7b04f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9845543a00f7b04f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9845543a00f7b04f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9845543a00f7b04f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9845543a00f7b04f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9845543a00f7b04f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9845543a00f7b04f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9845543a00f7b04f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9845543a00f7b04f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9845543a00f7b04f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9845543a00f7b04f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9845543a00f7b04f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9845543a00f7b04f)]
    fn reference_9845543a00f7b04f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9845543a00f7b04f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d1e378c95d70ba8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D1E378C95D70BA8B,
        GROUP_NAME,
        "count_rust_a_z0_9_20_d1e378c95d70ba8b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d1e378c95d70ba8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d1e378c95d70ba8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d1e378c95d70ba8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d1e378c95d70ba8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d1e378c95d70ba8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d1e378c95d70ba8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d1e378c95d70ba8b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d1e378c95d70ba8b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d1e378c95d70ba8b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d1e378c95d70ba8b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d1e378c95d70ba8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d1e378c95d70ba8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d1e378c95d70ba8b)]
    fn rust_d1e378c95d70ba8b(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d1e378c95d70ba8b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d1e378c95d70ba8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D1E378C95D70BA8B,
        GROUP_NAME,
        "count_rust_a_z0_9_20_d1e378c95d70ba8b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d1e378c95d70ba8b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d1e378c95d70ba8b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d1e378c95d70ba8b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d1e378c95d70ba8b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d1e378c95d70ba8b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d1e378c95d70ba8b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d1e378c95d70ba8b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d1e378c95d70ba8b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d1e378c95d70ba8b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d1e378c95d70ba8b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d1e378c95d70ba8b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d1e378c95d70ba8b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d1e378c95d70ba8b)]
    fn reference_d1e378c95d70ba8b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d1e378c95d70ba8b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d51a8b8c933cb4fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D51A8B8C933CB4FB,
        GROUP_NAME,
        "count_rust_a_za_z0_9_d51a8b8c933cb4fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d51a8b8c933cb4fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d51a8b8c933cb4fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d51a8b8c933cb4fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d51a8b8c933cb4fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d51a8b8c933cb4fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d51a8b8c933cb4fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d51a8b8c933cb4fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d51a8b8c933cb4fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d51a8b8c933cb4fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d51a8b8c933cb4fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d51a8b8c933cb4fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d51a8b8c933cb4fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d51a8b8c933cb4fb)]
    fn rust_d51a8b8c933cb4fb(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d51a8b8c933cb4fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d51a8b8c933cb4fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D51A8B8C933CB4FB,
        GROUP_NAME,
        "count_rust_a_za_z0_9_d51a8b8c933cb4fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d51a8b8c933cb4fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d51a8b8c933cb4fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d51a8b8c933cb4fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d51a8b8c933cb4fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d51a8b8c933cb4fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d51a8b8c933cb4fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d51a8b8c933cb4fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d51a8b8c933cb4fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d51a8b8c933cb4fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d51a8b8c933cb4fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d51a8b8c933cb4fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d51a8b8c933cb4fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d51a8b8c933cb4fb)]
    fn reference_d51a8b8c933cb4fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d51a8b8c933cb4fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e3d9e6ae3a2ded01(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E3D9E6AE3A2DED01,
        GROUP_NAME,
        "count_rust_a_za_z0_9_e3d9e6ae3a2ded01"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e3d9e6ae3a2ded01)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e3d9e6ae3a2ded01)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e3d9e6ae3a2ded01)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e3d9e6ae3a2ded01)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e3d9e6ae3a2ded01)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e3d9e6ae3a2ded01)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e3d9e6ae3a2ded01)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e3d9e6ae3a2ded01)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e3d9e6ae3a2ded01)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e3d9e6ae3a2ded01)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e3d9e6ae3a2ded01)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e3d9e6ae3a2ded01)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e3d9e6ae3a2ded01)]
    fn rust_e3d9e6ae3a2ded01(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e3d9e6ae3a2ded01"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e3d9e6ae3a2ded01(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E3D9E6AE3A2DED01,
        GROUP_NAME,
        "count_rust_a_za_z0_9_e3d9e6ae3a2ded01"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e3d9e6ae3a2ded01)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e3d9e6ae3a2ded01)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e3d9e6ae3a2ded01)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e3d9e6ae3a2ded01)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e3d9e6ae3a2ded01)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e3d9e6ae3a2ded01)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e3d9e6ae3a2ded01)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e3d9e6ae3a2ded01)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e3d9e6ae3a2ded01)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e3d9e6ae3a2ded01)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e3d9e6ae3a2ded01)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e3d9e6ae3a2ded01)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e3d9e6ae3a2ded01)]
    fn reference_e3d9e6ae3a2ded01(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e3d9e6ae3a2ded01"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e4dcc8cf905c88e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E4DCC8CF905C88E9,
        GROUP_NAME,
        "count_rust_a_za_z0_9_e4dcc8cf905c88e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e4dcc8cf905c88e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e4dcc8cf905c88e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e4dcc8cf905c88e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e4dcc8cf905c88e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e4dcc8cf905c88e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e4dcc8cf905c88e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e4dcc8cf905c88e9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e4dcc8cf905c88e9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e4dcc8cf905c88e9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e4dcc8cf905c88e9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e4dcc8cf905c88e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e4dcc8cf905c88e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e4dcc8cf905c88e9)]
    fn rust_e4dcc8cf905c88e9(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e4dcc8cf905c88e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e4dcc8cf905c88e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E4DCC8CF905C88E9,
        GROUP_NAME,
        "count_rust_a_za_z0_9_e4dcc8cf905c88e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e4dcc8cf905c88e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e4dcc8cf905c88e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e4dcc8cf905c88e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e4dcc8cf905c88e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e4dcc8cf905c88e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e4dcc8cf905c88e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e4dcc8cf905c88e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e4dcc8cf905c88e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e4dcc8cf905c88e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e4dcc8cf905c88e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e4dcc8cf905c88e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e4dcc8cf905c88e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e4dcc8cf905c88e9)]
    fn reference_e4dcc8cf905c88e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e4dcc8cf905c88e9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f0a068651aea8602(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F0A068651AEA8602,
        GROUP_NAME,
        "count_rust_0_9a_za_z_f0a068651aea8602"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f0a068651aea8602)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f0a068651aea8602)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f0a068651aea8602)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f0a068651aea8602)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f0a068651aea8602)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f0a068651aea8602)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f0a068651aea8602)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f0a068651aea8602)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f0a068651aea8602)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f0a068651aea8602)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f0a068651aea8602)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f0a068651aea8602)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f0a068651aea8602)]
    fn rust_f0a068651aea8602(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f0a068651aea8602"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f0a068651aea8602(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F0A068651AEA8602,
        GROUP_NAME,
        "count_rust_0_9a_za_z_f0a068651aea8602"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f0a068651aea8602)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f0a068651aea8602)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f0a068651aea8602)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f0a068651aea8602)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f0a068651aea8602)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f0a068651aea8602)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f0a068651aea8602)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f0a068651aea8602)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f0a068651aea8602)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f0a068651aea8602)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f0a068651aea8602)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f0a068651aea8602)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f0a068651aea8602)]
    fn reference_f0a068651aea8602(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f0a068651aea8602"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f507aa7685484e46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F507AA7685484E46,
        GROUP_NAME,
        "count_rust_a_za_z_0_f507aa7685484e46"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f507aa7685484e46)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f507aa7685484e46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f507aa7685484e46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f507aa7685484e46)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f507aa7685484e46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f507aa7685484e46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f507aa7685484e46)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f507aa7685484e46)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f507aa7685484e46)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f507aa7685484e46)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f507aa7685484e46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f507aa7685484e46)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f507aa7685484e46)]
    fn rust_f507aa7685484e46(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f507aa7685484e46"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f507aa7685484e46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F507AA7685484E46,
        GROUP_NAME,
        "count_rust_a_za_z_0_f507aa7685484e46"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f507aa7685484e46)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f507aa7685484e46)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f507aa7685484e46)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f507aa7685484e46)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f507aa7685484e46)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f507aa7685484e46)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f507aa7685484e46)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f507aa7685484e46)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f507aa7685484e46)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f507aa7685484e46)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f507aa7685484e46)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f507aa7685484e46)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f507aa7685484e46)]
    fn reference_f507aa7685484e46(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f507aa7685484e46"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fce5b288c0075735(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FCE5B288C0075735,
        GROUP_NAME,
        "count_rust_a_za_z0_9_fce5b288c0075735"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fce5b288c0075735)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fce5b288c0075735)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fce5b288c0075735)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fce5b288c0075735)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fce5b288c0075735)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fce5b288c0075735)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fce5b288c0075735)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fce5b288c0075735)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fce5b288c0075735)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fce5b288c0075735)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fce5b288c0075735)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fce5b288c0075735)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fce5b288c0075735)]
    fn rust_fce5b288c0075735(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fce5b288c0075735"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fce5b288c0075735(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FCE5B288C0075735,
        GROUP_NAME,
        "count_rust_a_za_z0_9_fce5b288c0075735"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fce5b288c0075735)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fce5b288c0075735)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fce5b288c0075735)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fce5b288c0075735)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fce5b288c0075735)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fce5b288c0075735)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fce5b288c0075735)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fce5b288c0075735)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fce5b288c0075735)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fce5b288c0075735)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fce5b288c0075735)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fce5b288c0075735)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fce5b288c0075735)]
    fn reference_fce5b288c0075735(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fce5b288c0075735"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e8a65b16126736c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E8A65B16126736C8,
        GROUP_NAME,
        "count_rust_a_f0_9_64_e8a65b16126736c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e8a65b16126736c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e8a65b16126736c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e8a65b16126736c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e8a65b16126736c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e8a65b16126736c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e8a65b16126736c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e8a65b16126736c8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e8a65b16126736c8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e8a65b16126736c8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e8a65b16126736c8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e8a65b16126736c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e8a65b16126736c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e8a65b16126736c8)]
    fn rust_e8a65b16126736c8(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e8a65b16126736c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e8a65b16126736c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E8A65B16126736C8,
        GROUP_NAME,
        "count_rust_a_f0_9_64_e8a65b16126736c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e8a65b16126736c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e8a65b16126736c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e8a65b16126736c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e8a65b16126736c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e8a65b16126736c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e8a65b16126736c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e8a65b16126736c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e8a65b16126736c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e8a65b16126736c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e8a65b16126736c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e8a65b16126736c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e8a65b16126736c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e8a65b16126736c8)]
    fn reference_e8a65b16126736c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e8a65b16126736c8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0a7b6ae02ec7d9ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0A7B6AE02EC7D9EC,
        GROUP_NAME,
        "count_rust_a_z_2_a_0a7b6ae02ec7d9ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0a7b6ae02ec7d9ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0a7b6ae02ec7d9ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0a7b6ae02ec7d9ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0a7b6ae02ec7d9ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0a7b6ae02ec7d9ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0a7b6ae02ec7d9ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0a7b6ae02ec7d9ec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0a7b6ae02ec7d9ec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0a7b6ae02ec7d9ec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0a7b6ae02ec7d9ec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0a7b6ae02ec7d9ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0a7b6ae02ec7d9ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0a7b6ae02ec7d9ec)]
    fn rust_0a7b6ae02ec7d9ec(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0a7b6ae02ec7d9ec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0a7b6ae02ec7d9ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0A7B6AE02EC7D9EC,
        GROUP_NAME,
        "count_rust_a_z_2_a_0a7b6ae02ec7d9ec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0a7b6ae02ec7d9ec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0a7b6ae02ec7d9ec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0a7b6ae02ec7d9ec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0a7b6ae02ec7d9ec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0a7b6ae02ec7d9ec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0a7b6ae02ec7d9ec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0a7b6ae02ec7d9ec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0a7b6ae02ec7d9ec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0a7b6ae02ec7d9ec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0a7b6ae02ec7d9ec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0a7b6ae02ec7d9ec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0a7b6ae02ec7d9ec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0a7b6ae02ec7d9ec)]
    fn reference_0a7b6ae02ec7d9ec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0a7b6ae02ec7d9ec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6d5d919c40996b0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6D5D919C40996B0F,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_6d5d919c40996b0f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6d5d919c40996b0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6d5d919c40996b0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6d5d919c40996b0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6d5d919c40996b0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6d5d919c40996b0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6d5d919c40996b0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6d5d919c40996b0f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6d5d919c40996b0f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6d5d919c40996b0f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6d5d919c40996b0f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6d5d919c40996b0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6d5d919c40996b0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6d5d919c40996b0f)]
    fn rust_6d5d919c40996b0f(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6d5d919c40996b0f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6d5d919c40996b0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6D5D919C40996B0F,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_6d5d919c40996b0f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6d5d919c40996b0f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6d5d919c40996b0f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6d5d919c40996b0f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6d5d919c40996b0f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6d5d919c40996b0f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6d5d919c40996b0f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6d5d919c40996b0f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6d5d919c40996b0f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6d5d919c40996b0f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6d5d919c40996b0f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6d5d919c40996b0f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6d5d919c40996b0f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6d5d919c40996b0f)]
    fn reference_6d5d919c40996b0f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6d5d919c40996b0f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_769edd9febd44875(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_769EDD9FEBD44875,
        GROUP_NAME,
        "count_rust_0_9a_f_4_769edd9febd44875"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_769edd9febd44875)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_769edd9febd44875)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_769edd9febd44875)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_769edd9febd44875)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_769edd9febd44875)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_769edd9febd44875)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_769edd9febd44875)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_769edd9febd44875)]
    #[bench::space_run(args = (8usize), setup = setup_rust_769edd9febd44875)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_769edd9febd44875)]
    #[bench::alternating(args = (10usize), setup = setup_rust_769edd9febd44875)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_769edd9febd44875)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_769edd9febd44875)]
    fn rust_769edd9febd44875(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_769edd9febd44875"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_769edd9febd44875(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_769EDD9FEBD44875,
        GROUP_NAME,
        "count_rust_0_9a_f_4_769edd9febd44875"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_769edd9febd44875)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_769edd9febd44875)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_769edd9febd44875)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_769edd9febd44875)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_769edd9febd44875)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_769edd9febd44875)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_769edd9febd44875)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_769edd9febd44875)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_769edd9febd44875)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_769edd9febd44875)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_769edd9febd44875)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_769edd9febd44875)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_769edd9febd44875)]
    fn reference_769edd9febd44875(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_769edd9febd44875"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f7b5f239fb409bbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F7B5F239FB409BBD,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_f7b5f239fb409bbd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f7b5f239fb409bbd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f7b5f239fb409bbd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f7b5f239fb409bbd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f7b5f239fb409bbd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f7b5f239fb409bbd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f7b5f239fb409bbd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f7b5f239fb409bbd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f7b5f239fb409bbd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f7b5f239fb409bbd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f7b5f239fb409bbd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f7b5f239fb409bbd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f7b5f239fb409bbd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f7b5f239fb409bbd)]
    fn rust_f7b5f239fb409bbd(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f7b5f239fb409bbd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7b5f239fb409bbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7B5F239FB409BBD,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_f7b5f239fb409bbd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7b5f239fb409bbd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7b5f239fb409bbd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7b5f239fb409bbd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7b5f239fb409bbd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7b5f239fb409bbd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7b5f239fb409bbd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7b5f239fb409bbd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7b5f239fb409bbd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7b5f239fb409bbd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7b5f239fb409bbd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7b5f239fb409bbd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7b5f239fb409bbd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7b5f239fb409bbd)]
    fn reference_f7b5f239fb409bbd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7b5f239fb409bbd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d333325cbbb6104e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D333325CBBB6104E,
        GROUP_NAME,
        "count_rust_a_f0_9_8_d333325cbbb6104e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d333325cbbb6104e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d333325cbbb6104e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d333325cbbb6104e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d333325cbbb6104e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d333325cbbb6104e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d333325cbbb6104e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d333325cbbb6104e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d333325cbbb6104e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d333325cbbb6104e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d333325cbbb6104e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d333325cbbb6104e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d333325cbbb6104e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d333325cbbb6104e)]
    fn rust_d333325cbbb6104e(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d333325cbbb6104e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d333325cbbb6104e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D333325CBBB6104E,
        GROUP_NAME,
        "count_rust_a_f0_9_8_d333325cbbb6104e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d333325cbbb6104e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d333325cbbb6104e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d333325cbbb6104e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d333325cbbb6104e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d333325cbbb6104e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d333325cbbb6104e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d333325cbbb6104e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d333325cbbb6104e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d333325cbbb6104e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d333325cbbb6104e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d333325cbbb6104e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d333325cbbb6104e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d333325cbbb6104e)]
    fn reference_d333325cbbb6104e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d333325cbbb6104e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2ec3dd631e424166(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2EC3DD631E424166,
        GROUP_NAME,
        "count_rust_a_z0_9_5_2ec3dd631e424166"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2ec3dd631e424166)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2ec3dd631e424166)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2ec3dd631e424166)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2ec3dd631e424166)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2ec3dd631e424166)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2ec3dd631e424166)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2ec3dd631e424166)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2ec3dd631e424166)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2ec3dd631e424166)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2ec3dd631e424166)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2ec3dd631e424166)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2ec3dd631e424166)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2ec3dd631e424166)]
    fn rust_2ec3dd631e424166(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2ec3dd631e424166"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2ec3dd631e424166(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2EC3DD631E424166,
        GROUP_NAME,
        "count_rust_a_z0_9_5_2ec3dd631e424166"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2ec3dd631e424166)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2ec3dd631e424166)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2ec3dd631e424166)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2ec3dd631e424166)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2ec3dd631e424166)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2ec3dd631e424166)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2ec3dd631e424166)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2ec3dd631e424166)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2ec3dd631e424166)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2ec3dd631e424166)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2ec3dd631e424166)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2ec3dd631e424166)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2ec3dd631e424166)]
    fn reference_2ec3dd631e424166(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2ec3dd631e424166"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7648dfacdc79ae63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7648DFACDC79AE63,
        GROUP_NAME,
        "count_rust_0_4_64_7648dfacdc79ae63"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7648dfacdc79ae63)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7648dfacdc79ae63)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7648dfacdc79ae63)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7648dfacdc79ae63)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7648dfacdc79ae63)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7648dfacdc79ae63)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7648dfacdc79ae63)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7648dfacdc79ae63)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7648dfacdc79ae63)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7648dfacdc79ae63)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7648dfacdc79ae63)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7648dfacdc79ae63)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7648dfacdc79ae63)]
    fn rust_7648dfacdc79ae63(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7648dfacdc79ae63"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7648dfacdc79ae63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7648DFACDC79AE63,
        GROUP_NAME,
        "count_rust_0_4_64_7648dfacdc79ae63"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7648dfacdc79ae63)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7648dfacdc79ae63)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7648dfacdc79ae63)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7648dfacdc79ae63)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7648dfacdc79ae63)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7648dfacdc79ae63)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7648dfacdc79ae63)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7648dfacdc79ae63)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7648dfacdc79ae63)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7648dfacdc79ae63)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7648dfacdc79ae63)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7648dfacdc79ae63)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7648dfacdc79ae63)]
    fn reference_7648dfacdc79ae63(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7648dfacdc79ae63"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_588b3c36b3e3db57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_588B3C36B3E3DB57,
        GROUP_NAME,
        "count_rust_0_9a_za_z_588b3c36b3e3db57"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_588b3c36b3e3db57)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_588b3c36b3e3db57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_588b3c36b3e3db57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_588b3c36b3e3db57)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_588b3c36b3e3db57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_588b3c36b3e3db57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_588b3c36b3e3db57)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_588b3c36b3e3db57)]
    #[bench::space_run(args = (8usize), setup = setup_rust_588b3c36b3e3db57)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_588b3c36b3e3db57)]
    #[bench::alternating(args = (10usize), setup = setup_rust_588b3c36b3e3db57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_588b3c36b3e3db57)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_588b3c36b3e3db57)]
    fn rust_588b3c36b3e3db57(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_588b3c36b3e3db57"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_588b3c36b3e3db57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_588B3C36B3E3DB57,
        GROUP_NAME,
        "count_rust_0_9a_za_z_588b3c36b3e3db57"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_588b3c36b3e3db57)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_588b3c36b3e3db57)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_588b3c36b3e3db57)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_588b3c36b3e3db57)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_588b3c36b3e3db57)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_588b3c36b3e3db57)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_588b3c36b3e3db57)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_588b3c36b3e3db57)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_588b3c36b3e3db57)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_588b3c36b3e3db57)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_588b3c36b3e3db57)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_588b3c36b3e3db57)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_588b3c36b3e3db57)]
    fn reference_588b3c36b3e3db57(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_588b3c36b3e3db57"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_853e8ddc780a74b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_853E8DDC780A74B4,
        GROUP_NAME,
        "count_rust_a_za_z0_9_853e8ddc780a74b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_853e8ddc780a74b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_853e8ddc780a74b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_853e8ddc780a74b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_853e8ddc780a74b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_853e8ddc780a74b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_853e8ddc780a74b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_853e8ddc780a74b4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_853e8ddc780a74b4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_853e8ddc780a74b4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_853e8ddc780a74b4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_853e8ddc780a74b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_853e8ddc780a74b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_853e8ddc780a74b4)]
    fn rust_853e8ddc780a74b4(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_853e8ddc780a74b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_853e8ddc780a74b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_853E8DDC780A74B4,
        GROUP_NAME,
        "count_rust_a_za_z0_9_853e8ddc780a74b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_853e8ddc780a74b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_853e8ddc780a74b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_853e8ddc780a74b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_853e8ddc780a74b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_853e8ddc780a74b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_853e8ddc780a74b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_853e8ddc780a74b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_853e8ddc780a74b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_853e8ddc780a74b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_853e8ddc780a74b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_853e8ddc780a74b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_853e8ddc780a74b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_853e8ddc780a74b4)]
    fn reference_853e8ddc780a74b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_853e8ddc780a74b4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_95ddcd6fd4fed3ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_95DDCD6FD4FED3AB,
        GROUP_NAME,
        "count_rust_sha256_a_f0_9_95ddcd6fd4fed3ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_95ddcd6fd4fed3ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_95ddcd6fd4fed3ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_95ddcd6fd4fed3ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_95ddcd6fd4fed3ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_95ddcd6fd4fed3ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_95ddcd6fd4fed3ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_95ddcd6fd4fed3ab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_95ddcd6fd4fed3ab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_95ddcd6fd4fed3ab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_95ddcd6fd4fed3ab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_95ddcd6fd4fed3ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_95ddcd6fd4fed3ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_95ddcd6fd4fed3ab)]
    fn rust_95ddcd6fd4fed3ab(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_95ddcd6fd4fed3ab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_95ddcd6fd4fed3ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_95DDCD6FD4FED3AB,
        GROUP_NAME,
        "count_rust_sha256_a_f0_9_95ddcd6fd4fed3ab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_95ddcd6fd4fed3ab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_95ddcd6fd4fed3ab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_95ddcd6fd4fed3ab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_95ddcd6fd4fed3ab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_95ddcd6fd4fed3ab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_95ddcd6fd4fed3ab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_95ddcd6fd4fed3ab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_95ddcd6fd4fed3ab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_95ddcd6fd4fed3ab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_95ddcd6fd4fed3ab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_95ddcd6fd4fed3ab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_95ddcd6fd4fed3ab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_95ddcd6fd4fed3ab)]
    fn reference_95ddcd6fd4fed3ab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_95ddcd6fd4fed3ab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f3d2d3bdd5a515d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F3D2D3BDD5A515D1, GROUP_NAME, "count_rust_word_f3d2d3bdd5a515d1")]
    #[bench::empty(args = (0usize), setup = setup_rust_f3d2d3bdd5a515d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f3d2d3bdd5a515d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f3d2d3bdd5a515d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f3d2d3bdd5a515d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f3d2d3bdd5a515d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f3d2d3bdd5a515d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f3d2d3bdd5a515d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f3d2d3bdd5a515d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f3d2d3bdd5a515d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f3d2d3bdd5a515d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f3d2d3bdd5a515d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f3d2d3bdd5a515d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f3d2d3bdd5a515d1)]
    fn rust_f3d2d3bdd5a515d1(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f3d2d3bdd5a515d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f3d2d3bdd5a515d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F3D2D3BDD5A515D1,
        GROUP_NAME,
        "count_rust_word_f3d2d3bdd5a515d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f3d2d3bdd5a515d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f3d2d3bdd5a515d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f3d2d3bdd5a515d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f3d2d3bdd5a515d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f3d2d3bdd5a515d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f3d2d3bdd5a515d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f3d2d3bdd5a515d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f3d2d3bdd5a515d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f3d2d3bdd5a515d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f3d2d3bdd5a515d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f3d2d3bdd5a515d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f3d2d3bdd5a515d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f3d2d3bdd5a515d1)]
    fn reference_f3d2d3bdd5a515d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f3d2d3bdd5a515d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_091cdf46eea12662(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_091CDF46EEA12662,
        GROUP_NAME,
        "count_rust_i_enode_0_9a_091cdf46eea12662"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_091cdf46eea12662)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_091cdf46eea12662)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_091cdf46eea12662)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_091cdf46eea12662)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_091cdf46eea12662)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_091cdf46eea12662)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_091cdf46eea12662)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_091cdf46eea12662)]
    #[bench::space_run(args = (8usize), setup = setup_rust_091cdf46eea12662)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_091cdf46eea12662)]
    #[bench::alternating(args = (10usize), setup = setup_rust_091cdf46eea12662)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_091cdf46eea12662)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_091cdf46eea12662)]
    fn rust_091cdf46eea12662(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_091cdf46eea12662"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_091cdf46eea12662(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_091CDF46EEA12662,
        GROUP_NAME,
        "count_rust_i_enode_0_9a_091cdf46eea12662"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_091cdf46eea12662)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_091cdf46eea12662)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_091cdf46eea12662)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_091cdf46eea12662)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_091cdf46eea12662)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_091cdf46eea12662)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_091cdf46eea12662)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_091cdf46eea12662)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_091cdf46eea12662)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_091cdf46eea12662)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_091cdf46eea12662)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_091cdf46eea12662)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_091cdf46eea12662)]
    fn reference_091cdf46eea12662(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_091cdf46eea12662"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ebf7193d1b8f9fb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EBF7193D1B8F9FB5, GROUP_NAME, "count_rust_av_ebf7193d1b8f9fb5")]
    #[bench::empty(args = (0usize), setup = setup_rust_ebf7193d1b8f9fb5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ebf7193d1b8f9fb5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ebf7193d1b8f9fb5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ebf7193d1b8f9fb5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ebf7193d1b8f9fb5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ebf7193d1b8f9fb5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ebf7193d1b8f9fb5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ebf7193d1b8f9fb5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ebf7193d1b8f9fb5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ebf7193d1b8f9fb5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ebf7193d1b8f9fb5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ebf7193d1b8f9fb5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ebf7193d1b8f9fb5)]
    fn rust_ebf7193d1b8f9fb5(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ebf7193d1b8f9fb5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ebf7193d1b8f9fb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EBF7193D1B8F9FB5,
        GROUP_NAME,
        "count_rust_av_ebf7193d1b8f9fb5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ebf7193d1b8f9fb5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ebf7193d1b8f9fb5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ebf7193d1b8f9fb5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ebf7193d1b8f9fb5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ebf7193d1b8f9fb5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ebf7193d1b8f9fb5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ebf7193d1b8f9fb5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ebf7193d1b8f9fb5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ebf7193d1b8f9fb5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ebf7193d1b8f9fb5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ebf7193d1b8f9fb5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ebf7193d1b8f9fb5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ebf7193d1b8f9fb5)]
    fn reference_ebf7193d1b8f9fb5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ebf7193d1b8f9fb5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2300cea84f1b6484(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2300CEA84F1B6484,
        GROUP_NAME,
        "count_rust_a_za_z0_9_2300cea84f1b6484"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2300cea84f1b6484)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2300cea84f1b6484)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2300cea84f1b6484)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2300cea84f1b6484)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2300cea84f1b6484)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2300cea84f1b6484)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2300cea84f1b6484)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2300cea84f1b6484)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2300cea84f1b6484)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2300cea84f1b6484)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2300cea84f1b6484)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2300cea84f1b6484)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2300cea84f1b6484)]
    fn rust_2300cea84f1b6484(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2300cea84f1b6484"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2300cea84f1b6484(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2300CEA84F1B6484,
        GROUP_NAME,
        "count_rust_a_za_z0_9_2300cea84f1b6484"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2300cea84f1b6484)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2300cea84f1b6484)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2300cea84f1b6484)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2300cea84f1b6484)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2300cea84f1b6484)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2300cea84f1b6484)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2300cea84f1b6484)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2300cea84f1b6484)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2300cea84f1b6484)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2300cea84f1b6484)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2300cea84f1b6484)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2300cea84f1b6484)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2300cea84f1b6484)]
    fn reference_2300cea84f1b6484(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2300cea84f1b6484"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_554963447a3add67(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_554963447A3ADD67, GROUP_NAME, "count_rust_v_1_554963447a3add67")]
    #[bench::empty(args = (0usize), setup = setup_rust_554963447a3add67)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_554963447a3add67)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_554963447a3add67)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_554963447a3add67)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_554963447a3add67)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_554963447a3add67)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_554963447a3add67)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_554963447a3add67)]
    #[bench::space_run(args = (8usize), setup = setup_rust_554963447a3add67)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_554963447a3add67)]
    #[bench::alternating(args = (10usize), setup = setup_rust_554963447a3add67)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_554963447a3add67)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_554963447a3add67)]
    fn rust_554963447a3add67(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_554963447a3add67"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_554963447a3add67(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_554963447A3ADD67,
        GROUP_NAME,
        "count_rust_v_1_554963447a3add67"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_554963447a3add67)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_554963447a3add67)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_554963447a3add67)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_554963447a3add67)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_554963447a3add67)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_554963447a3add67)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_554963447a3add67)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_554963447a3add67)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_554963447a3add67)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_554963447a3add67)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_554963447a3add67)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_554963447a3add67)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_554963447a3add67)]
    fn reference_554963447a3add67(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_554963447a3add67"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2fa4f095d0984f13(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2FA4F095D0984F13,
        GROUP_NAME,
        "count_rust_plugins_2fa4f095d0984f13"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2fa4f095d0984f13)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2fa4f095d0984f13)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2fa4f095d0984f13)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2fa4f095d0984f13)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2fa4f095d0984f13)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2fa4f095d0984f13)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2fa4f095d0984f13)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2fa4f095d0984f13)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2fa4f095d0984f13)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2fa4f095d0984f13)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2fa4f095d0984f13)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2fa4f095d0984f13)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2fa4f095d0984f13)]
    fn rust_2fa4f095d0984f13(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2fa4f095d0984f13"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2fa4f095d0984f13(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2FA4F095D0984F13,
        GROUP_NAME,
        "count_rust_plugins_2fa4f095d0984f13"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2fa4f095d0984f13)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2fa4f095d0984f13)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2fa4f095d0984f13)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2fa4f095d0984f13)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2fa4f095d0984f13)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2fa4f095d0984f13)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2fa4f095d0984f13)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2fa4f095d0984f13)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2fa4f095d0984f13)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2fa4f095d0984f13)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2fa4f095d0984f13)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2fa4f095d0984f13)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2fa4f095d0984f13)]
    fn reference_2fa4f095d0984f13(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2fa4f095d0984f13"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c00e59a983c3ecee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C00E59A983C3ECEE,
        GROUP_NAME,
        "count_rust_dashboards_c00e59a983c3ecee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c00e59a983c3ecee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c00e59a983c3ecee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c00e59a983c3ecee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c00e59a983c3ecee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c00e59a983c3ecee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c00e59a983c3ecee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c00e59a983c3ecee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c00e59a983c3ecee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c00e59a983c3ecee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c00e59a983c3ecee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c00e59a983c3ecee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c00e59a983c3ecee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c00e59a983c3ecee)]
    fn rust_c00e59a983c3ecee(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c00e59a983c3ecee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c00e59a983c3ecee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C00E59A983C3ECEE,
        GROUP_NAME,
        "count_rust_dashboards_c00e59a983c3ecee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c00e59a983c3ecee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c00e59a983c3ecee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c00e59a983c3ecee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c00e59a983c3ecee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c00e59a983c3ecee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c00e59a983c3ecee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c00e59a983c3ecee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c00e59a983c3ecee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c00e59a983c3ecee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c00e59a983c3ecee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c00e59a983c3ecee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c00e59a983c3ecee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c00e59a983c3ecee)]
    fn reference_c00e59a983c3ecee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c00e59a983c3ecee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_797112fb2cf4f528(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_797112FB2CF4F528,
        GROUP_NAME,
        "count_rust_ta_a_za_z0_797112fb2cf4f528"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_797112fb2cf4f528)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_797112fb2cf4f528)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_797112fb2cf4f528)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_797112fb2cf4f528)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_797112fb2cf4f528)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_797112fb2cf4f528)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_797112fb2cf4f528)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_797112fb2cf4f528)]
    #[bench::space_run(args = (8usize), setup = setup_rust_797112fb2cf4f528)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_797112fb2cf4f528)]
    #[bench::alternating(args = (10usize), setup = setup_rust_797112fb2cf4f528)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_797112fb2cf4f528)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_797112fb2cf4f528)]
    fn rust_797112fb2cf4f528(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_797112fb2cf4f528"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_797112fb2cf4f528(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_797112FB2CF4F528,
        GROUP_NAME,
        "count_rust_ta_a_za_z0_797112fb2cf4f528"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_797112fb2cf4f528)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_797112fb2cf4f528)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_797112fb2cf4f528)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_797112fb2cf4f528)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_797112fb2cf4f528)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_797112fb2cf4f528)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_797112fb2cf4f528)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_797112fb2cf4f528)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_797112fb2cf4f528)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_797112fb2cf4f528)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_797112fb2cf4f528)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_797112fb2cf4f528)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_797112fb2cf4f528)]
    fn reference_797112fb2cf4f528(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_797112fb2cf4f528"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_da30f607ba44bcee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DA30F607BA44BCEE,
        GROUP_NAME,
        "count_rust_gpg_signature_made_a_da30f607ba44bcee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_da30f607ba44bcee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_da30f607ba44bcee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_da30f607ba44bcee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_da30f607ba44bcee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_da30f607ba44bcee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_da30f607ba44bcee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_da30f607ba44bcee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_da30f607ba44bcee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_da30f607ba44bcee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_da30f607ba44bcee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_da30f607ba44bcee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_da30f607ba44bcee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_da30f607ba44bcee)]
    fn rust_da30f607ba44bcee(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_da30f607ba44bcee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_da30f607ba44bcee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DA30F607BA44BCEE,
        GROUP_NAME,
        "count_rust_gpg_signature_made_a_da30f607ba44bcee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_da30f607ba44bcee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_da30f607ba44bcee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_da30f607ba44bcee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_da30f607ba44bcee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_da30f607ba44bcee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_da30f607ba44bcee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_da30f607ba44bcee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_da30f607ba44bcee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_da30f607ba44bcee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_da30f607ba44bcee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_da30f607ba44bcee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_da30f607ba44bcee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_da30f607ba44bcee)]
    fn reference_da30f607ba44bcee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_da30f607ba44bcee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0d21fdb564bd5112(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0D21FDB564BD5112,
        GROUP_NAME,
        "count_rust_a_za_z0_9_0d21fdb564bd5112"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0d21fdb564bd5112)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0d21fdb564bd5112)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0d21fdb564bd5112)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0d21fdb564bd5112)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0d21fdb564bd5112)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0d21fdb564bd5112)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0d21fdb564bd5112)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0d21fdb564bd5112)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0d21fdb564bd5112)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0d21fdb564bd5112)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0d21fdb564bd5112)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0d21fdb564bd5112)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0d21fdb564bd5112)]
    fn rust_0d21fdb564bd5112(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0d21fdb564bd5112"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0d21fdb564bd5112(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0D21FDB564BD5112,
        GROUP_NAME,
        "count_rust_a_za_z0_9_0d21fdb564bd5112"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0d21fdb564bd5112)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0d21fdb564bd5112)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0d21fdb564bd5112)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0d21fdb564bd5112)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0d21fdb564bd5112)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0d21fdb564bd5112)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0d21fdb564bd5112)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0d21fdb564bd5112)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0d21fdb564bd5112)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0d21fdb564bd5112)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0d21fdb564bd5112)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0d21fdb564bd5112)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0d21fdb564bd5112)]
    fn reference_0d21fdb564bd5112(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0d21fdb564bd5112"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_827c8e68f04e458f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_827C8E68F04E458F, GROUP_NAME, "count_rust_c_0_9_827c8e68f04e458f")]
    #[bench::empty(args = (0usize), setup = setup_rust_827c8e68f04e458f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_827c8e68f04e458f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_827c8e68f04e458f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_827c8e68f04e458f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_827c8e68f04e458f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_827c8e68f04e458f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_827c8e68f04e458f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_827c8e68f04e458f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_827c8e68f04e458f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_827c8e68f04e458f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_827c8e68f04e458f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_827c8e68f04e458f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_827c8e68f04e458f)]
    fn rust_827c8e68f04e458f(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_827c8e68f04e458f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_827c8e68f04e458f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_827C8E68F04E458F,
        GROUP_NAME,
        "count_rust_c_0_9_827c8e68f04e458f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_827c8e68f04e458f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_827c8e68f04e458f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_827c8e68f04e458f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_827c8e68f04e458f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_827c8e68f04e458f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_827c8e68f04e458f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_827c8e68f04e458f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_827c8e68f04e458f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_827c8e68f04e458f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_827c8e68f04e458f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_827c8e68f04e458f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_827c8e68f04e458f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_827c8e68f04e458f)]
    fn reference_827c8e68f04e458f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_827c8e68f04e458f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9ee2c6720df825b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9EE2C6720DF825B2,
        GROUP_NAME,
        "count_rust_cha_0_9_9ee2c6720df825b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9ee2c6720df825b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9ee2c6720df825b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9ee2c6720df825b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9ee2c6720df825b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9ee2c6720df825b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9ee2c6720df825b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9ee2c6720df825b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9ee2c6720df825b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9ee2c6720df825b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9ee2c6720df825b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9ee2c6720df825b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9ee2c6720df825b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9ee2c6720df825b2)]
    fn rust_9ee2c6720df825b2(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9ee2c6720df825b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9ee2c6720df825b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9EE2C6720DF825B2,
        GROUP_NAME,
        "count_rust_cha_0_9_9ee2c6720df825b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9ee2c6720df825b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9ee2c6720df825b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9ee2c6720df825b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9ee2c6720df825b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9ee2c6720df825b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9ee2c6720df825b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9ee2c6720df825b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9ee2c6720df825b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9ee2c6720df825b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9ee2c6720df825b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9ee2c6720df825b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9ee2c6720df825b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9ee2c6720df825b2)]
    fn reference_9ee2c6720df825b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9ee2c6720df825b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc371869894ac0fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC371869894AC0FA,
        GROUP_NAME,
        "count_rust_volume_0_1_0_cc371869894ac0fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc371869894ac0fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc371869894ac0fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc371869894ac0fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc371869894ac0fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc371869894ac0fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc371869894ac0fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc371869894ac0fa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc371869894ac0fa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc371869894ac0fa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc371869894ac0fa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc371869894ac0fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc371869894ac0fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc371869894ac0fa)]
    fn rust_cc371869894ac0fa(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc371869894ac0fa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc371869894ac0fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC371869894AC0FA,
        GROUP_NAME,
        "count_rust_volume_0_1_0_cc371869894ac0fa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc371869894ac0fa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc371869894ac0fa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc371869894ac0fa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc371869894ac0fa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc371869894ac0fa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc371869894ac0fa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc371869894ac0fa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc371869894ac0fa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc371869894ac0fa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc371869894ac0fa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc371869894ac0fa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc371869894ac0fa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc371869894ac0fa)]
    fn reference_cc371869894ac0fa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc371869894ac0fa"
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
                criterion::BenchmarkId::new(RUST_9845543A00F7B04F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9845543a00f7b04f(regime);
                    bencher.iter(|| rust_9845543a00f7b04f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9845543A00F7B04F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9845543a00f7b04f(regime);
                    bencher.iter(|| reference_9845543a00f7b04f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D1E378C95D70BA8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d1e378c95d70ba8b(regime);
                    bencher.iter(|| rust_d1e378c95d70ba8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D1E378C95D70BA8B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d1e378c95d70ba8b(regime);
                    bencher.iter(|| reference_d1e378c95d70ba8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D51A8B8C933CB4FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d51a8b8c933cb4fb(regime);
                    bencher.iter(|| rust_d51a8b8c933cb4fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D51A8B8C933CB4FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d51a8b8c933cb4fb(regime);
                    bencher.iter(|| reference_d51a8b8c933cb4fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E3D9E6AE3A2DED01.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e3d9e6ae3a2ded01(regime);
                    bencher.iter(|| rust_e3d9e6ae3a2ded01(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E3D9E6AE3A2DED01.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e3d9e6ae3a2ded01(regime);
                    bencher.iter(|| reference_e3d9e6ae3a2ded01(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E4DCC8CF905C88E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e4dcc8cf905c88e9(regime);
                    bencher.iter(|| rust_e4dcc8cf905c88e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E4DCC8CF905C88E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e4dcc8cf905c88e9(regime);
                    bencher.iter(|| reference_e4dcc8cf905c88e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F0A068651AEA8602.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f0a068651aea8602(regime);
                    bencher.iter(|| rust_f0a068651aea8602(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F0A068651AEA8602.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f0a068651aea8602(regime);
                    bencher.iter(|| reference_f0a068651aea8602(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F507AA7685484E46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f507aa7685484e46(regime);
                    bencher.iter(|| rust_f507aa7685484e46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F507AA7685484E46.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f507aa7685484e46(regime);
                    bencher.iter(|| reference_f507aa7685484e46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FCE5B288C0075735.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fce5b288c0075735(regime);
                    bencher.iter(|| rust_fce5b288c0075735(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FCE5B288C0075735.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fce5b288c0075735(regime);
                    bencher.iter(|| reference_fce5b288c0075735(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E8A65B16126736C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e8a65b16126736c8(regime);
                    bencher.iter(|| rust_e8a65b16126736c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E8A65B16126736C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e8a65b16126736c8(regime);
                    bencher.iter(|| reference_e8a65b16126736c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0A7B6AE02EC7D9EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0a7b6ae02ec7d9ec(regime);
                    bencher.iter(|| rust_0a7b6ae02ec7d9ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0A7B6AE02EC7D9EC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0a7b6ae02ec7d9ec(regime);
                    bencher.iter(|| reference_0a7b6ae02ec7d9ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6D5D919C40996B0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6d5d919c40996b0f(regime);
                    bencher.iter(|| rust_6d5d919c40996b0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6D5D919C40996B0F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6d5d919c40996b0f(regime);
                    bencher.iter(|| reference_6d5d919c40996b0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_769EDD9FEBD44875.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_769edd9febd44875(regime);
                    bencher.iter(|| rust_769edd9febd44875(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_769EDD9FEBD44875.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_769edd9febd44875(regime);
                    bencher.iter(|| reference_769edd9febd44875(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F7B5F239FB409BBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f7b5f239fb409bbd(regime);
                    bencher.iter(|| rust_f7b5f239fb409bbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7B5F239FB409BBD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7b5f239fb409bbd(regime);
                    bencher.iter(|| reference_f7b5f239fb409bbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D333325CBBB6104E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d333325cbbb6104e(regime);
                    bencher.iter(|| rust_d333325cbbb6104e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D333325CBBB6104E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d333325cbbb6104e(regime);
                    bencher.iter(|| reference_d333325cbbb6104e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2EC3DD631E424166.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2ec3dd631e424166(regime);
                    bencher.iter(|| rust_2ec3dd631e424166(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2EC3DD631E424166.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2ec3dd631e424166(regime);
                    bencher.iter(|| reference_2ec3dd631e424166(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7648DFACDC79AE63.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7648dfacdc79ae63(regime);
                    bencher.iter(|| rust_7648dfacdc79ae63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7648DFACDC79AE63.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7648dfacdc79ae63(regime);
                    bencher.iter(|| reference_7648dfacdc79ae63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_588B3C36B3E3DB57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_588b3c36b3e3db57(regime);
                    bencher.iter(|| rust_588b3c36b3e3db57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_588B3C36B3E3DB57.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_588b3c36b3e3db57(regime);
                    bencher.iter(|| reference_588b3c36b3e3db57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_853E8DDC780A74B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_853e8ddc780a74b4(regime);
                    bencher.iter(|| rust_853e8ddc780a74b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_853E8DDC780A74B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_853e8ddc780a74b4(regime);
                    bencher.iter(|| reference_853e8ddc780a74b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_95DDCD6FD4FED3AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_95ddcd6fd4fed3ab(regime);
                    bencher.iter(|| rust_95ddcd6fd4fed3ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_95DDCD6FD4FED3AB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_95ddcd6fd4fed3ab(regime);
                    bencher.iter(|| reference_95ddcd6fd4fed3ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F3D2D3BDD5A515D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f3d2d3bdd5a515d1(regime);
                    bencher.iter(|| rust_f3d2d3bdd5a515d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F3D2D3BDD5A515D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f3d2d3bdd5a515d1(regime);
                    bencher.iter(|| reference_f3d2d3bdd5a515d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_091CDF46EEA12662.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_091cdf46eea12662(regime);
                    bencher.iter(|| rust_091cdf46eea12662(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_091CDF46EEA12662.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_091cdf46eea12662(regime);
                    bencher.iter(|| reference_091cdf46eea12662(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EBF7193D1B8F9FB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ebf7193d1b8f9fb5(regime);
                    bencher.iter(|| rust_ebf7193d1b8f9fb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EBF7193D1B8F9FB5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ebf7193d1b8f9fb5(regime);
                    bencher.iter(|| reference_ebf7193d1b8f9fb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2300CEA84F1B6484.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2300cea84f1b6484(regime);
                    bencher.iter(|| rust_2300cea84f1b6484(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2300CEA84F1B6484.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2300cea84f1b6484(regime);
                    bencher.iter(|| reference_2300cea84f1b6484(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_554963447A3ADD67.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_554963447a3add67(regime);
                    bencher.iter(|| rust_554963447a3add67(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_554963447A3ADD67.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_554963447a3add67(regime);
                    bencher.iter(|| reference_554963447a3add67(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2FA4F095D0984F13.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2fa4f095d0984f13(regime);
                    bencher.iter(|| rust_2fa4f095d0984f13(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2FA4F095D0984F13.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2fa4f095d0984f13(regime);
                    bencher.iter(|| reference_2fa4f095d0984f13(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C00E59A983C3ECEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c00e59a983c3ecee(regime);
                    bencher.iter(|| rust_c00e59a983c3ecee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C00E59A983C3ECEE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c00e59a983c3ecee(regime);
                    bencher.iter(|| reference_c00e59a983c3ecee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_797112FB2CF4F528.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_797112fb2cf4f528(regime);
                    bencher.iter(|| rust_797112fb2cf4f528(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_797112FB2CF4F528.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_797112fb2cf4f528(regime);
                    bencher.iter(|| reference_797112fb2cf4f528(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DA30F607BA44BCEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_da30f607ba44bcee(regime);
                    bencher.iter(|| rust_da30f607ba44bcee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DA30F607BA44BCEE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_da30f607ba44bcee(regime);
                    bencher.iter(|| reference_da30f607ba44bcee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0D21FDB564BD5112.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0d21fdb564bd5112(regime);
                    bencher.iter(|| rust_0d21fdb564bd5112(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0D21FDB564BD5112.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0d21fdb564bd5112(regime);
                    bencher.iter(|| reference_0d21fdb564bd5112(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_827C8E68F04E458F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_827c8e68f04e458f(regime);
                    bencher.iter(|| rust_827c8e68f04e458f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_827C8E68F04E458F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_827c8e68f04e458f(regime);
                    bencher.iter(|| reference_827c8e68f04e458f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9EE2C6720DF825B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9ee2c6720df825b2(regime);
                    bencher.iter(|| rust_9ee2c6720df825b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9EE2C6720DF825B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9ee2c6720df825b2(regime);
                    bencher.iter(|| reference_9ee2c6720df825b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC371869894AC0FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc371869894ac0fa(regime);
                    bencher.iter(|| rust_cc371869894ac0fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC371869894AC0FA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc371869894ac0fa(regime);
                    bencher.iter(|| reference_cc371869894ac0fa(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_9845543A00F7B04F , REFERENCE_9845543A00F7B04F , RUST_D1E378C95D70BA8B , REFERENCE_D1E378C95D70BA8B , RUST_D51A8B8C933CB4FB , REFERENCE_D51A8B8C933CB4FB , RUST_E3D9E6AE3A2DED01 , REFERENCE_E3D9E6AE3A2DED01 , RUST_E4DCC8CF905C88E9 , REFERENCE_E4DCC8CF905C88E9 , RUST_F0A068651AEA8602 , REFERENCE_F0A068651AEA8602 , RUST_F507AA7685484E46 , REFERENCE_F507AA7685484E46 , RUST_FCE5B288C0075735 , REFERENCE_FCE5B288C0075735 , RUST_E8A65B16126736C8 , REFERENCE_E8A65B16126736C8 , RUST_0A7B6AE02EC7D9EC , REFERENCE_0A7B6AE02EC7D9EC , RUST_6D5D919C40996B0F , REFERENCE_6D5D919C40996B0F , RUST_769EDD9FEBD44875 , REFERENCE_769EDD9FEBD44875 , RUST_F7B5F239FB409BBD , REFERENCE_F7B5F239FB409BBD , RUST_D333325CBBB6104E , REFERENCE_D333325CBBB6104E , RUST_2EC3DD631E424166 , REFERENCE_2EC3DD631E424166 , RUST_7648DFACDC79AE63 , REFERENCE_7648DFACDC79AE63 , RUST_588B3C36B3E3DB57 , REFERENCE_588B3C36B3E3DB57 , RUST_853E8DDC780A74B4 , REFERENCE_853E8DDC780A74B4 , RUST_95DDCD6FD4FED3AB , REFERENCE_95DDCD6FD4FED3AB , RUST_F3D2D3BDD5A515D1 , REFERENCE_F3D2D3BDD5A515D1 , RUST_091CDF46EEA12662 , REFERENCE_091CDF46EEA12662 , RUST_EBF7193D1B8F9FB5 , REFERENCE_EBF7193D1B8F9FB5 , RUST_2300CEA84F1B6484 , REFERENCE_2300CEA84F1B6484 , RUST_554963447A3ADD67 , REFERENCE_554963447A3ADD67 , RUST_2FA4F095D0984F13 , REFERENCE_2FA4F095D0984F13 , RUST_C00E59A983C3ECEE , REFERENCE_C00E59A983C3ECEE , RUST_797112FB2CF4F528 , REFERENCE_797112FB2CF4F528 , RUST_DA30F607BA44BCEE , REFERENCE_DA30F607BA44BCEE , RUST_0D21FDB564BD5112 , REFERENCE_0D21FDB564BD5112 , RUST_827C8E68F04E458F , REFERENCE_827C8E68F04E458F , RUST_9EE2C6720DF825B2 , REFERENCE_9EE2C6720DF825B2 , RUST_CC371869894AC0FA , REFERENCE_CC371869894AC0FA] , } , } ,);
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
