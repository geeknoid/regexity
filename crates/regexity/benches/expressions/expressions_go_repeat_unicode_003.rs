//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_unicode_003";
regexity::regex!(Native0, "\\s*[0-9]+\\s*(.*)", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\s*[0-9]+\\s*(.*)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "[\\w./\\\\+@-]*[\\w-]{2,}\\.[A-Za-z][A-Za-z0-9]{0,7}",
    dialect = Go
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "[\\w./\\\\+@-]*[\\w-]{2,}\\.[A-Za-z][A-Za-z0-9]{0,7}",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, ".*\\.2xlarge", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, ".*\\.2xlarge", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, ".*\\.4xlarge", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, ".*\\.4xlarge", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, ".*\\.16xlarge", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, ".*\\.16xlarge", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, ".*\\.xlarge", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, ".*\\.xlarge", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, ".*\\.10xlarge", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, ".*\\.10xlarge", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, ".*\\.8xlarge", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, ".*\\.8xlarge", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\s*,", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\s*,", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, ".*\\.32xlarge", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, ".*\\.32xlarge", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, ".*\\.go", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, ".*\\.go", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, ".*\\.large", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, ".*\\.large", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, ".*/specifications/.+\\.gemspec", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, ".*/specifications/.+\\.gemspec", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    ".*/envs/.+/conda-meta/.+-.+-.+\\.json",
    dialect = Go
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    ".*/envs/.+/conda-meta/.+-.+-.+\\.json",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, ".*Invalid path '.*", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, ".*Invalid path '.*", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "(?s).*requires Dataverse.*", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "(?s).*requires Dataverse.*", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    ".*Invalid Solution Checker Rule Override.*",
    dialect = Go
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    ".*Invalid Solution Checker Rule Override.*",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "(?:\\s*<!-- .* -->\\s*)", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "(?:\\s*<!-- .* -->\\s*)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    ".*Remote branch .* not found in upstream origin.*",
    dialect = Go
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    ".*Remote branch .* not found in upstream origin.*",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, ".* repository .* does not exist.*", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, ".* repository .* does not exist.*", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    ".*/subscriptions/(?:.*)/resourceGroups/(?:.*)/providers/Microsoft.Compute/disks/(.+)",
    dialect = Go
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    ".*/subscriptions/(?:.*)/resourceGroups/(?:.*)/providers/Microsoft.Compute/disks/(.+)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "([^'\"])?\\{\\{", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "([^'\"])?\\{\\{", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "([^'\"])?\\[\\[", dialect = Go);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "([^'\"])?\\[\\[", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "'?(.*?)'?:\\s.*", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "'?(.*?)'?:\\s.*", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "\\/?\\d{4}\\/\\d{2}\\/\\d{2}-\\d{6}\\.\\d{2}\\/?",
    dialect = Go
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "\\/?\\d{4}\\/\\d{2}\\/\\d{2}-\\d{6}\\.\\d{2}\\/?",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "(?m),?\\s*\"", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "(?m),?\\s*\"", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "!?\\[([^\\]\\r\\n]+)\\]\\(([^)\\r\\n]+)\\)",
    dialect = Go
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "!?\\[([^\\]\\r\\n]+)\\]\\(([^)\\r\\n]+)\\)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "(?:✦|✧)\\s*([^♬◈❖⛉✓⛿»\\r\\n]+)", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "(?:✦|✧)\\s*([^♬◈❖⛉✓⛿»\\r\\n]+)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "\\sdata-i18n-([a-z][a-z0-9-]*)=\"([A-Za-z0-9_.]+)\"",
    dialect = Go
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "\\sdata-i18n-([a-z][a-z0-9-]*)=\"([A-Za-z0-9_.]+)\"",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\sdata-i18n=\"[A-Za-z0-9_.]+\"", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\sdata-i18n=\"[A-Za-z0-9_.]+\"", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "\\sandroid-.*teamcity@build\\.syncthing\\.net",
    dialect = Go
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "\\sandroid-.*teamcity@build\\.syncthing\\.net",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "\\sandroid-.*vagrant@basebox-stretch64",
    dialect = Go
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "\\sandroid-.*vagrant@basebox-stretch64",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 8242usize,
        id: "2a4066c529964403",
        pattern: "\\s*[0-9]+\\s*(.*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ethereum/go-ethereum/blob/af7c0fd8ee09de71b1034dbe6d1112556b49b59f/build/update-license.go",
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
        index: 15678usize,
        id: "56bb335c42ecebac",
        pattern: "[\\w./\\\\+@-]*[\\w-]{2,}\\.[A-Za-z][A-Za-z0-9]{0,7}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/JuliusBrussee/caveman/blob/17f9f2ec2377b0bfe16b52ee03a462e7f0a02bc8/rewriter/gate.go#L82",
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
        index: 3487usize,
        id: "0407b8cd8119cf08",
        pattern: ".*\\.2xlarge",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/client/fingerprint/env_aws.go",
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
        index: 3489usize,
        id: "2589ec6b3c67e68a",
        pattern: ".*\\.4xlarge",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/client/fingerprint/env_aws.go",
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
        index: 3486usize,
        id: "3ff90aee004d849f",
        pattern: ".*\\.16xlarge",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/client/fingerprint/env_aws.go",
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
        index: 3497usize,
        id: "504e47ccfff86838",
        pattern: ".*\\.xlarge",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/client/fingerprint/env_aws.go",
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
        index: 3485usize,
        id: "5200c174c8746a81",
        pattern: ".*\\.10xlarge",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/client/fingerprint/env_aws.go",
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
        index: 3490usize,
        id: "5ae40525f623ff9e",
        pattern: ".*\\.8xlarge",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/client/fingerprint/env_aws.go",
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
        index: 8217usize,
        id: "65dee83d60ca120e",
        pattern: "\\s*,",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/kubectl/pkg/cmd/expose/expose.go",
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
        index: 3488usize,
        id: "8fd8f55ad49791ed",
        pattern: ".*\\.32xlarge",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/client/fingerprint/env_aws.go",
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
        index: 3494usize,
        id: "d6113bfa87242211",
        pattern: ".*\\.go",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/hack/conformance/check_conformance_test_requirements.go",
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
        index: 3495usize,
        id: "f41ad27af1c10d86",
        pattern: ".*\\.large",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/client/fingerprint/env_aws.go",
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
        index: 3443usize,
        id: "ded5853c313133a0",
        pattern: ".*/specifications/.+\\.gemspec",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/fanal/analyzer/language/ruby/gemspec/gemspec.go",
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
        index: 3441usize,
        id: "c4754fe58dc185a4",
        pattern: ".*/envs/.+/conda-meta/.+-.+-.+\\.json",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/fanal/analyzer/language/conda/meta/meta.go",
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
        index: 3460usize,
        id: "24e1c94a213ff96a",
        pattern: ".*Invalid path '.*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/services/repository/files/temp_repo.go",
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
        index: 16068usize,
        id: "4bc33131b8b38b8d",
        pattern: "(?s).*requires Dataverse.*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/microsoft/terraform-provider-power-platform/blob/890654d5418c1ebb664687ea5501c534ed99e878/internal/services/managed_environment/resource_managed_environment_test.go#L1089",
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
        index: 16066usize,
        id: "c693b8db4aa3857a",
        pattern: ".*Invalid Solution Checker Rule Override.*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/microsoft/terraform-provider-power-platform/blob/890654d5418c1ebb664687ea5501c534ed99e878/internal/services/managed_environment/resource_managed_environment_test.go#L596",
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
        index: 1010usize,
        id: "5f986b5859c034e2",
        pattern: "(?:\\s*<!-- .* -->\\s*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/tools/readme_linter/rules.go",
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
        index: 3465usize,
        id: "74b7d20ef4273c60",
        pattern: ".*Remote branch .* not found in upstream origin.*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/services/repository/files/temp_repo.go",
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
        index: 3420usize,
        id: "92715e53977c18cc",
        pattern: ".* repository .* does not exist.*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/services/repository/files/temp_repo.go",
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
        index: 3444usize,
        id: "99ff7e7f02dccfda",
        pattern: ".*/subscriptions/(?:.*)/resourceGroups/(?:.*)/providers/Microsoft.Compute/disks/(.+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/csi-translation-lib/plugins/azure_disk.go",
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
        index: 2468usize,
        id: "6c37e97a596c4a5a",
        pattern: "([^'\"])?\\{\\{",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pocketbase/pocketbase/blob/bc8ffed4e7265a70a6e8de76c0b0b48b945e19ef/core/base.go",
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
        index: 2467usize,
        id: "8167297af66be95a",
        pattern: "([^'\"])?\\[\\[",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pocketbase/pocketbase/blob/bc8ffed4e7265a70a6e8de76c0b0b48b945e19ef/core/base.go",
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
        index: 479usize,
        id: "56a258eecc57674a",
        pattern: "'?(.*?)'?:\\s.*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/publisher/htmlElementsCollector.go",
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
        index: 16639usize,
        id: "2c0ccf0b6ccac772",
        pattern: "\\/?\\d{4}\\/\\d{2}\\/\\d{2}-\\d{6}\\.\\d{2}\\/?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cockroachdb/cockroach/blob/8812064a015d2faf99d3fc7e15880f94042954b0/pkg/backup/backuputils/utils.go#L176",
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
        index: 1648usize,
        id: "85347f6e4470133a",
        pattern: "(?m),?\\s*\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/caddyserver/caddy/blob/d6637934e866e34f5676210f8a409b139098f954/admin.go",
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
        index: 15615usize,
        id: "c25229fe8f111492",
        pattern: "!?\\[([^\\]\\r\\n]+)\\]\\(([^)\\r\\n]+)\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/openclaw/openclaw/blob/265d34e54e94266ca69acb92991723d3aef53542/scripts/docs-i18n/masking.go#L14",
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
        index: 16461usize,
        id: "954590a9172a16dc",
        pattern: "(?:✦|✧)\\s*([^♬◈❖⛉✓⛿»\\r\\n]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/godver3/mediastorm/blob/90741735e6d42c254fb2b31c93644b5bff6fec04/backend/services/debrid/scraper_aiostreams.go#L276",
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
        index: 16017usize,
        id: "e3c13630df9e7b1a",
        pattern: "\\sdata-i18n-([a-z][a-z0-9-]*)=\"([A-Za-z0-9_.]+)\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/timoheimonen/securememo.app/blob/633b23914ab956111c50f07f986af2b75f1fe6e8/internal/server/i18n.go#L110",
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
        index: 16016usize,
        id: "687d56429432984e",
        pattern: "\\sdata-i18n=\"[A-Za-z0-9_.]+\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/timoheimonen/securememo.app/blob/633b23914ab956111c50f07f986af2b75f1fe6e8/internal/server/i18n.go#L108",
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
        index: 8344usize,
        id: "570d26be1ab26990",
        pattern: "\\sandroid-.*teamcity@build\\.syncthing\\.net",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/cmd/infra/ursrv/serve/serve.go",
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
        index: 8345usize,
        id: "9b5c3a63b14f41b7",
        pattern: "\\sandroid-.*vagrant@basebox-stretch64",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/cmd/infra/ursrv/serve/serve.go",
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
    fn setup_rust_2a4066c529964403(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2A4066C529964403,
        GROUP_NAME,
        "count_rust_s_0_9_s_2a4066c529964403"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2a4066c529964403)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2a4066c529964403)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2a4066c529964403)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2a4066c529964403)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2a4066c529964403)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2a4066c529964403)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2a4066c529964403)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2a4066c529964403)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2a4066c529964403)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2a4066c529964403)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2a4066c529964403)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2a4066c529964403)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2a4066c529964403)]
    fn rust_2a4066c529964403(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2a4066c529964403"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2a4066c529964403(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2A4066C529964403,
        GROUP_NAME,
        "count_rust_s_0_9_s_2a4066c529964403"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2a4066c529964403)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2a4066c529964403)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2a4066c529964403)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2a4066c529964403)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2a4066c529964403)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2a4066c529964403)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2a4066c529964403)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2a4066c529964403)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2a4066c529964403)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2a4066c529964403)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2a4066c529964403)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2a4066c529964403)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2a4066c529964403)]
    fn reference_2a4066c529964403(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2a4066c529964403"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_56bb335c42ecebac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_56BB335C42ECEBAC,
        GROUP_NAME,
        "count_rust_w_w_2_a_56bb335c42ecebac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_56bb335c42ecebac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_56bb335c42ecebac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_56bb335c42ecebac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_56bb335c42ecebac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_56bb335c42ecebac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_56bb335c42ecebac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_56bb335c42ecebac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_56bb335c42ecebac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_56bb335c42ecebac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_56bb335c42ecebac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_56bb335c42ecebac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_56bb335c42ecebac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_56bb335c42ecebac)]
    fn rust_56bb335c42ecebac(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_56bb335c42ecebac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_56bb335c42ecebac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_56BB335C42ECEBAC,
        GROUP_NAME,
        "count_rust_w_w_2_a_56bb335c42ecebac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_56bb335c42ecebac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_56bb335c42ecebac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_56bb335c42ecebac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_56bb335c42ecebac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_56bb335c42ecebac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_56bb335c42ecebac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_56bb335c42ecebac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_56bb335c42ecebac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_56bb335c42ecebac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_56bb335c42ecebac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_56bb335c42ecebac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_56bb335c42ecebac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_56bb335c42ecebac)]
    fn reference_56bb335c42ecebac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_56bb335c42ecebac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0407b8cd8119cf08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0407B8CD8119CF08,
        GROUP_NAME,
        "count_rust_2xlarge_0407b8cd8119cf08"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0407b8cd8119cf08)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0407b8cd8119cf08)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0407b8cd8119cf08)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0407b8cd8119cf08)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0407b8cd8119cf08)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0407b8cd8119cf08)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0407b8cd8119cf08)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0407b8cd8119cf08)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0407b8cd8119cf08)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0407b8cd8119cf08)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0407b8cd8119cf08)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0407b8cd8119cf08)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0407b8cd8119cf08)]
    fn rust_0407b8cd8119cf08(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0407b8cd8119cf08"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0407b8cd8119cf08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0407B8CD8119CF08,
        GROUP_NAME,
        "count_rust_2xlarge_0407b8cd8119cf08"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0407b8cd8119cf08)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0407b8cd8119cf08)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0407b8cd8119cf08)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0407b8cd8119cf08)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0407b8cd8119cf08)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0407b8cd8119cf08)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0407b8cd8119cf08)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0407b8cd8119cf08)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0407b8cd8119cf08)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0407b8cd8119cf08)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0407b8cd8119cf08)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0407b8cd8119cf08)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0407b8cd8119cf08)]
    fn reference_0407b8cd8119cf08(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0407b8cd8119cf08"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2589ec6b3c67e68a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2589EC6B3C67E68A,
        GROUP_NAME,
        "count_rust_4xlarge_2589ec6b3c67e68a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2589ec6b3c67e68a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2589ec6b3c67e68a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2589ec6b3c67e68a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2589ec6b3c67e68a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2589ec6b3c67e68a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2589ec6b3c67e68a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2589ec6b3c67e68a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2589ec6b3c67e68a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2589ec6b3c67e68a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2589ec6b3c67e68a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2589ec6b3c67e68a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2589ec6b3c67e68a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2589ec6b3c67e68a)]
    fn rust_2589ec6b3c67e68a(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2589ec6b3c67e68a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2589ec6b3c67e68a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2589EC6B3C67E68A,
        GROUP_NAME,
        "count_rust_4xlarge_2589ec6b3c67e68a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2589ec6b3c67e68a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2589ec6b3c67e68a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2589ec6b3c67e68a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2589ec6b3c67e68a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2589ec6b3c67e68a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2589ec6b3c67e68a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2589ec6b3c67e68a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2589ec6b3c67e68a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2589ec6b3c67e68a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2589ec6b3c67e68a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2589ec6b3c67e68a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2589ec6b3c67e68a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2589ec6b3c67e68a)]
    fn reference_2589ec6b3c67e68a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2589ec6b3c67e68a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3ff90aee004d849f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3FF90AEE004D849F,
        GROUP_NAME,
        "count_rust_16xlarge_3ff90aee004d849f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3ff90aee004d849f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3ff90aee004d849f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3ff90aee004d849f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3ff90aee004d849f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3ff90aee004d849f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3ff90aee004d849f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3ff90aee004d849f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3ff90aee004d849f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3ff90aee004d849f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3ff90aee004d849f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3ff90aee004d849f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3ff90aee004d849f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3ff90aee004d849f)]
    fn rust_3ff90aee004d849f(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3ff90aee004d849f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3ff90aee004d849f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3FF90AEE004D849F,
        GROUP_NAME,
        "count_rust_16xlarge_3ff90aee004d849f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3ff90aee004d849f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3ff90aee004d849f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3ff90aee004d849f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3ff90aee004d849f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3ff90aee004d849f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3ff90aee004d849f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3ff90aee004d849f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3ff90aee004d849f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3ff90aee004d849f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3ff90aee004d849f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3ff90aee004d849f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3ff90aee004d849f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3ff90aee004d849f)]
    fn reference_3ff90aee004d849f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3ff90aee004d849f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_504e47ccfff86838(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_504E47CCFFF86838,
        GROUP_NAME,
        "count_rust_xlarge_504e47ccfff86838"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_504e47ccfff86838)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_504e47ccfff86838)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_504e47ccfff86838)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_504e47ccfff86838)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_504e47ccfff86838)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_504e47ccfff86838)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_504e47ccfff86838)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_504e47ccfff86838)]
    #[bench::space_run(args = (8usize), setup = setup_rust_504e47ccfff86838)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_504e47ccfff86838)]
    #[bench::alternating(args = (10usize), setup = setup_rust_504e47ccfff86838)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_504e47ccfff86838)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_504e47ccfff86838)]
    fn rust_504e47ccfff86838(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_504e47ccfff86838"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_504e47ccfff86838(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_504E47CCFFF86838,
        GROUP_NAME,
        "count_rust_xlarge_504e47ccfff86838"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_504e47ccfff86838)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_504e47ccfff86838)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_504e47ccfff86838)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_504e47ccfff86838)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_504e47ccfff86838)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_504e47ccfff86838)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_504e47ccfff86838)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_504e47ccfff86838)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_504e47ccfff86838)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_504e47ccfff86838)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_504e47ccfff86838)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_504e47ccfff86838)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_504e47ccfff86838)]
    fn reference_504e47ccfff86838(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_504e47ccfff86838"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5200c174c8746a81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5200C174C8746A81,
        GROUP_NAME,
        "count_rust_10xlarge_5200c174c8746a81"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5200c174c8746a81)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5200c174c8746a81)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5200c174c8746a81)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5200c174c8746a81)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5200c174c8746a81)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5200c174c8746a81)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5200c174c8746a81)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5200c174c8746a81)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5200c174c8746a81)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5200c174c8746a81)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5200c174c8746a81)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5200c174c8746a81)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5200c174c8746a81)]
    fn rust_5200c174c8746a81(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5200c174c8746a81"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5200c174c8746a81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5200C174C8746A81,
        GROUP_NAME,
        "count_rust_10xlarge_5200c174c8746a81"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5200c174c8746a81)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5200c174c8746a81)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5200c174c8746a81)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5200c174c8746a81)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5200c174c8746a81)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5200c174c8746a81)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5200c174c8746a81)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5200c174c8746a81)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5200c174c8746a81)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5200c174c8746a81)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5200c174c8746a81)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5200c174c8746a81)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5200c174c8746a81)]
    fn reference_5200c174c8746a81(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5200c174c8746a81"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ae40525f623ff9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5AE40525F623FF9E,
        GROUP_NAME,
        "count_rust_8xlarge_5ae40525f623ff9e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5ae40525f623ff9e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ae40525f623ff9e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ae40525f623ff9e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ae40525f623ff9e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ae40525f623ff9e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ae40525f623ff9e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ae40525f623ff9e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ae40525f623ff9e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ae40525f623ff9e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ae40525f623ff9e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ae40525f623ff9e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ae40525f623ff9e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ae40525f623ff9e)]
    fn rust_5ae40525f623ff9e(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ae40525f623ff9e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ae40525f623ff9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5AE40525F623FF9E,
        GROUP_NAME,
        "count_rust_8xlarge_5ae40525f623ff9e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ae40525f623ff9e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ae40525f623ff9e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ae40525f623ff9e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ae40525f623ff9e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ae40525f623ff9e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ae40525f623ff9e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ae40525f623ff9e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ae40525f623ff9e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ae40525f623ff9e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ae40525f623ff9e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ae40525f623ff9e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ae40525f623ff9e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ae40525f623ff9e)]
    fn reference_5ae40525f623ff9e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ae40525f623ff9e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_65dee83d60ca120e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_65DEE83D60CA120E, GROUP_NAME, "count_rust_s_65dee83d60ca120e")]
    #[bench::empty(args = (0usize), setup = setup_rust_65dee83d60ca120e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_65dee83d60ca120e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_65dee83d60ca120e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_65dee83d60ca120e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_65dee83d60ca120e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_65dee83d60ca120e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_65dee83d60ca120e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_65dee83d60ca120e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_65dee83d60ca120e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_65dee83d60ca120e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_65dee83d60ca120e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_65dee83d60ca120e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_65dee83d60ca120e)]
    fn rust_65dee83d60ca120e(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_65dee83d60ca120e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_65dee83d60ca120e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_65DEE83D60CA120E,
        GROUP_NAME,
        "count_rust_s_65dee83d60ca120e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_65dee83d60ca120e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_65dee83d60ca120e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_65dee83d60ca120e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_65dee83d60ca120e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_65dee83d60ca120e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_65dee83d60ca120e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_65dee83d60ca120e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_65dee83d60ca120e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_65dee83d60ca120e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_65dee83d60ca120e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_65dee83d60ca120e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_65dee83d60ca120e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_65dee83d60ca120e)]
    fn reference_65dee83d60ca120e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_65dee83d60ca120e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8fd8f55ad49791ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8FD8F55AD49791ED,
        GROUP_NAME,
        "count_rust_32xlarge_8fd8f55ad49791ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8fd8f55ad49791ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8fd8f55ad49791ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8fd8f55ad49791ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8fd8f55ad49791ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8fd8f55ad49791ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8fd8f55ad49791ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8fd8f55ad49791ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8fd8f55ad49791ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8fd8f55ad49791ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8fd8f55ad49791ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8fd8f55ad49791ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8fd8f55ad49791ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8fd8f55ad49791ed)]
    fn rust_8fd8f55ad49791ed(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8fd8f55ad49791ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8fd8f55ad49791ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8FD8F55AD49791ED,
        GROUP_NAME,
        "count_rust_32xlarge_8fd8f55ad49791ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8fd8f55ad49791ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8fd8f55ad49791ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8fd8f55ad49791ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8fd8f55ad49791ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8fd8f55ad49791ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8fd8f55ad49791ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8fd8f55ad49791ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8fd8f55ad49791ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8fd8f55ad49791ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8fd8f55ad49791ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8fd8f55ad49791ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8fd8f55ad49791ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8fd8f55ad49791ed)]
    fn reference_8fd8f55ad49791ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8fd8f55ad49791ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d6113bfa87242211(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D6113BFA87242211, GROUP_NAME, "count_rust_go_d6113bfa87242211")]
    #[bench::empty(args = (0usize), setup = setup_rust_d6113bfa87242211)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d6113bfa87242211)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d6113bfa87242211)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d6113bfa87242211)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d6113bfa87242211)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d6113bfa87242211)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d6113bfa87242211)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d6113bfa87242211)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d6113bfa87242211)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d6113bfa87242211)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d6113bfa87242211)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d6113bfa87242211)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d6113bfa87242211)]
    fn rust_d6113bfa87242211(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d6113bfa87242211"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d6113bfa87242211(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D6113BFA87242211,
        GROUP_NAME,
        "count_rust_go_d6113bfa87242211"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d6113bfa87242211)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d6113bfa87242211)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d6113bfa87242211)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d6113bfa87242211)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d6113bfa87242211)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d6113bfa87242211)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d6113bfa87242211)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d6113bfa87242211)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d6113bfa87242211)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d6113bfa87242211)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d6113bfa87242211)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d6113bfa87242211)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d6113bfa87242211)]
    fn reference_d6113bfa87242211(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d6113bfa87242211"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f41ad27af1c10d86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F41AD27AF1C10D86, GROUP_NAME, "count_rust_large_f41ad27af1c10d86")]
    #[bench::empty(args = (0usize), setup = setup_rust_f41ad27af1c10d86)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f41ad27af1c10d86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f41ad27af1c10d86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f41ad27af1c10d86)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f41ad27af1c10d86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f41ad27af1c10d86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f41ad27af1c10d86)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f41ad27af1c10d86)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f41ad27af1c10d86)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f41ad27af1c10d86)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f41ad27af1c10d86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f41ad27af1c10d86)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f41ad27af1c10d86)]
    fn rust_f41ad27af1c10d86(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f41ad27af1c10d86"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f41ad27af1c10d86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F41AD27AF1C10D86,
        GROUP_NAME,
        "count_rust_large_f41ad27af1c10d86"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f41ad27af1c10d86)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f41ad27af1c10d86)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f41ad27af1c10d86)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f41ad27af1c10d86)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f41ad27af1c10d86)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f41ad27af1c10d86)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f41ad27af1c10d86)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f41ad27af1c10d86)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f41ad27af1c10d86)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f41ad27af1c10d86)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f41ad27af1c10d86)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f41ad27af1c10d86)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f41ad27af1c10d86)]
    fn reference_f41ad27af1c10d86(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f41ad27af1c10d86"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ded5853c313133a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DED5853C313133A0,
        GROUP_NAME,
        "count_rust_specifications_gemspec_ded5853c313133a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ded5853c313133a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ded5853c313133a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ded5853c313133a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ded5853c313133a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ded5853c313133a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ded5853c313133a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ded5853c313133a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ded5853c313133a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ded5853c313133a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ded5853c313133a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ded5853c313133a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ded5853c313133a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ded5853c313133a0)]
    fn rust_ded5853c313133a0(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ded5853c313133a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ded5853c313133a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DED5853C313133A0,
        GROUP_NAME,
        "count_rust_specifications_gemspec_ded5853c313133a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ded5853c313133a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ded5853c313133a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ded5853c313133a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ded5853c313133a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ded5853c313133a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ded5853c313133a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ded5853c313133a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ded5853c313133a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ded5853c313133a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ded5853c313133a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ded5853c313133a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ded5853c313133a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ded5853c313133a0)]
    fn reference_ded5853c313133a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ded5853c313133a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c4754fe58dc185a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C4754FE58DC185A4,
        GROUP_NAME,
        "count_rust_envs_conda_meta_json_c4754fe58dc185a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c4754fe58dc185a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c4754fe58dc185a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c4754fe58dc185a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c4754fe58dc185a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c4754fe58dc185a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c4754fe58dc185a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c4754fe58dc185a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c4754fe58dc185a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c4754fe58dc185a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c4754fe58dc185a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c4754fe58dc185a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c4754fe58dc185a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c4754fe58dc185a4)]
    fn rust_c4754fe58dc185a4(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c4754fe58dc185a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c4754fe58dc185a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C4754FE58DC185A4,
        GROUP_NAME,
        "count_rust_envs_conda_meta_json_c4754fe58dc185a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c4754fe58dc185a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c4754fe58dc185a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c4754fe58dc185a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c4754fe58dc185a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c4754fe58dc185a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c4754fe58dc185a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c4754fe58dc185a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c4754fe58dc185a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c4754fe58dc185a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c4754fe58dc185a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c4754fe58dc185a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c4754fe58dc185a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c4754fe58dc185a4)]
    fn reference_c4754fe58dc185a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c4754fe58dc185a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_24e1c94a213ff96a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_24E1C94A213FF96A,
        GROUP_NAME,
        "count_rust_invalid_path_24e1c94a213ff96a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_24e1c94a213ff96a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_24e1c94a213ff96a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_24e1c94a213ff96a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_24e1c94a213ff96a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_24e1c94a213ff96a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_24e1c94a213ff96a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_24e1c94a213ff96a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_24e1c94a213ff96a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_24e1c94a213ff96a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_24e1c94a213ff96a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_24e1c94a213ff96a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_24e1c94a213ff96a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_24e1c94a213ff96a)]
    fn rust_24e1c94a213ff96a(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_24e1c94a213ff96a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_24e1c94a213ff96a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_24E1C94A213FF96A,
        GROUP_NAME,
        "count_rust_invalid_path_24e1c94a213ff96a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_24e1c94a213ff96a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_24e1c94a213ff96a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_24e1c94a213ff96a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_24e1c94a213ff96a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_24e1c94a213ff96a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_24e1c94a213ff96a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_24e1c94a213ff96a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_24e1c94a213ff96a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_24e1c94a213ff96a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_24e1c94a213ff96a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_24e1c94a213ff96a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_24e1c94a213ff96a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_24e1c94a213ff96a)]
    fn reference_24e1c94a213ff96a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_24e1c94a213ff96a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4bc33131b8b38b8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4BC33131B8B38B8D,
        GROUP_NAME,
        "count_rust_s_requires_dataverse_4bc33131b8b38b8d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4bc33131b8b38b8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4bc33131b8b38b8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4bc33131b8b38b8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4bc33131b8b38b8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4bc33131b8b38b8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4bc33131b8b38b8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4bc33131b8b38b8d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4bc33131b8b38b8d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4bc33131b8b38b8d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4bc33131b8b38b8d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4bc33131b8b38b8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4bc33131b8b38b8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4bc33131b8b38b8d)]
    fn rust_4bc33131b8b38b8d(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4bc33131b8b38b8d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4bc33131b8b38b8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4BC33131B8B38B8D,
        GROUP_NAME,
        "count_rust_s_requires_dataverse_4bc33131b8b38b8d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4bc33131b8b38b8d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4bc33131b8b38b8d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4bc33131b8b38b8d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4bc33131b8b38b8d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4bc33131b8b38b8d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4bc33131b8b38b8d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4bc33131b8b38b8d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4bc33131b8b38b8d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4bc33131b8b38b8d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4bc33131b8b38b8d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4bc33131b8b38b8d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4bc33131b8b38b8d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4bc33131b8b38b8d)]
    fn reference_4bc33131b8b38b8d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4bc33131b8b38b8d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c693b8db4aa3857a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C693B8DB4AA3857A,
        GROUP_NAME,
        "count_rust_invalid_solution_checker_rul_c693b8db4aa3857a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c693b8db4aa3857a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c693b8db4aa3857a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c693b8db4aa3857a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c693b8db4aa3857a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c693b8db4aa3857a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c693b8db4aa3857a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c693b8db4aa3857a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c693b8db4aa3857a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c693b8db4aa3857a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c693b8db4aa3857a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c693b8db4aa3857a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c693b8db4aa3857a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c693b8db4aa3857a)]
    fn rust_c693b8db4aa3857a(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c693b8db4aa3857a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c693b8db4aa3857a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C693B8DB4AA3857A,
        GROUP_NAME,
        "count_rust_invalid_solution_checker_rul_c693b8db4aa3857a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c693b8db4aa3857a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c693b8db4aa3857a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c693b8db4aa3857a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c693b8db4aa3857a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c693b8db4aa3857a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c693b8db4aa3857a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c693b8db4aa3857a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c693b8db4aa3857a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c693b8db4aa3857a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c693b8db4aa3857a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c693b8db4aa3857a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c693b8db4aa3857a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c693b8db4aa3857a)]
    fn reference_c693b8db4aa3857a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c693b8db4aa3857a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5f986b5859c034e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5F986B5859C034E2, GROUP_NAME, "count_rust_s_s_5f986b5859c034e2")]
    #[bench::empty(args = (0usize), setup = setup_rust_5f986b5859c034e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5f986b5859c034e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5f986b5859c034e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5f986b5859c034e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5f986b5859c034e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5f986b5859c034e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5f986b5859c034e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5f986b5859c034e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5f986b5859c034e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5f986b5859c034e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5f986b5859c034e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5f986b5859c034e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5f986b5859c034e2)]
    fn rust_5f986b5859c034e2(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5f986b5859c034e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f986b5859c034e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F986B5859C034E2,
        GROUP_NAME,
        "count_rust_s_s_5f986b5859c034e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f986b5859c034e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f986b5859c034e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f986b5859c034e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f986b5859c034e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f986b5859c034e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f986b5859c034e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f986b5859c034e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f986b5859c034e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f986b5859c034e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f986b5859c034e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f986b5859c034e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f986b5859c034e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f986b5859c034e2)]
    fn reference_5f986b5859c034e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f986b5859c034e2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_74b7d20ef4273c60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_74B7D20EF4273C60,
        GROUP_NAME,
        "count_rust_remote_branch_not_found_74b7d20ef4273c60"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_74b7d20ef4273c60)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_74b7d20ef4273c60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_74b7d20ef4273c60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_74b7d20ef4273c60)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_74b7d20ef4273c60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_74b7d20ef4273c60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_74b7d20ef4273c60)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_74b7d20ef4273c60)]
    #[bench::space_run(args = (8usize), setup = setup_rust_74b7d20ef4273c60)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_74b7d20ef4273c60)]
    #[bench::alternating(args = (10usize), setup = setup_rust_74b7d20ef4273c60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_74b7d20ef4273c60)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_74b7d20ef4273c60)]
    fn rust_74b7d20ef4273c60(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_74b7d20ef4273c60"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_74b7d20ef4273c60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_74B7D20EF4273C60,
        GROUP_NAME,
        "count_rust_remote_branch_not_found_74b7d20ef4273c60"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_74b7d20ef4273c60)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_74b7d20ef4273c60)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_74b7d20ef4273c60)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_74b7d20ef4273c60)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_74b7d20ef4273c60)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_74b7d20ef4273c60)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_74b7d20ef4273c60)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_74b7d20ef4273c60)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_74b7d20ef4273c60)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_74b7d20ef4273c60)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_74b7d20ef4273c60)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_74b7d20ef4273c60)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_74b7d20ef4273c60)]
    fn reference_74b7d20ef4273c60(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_74b7d20ef4273c60"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_92715e53977c18cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_92715E53977C18CC,
        GROUP_NAME,
        "count_rust_repository_does_not_exist_92715e53977c18cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_92715e53977c18cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_92715e53977c18cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_92715e53977c18cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_92715e53977c18cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_92715e53977c18cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_92715e53977c18cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_92715e53977c18cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_92715e53977c18cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_92715e53977c18cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_92715e53977c18cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_92715e53977c18cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_92715e53977c18cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_92715e53977c18cc)]
    fn rust_92715e53977c18cc(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_92715e53977c18cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_92715e53977c18cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_92715E53977C18CC,
        GROUP_NAME,
        "count_rust_repository_does_not_exist_92715e53977c18cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_92715e53977c18cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_92715e53977c18cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_92715e53977c18cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_92715e53977c18cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_92715e53977c18cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_92715e53977c18cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_92715e53977c18cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_92715e53977c18cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_92715e53977c18cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_92715e53977c18cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_92715e53977c18cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_92715e53977c18cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_92715e53977c18cc)]
    fn reference_92715e53977c18cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_92715e53977c18cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_99ff7e7f02dccfda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_99FF7E7F02DCCFDA,
        GROUP_NAME,
        "count_rust_subscriptions_resourcegroups_99ff7e7f02dccfda"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_99ff7e7f02dccfda)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_99ff7e7f02dccfda)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_99ff7e7f02dccfda)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_99ff7e7f02dccfda)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_99ff7e7f02dccfda)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_99ff7e7f02dccfda)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_99ff7e7f02dccfda)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_99ff7e7f02dccfda)]
    #[bench::space_run(args = (8usize), setup = setup_rust_99ff7e7f02dccfda)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_99ff7e7f02dccfda)]
    #[bench::alternating(args = (10usize), setup = setup_rust_99ff7e7f02dccfda)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_99ff7e7f02dccfda)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_99ff7e7f02dccfda)]
    fn rust_99ff7e7f02dccfda(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_99ff7e7f02dccfda"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_99ff7e7f02dccfda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_99FF7E7F02DCCFDA,
        GROUP_NAME,
        "count_rust_subscriptions_resourcegroups_99ff7e7f02dccfda"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_99ff7e7f02dccfda)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_99ff7e7f02dccfda)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_99ff7e7f02dccfda)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_99ff7e7f02dccfda)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_99ff7e7f02dccfda)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_99ff7e7f02dccfda)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_99ff7e7f02dccfda)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_99ff7e7f02dccfda)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_99ff7e7f02dccfda)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_99ff7e7f02dccfda)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_99ff7e7f02dccfda)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_99ff7e7f02dccfda)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_99ff7e7f02dccfda)]
    fn reference_99ff7e7f02dccfda(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_99ff7e7f02dccfda"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c37e97a596c4a5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6C37E97A596C4A5A,
        GROUP_NAME,
        "count_rust_pattern_6c37e97a596c4a5a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6c37e97a596c4a5a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c37e97a596c4a5a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c37e97a596c4a5a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c37e97a596c4a5a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c37e97a596c4a5a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c37e97a596c4a5a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c37e97a596c4a5a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c37e97a596c4a5a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c37e97a596c4a5a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c37e97a596c4a5a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c37e97a596c4a5a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c37e97a596c4a5a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c37e97a596c4a5a)]
    fn rust_6c37e97a596c4a5a(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c37e97a596c4a5a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c37e97a596c4a5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C37E97A596C4A5A,
        GROUP_NAME,
        "count_rust_pattern_6c37e97a596c4a5a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c37e97a596c4a5a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c37e97a596c4a5a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c37e97a596c4a5a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c37e97a596c4a5a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c37e97a596c4a5a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c37e97a596c4a5a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c37e97a596c4a5a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c37e97a596c4a5a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c37e97a596c4a5a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c37e97a596c4a5a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c37e97a596c4a5a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c37e97a596c4a5a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c37e97a596c4a5a)]
    fn reference_6c37e97a596c4a5a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c37e97a596c4a5a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8167297af66be95a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8167297AF66BE95A,
        GROUP_NAME,
        "count_rust_pattern_8167297af66be95a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8167297af66be95a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8167297af66be95a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8167297af66be95a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8167297af66be95a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8167297af66be95a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8167297af66be95a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8167297af66be95a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8167297af66be95a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8167297af66be95a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8167297af66be95a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8167297af66be95a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8167297af66be95a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8167297af66be95a)]
    fn rust_8167297af66be95a(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8167297af66be95a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8167297af66be95a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8167297AF66BE95A,
        GROUP_NAME,
        "count_rust_pattern_8167297af66be95a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8167297af66be95a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8167297af66be95a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8167297af66be95a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8167297af66be95a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8167297af66be95a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8167297af66be95a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8167297af66be95a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8167297af66be95a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8167297af66be95a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8167297af66be95a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8167297af66be95a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8167297af66be95a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8167297af66be95a)]
    fn reference_8167297af66be95a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8167297af66be95a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_56a258eecc57674a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_56A258EECC57674A, GROUP_NAME, "count_rust_s_56a258eecc57674a")]
    #[bench::empty(args = (0usize), setup = setup_rust_56a258eecc57674a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_56a258eecc57674a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_56a258eecc57674a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_56a258eecc57674a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_56a258eecc57674a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_56a258eecc57674a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_56a258eecc57674a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_56a258eecc57674a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_56a258eecc57674a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_56a258eecc57674a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_56a258eecc57674a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_56a258eecc57674a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_56a258eecc57674a)]
    fn rust_56a258eecc57674a(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_56a258eecc57674a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_56a258eecc57674a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_56A258EECC57674A,
        GROUP_NAME,
        "count_rust_s_56a258eecc57674a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_56a258eecc57674a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_56a258eecc57674a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_56a258eecc57674a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_56a258eecc57674a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_56a258eecc57674a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_56a258eecc57674a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_56a258eecc57674a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_56a258eecc57674a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_56a258eecc57674a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_56a258eecc57674a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_56a258eecc57674a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_56a258eecc57674a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_56a258eecc57674a)]
    fn reference_56a258eecc57674a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_56a258eecc57674a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2c0ccf0b6ccac772(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2C0CCF0B6CCAC772,
        GROUP_NAME,
        "count_rust_d_4_d_2_2c0ccf0b6ccac772"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2c0ccf0b6ccac772)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2c0ccf0b6ccac772)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2c0ccf0b6ccac772)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2c0ccf0b6ccac772)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2c0ccf0b6ccac772)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2c0ccf0b6ccac772)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2c0ccf0b6ccac772)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2c0ccf0b6ccac772)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2c0ccf0b6ccac772)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2c0ccf0b6ccac772)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2c0ccf0b6ccac772)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2c0ccf0b6ccac772)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2c0ccf0b6ccac772)]
    fn rust_2c0ccf0b6ccac772(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2c0ccf0b6ccac772"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2c0ccf0b6ccac772(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2C0CCF0B6CCAC772,
        GROUP_NAME,
        "count_rust_d_4_d_2_2c0ccf0b6ccac772"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2c0ccf0b6ccac772)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2c0ccf0b6ccac772)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2c0ccf0b6ccac772)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2c0ccf0b6ccac772)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2c0ccf0b6ccac772)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2c0ccf0b6ccac772)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2c0ccf0b6ccac772)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2c0ccf0b6ccac772)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2c0ccf0b6ccac772)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2c0ccf0b6ccac772)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2c0ccf0b6ccac772)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2c0ccf0b6ccac772)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2c0ccf0b6ccac772)]
    fn reference_2c0ccf0b6ccac772(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2c0ccf0b6ccac772"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_85347f6e4470133a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_85347F6E4470133A, GROUP_NAME, "count_rust_m_s_85347f6e4470133a")]
    #[bench::empty(args = (0usize), setup = setup_rust_85347f6e4470133a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_85347f6e4470133a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_85347f6e4470133a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_85347f6e4470133a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_85347f6e4470133a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_85347f6e4470133a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_85347f6e4470133a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_85347f6e4470133a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_85347f6e4470133a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_85347f6e4470133a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_85347f6e4470133a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_85347f6e4470133a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_85347f6e4470133a)]
    fn rust_85347f6e4470133a(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_85347f6e4470133a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_85347f6e4470133a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_85347F6E4470133A,
        GROUP_NAME,
        "count_rust_m_s_85347f6e4470133a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_85347f6e4470133a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_85347f6e4470133a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_85347f6e4470133a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_85347f6e4470133a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_85347f6e4470133a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_85347f6e4470133a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_85347f6e4470133a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_85347f6e4470133a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_85347f6e4470133a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_85347f6e4470133a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_85347f6e4470133a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_85347f6e4470133a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_85347f6e4470133a)]
    fn reference_85347f6e4470133a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_85347f6e4470133a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c25229fe8f111492(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C25229FE8F111492,
        GROUP_NAME,
        "count_rust_r_n_r_n_c25229fe8f111492"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c25229fe8f111492)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c25229fe8f111492)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c25229fe8f111492)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c25229fe8f111492)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c25229fe8f111492)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c25229fe8f111492)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c25229fe8f111492)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c25229fe8f111492)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c25229fe8f111492)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c25229fe8f111492)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c25229fe8f111492)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c25229fe8f111492)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c25229fe8f111492)]
    fn rust_c25229fe8f111492(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c25229fe8f111492"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c25229fe8f111492(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C25229FE8F111492,
        GROUP_NAME,
        "count_rust_r_n_r_n_c25229fe8f111492"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c25229fe8f111492)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c25229fe8f111492)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c25229fe8f111492)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c25229fe8f111492)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c25229fe8f111492)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c25229fe8f111492)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c25229fe8f111492)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c25229fe8f111492)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c25229fe8f111492)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c25229fe8f111492)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c25229fe8f111492)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c25229fe8f111492)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c25229fe8f111492)]
    fn reference_c25229fe8f111492(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c25229fe8f111492"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_954590a9172a16dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_954590A9172A16DC, GROUP_NAME, "count_rust_s_r_n_954590a9172a16dc")]
    #[bench::empty(args = (0usize), setup = setup_rust_954590a9172a16dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_954590a9172a16dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_954590a9172a16dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_954590a9172a16dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_954590a9172a16dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_954590a9172a16dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_954590a9172a16dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_954590a9172a16dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_954590a9172a16dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_954590a9172a16dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_954590a9172a16dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_954590a9172a16dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_954590a9172a16dc)]
    fn rust_954590a9172a16dc(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_954590a9172a16dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_954590a9172a16dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_954590A9172A16DC,
        GROUP_NAME,
        "count_rust_s_r_n_954590a9172a16dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_954590a9172a16dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_954590a9172a16dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_954590a9172a16dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_954590a9172a16dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_954590a9172a16dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_954590a9172a16dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_954590a9172a16dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_954590a9172a16dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_954590a9172a16dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_954590a9172a16dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_954590a9172a16dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_954590a9172a16dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_954590a9172a16dc)]
    fn reference_954590a9172a16dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_954590a9172a16dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e3c13630df9e7b1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E3C13630DF9E7B1A,
        GROUP_NAME,
        "count_rust_sdata_i18n_a_z_e3c13630df9e7b1a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e3c13630df9e7b1a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e3c13630df9e7b1a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e3c13630df9e7b1a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e3c13630df9e7b1a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e3c13630df9e7b1a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e3c13630df9e7b1a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e3c13630df9e7b1a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e3c13630df9e7b1a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e3c13630df9e7b1a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e3c13630df9e7b1a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e3c13630df9e7b1a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e3c13630df9e7b1a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e3c13630df9e7b1a)]
    fn rust_e3c13630df9e7b1a(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e3c13630df9e7b1a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e3c13630df9e7b1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E3C13630DF9E7B1A,
        GROUP_NAME,
        "count_rust_sdata_i18n_a_z_e3c13630df9e7b1a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e3c13630df9e7b1a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e3c13630df9e7b1a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e3c13630df9e7b1a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e3c13630df9e7b1a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e3c13630df9e7b1a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e3c13630df9e7b1a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e3c13630df9e7b1a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e3c13630df9e7b1a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e3c13630df9e7b1a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e3c13630df9e7b1a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e3c13630df9e7b1a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e3c13630df9e7b1a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e3c13630df9e7b1a)]
    fn reference_e3c13630df9e7b1a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e3c13630df9e7b1a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_687d56429432984e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_687D56429432984E,
        GROUP_NAME,
        "count_rust_sdata_i18n_a_za_687d56429432984e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_687d56429432984e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_687d56429432984e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_687d56429432984e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_687d56429432984e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_687d56429432984e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_687d56429432984e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_687d56429432984e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_687d56429432984e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_687d56429432984e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_687d56429432984e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_687d56429432984e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_687d56429432984e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_687d56429432984e)]
    fn rust_687d56429432984e(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_687d56429432984e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_687d56429432984e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_687D56429432984E,
        GROUP_NAME,
        "count_rust_sdata_i18n_a_za_687d56429432984e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_687d56429432984e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_687d56429432984e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_687d56429432984e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_687d56429432984e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_687d56429432984e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_687d56429432984e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_687d56429432984e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_687d56429432984e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_687d56429432984e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_687d56429432984e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_687d56429432984e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_687d56429432984e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_687d56429432984e)]
    fn reference_687d56429432984e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_687d56429432984e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_570d26be1ab26990(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_570D26BE1AB26990,
        GROUP_NAME,
        "count_rust_sandroid_teamcity_build_sync_570d26be1ab26990"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_570d26be1ab26990)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_570d26be1ab26990)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_570d26be1ab26990)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_570d26be1ab26990)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_570d26be1ab26990)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_570d26be1ab26990)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_570d26be1ab26990)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_570d26be1ab26990)]
    #[bench::space_run(args = (8usize), setup = setup_rust_570d26be1ab26990)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_570d26be1ab26990)]
    #[bench::alternating(args = (10usize), setup = setup_rust_570d26be1ab26990)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_570d26be1ab26990)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_570d26be1ab26990)]
    fn rust_570d26be1ab26990(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_570d26be1ab26990"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_570d26be1ab26990(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_570D26BE1AB26990,
        GROUP_NAME,
        "count_rust_sandroid_teamcity_build_sync_570d26be1ab26990"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_570d26be1ab26990)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_570d26be1ab26990)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_570d26be1ab26990)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_570d26be1ab26990)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_570d26be1ab26990)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_570d26be1ab26990)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_570d26be1ab26990)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_570d26be1ab26990)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_570d26be1ab26990)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_570d26be1ab26990)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_570d26be1ab26990)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_570d26be1ab26990)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_570d26be1ab26990)]
    fn reference_570d26be1ab26990(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_570d26be1ab26990"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9b5c3a63b14f41b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9B5C3A63B14F41B7,
        GROUP_NAME,
        "count_rust_sandroid_vagrant_basebox_str_9b5c3a63b14f41b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9b5c3a63b14f41b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9b5c3a63b14f41b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9b5c3a63b14f41b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9b5c3a63b14f41b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9b5c3a63b14f41b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9b5c3a63b14f41b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9b5c3a63b14f41b7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9b5c3a63b14f41b7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9b5c3a63b14f41b7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9b5c3a63b14f41b7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9b5c3a63b14f41b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9b5c3a63b14f41b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9b5c3a63b14f41b7)]
    fn rust_9b5c3a63b14f41b7(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9b5c3a63b14f41b7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b5c3a63b14f41b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B5C3A63B14F41B7,
        GROUP_NAME,
        "count_rust_sandroid_vagrant_basebox_str_9b5c3a63b14f41b7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b5c3a63b14f41b7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b5c3a63b14f41b7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b5c3a63b14f41b7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b5c3a63b14f41b7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b5c3a63b14f41b7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b5c3a63b14f41b7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b5c3a63b14f41b7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b5c3a63b14f41b7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b5c3a63b14f41b7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b5c3a63b14f41b7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b5c3a63b14f41b7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b5c3a63b14f41b7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b5c3a63b14f41b7)]
    fn reference_9b5c3a63b14f41b7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b5c3a63b14f41b7"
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
                criterion::BenchmarkId::new(RUST_2A4066C529964403.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2a4066c529964403(regime);
                    bencher.iter(|| rust_2a4066c529964403(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2A4066C529964403.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2a4066c529964403(regime);
                    bencher.iter(|| reference_2a4066c529964403(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_56BB335C42ECEBAC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_56bb335c42ecebac(regime);
                    bencher.iter(|| rust_56bb335c42ecebac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_56BB335C42ECEBAC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_56bb335c42ecebac(regime);
                    bencher.iter(|| reference_56bb335c42ecebac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0407B8CD8119CF08.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0407b8cd8119cf08(regime);
                    bencher.iter(|| rust_0407b8cd8119cf08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0407B8CD8119CF08.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0407b8cd8119cf08(regime);
                    bencher.iter(|| reference_0407b8cd8119cf08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2589EC6B3C67E68A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2589ec6b3c67e68a(regime);
                    bencher.iter(|| rust_2589ec6b3c67e68a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2589EC6B3C67E68A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2589ec6b3c67e68a(regime);
                    bencher.iter(|| reference_2589ec6b3c67e68a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3FF90AEE004D849F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3ff90aee004d849f(regime);
                    bencher.iter(|| rust_3ff90aee004d849f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3FF90AEE004D849F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3ff90aee004d849f(regime);
                    bencher.iter(|| reference_3ff90aee004d849f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_504E47CCFFF86838.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_504e47ccfff86838(regime);
                    bencher.iter(|| rust_504e47ccfff86838(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_504E47CCFFF86838.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_504e47ccfff86838(regime);
                    bencher.iter(|| reference_504e47ccfff86838(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5200C174C8746A81.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5200c174c8746a81(regime);
                    bencher.iter(|| rust_5200c174c8746a81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5200C174C8746A81.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5200c174c8746a81(regime);
                    bencher.iter(|| reference_5200c174c8746a81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5AE40525F623FF9E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ae40525f623ff9e(regime);
                    bencher.iter(|| rust_5ae40525f623ff9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5AE40525F623FF9E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ae40525f623ff9e(regime);
                    bencher.iter(|| reference_5ae40525f623ff9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_65DEE83D60CA120E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_65dee83d60ca120e(regime);
                    bencher.iter(|| rust_65dee83d60ca120e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_65DEE83D60CA120E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_65dee83d60ca120e(regime);
                    bencher.iter(|| reference_65dee83d60ca120e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8FD8F55AD49791ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8fd8f55ad49791ed(regime);
                    bencher.iter(|| rust_8fd8f55ad49791ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8FD8F55AD49791ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8fd8f55ad49791ed(regime);
                    bencher.iter(|| reference_8fd8f55ad49791ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D6113BFA87242211.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d6113bfa87242211(regime);
                    bencher.iter(|| rust_d6113bfa87242211(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D6113BFA87242211.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d6113bfa87242211(regime);
                    bencher.iter(|| reference_d6113bfa87242211(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F41AD27AF1C10D86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f41ad27af1c10d86(regime);
                    bencher.iter(|| rust_f41ad27af1c10d86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F41AD27AF1C10D86.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f41ad27af1c10d86(regime);
                    bencher.iter(|| reference_f41ad27af1c10d86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DED5853C313133A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ded5853c313133a0(regime);
                    bencher.iter(|| rust_ded5853c313133a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DED5853C313133A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ded5853c313133a0(regime);
                    bencher.iter(|| reference_ded5853c313133a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C4754FE58DC185A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c4754fe58dc185a4(regime);
                    bencher.iter(|| rust_c4754fe58dc185a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C4754FE58DC185A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c4754fe58dc185a4(regime);
                    bencher.iter(|| reference_c4754fe58dc185a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_24E1C94A213FF96A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_24e1c94a213ff96a(regime);
                    bencher.iter(|| rust_24e1c94a213ff96a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_24E1C94A213FF96A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_24e1c94a213ff96a(regime);
                    bencher.iter(|| reference_24e1c94a213ff96a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4BC33131B8B38B8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4bc33131b8b38b8d(regime);
                    bencher.iter(|| rust_4bc33131b8b38b8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4BC33131B8B38B8D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4bc33131b8b38b8d(regime);
                    bencher.iter(|| reference_4bc33131b8b38b8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C693B8DB4AA3857A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c693b8db4aa3857a(regime);
                    bencher.iter(|| rust_c693b8db4aa3857a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C693B8DB4AA3857A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c693b8db4aa3857a(regime);
                    bencher.iter(|| reference_c693b8db4aa3857a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5F986B5859C034E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5f986b5859c034e2(regime);
                    bencher.iter(|| rust_5f986b5859c034e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F986B5859C034E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f986b5859c034e2(regime);
                    bencher.iter(|| reference_5f986b5859c034e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_74B7D20EF4273C60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_74b7d20ef4273c60(regime);
                    bencher.iter(|| rust_74b7d20ef4273c60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_74B7D20EF4273C60.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_74b7d20ef4273c60(regime);
                    bencher.iter(|| reference_74b7d20ef4273c60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_92715E53977C18CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_92715e53977c18cc(regime);
                    bencher.iter(|| rust_92715e53977c18cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_92715E53977C18CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_92715e53977c18cc(regime);
                    bencher.iter(|| reference_92715e53977c18cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_99FF7E7F02DCCFDA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_99ff7e7f02dccfda(regime);
                    bencher.iter(|| rust_99ff7e7f02dccfda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_99FF7E7F02DCCFDA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_99ff7e7f02dccfda(regime);
                    bencher.iter(|| reference_99ff7e7f02dccfda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C37E97A596C4A5A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c37e97a596c4a5a(regime);
                    bencher.iter(|| rust_6c37e97a596c4a5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C37E97A596C4A5A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c37e97a596c4a5a(regime);
                    bencher.iter(|| reference_6c37e97a596c4a5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8167297AF66BE95A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8167297af66be95a(regime);
                    bencher.iter(|| rust_8167297af66be95a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8167297AF66BE95A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8167297af66be95a(regime);
                    bencher.iter(|| reference_8167297af66be95a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_56A258EECC57674A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_56a258eecc57674a(regime);
                    bencher.iter(|| rust_56a258eecc57674a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_56A258EECC57674A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_56a258eecc57674a(regime);
                    bencher.iter(|| reference_56a258eecc57674a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2C0CCF0B6CCAC772.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2c0ccf0b6ccac772(regime);
                    bencher.iter(|| rust_2c0ccf0b6ccac772(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2C0CCF0B6CCAC772.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2c0ccf0b6ccac772(regime);
                    bencher.iter(|| reference_2c0ccf0b6ccac772(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_85347F6E4470133A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_85347f6e4470133a(regime);
                    bencher.iter(|| rust_85347f6e4470133a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_85347F6E4470133A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_85347f6e4470133a(regime);
                    bencher.iter(|| reference_85347f6e4470133a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C25229FE8F111492.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c25229fe8f111492(regime);
                    bencher.iter(|| rust_c25229fe8f111492(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C25229FE8F111492.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c25229fe8f111492(regime);
                    bencher.iter(|| reference_c25229fe8f111492(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_954590A9172A16DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_954590a9172a16dc(regime);
                    bencher.iter(|| rust_954590a9172a16dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_954590A9172A16DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_954590a9172a16dc(regime);
                    bencher.iter(|| reference_954590a9172a16dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E3C13630DF9E7B1A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e3c13630df9e7b1a(regime);
                    bencher.iter(|| rust_e3c13630df9e7b1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E3C13630DF9E7B1A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e3c13630df9e7b1a(regime);
                    bencher.iter(|| reference_e3c13630df9e7b1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_687D56429432984E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_687d56429432984e(regime);
                    bencher.iter(|| rust_687d56429432984e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_687D56429432984E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_687d56429432984e(regime);
                    bencher.iter(|| reference_687d56429432984e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_570D26BE1AB26990.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_570d26be1ab26990(regime);
                    bencher.iter(|| rust_570d26be1ab26990(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_570D26BE1AB26990.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_570d26be1ab26990(regime);
                    bencher.iter(|| reference_570d26be1ab26990(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9B5C3A63B14F41B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9b5c3a63b14f41b7(regime);
                    bencher.iter(|| rust_9b5c3a63b14f41b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B5C3A63B14F41B7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b5c3a63b14f41b7(regime);
                    bencher.iter(|| reference_9b5c3a63b14f41b7(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_2A4066C529964403 , REFERENCE_2A4066C529964403 , RUST_56BB335C42ECEBAC , REFERENCE_56BB335C42ECEBAC , RUST_0407B8CD8119CF08 , REFERENCE_0407B8CD8119CF08 , RUST_2589EC6B3C67E68A , REFERENCE_2589EC6B3C67E68A , RUST_3FF90AEE004D849F , REFERENCE_3FF90AEE004D849F , RUST_504E47CCFFF86838 , REFERENCE_504E47CCFFF86838 , RUST_5200C174C8746A81 , REFERENCE_5200C174C8746A81 , RUST_5AE40525F623FF9E , REFERENCE_5AE40525F623FF9E , RUST_65DEE83D60CA120E , REFERENCE_65DEE83D60CA120E , RUST_8FD8F55AD49791ED , REFERENCE_8FD8F55AD49791ED , RUST_D6113BFA87242211 , REFERENCE_D6113BFA87242211 , RUST_F41AD27AF1C10D86 , REFERENCE_F41AD27AF1C10D86 , RUST_DED5853C313133A0 , REFERENCE_DED5853C313133A0 , RUST_C4754FE58DC185A4 , REFERENCE_C4754FE58DC185A4 , RUST_24E1C94A213FF96A , REFERENCE_24E1C94A213FF96A , RUST_4BC33131B8B38B8D , REFERENCE_4BC33131B8B38B8D , RUST_C693B8DB4AA3857A , REFERENCE_C693B8DB4AA3857A , RUST_5F986B5859C034E2 , REFERENCE_5F986B5859C034E2 , RUST_74B7D20EF4273C60 , REFERENCE_74B7D20EF4273C60 , RUST_92715E53977C18CC , REFERENCE_92715E53977C18CC , RUST_99FF7E7F02DCCFDA , REFERENCE_99FF7E7F02DCCFDA , RUST_6C37E97A596C4A5A , REFERENCE_6C37E97A596C4A5A , RUST_8167297AF66BE95A , REFERENCE_8167297AF66BE95A , RUST_56A258EECC57674A , REFERENCE_56A258EECC57674A , RUST_2C0CCF0B6CCAC772 , REFERENCE_2C0CCF0B6CCAC772 , RUST_85347F6E4470133A , REFERENCE_85347F6E4470133A , RUST_C25229FE8F111492 , REFERENCE_C25229FE8F111492 , RUST_954590A9172A16DC , REFERENCE_954590A9172A16DC , RUST_E3C13630DF9E7B1A , REFERENCE_E3C13630DF9E7B1A , RUST_687D56429432984E , REFERENCE_687D56429432984E , RUST_570D26BE1AB26990 , REFERENCE_570D26BE1AB26990 , RUST_9B5C3A63B14F41B7 , REFERENCE_9B5C3A63B14F41B7] , } , } ,);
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
