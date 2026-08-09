//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_unicode_anchored_010";
regexity::regex!(Native0, "^From\\s(\\w+)\\s", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^From\\s(\\w+)\\s", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^eui.[[:alnum:]]{16}$", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^eui.[[:alnum:]]{16}$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^naa.[[:alnum:]]{32}$", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^naa.[[:alnum:]]{32}$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^portainer.e?db$", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^portainer.e?db$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^›\\s+\\d+\\.\\s+\\S.*$", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^›\\s+\\d+\\.\\s+\\S.*$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "(?m)^(#line\\s+\\d+\\s+\")[^\"]*[/\\\\]([^\"]*\")",
    dialect = Go
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "(?m)^(#line\\s+\\d+\\s+\")[^\"]*[/\\\\]([^\"]*\")",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(?ms)^(.+)\\=(.*)$", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(?ms)^(.+)\\=(.*)$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(?m)^(\\s*)\"y\":", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(?m)^(\\s*)\"y\":", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(?m)^\\s+why the lane refused\\s+", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(?m)^\\s+why the lane refused\\s+", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(?m)^\\s+why it was restricted\\s+unmatched\\s+(\\d+)\\s*$",
    dialect = Go
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "(?m)^\\s+why it was restricted\\s+unmatched\\s+(\\d+)\\s*$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "(?m)^\\s+\\{ label: '[^']*', windowSeconds: ",
    dialect = Go
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "(?m)^\\s+\\{ label: '[^']*', windowSeconds: ",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "(?m)^\\s+\\{ label: '[^']*', stepSeconds: ",
    dialect = Go
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "(?m)^\\s+\\{ label: '[^']*', stepSeconds: ",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "(?m)^\\S+\\(.*\\)$\\r?\\n^\\t\\S+:\\d+.*$\\r?\\n",
    dialect = Go
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "(?m)^\\S+\\(.*\\)$\\r?\\n^\\t\\S+:\\d+.*$\\r?\\n",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "(?m)^-{3,}\\s*$", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "(?m)^-{3,}\\s*$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(?m)^[0-9a-fA-F]{7,40}\\x00.*?\\x00[\\S\\s]*?\\x00$",
    dialect = Go
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(?m)^[0-9a-fA-F]{7,40}\\x00.*?\\x00[\\S\\s]*?\\x00$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "(?m)^ {4}[a-z0-9_.-]+: +\\S+$", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "(?m)^ {4}[a-z0-9_.-]+: +\\S+$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "(?m)^ {2}Since: +\\S+.*$", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "(?m)^ {2}Since: +\\S+.*$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "(?m)^ {2}Description: +\\S+.*$", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "(?m)^ {2}Description: +\\S+.*$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "(?m)^ {2}Level: +\\S+.*$", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "(?m)^ {2}Level: +\\S+.*$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "(?m)^ {2}Reference: +\\S+.*$", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "(?m)^ {2}Reference: +\\S+.*$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "(?m)^ {2}Impact: +\\S+.*$", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "(?m)^ {2}Impact: +\\S+.*$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "(?im)^\\s*", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "(?im)^\\s*", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "(?im)^\\s*topics\\s*=\\s*\\((.+)\\)",
    dialect = Go
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "(?im)^\\s*topics\\s*=\\s*\\((.+)\\)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "(?im)^\\s*GO\\s*$", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "(?im)^\\s*GO\\s*$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "(?m)^\\s*--- FAIL: (Test.*?) \\(", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "(?m)^\\s*--- FAIL: (Test.*?) \\(", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "(?m)^\\s*\\[([^\\]]+)\\]\\s*$", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "(?m)^\\s*\\[([^\\]]+)\\]\\s*$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "(?m)^\\s*Next tag:\\s*\\d+\\s*$", dialect = Go);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "(?m)^\\s*Next tag:\\s*\\d+\\s*$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "(?m)^\\s*<!--\\s*doclint-skip-file:\\s*([^\\n]+?)\\s*-->",
    dialect = Go
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "(?m)^\\s*<!--\\s*doclint-skip-file:\\s*([^\\n]+?)\\s*-->",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "(?ms)^\\s*<!--\\s*doclint-ignore:\\s*(.*?)\\s*-->",
    dialect = Go
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "(?ms)^\\s*<!--\\s*doclint-ignore:\\s*(.*?)\\s*-->",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "(?m)^(?:vet: )?(\\S+\\.go):\\d+:\\d+:",
    dialect = Go
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "(?m)^(?:vet: )?(\\S+\\.go):\\d+:\\d+:",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "(?m)^const ADMIT_BURST_CONCURRENCY = (\\d+);",
    dialect = Go
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "(?m)^const ADMIT_BURST_CONCURRENCY = (\\d+);",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "(?m)^const MATRIX_FAN_OUT_CONCURRENCY = (\\d+);",
    dialect = Go
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "(?m)^const MATRIX_FAN_OUT_CONCURRENCY = (\\d+);",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 10719usize,
        id: "7b476366044c395c",
        pattern: "^From\\s(\\w+)\\s",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/git/repo_compare.go",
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
        index: 12493usize,
        id: "1a0d78dce6566988",
        pattern: "^eui.[[:alnum:]]{16}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/pkg/apis/core/validation/validation.go",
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
        index: 12726usize,
        id: "f94a119dd162a2f5",
        pattern: "^naa.[[:alnum:]]{32}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/pkg/apis/core/validation/validation.go",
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
        index: 15760usize,
        id: "593ceab9c4adf769",
        pattern: "^portainer.e?db$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/portainer/portainer/blob/72192db94920a564de5ba0e09465792e06d79a29/api/backup/restore.go#L77",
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
        index: 16655usize,
        id: "924df0f07c59a0eb",
        pattern: "^›\\s+\\d+\\.\\s+\\S.*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/jim80net/flotilla/blob/0c7c0ae7cbff9ea0cc77092fa28f8356f2269b84/internal/surface/codex.go#L206",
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
        index: 15685usize,
        id: "798475bd77197bff",
        pattern: "(?m)^(#line\\s+\\d+\\s+\")[^\"]*[/\\\\]([^\"]*\")",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golang/go/blob/603439a1c6f2d37c7f02e246342847056ed04c21/src/cmd/cgo/out.go#L1380",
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
        index: 1704usize,
        id: "fab242dff68e2f9f",
        pattern: "(?ms)^(.+)\\=(.*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/kubectl/pkg/cmd/set/env/env_parse.go",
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
        index: 16667usize,
        id: "46c63b6870f95c6d",
        pattern: "(?m)^(\\s*)\"y\":",
        engine: "Go regexp (RE2)",
        url: "https://github.com/zigai/kwinl/blob/2020d34dd7acd9443539d9a070613419b2af9d39/main.go#L3928",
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
        index: 16723usize,
        id: "c6d8882a03780047",
        pattern: "(?m)^\\s+why the lane refused\\s+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/sspataro57/switchboard/blob/6304924f584c66953aaa0264e54786859f9b2a40/internal/triage/reportskipped_integration_test.go#L136",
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
        index: 16724usize,
        id: "a4c4d710c9e6840b",
        pattern: "(?m)^\\s+why it was restricted\\s+unmatched\\s+(\\d+)\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/sspataro57/switchboard/blob/6304924f584c66953aaa0264e54786859f9b2a40/internal/triage/reportskipped_integration_test.go#L154",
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
        index: 15976usize,
        id: "b9976eddf2ad2655",
        pattern: "(?m)^\\s+\\{ label: '[^']*', windowSeconds: ",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tsouza/cerberus/blob/eeb140b574aa756ba1979b6214788a2beb0a1fd7/test/regression/e2e_time_ranges_fan_out_bound_test.go#L132",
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
        index: 15977usize,
        id: "ccc108a6bb677993",
        pattern: "(?m)^\\s+\\{ label: '[^']*', stepSeconds: ",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tsouza/cerberus/blob/eeb140b574aa756ba1979b6214788a2beb0a1fd7/test/regression/e2e_time_ranges_fan_out_bound_test.go#L133",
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
        index: 16727usize,
        id: "154370b45e3f8a76",
        pattern: "(?m)^\\S+\\(.*\\)$\\r?\\n^\\t\\S+:\\d+.*$\\r?\\n",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gsmith257-cyber/better-sliver-package/blob/329349e3f58505baa9ae41dcea4e00094cd0edbc/implant/vendor/gvisor.dev/gvisor/pkg/log/log.go#L330",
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
        index: 1670usize,
        id: "8b7fe44f07e7ab79",
        pattern: "(?m)^-{3,}\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/templates/mail.go",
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
        index: 1686usize,
        id: "71e86dfe8dc68ba7",
        pattern: "(?m)^[0-9a-fA-F]{7,40}\\x00.*?\\x00[\\S\\s]*?\\x00$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cli/cli/blob/cc831722b71c3fc1603e6473bd1d9da27c0605e5/git/client.go",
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
        index: 16535usize,
        id: "5cf5028fa5e8f020",
        pattern: "(?m)^ {4}[a-z0-9_.-]+: +\\S+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/openshift/origin/blob/42b963ac884b41db0af70e2dcfc78b17d262b496/pkg/monitortests/cli/adm_upgrade/status/health.go#L21",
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
        index: 16530usize,
        id: "29282ce0ee379a97",
        pattern: "(?m)^ {2}Since: +\\S+.*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/openshift/origin/blob/42b963ac884b41db0af70e2dcfc78b17d262b496/pkg/monitortests/cli/adm_upgrade/status/health.go#L16",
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
        index: 16536usize,
        id: "31ab7cc049482557",
        pattern: "(?m)^ {2}Description: +\\S+.*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/openshift/origin/blob/42b963ac884b41db0af70e2dcfc78b17d262b496/pkg/monitortests/cli/adm_upgrade/status/health.go#L22",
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
        index: 16531usize,
        id: "3f3bd8cec20429b3",
        pattern: "(?m)^ {2}Level: +\\S+.*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/openshift/origin/blob/42b963ac884b41db0af70e2dcfc78b17d262b496/pkg/monitortests/cli/adm_upgrade/status/health.go#L17",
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
        index: 16533usize,
        id: "8f5d05c33ee6f0ee",
        pattern: "(?m)^ {2}Reference: +\\S+.*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/openshift/origin/blob/42b963ac884b41db0af70e2dcfc78b17d262b496/pkg/monitortests/cli/adm_upgrade/status/health.go#L19",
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
        index: 16532usize,
        id: "94803c8809e414ff",
        pattern: "(?m)^ {2}Impact: +\\S+.*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/openshift/origin/blob/42b963ac884b41db0af70e2dcfc78b17d262b496/pkg/monitortests/cli/adm_upgrade/status/health.go#L18",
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
        index: 1621usize,
        id: "547c7c25591ae836",
        pattern: "(?im)^\\s*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/packages/conan/conanfile_parser.go",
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
        index: 1622usize,
        id: "d5f4a5ff3777e5fa",
        pattern: "(?im)^\\s*topics\\s*=\\s*\\((.+)\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/packages/conan/conanfile_parser.go",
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
        index: 16609usize,
        id: "438137aba1660e6f",
        pattern: "(?im)^\\s*GO\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/dosco/graphjin/blob/338293d0ea5d629776a8ba02a23cbddb08ccc1cd/tests/dbint_test.go#L684",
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
        index: 1687usize,
        id: "d68827c14b6715e8",
        pattern: "(?m)^\\s*--- FAIL: (Test.*?) \\(",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/fstest/runs/run.go",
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
        index: 16478usize,
        id: "c859bf747c5e93c5",
        pattern: "(?m)^\\s*\\[([^\\]]+)\\]\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/myparsleycat/nahida-desktop/blob/556e1d000c8a935a567b716eb03556076ee44c11/internal/tools/touch_profile_validator.go#L33",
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
        index: 16202usize,
        id: "a2beb48c6723aa1b",
        pattern: "(?m)^\\s*Next tag:\\s*\\d+\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/buildbuddy-io/buildbuddy/blob/35ee418e2a4074c9337407d4c440af106d2f28f4/enterprise/server/mcp/mcptoolgen/main.go#L49",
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
        index: 16233usize,
        id: "e67db2dd847ebf0e",
        pattern: "(?m)^\\s*<!--\\s*doclint-skip-file:\\s*([^\\n]+?)\\s*-->",
        engine: "Go regexp (RE2)",
        url: "https://github.com/prismatic-koi/nixos-config/blob/e9394d5eda481cf96e90b620e7b30b0dfdf4b4a5/modules/programs/prism/prism/internal/doclint/tokens.go#L50",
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
        index: 16232usize,
        id: "64bd1de0e41e0f60",
        pattern: "(?ms)^\\s*<!--\\s*doclint-ignore:\\s*(.*?)\\s*-->",
        engine: "Go regexp (RE2)",
        url: "https://github.com/prismatic-koi/nixos-config/blob/e9394d5eda481cf96e90b620e7b30b0dfdf4b4a5/modules/programs/prism/prism/internal/doclint/tokens.go#L35",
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
        index: 16464usize,
        id: "348cb1cd9fd4388b",
        pattern: "(?m)^(?:vet: )?(\\S+\\.go):\\d+:\\d+:",
        engine: "Go regexp (RE2)",
        url: "https://github.com/theopenlane/core/blob/c53c07b8c7181ed0fffb9f339e39e35b881a7e2e/internal/ent/generate/entdrop/main.go#L288",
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
        index: 15978usize,
        id: "e598bb1265269d2d",
        pattern: "(?m)^const ADMIT_BURST_CONCURRENCY = (\\d+);",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tsouza/cerberus/blob/eeb140b574aa756ba1979b6214788a2beb0a1fd7/test/regression/e2e_time_ranges_fan_out_bound_test.go#L150",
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
        index: 15973usize,
        id: "f7e1db555552301f",
        pattern: "(?m)^const MATRIX_FAN_OUT_CONCURRENCY = (\\d+);",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tsouza/cerberus/blob/eeb140b574aa756ba1979b6214788a2beb0a1fd7/test/regression/e2e_time_ranges_fan_out_bound_test.go#L92",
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
    fn setup_rust_7b476366044c395c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B476366044C395C,
        GROUP_NAME,
        "count_rust_from_s_w_s_7b476366044c395c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b476366044c395c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b476366044c395c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b476366044c395c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b476366044c395c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b476366044c395c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b476366044c395c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b476366044c395c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b476366044c395c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b476366044c395c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b476366044c395c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b476366044c395c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b476366044c395c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b476366044c395c)]
    fn rust_7b476366044c395c(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b476366044c395c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b476366044c395c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B476366044C395C,
        GROUP_NAME,
        "count_rust_from_s_w_s_7b476366044c395c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b476366044c395c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b476366044c395c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b476366044c395c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b476366044c395c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b476366044c395c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b476366044c395c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b476366044c395c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b476366044c395c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b476366044c395c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b476366044c395c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b476366044c395c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b476366044c395c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b476366044c395c)]
    fn reference_7b476366044c395c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b476366044c395c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a0d78dce6566988(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1A0D78DCE6566988,
        GROUP_NAME,
        "count_rust_eui_alnum_16_1a0d78dce6566988"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1a0d78dce6566988)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a0d78dce6566988)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a0d78dce6566988)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a0d78dce6566988)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a0d78dce6566988)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a0d78dce6566988)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a0d78dce6566988)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a0d78dce6566988)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a0d78dce6566988)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a0d78dce6566988)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a0d78dce6566988)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a0d78dce6566988)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a0d78dce6566988)]
    fn rust_1a0d78dce6566988(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a0d78dce6566988"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a0d78dce6566988(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A0D78DCE6566988,
        GROUP_NAME,
        "count_rust_eui_alnum_16_1a0d78dce6566988"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a0d78dce6566988)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a0d78dce6566988)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a0d78dce6566988)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a0d78dce6566988)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a0d78dce6566988)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a0d78dce6566988)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a0d78dce6566988)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a0d78dce6566988)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a0d78dce6566988)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a0d78dce6566988)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a0d78dce6566988)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a0d78dce6566988)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a0d78dce6566988)]
    fn reference_1a0d78dce6566988(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a0d78dce6566988"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f94a119dd162a2f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F94A119DD162A2F5,
        GROUP_NAME,
        "count_rust_naa_alnum_32_f94a119dd162a2f5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f94a119dd162a2f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f94a119dd162a2f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f94a119dd162a2f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f94a119dd162a2f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f94a119dd162a2f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f94a119dd162a2f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f94a119dd162a2f5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f94a119dd162a2f5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f94a119dd162a2f5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f94a119dd162a2f5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f94a119dd162a2f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f94a119dd162a2f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f94a119dd162a2f5)]
    fn rust_f94a119dd162a2f5(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f94a119dd162a2f5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f94a119dd162a2f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F94A119DD162A2F5,
        GROUP_NAME,
        "count_rust_naa_alnum_32_f94a119dd162a2f5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f94a119dd162a2f5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f94a119dd162a2f5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f94a119dd162a2f5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f94a119dd162a2f5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f94a119dd162a2f5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f94a119dd162a2f5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f94a119dd162a2f5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f94a119dd162a2f5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f94a119dd162a2f5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f94a119dd162a2f5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f94a119dd162a2f5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f94a119dd162a2f5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f94a119dd162a2f5)]
    fn reference_f94a119dd162a2f5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f94a119dd162a2f5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_593ceab9c4adf769(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_593CEAB9C4ADF769,
        GROUP_NAME,
        "count_rust_portainer_e_db_593ceab9c4adf769"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_593ceab9c4adf769)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_593ceab9c4adf769)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_593ceab9c4adf769)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_593ceab9c4adf769)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_593ceab9c4adf769)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_593ceab9c4adf769)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_593ceab9c4adf769)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_593ceab9c4adf769)]
    #[bench::space_run(args = (8usize), setup = setup_rust_593ceab9c4adf769)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_593ceab9c4adf769)]
    #[bench::alternating(args = (10usize), setup = setup_rust_593ceab9c4adf769)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_593ceab9c4adf769)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_593ceab9c4adf769)]
    fn rust_593ceab9c4adf769(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_593ceab9c4adf769"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_593ceab9c4adf769(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_593CEAB9C4ADF769,
        GROUP_NAME,
        "count_rust_portainer_e_db_593ceab9c4adf769"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_593ceab9c4adf769)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_593ceab9c4adf769)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_593ceab9c4adf769)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_593ceab9c4adf769)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_593ceab9c4adf769)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_593ceab9c4adf769)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_593ceab9c4adf769)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_593ceab9c4adf769)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_593ceab9c4adf769)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_593ceab9c4adf769)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_593ceab9c4adf769)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_593ceab9c4adf769)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_593ceab9c4adf769)]
    fn reference_593ceab9c4adf769(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_593ceab9c4adf769"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_924df0f07c59a0eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_924DF0F07C59A0EB,
        GROUP_NAME,
        "count_rust_s_d_s_s_924df0f07c59a0eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_924df0f07c59a0eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_924df0f07c59a0eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_924df0f07c59a0eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_924df0f07c59a0eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_924df0f07c59a0eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_924df0f07c59a0eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_924df0f07c59a0eb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_924df0f07c59a0eb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_924df0f07c59a0eb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_924df0f07c59a0eb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_924df0f07c59a0eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_924df0f07c59a0eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_924df0f07c59a0eb)]
    fn rust_924df0f07c59a0eb(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_924df0f07c59a0eb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_924df0f07c59a0eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_924DF0F07C59A0EB,
        GROUP_NAME,
        "count_rust_s_d_s_s_924df0f07c59a0eb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_924df0f07c59a0eb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_924df0f07c59a0eb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_924df0f07c59a0eb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_924df0f07c59a0eb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_924df0f07c59a0eb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_924df0f07c59a0eb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_924df0f07c59a0eb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_924df0f07c59a0eb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_924df0f07c59a0eb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_924df0f07c59a0eb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_924df0f07c59a0eb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_924df0f07c59a0eb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_924df0f07c59a0eb)]
    fn reference_924df0f07c59a0eb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_924df0f07c59a0eb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_798475bd77197bff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_798475BD77197BFF,
        GROUP_NAME,
        "count_rust_m_line_s_d_798475bd77197bff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_798475bd77197bff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_798475bd77197bff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_798475bd77197bff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_798475bd77197bff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_798475bd77197bff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_798475bd77197bff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_798475bd77197bff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_798475bd77197bff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_798475bd77197bff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_798475bd77197bff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_798475bd77197bff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_798475bd77197bff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_798475bd77197bff)]
    fn rust_798475bd77197bff(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_798475bd77197bff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_798475bd77197bff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_798475BD77197BFF,
        GROUP_NAME,
        "count_rust_m_line_s_d_798475bd77197bff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_798475bd77197bff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_798475bd77197bff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_798475bd77197bff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_798475bd77197bff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_798475bd77197bff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_798475bd77197bff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_798475bd77197bff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_798475bd77197bff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_798475bd77197bff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_798475bd77197bff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_798475bd77197bff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_798475bd77197bff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_798475bd77197bff)]
    fn reference_798475bd77197bff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_798475bd77197bff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fab242dff68e2f9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FAB242DFF68E2F9F, GROUP_NAME, "count_rust_ms_fab242dff68e2f9f")]
    #[bench::empty(args = (0usize), setup = setup_rust_fab242dff68e2f9f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fab242dff68e2f9f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fab242dff68e2f9f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fab242dff68e2f9f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fab242dff68e2f9f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fab242dff68e2f9f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fab242dff68e2f9f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fab242dff68e2f9f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fab242dff68e2f9f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fab242dff68e2f9f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fab242dff68e2f9f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fab242dff68e2f9f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fab242dff68e2f9f)]
    fn rust_fab242dff68e2f9f(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fab242dff68e2f9f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fab242dff68e2f9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FAB242DFF68E2F9F,
        GROUP_NAME,
        "count_rust_ms_fab242dff68e2f9f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fab242dff68e2f9f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fab242dff68e2f9f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fab242dff68e2f9f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fab242dff68e2f9f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fab242dff68e2f9f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fab242dff68e2f9f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fab242dff68e2f9f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fab242dff68e2f9f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fab242dff68e2f9f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fab242dff68e2f9f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fab242dff68e2f9f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fab242dff68e2f9f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fab242dff68e2f9f)]
    fn reference_fab242dff68e2f9f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fab242dff68e2f9f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_46c63b6870f95c6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_46C63B6870F95C6D, GROUP_NAME, "count_rust_m_s_y_46c63b6870f95c6d")]
    #[bench::empty(args = (0usize), setup = setup_rust_46c63b6870f95c6d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_46c63b6870f95c6d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_46c63b6870f95c6d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_46c63b6870f95c6d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_46c63b6870f95c6d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_46c63b6870f95c6d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_46c63b6870f95c6d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_46c63b6870f95c6d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_46c63b6870f95c6d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_46c63b6870f95c6d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_46c63b6870f95c6d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_46c63b6870f95c6d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_46c63b6870f95c6d)]
    fn rust_46c63b6870f95c6d(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_46c63b6870f95c6d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_46c63b6870f95c6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_46C63B6870F95C6D,
        GROUP_NAME,
        "count_rust_m_s_y_46c63b6870f95c6d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_46c63b6870f95c6d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_46c63b6870f95c6d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_46c63b6870f95c6d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_46c63b6870f95c6d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_46c63b6870f95c6d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_46c63b6870f95c6d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_46c63b6870f95c6d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_46c63b6870f95c6d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_46c63b6870f95c6d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_46c63b6870f95c6d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_46c63b6870f95c6d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_46c63b6870f95c6d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_46c63b6870f95c6d)]
    fn reference_46c63b6870f95c6d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_46c63b6870f95c6d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c6d8882a03780047(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C6D8882A03780047,
        GROUP_NAME,
        "count_rust_m_s_why_the_c6d8882a03780047"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c6d8882a03780047)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c6d8882a03780047)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c6d8882a03780047)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c6d8882a03780047)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c6d8882a03780047)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c6d8882a03780047)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c6d8882a03780047)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c6d8882a03780047)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c6d8882a03780047)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c6d8882a03780047)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c6d8882a03780047)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c6d8882a03780047)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c6d8882a03780047)]
    fn rust_c6d8882a03780047(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c6d8882a03780047"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c6d8882a03780047(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C6D8882A03780047,
        GROUP_NAME,
        "count_rust_m_s_why_the_c6d8882a03780047"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c6d8882a03780047)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c6d8882a03780047)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c6d8882a03780047)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c6d8882a03780047)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c6d8882a03780047)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c6d8882a03780047)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c6d8882a03780047)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c6d8882a03780047)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c6d8882a03780047)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c6d8882a03780047)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c6d8882a03780047)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c6d8882a03780047)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c6d8882a03780047)]
    fn reference_c6d8882a03780047(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c6d8882a03780047"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a4c4d710c9e6840b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A4C4D710C9E6840B,
        GROUP_NAME,
        "count_rust_m_s_why_it_a4c4d710c9e6840b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a4c4d710c9e6840b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a4c4d710c9e6840b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a4c4d710c9e6840b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a4c4d710c9e6840b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a4c4d710c9e6840b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a4c4d710c9e6840b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a4c4d710c9e6840b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a4c4d710c9e6840b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a4c4d710c9e6840b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a4c4d710c9e6840b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a4c4d710c9e6840b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a4c4d710c9e6840b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a4c4d710c9e6840b)]
    fn rust_a4c4d710c9e6840b(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a4c4d710c9e6840b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a4c4d710c9e6840b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A4C4D710C9E6840B,
        GROUP_NAME,
        "count_rust_m_s_why_it_a4c4d710c9e6840b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a4c4d710c9e6840b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a4c4d710c9e6840b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a4c4d710c9e6840b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a4c4d710c9e6840b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a4c4d710c9e6840b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a4c4d710c9e6840b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a4c4d710c9e6840b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a4c4d710c9e6840b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a4c4d710c9e6840b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a4c4d710c9e6840b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a4c4d710c9e6840b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a4c4d710c9e6840b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a4c4d710c9e6840b)]
    fn reference_a4c4d710c9e6840b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a4c4d710c9e6840b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b9976eddf2ad2655(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B9976EDDF2AD2655,
        GROUP_NAME,
        "count_rust_m_s_label_windowseconds_b9976eddf2ad2655"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b9976eddf2ad2655)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b9976eddf2ad2655)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b9976eddf2ad2655)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b9976eddf2ad2655)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b9976eddf2ad2655)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b9976eddf2ad2655)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b9976eddf2ad2655)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b9976eddf2ad2655)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b9976eddf2ad2655)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b9976eddf2ad2655)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b9976eddf2ad2655)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b9976eddf2ad2655)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b9976eddf2ad2655)]
    fn rust_b9976eddf2ad2655(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b9976eddf2ad2655"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b9976eddf2ad2655(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B9976EDDF2AD2655,
        GROUP_NAME,
        "count_rust_m_s_label_windowseconds_b9976eddf2ad2655"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b9976eddf2ad2655)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b9976eddf2ad2655)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b9976eddf2ad2655)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b9976eddf2ad2655)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b9976eddf2ad2655)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b9976eddf2ad2655)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b9976eddf2ad2655)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b9976eddf2ad2655)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b9976eddf2ad2655)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b9976eddf2ad2655)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b9976eddf2ad2655)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b9976eddf2ad2655)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b9976eddf2ad2655)]
    fn reference_b9976eddf2ad2655(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b9976eddf2ad2655"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ccc108a6bb677993(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CCC108A6BB677993,
        GROUP_NAME,
        "count_rust_m_s_label_stepseconds_ccc108a6bb677993"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ccc108a6bb677993)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ccc108a6bb677993)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ccc108a6bb677993)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ccc108a6bb677993)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ccc108a6bb677993)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ccc108a6bb677993)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ccc108a6bb677993)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ccc108a6bb677993)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ccc108a6bb677993)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ccc108a6bb677993)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ccc108a6bb677993)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ccc108a6bb677993)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ccc108a6bb677993)]
    fn rust_ccc108a6bb677993(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ccc108a6bb677993"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ccc108a6bb677993(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CCC108A6BB677993,
        GROUP_NAME,
        "count_rust_m_s_label_stepseconds_ccc108a6bb677993"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ccc108a6bb677993)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ccc108a6bb677993)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ccc108a6bb677993)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ccc108a6bb677993)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ccc108a6bb677993)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ccc108a6bb677993)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ccc108a6bb677993)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ccc108a6bb677993)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ccc108a6bb677993)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ccc108a6bb677993)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ccc108a6bb677993)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ccc108a6bb677993)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ccc108a6bb677993)]
    fn reference_ccc108a6bb677993(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ccc108a6bb677993"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_154370b45e3f8a76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_154370B45E3F8A76,
        GROUP_NAME,
        "count_rust_m_s_r_n_154370b45e3f8a76"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_154370b45e3f8a76)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_154370b45e3f8a76)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_154370b45e3f8a76)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_154370b45e3f8a76)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_154370b45e3f8a76)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_154370b45e3f8a76)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_154370b45e3f8a76)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_154370b45e3f8a76)]
    #[bench::space_run(args = (8usize), setup = setup_rust_154370b45e3f8a76)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_154370b45e3f8a76)]
    #[bench::alternating(args = (10usize), setup = setup_rust_154370b45e3f8a76)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_154370b45e3f8a76)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_154370b45e3f8a76)]
    fn rust_154370b45e3f8a76(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_154370b45e3f8a76"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_154370b45e3f8a76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_154370B45E3F8A76,
        GROUP_NAME,
        "count_rust_m_s_r_n_154370b45e3f8a76"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_154370b45e3f8a76)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_154370b45e3f8a76)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_154370b45e3f8a76)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_154370b45e3f8a76)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_154370b45e3f8a76)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_154370b45e3f8a76)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_154370b45e3f8a76)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_154370b45e3f8a76)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_154370b45e3f8a76)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_154370b45e3f8a76)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_154370b45e3f8a76)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_154370b45e3f8a76)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_154370b45e3f8a76)]
    fn reference_154370b45e3f8a76(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_154370b45e3f8a76"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b7fe44f07e7ab79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8B7FE44F07E7AB79, GROUP_NAME, "count_rust_m_3_s_8b7fe44f07e7ab79")]
    #[bench::empty(args = (0usize), setup = setup_rust_8b7fe44f07e7ab79)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b7fe44f07e7ab79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b7fe44f07e7ab79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b7fe44f07e7ab79)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b7fe44f07e7ab79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b7fe44f07e7ab79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b7fe44f07e7ab79)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b7fe44f07e7ab79)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b7fe44f07e7ab79)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b7fe44f07e7ab79)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b7fe44f07e7ab79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b7fe44f07e7ab79)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b7fe44f07e7ab79)]
    fn rust_8b7fe44f07e7ab79(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b7fe44f07e7ab79"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b7fe44f07e7ab79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B7FE44F07E7AB79,
        GROUP_NAME,
        "count_rust_m_3_s_8b7fe44f07e7ab79"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b7fe44f07e7ab79)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b7fe44f07e7ab79)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b7fe44f07e7ab79)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b7fe44f07e7ab79)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b7fe44f07e7ab79)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b7fe44f07e7ab79)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b7fe44f07e7ab79)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b7fe44f07e7ab79)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b7fe44f07e7ab79)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b7fe44f07e7ab79)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b7fe44f07e7ab79)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b7fe44f07e7ab79)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b7fe44f07e7ab79)]
    fn reference_8b7fe44f07e7ab79(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b7fe44f07e7ab79"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_71e86dfe8dc68ba7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_71E86DFE8DC68BA7,
        GROUP_NAME,
        "count_rust_m_0_9a_fa_71e86dfe8dc68ba7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_71e86dfe8dc68ba7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_71e86dfe8dc68ba7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_71e86dfe8dc68ba7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_71e86dfe8dc68ba7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_71e86dfe8dc68ba7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_71e86dfe8dc68ba7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_71e86dfe8dc68ba7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_71e86dfe8dc68ba7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_71e86dfe8dc68ba7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_71e86dfe8dc68ba7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_71e86dfe8dc68ba7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_71e86dfe8dc68ba7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_71e86dfe8dc68ba7)]
    fn rust_71e86dfe8dc68ba7(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_71e86dfe8dc68ba7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_71e86dfe8dc68ba7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_71E86DFE8DC68BA7,
        GROUP_NAME,
        "count_rust_m_0_9a_fa_71e86dfe8dc68ba7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_71e86dfe8dc68ba7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_71e86dfe8dc68ba7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_71e86dfe8dc68ba7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_71e86dfe8dc68ba7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_71e86dfe8dc68ba7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_71e86dfe8dc68ba7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_71e86dfe8dc68ba7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_71e86dfe8dc68ba7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_71e86dfe8dc68ba7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_71e86dfe8dc68ba7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_71e86dfe8dc68ba7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_71e86dfe8dc68ba7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_71e86dfe8dc68ba7)]
    fn reference_71e86dfe8dc68ba7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_71e86dfe8dc68ba7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5cf5028fa5e8f020(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5CF5028FA5E8F020,
        GROUP_NAME,
        "count_rust_m_4_a_z0_5cf5028fa5e8f020"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5cf5028fa5e8f020)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5cf5028fa5e8f020)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5cf5028fa5e8f020)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5cf5028fa5e8f020)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5cf5028fa5e8f020)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5cf5028fa5e8f020)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5cf5028fa5e8f020)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5cf5028fa5e8f020)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5cf5028fa5e8f020)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5cf5028fa5e8f020)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5cf5028fa5e8f020)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5cf5028fa5e8f020)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5cf5028fa5e8f020)]
    fn rust_5cf5028fa5e8f020(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5cf5028fa5e8f020"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5cf5028fa5e8f020(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5CF5028FA5E8F020,
        GROUP_NAME,
        "count_rust_m_4_a_z0_5cf5028fa5e8f020"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5cf5028fa5e8f020)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5cf5028fa5e8f020)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5cf5028fa5e8f020)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5cf5028fa5e8f020)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5cf5028fa5e8f020)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5cf5028fa5e8f020)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5cf5028fa5e8f020)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5cf5028fa5e8f020)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5cf5028fa5e8f020)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5cf5028fa5e8f020)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5cf5028fa5e8f020)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5cf5028fa5e8f020)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5cf5028fa5e8f020)]
    fn reference_5cf5028fa5e8f020(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5cf5028fa5e8f020"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29282ce0ee379a97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_29282CE0EE379A97,
        GROUP_NAME,
        "count_rust_m_2_since_s_29282ce0ee379a97"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_29282ce0ee379a97)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29282ce0ee379a97)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29282ce0ee379a97)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29282ce0ee379a97)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29282ce0ee379a97)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29282ce0ee379a97)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29282ce0ee379a97)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29282ce0ee379a97)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29282ce0ee379a97)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29282ce0ee379a97)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29282ce0ee379a97)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29282ce0ee379a97)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29282ce0ee379a97)]
    fn rust_29282ce0ee379a97(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29282ce0ee379a97"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29282ce0ee379a97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29282CE0EE379A97,
        GROUP_NAME,
        "count_rust_m_2_since_s_29282ce0ee379a97"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29282ce0ee379a97)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29282ce0ee379a97)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29282ce0ee379a97)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29282ce0ee379a97)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29282ce0ee379a97)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29282ce0ee379a97)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29282ce0ee379a97)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29282ce0ee379a97)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29282ce0ee379a97)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29282ce0ee379a97)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29282ce0ee379a97)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29282ce0ee379a97)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29282ce0ee379a97)]
    fn reference_29282ce0ee379a97(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29282ce0ee379a97"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_31ab7cc049482557(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_31AB7CC049482557,
        GROUP_NAME,
        "count_rust_m_2_description_s_31ab7cc049482557"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_31ab7cc049482557)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_31ab7cc049482557)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_31ab7cc049482557)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_31ab7cc049482557)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_31ab7cc049482557)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_31ab7cc049482557)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_31ab7cc049482557)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_31ab7cc049482557)]
    #[bench::space_run(args = (8usize), setup = setup_rust_31ab7cc049482557)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_31ab7cc049482557)]
    #[bench::alternating(args = (10usize), setup = setup_rust_31ab7cc049482557)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_31ab7cc049482557)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_31ab7cc049482557)]
    fn rust_31ab7cc049482557(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_31ab7cc049482557"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_31ab7cc049482557(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_31AB7CC049482557,
        GROUP_NAME,
        "count_rust_m_2_description_s_31ab7cc049482557"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_31ab7cc049482557)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_31ab7cc049482557)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_31ab7cc049482557)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_31ab7cc049482557)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_31ab7cc049482557)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_31ab7cc049482557)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_31ab7cc049482557)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_31ab7cc049482557)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_31ab7cc049482557)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_31ab7cc049482557)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_31ab7cc049482557)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_31ab7cc049482557)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_31ab7cc049482557)]
    fn reference_31ab7cc049482557(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_31ab7cc049482557"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3f3bd8cec20429b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3F3BD8CEC20429B3,
        GROUP_NAME,
        "count_rust_m_2_level_s_3f3bd8cec20429b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3f3bd8cec20429b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3f3bd8cec20429b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3f3bd8cec20429b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3f3bd8cec20429b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3f3bd8cec20429b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3f3bd8cec20429b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3f3bd8cec20429b3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3f3bd8cec20429b3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3f3bd8cec20429b3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3f3bd8cec20429b3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3f3bd8cec20429b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3f3bd8cec20429b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3f3bd8cec20429b3)]
    fn rust_3f3bd8cec20429b3(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3f3bd8cec20429b3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f3bd8cec20429b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F3BD8CEC20429B3,
        GROUP_NAME,
        "count_rust_m_2_level_s_3f3bd8cec20429b3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f3bd8cec20429b3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f3bd8cec20429b3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f3bd8cec20429b3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f3bd8cec20429b3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f3bd8cec20429b3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f3bd8cec20429b3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f3bd8cec20429b3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f3bd8cec20429b3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f3bd8cec20429b3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f3bd8cec20429b3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f3bd8cec20429b3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f3bd8cec20429b3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f3bd8cec20429b3)]
    fn reference_3f3bd8cec20429b3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f3bd8cec20429b3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8f5d05c33ee6f0ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8F5D05C33EE6F0EE,
        GROUP_NAME,
        "count_rust_m_2_reference_s_8f5d05c33ee6f0ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8f5d05c33ee6f0ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8f5d05c33ee6f0ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8f5d05c33ee6f0ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8f5d05c33ee6f0ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8f5d05c33ee6f0ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8f5d05c33ee6f0ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8f5d05c33ee6f0ee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8f5d05c33ee6f0ee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8f5d05c33ee6f0ee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8f5d05c33ee6f0ee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8f5d05c33ee6f0ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8f5d05c33ee6f0ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8f5d05c33ee6f0ee)]
    fn rust_8f5d05c33ee6f0ee(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8f5d05c33ee6f0ee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8f5d05c33ee6f0ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8F5D05C33EE6F0EE,
        GROUP_NAME,
        "count_rust_m_2_reference_s_8f5d05c33ee6f0ee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8f5d05c33ee6f0ee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8f5d05c33ee6f0ee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8f5d05c33ee6f0ee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8f5d05c33ee6f0ee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8f5d05c33ee6f0ee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8f5d05c33ee6f0ee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8f5d05c33ee6f0ee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8f5d05c33ee6f0ee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8f5d05c33ee6f0ee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8f5d05c33ee6f0ee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8f5d05c33ee6f0ee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8f5d05c33ee6f0ee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8f5d05c33ee6f0ee)]
    fn reference_8f5d05c33ee6f0ee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8f5d05c33ee6f0ee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_94803c8809e414ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_94803C8809E414FF,
        GROUP_NAME,
        "count_rust_m_2_impact_s_94803c8809e414ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_94803c8809e414ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_94803c8809e414ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_94803c8809e414ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_94803c8809e414ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_94803c8809e414ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_94803c8809e414ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_94803c8809e414ff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_94803c8809e414ff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_94803c8809e414ff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_94803c8809e414ff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_94803c8809e414ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_94803c8809e414ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_94803c8809e414ff)]
    fn rust_94803c8809e414ff(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_94803c8809e414ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_94803c8809e414ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_94803C8809E414FF,
        GROUP_NAME,
        "count_rust_m_2_impact_s_94803c8809e414ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_94803c8809e414ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_94803c8809e414ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_94803c8809e414ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_94803c8809e414ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_94803c8809e414ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_94803c8809e414ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_94803c8809e414ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_94803c8809e414ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_94803c8809e414ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_94803c8809e414ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_94803c8809e414ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_94803c8809e414ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_94803c8809e414ff)]
    fn reference_94803c8809e414ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_94803c8809e414ff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_547c7c25591ae836(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_547C7C25591AE836, GROUP_NAME, "count_rust_im_s_547c7c25591ae836")]
    #[bench::empty(args = (0usize), setup = setup_rust_547c7c25591ae836)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_547c7c25591ae836)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_547c7c25591ae836)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_547c7c25591ae836)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_547c7c25591ae836)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_547c7c25591ae836)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_547c7c25591ae836)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_547c7c25591ae836)]
    #[bench::space_run(args = (8usize), setup = setup_rust_547c7c25591ae836)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_547c7c25591ae836)]
    #[bench::alternating(args = (10usize), setup = setup_rust_547c7c25591ae836)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_547c7c25591ae836)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_547c7c25591ae836)]
    fn rust_547c7c25591ae836(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_547c7c25591ae836"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_547c7c25591ae836(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_547C7C25591AE836,
        GROUP_NAME,
        "count_rust_im_s_547c7c25591ae836"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_547c7c25591ae836)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_547c7c25591ae836)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_547c7c25591ae836)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_547c7c25591ae836)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_547c7c25591ae836)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_547c7c25591ae836)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_547c7c25591ae836)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_547c7c25591ae836)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_547c7c25591ae836)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_547c7c25591ae836)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_547c7c25591ae836)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_547c7c25591ae836)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_547c7c25591ae836)]
    fn reference_547c7c25591ae836(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_547c7c25591ae836"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d5f4a5ff3777e5fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D5F4A5FF3777E5FA,
        GROUP_NAME,
        "count_rust_im_s_topics_s_d5f4a5ff3777e5fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d5f4a5ff3777e5fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d5f4a5ff3777e5fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d5f4a5ff3777e5fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d5f4a5ff3777e5fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d5f4a5ff3777e5fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d5f4a5ff3777e5fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d5f4a5ff3777e5fa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d5f4a5ff3777e5fa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d5f4a5ff3777e5fa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d5f4a5ff3777e5fa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d5f4a5ff3777e5fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d5f4a5ff3777e5fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d5f4a5ff3777e5fa)]
    fn rust_d5f4a5ff3777e5fa(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d5f4a5ff3777e5fa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d5f4a5ff3777e5fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D5F4A5FF3777E5FA,
        GROUP_NAME,
        "count_rust_im_s_topics_s_d5f4a5ff3777e5fa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d5f4a5ff3777e5fa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d5f4a5ff3777e5fa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d5f4a5ff3777e5fa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d5f4a5ff3777e5fa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d5f4a5ff3777e5fa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d5f4a5ff3777e5fa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d5f4a5ff3777e5fa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d5f4a5ff3777e5fa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d5f4a5ff3777e5fa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d5f4a5ff3777e5fa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d5f4a5ff3777e5fa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d5f4a5ff3777e5fa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d5f4a5ff3777e5fa)]
    fn reference_d5f4a5ff3777e5fa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d5f4a5ff3777e5fa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_438137aba1660e6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_438137ABA1660E6F,
        GROUP_NAME,
        "count_rust_im_s_go_s_438137aba1660e6f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_438137aba1660e6f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_438137aba1660e6f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_438137aba1660e6f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_438137aba1660e6f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_438137aba1660e6f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_438137aba1660e6f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_438137aba1660e6f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_438137aba1660e6f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_438137aba1660e6f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_438137aba1660e6f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_438137aba1660e6f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_438137aba1660e6f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_438137aba1660e6f)]
    fn rust_438137aba1660e6f(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_438137aba1660e6f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_438137aba1660e6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_438137ABA1660E6F,
        GROUP_NAME,
        "count_rust_im_s_go_s_438137aba1660e6f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_438137aba1660e6f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_438137aba1660e6f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_438137aba1660e6f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_438137aba1660e6f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_438137aba1660e6f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_438137aba1660e6f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_438137aba1660e6f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_438137aba1660e6f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_438137aba1660e6f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_438137aba1660e6f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_438137aba1660e6f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_438137aba1660e6f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_438137aba1660e6f)]
    fn reference_438137aba1660e6f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_438137aba1660e6f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d68827c14b6715e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D68827C14B6715E8,
        GROUP_NAME,
        "count_rust_m_s_fail_test_d68827c14b6715e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d68827c14b6715e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d68827c14b6715e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d68827c14b6715e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d68827c14b6715e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d68827c14b6715e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d68827c14b6715e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d68827c14b6715e8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d68827c14b6715e8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d68827c14b6715e8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d68827c14b6715e8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d68827c14b6715e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d68827c14b6715e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d68827c14b6715e8)]
    fn rust_d68827c14b6715e8(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d68827c14b6715e8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d68827c14b6715e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D68827C14B6715E8,
        GROUP_NAME,
        "count_rust_m_s_fail_test_d68827c14b6715e8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d68827c14b6715e8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d68827c14b6715e8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d68827c14b6715e8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d68827c14b6715e8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d68827c14b6715e8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d68827c14b6715e8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d68827c14b6715e8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d68827c14b6715e8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d68827c14b6715e8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d68827c14b6715e8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d68827c14b6715e8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d68827c14b6715e8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d68827c14b6715e8)]
    fn reference_d68827c14b6715e8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d68827c14b6715e8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c859bf747c5e93c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C859BF747C5E93C5, GROUP_NAME, "count_rust_m_s_s_c859bf747c5e93c5")]
    #[bench::empty(args = (0usize), setup = setup_rust_c859bf747c5e93c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c859bf747c5e93c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c859bf747c5e93c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c859bf747c5e93c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c859bf747c5e93c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c859bf747c5e93c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c859bf747c5e93c5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c859bf747c5e93c5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c859bf747c5e93c5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c859bf747c5e93c5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c859bf747c5e93c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c859bf747c5e93c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c859bf747c5e93c5)]
    fn rust_c859bf747c5e93c5(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c859bf747c5e93c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c859bf747c5e93c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C859BF747C5E93C5,
        GROUP_NAME,
        "count_rust_m_s_s_c859bf747c5e93c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c859bf747c5e93c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c859bf747c5e93c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c859bf747c5e93c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c859bf747c5e93c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c859bf747c5e93c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c859bf747c5e93c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c859bf747c5e93c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c859bf747c5e93c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c859bf747c5e93c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c859bf747c5e93c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c859bf747c5e93c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c859bf747c5e93c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c859bf747c5e93c5)]
    fn reference_c859bf747c5e93c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c859bf747c5e93c5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2beb48c6723aa1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A2BEB48C6723AA1B,
        GROUP_NAME,
        "count_rust_m_s_next_tag_a2beb48c6723aa1b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a2beb48c6723aa1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2beb48c6723aa1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2beb48c6723aa1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2beb48c6723aa1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2beb48c6723aa1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2beb48c6723aa1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2beb48c6723aa1b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2beb48c6723aa1b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2beb48c6723aa1b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2beb48c6723aa1b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2beb48c6723aa1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2beb48c6723aa1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2beb48c6723aa1b)]
    fn rust_a2beb48c6723aa1b(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2beb48c6723aa1b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2beb48c6723aa1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2BEB48C6723AA1B,
        GROUP_NAME,
        "count_rust_m_s_next_tag_a2beb48c6723aa1b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2beb48c6723aa1b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2beb48c6723aa1b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2beb48c6723aa1b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2beb48c6723aa1b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2beb48c6723aa1b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2beb48c6723aa1b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2beb48c6723aa1b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2beb48c6723aa1b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2beb48c6723aa1b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2beb48c6723aa1b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2beb48c6723aa1b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2beb48c6723aa1b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2beb48c6723aa1b)]
    fn reference_a2beb48c6723aa1b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2beb48c6723aa1b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e67db2dd847ebf0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E67DB2DD847EBF0E,
        GROUP_NAME,
        "count_rust_m_s_s_doclint_e67db2dd847ebf0e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e67db2dd847ebf0e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e67db2dd847ebf0e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e67db2dd847ebf0e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e67db2dd847ebf0e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e67db2dd847ebf0e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e67db2dd847ebf0e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e67db2dd847ebf0e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e67db2dd847ebf0e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e67db2dd847ebf0e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e67db2dd847ebf0e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e67db2dd847ebf0e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e67db2dd847ebf0e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e67db2dd847ebf0e)]
    fn rust_e67db2dd847ebf0e(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e67db2dd847ebf0e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e67db2dd847ebf0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E67DB2DD847EBF0E,
        GROUP_NAME,
        "count_rust_m_s_s_doclint_e67db2dd847ebf0e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e67db2dd847ebf0e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e67db2dd847ebf0e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e67db2dd847ebf0e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e67db2dd847ebf0e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e67db2dd847ebf0e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e67db2dd847ebf0e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e67db2dd847ebf0e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e67db2dd847ebf0e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e67db2dd847ebf0e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e67db2dd847ebf0e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e67db2dd847ebf0e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e67db2dd847ebf0e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e67db2dd847ebf0e)]
    fn reference_e67db2dd847ebf0e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e67db2dd847ebf0e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_64bd1de0e41e0f60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_64BD1DE0E41E0F60,
        GROUP_NAME,
        "count_rust_ms_s_s_doclint_64bd1de0e41e0f60"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_64bd1de0e41e0f60)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_64bd1de0e41e0f60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_64bd1de0e41e0f60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_64bd1de0e41e0f60)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_64bd1de0e41e0f60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_64bd1de0e41e0f60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_64bd1de0e41e0f60)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_64bd1de0e41e0f60)]
    #[bench::space_run(args = (8usize), setup = setup_rust_64bd1de0e41e0f60)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_64bd1de0e41e0f60)]
    #[bench::alternating(args = (10usize), setup = setup_rust_64bd1de0e41e0f60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_64bd1de0e41e0f60)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_64bd1de0e41e0f60)]
    fn rust_64bd1de0e41e0f60(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_64bd1de0e41e0f60"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_64bd1de0e41e0f60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_64BD1DE0E41E0F60,
        GROUP_NAME,
        "count_rust_ms_s_s_doclint_64bd1de0e41e0f60"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_64bd1de0e41e0f60)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_64bd1de0e41e0f60)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_64bd1de0e41e0f60)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_64bd1de0e41e0f60)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_64bd1de0e41e0f60)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_64bd1de0e41e0f60)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_64bd1de0e41e0f60)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_64bd1de0e41e0f60)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_64bd1de0e41e0f60)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_64bd1de0e41e0f60)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_64bd1de0e41e0f60)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_64bd1de0e41e0f60)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_64bd1de0e41e0f60)]
    fn reference_64bd1de0e41e0f60(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_64bd1de0e41e0f60"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_348cb1cd9fd4388b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_348CB1CD9FD4388B,
        GROUP_NAME,
        "count_rust_m_vet_s_go_348cb1cd9fd4388b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_348cb1cd9fd4388b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_348cb1cd9fd4388b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_348cb1cd9fd4388b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_348cb1cd9fd4388b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_348cb1cd9fd4388b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_348cb1cd9fd4388b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_348cb1cd9fd4388b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_348cb1cd9fd4388b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_348cb1cd9fd4388b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_348cb1cd9fd4388b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_348cb1cd9fd4388b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_348cb1cd9fd4388b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_348cb1cd9fd4388b)]
    fn rust_348cb1cd9fd4388b(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_348cb1cd9fd4388b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_348cb1cd9fd4388b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_348CB1CD9FD4388B,
        GROUP_NAME,
        "count_rust_m_vet_s_go_348cb1cd9fd4388b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_348cb1cd9fd4388b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_348cb1cd9fd4388b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_348cb1cd9fd4388b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_348cb1cd9fd4388b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_348cb1cd9fd4388b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_348cb1cd9fd4388b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_348cb1cd9fd4388b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_348cb1cd9fd4388b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_348cb1cd9fd4388b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_348cb1cd9fd4388b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_348cb1cd9fd4388b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_348cb1cd9fd4388b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_348cb1cd9fd4388b)]
    fn reference_348cb1cd9fd4388b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_348cb1cd9fd4388b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e598bb1265269d2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E598BB1265269D2D,
        GROUP_NAME,
        "count_rust_m_const_admit_burst_e598bb1265269d2d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e598bb1265269d2d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e598bb1265269d2d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e598bb1265269d2d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e598bb1265269d2d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e598bb1265269d2d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e598bb1265269d2d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e598bb1265269d2d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e598bb1265269d2d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e598bb1265269d2d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e598bb1265269d2d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e598bb1265269d2d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e598bb1265269d2d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e598bb1265269d2d)]
    fn rust_e598bb1265269d2d(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e598bb1265269d2d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e598bb1265269d2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E598BB1265269D2D,
        GROUP_NAME,
        "count_rust_m_const_admit_burst_e598bb1265269d2d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e598bb1265269d2d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e598bb1265269d2d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e598bb1265269d2d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e598bb1265269d2d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e598bb1265269d2d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e598bb1265269d2d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e598bb1265269d2d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e598bb1265269d2d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e598bb1265269d2d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e598bb1265269d2d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e598bb1265269d2d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e598bb1265269d2d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e598bb1265269d2d)]
    fn reference_e598bb1265269d2d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e598bb1265269d2d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f7e1db555552301f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F7E1DB555552301F,
        GROUP_NAME,
        "count_rust_m_const_matrix_fan_f7e1db555552301f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f7e1db555552301f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f7e1db555552301f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f7e1db555552301f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f7e1db555552301f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f7e1db555552301f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f7e1db555552301f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f7e1db555552301f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f7e1db555552301f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f7e1db555552301f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f7e1db555552301f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f7e1db555552301f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f7e1db555552301f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f7e1db555552301f)]
    fn rust_f7e1db555552301f(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f7e1db555552301f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7e1db555552301f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7E1DB555552301F,
        GROUP_NAME,
        "count_rust_m_const_matrix_fan_f7e1db555552301f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7e1db555552301f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7e1db555552301f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7e1db555552301f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7e1db555552301f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7e1db555552301f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7e1db555552301f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7e1db555552301f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7e1db555552301f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7e1db555552301f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7e1db555552301f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7e1db555552301f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7e1db555552301f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7e1db555552301f)]
    fn reference_f7e1db555552301f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7e1db555552301f"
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
                criterion::BenchmarkId::new(RUST_7B476366044C395C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b476366044c395c(regime);
                    bencher.iter(|| rust_7b476366044c395c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B476366044C395C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b476366044c395c(regime);
                    bencher.iter(|| reference_7b476366044c395c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A0D78DCE6566988.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a0d78dce6566988(regime);
                    bencher.iter(|| rust_1a0d78dce6566988(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A0D78DCE6566988.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a0d78dce6566988(regime);
                    bencher.iter(|| reference_1a0d78dce6566988(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F94A119DD162A2F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f94a119dd162a2f5(regime);
                    bencher.iter(|| rust_f94a119dd162a2f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F94A119DD162A2F5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f94a119dd162a2f5(regime);
                    bencher.iter(|| reference_f94a119dd162a2f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_593CEAB9C4ADF769.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_593ceab9c4adf769(regime);
                    bencher.iter(|| rust_593ceab9c4adf769(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_593CEAB9C4ADF769.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_593ceab9c4adf769(regime);
                    bencher.iter(|| reference_593ceab9c4adf769(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_924DF0F07C59A0EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_924df0f07c59a0eb(regime);
                    bencher.iter(|| rust_924df0f07c59a0eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_924DF0F07C59A0EB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_924df0f07c59a0eb(regime);
                    bencher.iter(|| reference_924df0f07c59a0eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_798475BD77197BFF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_798475bd77197bff(regime);
                    bencher.iter(|| rust_798475bd77197bff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_798475BD77197BFF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_798475bd77197bff(regime);
                    bencher.iter(|| reference_798475bd77197bff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FAB242DFF68E2F9F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fab242dff68e2f9f(regime);
                    bencher.iter(|| rust_fab242dff68e2f9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FAB242DFF68E2F9F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fab242dff68e2f9f(regime);
                    bencher.iter(|| reference_fab242dff68e2f9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_46C63B6870F95C6D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_46c63b6870f95c6d(regime);
                    bencher.iter(|| rust_46c63b6870f95c6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_46C63B6870F95C6D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_46c63b6870f95c6d(regime);
                    bencher.iter(|| reference_46c63b6870f95c6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C6D8882A03780047.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c6d8882a03780047(regime);
                    bencher.iter(|| rust_c6d8882a03780047(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C6D8882A03780047.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c6d8882a03780047(regime);
                    bencher.iter(|| reference_c6d8882a03780047(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A4C4D710C9E6840B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a4c4d710c9e6840b(regime);
                    bencher.iter(|| rust_a4c4d710c9e6840b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A4C4D710C9E6840B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a4c4d710c9e6840b(regime);
                    bencher.iter(|| reference_a4c4d710c9e6840b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B9976EDDF2AD2655.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b9976eddf2ad2655(regime);
                    bencher.iter(|| rust_b9976eddf2ad2655(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B9976EDDF2AD2655.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b9976eddf2ad2655(regime);
                    bencher.iter(|| reference_b9976eddf2ad2655(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CCC108A6BB677993.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ccc108a6bb677993(regime);
                    bencher.iter(|| rust_ccc108a6bb677993(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CCC108A6BB677993.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ccc108a6bb677993(regime);
                    bencher.iter(|| reference_ccc108a6bb677993(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_154370B45E3F8A76.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_154370b45e3f8a76(regime);
                    bencher.iter(|| rust_154370b45e3f8a76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_154370B45E3F8A76.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_154370b45e3f8a76(regime);
                    bencher.iter(|| reference_154370b45e3f8a76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B7FE44F07E7AB79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b7fe44f07e7ab79(regime);
                    bencher.iter(|| rust_8b7fe44f07e7ab79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B7FE44F07E7AB79.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b7fe44f07e7ab79(regime);
                    bencher.iter(|| reference_8b7fe44f07e7ab79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_71E86DFE8DC68BA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_71e86dfe8dc68ba7(regime);
                    bencher.iter(|| rust_71e86dfe8dc68ba7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_71E86DFE8DC68BA7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_71e86dfe8dc68ba7(regime);
                    bencher.iter(|| reference_71e86dfe8dc68ba7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5CF5028FA5E8F020.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5cf5028fa5e8f020(regime);
                    bencher.iter(|| rust_5cf5028fa5e8f020(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5CF5028FA5E8F020.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5cf5028fa5e8f020(regime);
                    bencher.iter(|| reference_5cf5028fa5e8f020(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29282CE0EE379A97.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29282ce0ee379a97(regime);
                    bencher.iter(|| rust_29282ce0ee379a97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29282CE0EE379A97.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29282ce0ee379a97(regime);
                    bencher.iter(|| reference_29282ce0ee379a97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_31AB7CC049482557.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_31ab7cc049482557(regime);
                    bencher.iter(|| rust_31ab7cc049482557(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_31AB7CC049482557.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_31ab7cc049482557(regime);
                    bencher.iter(|| reference_31ab7cc049482557(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3F3BD8CEC20429B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3f3bd8cec20429b3(regime);
                    bencher.iter(|| rust_3f3bd8cec20429b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F3BD8CEC20429B3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f3bd8cec20429b3(regime);
                    bencher.iter(|| reference_3f3bd8cec20429b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8F5D05C33EE6F0EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8f5d05c33ee6f0ee(regime);
                    bencher.iter(|| rust_8f5d05c33ee6f0ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8F5D05C33EE6F0EE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8f5d05c33ee6f0ee(regime);
                    bencher.iter(|| reference_8f5d05c33ee6f0ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_94803C8809E414FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_94803c8809e414ff(regime);
                    bencher.iter(|| rust_94803c8809e414ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_94803C8809E414FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_94803c8809e414ff(regime);
                    bencher.iter(|| reference_94803c8809e414ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_547C7C25591AE836.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_547c7c25591ae836(regime);
                    bencher.iter(|| rust_547c7c25591ae836(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_547C7C25591AE836.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_547c7c25591ae836(regime);
                    bencher.iter(|| reference_547c7c25591ae836(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D5F4A5FF3777E5FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d5f4a5ff3777e5fa(regime);
                    bencher.iter(|| rust_d5f4a5ff3777e5fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D5F4A5FF3777E5FA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d5f4a5ff3777e5fa(regime);
                    bencher.iter(|| reference_d5f4a5ff3777e5fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_438137ABA1660E6F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_438137aba1660e6f(regime);
                    bencher.iter(|| rust_438137aba1660e6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_438137ABA1660E6F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_438137aba1660e6f(regime);
                    bencher.iter(|| reference_438137aba1660e6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D68827C14B6715E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d68827c14b6715e8(regime);
                    bencher.iter(|| rust_d68827c14b6715e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D68827C14B6715E8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d68827c14b6715e8(regime);
                    bencher.iter(|| reference_d68827c14b6715e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C859BF747C5E93C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c859bf747c5e93c5(regime);
                    bencher.iter(|| rust_c859bf747c5e93c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C859BF747C5E93C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c859bf747c5e93c5(regime);
                    bencher.iter(|| reference_c859bf747c5e93c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2BEB48C6723AA1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2beb48c6723aa1b(regime);
                    bencher.iter(|| rust_a2beb48c6723aa1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2BEB48C6723AA1B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2beb48c6723aa1b(regime);
                    bencher.iter(|| reference_a2beb48c6723aa1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E67DB2DD847EBF0E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e67db2dd847ebf0e(regime);
                    bencher.iter(|| rust_e67db2dd847ebf0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E67DB2DD847EBF0E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e67db2dd847ebf0e(regime);
                    bencher.iter(|| reference_e67db2dd847ebf0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_64BD1DE0E41E0F60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_64bd1de0e41e0f60(regime);
                    bencher.iter(|| rust_64bd1de0e41e0f60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_64BD1DE0E41E0F60.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_64bd1de0e41e0f60(regime);
                    bencher.iter(|| reference_64bd1de0e41e0f60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_348CB1CD9FD4388B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_348cb1cd9fd4388b(regime);
                    bencher.iter(|| rust_348cb1cd9fd4388b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_348CB1CD9FD4388B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_348cb1cd9fd4388b(regime);
                    bencher.iter(|| reference_348cb1cd9fd4388b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E598BB1265269D2D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e598bb1265269d2d(regime);
                    bencher.iter(|| rust_e598bb1265269d2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E598BB1265269D2D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e598bb1265269d2d(regime);
                    bencher.iter(|| reference_e598bb1265269d2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F7E1DB555552301F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f7e1db555552301f(regime);
                    bencher.iter(|| rust_f7e1db555552301f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7E1DB555552301F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7e1db555552301f(regime);
                    bencher.iter(|| reference_f7e1db555552301f(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_7B476366044C395C , REFERENCE_7B476366044C395C , RUST_1A0D78DCE6566988 , REFERENCE_1A0D78DCE6566988 , RUST_F94A119DD162A2F5 , REFERENCE_F94A119DD162A2F5 , RUST_593CEAB9C4ADF769 , REFERENCE_593CEAB9C4ADF769 , RUST_924DF0F07C59A0EB , REFERENCE_924DF0F07C59A0EB , RUST_798475BD77197BFF , REFERENCE_798475BD77197BFF , RUST_FAB242DFF68E2F9F , REFERENCE_FAB242DFF68E2F9F , RUST_46C63B6870F95C6D , REFERENCE_46C63B6870F95C6D , RUST_C6D8882A03780047 , REFERENCE_C6D8882A03780047 , RUST_A4C4D710C9E6840B , REFERENCE_A4C4D710C9E6840B , RUST_B9976EDDF2AD2655 , REFERENCE_B9976EDDF2AD2655 , RUST_CCC108A6BB677993 , REFERENCE_CCC108A6BB677993 , RUST_154370B45E3F8A76 , REFERENCE_154370B45E3F8A76 , RUST_8B7FE44F07E7AB79 , REFERENCE_8B7FE44F07E7AB79 , RUST_71E86DFE8DC68BA7 , REFERENCE_71E86DFE8DC68BA7 , RUST_5CF5028FA5E8F020 , REFERENCE_5CF5028FA5E8F020 , RUST_29282CE0EE379A97 , REFERENCE_29282CE0EE379A97 , RUST_31AB7CC049482557 , REFERENCE_31AB7CC049482557 , RUST_3F3BD8CEC20429B3 , REFERENCE_3F3BD8CEC20429B3 , RUST_8F5D05C33EE6F0EE , REFERENCE_8F5D05C33EE6F0EE , RUST_94803C8809E414FF , REFERENCE_94803C8809E414FF , RUST_547C7C25591AE836 , REFERENCE_547C7C25591AE836 , RUST_D5F4A5FF3777E5FA , REFERENCE_D5F4A5FF3777E5FA , RUST_438137ABA1660E6F , REFERENCE_438137ABA1660E6F , RUST_D68827C14B6715E8 , REFERENCE_D68827C14B6715E8 , RUST_C859BF747C5E93C5 , REFERENCE_C859BF747C5E93C5 , RUST_A2BEB48C6723AA1B , REFERENCE_A2BEB48C6723AA1B , RUST_E67DB2DD847EBF0E , REFERENCE_E67DB2DD847EBF0E , RUST_64BD1DE0E41E0F60 , REFERENCE_64BD1DE0E41E0F60 , RUST_348CB1CD9FD4388B , REFERENCE_348CB1CD9FD4388B , RUST_E598BB1265269D2D , REFERENCE_E598BB1265269D2D , RUST_F7E1DB555552301F , REFERENCE_F7E1DB555552301F] , } , } ,);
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
