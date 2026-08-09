//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_repeat_unicode_anchored_005";
regexity::regex!(Native0, "^\\[([^\\]]+)\\]\\(([^)]+)\\)$", dialect = Python);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^\\[([^\\]]+)\\]\\(([^)]+)\\)$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^SHA256\\(([^/\\\\]+)\\)= ([0-9a-f]{64})$",
    dialect = Python
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^SHA256\\(([^/\\\\]+)\\)= ([0-9a-f]{64})$",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^usleep\\((\\d+)\\)", dialect = Python);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^usleep\\((\\d+)\\)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^S(\\d+)_", dialect = Python);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^S(\\d+)_", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^P(\\d+)D$", dialect = Python);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^P(\\d+)D$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^pylock\\.([^.]+)\\.toml$", dialect = Python);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^pylock\\.([^.]+)\\.toml$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^- \\*\\*([^*]+)\\*\\*\\s*(.*)$", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^- \\*\\*([^*]+)\\*\\*\\s*(.*)$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^- \\*\\*([^*]+)\\*\\*\\s*\\u2014\\s*(.+)$",
    dialect = Python
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^- \\*\\*([^*]+)\\*\\*\\s*\\u2014\\s*(.+)$",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\A---\\n(.*?)\\n---\\n", dialect = Python);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\A---\\n(.*?)\\n---\\n", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^Hardware Address: (.*)", dialect = Python);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^Hardware Address: (.*)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^NAME=(.*)", dialect = Python);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^NAME=(.*)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^Target: (.*)$", dialect = Python);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^Target: (.*)$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^No module named (.*)$", dialect = Python);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^No module named (.*)$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^Preprocessing (.*)...$", dialect = Python);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^Preprocessing (.*)...$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^bytes=(\\d*)-(\\d*)$", dialect = Python);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^bytes=(\\d*)-(\\d*)$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^\\((.*)\\)$", dialect = Python);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^\\((.*)\\)$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^'(?P<contents>.*)'$", dialect = Python);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^'(?P<contents>.*)'$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^arn:(aws).*:s3-object-lambda:[a-z\\-0-9]+:[0-9]{12}:accesspoint[/:][a-zA-Z0-9\\-]{1,63}",
    dialect = Python
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^arn:(aws).*:s3-object-lambda:[a-z\\-0-9]+:[0-9]{12}:accesspoint[/:][a-zA-Z0-9\\-]{1,63}",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^# START GENERATED CYTHON IMPORT$\\n(.*)\\n^# END GENERATED CYTHON IMPORT$",
    dialect = Python
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^# START GENERATED CYTHON IMPORT$\\n(.*)\\n^# END GENERATED CYTHON IMPORT$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^or\\b\\s*", dialect = Python);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^or\\b\\s*", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^and\\b\\s*", dialect = Python);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^and\\b\\s*", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^__version__ = ['\\\"]([^'\\\"]*)['\\\"]",
    dialect = Python
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "^__version__ = ['\\\"]([^'\\\"]*)['\\\"]",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^# flake8[:=]\\s*noqa", dialect = Python);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^# flake8[:=]\\s*noqa", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^pydantic-core-.+?/tests/", dialect = Python);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^pydantic-core-.+?/tests/", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^##\\s+(.+?)\\s*$", dialect = Python);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^##\\s+(.+?)\\s*$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^###\\s+(.+?)\\s*$", dialect = Python);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^###\\s+(.+?)\\s*$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^#define\\s+(\\w+)\\s+(\\d+)$", dialect = Python);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^#define\\s+(\\w+)\\s+(\\d+)$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^Migrate\\s+(\\S+)\\s+to Linear-tracked execution\\s*$",
    dialect = Python
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^Migrate\\s+(\\S+)\\s+to Linear-tracked execution\\s*$",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "^## MENU\\s+(\\d+):\\s*(.+?)\\s*$",
    dialect = Python
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^## MENU\\s+(\\d+):\\s*(.+?)\\s*$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "^## AISLE\\s+(\\d+):\\s*(.+?)\\s*$",
    dialect = Python
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^## AISLE\\s+(\\d+):\\s*(.+?)\\s*$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^O-\\d{3,}$", dialect = Python);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^O-\\d{3,}$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^level_\\d+$", dialect = Python);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^level_\\d+$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 15342usize,
        id: "569940a8bd40fd12",
        pattern: "^\\[([^\\]]+)\\]\\(([^)]+)\\)$",
        engine: "Python re",
        url: "https://github.com/CSalcedoDataBI/dax-for-agents/blob/1df40774fb1814232af16338d54612ade4b09c59/skills/dax-reference/scripts/sync_query_docs.py#L30",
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
        index: 15505usize,
        id: "cbd53f42836204de",
        pattern: "^SHA256\\(([^/\\\\]+)\\)= ([0-9a-f]{64})$",
        engine: "Python re",
        url: "https://github.com/mdaneri/Atlaso/blob/6a51519310ac10bb8389ccafb5189d1f29a6dfb3/scripts/publish_release.py#L20",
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
        index: 14969usize,
        id: "b41bde729cd4ca6e",
        pattern: "^usleep\\((\\d+)\\)",
        engine: "Python re",
        url: "https://github.com/OpenIPC/ipctool/blob/697f1adc10981b780c557f91cc04112e88cd8a7f/tools/trace_segment.py#L32",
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
        index: 15379usize,
        id: "cf59c642fa3a937b",
        pattern: "^S(\\d+)_",
        engine: "Python re",
        url: "https://github.com/XushengZhu-ROOT/EEG-Review-Paper-Repo/blob/e22618b4bd82c4e4d369b6878f620660d3ed853e/biot_finetune/run_binary_supervised.py#L705",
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
        index: 10813usize,
        id: "b42b6dec7df893ad",
        pattern: "^P(\\d+)D$",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_internal/cli/cmdoptions.py#L507",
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
        index: 12806usize,
        id: "c879ce89369eb4d1",
        pattern: "^pylock\\.([^.]+)\\.toml$",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/packaging/pylock.py#L76",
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
        index: 15161usize,
        id: "62d84b015294f82a",
        pattern: "^- \\*\\*([^*]+)\\*\\*\\s*(.*)$",
        engine: "Python re",
        url: "https://github.com/intel-retail/voice-enabled-interactions/blob/c6c7309d634c4af36f3701c7e8bc960bdfe79d04/smart-kiosk-assistant/rag-service/scripts/generate_sample_qna.py#L155",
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
        index: 15163usize,
        id: "f72e19659b56a64c",
        pattern: "^- \\*\\*([^*]+)\\*\\*\\s*\\u2014\\s*(.+)$",
        engine: "Python re",
        url: "https://github.com/intel-retail/voice-enabled-interactions/blob/c6c7309d634c4af36f3701c7e8bc960bdfe79d04/smart-kiosk-assistant/rag-service/scripts/generate_sample_qna.py#L354",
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
        index: 15554usize,
        id: "e785efc1c8984454",
        pattern: "\\A---\\n(.*?)\\n---\\n",
        engine: "Python re",
        url: "https://github.com/SnowboardTechie/dotfiles/blob/e075ddee26e1934401bfe58be4f83a4333517b66/tests/test-adapted-agent-skills.py#L65",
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
        index: 10743usize,
        id: "3a99d82c8dff90d0",
        pattern: "^Hardware Address: (.*)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/facts/network/aix.py#L110",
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
        index: 10807usize,
        id: "c6768115258f1d1e",
        pattern: "^NAME=(.*)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/facts/system/distribution.py#L274",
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
        index: 10861usize,
        id: "64073b4506dcf4a7",
        pattern: "^Target: (.*)$",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/_build_utils/gcc_build_bitness.py#L11",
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
        index: 10809usize,
        id: "d906f139f13e3e66",
        pattern: "^No module named (.*)$",
        engine: "Python re",
        url: "https://github.com/pytest-dev/pytest/blob/6a30f9e5764d106ce5a37e5bb706e797d46e318f/src/_pytest/monkeypatch.py#L28",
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
        index: 15445usize,
        id: "8eeb38df056ad8e2",
        pattern: "^Preprocessing (.*)...$",
        engine: "Python re",
        url: "https://github.com/apconole/dpdk/blob/4065c20f4b8fee6b339ad657b8fd0a437ce9272d/doc/api/generate_doxygen.py#L8",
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
        index: 12412usize,
        id: "c5dfd7e73d36fd94",
        pattern: "^bytes=(\\d*)-(\\d*)$",
        engine: "Python re",
        url: "https://github.com/aio-libs/aiohttp/blob/eb38b3cad06db0111bcfc637fae5bc6dfaa88ae9/aiohttp/web_request.py#L644",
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
        index: 11723usize,
        id: "3480019ea5d83f63",
        pattern: "^\\((.*)\\)$",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/ext/autosummary/__init__.py#L468",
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
        index: 8719usize,
        id: "7cc99239c49d9e03",
        pattern: "^'(?P<contents>.*)'$",
        engine: "Python re",
        url: "https://github.com/scikit-learn/scikit-learn/blob/a456b324bc68cf86ef4394f36debe83d829fb124/sklearn/datasets/_arff_parser.py#L432",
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
        index: 12381usize,
        id: "40231e52f64a9a83",
        pattern: "^arn:(aws).*:s3-object-lambda:[a-z\\-0-9]+:[0-9]{12}:accesspoint[/:][a-zA-Z0-9\\-]{1,63}",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/s3transfer/manager.py#L236",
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
        index: 8646usize,
        id: "1d3bd995f4085673",
        pattern: "^# START GENERATED CYTHON IMPORT$\\n(.*)\\n^# END GENERATED CYTHON IMPORT$",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/tools/cython_imports.py#L9",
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
        index: 12760usize,
        id: "44d84b1dbd245a9b",
        pattern: "^or\\b\\s*",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/distlib/util.py#L48",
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
        index: 12374usize,
        id: "7e4595072ccd52bd",
        pattern: "^and\\b\\s*",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/distlib/util.py#L49",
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
        index: 12357usize,
        id: "df116e8757c4da5e",
        pattern: "^__version__ = ['\\\"]([^'\\\"]*)['\\\"]",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/setup.py#L19",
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
        index: 14960usize,
        id: "6b8f00623e0fa352",
        pattern: "^# flake8[:=]\\s*noqa",
        engine: "Python re",
        url: "https://github.com/asottile/yesqa/blob/9f2e49607e9a73c610bd6a133f56c0715e0b33e9/yesqa.py#L17",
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
        index: 12804usize,
        id: "6f94e9cf6f3a554b",
        pattern: "^pydantic-core-.+?/tests/",
        engine: "Python re",
        url: "https://github.com/pydantic/pydantic/blob/952c239fadf1f64e5d29cbf15d1696548d8ac53c/pydantic-core/wasm-preview/run_tests.py#L30",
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
        index: 15166usize,
        id: "2443beddc30ccf61",
        pattern: "^##\\s+(.+?)\\s*$",
        engine: "Python re",
        url: "https://github.com/intel-retail/voice-enabled-interactions/blob/c6c7309d634c4af36f3701c7e8bc960bdfe79d04/smart-kiosk-assistant/rag-service/scripts/generate_sample_qna.py#L559",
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
        index: 15160usize,
        id: "333ecea31b960fde",
        pattern: "^###\\s+(.+?)\\s*$",
        engine: "Python re",
        url: "https://github.com/intel-retail/voice-enabled-interactions/blob/c6c7309d634c4af36f3701c7e8bc960bdfe79d04/smart-kiosk-assistant/rag-service/scripts/generate_sample_qna.py#L154",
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
        index: 8696usize,
        id: "029eea1a79ed8bd0",
        pattern: "^#define\\s+(\\w+)\\s+(\\d+)$",
        engine: "Python re",
        url: "https://github.com/psf/black/blob/8947c48ef2077c3a301b03c1e814dc2e3f78436e/src/blib2to3/pgen2/conv.py#L73",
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
        index: 15302usize,
        id: "2593bcc306c6bc7b",
        pattern: "^Migrate\\s+(\\S+)\\s+to Linear-tracked execution\\s*$",
        engine: "Python re",
        url: "https://github.com/assafkip/kipi-system/blob/05331da2f3a9aa6cba319fdef4cf3f61e78f26a0/q-system/.q-system/scripts/linear-collapse-jobmigration.py#L69",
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
        index: 15162usize,
        id: "c48e78e77805d8a1",
        pattern: "^## MENU\\s+(\\d+):\\s*(.+?)\\s*$",
        engine: "Python re",
        url: "https://github.com/intel-retail/voice-enabled-interactions/blob/c6c7309d634c4af36f3701c7e8bc960bdfe79d04/smart-kiosk-assistant/rag-service/scripts/generate_sample_qna.py#L352",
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
        index: 15159usize,
        id: "e56e1ff2d7a6da9a",
        pattern: "^## AISLE\\s+(\\d+):\\s*(.+?)\\s*$",
        engine: "Python re",
        url: "https://github.com/intel-retail/voice-enabled-interactions/blob/c6c7309d634c4af36f3701c7e8bc960bdfe79d04/smart-kiosk-assistant/rag-service/scripts/generate_sample_qna.py#L153",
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
        index: 15101usize,
        id: "15a0c952905de8ec",
        pattern: "^O-\\d{3,}$",
        engine: "Python re",
        url: "https://github.com/shimo4228/contemplative-agent/blob/c8db8b9124fb97c31a6a103c38f3b4a7996089ef/scripts/observation_ledger.py#L57",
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
        index: 12696usize,
        id: "63b0e05dd3ae8545",
        pattern: "^level_\\d+$",
        engine: "Python re",
        url: "https://github.com/pandas-dev/pandas/blob/6eba694f5d8555717aea3acca35869537ba4856b/pandas/io/pytables.py#L5830",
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
    fn setup_native_569940a8bd40fd12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_569940A8BD40FD12,
        GROUP_NAME,
        "count_python_pattern_569940a8bd40fd12"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_569940a8bd40fd12)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_569940a8bd40fd12)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_569940a8bd40fd12)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_569940a8bd40fd12)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_569940a8bd40fd12)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_569940a8bd40fd12)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_569940a8bd40fd12)]
    #[bench::zero_run(args = (7usize), setup = setup_native_569940a8bd40fd12)]
    #[bench::space_run(args = (8usize), setup = setup_native_569940a8bd40fd12)]
    #[bench::newline_run(args = (9usize), setup = setup_native_569940a8bd40fd12)]
    #[bench::alternating(args = (10usize), setup = setup_native_569940a8bd40fd12)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_569940a8bd40fd12)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_569940a8bd40fd12)]
    fn native_569940a8bd40fd12(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_569940a8bd40fd12"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_569940a8bd40fd12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_569940A8BD40FD12,
        GROUP_NAME,
        "count_rust_pattern_569940a8bd40fd12"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_569940a8bd40fd12)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_569940a8bd40fd12)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_569940a8bd40fd12)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_569940a8bd40fd12)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_569940a8bd40fd12)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_569940a8bd40fd12)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_569940a8bd40fd12)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_569940a8bd40fd12)]
    #[bench::space_run(args = (8usize), setup = setup_rust_569940a8bd40fd12)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_569940a8bd40fd12)]
    #[bench::alternating(args = (10usize), setup = setup_rust_569940a8bd40fd12)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_569940a8bd40fd12)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_569940a8bd40fd12)]
    fn rust_569940a8bd40fd12(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_569940a8bd40fd12"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_569940a8bd40fd12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_569940A8BD40FD12,
        GROUP_NAME,
        "count_rust_pattern_569940a8bd40fd12"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_569940a8bd40fd12)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_569940a8bd40fd12)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_569940a8bd40fd12)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_569940a8bd40fd12)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_569940a8bd40fd12)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_569940a8bd40fd12)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_569940a8bd40fd12)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_569940a8bd40fd12)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_569940a8bd40fd12)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_569940a8bd40fd12)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_569940a8bd40fd12)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_569940a8bd40fd12)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_569940a8bd40fd12)]
    fn reference_569940a8bd40fd12(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_569940a8bd40fd12"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cbd53f42836204de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CBD53F42836204DE,
        GROUP_NAME,
        "count_python_sha256_0_9a_f_cbd53f42836204de"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cbd53f42836204de)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cbd53f42836204de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cbd53f42836204de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cbd53f42836204de)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cbd53f42836204de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cbd53f42836204de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cbd53f42836204de)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cbd53f42836204de)]
    #[bench::space_run(args = (8usize), setup = setup_native_cbd53f42836204de)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cbd53f42836204de)]
    #[bench::alternating(args = (10usize), setup = setup_native_cbd53f42836204de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cbd53f42836204de)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cbd53f42836204de)]
    fn native_cbd53f42836204de(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cbd53f42836204de"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cbd53f42836204de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CBD53F42836204DE,
        GROUP_NAME,
        "count_rust_sha256_0_9a_f_cbd53f42836204de"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cbd53f42836204de)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cbd53f42836204de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cbd53f42836204de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cbd53f42836204de)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cbd53f42836204de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cbd53f42836204de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cbd53f42836204de)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cbd53f42836204de)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cbd53f42836204de)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cbd53f42836204de)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cbd53f42836204de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cbd53f42836204de)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cbd53f42836204de)]
    fn rust_cbd53f42836204de(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cbd53f42836204de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cbd53f42836204de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CBD53F42836204DE,
        GROUP_NAME,
        "count_rust_sha256_0_9a_f_cbd53f42836204de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cbd53f42836204de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cbd53f42836204de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cbd53f42836204de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cbd53f42836204de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cbd53f42836204de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cbd53f42836204de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cbd53f42836204de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cbd53f42836204de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cbd53f42836204de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cbd53f42836204de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cbd53f42836204de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cbd53f42836204de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cbd53f42836204de)]
    fn reference_cbd53f42836204de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cbd53f42836204de"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b41bde729cd4ca6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B41BDE729CD4CA6E,
        GROUP_NAME,
        "count_python_usleep_d_b41bde729cd4ca6e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b41bde729cd4ca6e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b41bde729cd4ca6e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b41bde729cd4ca6e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b41bde729cd4ca6e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b41bde729cd4ca6e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b41bde729cd4ca6e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b41bde729cd4ca6e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b41bde729cd4ca6e)]
    #[bench::space_run(args = (8usize), setup = setup_native_b41bde729cd4ca6e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b41bde729cd4ca6e)]
    #[bench::alternating(args = (10usize), setup = setup_native_b41bde729cd4ca6e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b41bde729cd4ca6e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b41bde729cd4ca6e)]
    fn native_b41bde729cd4ca6e(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b41bde729cd4ca6e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b41bde729cd4ca6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B41BDE729CD4CA6E,
        GROUP_NAME,
        "count_rust_usleep_d_b41bde729cd4ca6e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b41bde729cd4ca6e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b41bde729cd4ca6e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b41bde729cd4ca6e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b41bde729cd4ca6e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b41bde729cd4ca6e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b41bde729cd4ca6e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b41bde729cd4ca6e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b41bde729cd4ca6e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b41bde729cd4ca6e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b41bde729cd4ca6e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b41bde729cd4ca6e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b41bde729cd4ca6e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b41bde729cd4ca6e)]
    fn rust_b41bde729cd4ca6e(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b41bde729cd4ca6e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b41bde729cd4ca6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B41BDE729CD4CA6E,
        GROUP_NAME,
        "count_rust_usleep_d_b41bde729cd4ca6e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b41bde729cd4ca6e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b41bde729cd4ca6e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b41bde729cd4ca6e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b41bde729cd4ca6e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b41bde729cd4ca6e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b41bde729cd4ca6e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b41bde729cd4ca6e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b41bde729cd4ca6e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b41bde729cd4ca6e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b41bde729cd4ca6e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b41bde729cd4ca6e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b41bde729cd4ca6e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b41bde729cd4ca6e)]
    fn reference_b41bde729cd4ca6e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b41bde729cd4ca6e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cf59c642fa3a937b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CF59C642FA3A937B,
        GROUP_NAME,
        "count_python_s_d_cf59c642fa3a937b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cf59c642fa3a937b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cf59c642fa3a937b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cf59c642fa3a937b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cf59c642fa3a937b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cf59c642fa3a937b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cf59c642fa3a937b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cf59c642fa3a937b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cf59c642fa3a937b)]
    #[bench::space_run(args = (8usize), setup = setup_native_cf59c642fa3a937b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cf59c642fa3a937b)]
    #[bench::alternating(args = (10usize), setup = setup_native_cf59c642fa3a937b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cf59c642fa3a937b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cf59c642fa3a937b)]
    fn native_cf59c642fa3a937b(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cf59c642fa3a937b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf59c642fa3a937b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CF59C642FA3A937B, GROUP_NAME, "count_rust_s_d_cf59c642fa3a937b")]
    #[bench::empty(args = (0usize), setup = setup_rust_cf59c642fa3a937b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf59c642fa3a937b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf59c642fa3a937b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf59c642fa3a937b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf59c642fa3a937b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf59c642fa3a937b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf59c642fa3a937b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf59c642fa3a937b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf59c642fa3a937b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf59c642fa3a937b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf59c642fa3a937b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf59c642fa3a937b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf59c642fa3a937b)]
    fn rust_cf59c642fa3a937b(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf59c642fa3a937b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf59c642fa3a937b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF59C642FA3A937B,
        GROUP_NAME,
        "count_rust_s_d_cf59c642fa3a937b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf59c642fa3a937b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf59c642fa3a937b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf59c642fa3a937b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf59c642fa3a937b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf59c642fa3a937b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf59c642fa3a937b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf59c642fa3a937b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf59c642fa3a937b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf59c642fa3a937b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf59c642fa3a937b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf59c642fa3a937b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf59c642fa3a937b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf59c642fa3a937b)]
    fn reference_cf59c642fa3a937b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf59c642fa3a937b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b42b6dec7df893ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B42B6DEC7DF893AD,
        GROUP_NAME,
        "count_python_p_d_d_b42b6dec7df893ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b42b6dec7df893ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b42b6dec7df893ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b42b6dec7df893ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b42b6dec7df893ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b42b6dec7df893ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b42b6dec7df893ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b42b6dec7df893ad)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b42b6dec7df893ad)]
    #[bench::space_run(args = (8usize), setup = setup_native_b42b6dec7df893ad)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b42b6dec7df893ad)]
    #[bench::alternating(args = (10usize), setup = setup_native_b42b6dec7df893ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b42b6dec7df893ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b42b6dec7df893ad)]
    fn native_b42b6dec7df893ad(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b42b6dec7df893ad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b42b6dec7df893ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B42B6DEC7DF893AD, GROUP_NAME, "count_rust_p_d_d_b42b6dec7df893ad")]
    #[bench::empty(args = (0usize), setup = setup_rust_b42b6dec7df893ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b42b6dec7df893ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b42b6dec7df893ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b42b6dec7df893ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b42b6dec7df893ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b42b6dec7df893ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b42b6dec7df893ad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b42b6dec7df893ad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b42b6dec7df893ad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b42b6dec7df893ad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b42b6dec7df893ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b42b6dec7df893ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b42b6dec7df893ad)]
    fn rust_b42b6dec7df893ad(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b42b6dec7df893ad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b42b6dec7df893ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B42B6DEC7DF893AD,
        GROUP_NAME,
        "count_rust_p_d_d_b42b6dec7df893ad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b42b6dec7df893ad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b42b6dec7df893ad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b42b6dec7df893ad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b42b6dec7df893ad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b42b6dec7df893ad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b42b6dec7df893ad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b42b6dec7df893ad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b42b6dec7df893ad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b42b6dec7df893ad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b42b6dec7df893ad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b42b6dec7df893ad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b42b6dec7df893ad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b42b6dec7df893ad)]
    fn reference_b42b6dec7df893ad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b42b6dec7df893ad"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c879ce89369eb4d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C879CE89369EB4D1,
        GROUP_NAME,
        "count_python_pylock_toml_c879ce89369eb4d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c879ce89369eb4d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c879ce89369eb4d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c879ce89369eb4d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c879ce89369eb4d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c879ce89369eb4d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c879ce89369eb4d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c879ce89369eb4d1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c879ce89369eb4d1)]
    #[bench::space_run(args = (8usize), setup = setup_native_c879ce89369eb4d1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c879ce89369eb4d1)]
    #[bench::alternating(args = (10usize), setup = setup_native_c879ce89369eb4d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c879ce89369eb4d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c879ce89369eb4d1)]
    fn native_c879ce89369eb4d1(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c879ce89369eb4d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c879ce89369eb4d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C879CE89369EB4D1,
        GROUP_NAME,
        "count_rust_pylock_toml_c879ce89369eb4d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c879ce89369eb4d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c879ce89369eb4d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c879ce89369eb4d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c879ce89369eb4d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c879ce89369eb4d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c879ce89369eb4d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c879ce89369eb4d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c879ce89369eb4d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c879ce89369eb4d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c879ce89369eb4d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c879ce89369eb4d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c879ce89369eb4d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c879ce89369eb4d1)]
    fn rust_c879ce89369eb4d1(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c879ce89369eb4d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c879ce89369eb4d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C879CE89369EB4D1,
        GROUP_NAME,
        "count_rust_pylock_toml_c879ce89369eb4d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c879ce89369eb4d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c879ce89369eb4d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c879ce89369eb4d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c879ce89369eb4d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c879ce89369eb4d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c879ce89369eb4d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c879ce89369eb4d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c879ce89369eb4d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c879ce89369eb4d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c879ce89369eb4d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c879ce89369eb4d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c879ce89369eb4d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c879ce89369eb4d1)]
    fn reference_c879ce89369eb4d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c879ce89369eb4d1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_62d84b015294f82a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_62D84B015294F82A, GROUP_NAME, "count_python_s_62d84b015294f82a")]
    #[bench::empty(args = (0usize), setup = setup_native_62d84b015294f82a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_62d84b015294f82a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_62d84b015294f82a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_62d84b015294f82a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_62d84b015294f82a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_62d84b015294f82a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_62d84b015294f82a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_62d84b015294f82a)]
    #[bench::space_run(args = (8usize), setup = setup_native_62d84b015294f82a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_62d84b015294f82a)]
    #[bench::alternating(args = (10usize), setup = setup_native_62d84b015294f82a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_62d84b015294f82a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_62d84b015294f82a)]
    fn native_62d84b015294f82a(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_62d84b015294f82a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_62d84b015294f82a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_62D84B015294F82A, GROUP_NAME, "count_rust_s_62d84b015294f82a")]
    #[bench::empty(args = (0usize), setup = setup_rust_62d84b015294f82a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_62d84b015294f82a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_62d84b015294f82a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_62d84b015294f82a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_62d84b015294f82a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_62d84b015294f82a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_62d84b015294f82a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_62d84b015294f82a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_62d84b015294f82a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_62d84b015294f82a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_62d84b015294f82a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_62d84b015294f82a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_62d84b015294f82a)]
    fn rust_62d84b015294f82a(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_62d84b015294f82a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_62d84b015294f82a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_62D84B015294F82A,
        GROUP_NAME,
        "count_rust_s_62d84b015294f82a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_62d84b015294f82a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_62d84b015294f82a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_62d84b015294f82a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_62d84b015294f82a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_62d84b015294f82a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_62d84b015294f82a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_62d84b015294f82a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_62d84b015294f82a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_62d84b015294f82a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_62d84b015294f82a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_62d84b015294f82a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_62d84b015294f82a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_62d84b015294f82a)]
    fn reference_62d84b015294f82a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_62d84b015294f82a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f72e19659b56a64c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F72E19659B56A64C,
        GROUP_NAME,
        "count_python_s_u2014_s_f72e19659b56a64c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f72e19659b56a64c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f72e19659b56a64c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f72e19659b56a64c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f72e19659b56a64c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f72e19659b56a64c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f72e19659b56a64c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f72e19659b56a64c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f72e19659b56a64c)]
    #[bench::space_run(args = (8usize), setup = setup_native_f72e19659b56a64c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f72e19659b56a64c)]
    #[bench::alternating(args = (10usize), setup = setup_native_f72e19659b56a64c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f72e19659b56a64c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f72e19659b56a64c)]
    fn native_f72e19659b56a64c(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f72e19659b56a64c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f72e19659b56a64c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F72E19659B56A64C,
        GROUP_NAME,
        "count_rust_s_u2014_s_f72e19659b56a64c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f72e19659b56a64c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f72e19659b56a64c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f72e19659b56a64c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f72e19659b56a64c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f72e19659b56a64c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f72e19659b56a64c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f72e19659b56a64c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f72e19659b56a64c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f72e19659b56a64c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f72e19659b56a64c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f72e19659b56a64c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f72e19659b56a64c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f72e19659b56a64c)]
    fn rust_f72e19659b56a64c(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f72e19659b56a64c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f72e19659b56a64c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F72E19659B56A64C,
        GROUP_NAME,
        "count_rust_s_u2014_s_f72e19659b56a64c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f72e19659b56a64c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f72e19659b56a64c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f72e19659b56a64c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f72e19659b56a64c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f72e19659b56a64c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f72e19659b56a64c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f72e19659b56a64c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f72e19659b56a64c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f72e19659b56a64c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f72e19659b56a64c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f72e19659b56a64c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f72e19659b56a64c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f72e19659b56a64c)]
    fn reference_f72e19659b56a64c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f72e19659b56a64c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e785efc1c8984454(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E785EFC1C8984454,
        GROUP_NAME,
        "count_rust_a_n_n_n_e785efc1c8984454"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e785efc1c8984454)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e785efc1c8984454)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e785efc1c8984454)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e785efc1c8984454)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e785efc1c8984454)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e785efc1c8984454)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e785efc1c8984454)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e785efc1c8984454)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e785efc1c8984454)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e785efc1c8984454)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e785efc1c8984454)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e785efc1c8984454)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e785efc1c8984454)]
    fn rust_e785efc1c8984454(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e785efc1c8984454"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e785efc1c8984454(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E785EFC1C8984454,
        GROUP_NAME,
        "count_rust_a_n_n_n_e785efc1c8984454"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e785efc1c8984454)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e785efc1c8984454)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e785efc1c8984454)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e785efc1c8984454)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e785efc1c8984454)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e785efc1c8984454)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e785efc1c8984454)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e785efc1c8984454)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e785efc1c8984454)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e785efc1c8984454)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e785efc1c8984454)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e785efc1c8984454)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e785efc1c8984454)]
    fn reference_e785efc1c8984454(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e785efc1c8984454"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3a99d82c8dff90d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3A99D82C8DFF90D0,
        GROUP_NAME,
        "count_python_hardware_address_3a99d82c8dff90d0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3a99d82c8dff90d0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3a99d82c8dff90d0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3a99d82c8dff90d0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3a99d82c8dff90d0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3a99d82c8dff90d0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3a99d82c8dff90d0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3a99d82c8dff90d0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3a99d82c8dff90d0)]
    #[bench::space_run(args = (8usize), setup = setup_native_3a99d82c8dff90d0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3a99d82c8dff90d0)]
    #[bench::alternating(args = (10usize), setup = setup_native_3a99d82c8dff90d0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3a99d82c8dff90d0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3a99d82c8dff90d0)]
    fn native_3a99d82c8dff90d0(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3a99d82c8dff90d0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3a99d82c8dff90d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3A99D82C8DFF90D0,
        GROUP_NAME,
        "count_rust_hardware_address_3a99d82c8dff90d0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3a99d82c8dff90d0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3a99d82c8dff90d0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3a99d82c8dff90d0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3a99d82c8dff90d0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3a99d82c8dff90d0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3a99d82c8dff90d0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3a99d82c8dff90d0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3a99d82c8dff90d0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3a99d82c8dff90d0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3a99d82c8dff90d0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3a99d82c8dff90d0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3a99d82c8dff90d0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3a99d82c8dff90d0)]
    fn rust_3a99d82c8dff90d0(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3a99d82c8dff90d0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3a99d82c8dff90d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3A99D82C8DFF90D0,
        GROUP_NAME,
        "count_rust_hardware_address_3a99d82c8dff90d0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3a99d82c8dff90d0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3a99d82c8dff90d0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3a99d82c8dff90d0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3a99d82c8dff90d0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3a99d82c8dff90d0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3a99d82c8dff90d0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3a99d82c8dff90d0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3a99d82c8dff90d0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3a99d82c8dff90d0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3a99d82c8dff90d0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3a99d82c8dff90d0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3a99d82c8dff90d0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3a99d82c8dff90d0)]
    fn reference_3a99d82c8dff90d0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3a99d82c8dff90d0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c6768115258f1d1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C6768115258F1D1E,
        GROUP_NAME,
        "count_python_name_c6768115258f1d1e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c6768115258f1d1e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c6768115258f1d1e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c6768115258f1d1e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c6768115258f1d1e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c6768115258f1d1e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c6768115258f1d1e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c6768115258f1d1e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c6768115258f1d1e)]
    #[bench::space_run(args = (8usize), setup = setup_native_c6768115258f1d1e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c6768115258f1d1e)]
    #[bench::alternating(args = (10usize), setup = setup_native_c6768115258f1d1e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c6768115258f1d1e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c6768115258f1d1e)]
    fn native_c6768115258f1d1e(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c6768115258f1d1e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c6768115258f1d1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C6768115258F1D1E, GROUP_NAME, "count_rust_name_c6768115258f1d1e")]
    #[bench::empty(args = (0usize), setup = setup_rust_c6768115258f1d1e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c6768115258f1d1e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c6768115258f1d1e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c6768115258f1d1e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c6768115258f1d1e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c6768115258f1d1e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c6768115258f1d1e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c6768115258f1d1e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c6768115258f1d1e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c6768115258f1d1e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c6768115258f1d1e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c6768115258f1d1e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c6768115258f1d1e)]
    fn rust_c6768115258f1d1e(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c6768115258f1d1e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c6768115258f1d1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C6768115258F1D1E,
        GROUP_NAME,
        "count_rust_name_c6768115258f1d1e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c6768115258f1d1e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c6768115258f1d1e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c6768115258f1d1e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c6768115258f1d1e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c6768115258f1d1e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c6768115258f1d1e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c6768115258f1d1e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c6768115258f1d1e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c6768115258f1d1e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c6768115258f1d1e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c6768115258f1d1e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c6768115258f1d1e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c6768115258f1d1e)]
    fn reference_c6768115258f1d1e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c6768115258f1d1e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_64073b4506dcf4a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_64073B4506DCF4A7,
        GROUP_NAME,
        "count_python_target_64073b4506dcf4a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_64073b4506dcf4a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_64073b4506dcf4a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_64073b4506dcf4a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_64073b4506dcf4a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_64073b4506dcf4a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_64073b4506dcf4a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_64073b4506dcf4a7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_64073b4506dcf4a7)]
    #[bench::space_run(args = (8usize), setup = setup_native_64073b4506dcf4a7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_64073b4506dcf4a7)]
    #[bench::alternating(args = (10usize), setup = setup_native_64073b4506dcf4a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_64073b4506dcf4a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_64073b4506dcf4a7)]
    fn native_64073b4506dcf4a7(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_64073b4506dcf4a7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_64073b4506dcf4a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_64073B4506DCF4A7,
        GROUP_NAME,
        "count_rust_target_64073b4506dcf4a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_64073b4506dcf4a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_64073b4506dcf4a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_64073b4506dcf4a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_64073b4506dcf4a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_64073b4506dcf4a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_64073b4506dcf4a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_64073b4506dcf4a7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_64073b4506dcf4a7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_64073b4506dcf4a7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_64073b4506dcf4a7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_64073b4506dcf4a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_64073b4506dcf4a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_64073b4506dcf4a7)]
    fn rust_64073b4506dcf4a7(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_64073b4506dcf4a7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_64073b4506dcf4a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_64073B4506DCF4A7,
        GROUP_NAME,
        "count_rust_target_64073b4506dcf4a7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_64073b4506dcf4a7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_64073b4506dcf4a7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_64073b4506dcf4a7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_64073b4506dcf4a7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_64073b4506dcf4a7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_64073b4506dcf4a7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_64073b4506dcf4a7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_64073b4506dcf4a7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_64073b4506dcf4a7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_64073b4506dcf4a7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_64073b4506dcf4a7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_64073b4506dcf4a7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_64073b4506dcf4a7)]
    fn reference_64073b4506dcf4a7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_64073b4506dcf4a7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d906f139f13e3e66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D906F139F13E3E66,
        GROUP_NAME,
        "count_python_no_module_named_d906f139f13e3e66"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d906f139f13e3e66)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d906f139f13e3e66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d906f139f13e3e66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d906f139f13e3e66)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d906f139f13e3e66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d906f139f13e3e66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d906f139f13e3e66)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d906f139f13e3e66)]
    #[bench::space_run(args = (8usize), setup = setup_native_d906f139f13e3e66)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d906f139f13e3e66)]
    #[bench::alternating(args = (10usize), setup = setup_native_d906f139f13e3e66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d906f139f13e3e66)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d906f139f13e3e66)]
    fn native_d906f139f13e3e66(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d906f139f13e3e66"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d906f139f13e3e66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D906F139F13E3E66,
        GROUP_NAME,
        "count_rust_no_module_named_d906f139f13e3e66"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d906f139f13e3e66)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d906f139f13e3e66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d906f139f13e3e66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d906f139f13e3e66)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d906f139f13e3e66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d906f139f13e3e66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d906f139f13e3e66)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d906f139f13e3e66)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d906f139f13e3e66)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d906f139f13e3e66)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d906f139f13e3e66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d906f139f13e3e66)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d906f139f13e3e66)]
    fn rust_d906f139f13e3e66(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d906f139f13e3e66"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d906f139f13e3e66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D906F139F13E3E66,
        GROUP_NAME,
        "count_rust_no_module_named_d906f139f13e3e66"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d906f139f13e3e66)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d906f139f13e3e66)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d906f139f13e3e66)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d906f139f13e3e66)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d906f139f13e3e66)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d906f139f13e3e66)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d906f139f13e3e66)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d906f139f13e3e66)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d906f139f13e3e66)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d906f139f13e3e66)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d906f139f13e3e66)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d906f139f13e3e66)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d906f139f13e3e66)]
    fn reference_d906f139f13e3e66(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d906f139f13e3e66"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8eeb38df056ad8e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8EEB38DF056AD8E2,
        GROUP_NAME,
        "count_python_preprocessing_8eeb38df056ad8e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8eeb38df056ad8e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8eeb38df056ad8e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8eeb38df056ad8e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8eeb38df056ad8e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8eeb38df056ad8e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8eeb38df056ad8e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8eeb38df056ad8e2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8eeb38df056ad8e2)]
    #[bench::space_run(args = (8usize), setup = setup_native_8eeb38df056ad8e2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8eeb38df056ad8e2)]
    #[bench::alternating(args = (10usize), setup = setup_native_8eeb38df056ad8e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8eeb38df056ad8e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8eeb38df056ad8e2)]
    fn native_8eeb38df056ad8e2(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8eeb38df056ad8e2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8eeb38df056ad8e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8EEB38DF056AD8E2,
        GROUP_NAME,
        "count_rust_preprocessing_8eeb38df056ad8e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8eeb38df056ad8e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8eeb38df056ad8e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8eeb38df056ad8e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8eeb38df056ad8e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8eeb38df056ad8e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8eeb38df056ad8e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8eeb38df056ad8e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8eeb38df056ad8e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8eeb38df056ad8e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8eeb38df056ad8e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8eeb38df056ad8e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8eeb38df056ad8e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8eeb38df056ad8e2)]
    fn rust_8eeb38df056ad8e2(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8eeb38df056ad8e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8eeb38df056ad8e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8EEB38DF056AD8E2,
        GROUP_NAME,
        "count_rust_preprocessing_8eeb38df056ad8e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8eeb38df056ad8e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8eeb38df056ad8e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8eeb38df056ad8e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8eeb38df056ad8e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8eeb38df056ad8e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8eeb38df056ad8e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8eeb38df056ad8e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8eeb38df056ad8e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8eeb38df056ad8e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8eeb38df056ad8e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8eeb38df056ad8e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8eeb38df056ad8e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8eeb38df056ad8e2)]
    fn reference_8eeb38df056ad8e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8eeb38df056ad8e2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c5dfd7e73d36fd94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C5DFD7E73D36FD94,
        GROUP_NAME,
        "count_python_bytes_d_d_c5dfd7e73d36fd94"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c5dfd7e73d36fd94)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c5dfd7e73d36fd94)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c5dfd7e73d36fd94)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c5dfd7e73d36fd94)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c5dfd7e73d36fd94)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c5dfd7e73d36fd94)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c5dfd7e73d36fd94)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c5dfd7e73d36fd94)]
    #[bench::space_run(args = (8usize), setup = setup_native_c5dfd7e73d36fd94)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c5dfd7e73d36fd94)]
    #[bench::alternating(args = (10usize), setup = setup_native_c5dfd7e73d36fd94)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c5dfd7e73d36fd94)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c5dfd7e73d36fd94)]
    fn native_c5dfd7e73d36fd94(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c5dfd7e73d36fd94"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c5dfd7e73d36fd94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C5DFD7E73D36FD94,
        GROUP_NAME,
        "count_rust_bytes_d_d_c5dfd7e73d36fd94"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c5dfd7e73d36fd94)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c5dfd7e73d36fd94)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c5dfd7e73d36fd94)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c5dfd7e73d36fd94)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c5dfd7e73d36fd94)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c5dfd7e73d36fd94)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c5dfd7e73d36fd94)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c5dfd7e73d36fd94)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c5dfd7e73d36fd94)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c5dfd7e73d36fd94)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c5dfd7e73d36fd94)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c5dfd7e73d36fd94)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c5dfd7e73d36fd94)]
    fn rust_c5dfd7e73d36fd94(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c5dfd7e73d36fd94"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c5dfd7e73d36fd94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C5DFD7E73D36FD94,
        GROUP_NAME,
        "count_rust_bytes_d_d_c5dfd7e73d36fd94"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c5dfd7e73d36fd94)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c5dfd7e73d36fd94)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c5dfd7e73d36fd94)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c5dfd7e73d36fd94)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c5dfd7e73d36fd94)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c5dfd7e73d36fd94)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c5dfd7e73d36fd94)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c5dfd7e73d36fd94)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c5dfd7e73d36fd94)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c5dfd7e73d36fd94)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c5dfd7e73d36fd94)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c5dfd7e73d36fd94)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c5dfd7e73d36fd94)]
    fn reference_c5dfd7e73d36fd94(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c5dfd7e73d36fd94"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3480019ea5d83f63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3480019EA5D83F63,
        GROUP_NAME,
        "count_python_pattern_3480019ea5d83f63"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3480019ea5d83f63)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3480019ea5d83f63)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3480019ea5d83f63)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3480019ea5d83f63)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3480019ea5d83f63)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3480019ea5d83f63)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3480019ea5d83f63)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3480019ea5d83f63)]
    #[bench::space_run(args = (8usize), setup = setup_native_3480019ea5d83f63)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3480019ea5d83f63)]
    #[bench::alternating(args = (10usize), setup = setup_native_3480019ea5d83f63)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3480019ea5d83f63)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3480019ea5d83f63)]
    fn native_3480019ea5d83f63(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3480019ea5d83f63"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3480019ea5d83f63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3480019EA5D83F63,
        GROUP_NAME,
        "count_rust_pattern_3480019ea5d83f63"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3480019ea5d83f63)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3480019ea5d83f63)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3480019ea5d83f63)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3480019ea5d83f63)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3480019ea5d83f63)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3480019ea5d83f63)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3480019ea5d83f63)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3480019ea5d83f63)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3480019ea5d83f63)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3480019ea5d83f63)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3480019ea5d83f63)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3480019ea5d83f63)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3480019ea5d83f63)]
    fn rust_3480019ea5d83f63(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3480019ea5d83f63"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3480019ea5d83f63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3480019EA5D83F63,
        GROUP_NAME,
        "count_rust_pattern_3480019ea5d83f63"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3480019ea5d83f63)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3480019ea5d83f63)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3480019ea5d83f63)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3480019ea5d83f63)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3480019ea5d83f63)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3480019ea5d83f63)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3480019ea5d83f63)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3480019ea5d83f63)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3480019ea5d83f63)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3480019ea5d83f63)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3480019ea5d83f63)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3480019ea5d83f63)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3480019ea5d83f63)]
    fn reference_3480019ea5d83f63(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3480019ea5d83f63"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7cc99239c49d9e03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7CC99239C49D9E03,
        GROUP_NAME,
        "count_python_p_contents_7cc99239c49d9e03"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7cc99239c49d9e03)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7cc99239c49d9e03)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7cc99239c49d9e03)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7cc99239c49d9e03)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7cc99239c49d9e03)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7cc99239c49d9e03)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7cc99239c49d9e03)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7cc99239c49d9e03)]
    #[bench::space_run(args = (8usize), setup = setup_native_7cc99239c49d9e03)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7cc99239c49d9e03)]
    #[bench::alternating(args = (10usize), setup = setup_native_7cc99239c49d9e03)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7cc99239c49d9e03)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7cc99239c49d9e03)]
    fn native_7cc99239c49d9e03(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7cc99239c49d9e03"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7cc99239c49d9e03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7CC99239C49D9E03,
        GROUP_NAME,
        "count_rust_p_contents_7cc99239c49d9e03"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7cc99239c49d9e03)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7cc99239c49d9e03)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7cc99239c49d9e03)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7cc99239c49d9e03)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7cc99239c49d9e03)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7cc99239c49d9e03)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7cc99239c49d9e03)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7cc99239c49d9e03)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7cc99239c49d9e03)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7cc99239c49d9e03)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7cc99239c49d9e03)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7cc99239c49d9e03)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7cc99239c49d9e03)]
    fn rust_7cc99239c49d9e03(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7cc99239c49d9e03"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7cc99239c49d9e03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7CC99239C49D9E03,
        GROUP_NAME,
        "count_rust_p_contents_7cc99239c49d9e03"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7cc99239c49d9e03)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7cc99239c49d9e03)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7cc99239c49d9e03)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7cc99239c49d9e03)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7cc99239c49d9e03)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7cc99239c49d9e03)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7cc99239c49d9e03)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7cc99239c49d9e03)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7cc99239c49d9e03)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7cc99239c49d9e03)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7cc99239c49d9e03)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7cc99239c49d9e03)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7cc99239c49d9e03)]
    fn reference_7cc99239c49d9e03(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7cc99239c49d9e03"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_40231e52f64a9a83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_40231E52F64A9A83,
        GROUP_NAME,
        "count_rust_arn_aws_s3_object_40231e52f64a9a83"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_40231e52f64a9a83)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_40231e52f64a9a83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_40231e52f64a9a83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_40231e52f64a9a83)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_40231e52f64a9a83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_40231e52f64a9a83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_40231e52f64a9a83)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_40231e52f64a9a83)]
    #[bench::space_run(args = (8usize), setup = setup_rust_40231e52f64a9a83)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_40231e52f64a9a83)]
    #[bench::alternating(args = (10usize), setup = setup_rust_40231e52f64a9a83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_40231e52f64a9a83)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_40231e52f64a9a83)]
    fn rust_40231e52f64a9a83(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_40231e52f64a9a83"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_40231e52f64a9a83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_40231E52F64A9A83,
        GROUP_NAME,
        "count_rust_arn_aws_s3_object_40231e52f64a9a83"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_40231e52f64a9a83)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_40231e52f64a9a83)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_40231e52f64a9a83)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_40231e52f64a9a83)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_40231e52f64a9a83)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_40231e52f64a9a83)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_40231e52f64a9a83)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_40231e52f64a9a83)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_40231e52f64a9a83)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_40231e52f64a9a83)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_40231e52f64a9a83)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_40231e52f64a9a83)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_40231e52f64a9a83)]
    fn reference_40231e52f64a9a83(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_40231e52f64a9a83"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1d3bd995f4085673(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1D3BD995F4085673,
        GROUP_NAME,
        "count_python_start_generated_cython_impor_1d3bd995f4085673"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1d3bd995f4085673)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1d3bd995f4085673)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1d3bd995f4085673)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1d3bd995f4085673)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1d3bd995f4085673)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1d3bd995f4085673)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1d3bd995f4085673)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1d3bd995f4085673)]
    #[bench::space_run(args = (8usize), setup = setup_native_1d3bd995f4085673)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1d3bd995f4085673)]
    #[bench::alternating(args = (10usize), setup = setup_native_1d3bd995f4085673)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1d3bd995f4085673)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1d3bd995f4085673)]
    fn native_1d3bd995f4085673(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1d3bd995f4085673"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1d3bd995f4085673(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1D3BD995F4085673,
        GROUP_NAME,
        "count_rust_start_generated_cython_impor_1d3bd995f4085673"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1d3bd995f4085673)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1d3bd995f4085673)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1d3bd995f4085673)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1d3bd995f4085673)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1d3bd995f4085673)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1d3bd995f4085673)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1d3bd995f4085673)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1d3bd995f4085673)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1d3bd995f4085673)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1d3bd995f4085673)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1d3bd995f4085673)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1d3bd995f4085673)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1d3bd995f4085673)]
    fn rust_1d3bd995f4085673(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1d3bd995f4085673"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1d3bd995f4085673(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1D3BD995F4085673,
        GROUP_NAME,
        "count_rust_start_generated_cython_impor_1d3bd995f4085673"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1d3bd995f4085673)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1d3bd995f4085673)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1d3bd995f4085673)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1d3bd995f4085673)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1d3bd995f4085673)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1d3bd995f4085673)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1d3bd995f4085673)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1d3bd995f4085673)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1d3bd995f4085673)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1d3bd995f4085673)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1d3bd995f4085673)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1d3bd995f4085673)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1d3bd995f4085673)]
    fn reference_1d3bd995f4085673(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1d3bd995f4085673"
        );
        std::hint::black_box(result)
    }
    fn setup_native_44d84b1dbd245a9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_44D84B1DBD245A9B,
        GROUP_NAME,
        "count_python_or_b_s_44d84b1dbd245a9b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_44d84b1dbd245a9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_44d84b1dbd245a9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_44d84b1dbd245a9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_44d84b1dbd245a9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_44d84b1dbd245a9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_44d84b1dbd245a9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_44d84b1dbd245a9b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_44d84b1dbd245a9b)]
    #[bench::space_run(args = (8usize), setup = setup_native_44d84b1dbd245a9b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_44d84b1dbd245a9b)]
    #[bench::alternating(args = (10usize), setup = setup_native_44d84b1dbd245a9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_44d84b1dbd245a9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_44d84b1dbd245a9b)]
    fn native_44d84b1dbd245a9b(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_44d84b1dbd245a9b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_44d84b1dbd245a9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_44D84B1DBD245A9B,
        GROUP_NAME,
        "count_rust_or_b_s_44d84b1dbd245a9b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_44d84b1dbd245a9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_44d84b1dbd245a9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_44d84b1dbd245a9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_44d84b1dbd245a9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_44d84b1dbd245a9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_44d84b1dbd245a9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_44d84b1dbd245a9b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_44d84b1dbd245a9b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_44d84b1dbd245a9b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_44d84b1dbd245a9b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_44d84b1dbd245a9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_44d84b1dbd245a9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_44d84b1dbd245a9b)]
    fn rust_44d84b1dbd245a9b(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_44d84b1dbd245a9b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_44d84b1dbd245a9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_44D84B1DBD245A9B,
        GROUP_NAME,
        "count_rust_or_b_s_44d84b1dbd245a9b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_44d84b1dbd245a9b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_44d84b1dbd245a9b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_44d84b1dbd245a9b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_44d84b1dbd245a9b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_44d84b1dbd245a9b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_44d84b1dbd245a9b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_44d84b1dbd245a9b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_44d84b1dbd245a9b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_44d84b1dbd245a9b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_44d84b1dbd245a9b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_44d84b1dbd245a9b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_44d84b1dbd245a9b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_44d84b1dbd245a9b)]
    fn reference_44d84b1dbd245a9b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_44d84b1dbd245a9b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7e4595072ccd52bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7E4595072CCD52BD,
        GROUP_NAME,
        "count_python_and_b_s_7e4595072ccd52bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7e4595072ccd52bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7e4595072ccd52bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7e4595072ccd52bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7e4595072ccd52bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7e4595072ccd52bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7e4595072ccd52bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7e4595072ccd52bd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7e4595072ccd52bd)]
    #[bench::space_run(args = (8usize), setup = setup_native_7e4595072ccd52bd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7e4595072ccd52bd)]
    #[bench::alternating(args = (10usize), setup = setup_native_7e4595072ccd52bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7e4595072ccd52bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7e4595072ccd52bd)]
    fn native_7e4595072ccd52bd(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7e4595072ccd52bd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7e4595072ccd52bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7E4595072CCD52BD,
        GROUP_NAME,
        "count_rust_and_b_s_7e4595072ccd52bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7e4595072ccd52bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7e4595072ccd52bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7e4595072ccd52bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7e4595072ccd52bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7e4595072ccd52bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7e4595072ccd52bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7e4595072ccd52bd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7e4595072ccd52bd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7e4595072ccd52bd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7e4595072ccd52bd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7e4595072ccd52bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7e4595072ccd52bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7e4595072ccd52bd)]
    fn rust_7e4595072ccd52bd(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7e4595072ccd52bd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7e4595072ccd52bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7E4595072CCD52BD,
        GROUP_NAME,
        "count_rust_and_b_s_7e4595072ccd52bd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7e4595072ccd52bd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7e4595072ccd52bd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7e4595072ccd52bd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7e4595072ccd52bd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7e4595072ccd52bd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7e4595072ccd52bd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7e4595072ccd52bd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7e4595072ccd52bd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7e4595072ccd52bd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7e4595072ccd52bd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7e4595072ccd52bd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7e4595072ccd52bd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7e4595072ccd52bd)]
    fn reference_7e4595072ccd52bd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7e4595072ccd52bd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df116e8757c4da5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DF116E8757C4DA5E,
        GROUP_NAME,
        "count_rust_version_df116e8757c4da5e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_df116e8757c4da5e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df116e8757c4da5e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df116e8757c4da5e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df116e8757c4da5e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df116e8757c4da5e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df116e8757c4da5e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df116e8757c4da5e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df116e8757c4da5e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df116e8757c4da5e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df116e8757c4da5e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df116e8757c4da5e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df116e8757c4da5e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df116e8757c4da5e)]
    fn rust_df116e8757c4da5e(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df116e8757c4da5e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df116e8757c4da5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF116E8757C4DA5E,
        GROUP_NAME,
        "count_rust_version_df116e8757c4da5e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df116e8757c4da5e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df116e8757c4da5e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df116e8757c4da5e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df116e8757c4da5e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df116e8757c4da5e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df116e8757c4da5e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df116e8757c4da5e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df116e8757c4da5e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df116e8757c4da5e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df116e8757c4da5e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df116e8757c4da5e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df116e8757c4da5e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df116e8757c4da5e)]
    fn reference_df116e8757c4da5e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df116e8757c4da5e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6b8f00623e0fa352(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6B8F00623E0FA352,
        GROUP_NAME,
        "count_python_flake8_s_noqa_6b8f00623e0fa352"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6b8f00623e0fa352)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6b8f00623e0fa352)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6b8f00623e0fa352)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6b8f00623e0fa352)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6b8f00623e0fa352)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6b8f00623e0fa352)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6b8f00623e0fa352)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6b8f00623e0fa352)]
    #[bench::space_run(args = (8usize), setup = setup_native_6b8f00623e0fa352)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6b8f00623e0fa352)]
    #[bench::alternating(args = (10usize), setup = setup_native_6b8f00623e0fa352)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6b8f00623e0fa352)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6b8f00623e0fa352)]
    fn native_6b8f00623e0fa352(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6b8f00623e0fa352"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6b8f00623e0fa352(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6B8F00623E0FA352,
        GROUP_NAME,
        "count_rust_flake8_s_noqa_6b8f00623e0fa352"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6b8f00623e0fa352)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6b8f00623e0fa352)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6b8f00623e0fa352)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6b8f00623e0fa352)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6b8f00623e0fa352)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6b8f00623e0fa352)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6b8f00623e0fa352)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6b8f00623e0fa352)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6b8f00623e0fa352)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6b8f00623e0fa352)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6b8f00623e0fa352)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6b8f00623e0fa352)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6b8f00623e0fa352)]
    fn rust_6b8f00623e0fa352(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6b8f00623e0fa352"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6b8f00623e0fa352(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6B8F00623E0FA352,
        GROUP_NAME,
        "count_rust_flake8_s_noqa_6b8f00623e0fa352"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6b8f00623e0fa352)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6b8f00623e0fa352)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6b8f00623e0fa352)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6b8f00623e0fa352)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6b8f00623e0fa352)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6b8f00623e0fa352)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6b8f00623e0fa352)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6b8f00623e0fa352)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6b8f00623e0fa352)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6b8f00623e0fa352)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6b8f00623e0fa352)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6b8f00623e0fa352)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6b8f00623e0fa352)]
    fn reference_6b8f00623e0fa352(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6b8f00623e0fa352"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6f94e9cf6f3a554b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6F94E9CF6F3A554B,
        GROUP_NAME,
        "count_rust_pydantic_core_tests_6f94e9cf6f3a554b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6f94e9cf6f3a554b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6f94e9cf6f3a554b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6f94e9cf6f3a554b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6f94e9cf6f3a554b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6f94e9cf6f3a554b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6f94e9cf6f3a554b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6f94e9cf6f3a554b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6f94e9cf6f3a554b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6f94e9cf6f3a554b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6f94e9cf6f3a554b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6f94e9cf6f3a554b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6f94e9cf6f3a554b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6f94e9cf6f3a554b)]
    fn rust_6f94e9cf6f3a554b(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6f94e9cf6f3a554b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6f94e9cf6f3a554b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6F94E9CF6F3A554B,
        GROUP_NAME,
        "count_rust_pydantic_core_tests_6f94e9cf6f3a554b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6f94e9cf6f3a554b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6f94e9cf6f3a554b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6f94e9cf6f3a554b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6f94e9cf6f3a554b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6f94e9cf6f3a554b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6f94e9cf6f3a554b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6f94e9cf6f3a554b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6f94e9cf6f3a554b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6f94e9cf6f3a554b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6f94e9cf6f3a554b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6f94e9cf6f3a554b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6f94e9cf6f3a554b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6f94e9cf6f3a554b)]
    fn reference_6f94e9cf6f3a554b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6f94e9cf6f3a554b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2443beddc30ccf61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2443BEDDC30CCF61,
        GROUP_NAME,
        "count_python_s_s_2443beddc30ccf61"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2443beddc30ccf61)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2443beddc30ccf61)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2443beddc30ccf61)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2443beddc30ccf61)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2443beddc30ccf61)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2443beddc30ccf61)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2443beddc30ccf61)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2443beddc30ccf61)]
    #[bench::space_run(args = (8usize), setup = setup_native_2443beddc30ccf61)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2443beddc30ccf61)]
    #[bench::alternating(args = (10usize), setup = setup_native_2443beddc30ccf61)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2443beddc30ccf61)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2443beddc30ccf61)]
    fn native_2443beddc30ccf61(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2443beddc30ccf61"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2443beddc30ccf61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2443BEDDC30CCF61, GROUP_NAME, "count_rust_s_s_2443beddc30ccf61")]
    #[bench::empty(args = (0usize), setup = setup_rust_2443beddc30ccf61)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2443beddc30ccf61)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2443beddc30ccf61)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2443beddc30ccf61)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2443beddc30ccf61)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2443beddc30ccf61)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2443beddc30ccf61)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2443beddc30ccf61)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2443beddc30ccf61)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2443beddc30ccf61)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2443beddc30ccf61)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2443beddc30ccf61)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2443beddc30ccf61)]
    fn rust_2443beddc30ccf61(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2443beddc30ccf61"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2443beddc30ccf61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2443BEDDC30CCF61,
        GROUP_NAME,
        "count_rust_s_s_2443beddc30ccf61"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2443beddc30ccf61)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2443beddc30ccf61)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2443beddc30ccf61)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2443beddc30ccf61)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2443beddc30ccf61)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2443beddc30ccf61)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2443beddc30ccf61)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2443beddc30ccf61)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2443beddc30ccf61)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2443beddc30ccf61)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2443beddc30ccf61)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2443beddc30ccf61)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2443beddc30ccf61)]
    fn reference_2443beddc30ccf61(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2443beddc30ccf61"
        );
        std::hint::black_box(result)
    }
    fn setup_native_333ecea31b960fde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_333ECEA31B960FDE,
        GROUP_NAME,
        "count_python_s_s_333ecea31b960fde"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_333ecea31b960fde)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_333ecea31b960fde)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_333ecea31b960fde)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_333ecea31b960fde)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_333ecea31b960fde)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_333ecea31b960fde)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_333ecea31b960fde)]
    #[bench::zero_run(args = (7usize), setup = setup_native_333ecea31b960fde)]
    #[bench::space_run(args = (8usize), setup = setup_native_333ecea31b960fde)]
    #[bench::newline_run(args = (9usize), setup = setup_native_333ecea31b960fde)]
    #[bench::alternating(args = (10usize), setup = setup_native_333ecea31b960fde)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_333ecea31b960fde)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_333ecea31b960fde)]
    fn native_333ecea31b960fde(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_333ecea31b960fde"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_333ecea31b960fde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_333ECEA31B960FDE, GROUP_NAME, "count_rust_s_s_333ecea31b960fde")]
    #[bench::empty(args = (0usize), setup = setup_rust_333ecea31b960fde)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_333ecea31b960fde)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_333ecea31b960fde)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_333ecea31b960fde)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_333ecea31b960fde)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_333ecea31b960fde)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_333ecea31b960fde)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_333ecea31b960fde)]
    #[bench::space_run(args = (8usize), setup = setup_rust_333ecea31b960fde)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_333ecea31b960fde)]
    #[bench::alternating(args = (10usize), setup = setup_rust_333ecea31b960fde)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_333ecea31b960fde)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_333ecea31b960fde)]
    fn rust_333ecea31b960fde(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_333ecea31b960fde"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_333ecea31b960fde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_333ECEA31B960FDE,
        GROUP_NAME,
        "count_rust_s_s_333ecea31b960fde"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_333ecea31b960fde)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_333ecea31b960fde)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_333ecea31b960fde)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_333ecea31b960fde)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_333ecea31b960fde)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_333ecea31b960fde)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_333ecea31b960fde)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_333ecea31b960fde)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_333ecea31b960fde)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_333ecea31b960fde)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_333ecea31b960fde)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_333ecea31b960fde)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_333ecea31b960fde)]
    fn reference_333ecea31b960fde(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_333ecea31b960fde"
        );
        std::hint::black_box(result)
    }
    fn setup_native_029eea1a79ed8bd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_029EEA1A79ED8BD0,
        GROUP_NAME,
        "count_python_define_s_w_s_029eea1a79ed8bd0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_029eea1a79ed8bd0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_029eea1a79ed8bd0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_029eea1a79ed8bd0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_029eea1a79ed8bd0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_029eea1a79ed8bd0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_029eea1a79ed8bd0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_029eea1a79ed8bd0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_029eea1a79ed8bd0)]
    #[bench::space_run(args = (8usize), setup = setup_native_029eea1a79ed8bd0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_029eea1a79ed8bd0)]
    #[bench::alternating(args = (10usize), setup = setup_native_029eea1a79ed8bd0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_029eea1a79ed8bd0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_029eea1a79ed8bd0)]
    fn native_029eea1a79ed8bd0(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_029eea1a79ed8bd0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_029eea1a79ed8bd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_029EEA1A79ED8BD0,
        GROUP_NAME,
        "count_rust_define_s_w_s_029eea1a79ed8bd0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_029eea1a79ed8bd0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_029eea1a79ed8bd0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_029eea1a79ed8bd0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_029eea1a79ed8bd0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_029eea1a79ed8bd0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_029eea1a79ed8bd0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_029eea1a79ed8bd0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_029eea1a79ed8bd0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_029eea1a79ed8bd0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_029eea1a79ed8bd0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_029eea1a79ed8bd0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_029eea1a79ed8bd0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_029eea1a79ed8bd0)]
    fn rust_029eea1a79ed8bd0(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_029eea1a79ed8bd0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_029eea1a79ed8bd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_029EEA1A79ED8BD0,
        GROUP_NAME,
        "count_rust_define_s_w_s_029eea1a79ed8bd0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_029eea1a79ed8bd0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_029eea1a79ed8bd0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_029eea1a79ed8bd0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_029eea1a79ed8bd0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_029eea1a79ed8bd0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_029eea1a79ed8bd0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_029eea1a79ed8bd0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_029eea1a79ed8bd0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_029eea1a79ed8bd0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_029eea1a79ed8bd0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_029eea1a79ed8bd0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_029eea1a79ed8bd0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_029eea1a79ed8bd0)]
    fn reference_029eea1a79ed8bd0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_029eea1a79ed8bd0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2593bcc306c6bc7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2593BCC306C6BC7B,
        GROUP_NAME,
        "count_python_migrate_s_s_s_2593bcc306c6bc7b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2593bcc306c6bc7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2593bcc306c6bc7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2593bcc306c6bc7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2593bcc306c6bc7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2593bcc306c6bc7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2593bcc306c6bc7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2593bcc306c6bc7b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2593bcc306c6bc7b)]
    #[bench::space_run(args = (8usize), setup = setup_native_2593bcc306c6bc7b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2593bcc306c6bc7b)]
    #[bench::alternating(args = (10usize), setup = setup_native_2593bcc306c6bc7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2593bcc306c6bc7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2593bcc306c6bc7b)]
    fn native_2593bcc306c6bc7b(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2593bcc306c6bc7b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2593bcc306c6bc7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2593BCC306C6BC7B,
        GROUP_NAME,
        "count_rust_migrate_s_s_s_2593bcc306c6bc7b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2593bcc306c6bc7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2593bcc306c6bc7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2593bcc306c6bc7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2593bcc306c6bc7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2593bcc306c6bc7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2593bcc306c6bc7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2593bcc306c6bc7b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2593bcc306c6bc7b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2593bcc306c6bc7b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2593bcc306c6bc7b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2593bcc306c6bc7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2593bcc306c6bc7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2593bcc306c6bc7b)]
    fn rust_2593bcc306c6bc7b(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2593bcc306c6bc7b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2593bcc306c6bc7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2593BCC306C6BC7B,
        GROUP_NAME,
        "count_rust_migrate_s_s_s_2593bcc306c6bc7b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2593bcc306c6bc7b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2593bcc306c6bc7b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2593bcc306c6bc7b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2593bcc306c6bc7b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2593bcc306c6bc7b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2593bcc306c6bc7b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2593bcc306c6bc7b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2593bcc306c6bc7b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2593bcc306c6bc7b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2593bcc306c6bc7b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2593bcc306c6bc7b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2593bcc306c6bc7b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2593bcc306c6bc7b)]
    fn reference_2593bcc306c6bc7b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2593bcc306c6bc7b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c48e78e77805d8a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C48E78E77805D8A1,
        GROUP_NAME,
        "count_python_menu_s_d_s_c48e78e77805d8a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c48e78e77805d8a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c48e78e77805d8a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c48e78e77805d8a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c48e78e77805d8a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c48e78e77805d8a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c48e78e77805d8a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c48e78e77805d8a1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c48e78e77805d8a1)]
    #[bench::space_run(args = (8usize), setup = setup_native_c48e78e77805d8a1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c48e78e77805d8a1)]
    #[bench::alternating(args = (10usize), setup = setup_native_c48e78e77805d8a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c48e78e77805d8a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c48e78e77805d8a1)]
    fn native_c48e78e77805d8a1(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c48e78e77805d8a1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c48e78e77805d8a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C48E78E77805D8A1,
        GROUP_NAME,
        "count_rust_menu_s_d_s_c48e78e77805d8a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c48e78e77805d8a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c48e78e77805d8a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c48e78e77805d8a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c48e78e77805d8a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c48e78e77805d8a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c48e78e77805d8a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c48e78e77805d8a1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c48e78e77805d8a1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c48e78e77805d8a1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c48e78e77805d8a1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c48e78e77805d8a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c48e78e77805d8a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c48e78e77805d8a1)]
    fn rust_c48e78e77805d8a1(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c48e78e77805d8a1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c48e78e77805d8a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C48E78E77805D8A1,
        GROUP_NAME,
        "count_rust_menu_s_d_s_c48e78e77805d8a1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c48e78e77805d8a1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c48e78e77805d8a1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c48e78e77805d8a1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c48e78e77805d8a1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c48e78e77805d8a1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c48e78e77805d8a1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c48e78e77805d8a1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c48e78e77805d8a1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c48e78e77805d8a1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c48e78e77805d8a1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c48e78e77805d8a1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c48e78e77805d8a1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c48e78e77805d8a1)]
    fn reference_c48e78e77805d8a1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c48e78e77805d8a1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e56e1ff2d7a6da9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E56E1FF2D7A6DA9A,
        GROUP_NAME,
        "count_python_aisle_s_d_s_e56e1ff2d7a6da9a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e56e1ff2d7a6da9a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e56e1ff2d7a6da9a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e56e1ff2d7a6da9a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e56e1ff2d7a6da9a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e56e1ff2d7a6da9a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e56e1ff2d7a6da9a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e56e1ff2d7a6da9a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e56e1ff2d7a6da9a)]
    #[bench::space_run(args = (8usize), setup = setup_native_e56e1ff2d7a6da9a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e56e1ff2d7a6da9a)]
    #[bench::alternating(args = (10usize), setup = setup_native_e56e1ff2d7a6da9a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e56e1ff2d7a6da9a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e56e1ff2d7a6da9a)]
    fn native_e56e1ff2d7a6da9a(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e56e1ff2d7a6da9a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e56e1ff2d7a6da9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E56E1FF2D7A6DA9A,
        GROUP_NAME,
        "count_rust_aisle_s_d_s_e56e1ff2d7a6da9a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e56e1ff2d7a6da9a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e56e1ff2d7a6da9a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e56e1ff2d7a6da9a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e56e1ff2d7a6da9a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e56e1ff2d7a6da9a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e56e1ff2d7a6da9a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e56e1ff2d7a6da9a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e56e1ff2d7a6da9a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e56e1ff2d7a6da9a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e56e1ff2d7a6da9a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e56e1ff2d7a6da9a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e56e1ff2d7a6da9a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e56e1ff2d7a6da9a)]
    fn rust_e56e1ff2d7a6da9a(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e56e1ff2d7a6da9a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e56e1ff2d7a6da9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E56E1FF2D7A6DA9A,
        GROUP_NAME,
        "count_rust_aisle_s_d_s_e56e1ff2d7a6da9a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e56e1ff2d7a6da9a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e56e1ff2d7a6da9a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e56e1ff2d7a6da9a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e56e1ff2d7a6da9a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e56e1ff2d7a6da9a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e56e1ff2d7a6da9a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e56e1ff2d7a6da9a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e56e1ff2d7a6da9a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e56e1ff2d7a6da9a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e56e1ff2d7a6da9a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e56e1ff2d7a6da9a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e56e1ff2d7a6da9a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e56e1ff2d7a6da9a)]
    fn reference_e56e1ff2d7a6da9a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e56e1ff2d7a6da9a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_15a0c952905de8ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_15A0C952905DE8EC,
        GROUP_NAME,
        "count_python_o_d_3_15a0c952905de8ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_15a0c952905de8ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_15a0c952905de8ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_15a0c952905de8ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_15a0c952905de8ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_15a0c952905de8ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_15a0c952905de8ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_15a0c952905de8ec)]
    #[bench::zero_run(args = (7usize), setup = setup_native_15a0c952905de8ec)]
    #[bench::space_run(args = (8usize), setup = setup_native_15a0c952905de8ec)]
    #[bench::newline_run(args = (9usize), setup = setup_native_15a0c952905de8ec)]
    #[bench::alternating(args = (10usize), setup = setup_native_15a0c952905de8ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_15a0c952905de8ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_15a0c952905de8ec)]
    fn native_15a0c952905de8ec(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_15a0c952905de8ec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_15a0c952905de8ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_15A0C952905DE8EC, GROUP_NAME, "count_rust_o_d_3_15a0c952905de8ec")]
    #[bench::empty(args = (0usize), setup = setup_rust_15a0c952905de8ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_15a0c952905de8ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_15a0c952905de8ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_15a0c952905de8ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_15a0c952905de8ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_15a0c952905de8ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_15a0c952905de8ec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_15a0c952905de8ec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_15a0c952905de8ec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_15a0c952905de8ec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_15a0c952905de8ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_15a0c952905de8ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_15a0c952905de8ec)]
    fn rust_15a0c952905de8ec(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_15a0c952905de8ec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_15a0c952905de8ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_15A0C952905DE8EC,
        GROUP_NAME,
        "count_rust_o_d_3_15a0c952905de8ec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_15a0c952905de8ec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_15a0c952905de8ec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_15a0c952905de8ec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_15a0c952905de8ec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_15a0c952905de8ec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_15a0c952905de8ec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_15a0c952905de8ec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_15a0c952905de8ec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_15a0c952905de8ec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_15a0c952905de8ec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_15a0c952905de8ec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_15a0c952905de8ec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_15a0c952905de8ec)]
    fn reference_15a0c952905de8ec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_15a0c952905de8ec"
        );
        std::hint::black_box(result)
    }
    fn setup_native_63b0e05dd3ae8545(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_63B0E05DD3AE8545,
        GROUP_NAME,
        "count_python_level_d_63b0e05dd3ae8545"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_63b0e05dd3ae8545)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_63b0e05dd3ae8545)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_63b0e05dd3ae8545)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_63b0e05dd3ae8545)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_63b0e05dd3ae8545)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_63b0e05dd3ae8545)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_63b0e05dd3ae8545)]
    #[bench::zero_run(args = (7usize), setup = setup_native_63b0e05dd3ae8545)]
    #[bench::space_run(args = (8usize), setup = setup_native_63b0e05dd3ae8545)]
    #[bench::newline_run(args = (9usize), setup = setup_native_63b0e05dd3ae8545)]
    #[bench::alternating(args = (10usize), setup = setup_native_63b0e05dd3ae8545)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_63b0e05dd3ae8545)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_63b0e05dd3ae8545)]
    fn native_63b0e05dd3ae8545(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_63b0e05dd3ae8545"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_63b0e05dd3ae8545(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_63B0E05DD3AE8545,
        GROUP_NAME,
        "count_rust_level_d_63b0e05dd3ae8545"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_63b0e05dd3ae8545)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_63b0e05dd3ae8545)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_63b0e05dd3ae8545)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_63b0e05dd3ae8545)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_63b0e05dd3ae8545)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_63b0e05dd3ae8545)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_63b0e05dd3ae8545)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_63b0e05dd3ae8545)]
    #[bench::space_run(args = (8usize), setup = setup_rust_63b0e05dd3ae8545)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_63b0e05dd3ae8545)]
    #[bench::alternating(args = (10usize), setup = setup_rust_63b0e05dd3ae8545)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_63b0e05dd3ae8545)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_63b0e05dd3ae8545)]
    fn rust_63b0e05dd3ae8545(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_63b0e05dd3ae8545"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_63b0e05dd3ae8545(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_63B0E05DD3AE8545,
        GROUP_NAME,
        "count_rust_level_d_63b0e05dd3ae8545"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_63b0e05dd3ae8545)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_63b0e05dd3ae8545)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_63b0e05dd3ae8545)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_63b0e05dd3ae8545)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_63b0e05dd3ae8545)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_63b0e05dd3ae8545)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_63b0e05dd3ae8545)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_63b0e05dd3ae8545)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_63b0e05dd3ae8545)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_63b0e05dd3ae8545)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_63b0e05dd3ae8545)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_63b0e05dd3ae8545)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_63b0e05dd3ae8545)]
    fn reference_63b0e05dd3ae8545(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_63b0e05dd3ae8545"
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
                criterion::BenchmarkId::new(NATIVE_569940A8BD40FD12.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_569940a8bd40fd12(regime);
                    bencher.iter(|| native_569940a8bd40fd12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_569940A8BD40FD12.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_569940a8bd40fd12(regime);
                    bencher.iter(|| rust_569940a8bd40fd12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_569940A8BD40FD12.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_569940a8bd40fd12(regime);
                    bencher.iter(|| reference_569940a8bd40fd12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CBD53F42836204DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cbd53f42836204de(regime);
                    bencher.iter(|| native_cbd53f42836204de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CBD53F42836204DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cbd53f42836204de(regime);
                    bencher.iter(|| rust_cbd53f42836204de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CBD53F42836204DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cbd53f42836204de(regime);
                    bencher.iter(|| reference_cbd53f42836204de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B41BDE729CD4CA6E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b41bde729cd4ca6e(regime);
                    bencher.iter(|| native_b41bde729cd4ca6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B41BDE729CD4CA6E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b41bde729cd4ca6e(regime);
                    bencher.iter(|| rust_b41bde729cd4ca6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B41BDE729CD4CA6E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b41bde729cd4ca6e(regime);
                    bencher.iter(|| reference_b41bde729cd4ca6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CF59C642FA3A937B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cf59c642fa3a937b(regime);
                    bencher.iter(|| native_cf59c642fa3a937b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF59C642FA3A937B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf59c642fa3a937b(regime);
                    bencher.iter(|| rust_cf59c642fa3a937b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF59C642FA3A937B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf59c642fa3a937b(regime);
                    bencher.iter(|| reference_cf59c642fa3a937b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B42B6DEC7DF893AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b42b6dec7df893ad(regime);
                    bencher.iter(|| native_b42b6dec7df893ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B42B6DEC7DF893AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b42b6dec7df893ad(regime);
                    bencher.iter(|| rust_b42b6dec7df893ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B42B6DEC7DF893AD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b42b6dec7df893ad(regime);
                    bencher.iter(|| reference_b42b6dec7df893ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C879CE89369EB4D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c879ce89369eb4d1(regime);
                    bencher.iter(|| native_c879ce89369eb4d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C879CE89369EB4D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c879ce89369eb4d1(regime);
                    bencher.iter(|| rust_c879ce89369eb4d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C879CE89369EB4D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c879ce89369eb4d1(regime);
                    bencher.iter(|| reference_c879ce89369eb4d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_62D84B015294F82A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_62d84b015294f82a(regime);
                    bencher.iter(|| native_62d84b015294f82a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_62D84B015294F82A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_62d84b015294f82a(regime);
                    bencher.iter(|| rust_62d84b015294f82a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_62D84B015294F82A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_62d84b015294f82a(regime);
                    bencher.iter(|| reference_62d84b015294f82a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F72E19659B56A64C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f72e19659b56a64c(regime);
                    bencher.iter(|| native_f72e19659b56a64c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F72E19659B56A64C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f72e19659b56a64c(regime);
                    bencher.iter(|| rust_f72e19659b56a64c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F72E19659B56A64C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f72e19659b56a64c(regime);
                    bencher.iter(|| reference_f72e19659b56a64c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E785EFC1C8984454.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e785efc1c8984454(regime);
                    bencher.iter(|| rust_e785efc1c8984454(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E785EFC1C8984454.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e785efc1c8984454(regime);
                    bencher.iter(|| reference_e785efc1c8984454(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3A99D82C8DFF90D0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3a99d82c8dff90d0(regime);
                    bencher.iter(|| native_3a99d82c8dff90d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3A99D82C8DFF90D0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3a99d82c8dff90d0(regime);
                    bencher.iter(|| rust_3a99d82c8dff90d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3A99D82C8DFF90D0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3a99d82c8dff90d0(regime);
                    bencher.iter(|| reference_3a99d82c8dff90d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C6768115258F1D1E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c6768115258f1d1e(regime);
                    bencher.iter(|| native_c6768115258f1d1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C6768115258F1D1E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c6768115258f1d1e(regime);
                    bencher.iter(|| rust_c6768115258f1d1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C6768115258F1D1E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c6768115258f1d1e(regime);
                    bencher.iter(|| reference_c6768115258f1d1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_64073B4506DCF4A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_64073b4506dcf4a7(regime);
                    bencher.iter(|| native_64073b4506dcf4a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_64073B4506DCF4A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_64073b4506dcf4a7(regime);
                    bencher.iter(|| rust_64073b4506dcf4a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_64073B4506DCF4A7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_64073b4506dcf4a7(regime);
                    bencher.iter(|| reference_64073b4506dcf4a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D906F139F13E3E66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d906f139f13e3e66(regime);
                    bencher.iter(|| native_d906f139f13e3e66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D906F139F13E3E66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d906f139f13e3e66(regime);
                    bencher.iter(|| rust_d906f139f13e3e66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D906F139F13E3E66.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d906f139f13e3e66(regime);
                    bencher.iter(|| reference_d906f139f13e3e66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8EEB38DF056AD8E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8eeb38df056ad8e2(regime);
                    bencher.iter(|| native_8eeb38df056ad8e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8EEB38DF056AD8E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8eeb38df056ad8e2(regime);
                    bencher.iter(|| rust_8eeb38df056ad8e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8EEB38DF056AD8E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8eeb38df056ad8e2(regime);
                    bencher.iter(|| reference_8eeb38df056ad8e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C5DFD7E73D36FD94.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c5dfd7e73d36fd94(regime);
                    bencher.iter(|| native_c5dfd7e73d36fd94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C5DFD7E73D36FD94.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c5dfd7e73d36fd94(regime);
                    bencher.iter(|| rust_c5dfd7e73d36fd94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C5DFD7E73D36FD94.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c5dfd7e73d36fd94(regime);
                    bencher.iter(|| reference_c5dfd7e73d36fd94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3480019EA5D83F63.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3480019ea5d83f63(regime);
                    bencher.iter(|| native_3480019ea5d83f63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3480019EA5D83F63.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3480019ea5d83f63(regime);
                    bencher.iter(|| rust_3480019ea5d83f63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3480019EA5D83F63.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3480019ea5d83f63(regime);
                    bencher.iter(|| reference_3480019ea5d83f63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7CC99239C49D9E03.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7cc99239c49d9e03(regime);
                    bencher.iter(|| native_7cc99239c49d9e03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7CC99239C49D9E03.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7cc99239c49d9e03(regime);
                    bencher.iter(|| rust_7cc99239c49d9e03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7CC99239C49D9E03.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7cc99239c49d9e03(regime);
                    bencher.iter(|| reference_7cc99239c49d9e03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_40231E52F64A9A83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_40231e52f64a9a83(regime);
                    bencher.iter(|| rust_40231e52f64a9a83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_40231E52F64A9A83.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_40231e52f64a9a83(regime);
                    bencher.iter(|| reference_40231e52f64a9a83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1D3BD995F4085673.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1d3bd995f4085673(regime);
                    bencher.iter(|| native_1d3bd995f4085673(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1D3BD995F4085673.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1d3bd995f4085673(regime);
                    bencher.iter(|| rust_1d3bd995f4085673(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1D3BD995F4085673.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1d3bd995f4085673(regime);
                    bencher.iter(|| reference_1d3bd995f4085673(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_44D84B1DBD245A9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_44d84b1dbd245a9b(regime);
                    bencher.iter(|| native_44d84b1dbd245a9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_44D84B1DBD245A9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_44d84b1dbd245a9b(regime);
                    bencher.iter(|| rust_44d84b1dbd245a9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_44D84B1DBD245A9B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_44d84b1dbd245a9b(regime);
                    bencher.iter(|| reference_44d84b1dbd245a9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7E4595072CCD52BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7e4595072ccd52bd(regime);
                    bencher.iter(|| native_7e4595072ccd52bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7E4595072CCD52BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7e4595072ccd52bd(regime);
                    bencher.iter(|| rust_7e4595072ccd52bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7E4595072CCD52BD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7e4595072ccd52bd(regime);
                    bencher.iter(|| reference_7e4595072ccd52bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF116E8757C4DA5E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df116e8757c4da5e(regime);
                    bencher.iter(|| rust_df116e8757c4da5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF116E8757C4DA5E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df116e8757c4da5e(regime);
                    bencher.iter(|| reference_df116e8757c4da5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6B8F00623E0FA352.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6b8f00623e0fa352(regime);
                    bencher.iter(|| native_6b8f00623e0fa352(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6B8F00623E0FA352.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6b8f00623e0fa352(regime);
                    bencher.iter(|| rust_6b8f00623e0fa352(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6B8F00623E0FA352.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6b8f00623e0fa352(regime);
                    bencher.iter(|| reference_6b8f00623e0fa352(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6F94E9CF6F3A554B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6f94e9cf6f3a554b(regime);
                    bencher.iter(|| rust_6f94e9cf6f3a554b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6F94E9CF6F3A554B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6f94e9cf6f3a554b(regime);
                    bencher.iter(|| reference_6f94e9cf6f3a554b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2443BEDDC30CCF61.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2443beddc30ccf61(regime);
                    bencher.iter(|| native_2443beddc30ccf61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2443BEDDC30CCF61.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2443beddc30ccf61(regime);
                    bencher.iter(|| rust_2443beddc30ccf61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2443BEDDC30CCF61.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2443beddc30ccf61(regime);
                    bencher.iter(|| reference_2443beddc30ccf61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_333ECEA31B960FDE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_333ecea31b960fde(regime);
                    bencher.iter(|| native_333ecea31b960fde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_333ECEA31B960FDE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_333ecea31b960fde(regime);
                    bencher.iter(|| rust_333ecea31b960fde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_333ECEA31B960FDE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_333ecea31b960fde(regime);
                    bencher.iter(|| reference_333ecea31b960fde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_029EEA1A79ED8BD0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_029eea1a79ed8bd0(regime);
                    bencher.iter(|| native_029eea1a79ed8bd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_029EEA1A79ED8BD0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_029eea1a79ed8bd0(regime);
                    bencher.iter(|| rust_029eea1a79ed8bd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_029EEA1A79ED8BD0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_029eea1a79ed8bd0(regime);
                    bencher.iter(|| reference_029eea1a79ed8bd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2593BCC306C6BC7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2593bcc306c6bc7b(regime);
                    bencher.iter(|| native_2593bcc306c6bc7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2593BCC306C6BC7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2593bcc306c6bc7b(regime);
                    bencher.iter(|| rust_2593bcc306c6bc7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2593BCC306C6BC7B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2593bcc306c6bc7b(regime);
                    bencher.iter(|| reference_2593bcc306c6bc7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C48E78E77805D8A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c48e78e77805d8a1(regime);
                    bencher.iter(|| native_c48e78e77805d8a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C48E78E77805D8A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c48e78e77805d8a1(regime);
                    bencher.iter(|| rust_c48e78e77805d8a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C48E78E77805D8A1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c48e78e77805d8a1(regime);
                    bencher.iter(|| reference_c48e78e77805d8a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E56E1FF2D7A6DA9A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e56e1ff2d7a6da9a(regime);
                    bencher.iter(|| native_e56e1ff2d7a6da9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E56E1FF2D7A6DA9A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e56e1ff2d7a6da9a(regime);
                    bencher.iter(|| rust_e56e1ff2d7a6da9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E56E1FF2D7A6DA9A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e56e1ff2d7a6da9a(regime);
                    bencher.iter(|| reference_e56e1ff2d7a6da9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_15A0C952905DE8EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_15a0c952905de8ec(regime);
                    bencher.iter(|| native_15a0c952905de8ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_15A0C952905DE8EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_15a0c952905de8ec(regime);
                    bencher.iter(|| rust_15a0c952905de8ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_15A0C952905DE8EC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_15a0c952905de8ec(regime);
                    bencher.iter(|| reference_15a0c952905de8ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_63B0E05DD3AE8545.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_63b0e05dd3ae8545(regime);
                    bencher.iter(|| native_63b0e05dd3ae8545(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_63B0E05DD3AE8545.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_63b0e05dd3ae8545(regime);
                    bencher.iter(|| rust_63b0e05dd3ae8545(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_63B0E05DD3AE8545.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_63b0e05dd3ae8545(regime);
                    bencher.iter(|| reference_63b0e05dd3ae8545(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_569940A8BD40FD12 , RUST_569940A8BD40FD12 , REFERENCE_569940A8BD40FD12 , NATIVE_CBD53F42836204DE , RUST_CBD53F42836204DE , REFERENCE_CBD53F42836204DE , NATIVE_B41BDE729CD4CA6E , RUST_B41BDE729CD4CA6E , REFERENCE_B41BDE729CD4CA6E , NATIVE_CF59C642FA3A937B , RUST_CF59C642FA3A937B , REFERENCE_CF59C642FA3A937B , NATIVE_B42B6DEC7DF893AD , RUST_B42B6DEC7DF893AD , REFERENCE_B42B6DEC7DF893AD , NATIVE_C879CE89369EB4D1 , RUST_C879CE89369EB4D1 , REFERENCE_C879CE89369EB4D1 , NATIVE_62D84B015294F82A , RUST_62D84B015294F82A , REFERENCE_62D84B015294F82A , NATIVE_F72E19659B56A64C , RUST_F72E19659B56A64C , REFERENCE_F72E19659B56A64C , RUST_E785EFC1C8984454 , REFERENCE_E785EFC1C8984454 , NATIVE_3A99D82C8DFF90D0 , RUST_3A99D82C8DFF90D0 , REFERENCE_3A99D82C8DFF90D0 , NATIVE_C6768115258F1D1E , RUST_C6768115258F1D1E , REFERENCE_C6768115258F1D1E , NATIVE_64073B4506DCF4A7 , RUST_64073B4506DCF4A7 , REFERENCE_64073B4506DCF4A7 , NATIVE_D906F139F13E3E66 , RUST_D906F139F13E3E66 , REFERENCE_D906F139F13E3E66 , NATIVE_8EEB38DF056AD8E2 , RUST_8EEB38DF056AD8E2 , REFERENCE_8EEB38DF056AD8E2 , NATIVE_C5DFD7E73D36FD94 , RUST_C5DFD7E73D36FD94 , REFERENCE_C5DFD7E73D36FD94 , NATIVE_3480019EA5D83F63 , RUST_3480019EA5D83F63 , REFERENCE_3480019EA5D83F63 , NATIVE_7CC99239C49D9E03 , RUST_7CC99239C49D9E03 , REFERENCE_7CC99239C49D9E03 , RUST_40231E52F64A9A83 , REFERENCE_40231E52F64A9A83 , NATIVE_1D3BD995F4085673 , RUST_1D3BD995F4085673 , REFERENCE_1D3BD995F4085673 , NATIVE_44D84B1DBD245A9B , RUST_44D84B1DBD245A9B , REFERENCE_44D84B1DBD245A9B , NATIVE_7E4595072CCD52BD , RUST_7E4595072CCD52BD , REFERENCE_7E4595072CCD52BD , RUST_DF116E8757C4DA5E , REFERENCE_DF116E8757C4DA5E , NATIVE_6B8F00623E0FA352 , RUST_6B8F00623E0FA352 , REFERENCE_6B8F00623E0FA352 , RUST_6F94E9CF6F3A554B , REFERENCE_6F94E9CF6F3A554B , NATIVE_2443BEDDC30CCF61 , RUST_2443BEDDC30CCF61 , REFERENCE_2443BEDDC30CCF61 , NATIVE_333ECEA31B960FDE , RUST_333ECEA31B960FDE , REFERENCE_333ECEA31B960FDE , NATIVE_029EEA1A79ED8BD0 , RUST_029EEA1A79ED8BD0 , REFERENCE_029EEA1A79ED8BD0 , NATIVE_2593BCC306C6BC7B , RUST_2593BCC306C6BC7B , REFERENCE_2593BCC306C6BC7B , NATIVE_C48E78E77805D8A1 , RUST_C48E78E77805D8A1 , REFERENCE_C48E78E77805D8A1 , NATIVE_E56E1FF2D7A6DA9A , RUST_E56E1FF2D7A6DA9A , REFERENCE_E56E1FF2D7A6DA9A , NATIVE_15A0C952905DE8EC , RUST_15A0C952905DE8EC , REFERENCE_15A0C952905DE8EC , NATIVE_63B0E05DD3AE8545 , RUST_63B0E05DD3AE8545 , REFERENCE_63B0E05DD3AE8545] , } , } ,);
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
