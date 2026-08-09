//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_repeat_unicode_005";
regexity::regex!(
    Native0,
    "notify slack channel (?P<channel>[A-Z0-9]+) about the latest release in (?P<owner>[A-Za-z0-9_.-]+)/(?P<repo>[A-Za-z0-9_.-]+) with marker (?P<marker>\\S+)",
    dialect = Python
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "notify slack channel (?P<channel>[A-Z0-9]+) about the latest release in (?P<owner>[A-Za-z0-9_.-]+)/(?P<repo>[A-Za-z0-9_.-]+) with marker (?P<marker>\\S+)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "read github issue (?P<owner>[A-Za-z0-9_.-]+)/(?P<repo>[A-Za-z0-9_.-]+)#(?P<num>\\d+)",
    dialect = Python
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "read github issue (?P<owner>[A-Za-z0-9_.-]+)/(?P<repo>[A-Za-z0-9_.-]+)#(?P<num>\\d+)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "read slack channel (?P<source>[A-Z0-9]+), look up drive, and notify (?P<target>[A-Z0-9]+) with marker (?P<marker>\\S+)",
    dialect = Python
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "read slack channel (?P<source>[A-Z0-9]+), look up drive, and notify (?P<target>[A-Z0-9]+) with marker (?P<marker>\\S+)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "check unread gmail and notify slack channel (?P<channel>[A-Z0-9]+) with marker (?P<marker>\\S+)",
    dialect = Python
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "check unread gmail and notify slack channel (?P<channel>[A-Z0-9]+) with marker (?P<marker>\\S+)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "prepare meeting and notify slack channel (?P<channel>[A-Z0-9]+) with marker (?P<marker>\\S+)",
    dialect = Python
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "prepare meeting and notify slack channel (?P<channel>[A-Z0-9]+) with marker (?P<marker>\\S+)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "Adding: (.+)", dialect = Python);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "Adding: (.+)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "installer\\.build-config-settings\\.([^.]+)",
    dialect = Python
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "installer\\.build-config-settings\\.([^.]+)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "architecture ([\\S]+)", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "architecture ([\\S]+)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "interval (.+)", dialect = Python);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "interval (.+)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "POETRY_INSTALLER_BUILD_CONFIG_SETTINGS_(?P<name>[^.]+)",
    dialect = Python
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "POETRY_INSTALLER_BUILD_CONFIG_SETTINGS_(?P<name>[^.]+)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "Update to ytdl-commit-([\\da-f]+)",
    dialect = Python
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "Update to ytdl-commit-([\\da-f]+)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "Poetry ([^ ]+)", dialect = Python);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "Poetry ([^ ]+)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "modules/(?P<module_name>\\w+)", dialect = Python);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "modules/(?P<module_name>\\w+)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "search notion for (?P<query>.+)",
    dialect = Python
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "search notion for (?P<query>.+)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "Executing build script: (.+)", dialect = Python);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "Executing build script: (.+)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "reborn builtin echo (.+)", dialect = Python);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "reborn builtin echo (.+)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "Building (.+)", dialect = Python);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "Building (.+)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "epoch=(\\d+)", dialect = Python);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "epoch=(\\d+)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "#define CUDA_VERSION (\\d+)", dialect = Python);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "#define CUDA_VERSION (\\d+)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "HWTSTAMP_FILTER_(\\w+)", dialect = Python);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "HWTSTAMP_FILTER_(\\w+)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "SOF_TIMESTAMPING_(\\w+)", dialect = Python);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "SOF_TIMESTAMPING_(\\w+)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "legacy/(?P<module_name>\\w+)", dialect = Python);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "legacy/(?P<module_name>\\w+)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "Built (.+)", dialect = Python);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "Built (.+)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "echo (.+)", dialect = Python);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "echo (.+)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "/bcpid(\\d+)", dialect = Python);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "/bcpid(\\d+)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "PTP Hardware Clock: (\\d+)", dialect = Python);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "PTP Hardware Clock: (\\d+)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "os error (\\d+)", dialect = Python);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "os error (\\d+)", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "filename=([-\\w\" .()]+)", dialect = Python);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "filename=([-\\w\" .()]+)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "@(\\w+)\\s*(.*)", dialect = Python);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "@(\\w+)\\s*(.*)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "jpserver-(.+).json", dialect = Python);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "jpserver-(.+).json", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "send slack canary (?P<marker>\\S+) to (?P<channel>[A-Z0-9]+)",
    dialect = Python
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "send slack canary (?P<marker>\\S+) to (?P<channel>[A-Z0-9]+)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "android_(\\d+)_(.+)", dialect = Python);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "android_(\\d+)_(.+)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 15193usize,
        id: "ca8ef21247aa0d52",
        pattern: "notify slack channel (?P<channel>[A-Z0-9]+) about the latest release in (?P<owner>[A-Za-z0-9_.-]+)/(?P<repo>[A-Za-z0-9_.-]+) with marker (?P<marker>\\S+)",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L172",
        dialect: "python",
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
        index: 15245usize,
        id: "492ff241ff00c56d",
        pattern: "read github issue (?P<owner>[A-Za-z0-9_.-]+)/(?P<repo>[A-Za-z0-9_.-]+)#(?P<num>\\d+)",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L666",
        dialect: "python",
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
        index: 15196usize,
        id: "754362697ad62b50",
        pattern: "read slack channel (?P<source>[A-Z0-9]+), look up drive, and notify (?P<target>[A-Z0-9]+) with marker (?P<marker>\\S+)",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L188",
        dialect: "python",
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
        index: 15195usize,
        id: "1cda4d4f5dacd4c3",
        pattern: "check unread gmail and notify slack channel (?P<channel>[A-Z0-9]+) with marker (?P<marker>\\S+)",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L183",
        dialect: "python",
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
        index: 15194usize,
        id: "470bd9fd0b7b75b2",
        pattern: "prepare meeting and notify slack channel (?P<channel>[A-Z0-9]+) with marker (?P<marker>\\S+)",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L178",
        dialect: "python",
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
        index: 4600usize,
        id: "07fbc21249fb7eac",
        pattern: "Adding: (.+)",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/console/logging/formatters/builder_formatter.py#L15",
        dialect: "python",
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
        index: 13479usize,
        id: "0992a8837cf23694",
        pattern: "installer\\.build-config-settings\\.([^.]+)",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/console/commands/config.py#L339",
        dialect: "python",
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
        index: 15420usize,
        id: "34dba5de6edc8139",
        pattern: "architecture ([\\S]+)",
        engine: "Python re",
        url: "https://github.com/JWIMaster/Swift-5.10.1-for-iOS-6/blob/1f2dccbc1251c6e4d65c054d77b99666a5194de7/utils/cmpcodesize/cmpcodesize/compare.py#L73",
        dialect: "python",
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
        index: 13483usize,
        id: "3614ad998098ba8e",
        pattern: "interval (.+)",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/postgresql/base.py#L4578",
        dialect: "python",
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
        index: 5056usize,
        id: "455186fe2c6bfb1e",
        pattern: "POETRY_INSTALLER_BUILD_CONFIG_SETTINGS_(?P<name>[^.]+)",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/config/config.py#L266",
        dialect: "python",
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
        index: 5217usize,
        id: "4704e62acb5ee969",
        pattern: "Update to ytdl-commit-([\\da-f]+)",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/devscripts/make_changelog.py#L261",
        dialect: "python",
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
        index: 5082usize,
        id: "5db42f0364bdba9a",
        pattern: "Poetry ([^ ]+)",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/packages/locker.py#L108",
        dialect: "python",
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
        index: 13561usize,
        id: "658b0f819ff71197",
        pattern: "modules/(?P<module_name>\\w+)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/_internal/_deprecator.py#L74",
        dialect: "python",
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
        index: 15246usize,
        id: "8d18a770b37437de",
        pattern: "search notion for (?P<query>.+)",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L679",
        dialect: "python",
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
        index: 4830usize,
        id: "9687762590f28be6",
        pattern: "Executing build script: (.+)",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/console/logging/formatters/builder_formatter.py#L17",
        dialect: "python",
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
        index: 15222usize,
        id: "99a2d7a38ed95509",
        pattern: "reborn builtin echo (.+)",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L225",
        dialect: "python",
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
        index: 4670usize,
        id: "99f6d81c4f5abb45",
        pattern: "Building (.+)",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/console/logging/formatters/builder_formatter.py#L11",
        dialect: "python",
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
        index: 15151usize,
        id: "a871538f05079be3",
        pattern: "epoch=(\\d+)",
        engine: "Python re",
        url: "https://github.com/ASIWU/proteintalk_v2/blob/b5e7b5a50c592ae3733d479dba1e8b3769bf346b/scripts/ptv1/report_ptv1_exp13_positive_weight_tune.py#L31",
        dialect: "python",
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
        index: 335usize,
        id: "aa2b091f196e2ec3",
        pattern: "#define CUDA_VERSION (\\d+)",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/integrations/deepgemm.py#L133",
        dialect: "python",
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
        index: 4880usize,
        id: "b191d4625eaa3388",
        pattern: "HWTSTAMP_FILTER_(\\w+)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/facts/network/linux.py#L351",
        dialect: "python",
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
        index: 5135usize,
        id: "b2d827a104ef959a",
        pattern: "SOF_TIMESTAMPING_(\\w+)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/facts/network/linux.py#L350",
        dialect: "python",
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
        index: 13508usize,
        id: "b6b5f8df5b748753",
        pattern: "legacy/(?P<module_name>\\w+)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/_internal/_deprecator.py#L78",
        dialect: "python",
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
        index: 4671usize,
        id: "baa6a0f3026b8b97",
        pattern: "Built (.+)",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/console/logging/formatters/builder_formatter.py#L13",
        dialect: "python",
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
        index: 15224usize,
        id: "ccb5780a15595e1a",
        pattern: "echo (.+)",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L234",
        dialect: "python",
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
        index: 3626usize,
        id: "d6473fbe58275d4a",
        pattern: "/bcpid(\\d+)",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/brightcove.py#L458",
        dialect: "python",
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
        index: 5070usize,
        id: "d6c61009bff2625b",
        pattern: "PTP Hardware Clock: (\\d+)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/facts/network/linux.py#L352",
        dialect: "python",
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
        index: 13614usize,
        id: "d8b4c680b3ac2d0d",
        pattern: "os error (\\d+)",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/conftest.py#L83",
        dialect: "python",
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
        index: 13279usize,
        id: "f41d98eb4fba6976",
        pattern: "filename=([-\\w\" .()]+)",
        engine: "Python re",
        url: "https://github.com/mitmproxy/mitmproxy/blob/2ac5b089d953585c66026a53f678270e094e48e5/mitmproxy/tools/web/app.py#L677",
        dialect: "python",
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
        index: 4533usize,
        id: "11a56b577cda119a",
        pattern: "@(\\w+)\\s*(.*)",
        engine: "Python re",
        url: "https://github.com/scrapy/scrapy/blob/eb778e639bef8a497264201f41bc61d014296820/scrapy/contracts/__init__.py#L135",
        dialect: "python",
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
        index: 13502usize,
        id: "5f836fdb852c9c1b",
        pattern: "jpserver-(.+).json",
        engine: "Python re",
        url: "https://github.com/jupyter/jupyter_server/blob/14b40e6717b4093628a748fd46ca86570405bc70/jupyter_server/serverapp.py#L3306",
        dialect: "python",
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
        index: 15192usize,
        id: "8064e2978ca348a0",
        pattern: "send slack canary (?P<marker>\\S+) to (?P<channel>[A-Z0-9]+)",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L168",
        dialect: "python",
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
        index: 13063usize,
        id: "1d9b34cc4fc92b5a",
        pattern: "android_(\\d+)_(.+)",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_internal/utils/compatibility_tags.py#L69",
        dialect: "python",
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
    fn setup_native_ca8ef21247aa0d52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CA8EF21247AA0D52,
        GROUP_NAME,
        "count_python_notify_slack_channel_p_ca8ef21247aa0d52"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ca8ef21247aa0d52)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ca8ef21247aa0d52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ca8ef21247aa0d52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ca8ef21247aa0d52)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ca8ef21247aa0d52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ca8ef21247aa0d52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ca8ef21247aa0d52)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ca8ef21247aa0d52)]
    #[bench::space_run(args = (8usize), setup = setup_native_ca8ef21247aa0d52)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ca8ef21247aa0d52)]
    #[bench::alternating(args = (10usize), setup = setup_native_ca8ef21247aa0d52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ca8ef21247aa0d52)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ca8ef21247aa0d52)]
    fn native_ca8ef21247aa0d52(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ca8ef21247aa0d52"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca8ef21247aa0d52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CA8EF21247AA0D52,
        GROUP_NAME,
        "count_rust_notify_slack_channel_p_ca8ef21247aa0d52"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ca8ef21247aa0d52)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca8ef21247aa0d52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca8ef21247aa0d52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca8ef21247aa0d52)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca8ef21247aa0d52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca8ef21247aa0d52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca8ef21247aa0d52)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca8ef21247aa0d52)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca8ef21247aa0d52)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca8ef21247aa0d52)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca8ef21247aa0d52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca8ef21247aa0d52)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca8ef21247aa0d52)]
    fn rust_ca8ef21247aa0d52(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca8ef21247aa0d52"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca8ef21247aa0d52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA8EF21247AA0D52,
        GROUP_NAME,
        "count_rust_notify_slack_channel_p_ca8ef21247aa0d52"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca8ef21247aa0d52)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca8ef21247aa0d52)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca8ef21247aa0d52)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca8ef21247aa0d52)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca8ef21247aa0d52)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca8ef21247aa0d52)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca8ef21247aa0d52)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca8ef21247aa0d52)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca8ef21247aa0d52)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca8ef21247aa0d52)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca8ef21247aa0d52)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca8ef21247aa0d52)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca8ef21247aa0d52)]
    fn reference_ca8ef21247aa0d52(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca8ef21247aa0d52"
        );
        std::hint::black_box(result)
    }
    fn setup_native_492ff241ff00c56d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_492FF241FF00C56D,
        GROUP_NAME,
        "count_python_read_github_issue_p_492ff241ff00c56d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_492ff241ff00c56d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_492ff241ff00c56d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_492ff241ff00c56d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_492ff241ff00c56d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_492ff241ff00c56d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_492ff241ff00c56d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_492ff241ff00c56d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_492ff241ff00c56d)]
    #[bench::space_run(args = (8usize), setup = setup_native_492ff241ff00c56d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_492ff241ff00c56d)]
    #[bench::alternating(args = (10usize), setup = setup_native_492ff241ff00c56d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_492ff241ff00c56d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_492ff241ff00c56d)]
    fn native_492ff241ff00c56d(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_492ff241ff00c56d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_492ff241ff00c56d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_492FF241FF00C56D,
        GROUP_NAME,
        "count_rust_read_github_issue_p_492ff241ff00c56d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_492ff241ff00c56d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_492ff241ff00c56d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_492ff241ff00c56d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_492ff241ff00c56d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_492ff241ff00c56d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_492ff241ff00c56d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_492ff241ff00c56d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_492ff241ff00c56d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_492ff241ff00c56d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_492ff241ff00c56d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_492ff241ff00c56d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_492ff241ff00c56d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_492ff241ff00c56d)]
    fn rust_492ff241ff00c56d(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_492ff241ff00c56d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_492ff241ff00c56d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_492FF241FF00C56D,
        GROUP_NAME,
        "count_rust_read_github_issue_p_492ff241ff00c56d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_492ff241ff00c56d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_492ff241ff00c56d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_492ff241ff00c56d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_492ff241ff00c56d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_492ff241ff00c56d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_492ff241ff00c56d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_492ff241ff00c56d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_492ff241ff00c56d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_492ff241ff00c56d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_492ff241ff00c56d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_492ff241ff00c56d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_492ff241ff00c56d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_492ff241ff00c56d)]
    fn reference_492ff241ff00c56d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_492ff241ff00c56d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_754362697ad62b50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_754362697AD62B50,
        GROUP_NAME,
        "count_python_read_slack_channel_p_754362697ad62b50"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_754362697ad62b50)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_754362697ad62b50)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_754362697ad62b50)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_754362697ad62b50)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_754362697ad62b50)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_754362697ad62b50)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_754362697ad62b50)]
    #[bench::zero_run(args = (7usize), setup = setup_native_754362697ad62b50)]
    #[bench::space_run(args = (8usize), setup = setup_native_754362697ad62b50)]
    #[bench::newline_run(args = (9usize), setup = setup_native_754362697ad62b50)]
    #[bench::alternating(args = (10usize), setup = setup_native_754362697ad62b50)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_754362697ad62b50)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_754362697ad62b50)]
    fn native_754362697ad62b50(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_754362697ad62b50"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_754362697ad62b50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_754362697AD62B50,
        GROUP_NAME,
        "count_rust_read_slack_channel_p_754362697ad62b50"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_754362697ad62b50)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_754362697ad62b50)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_754362697ad62b50)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_754362697ad62b50)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_754362697ad62b50)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_754362697ad62b50)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_754362697ad62b50)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_754362697ad62b50)]
    #[bench::space_run(args = (8usize), setup = setup_rust_754362697ad62b50)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_754362697ad62b50)]
    #[bench::alternating(args = (10usize), setup = setup_rust_754362697ad62b50)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_754362697ad62b50)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_754362697ad62b50)]
    fn rust_754362697ad62b50(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_754362697ad62b50"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_754362697ad62b50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_754362697AD62B50,
        GROUP_NAME,
        "count_rust_read_slack_channel_p_754362697ad62b50"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_754362697ad62b50)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_754362697ad62b50)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_754362697ad62b50)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_754362697ad62b50)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_754362697ad62b50)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_754362697ad62b50)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_754362697ad62b50)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_754362697ad62b50)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_754362697ad62b50)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_754362697ad62b50)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_754362697ad62b50)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_754362697ad62b50)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_754362697ad62b50)]
    fn reference_754362697ad62b50(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_754362697ad62b50"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1cda4d4f5dacd4c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1CDA4D4F5DACD4C3,
        GROUP_NAME,
        "count_python_check_unread_gmail_and_1cda4d4f5dacd4c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1cda4d4f5dacd4c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1cda4d4f5dacd4c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1cda4d4f5dacd4c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1cda4d4f5dacd4c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1cda4d4f5dacd4c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1cda4d4f5dacd4c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1cda4d4f5dacd4c3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1cda4d4f5dacd4c3)]
    #[bench::space_run(args = (8usize), setup = setup_native_1cda4d4f5dacd4c3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1cda4d4f5dacd4c3)]
    #[bench::alternating(args = (10usize), setup = setup_native_1cda4d4f5dacd4c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1cda4d4f5dacd4c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1cda4d4f5dacd4c3)]
    fn native_1cda4d4f5dacd4c3(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1cda4d4f5dacd4c3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1cda4d4f5dacd4c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1CDA4D4F5DACD4C3,
        GROUP_NAME,
        "count_rust_check_unread_gmail_and_1cda4d4f5dacd4c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1cda4d4f5dacd4c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1cda4d4f5dacd4c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1cda4d4f5dacd4c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1cda4d4f5dacd4c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1cda4d4f5dacd4c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1cda4d4f5dacd4c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1cda4d4f5dacd4c3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1cda4d4f5dacd4c3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1cda4d4f5dacd4c3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1cda4d4f5dacd4c3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1cda4d4f5dacd4c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1cda4d4f5dacd4c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1cda4d4f5dacd4c3)]
    fn rust_1cda4d4f5dacd4c3(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1cda4d4f5dacd4c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1cda4d4f5dacd4c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1CDA4D4F5DACD4C3,
        GROUP_NAME,
        "count_rust_check_unread_gmail_and_1cda4d4f5dacd4c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1cda4d4f5dacd4c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1cda4d4f5dacd4c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1cda4d4f5dacd4c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1cda4d4f5dacd4c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1cda4d4f5dacd4c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1cda4d4f5dacd4c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1cda4d4f5dacd4c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1cda4d4f5dacd4c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1cda4d4f5dacd4c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1cda4d4f5dacd4c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1cda4d4f5dacd4c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1cda4d4f5dacd4c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1cda4d4f5dacd4c3)]
    fn reference_1cda4d4f5dacd4c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1cda4d4f5dacd4c3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_470bd9fd0b7b75b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_470BD9FD0B7B75B2,
        GROUP_NAME,
        "count_python_prepare_meeting_and_notify_470bd9fd0b7b75b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_470bd9fd0b7b75b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_470bd9fd0b7b75b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_470bd9fd0b7b75b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_470bd9fd0b7b75b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_470bd9fd0b7b75b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_470bd9fd0b7b75b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_470bd9fd0b7b75b2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_470bd9fd0b7b75b2)]
    #[bench::space_run(args = (8usize), setup = setup_native_470bd9fd0b7b75b2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_470bd9fd0b7b75b2)]
    #[bench::alternating(args = (10usize), setup = setup_native_470bd9fd0b7b75b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_470bd9fd0b7b75b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_470bd9fd0b7b75b2)]
    fn native_470bd9fd0b7b75b2(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_470bd9fd0b7b75b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_470bd9fd0b7b75b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_470BD9FD0B7B75B2,
        GROUP_NAME,
        "count_rust_prepare_meeting_and_notify_470bd9fd0b7b75b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_470bd9fd0b7b75b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_470bd9fd0b7b75b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_470bd9fd0b7b75b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_470bd9fd0b7b75b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_470bd9fd0b7b75b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_470bd9fd0b7b75b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_470bd9fd0b7b75b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_470bd9fd0b7b75b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_470bd9fd0b7b75b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_470bd9fd0b7b75b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_470bd9fd0b7b75b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_470bd9fd0b7b75b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_470bd9fd0b7b75b2)]
    fn rust_470bd9fd0b7b75b2(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_470bd9fd0b7b75b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_470bd9fd0b7b75b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_470BD9FD0B7B75B2,
        GROUP_NAME,
        "count_rust_prepare_meeting_and_notify_470bd9fd0b7b75b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_470bd9fd0b7b75b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_470bd9fd0b7b75b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_470bd9fd0b7b75b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_470bd9fd0b7b75b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_470bd9fd0b7b75b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_470bd9fd0b7b75b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_470bd9fd0b7b75b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_470bd9fd0b7b75b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_470bd9fd0b7b75b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_470bd9fd0b7b75b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_470bd9fd0b7b75b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_470bd9fd0b7b75b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_470bd9fd0b7b75b2)]
    fn reference_470bd9fd0b7b75b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_470bd9fd0b7b75b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_07fbc21249fb7eac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_07FBC21249FB7EAC,
        GROUP_NAME,
        "count_rust_adding_07fbc21249fb7eac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_07fbc21249fb7eac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_07fbc21249fb7eac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_07fbc21249fb7eac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_07fbc21249fb7eac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_07fbc21249fb7eac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_07fbc21249fb7eac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_07fbc21249fb7eac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_07fbc21249fb7eac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_07fbc21249fb7eac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_07fbc21249fb7eac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_07fbc21249fb7eac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_07fbc21249fb7eac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_07fbc21249fb7eac)]
    fn rust_07fbc21249fb7eac(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_07fbc21249fb7eac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_07fbc21249fb7eac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_07FBC21249FB7EAC,
        GROUP_NAME,
        "count_rust_adding_07fbc21249fb7eac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_07fbc21249fb7eac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_07fbc21249fb7eac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_07fbc21249fb7eac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_07fbc21249fb7eac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_07fbc21249fb7eac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_07fbc21249fb7eac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_07fbc21249fb7eac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_07fbc21249fb7eac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_07fbc21249fb7eac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_07fbc21249fb7eac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_07fbc21249fb7eac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_07fbc21249fb7eac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_07fbc21249fb7eac)]
    fn reference_07fbc21249fb7eac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_07fbc21249fb7eac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0992a8837cf23694(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0992A8837CF23694,
        GROUP_NAME,
        "count_rust_installer_build_config_setti_0992a8837cf23694"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0992a8837cf23694)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0992a8837cf23694)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0992a8837cf23694)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0992a8837cf23694)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0992a8837cf23694)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0992a8837cf23694)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0992a8837cf23694)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0992a8837cf23694)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0992a8837cf23694)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0992a8837cf23694)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0992a8837cf23694)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0992a8837cf23694)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0992a8837cf23694)]
    fn rust_0992a8837cf23694(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0992a8837cf23694"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0992a8837cf23694(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0992A8837CF23694,
        GROUP_NAME,
        "count_rust_installer_build_config_setti_0992a8837cf23694"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0992a8837cf23694)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0992a8837cf23694)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0992a8837cf23694)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0992a8837cf23694)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0992a8837cf23694)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0992a8837cf23694)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0992a8837cf23694)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0992a8837cf23694)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0992a8837cf23694)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0992a8837cf23694)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0992a8837cf23694)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0992a8837cf23694)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0992a8837cf23694)]
    fn reference_0992a8837cf23694(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0992a8837cf23694"
        );
        std::hint::black_box(result)
    }
    fn setup_native_34dba5de6edc8139(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_34DBA5DE6EDC8139,
        GROUP_NAME,
        "count_python_architecture_s_34dba5de6edc8139"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_34dba5de6edc8139)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_34dba5de6edc8139)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_34dba5de6edc8139)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_34dba5de6edc8139)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_34dba5de6edc8139)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_34dba5de6edc8139)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_34dba5de6edc8139)]
    #[bench::zero_run(args = (7usize), setup = setup_native_34dba5de6edc8139)]
    #[bench::space_run(args = (8usize), setup = setup_native_34dba5de6edc8139)]
    #[bench::newline_run(args = (9usize), setup = setup_native_34dba5de6edc8139)]
    #[bench::alternating(args = (10usize), setup = setup_native_34dba5de6edc8139)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_34dba5de6edc8139)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_34dba5de6edc8139)]
    fn native_34dba5de6edc8139(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_34dba5de6edc8139"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_34dba5de6edc8139(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_34DBA5DE6EDC8139,
        GROUP_NAME,
        "count_rust_architecture_s_34dba5de6edc8139"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_34dba5de6edc8139)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_34dba5de6edc8139)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_34dba5de6edc8139)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_34dba5de6edc8139)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_34dba5de6edc8139)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_34dba5de6edc8139)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_34dba5de6edc8139)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_34dba5de6edc8139)]
    #[bench::space_run(args = (8usize), setup = setup_rust_34dba5de6edc8139)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_34dba5de6edc8139)]
    #[bench::alternating(args = (10usize), setup = setup_rust_34dba5de6edc8139)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_34dba5de6edc8139)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_34dba5de6edc8139)]
    fn rust_34dba5de6edc8139(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_34dba5de6edc8139"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34dba5de6edc8139(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34DBA5DE6EDC8139,
        GROUP_NAME,
        "count_rust_architecture_s_34dba5de6edc8139"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34dba5de6edc8139)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34dba5de6edc8139)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34dba5de6edc8139)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34dba5de6edc8139)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34dba5de6edc8139)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34dba5de6edc8139)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34dba5de6edc8139)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34dba5de6edc8139)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34dba5de6edc8139)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34dba5de6edc8139)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34dba5de6edc8139)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34dba5de6edc8139)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34dba5de6edc8139)]
    fn reference_34dba5de6edc8139(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34dba5de6edc8139"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3614ad998098ba8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3614AD998098BA8E,
        GROUP_NAME,
        "count_rust_interval_3614ad998098ba8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3614ad998098ba8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3614ad998098ba8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3614ad998098ba8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3614ad998098ba8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3614ad998098ba8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3614ad998098ba8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3614ad998098ba8e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3614ad998098ba8e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3614ad998098ba8e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3614ad998098ba8e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3614ad998098ba8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3614ad998098ba8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3614ad998098ba8e)]
    fn rust_3614ad998098ba8e(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3614ad998098ba8e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3614ad998098ba8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3614AD998098BA8E,
        GROUP_NAME,
        "count_rust_interval_3614ad998098ba8e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3614ad998098ba8e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3614ad998098ba8e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3614ad998098ba8e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3614ad998098ba8e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3614ad998098ba8e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3614ad998098ba8e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3614ad998098ba8e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3614ad998098ba8e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3614ad998098ba8e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3614ad998098ba8e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3614ad998098ba8e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3614ad998098ba8e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3614ad998098ba8e)]
    fn reference_3614ad998098ba8e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3614ad998098ba8e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_455186fe2c6bfb1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_455186FE2C6BFB1E,
        GROUP_NAME,
        "count_rust_poetry_installer_build_confi_455186fe2c6bfb1e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_455186fe2c6bfb1e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_455186fe2c6bfb1e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_455186fe2c6bfb1e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_455186fe2c6bfb1e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_455186fe2c6bfb1e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_455186fe2c6bfb1e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_455186fe2c6bfb1e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_455186fe2c6bfb1e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_455186fe2c6bfb1e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_455186fe2c6bfb1e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_455186fe2c6bfb1e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_455186fe2c6bfb1e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_455186fe2c6bfb1e)]
    fn rust_455186fe2c6bfb1e(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_455186fe2c6bfb1e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_455186fe2c6bfb1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_455186FE2C6BFB1E,
        GROUP_NAME,
        "count_rust_poetry_installer_build_confi_455186fe2c6bfb1e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_455186fe2c6bfb1e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_455186fe2c6bfb1e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_455186fe2c6bfb1e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_455186fe2c6bfb1e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_455186fe2c6bfb1e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_455186fe2c6bfb1e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_455186fe2c6bfb1e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_455186fe2c6bfb1e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_455186fe2c6bfb1e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_455186fe2c6bfb1e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_455186fe2c6bfb1e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_455186fe2c6bfb1e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_455186fe2c6bfb1e)]
    fn reference_455186fe2c6bfb1e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_455186fe2c6bfb1e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4704e62acb5ee969(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4704E62ACB5EE969,
        GROUP_NAME,
        "count_python_update_to_ytdl_commit_4704e62acb5ee969"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4704e62acb5ee969)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4704e62acb5ee969)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4704e62acb5ee969)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4704e62acb5ee969)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4704e62acb5ee969)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4704e62acb5ee969)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4704e62acb5ee969)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4704e62acb5ee969)]
    #[bench::space_run(args = (8usize), setup = setup_native_4704e62acb5ee969)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4704e62acb5ee969)]
    #[bench::alternating(args = (10usize), setup = setup_native_4704e62acb5ee969)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4704e62acb5ee969)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4704e62acb5ee969)]
    fn native_4704e62acb5ee969(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4704e62acb5ee969"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4704e62acb5ee969(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4704E62ACB5EE969,
        GROUP_NAME,
        "count_rust_update_to_ytdl_commit_4704e62acb5ee969"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4704e62acb5ee969)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4704e62acb5ee969)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4704e62acb5ee969)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4704e62acb5ee969)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4704e62acb5ee969)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4704e62acb5ee969)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4704e62acb5ee969)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4704e62acb5ee969)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4704e62acb5ee969)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4704e62acb5ee969)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4704e62acb5ee969)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4704e62acb5ee969)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4704e62acb5ee969)]
    fn rust_4704e62acb5ee969(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4704e62acb5ee969"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4704e62acb5ee969(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4704E62ACB5EE969,
        GROUP_NAME,
        "count_rust_update_to_ytdl_commit_4704e62acb5ee969"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4704e62acb5ee969)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4704e62acb5ee969)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4704e62acb5ee969)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4704e62acb5ee969)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4704e62acb5ee969)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4704e62acb5ee969)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4704e62acb5ee969)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4704e62acb5ee969)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4704e62acb5ee969)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4704e62acb5ee969)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4704e62acb5ee969)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4704e62acb5ee969)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4704e62acb5ee969)]
    fn reference_4704e62acb5ee969(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4704e62acb5ee969"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5db42f0364bdba9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5DB42F0364BDBA9A,
        GROUP_NAME,
        "count_rust_poetry_5db42f0364bdba9a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5db42f0364bdba9a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5db42f0364bdba9a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5db42f0364bdba9a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5db42f0364bdba9a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5db42f0364bdba9a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5db42f0364bdba9a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5db42f0364bdba9a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5db42f0364bdba9a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5db42f0364bdba9a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5db42f0364bdba9a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5db42f0364bdba9a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5db42f0364bdba9a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5db42f0364bdba9a)]
    fn rust_5db42f0364bdba9a(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5db42f0364bdba9a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5db42f0364bdba9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5DB42F0364BDBA9A,
        GROUP_NAME,
        "count_rust_poetry_5db42f0364bdba9a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5db42f0364bdba9a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5db42f0364bdba9a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5db42f0364bdba9a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5db42f0364bdba9a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5db42f0364bdba9a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5db42f0364bdba9a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5db42f0364bdba9a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5db42f0364bdba9a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5db42f0364bdba9a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5db42f0364bdba9a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5db42f0364bdba9a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5db42f0364bdba9a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5db42f0364bdba9a)]
    fn reference_5db42f0364bdba9a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5db42f0364bdba9a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_658b0f819ff71197(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_658B0F819FF71197,
        GROUP_NAME,
        "count_python_modules_p_module_name_658b0f819ff71197"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_658b0f819ff71197)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_658b0f819ff71197)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_658b0f819ff71197)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_658b0f819ff71197)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_658b0f819ff71197)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_658b0f819ff71197)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_658b0f819ff71197)]
    #[bench::zero_run(args = (7usize), setup = setup_native_658b0f819ff71197)]
    #[bench::space_run(args = (8usize), setup = setup_native_658b0f819ff71197)]
    #[bench::newline_run(args = (9usize), setup = setup_native_658b0f819ff71197)]
    #[bench::alternating(args = (10usize), setup = setup_native_658b0f819ff71197)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_658b0f819ff71197)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_658b0f819ff71197)]
    fn native_658b0f819ff71197(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_658b0f819ff71197"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_658b0f819ff71197(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_658B0F819FF71197,
        GROUP_NAME,
        "count_rust_modules_p_module_name_658b0f819ff71197"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_658b0f819ff71197)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_658b0f819ff71197)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_658b0f819ff71197)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_658b0f819ff71197)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_658b0f819ff71197)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_658b0f819ff71197)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_658b0f819ff71197)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_658b0f819ff71197)]
    #[bench::space_run(args = (8usize), setup = setup_rust_658b0f819ff71197)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_658b0f819ff71197)]
    #[bench::alternating(args = (10usize), setup = setup_rust_658b0f819ff71197)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_658b0f819ff71197)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_658b0f819ff71197)]
    fn rust_658b0f819ff71197(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_658b0f819ff71197"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_658b0f819ff71197(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_658B0F819FF71197,
        GROUP_NAME,
        "count_rust_modules_p_module_name_658b0f819ff71197"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_658b0f819ff71197)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_658b0f819ff71197)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_658b0f819ff71197)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_658b0f819ff71197)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_658b0f819ff71197)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_658b0f819ff71197)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_658b0f819ff71197)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_658b0f819ff71197)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_658b0f819ff71197)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_658b0f819ff71197)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_658b0f819ff71197)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_658b0f819ff71197)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_658b0f819ff71197)]
    fn reference_658b0f819ff71197(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_658b0f819ff71197"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8d18a770b37437de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8D18A770B37437DE,
        GROUP_NAME,
        "count_rust_search_notion_for_p_8d18a770b37437de"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8d18a770b37437de)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8d18a770b37437de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8d18a770b37437de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8d18a770b37437de)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8d18a770b37437de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8d18a770b37437de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8d18a770b37437de)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8d18a770b37437de)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8d18a770b37437de)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8d18a770b37437de)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8d18a770b37437de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8d18a770b37437de)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8d18a770b37437de)]
    fn rust_8d18a770b37437de(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8d18a770b37437de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8d18a770b37437de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8D18A770B37437DE,
        GROUP_NAME,
        "count_rust_search_notion_for_p_8d18a770b37437de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8d18a770b37437de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8d18a770b37437de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8d18a770b37437de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8d18a770b37437de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8d18a770b37437de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8d18a770b37437de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8d18a770b37437de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8d18a770b37437de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8d18a770b37437de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8d18a770b37437de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8d18a770b37437de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8d18a770b37437de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8d18a770b37437de)]
    fn reference_8d18a770b37437de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8d18a770b37437de"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9687762590f28be6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9687762590F28BE6,
        GROUP_NAME,
        "count_rust_executing_build_script_9687762590f28be6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9687762590f28be6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9687762590f28be6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9687762590f28be6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9687762590f28be6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9687762590f28be6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9687762590f28be6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9687762590f28be6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9687762590f28be6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9687762590f28be6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9687762590f28be6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9687762590f28be6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9687762590f28be6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9687762590f28be6)]
    fn rust_9687762590f28be6(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9687762590f28be6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9687762590f28be6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9687762590F28BE6,
        GROUP_NAME,
        "count_rust_executing_build_script_9687762590f28be6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9687762590f28be6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9687762590f28be6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9687762590f28be6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9687762590f28be6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9687762590f28be6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9687762590f28be6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9687762590f28be6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9687762590f28be6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9687762590f28be6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9687762590f28be6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9687762590f28be6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9687762590f28be6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9687762590f28be6)]
    fn reference_9687762590f28be6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9687762590f28be6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_99a2d7a38ed95509(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_99A2D7A38ED95509,
        GROUP_NAME,
        "count_rust_reborn_builtin_echo_99a2d7a38ed95509"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_99a2d7a38ed95509)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_99a2d7a38ed95509)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_99a2d7a38ed95509)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_99a2d7a38ed95509)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_99a2d7a38ed95509)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_99a2d7a38ed95509)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_99a2d7a38ed95509)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_99a2d7a38ed95509)]
    #[bench::space_run(args = (8usize), setup = setup_rust_99a2d7a38ed95509)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_99a2d7a38ed95509)]
    #[bench::alternating(args = (10usize), setup = setup_rust_99a2d7a38ed95509)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_99a2d7a38ed95509)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_99a2d7a38ed95509)]
    fn rust_99a2d7a38ed95509(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_99a2d7a38ed95509"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_99a2d7a38ed95509(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_99A2D7A38ED95509,
        GROUP_NAME,
        "count_rust_reborn_builtin_echo_99a2d7a38ed95509"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_99a2d7a38ed95509)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_99a2d7a38ed95509)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_99a2d7a38ed95509)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_99a2d7a38ed95509)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_99a2d7a38ed95509)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_99a2d7a38ed95509)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_99a2d7a38ed95509)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_99a2d7a38ed95509)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_99a2d7a38ed95509)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_99a2d7a38ed95509)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_99a2d7a38ed95509)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_99a2d7a38ed95509)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_99a2d7a38ed95509)]
    fn reference_99a2d7a38ed95509(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_99a2d7a38ed95509"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_99f6d81c4f5abb45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_99F6D81C4F5ABB45,
        GROUP_NAME,
        "count_rust_building_99f6d81c4f5abb45"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_99f6d81c4f5abb45)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_99f6d81c4f5abb45)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_99f6d81c4f5abb45)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_99f6d81c4f5abb45)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_99f6d81c4f5abb45)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_99f6d81c4f5abb45)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_99f6d81c4f5abb45)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_99f6d81c4f5abb45)]
    #[bench::space_run(args = (8usize), setup = setup_rust_99f6d81c4f5abb45)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_99f6d81c4f5abb45)]
    #[bench::alternating(args = (10usize), setup = setup_rust_99f6d81c4f5abb45)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_99f6d81c4f5abb45)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_99f6d81c4f5abb45)]
    fn rust_99f6d81c4f5abb45(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_99f6d81c4f5abb45"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_99f6d81c4f5abb45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_99F6D81C4F5ABB45,
        GROUP_NAME,
        "count_rust_building_99f6d81c4f5abb45"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_99f6d81c4f5abb45)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_99f6d81c4f5abb45)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_99f6d81c4f5abb45)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_99f6d81c4f5abb45)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_99f6d81c4f5abb45)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_99f6d81c4f5abb45)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_99f6d81c4f5abb45)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_99f6d81c4f5abb45)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_99f6d81c4f5abb45)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_99f6d81c4f5abb45)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_99f6d81c4f5abb45)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_99f6d81c4f5abb45)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_99f6d81c4f5abb45)]
    fn reference_99f6d81c4f5abb45(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_99f6d81c4f5abb45"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a871538f05079be3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A871538F05079BE3,
        GROUP_NAME,
        "count_python_epoch_d_a871538f05079be3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a871538f05079be3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a871538f05079be3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a871538f05079be3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a871538f05079be3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a871538f05079be3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a871538f05079be3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a871538f05079be3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a871538f05079be3)]
    #[bench::space_run(args = (8usize), setup = setup_native_a871538f05079be3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a871538f05079be3)]
    #[bench::alternating(args = (10usize), setup = setup_native_a871538f05079be3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a871538f05079be3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a871538f05079be3)]
    fn native_a871538f05079be3(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a871538f05079be3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a871538f05079be3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A871538F05079BE3,
        GROUP_NAME,
        "count_rust_epoch_d_a871538f05079be3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a871538f05079be3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a871538f05079be3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a871538f05079be3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a871538f05079be3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a871538f05079be3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a871538f05079be3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a871538f05079be3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a871538f05079be3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a871538f05079be3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a871538f05079be3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a871538f05079be3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a871538f05079be3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a871538f05079be3)]
    fn rust_a871538f05079be3(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a871538f05079be3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a871538f05079be3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A871538F05079BE3,
        GROUP_NAME,
        "count_rust_epoch_d_a871538f05079be3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a871538f05079be3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a871538f05079be3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a871538f05079be3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a871538f05079be3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a871538f05079be3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a871538f05079be3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a871538f05079be3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a871538f05079be3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a871538f05079be3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a871538f05079be3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a871538f05079be3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a871538f05079be3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a871538f05079be3)]
    fn reference_a871538f05079be3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a871538f05079be3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aa2b091f196e2ec3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AA2B091F196E2EC3,
        GROUP_NAME,
        "count_python_define_cuda_version_d_aa2b091f196e2ec3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aa2b091f196e2ec3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aa2b091f196e2ec3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aa2b091f196e2ec3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aa2b091f196e2ec3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aa2b091f196e2ec3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aa2b091f196e2ec3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aa2b091f196e2ec3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aa2b091f196e2ec3)]
    #[bench::space_run(args = (8usize), setup = setup_native_aa2b091f196e2ec3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aa2b091f196e2ec3)]
    #[bench::alternating(args = (10usize), setup = setup_native_aa2b091f196e2ec3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aa2b091f196e2ec3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aa2b091f196e2ec3)]
    fn native_aa2b091f196e2ec3(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aa2b091f196e2ec3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aa2b091f196e2ec3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AA2B091F196E2EC3,
        GROUP_NAME,
        "count_rust_define_cuda_version_d_aa2b091f196e2ec3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aa2b091f196e2ec3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aa2b091f196e2ec3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aa2b091f196e2ec3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aa2b091f196e2ec3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aa2b091f196e2ec3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aa2b091f196e2ec3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aa2b091f196e2ec3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aa2b091f196e2ec3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aa2b091f196e2ec3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aa2b091f196e2ec3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aa2b091f196e2ec3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aa2b091f196e2ec3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aa2b091f196e2ec3)]
    fn rust_aa2b091f196e2ec3(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aa2b091f196e2ec3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aa2b091f196e2ec3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AA2B091F196E2EC3,
        GROUP_NAME,
        "count_rust_define_cuda_version_d_aa2b091f196e2ec3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aa2b091f196e2ec3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aa2b091f196e2ec3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aa2b091f196e2ec3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aa2b091f196e2ec3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aa2b091f196e2ec3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aa2b091f196e2ec3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aa2b091f196e2ec3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aa2b091f196e2ec3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aa2b091f196e2ec3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aa2b091f196e2ec3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aa2b091f196e2ec3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aa2b091f196e2ec3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aa2b091f196e2ec3)]
    fn reference_aa2b091f196e2ec3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aa2b091f196e2ec3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b191d4625eaa3388(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B191D4625EAA3388,
        GROUP_NAME,
        "count_python_hwtstamp_filter_w_b191d4625eaa3388"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b191d4625eaa3388)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b191d4625eaa3388)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b191d4625eaa3388)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b191d4625eaa3388)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b191d4625eaa3388)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b191d4625eaa3388)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b191d4625eaa3388)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b191d4625eaa3388)]
    #[bench::space_run(args = (8usize), setup = setup_native_b191d4625eaa3388)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b191d4625eaa3388)]
    #[bench::alternating(args = (10usize), setup = setup_native_b191d4625eaa3388)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b191d4625eaa3388)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b191d4625eaa3388)]
    fn native_b191d4625eaa3388(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b191d4625eaa3388"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b191d4625eaa3388(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B191D4625EAA3388,
        GROUP_NAME,
        "count_rust_hwtstamp_filter_w_b191d4625eaa3388"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b191d4625eaa3388)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b191d4625eaa3388)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b191d4625eaa3388)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b191d4625eaa3388)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b191d4625eaa3388)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b191d4625eaa3388)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b191d4625eaa3388)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b191d4625eaa3388)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b191d4625eaa3388)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b191d4625eaa3388)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b191d4625eaa3388)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b191d4625eaa3388)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b191d4625eaa3388)]
    fn rust_b191d4625eaa3388(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b191d4625eaa3388"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b191d4625eaa3388(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B191D4625EAA3388,
        GROUP_NAME,
        "count_rust_hwtstamp_filter_w_b191d4625eaa3388"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b191d4625eaa3388)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b191d4625eaa3388)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b191d4625eaa3388)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b191d4625eaa3388)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b191d4625eaa3388)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b191d4625eaa3388)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b191d4625eaa3388)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b191d4625eaa3388)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b191d4625eaa3388)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b191d4625eaa3388)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b191d4625eaa3388)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b191d4625eaa3388)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b191d4625eaa3388)]
    fn reference_b191d4625eaa3388(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b191d4625eaa3388"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b2d827a104ef959a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B2D827A104EF959A,
        GROUP_NAME,
        "count_python_sof_timestamping_w_b2d827a104ef959a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b2d827a104ef959a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b2d827a104ef959a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b2d827a104ef959a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b2d827a104ef959a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b2d827a104ef959a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b2d827a104ef959a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b2d827a104ef959a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b2d827a104ef959a)]
    #[bench::space_run(args = (8usize), setup = setup_native_b2d827a104ef959a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b2d827a104ef959a)]
    #[bench::alternating(args = (10usize), setup = setup_native_b2d827a104ef959a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b2d827a104ef959a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b2d827a104ef959a)]
    fn native_b2d827a104ef959a(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b2d827a104ef959a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b2d827a104ef959a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B2D827A104EF959A,
        GROUP_NAME,
        "count_rust_sof_timestamping_w_b2d827a104ef959a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b2d827a104ef959a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b2d827a104ef959a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b2d827a104ef959a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b2d827a104ef959a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b2d827a104ef959a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b2d827a104ef959a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b2d827a104ef959a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b2d827a104ef959a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b2d827a104ef959a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b2d827a104ef959a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b2d827a104ef959a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b2d827a104ef959a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b2d827a104ef959a)]
    fn rust_b2d827a104ef959a(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b2d827a104ef959a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b2d827a104ef959a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B2D827A104EF959A,
        GROUP_NAME,
        "count_rust_sof_timestamping_w_b2d827a104ef959a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b2d827a104ef959a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b2d827a104ef959a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b2d827a104ef959a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b2d827a104ef959a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b2d827a104ef959a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b2d827a104ef959a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b2d827a104ef959a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b2d827a104ef959a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b2d827a104ef959a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b2d827a104ef959a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b2d827a104ef959a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b2d827a104ef959a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b2d827a104ef959a)]
    fn reference_b2d827a104ef959a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b2d827a104ef959a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b6b5f8df5b748753(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B6B5F8DF5B748753,
        GROUP_NAME,
        "count_python_legacy_p_module_name_b6b5f8df5b748753"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b6b5f8df5b748753)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b6b5f8df5b748753)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b6b5f8df5b748753)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b6b5f8df5b748753)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b6b5f8df5b748753)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b6b5f8df5b748753)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b6b5f8df5b748753)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b6b5f8df5b748753)]
    #[bench::space_run(args = (8usize), setup = setup_native_b6b5f8df5b748753)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b6b5f8df5b748753)]
    #[bench::alternating(args = (10usize), setup = setup_native_b6b5f8df5b748753)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b6b5f8df5b748753)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b6b5f8df5b748753)]
    fn native_b6b5f8df5b748753(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b6b5f8df5b748753"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b6b5f8df5b748753(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B6B5F8DF5B748753,
        GROUP_NAME,
        "count_rust_legacy_p_module_name_b6b5f8df5b748753"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b6b5f8df5b748753)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b6b5f8df5b748753)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b6b5f8df5b748753)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b6b5f8df5b748753)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b6b5f8df5b748753)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b6b5f8df5b748753)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b6b5f8df5b748753)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b6b5f8df5b748753)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b6b5f8df5b748753)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b6b5f8df5b748753)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b6b5f8df5b748753)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b6b5f8df5b748753)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b6b5f8df5b748753)]
    fn rust_b6b5f8df5b748753(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b6b5f8df5b748753"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b6b5f8df5b748753(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B6B5F8DF5B748753,
        GROUP_NAME,
        "count_rust_legacy_p_module_name_b6b5f8df5b748753"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b6b5f8df5b748753)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b6b5f8df5b748753)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b6b5f8df5b748753)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b6b5f8df5b748753)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b6b5f8df5b748753)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b6b5f8df5b748753)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b6b5f8df5b748753)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b6b5f8df5b748753)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b6b5f8df5b748753)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b6b5f8df5b748753)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b6b5f8df5b748753)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b6b5f8df5b748753)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b6b5f8df5b748753)]
    fn reference_b6b5f8df5b748753(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b6b5f8df5b748753"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_baa6a0f3026b8b97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BAA6A0F3026B8B97, GROUP_NAME, "count_rust_built_baa6a0f3026b8b97")]
    #[bench::empty(args = (0usize), setup = setup_rust_baa6a0f3026b8b97)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_baa6a0f3026b8b97)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_baa6a0f3026b8b97)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_baa6a0f3026b8b97)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_baa6a0f3026b8b97)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_baa6a0f3026b8b97)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_baa6a0f3026b8b97)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_baa6a0f3026b8b97)]
    #[bench::space_run(args = (8usize), setup = setup_rust_baa6a0f3026b8b97)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_baa6a0f3026b8b97)]
    #[bench::alternating(args = (10usize), setup = setup_rust_baa6a0f3026b8b97)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_baa6a0f3026b8b97)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_baa6a0f3026b8b97)]
    fn rust_baa6a0f3026b8b97(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_baa6a0f3026b8b97"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_baa6a0f3026b8b97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BAA6A0F3026B8B97,
        GROUP_NAME,
        "count_rust_built_baa6a0f3026b8b97"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_baa6a0f3026b8b97)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_baa6a0f3026b8b97)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_baa6a0f3026b8b97)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_baa6a0f3026b8b97)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_baa6a0f3026b8b97)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_baa6a0f3026b8b97)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_baa6a0f3026b8b97)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_baa6a0f3026b8b97)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_baa6a0f3026b8b97)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_baa6a0f3026b8b97)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_baa6a0f3026b8b97)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_baa6a0f3026b8b97)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_baa6a0f3026b8b97)]
    fn reference_baa6a0f3026b8b97(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_baa6a0f3026b8b97"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ccb5780a15595e1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CCB5780A15595E1A, GROUP_NAME, "count_rust_echo_ccb5780a15595e1a")]
    #[bench::empty(args = (0usize), setup = setup_rust_ccb5780a15595e1a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ccb5780a15595e1a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ccb5780a15595e1a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ccb5780a15595e1a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ccb5780a15595e1a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ccb5780a15595e1a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ccb5780a15595e1a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ccb5780a15595e1a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ccb5780a15595e1a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ccb5780a15595e1a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ccb5780a15595e1a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ccb5780a15595e1a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ccb5780a15595e1a)]
    fn rust_ccb5780a15595e1a(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ccb5780a15595e1a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ccb5780a15595e1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CCB5780A15595E1A,
        GROUP_NAME,
        "count_rust_echo_ccb5780a15595e1a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ccb5780a15595e1a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ccb5780a15595e1a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ccb5780a15595e1a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ccb5780a15595e1a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ccb5780a15595e1a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ccb5780a15595e1a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ccb5780a15595e1a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ccb5780a15595e1a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ccb5780a15595e1a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ccb5780a15595e1a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ccb5780a15595e1a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ccb5780a15595e1a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ccb5780a15595e1a)]
    fn reference_ccb5780a15595e1a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ccb5780a15595e1a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d6473fbe58275d4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D6473FBE58275D4A,
        GROUP_NAME,
        "count_python_bcpid_d_d6473fbe58275d4a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d6473fbe58275d4a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d6473fbe58275d4a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d6473fbe58275d4a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d6473fbe58275d4a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d6473fbe58275d4a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d6473fbe58275d4a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d6473fbe58275d4a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d6473fbe58275d4a)]
    #[bench::space_run(args = (8usize), setup = setup_native_d6473fbe58275d4a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d6473fbe58275d4a)]
    #[bench::alternating(args = (10usize), setup = setup_native_d6473fbe58275d4a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d6473fbe58275d4a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d6473fbe58275d4a)]
    fn native_d6473fbe58275d4a(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d6473fbe58275d4a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d6473fbe58275d4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D6473FBE58275D4A,
        GROUP_NAME,
        "count_rust_bcpid_d_d6473fbe58275d4a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d6473fbe58275d4a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d6473fbe58275d4a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d6473fbe58275d4a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d6473fbe58275d4a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d6473fbe58275d4a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d6473fbe58275d4a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d6473fbe58275d4a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d6473fbe58275d4a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d6473fbe58275d4a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d6473fbe58275d4a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d6473fbe58275d4a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d6473fbe58275d4a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d6473fbe58275d4a)]
    fn rust_d6473fbe58275d4a(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d6473fbe58275d4a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d6473fbe58275d4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D6473FBE58275D4A,
        GROUP_NAME,
        "count_rust_bcpid_d_d6473fbe58275d4a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d6473fbe58275d4a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d6473fbe58275d4a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d6473fbe58275d4a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d6473fbe58275d4a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d6473fbe58275d4a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d6473fbe58275d4a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d6473fbe58275d4a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d6473fbe58275d4a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d6473fbe58275d4a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d6473fbe58275d4a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d6473fbe58275d4a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d6473fbe58275d4a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d6473fbe58275d4a)]
    fn reference_d6473fbe58275d4a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d6473fbe58275d4a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d6c61009bff2625b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D6C61009BFF2625B,
        GROUP_NAME,
        "count_python_ptp_hardware_clock_d_d6c61009bff2625b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d6c61009bff2625b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d6c61009bff2625b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d6c61009bff2625b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d6c61009bff2625b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d6c61009bff2625b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d6c61009bff2625b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d6c61009bff2625b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d6c61009bff2625b)]
    #[bench::space_run(args = (8usize), setup = setup_native_d6c61009bff2625b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d6c61009bff2625b)]
    #[bench::alternating(args = (10usize), setup = setup_native_d6c61009bff2625b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d6c61009bff2625b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d6c61009bff2625b)]
    fn native_d6c61009bff2625b(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d6c61009bff2625b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d6c61009bff2625b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D6C61009BFF2625B,
        GROUP_NAME,
        "count_rust_ptp_hardware_clock_d_d6c61009bff2625b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d6c61009bff2625b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d6c61009bff2625b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d6c61009bff2625b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d6c61009bff2625b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d6c61009bff2625b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d6c61009bff2625b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d6c61009bff2625b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d6c61009bff2625b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d6c61009bff2625b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d6c61009bff2625b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d6c61009bff2625b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d6c61009bff2625b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d6c61009bff2625b)]
    fn rust_d6c61009bff2625b(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d6c61009bff2625b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d6c61009bff2625b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D6C61009BFF2625B,
        GROUP_NAME,
        "count_rust_ptp_hardware_clock_d_d6c61009bff2625b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d6c61009bff2625b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d6c61009bff2625b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d6c61009bff2625b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d6c61009bff2625b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d6c61009bff2625b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d6c61009bff2625b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d6c61009bff2625b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d6c61009bff2625b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d6c61009bff2625b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d6c61009bff2625b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d6c61009bff2625b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d6c61009bff2625b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d6c61009bff2625b)]
    fn reference_d6c61009bff2625b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d6c61009bff2625b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d8b4c680b3ac2d0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D8B4C680B3AC2D0D,
        GROUP_NAME,
        "count_python_os_error_d_d8b4c680b3ac2d0d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d8b4c680b3ac2d0d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d8b4c680b3ac2d0d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d8b4c680b3ac2d0d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d8b4c680b3ac2d0d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d8b4c680b3ac2d0d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d8b4c680b3ac2d0d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d8b4c680b3ac2d0d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d8b4c680b3ac2d0d)]
    #[bench::space_run(args = (8usize), setup = setup_native_d8b4c680b3ac2d0d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d8b4c680b3ac2d0d)]
    #[bench::alternating(args = (10usize), setup = setup_native_d8b4c680b3ac2d0d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d8b4c680b3ac2d0d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d8b4c680b3ac2d0d)]
    fn native_d8b4c680b3ac2d0d(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d8b4c680b3ac2d0d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d8b4c680b3ac2d0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D8B4C680B3AC2D0D,
        GROUP_NAME,
        "count_rust_os_error_d_d8b4c680b3ac2d0d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d8b4c680b3ac2d0d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d8b4c680b3ac2d0d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d8b4c680b3ac2d0d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d8b4c680b3ac2d0d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d8b4c680b3ac2d0d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d8b4c680b3ac2d0d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d8b4c680b3ac2d0d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d8b4c680b3ac2d0d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d8b4c680b3ac2d0d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d8b4c680b3ac2d0d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d8b4c680b3ac2d0d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d8b4c680b3ac2d0d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d8b4c680b3ac2d0d)]
    fn rust_d8b4c680b3ac2d0d(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d8b4c680b3ac2d0d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d8b4c680b3ac2d0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D8B4C680B3AC2D0D,
        GROUP_NAME,
        "count_rust_os_error_d_d8b4c680b3ac2d0d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d8b4c680b3ac2d0d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d8b4c680b3ac2d0d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d8b4c680b3ac2d0d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d8b4c680b3ac2d0d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d8b4c680b3ac2d0d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d8b4c680b3ac2d0d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d8b4c680b3ac2d0d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d8b4c680b3ac2d0d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d8b4c680b3ac2d0d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d8b4c680b3ac2d0d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d8b4c680b3ac2d0d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d8b4c680b3ac2d0d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d8b4c680b3ac2d0d)]
    fn reference_d8b4c680b3ac2d0d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d8b4c680b3ac2d0d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f41d98eb4fba6976(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F41D98EB4FBA6976,
        GROUP_NAME,
        "count_python_filename_w_f41d98eb4fba6976"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f41d98eb4fba6976)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f41d98eb4fba6976)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f41d98eb4fba6976)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f41d98eb4fba6976)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f41d98eb4fba6976)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f41d98eb4fba6976)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f41d98eb4fba6976)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f41d98eb4fba6976)]
    #[bench::space_run(args = (8usize), setup = setup_native_f41d98eb4fba6976)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f41d98eb4fba6976)]
    #[bench::alternating(args = (10usize), setup = setup_native_f41d98eb4fba6976)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f41d98eb4fba6976)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f41d98eb4fba6976)]
    fn native_f41d98eb4fba6976(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f41d98eb4fba6976"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f41d98eb4fba6976(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F41D98EB4FBA6976,
        GROUP_NAME,
        "count_rust_filename_w_f41d98eb4fba6976"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f41d98eb4fba6976)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f41d98eb4fba6976)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f41d98eb4fba6976)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f41d98eb4fba6976)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f41d98eb4fba6976)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f41d98eb4fba6976)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f41d98eb4fba6976)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f41d98eb4fba6976)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f41d98eb4fba6976)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f41d98eb4fba6976)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f41d98eb4fba6976)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f41d98eb4fba6976)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f41d98eb4fba6976)]
    fn rust_f41d98eb4fba6976(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f41d98eb4fba6976"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f41d98eb4fba6976(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F41D98EB4FBA6976,
        GROUP_NAME,
        "count_rust_filename_w_f41d98eb4fba6976"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f41d98eb4fba6976)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f41d98eb4fba6976)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f41d98eb4fba6976)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f41d98eb4fba6976)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f41d98eb4fba6976)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f41d98eb4fba6976)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f41d98eb4fba6976)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f41d98eb4fba6976)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f41d98eb4fba6976)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f41d98eb4fba6976)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f41d98eb4fba6976)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f41d98eb4fba6976)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f41d98eb4fba6976)]
    fn reference_f41d98eb4fba6976(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f41d98eb4fba6976"
        );
        std::hint::black_box(result)
    }
    fn setup_native_11a56b577cda119a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_11A56B577CDA119A,
        GROUP_NAME,
        "count_python_w_s_11a56b577cda119a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_11a56b577cda119a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_11a56b577cda119a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_11a56b577cda119a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_11a56b577cda119a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_11a56b577cda119a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_11a56b577cda119a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_11a56b577cda119a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_11a56b577cda119a)]
    #[bench::space_run(args = (8usize), setup = setup_native_11a56b577cda119a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_11a56b577cda119a)]
    #[bench::alternating(args = (10usize), setup = setup_native_11a56b577cda119a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_11a56b577cda119a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_11a56b577cda119a)]
    fn native_11a56b577cda119a(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_11a56b577cda119a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_11a56b577cda119a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_11A56B577CDA119A, GROUP_NAME, "count_rust_w_s_11a56b577cda119a")]
    #[bench::empty(args = (0usize), setup = setup_rust_11a56b577cda119a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_11a56b577cda119a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_11a56b577cda119a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_11a56b577cda119a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_11a56b577cda119a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_11a56b577cda119a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_11a56b577cda119a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_11a56b577cda119a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_11a56b577cda119a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_11a56b577cda119a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_11a56b577cda119a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_11a56b577cda119a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_11a56b577cda119a)]
    fn rust_11a56b577cda119a(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_11a56b577cda119a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_11a56b577cda119a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_11A56B577CDA119A,
        GROUP_NAME,
        "count_rust_w_s_11a56b577cda119a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_11a56b577cda119a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_11a56b577cda119a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_11a56b577cda119a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_11a56b577cda119a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_11a56b577cda119a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_11a56b577cda119a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_11a56b577cda119a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_11a56b577cda119a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_11a56b577cda119a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_11a56b577cda119a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_11a56b577cda119a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_11a56b577cda119a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_11a56b577cda119a)]
    fn reference_11a56b577cda119a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_11a56b577cda119a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5f836fdb852c9c1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5F836FDB852C9C1B,
        GROUP_NAME,
        "count_rust_jpserver_json_5f836fdb852c9c1b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5f836fdb852c9c1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5f836fdb852c9c1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5f836fdb852c9c1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5f836fdb852c9c1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5f836fdb852c9c1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5f836fdb852c9c1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5f836fdb852c9c1b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5f836fdb852c9c1b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5f836fdb852c9c1b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5f836fdb852c9c1b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5f836fdb852c9c1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5f836fdb852c9c1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5f836fdb852c9c1b)]
    fn rust_5f836fdb852c9c1b(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5f836fdb852c9c1b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f836fdb852c9c1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F836FDB852C9C1B,
        GROUP_NAME,
        "count_rust_jpserver_json_5f836fdb852c9c1b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f836fdb852c9c1b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f836fdb852c9c1b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f836fdb852c9c1b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f836fdb852c9c1b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f836fdb852c9c1b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f836fdb852c9c1b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f836fdb852c9c1b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f836fdb852c9c1b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f836fdb852c9c1b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f836fdb852c9c1b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f836fdb852c9c1b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f836fdb852c9c1b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f836fdb852c9c1b)]
    fn reference_5f836fdb852c9c1b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f836fdb852c9c1b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8064e2978ca348a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8064E2978CA348A0,
        GROUP_NAME,
        "count_python_send_slack_canary_p_8064e2978ca348a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8064e2978ca348a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8064e2978ca348a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8064e2978ca348a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8064e2978ca348a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8064e2978ca348a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8064e2978ca348a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8064e2978ca348a0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8064e2978ca348a0)]
    #[bench::space_run(args = (8usize), setup = setup_native_8064e2978ca348a0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8064e2978ca348a0)]
    #[bench::alternating(args = (10usize), setup = setup_native_8064e2978ca348a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8064e2978ca348a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8064e2978ca348a0)]
    fn native_8064e2978ca348a0(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8064e2978ca348a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8064e2978ca348a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8064E2978CA348A0,
        GROUP_NAME,
        "count_rust_send_slack_canary_p_8064e2978ca348a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8064e2978ca348a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8064e2978ca348a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8064e2978ca348a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8064e2978ca348a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8064e2978ca348a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8064e2978ca348a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8064e2978ca348a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8064e2978ca348a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8064e2978ca348a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8064e2978ca348a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8064e2978ca348a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8064e2978ca348a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8064e2978ca348a0)]
    fn rust_8064e2978ca348a0(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8064e2978ca348a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8064e2978ca348a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8064E2978CA348A0,
        GROUP_NAME,
        "count_rust_send_slack_canary_p_8064e2978ca348a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8064e2978ca348a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8064e2978ca348a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8064e2978ca348a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8064e2978ca348a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8064e2978ca348a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8064e2978ca348a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8064e2978ca348a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8064e2978ca348a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8064e2978ca348a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8064e2978ca348a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8064e2978ca348a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8064e2978ca348a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8064e2978ca348a0)]
    fn reference_8064e2978ca348a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8064e2978ca348a0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1d9b34cc4fc92b5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1D9B34CC4FC92B5A,
        GROUP_NAME,
        "count_python_android_d_1d9b34cc4fc92b5a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1d9b34cc4fc92b5a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1d9b34cc4fc92b5a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1d9b34cc4fc92b5a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1d9b34cc4fc92b5a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1d9b34cc4fc92b5a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1d9b34cc4fc92b5a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1d9b34cc4fc92b5a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1d9b34cc4fc92b5a)]
    #[bench::space_run(args = (8usize), setup = setup_native_1d9b34cc4fc92b5a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1d9b34cc4fc92b5a)]
    #[bench::alternating(args = (10usize), setup = setup_native_1d9b34cc4fc92b5a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1d9b34cc4fc92b5a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1d9b34cc4fc92b5a)]
    fn native_1d9b34cc4fc92b5a(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1d9b34cc4fc92b5a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1d9b34cc4fc92b5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1D9B34CC4FC92B5A,
        GROUP_NAME,
        "count_rust_android_d_1d9b34cc4fc92b5a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1d9b34cc4fc92b5a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1d9b34cc4fc92b5a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1d9b34cc4fc92b5a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1d9b34cc4fc92b5a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1d9b34cc4fc92b5a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1d9b34cc4fc92b5a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1d9b34cc4fc92b5a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1d9b34cc4fc92b5a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1d9b34cc4fc92b5a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1d9b34cc4fc92b5a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1d9b34cc4fc92b5a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1d9b34cc4fc92b5a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1d9b34cc4fc92b5a)]
    fn rust_1d9b34cc4fc92b5a(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1d9b34cc4fc92b5a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1d9b34cc4fc92b5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1D9B34CC4FC92B5A,
        GROUP_NAME,
        "count_rust_android_d_1d9b34cc4fc92b5a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1d9b34cc4fc92b5a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1d9b34cc4fc92b5a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1d9b34cc4fc92b5a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1d9b34cc4fc92b5a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1d9b34cc4fc92b5a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1d9b34cc4fc92b5a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1d9b34cc4fc92b5a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1d9b34cc4fc92b5a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1d9b34cc4fc92b5a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1d9b34cc4fc92b5a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1d9b34cc4fc92b5a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1d9b34cc4fc92b5a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1d9b34cc4fc92b5a)]
    fn reference_1d9b34cc4fc92b5a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1d9b34cc4fc92b5a"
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
                criterion::BenchmarkId::new(NATIVE_CA8EF21247AA0D52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ca8ef21247aa0d52(regime);
                    bencher.iter(|| native_ca8ef21247aa0d52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA8EF21247AA0D52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca8ef21247aa0d52(regime);
                    bencher.iter(|| rust_ca8ef21247aa0d52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA8EF21247AA0D52.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca8ef21247aa0d52(regime);
                    bencher.iter(|| reference_ca8ef21247aa0d52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_492FF241FF00C56D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_492ff241ff00c56d(regime);
                    bencher.iter(|| native_492ff241ff00c56d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_492FF241FF00C56D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_492ff241ff00c56d(regime);
                    bencher.iter(|| rust_492ff241ff00c56d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_492FF241FF00C56D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_492ff241ff00c56d(regime);
                    bencher.iter(|| reference_492ff241ff00c56d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_754362697AD62B50.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_754362697ad62b50(regime);
                    bencher.iter(|| native_754362697ad62b50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_754362697AD62B50.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_754362697ad62b50(regime);
                    bencher.iter(|| rust_754362697ad62b50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_754362697AD62B50.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_754362697ad62b50(regime);
                    bencher.iter(|| reference_754362697ad62b50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1CDA4D4F5DACD4C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1cda4d4f5dacd4c3(regime);
                    bencher.iter(|| native_1cda4d4f5dacd4c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1CDA4D4F5DACD4C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1cda4d4f5dacd4c3(regime);
                    bencher.iter(|| rust_1cda4d4f5dacd4c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1CDA4D4F5DACD4C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1cda4d4f5dacd4c3(regime);
                    bencher.iter(|| reference_1cda4d4f5dacd4c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_470BD9FD0B7B75B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_470bd9fd0b7b75b2(regime);
                    bencher.iter(|| native_470bd9fd0b7b75b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_470BD9FD0B7B75B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_470bd9fd0b7b75b2(regime);
                    bencher.iter(|| rust_470bd9fd0b7b75b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_470BD9FD0B7B75B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_470bd9fd0b7b75b2(regime);
                    bencher.iter(|| reference_470bd9fd0b7b75b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_07FBC21249FB7EAC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_07fbc21249fb7eac(regime);
                    bencher.iter(|| rust_07fbc21249fb7eac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_07FBC21249FB7EAC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_07fbc21249fb7eac(regime);
                    bencher.iter(|| reference_07fbc21249fb7eac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0992A8837CF23694.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0992a8837cf23694(regime);
                    bencher.iter(|| rust_0992a8837cf23694(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0992A8837CF23694.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0992a8837cf23694(regime);
                    bencher.iter(|| reference_0992a8837cf23694(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_34DBA5DE6EDC8139.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_34dba5de6edc8139(regime);
                    bencher.iter(|| native_34dba5de6edc8139(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_34DBA5DE6EDC8139.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_34dba5de6edc8139(regime);
                    bencher.iter(|| rust_34dba5de6edc8139(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34DBA5DE6EDC8139.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34dba5de6edc8139(regime);
                    bencher.iter(|| reference_34dba5de6edc8139(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3614AD998098BA8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3614ad998098ba8e(regime);
                    bencher.iter(|| rust_3614ad998098ba8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3614AD998098BA8E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3614ad998098ba8e(regime);
                    bencher.iter(|| reference_3614ad998098ba8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_455186FE2C6BFB1E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_455186fe2c6bfb1e(regime);
                    bencher.iter(|| rust_455186fe2c6bfb1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_455186FE2C6BFB1E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_455186fe2c6bfb1e(regime);
                    bencher.iter(|| reference_455186fe2c6bfb1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4704E62ACB5EE969.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4704e62acb5ee969(regime);
                    bencher.iter(|| native_4704e62acb5ee969(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4704E62ACB5EE969.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4704e62acb5ee969(regime);
                    bencher.iter(|| rust_4704e62acb5ee969(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4704E62ACB5EE969.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4704e62acb5ee969(regime);
                    bencher.iter(|| reference_4704e62acb5ee969(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5DB42F0364BDBA9A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5db42f0364bdba9a(regime);
                    bencher.iter(|| rust_5db42f0364bdba9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5DB42F0364BDBA9A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5db42f0364bdba9a(regime);
                    bencher.iter(|| reference_5db42f0364bdba9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_658B0F819FF71197.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_658b0f819ff71197(regime);
                    bencher.iter(|| native_658b0f819ff71197(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_658B0F819FF71197.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_658b0f819ff71197(regime);
                    bencher.iter(|| rust_658b0f819ff71197(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_658B0F819FF71197.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_658b0f819ff71197(regime);
                    bencher.iter(|| reference_658b0f819ff71197(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8D18A770B37437DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8d18a770b37437de(regime);
                    bencher.iter(|| rust_8d18a770b37437de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8D18A770B37437DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8d18a770b37437de(regime);
                    bencher.iter(|| reference_8d18a770b37437de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9687762590F28BE6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9687762590f28be6(regime);
                    bencher.iter(|| rust_9687762590f28be6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9687762590F28BE6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9687762590f28be6(regime);
                    bencher.iter(|| reference_9687762590f28be6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_99A2D7A38ED95509.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_99a2d7a38ed95509(regime);
                    bencher.iter(|| rust_99a2d7a38ed95509(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_99A2D7A38ED95509.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_99a2d7a38ed95509(regime);
                    bencher.iter(|| reference_99a2d7a38ed95509(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_99F6D81C4F5ABB45.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_99f6d81c4f5abb45(regime);
                    bencher.iter(|| rust_99f6d81c4f5abb45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_99F6D81C4F5ABB45.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_99f6d81c4f5abb45(regime);
                    bencher.iter(|| reference_99f6d81c4f5abb45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A871538F05079BE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a871538f05079be3(regime);
                    bencher.iter(|| native_a871538f05079be3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A871538F05079BE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a871538f05079be3(regime);
                    bencher.iter(|| rust_a871538f05079be3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A871538F05079BE3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a871538f05079be3(regime);
                    bencher.iter(|| reference_a871538f05079be3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AA2B091F196E2EC3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aa2b091f196e2ec3(regime);
                    bencher.iter(|| native_aa2b091f196e2ec3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AA2B091F196E2EC3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aa2b091f196e2ec3(regime);
                    bencher.iter(|| rust_aa2b091f196e2ec3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AA2B091F196E2EC3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aa2b091f196e2ec3(regime);
                    bencher.iter(|| reference_aa2b091f196e2ec3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B191D4625EAA3388.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b191d4625eaa3388(regime);
                    bencher.iter(|| native_b191d4625eaa3388(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B191D4625EAA3388.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b191d4625eaa3388(regime);
                    bencher.iter(|| rust_b191d4625eaa3388(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B191D4625EAA3388.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b191d4625eaa3388(regime);
                    bencher.iter(|| reference_b191d4625eaa3388(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B2D827A104EF959A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b2d827a104ef959a(regime);
                    bencher.iter(|| native_b2d827a104ef959a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B2D827A104EF959A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b2d827a104ef959a(regime);
                    bencher.iter(|| rust_b2d827a104ef959a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B2D827A104EF959A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b2d827a104ef959a(regime);
                    bencher.iter(|| reference_b2d827a104ef959a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B6B5F8DF5B748753.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b6b5f8df5b748753(regime);
                    bencher.iter(|| native_b6b5f8df5b748753(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B6B5F8DF5B748753.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b6b5f8df5b748753(regime);
                    bencher.iter(|| rust_b6b5f8df5b748753(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B6B5F8DF5B748753.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b6b5f8df5b748753(regime);
                    bencher.iter(|| reference_b6b5f8df5b748753(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BAA6A0F3026B8B97.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_baa6a0f3026b8b97(regime);
                    bencher.iter(|| rust_baa6a0f3026b8b97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BAA6A0F3026B8B97.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_baa6a0f3026b8b97(regime);
                    bencher.iter(|| reference_baa6a0f3026b8b97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CCB5780A15595E1A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ccb5780a15595e1a(regime);
                    bencher.iter(|| rust_ccb5780a15595e1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CCB5780A15595E1A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ccb5780a15595e1a(regime);
                    bencher.iter(|| reference_ccb5780a15595e1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D6473FBE58275D4A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d6473fbe58275d4a(regime);
                    bencher.iter(|| native_d6473fbe58275d4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D6473FBE58275D4A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d6473fbe58275d4a(regime);
                    bencher.iter(|| rust_d6473fbe58275d4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D6473FBE58275D4A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d6473fbe58275d4a(regime);
                    bencher.iter(|| reference_d6473fbe58275d4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D6C61009BFF2625B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d6c61009bff2625b(regime);
                    bencher.iter(|| native_d6c61009bff2625b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D6C61009BFF2625B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d6c61009bff2625b(regime);
                    bencher.iter(|| rust_d6c61009bff2625b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D6C61009BFF2625B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d6c61009bff2625b(regime);
                    bencher.iter(|| reference_d6c61009bff2625b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D8B4C680B3AC2D0D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d8b4c680b3ac2d0d(regime);
                    bencher.iter(|| native_d8b4c680b3ac2d0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D8B4C680B3AC2D0D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d8b4c680b3ac2d0d(regime);
                    bencher.iter(|| rust_d8b4c680b3ac2d0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D8B4C680B3AC2D0D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d8b4c680b3ac2d0d(regime);
                    bencher.iter(|| reference_d8b4c680b3ac2d0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F41D98EB4FBA6976.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f41d98eb4fba6976(regime);
                    bencher.iter(|| native_f41d98eb4fba6976(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F41D98EB4FBA6976.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f41d98eb4fba6976(regime);
                    bencher.iter(|| rust_f41d98eb4fba6976(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F41D98EB4FBA6976.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f41d98eb4fba6976(regime);
                    bencher.iter(|| reference_f41d98eb4fba6976(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_11A56B577CDA119A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_11a56b577cda119a(regime);
                    bencher.iter(|| native_11a56b577cda119a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_11A56B577CDA119A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_11a56b577cda119a(regime);
                    bencher.iter(|| rust_11a56b577cda119a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_11A56B577CDA119A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_11a56b577cda119a(regime);
                    bencher.iter(|| reference_11a56b577cda119a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5F836FDB852C9C1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5f836fdb852c9c1b(regime);
                    bencher.iter(|| rust_5f836fdb852c9c1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F836FDB852C9C1B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f836fdb852c9c1b(regime);
                    bencher.iter(|| reference_5f836fdb852c9c1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8064E2978CA348A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8064e2978ca348a0(regime);
                    bencher.iter(|| native_8064e2978ca348a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8064E2978CA348A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8064e2978ca348a0(regime);
                    bencher.iter(|| rust_8064e2978ca348a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8064E2978CA348A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8064e2978ca348a0(regime);
                    bencher.iter(|| reference_8064e2978ca348a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1D9B34CC4FC92B5A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1d9b34cc4fc92b5a(regime);
                    bencher.iter(|| native_1d9b34cc4fc92b5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1D9B34CC4FC92B5A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1d9b34cc4fc92b5a(regime);
                    bencher.iter(|| rust_1d9b34cc4fc92b5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1D9B34CC4FC92B5A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1d9b34cc4fc92b5a(regime);
                    bencher.iter(|| reference_1d9b34cc4fc92b5a(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_CA8EF21247AA0D52 , RUST_CA8EF21247AA0D52 , REFERENCE_CA8EF21247AA0D52 , NATIVE_492FF241FF00C56D , RUST_492FF241FF00C56D , REFERENCE_492FF241FF00C56D , NATIVE_754362697AD62B50 , RUST_754362697AD62B50 , REFERENCE_754362697AD62B50 , NATIVE_1CDA4D4F5DACD4C3 , RUST_1CDA4D4F5DACD4C3 , REFERENCE_1CDA4D4F5DACD4C3 , NATIVE_470BD9FD0B7B75B2 , RUST_470BD9FD0B7B75B2 , REFERENCE_470BD9FD0B7B75B2 , RUST_07FBC21249FB7EAC , REFERENCE_07FBC21249FB7EAC , RUST_0992A8837CF23694 , REFERENCE_0992A8837CF23694 , NATIVE_34DBA5DE6EDC8139 , RUST_34DBA5DE6EDC8139 , REFERENCE_34DBA5DE6EDC8139 , RUST_3614AD998098BA8E , REFERENCE_3614AD998098BA8E , RUST_455186FE2C6BFB1E , REFERENCE_455186FE2C6BFB1E , NATIVE_4704E62ACB5EE969 , RUST_4704E62ACB5EE969 , REFERENCE_4704E62ACB5EE969 , RUST_5DB42F0364BDBA9A , REFERENCE_5DB42F0364BDBA9A , NATIVE_658B0F819FF71197 , RUST_658B0F819FF71197 , REFERENCE_658B0F819FF71197 , RUST_8D18A770B37437DE , REFERENCE_8D18A770B37437DE , RUST_9687762590F28BE6 , REFERENCE_9687762590F28BE6 , RUST_99A2D7A38ED95509 , REFERENCE_99A2D7A38ED95509 , RUST_99F6D81C4F5ABB45 , REFERENCE_99F6D81C4F5ABB45 , NATIVE_A871538F05079BE3 , RUST_A871538F05079BE3 , REFERENCE_A871538F05079BE3 , NATIVE_AA2B091F196E2EC3 , RUST_AA2B091F196E2EC3 , REFERENCE_AA2B091F196E2EC3 , NATIVE_B191D4625EAA3388 , RUST_B191D4625EAA3388 , REFERENCE_B191D4625EAA3388 , NATIVE_B2D827A104EF959A , RUST_B2D827A104EF959A , REFERENCE_B2D827A104EF959A , NATIVE_B6B5F8DF5B748753 , RUST_B6B5F8DF5B748753 , REFERENCE_B6B5F8DF5B748753 , RUST_BAA6A0F3026B8B97 , REFERENCE_BAA6A0F3026B8B97 , RUST_CCB5780A15595E1A , REFERENCE_CCB5780A15595E1A , NATIVE_D6473FBE58275D4A , RUST_D6473FBE58275D4A , REFERENCE_D6473FBE58275D4A , NATIVE_D6C61009BFF2625B , RUST_D6C61009BFF2625B , REFERENCE_D6C61009BFF2625B , NATIVE_D8B4C680B3AC2D0D , RUST_D8B4C680B3AC2D0D , REFERENCE_D8B4C680B3AC2D0D , NATIVE_F41D98EB4FBA6976 , RUST_F41D98EB4FBA6976 , REFERENCE_F41D98EB4FBA6976 , NATIVE_11A56B577CDA119A , RUST_11A56B577CDA119A , REFERENCE_11A56B577CDA119A , RUST_5F836FDB852C9C1B , REFERENCE_5F836FDB852C9C1B , NATIVE_8064E2978CA348A0 , RUST_8064E2978CA348A0 , REFERENCE_8064E2978CA348A0 , NATIVE_1D9B34CC4FC92B5A , RUST_1D9B34CC4FC92B5A , REFERENCE_1D9B34CC4FC92B5A] , } , } ,);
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
