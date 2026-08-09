//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_alternation_unicode_anchored_000";
regexity::regex!(Native0, "(?i)([ex]([0-9]{2})(?:[^0-9]|$))", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(?i)([ex]([0-9]{2})(?:[^0-9]|$))", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(-\\s+([0-9]{1,})(?:[^0-9]|$))", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(-\\s+([0-9]{1,})(?:[^0-9]|$))", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(?i)(\\b(ERROR|ERR|FATAL|PANIC|EXCEPTION|TRACEBACK|FAIL|FAILED|FAILURE|WARN|WARNING)\\b|[A-Za-z]+Error\\b|[A-Za-z]+Exception\\b|^\\s+at\\s|^\\s+File \"|\\.go:\\d+|:\\d+:\\d+:|^\\s*--->|caused by|\\bexit status [1-9])",
    dialect = Go
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "(?i)(\\b(ERROR|ERR|FATAL|PANIC|EXCEPTION|TRACEBACK|FAIL|FAILED|FAILURE|WARN|WARNING)\\b|[A-Za-z]+Error\\b|[A-Za-z]+Exception\\b|^\\s+at\\s|^\\s+File \"|\\.go:\\d+|:\\d+:\\d+:|^\\s*--->|caused by|\\bexit status [1-9])",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(^|[^0-9A-Za-z_])", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(^|[^0-9A-Za-z_])", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(\\s|^|\\(|\\[)", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(\\s|^|\\(|\\[)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "(?P<class>(C|CHA))\\d+_(?P<var>[A-Z0-9_]+)$",
    dialect = Go
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "(?P<class>(C|CHA))\\d+_(?P<var>[A-Z0-9_]+)$",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(\\S+):(@?.*?)(@(.*?)|)$", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(\\S+):(@?.*?)(@(.*?)|)$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(\\w+): (\\S+|\\z)", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(\\w+): (\\S+|\\z)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(\\+.*|[.-]dev\\..*)$", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(\\+.*|[.-]dev\\..*)$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(?i)(^|[^A-Za-z])([\"']?)([A-Za-z][A-Za-z0-9_.-]*)([\"']?)(\\s*[:=]\\s*)(\"[^\"]*\"|'[^']*'|[^\\s,;}]+)",
    dialect = Go
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "(?i)(^|[^A-Za-z])([\"']?)([A-Za-z][A-Za-z0-9_.-]*)([\"']?)(\\s*[:=]\\s*)(\"[^\"]*\"|'[^']*'|[^\\s,;}]+)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "(?i)(^|[^[:alnum:]_-])(drive|submit)([^[:alnum:]_-]|$)",
    dialect = Go
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "(?i)(^|[^[:alnum:]_-])(drive|submit)([^[:alnum:]_-]|$)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "(^|[^/])<Z[A-Za-z1-9]+>", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(^|[^/])<Z[A-Za-z1-9]+>", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(^|&)([^&]+)", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(^|&)([^&]+)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "(?i)(^|/)(desktop\\.ini|thumbs\\.db|\\.ds_store|icon\\r)$",
    dialect = Go
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "(?i)(^|/)(desktop\\.ini|thumbs\\.db|\\.ds_store|icon\\r)$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(?i)(^|/)(desktop\\.ini|thumbs\\.db|\\.ds_store|icon\\r|\\.dropbox|\\.dropbox.attr)$",
    dialect = Go
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(?i)(^|/)(desktop\\.ini|thumbs\\.db|\\.ds_store|icon\\r|\\.dropbox|\\.dropbox.attr)$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "(?m)(^|\\n)\\[exit_code\\s*:\\s*-?\\d+\\]",
    dialect = Go
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "(?m)(^|\\n)\\[exit_code\\s*:\\s*-?\\d+\\]",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "(\\s|^)((?:password|sslcert|sslkey|sslmode|sslrootcert)\\s?=\\s?(?:(?:'(?:[^'\\\\]|\\\\.)*')|(?:\\S+)))",
    dialect = Go
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "(\\s|^)((?:password|sslcert|sslkey|sslmode|sslrootcert)\\s?=\\s?(?:(?:'(?:[^'\\\\]|\\\\.)*')|(?:\\S+)))",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^([^:]+:\\d+):\\s+\"golang\\.org/x/exp/(slices|maps)\"",
    dialect = Go
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^([^:]+:\\d+):\\s+\"golang\\.org/x/exp/(slices|maps)\"",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^(\\d+)_testdata(|\\.[a-zA-Z0-9]+).sql$",
    dialect = Go
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^(\\d+)_testdata(|\\.[a-zA-Z0-9]+).sql$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^((?:include|exclude)+)\\s([\\S]+)$",
    dialect = Go
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^((?:include|exclude)+)\\s([\\S]+)$",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^(.*)(\\.png|\\.jpg)$", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^(.*)(\\.png|\\.jpg)$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^(.*)/transformations/(fpe|tokenization)/([^/]*)$",
    dialect = Go
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "^(.*)/transformations/(fpe|tokenization)/([^/]*)$",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "(?i)^(con|prn|aux|nul|com\\d|lpt\\d)$",
    dialect = Go
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "(?i)^(con|prn|aux|nul|com\\d|lpt\\d)$",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "(?i)^(pre|textarea|script|style)", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "(?i)^(pre|textarea|script|style)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "(?i)^(contents|目录|目次|table of contents|致谢|acknowledge)$",
    dialect = Go
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "(?i)^(contents|目录|目次|table of contents|致谢|acknowledge)$",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^(?i)(LICEN[SC]E|COPYING)$", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^(?i)(LICEN[SC]E|COPYING)$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "(?i)^(error:|result:.*\\(expected:)",
    dialect = Go
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "(?i)^(error:|result:.*\\(expected:)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "(?i)^(nvme\\d+n\\d+p\\d+|mmcblk\\d+p\\d+|(sd[a-z]+|vd[a-z]+|xvd[a-z]+|hd[a-z]+)\\d+)$",
    dialect = Go
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "(?i)^(nvme\\d+n\\d+p\\d+|mmcblk\\d+p\\d+|(sd[a-z]+|vd[a-z]+|xvd[a-z]+|hd[a-z]+)\\d+)$",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "(?i)^(dm-\\d+|md\\d+|loop\\d+|ram\\d+|zram\\d+|sr\\d+|fd\\d+)$",
    dialect = Go
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "(?i)^(dm-\\d+|md\\d+|loop\\d+|ram\\d+|zram\\d+|sr\\d+|fd\\d+)$",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "(?i)^(user|assistant):", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "(?i)^(user|assistant):", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^(\\d+\\.?|-|\\*)\\s", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^(\\d+\\.?|-|\\*)\\s", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^([^/]+/[^/]+|(The Go Pro|Font Awesome ).+|Build \\{\\{.+\\}\\}|Copyright .+ the Syncthing Authors\\.)$",
    dialect = Go
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "^([^/]+/[^/]+|(The Go Pro|Font Awesome ).+|Build \\{\\{.+\\}\\}|Copyright .+ the Syncthing Authors\\.)$",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 15901usize,
        id: "46ffbbab00787e41",
        pattern: "(?i)([ex]([0-9]{2})(?:[^0-9]|$))",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Xe/x/blob/f93457850bd91d7c0a47d061363242c82f014758/web/parsetorrentname/patterns.go#L21",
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
        index: 15902usize,
        id: "ec3840dbf69ace4d",
        pattern: "(-\\s+([0-9]{1,})(?:[^0-9]|$))",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Xe/x/blob/f93457850bd91d7c0a47d061363242c82f014758/web/parsetorrentname/patterns.go#L22",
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
        index: 15712usize,
        id: "d1f4f4ae997d344d",
        pattern: "(?i)(\\b(ERROR|ERR|FATAL|PANIC|EXCEPTION|TRACEBACK|FAIL|FAILED|FAILURE|WARN|WARNING)\\b|[A-Za-z]+Error\\b|[A-Za-z]+Exception\\b|^\\s+at\\s|^\\s+File \"|\\.go:\\d+|:\\d+:\\d+:|^\\s*--->|caused by|\\bexit status [1-9])",
        engine: "Go regexp (RE2)",
        url: "https://github.com/JuliusBrussee/caveman/blob/17f9f2ec2377b0bfe16b52ee03a462e7f0a02bc8/engine/compressors/terminal.go#L30",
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
        index: 16628usize,
        id: "1ecf34f6b53f68f1",
        pattern: "(^|[^0-9A-Za-z_])",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tesseracode/tesserapatch/blob/cf8b13e6e0acdd6979a83a018bf7283b92ea9466/internal/cli/prepare_s7_au_runtime_test.go#L1357",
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
        index: 2843usize,
        id: "392ca2f93290d650",
        pattern: "(\\s|^|\\(|\\[)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/references/references.go",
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
        index: 1393usize,
        id: "c7e50fe16e2a06bc",
        pattern: "(?P<class>(C|CHA))\\d+_(?P<var>[A-Z0-9_]+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/intel_pmt/filtering.go",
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
        index: 2655usize,
        id: "fe7a3aed5ddb1bc8",
        pattern: "(\\S+):(@?.*?)(@(.*?)|)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/fanal/analyzer/language/nodejs/yarn/yarn.go",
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
        index: 16566usize,
        id: "902e30f0743e2fe7",
        pattern: "(\\w+): (\\S+|\\z)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/TencentBlueKing/blueking-dbm/blob/7d0aa32bbc1512879f81e6166edcfcf540495fb7/dbm-services/common/db-event-consumer/pkg/model/mysql_slow_log_extractor.go#L32",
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
        index: 2606usize,
        id: "79b5d7aef6ff9cb7",
        pattern: "(\\+.*|[.-]dev\\..*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/cmd/infra/ursrv/serve/serve.go",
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
        index: 16031usize,
        id: "41528b024642653e",
        pattern: "(?i)(^|[^A-Za-z])([\"']?)([A-Za-z][A-Za-z0-9_.-]*)([\"']?)(\\s*[:=]\\s*)(\"[^\"]*\"|'[^']*'|[^\\s,;}]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/LerianStudio/midaz-sdk-golang/blob/ebf6d232aa8871aaf09d6e55ad7e4ef45d567a78/pkg/errors/errors.go#L795",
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
        index: 16506usize,
        id: "14e2b0baa76cd9a3",
        pattern: "(?i)(^|[^[:alnum:]_-])(drive|submit)([^[:alnum:]_-]|$)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/DiracSea12/formal-gates/blob/5025c59478934081370ed96d3f8a5562ded83f4e/internal/validate/phase0_round12_whitebox_qa_test.go#L1212",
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
        index: 15726usize,
        id: "09c027f772affaf7",
        pattern: "(^|[^/])<Z[A-Za-z1-9]+>",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golang/go/blob/603439a1c6f2d37c7f02e246342847056ed04c21/src/simd/archsimd/_gen/simdgen/sve/instruction.go#L56",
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
        index: 2928usize,
        id: "d2a8aa02cd297c44",
        pattern: "(^|&)([^&]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ory/kratos/blob/b86338da04a040247a07f46100a86dcfb3875909/pkg/client-go/client.go",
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
        index: 1462usize,
        id: "1e88c223047fe034",
        pattern: "(?i)(^|/)(desktop\\.ini|thumbs\\.db|\\.ds_store|icon\\r)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/backend/putio/putio.go",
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
        index: 1463usize,
        id: "dcced7f0f8e4ce1f",
        pattern: "(?i)(^|/)(desktop\\.ini|thumbs\\.db|\\.ds_store|icon\\r|\\.dropbox|\\.dropbox.attr)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/backend/dropbox/dropbox.go",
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
        index: 16230usize,
        id: "a7f3412962f40cd0",
        pattern: "(?m)(^|\\n)\\[exit_code\\s*:\\s*-?\\d+\\]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/naamfung/dsc/blob/25faa18b9d2cdfb022d286cbcbb64d736a192f55/tui/tui.go#L1445",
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
        index: 2842usize,
        id: "8ae313f20d489d8f",
        pattern: "(\\s|^)((?:password|sslcert|sslkey|sslmode|sslrootcert)\\s?=\\s?(?:(?:'(?:[^'\\\\]|\\\\.)*')|(?:\\S+)))",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/common/postgresql/config.go",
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
        index: 9791usize,
        id: "ed8afa776f5931b7",
        pattern: "^([^:]+:\\d+):\\s+\"golang\\.org/x/exp/(slices|maps)\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tailscale/tailscale/blob/af4b7b03633a5fe06e6fc274e27fc369007a0e66/tstest/deptest/deptest.go",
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
        index: 9979usize,
        id: "552a472f88152d10",
        pattern: "^(\\d+)_testdata(|\\.[a-zA-Z0-9]+).sql$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ory/kratos/blob/b86338da04a040247a07f46100a86dcfb3875909/oryx/popx/migration_box.go",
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
        index: 8780usize,
        id: "2cd76fc8df5d9f1d",
        pattern: "^((?:include|exclude)+)\\s([\\S]+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-delve/delve/blob/3b77598674c20a03bdfa41a5d0e3f42943d532ac/_fixtures/issue406.go",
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
        index: 8844usize,
        id: "095f46dfbe40576f",
        pattern: "^(.*)(\\.png|\\.jpg)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/hugolib/integrationtest_builder.go",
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
        index: 8851usize,
        id: "e88183a6969ce308",
        pattern: "^(.*)/transformations/(fpe|tokenization)/([^/]*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/command/transform_import_key.go",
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
        index: 1561usize,
        id: "536945f01275f5a9",
        pattern: "(?i)^(con|prn|aux|nul|com\\d|lpt\\d)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/util/path.go",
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
        index: 1562usize,
        id: "3bbc2dc77828a268",
        pattern: "(?i)^(pre|textarea|script|style)",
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
        index: 15705usize,
        id: "fef53c1c8bab3815",
        pattern: "(?i)^(contents|目录|目次|table of contents|致谢|acknowledge)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/infiniflow/ragflow/blob/fc62487e39784d35d7450f1552d15daab8e073a7/internal/parser/parser/text_toc.go#L12",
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
        index: 9510usize,
        id: "bc3c2be63375fbdc",
        pattern: "^(?i)(LICEN[SC]E|COPYING)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/build/generate-go-licenses.go",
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
        index: 16549usize,
        id: "c7942c3476b8e784",
        pattern: "(?i)^(error:|result:.*\\(expected:)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/bruin-data/bruin/blob/5f9cd66743762a36d84ae669d337a8bbe94f66b1/cmd/cloud.go#L1280",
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
        index: 16318usize,
        id: "767b97f33511d7a1",
        pattern: "(?i)^(nvme\\d+n\\d+p\\d+|mmcblk\\d+p\\d+|(sd[a-z]+|vd[a-z]+|xvd[a-z]+|hd[a-z]+)\\d+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ruohki/xysat-go/blob/3c99a0d2568058fd6f337737485122d6befded28/internal/sysinfo/sysinfo.go#L696",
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
        index: 16317usize,
        id: "01392f438c069350",
        pattern: "(?i)^(dm-\\d+|md\\d+|loop\\d+|ram\\d+|zram\\d+|sr\\d+|fd\\d+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ruohki/xysat-go/blob/3c99a0d2568058fd6f337737485122d6befded28/internal/sysinfo/sysinfo.go#L695",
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
        index: 16582usize,
        id: "c460e79bdbda5c50",
        pattern: "(?i)^(user|assistant):",
        engine: "Go regexp (RE2)",
        url: "https://github.com/qidaoyigeren/cs-interview-flow/blob/add8efc638f3a19a2bfbabec32f51c3449d9b622/internal/cli/user_parser.go#L3934",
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
        index: 9987usize,
        id: "b5278c99078970f8",
        pattern: "^(\\d+\\.?|-|\\*)\\s",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/kubectl/pkg/explain/formatter.go",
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
        index: 9777usize,
        id: "9c133946eaa52820",
        pattern: "^([^/]+/[^/]+|(The Go Pro|Font Awesome ).+|Build \\{\\{.+\\}\\}|Copyright .+ the Syncthing Authors\\.)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/script/translate.go",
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
    fn setup_rust_46ffbbab00787e41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_46FFBBAB00787E41,
        GROUP_NAME,
        "count_rust_i_ex_0_9_46ffbbab00787e41"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_46ffbbab00787e41)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_46ffbbab00787e41)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_46ffbbab00787e41)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_46ffbbab00787e41)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_46ffbbab00787e41)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_46ffbbab00787e41)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_46ffbbab00787e41)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_46ffbbab00787e41)]
    #[bench::space_run(args = (8usize), setup = setup_rust_46ffbbab00787e41)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_46ffbbab00787e41)]
    #[bench::alternating(args = (10usize), setup = setup_rust_46ffbbab00787e41)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_46ffbbab00787e41)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_46ffbbab00787e41)]
    fn rust_46ffbbab00787e41(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_46ffbbab00787e41"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_46ffbbab00787e41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_46FFBBAB00787E41,
        GROUP_NAME,
        "count_rust_i_ex_0_9_46ffbbab00787e41"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_46ffbbab00787e41)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_46ffbbab00787e41)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_46ffbbab00787e41)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_46ffbbab00787e41)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_46ffbbab00787e41)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_46ffbbab00787e41)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_46ffbbab00787e41)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_46ffbbab00787e41)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_46ffbbab00787e41)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_46ffbbab00787e41)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_46ffbbab00787e41)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_46ffbbab00787e41)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_46ffbbab00787e41)]
    fn reference_46ffbbab00787e41(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_46ffbbab00787e41"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec3840dbf69ace4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC3840DBF69ACE4D,
        GROUP_NAME,
        "count_rust_s_0_9_1_ec3840dbf69ace4d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec3840dbf69ace4d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec3840dbf69ace4d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec3840dbf69ace4d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec3840dbf69ace4d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec3840dbf69ace4d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec3840dbf69ace4d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec3840dbf69ace4d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec3840dbf69ace4d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec3840dbf69ace4d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec3840dbf69ace4d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec3840dbf69ace4d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec3840dbf69ace4d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec3840dbf69ace4d)]
    fn rust_ec3840dbf69ace4d(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec3840dbf69ace4d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec3840dbf69ace4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC3840DBF69ACE4D,
        GROUP_NAME,
        "count_rust_s_0_9_1_ec3840dbf69ace4d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec3840dbf69ace4d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec3840dbf69ace4d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec3840dbf69ace4d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec3840dbf69ace4d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec3840dbf69ace4d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec3840dbf69ace4d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec3840dbf69ace4d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec3840dbf69ace4d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec3840dbf69ace4d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec3840dbf69ace4d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec3840dbf69ace4d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec3840dbf69ace4d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec3840dbf69ace4d)]
    fn reference_ec3840dbf69ace4d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec3840dbf69ace4d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d1f4f4ae997d344d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D1F4F4AE997D344D,
        GROUP_NAME,
        "count_rust_i_b_error_err_d1f4f4ae997d344d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d1f4f4ae997d344d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d1f4f4ae997d344d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d1f4f4ae997d344d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d1f4f4ae997d344d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d1f4f4ae997d344d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d1f4f4ae997d344d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d1f4f4ae997d344d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d1f4f4ae997d344d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d1f4f4ae997d344d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d1f4f4ae997d344d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d1f4f4ae997d344d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d1f4f4ae997d344d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d1f4f4ae997d344d)]
    fn rust_d1f4f4ae997d344d(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d1f4f4ae997d344d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d1f4f4ae997d344d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D1F4F4AE997D344D,
        GROUP_NAME,
        "count_rust_i_b_error_err_d1f4f4ae997d344d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d1f4f4ae997d344d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d1f4f4ae997d344d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d1f4f4ae997d344d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d1f4f4ae997d344d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d1f4f4ae997d344d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d1f4f4ae997d344d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d1f4f4ae997d344d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d1f4f4ae997d344d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d1f4f4ae997d344d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d1f4f4ae997d344d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d1f4f4ae997d344d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d1f4f4ae997d344d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d1f4f4ae997d344d)]
    fn reference_d1f4f4ae997d344d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d1f4f4ae997d344d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1ecf34f6b53f68f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1ECF34F6B53F68F1,
        GROUP_NAME,
        "count_rust_0_9a_za_z_1ecf34f6b53f68f1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1ecf34f6b53f68f1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1ecf34f6b53f68f1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1ecf34f6b53f68f1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1ecf34f6b53f68f1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1ecf34f6b53f68f1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1ecf34f6b53f68f1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1ecf34f6b53f68f1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1ecf34f6b53f68f1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1ecf34f6b53f68f1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1ecf34f6b53f68f1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1ecf34f6b53f68f1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1ecf34f6b53f68f1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1ecf34f6b53f68f1)]
    fn rust_1ecf34f6b53f68f1(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1ecf34f6b53f68f1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1ecf34f6b53f68f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1ECF34F6B53F68F1,
        GROUP_NAME,
        "count_rust_0_9a_za_z_1ecf34f6b53f68f1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1ecf34f6b53f68f1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1ecf34f6b53f68f1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1ecf34f6b53f68f1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1ecf34f6b53f68f1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1ecf34f6b53f68f1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1ecf34f6b53f68f1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1ecf34f6b53f68f1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1ecf34f6b53f68f1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1ecf34f6b53f68f1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1ecf34f6b53f68f1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1ecf34f6b53f68f1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1ecf34f6b53f68f1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1ecf34f6b53f68f1)]
    fn reference_1ecf34f6b53f68f1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1ecf34f6b53f68f1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_392ca2f93290d650(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_392CA2F93290D650, GROUP_NAME, "count_rust_s_392ca2f93290d650")]
    #[bench::empty(args = (0usize), setup = setup_rust_392ca2f93290d650)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_392ca2f93290d650)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_392ca2f93290d650)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_392ca2f93290d650)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_392ca2f93290d650)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_392ca2f93290d650)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_392ca2f93290d650)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_392ca2f93290d650)]
    #[bench::space_run(args = (8usize), setup = setup_rust_392ca2f93290d650)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_392ca2f93290d650)]
    #[bench::alternating(args = (10usize), setup = setup_rust_392ca2f93290d650)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_392ca2f93290d650)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_392ca2f93290d650)]
    fn rust_392ca2f93290d650(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_392ca2f93290d650"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_392ca2f93290d650(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_392CA2F93290D650,
        GROUP_NAME,
        "count_rust_s_392ca2f93290d650"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_392ca2f93290d650)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_392ca2f93290d650)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_392ca2f93290d650)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_392ca2f93290d650)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_392ca2f93290d650)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_392ca2f93290d650)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_392ca2f93290d650)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_392ca2f93290d650)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_392ca2f93290d650)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_392ca2f93290d650)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_392ca2f93290d650)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_392ca2f93290d650)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_392ca2f93290d650)]
    fn reference_392ca2f93290d650(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_392ca2f93290d650"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c7e50fe16e2a06bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C7E50FE16E2A06BC,
        GROUP_NAME,
        "count_rust_p_class_c_cha_c7e50fe16e2a06bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c7e50fe16e2a06bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c7e50fe16e2a06bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c7e50fe16e2a06bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c7e50fe16e2a06bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c7e50fe16e2a06bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c7e50fe16e2a06bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c7e50fe16e2a06bc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c7e50fe16e2a06bc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c7e50fe16e2a06bc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c7e50fe16e2a06bc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c7e50fe16e2a06bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c7e50fe16e2a06bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c7e50fe16e2a06bc)]
    fn rust_c7e50fe16e2a06bc(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c7e50fe16e2a06bc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c7e50fe16e2a06bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C7E50FE16E2A06BC,
        GROUP_NAME,
        "count_rust_p_class_c_cha_c7e50fe16e2a06bc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c7e50fe16e2a06bc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c7e50fe16e2a06bc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c7e50fe16e2a06bc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c7e50fe16e2a06bc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c7e50fe16e2a06bc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c7e50fe16e2a06bc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c7e50fe16e2a06bc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c7e50fe16e2a06bc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c7e50fe16e2a06bc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c7e50fe16e2a06bc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c7e50fe16e2a06bc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c7e50fe16e2a06bc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c7e50fe16e2a06bc)]
    fn reference_c7e50fe16e2a06bc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c7e50fe16e2a06bc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fe7a3aed5ddb1bc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FE7A3AED5DDB1BC8, GROUP_NAME, "count_rust_s_fe7a3aed5ddb1bc8")]
    #[bench::empty(args = (0usize), setup = setup_rust_fe7a3aed5ddb1bc8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fe7a3aed5ddb1bc8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fe7a3aed5ddb1bc8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fe7a3aed5ddb1bc8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fe7a3aed5ddb1bc8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fe7a3aed5ddb1bc8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fe7a3aed5ddb1bc8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fe7a3aed5ddb1bc8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fe7a3aed5ddb1bc8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fe7a3aed5ddb1bc8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fe7a3aed5ddb1bc8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fe7a3aed5ddb1bc8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fe7a3aed5ddb1bc8)]
    fn rust_fe7a3aed5ddb1bc8(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fe7a3aed5ddb1bc8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fe7a3aed5ddb1bc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FE7A3AED5DDB1BC8,
        GROUP_NAME,
        "count_rust_s_fe7a3aed5ddb1bc8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fe7a3aed5ddb1bc8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fe7a3aed5ddb1bc8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fe7a3aed5ddb1bc8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fe7a3aed5ddb1bc8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fe7a3aed5ddb1bc8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fe7a3aed5ddb1bc8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fe7a3aed5ddb1bc8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fe7a3aed5ddb1bc8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fe7a3aed5ddb1bc8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fe7a3aed5ddb1bc8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fe7a3aed5ddb1bc8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fe7a3aed5ddb1bc8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fe7a3aed5ddb1bc8)]
    fn reference_fe7a3aed5ddb1bc8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fe7a3aed5ddb1bc8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_902e30f0743e2fe7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_902E30F0743E2FE7, GROUP_NAME, "count_rust_w_s_z_902e30f0743e2fe7")]
    #[bench::empty(args = (0usize), setup = setup_rust_902e30f0743e2fe7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_902e30f0743e2fe7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_902e30f0743e2fe7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_902e30f0743e2fe7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_902e30f0743e2fe7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_902e30f0743e2fe7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_902e30f0743e2fe7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_902e30f0743e2fe7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_902e30f0743e2fe7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_902e30f0743e2fe7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_902e30f0743e2fe7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_902e30f0743e2fe7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_902e30f0743e2fe7)]
    fn rust_902e30f0743e2fe7(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_902e30f0743e2fe7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_902e30f0743e2fe7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_902E30F0743E2FE7,
        GROUP_NAME,
        "count_rust_w_s_z_902e30f0743e2fe7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_902e30f0743e2fe7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_902e30f0743e2fe7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_902e30f0743e2fe7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_902e30f0743e2fe7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_902e30f0743e2fe7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_902e30f0743e2fe7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_902e30f0743e2fe7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_902e30f0743e2fe7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_902e30f0743e2fe7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_902e30f0743e2fe7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_902e30f0743e2fe7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_902e30f0743e2fe7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_902e30f0743e2fe7)]
    fn reference_902e30f0743e2fe7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_902e30f0743e2fe7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_79b5d7aef6ff9cb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_79B5D7AEF6FF9CB7, GROUP_NAME, "count_rust_dev_79b5d7aef6ff9cb7")]
    #[bench::empty(args = (0usize), setup = setup_rust_79b5d7aef6ff9cb7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_79b5d7aef6ff9cb7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_79b5d7aef6ff9cb7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_79b5d7aef6ff9cb7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_79b5d7aef6ff9cb7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_79b5d7aef6ff9cb7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_79b5d7aef6ff9cb7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_79b5d7aef6ff9cb7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_79b5d7aef6ff9cb7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_79b5d7aef6ff9cb7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_79b5d7aef6ff9cb7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_79b5d7aef6ff9cb7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_79b5d7aef6ff9cb7)]
    fn rust_79b5d7aef6ff9cb7(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_79b5d7aef6ff9cb7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_79b5d7aef6ff9cb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_79B5D7AEF6FF9CB7,
        GROUP_NAME,
        "count_rust_dev_79b5d7aef6ff9cb7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_79b5d7aef6ff9cb7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_79b5d7aef6ff9cb7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_79b5d7aef6ff9cb7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_79b5d7aef6ff9cb7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_79b5d7aef6ff9cb7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_79b5d7aef6ff9cb7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_79b5d7aef6ff9cb7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_79b5d7aef6ff9cb7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_79b5d7aef6ff9cb7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_79b5d7aef6ff9cb7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_79b5d7aef6ff9cb7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_79b5d7aef6ff9cb7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_79b5d7aef6ff9cb7)]
    fn reference_79b5d7aef6ff9cb7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_79b5d7aef6ff9cb7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_41528b024642653e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_41528B024642653E,
        GROUP_NAME,
        "count_rust_i_a_za_z_41528b024642653e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_41528b024642653e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_41528b024642653e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_41528b024642653e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_41528b024642653e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_41528b024642653e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_41528b024642653e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_41528b024642653e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_41528b024642653e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_41528b024642653e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_41528b024642653e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_41528b024642653e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_41528b024642653e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_41528b024642653e)]
    fn rust_41528b024642653e(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_41528b024642653e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41528b024642653e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41528B024642653E,
        GROUP_NAME,
        "count_rust_i_a_za_z_41528b024642653e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41528b024642653e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41528b024642653e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41528b024642653e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41528b024642653e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41528b024642653e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41528b024642653e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41528b024642653e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41528b024642653e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41528b024642653e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41528b024642653e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41528b024642653e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41528b024642653e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41528b024642653e)]
    fn reference_41528b024642653e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41528b024642653e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_14e2b0baa76cd9a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_14E2B0BAA76CD9A3,
        GROUP_NAME,
        "count_rust_i_alnum_drive_submit_14e2b0baa76cd9a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_14e2b0baa76cd9a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_14e2b0baa76cd9a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_14e2b0baa76cd9a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_14e2b0baa76cd9a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_14e2b0baa76cd9a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_14e2b0baa76cd9a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_14e2b0baa76cd9a3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_14e2b0baa76cd9a3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_14e2b0baa76cd9a3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_14e2b0baa76cd9a3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_14e2b0baa76cd9a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_14e2b0baa76cd9a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_14e2b0baa76cd9a3)]
    fn rust_14e2b0baa76cd9a3(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_14e2b0baa76cd9a3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_14e2b0baa76cd9a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_14E2B0BAA76CD9A3,
        GROUP_NAME,
        "count_rust_i_alnum_drive_submit_14e2b0baa76cd9a3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_14e2b0baa76cd9a3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_14e2b0baa76cd9a3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_14e2b0baa76cd9a3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_14e2b0baa76cd9a3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_14e2b0baa76cd9a3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_14e2b0baa76cd9a3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_14e2b0baa76cd9a3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_14e2b0baa76cd9a3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_14e2b0baa76cd9a3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_14e2b0baa76cd9a3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_14e2b0baa76cd9a3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_14e2b0baa76cd9a3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_14e2b0baa76cd9a3)]
    fn reference_14e2b0baa76cd9a3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_14e2b0baa76cd9a3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09c027f772affaf7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09C027F772AFFAF7,
        GROUP_NAME,
        "count_rust_z_a_za_z1_09c027f772affaf7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09c027f772affaf7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09c027f772affaf7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09c027f772affaf7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09c027f772affaf7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09c027f772affaf7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09c027f772affaf7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09c027f772affaf7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09c027f772affaf7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09c027f772affaf7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09c027f772affaf7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09c027f772affaf7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09c027f772affaf7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09c027f772affaf7)]
    fn rust_09c027f772affaf7(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09c027f772affaf7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09c027f772affaf7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09C027F772AFFAF7,
        GROUP_NAME,
        "count_rust_z_a_za_z1_09c027f772affaf7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09c027f772affaf7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09c027f772affaf7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09c027f772affaf7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09c027f772affaf7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09c027f772affaf7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09c027f772affaf7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09c027f772affaf7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09c027f772affaf7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09c027f772affaf7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09c027f772affaf7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09c027f772affaf7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09c027f772affaf7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09c027f772affaf7)]
    fn reference_09c027f772affaf7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09c027f772affaf7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d2a8aa02cd297c44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D2A8AA02CD297C44,
        GROUP_NAME,
        "count_rust_pattern_d2a8aa02cd297c44"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d2a8aa02cd297c44)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d2a8aa02cd297c44)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d2a8aa02cd297c44)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d2a8aa02cd297c44)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d2a8aa02cd297c44)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d2a8aa02cd297c44)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d2a8aa02cd297c44)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d2a8aa02cd297c44)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d2a8aa02cd297c44)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d2a8aa02cd297c44)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d2a8aa02cd297c44)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d2a8aa02cd297c44)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d2a8aa02cd297c44)]
    fn rust_d2a8aa02cd297c44(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d2a8aa02cd297c44"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d2a8aa02cd297c44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D2A8AA02CD297C44,
        GROUP_NAME,
        "count_rust_pattern_d2a8aa02cd297c44"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d2a8aa02cd297c44)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d2a8aa02cd297c44)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d2a8aa02cd297c44)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d2a8aa02cd297c44)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d2a8aa02cd297c44)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d2a8aa02cd297c44)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d2a8aa02cd297c44)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d2a8aa02cd297c44)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d2a8aa02cd297c44)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d2a8aa02cd297c44)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d2a8aa02cd297c44)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d2a8aa02cd297c44)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d2a8aa02cd297c44)]
    fn reference_d2a8aa02cd297c44(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d2a8aa02cd297c44"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1e88c223047fe034(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1E88C223047FE034,
        GROUP_NAME,
        "count_rust_i_desktop_ini_thumbs_1e88c223047fe034"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1e88c223047fe034)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1e88c223047fe034)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1e88c223047fe034)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1e88c223047fe034)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1e88c223047fe034)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1e88c223047fe034)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1e88c223047fe034)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1e88c223047fe034)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1e88c223047fe034)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1e88c223047fe034)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1e88c223047fe034)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1e88c223047fe034)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1e88c223047fe034)]
    fn rust_1e88c223047fe034(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1e88c223047fe034"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1e88c223047fe034(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1E88C223047FE034,
        GROUP_NAME,
        "count_rust_i_desktop_ini_thumbs_1e88c223047fe034"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1e88c223047fe034)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1e88c223047fe034)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1e88c223047fe034)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1e88c223047fe034)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1e88c223047fe034)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1e88c223047fe034)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1e88c223047fe034)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1e88c223047fe034)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1e88c223047fe034)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1e88c223047fe034)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1e88c223047fe034)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1e88c223047fe034)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1e88c223047fe034)]
    fn reference_1e88c223047fe034(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1e88c223047fe034"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dcced7f0f8e4ce1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DCCED7F0F8E4CE1F,
        GROUP_NAME,
        "count_rust_i_desktop_ini_thumbs_dcced7f0f8e4ce1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dcced7f0f8e4ce1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dcced7f0f8e4ce1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dcced7f0f8e4ce1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dcced7f0f8e4ce1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dcced7f0f8e4ce1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dcced7f0f8e4ce1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dcced7f0f8e4ce1f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dcced7f0f8e4ce1f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dcced7f0f8e4ce1f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dcced7f0f8e4ce1f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dcced7f0f8e4ce1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dcced7f0f8e4ce1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dcced7f0f8e4ce1f)]
    fn rust_dcced7f0f8e4ce1f(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dcced7f0f8e4ce1f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dcced7f0f8e4ce1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DCCED7F0F8E4CE1F,
        GROUP_NAME,
        "count_rust_i_desktop_ini_thumbs_dcced7f0f8e4ce1f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dcced7f0f8e4ce1f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dcced7f0f8e4ce1f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dcced7f0f8e4ce1f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dcced7f0f8e4ce1f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dcced7f0f8e4ce1f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dcced7f0f8e4ce1f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dcced7f0f8e4ce1f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dcced7f0f8e4ce1f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dcced7f0f8e4ce1f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dcced7f0f8e4ce1f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dcced7f0f8e4ce1f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dcced7f0f8e4ce1f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dcced7f0f8e4ce1f)]
    fn reference_dcced7f0f8e4ce1f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dcced7f0f8e4ce1f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7f3412962f40cd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A7F3412962F40CD0,
        GROUP_NAME,
        "count_rust_m_n_exit_code_a7f3412962f40cd0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a7f3412962f40cd0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7f3412962f40cd0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7f3412962f40cd0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7f3412962f40cd0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7f3412962f40cd0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7f3412962f40cd0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7f3412962f40cd0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7f3412962f40cd0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7f3412962f40cd0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7f3412962f40cd0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7f3412962f40cd0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7f3412962f40cd0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7f3412962f40cd0)]
    fn rust_a7f3412962f40cd0(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7f3412962f40cd0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7f3412962f40cd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7F3412962F40CD0,
        GROUP_NAME,
        "count_rust_m_n_exit_code_a7f3412962f40cd0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7f3412962f40cd0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7f3412962f40cd0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7f3412962f40cd0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7f3412962f40cd0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7f3412962f40cd0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7f3412962f40cd0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7f3412962f40cd0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7f3412962f40cd0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7f3412962f40cd0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7f3412962f40cd0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7f3412962f40cd0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7f3412962f40cd0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7f3412962f40cd0)]
    fn reference_a7f3412962f40cd0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7f3412962f40cd0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8ae313f20d489d8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8AE313F20D489D8F,
        GROUP_NAME,
        "count_rust_s_password_sslcert_sslkey_8ae313f20d489d8f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8ae313f20d489d8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8ae313f20d489d8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8ae313f20d489d8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8ae313f20d489d8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8ae313f20d489d8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8ae313f20d489d8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8ae313f20d489d8f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8ae313f20d489d8f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8ae313f20d489d8f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8ae313f20d489d8f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8ae313f20d489d8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8ae313f20d489d8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8ae313f20d489d8f)]
    fn rust_8ae313f20d489d8f(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8ae313f20d489d8f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8ae313f20d489d8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8AE313F20D489D8F,
        GROUP_NAME,
        "count_rust_s_password_sslcert_sslkey_8ae313f20d489d8f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8ae313f20d489d8f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8ae313f20d489d8f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8ae313f20d489d8f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8ae313f20d489d8f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8ae313f20d489d8f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8ae313f20d489d8f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8ae313f20d489d8f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8ae313f20d489d8f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8ae313f20d489d8f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8ae313f20d489d8f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8ae313f20d489d8f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8ae313f20d489d8f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8ae313f20d489d8f)]
    fn reference_8ae313f20d489d8f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8ae313f20d489d8f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ed8afa776f5931b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ED8AFA776F5931B7,
        GROUP_NAME,
        "count_rust_d_s_golang_org_ed8afa776f5931b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ed8afa776f5931b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ed8afa776f5931b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ed8afa776f5931b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ed8afa776f5931b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ed8afa776f5931b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ed8afa776f5931b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ed8afa776f5931b7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ed8afa776f5931b7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ed8afa776f5931b7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ed8afa776f5931b7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ed8afa776f5931b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ed8afa776f5931b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ed8afa776f5931b7)]
    fn rust_ed8afa776f5931b7(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ed8afa776f5931b7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ed8afa776f5931b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ED8AFA776F5931B7,
        GROUP_NAME,
        "count_rust_d_s_golang_org_ed8afa776f5931b7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ed8afa776f5931b7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ed8afa776f5931b7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ed8afa776f5931b7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ed8afa776f5931b7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ed8afa776f5931b7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ed8afa776f5931b7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ed8afa776f5931b7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ed8afa776f5931b7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ed8afa776f5931b7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ed8afa776f5931b7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ed8afa776f5931b7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ed8afa776f5931b7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ed8afa776f5931b7)]
    fn reference_ed8afa776f5931b7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ed8afa776f5931b7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_552a472f88152d10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_552A472F88152D10,
        GROUP_NAME,
        "count_rust_d_testdata_a_za_552a472f88152d10"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_552a472f88152d10)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_552a472f88152d10)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_552a472f88152d10)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_552a472f88152d10)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_552a472f88152d10)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_552a472f88152d10)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_552a472f88152d10)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_552a472f88152d10)]
    #[bench::space_run(args = (8usize), setup = setup_rust_552a472f88152d10)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_552a472f88152d10)]
    #[bench::alternating(args = (10usize), setup = setup_rust_552a472f88152d10)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_552a472f88152d10)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_552a472f88152d10)]
    fn rust_552a472f88152d10(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_552a472f88152d10"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_552a472f88152d10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_552A472F88152D10,
        GROUP_NAME,
        "count_rust_d_testdata_a_za_552a472f88152d10"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_552a472f88152d10)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_552a472f88152d10)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_552a472f88152d10)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_552a472f88152d10)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_552a472f88152d10)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_552a472f88152d10)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_552a472f88152d10)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_552a472f88152d10)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_552a472f88152d10)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_552a472f88152d10)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_552a472f88152d10)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_552a472f88152d10)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_552a472f88152d10)]
    fn reference_552a472f88152d10(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_552a472f88152d10"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2cd76fc8df5d9f1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2CD76FC8DF5D9F1D,
        GROUP_NAME,
        "count_rust_include_exclude_s_s_2cd76fc8df5d9f1d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2cd76fc8df5d9f1d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2cd76fc8df5d9f1d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2cd76fc8df5d9f1d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2cd76fc8df5d9f1d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2cd76fc8df5d9f1d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2cd76fc8df5d9f1d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2cd76fc8df5d9f1d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2cd76fc8df5d9f1d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2cd76fc8df5d9f1d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2cd76fc8df5d9f1d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2cd76fc8df5d9f1d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2cd76fc8df5d9f1d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2cd76fc8df5d9f1d)]
    fn rust_2cd76fc8df5d9f1d(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2cd76fc8df5d9f1d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2cd76fc8df5d9f1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2CD76FC8DF5D9F1D,
        GROUP_NAME,
        "count_rust_include_exclude_s_s_2cd76fc8df5d9f1d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2cd76fc8df5d9f1d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2cd76fc8df5d9f1d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2cd76fc8df5d9f1d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2cd76fc8df5d9f1d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2cd76fc8df5d9f1d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2cd76fc8df5d9f1d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2cd76fc8df5d9f1d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2cd76fc8df5d9f1d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2cd76fc8df5d9f1d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2cd76fc8df5d9f1d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2cd76fc8df5d9f1d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2cd76fc8df5d9f1d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2cd76fc8df5d9f1d)]
    fn reference_2cd76fc8df5d9f1d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2cd76fc8df5d9f1d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_095f46dfbe40576f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_095F46DFBE40576F,
        GROUP_NAME,
        "count_rust_png_jpg_095f46dfbe40576f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_095f46dfbe40576f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_095f46dfbe40576f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_095f46dfbe40576f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_095f46dfbe40576f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_095f46dfbe40576f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_095f46dfbe40576f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_095f46dfbe40576f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_095f46dfbe40576f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_095f46dfbe40576f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_095f46dfbe40576f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_095f46dfbe40576f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_095f46dfbe40576f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_095f46dfbe40576f)]
    fn rust_095f46dfbe40576f(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_095f46dfbe40576f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_095f46dfbe40576f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_095F46DFBE40576F,
        GROUP_NAME,
        "count_rust_png_jpg_095f46dfbe40576f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_095f46dfbe40576f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_095f46dfbe40576f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_095f46dfbe40576f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_095f46dfbe40576f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_095f46dfbe40576f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_095f46dfbe40576f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_095f46dfbe40576f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_095f46dfbe40576f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_095f46dfbe40576f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_095f46dfbe40576f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_095f46dfbe40576f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_095f46dfbe40576f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_095f46dfbe40576f)]
    fn reference_095f46dfbe40576f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_095f46dfbe40576f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e88183a6969ce308(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E88183A6969CE308,
        GROUP_NAME,
        "count_rust_transformations_fpe_tokeniza_e88183a6969ce308"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e88183a6969ce308)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e88183a6969ce308)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e88183a6969ce308)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e88183a6969ce308)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e88183a6969ce308)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e88183a6969ce308)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e88183a6969ce308)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e88183a6969ce308)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e88183a6969ce308)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e88183a6969ce308)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e88183a6969ce308)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e88183a6969ce308)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e88183a6969ce308)]
    fn rust_e88183a6969ce308(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e88183a6969ce308"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e88183a6969ce308(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E88183A6969CE308,
        GROUP_NAME,
        "count_rust_transformations_fpe_tokeniza_e88183a6969ce308"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e88183a6969ce308)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e88183a6969ce308)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e88183a6969ce308)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e88183a6969ce308)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e88183a6969ce308)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e88183a6969ce308)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e88183a6969ce308)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e88183a6969ce308)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e88183a6969ce308)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e88183a6969ce308)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e88183a6969ce308)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e88183a6969ce308)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e88183a6969ce308)]
    fn reference_e88183a6969ce308(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e88183a6969ce308"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_536945f01275f5a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_536945F01275F5A9,
        GROUP_NAME,
        "count_rust_i_con_prn_aux_536945f01275f5a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_536945f01275f5a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_536945f01275f5a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_536945f01275f5a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_536945f01275f5a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_536945f01275f5a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_536945f01275f5a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_536945f01275f5a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_536945f01275f5a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_536945f01275f5a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_536945f01275f5a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_536945f01275f5a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_536945f01275f5a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_536945f01275f5a9)]
    fn rust_536945f01275f5a9(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_536945f01275f5a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_536945f01275f5a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_536945F01275F5A9,
        GROUP_NAME,
        "count_rust_i_con_prn_aux_536945f01275f5a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_536945f01275f5a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_536945f01275f5a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_536945f01275f5a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_536945f01275f5a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_536945f01275f5a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_536945f01275f5a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_536945f01275f5a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_536945f01275f5a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_536945f01275f5a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_536945f01275f5a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_536945f01275f5a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_536945f01275f5a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_536945f01275f5a9)]
    fn reference_536945f01275f5a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_536945f01275f5a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3bbc2dc77828a268(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3BBC2DC77828A268,
        GROUP_NAME,
        "count_rust_i_pre_textarea_script_3bbc2dc77828a268"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3bbc2dc77828a268)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3bbc2dc77828a268)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3bbc2dc77828a268)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3bbc2dc77828a268)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3bbc2dc77828a268)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3bbc2dc77828a268)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3bbc2dc77828a268)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3bbc2dc77828a268)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3bbc2dc77828a268)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3bbc2dc77828a268)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3bbc2dc77828a268)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3bbc2dc77828a268)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3bbc2dc77828a268)]
    fn rust_3bbc2dc77828a268(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3bbc2dc77828a268"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3bbc2dc77828a268(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3BBC2DC77828A268,
        GROUP_NAME,
        "count_rust_i_pre_textarea_script_3bbc2dc77828a268"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3bbc2dc77828a268)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3bbc2dc77828a268)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3bbc2dc77828a268)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3bbc2dc77828a268)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3bbc2dc77828a268)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3bbc2dc77828a268)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3bbc2dc77828a268)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3bbc2dc77828a268)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3bbc2dc77828a268)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3bbc2dc77828a268)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3bbc2dc77828a268)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3bbc2dc77828a268)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3bbc2dc77828a268)]
    fn reference_3bbc2dc77828a268(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3bbc2dc77828a268"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fef53c1c8bab3815(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FEF53C1C8BAB3815,
        GROUP_NAME,
        "count_rust_i_contents_table_of_fef53c1c8bab3815"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fef53c1c8bab3815)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fef53c1c8bab3815)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fef53c1c8bab3815)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fef53c1c8bab3815)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fef53c1c8bab3815)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fef53c1c8bab3815)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fef53c1c8bab3815)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fef53c1c8bab3815)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fef53c1c8bab3815)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fef53c1c8bab3815)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fef53c1c8bab3815)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fef53c1c8bab3815)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fef53c1c8bab3815)]
    fn rust_fef53c1c8bab3815(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fef53c1c8bab3815"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fef53c1c8bab3815(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FEF53C1C8BAB3815,
        GROUP_NAME,
        "count_rust_i_contents_table_of_fef53c1c8bab3815"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fef53c1c8bab3815)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fef53c1c8bab3815)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fef53c1c8bab3815)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fef53c1c8bab3815)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fef53c1c8bab3815)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fef53c1c8bab3815)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fef53c1c8bab3815)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fef53c1c8bab3815)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fef53c1c8bab3815)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fef53c1c8bab3815)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fef53c1c8bab3815)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fef53c1c8bab3815)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fef53c1c8bab3815)]
    fn reference_fef53c1c8bab3815(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fef53c1c8bab3815"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bc3c2be63375fbdc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BC3C2BE63375FBDC,
        GROUP_NAME,
        "count_rust_i_licen_sc_e_bc3c2be63375fbdc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bc3c2be63375fbdc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bc3c2be63375fbdc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bc3c2be63375fbdc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bc3c2be63375fbdc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bc3c2be63375fbdc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bc3c2be63375fbdc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bc3c2be63375fbdc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bc3c2be63375fbdc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bc3c2be63375fbdc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bc3c2be63375fbdc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bc3c2be63375fbdc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bc3c2be63375fbdc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bc3c2be63375fbdc)]
    fn rust_bc3c2be63375fbdc(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bc3c2be63375fbdc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bc3c2be63375fbdc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BC3C2BE63375FBDC,
        GROUP_NAME,
        "count_rust_i_licen_sc_e_bc3c2be63375fbdc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bc3c2be63375fbdc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bc3c2be63375fbdc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bc3c2be63375fbdc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bc3c2be63375fbdc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bc3c2be63375fbdc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bc3c2be63375fbdc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bc3c2be63375fbdc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bc3c2be63375fbdc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bc3c2be63375fbdc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bc3c2be63375fbdc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bc3c2be63375fbdc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bc3c2be63375fbdc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bc3c2be63375fbdc)]
    fn reference_bc3c2be63375fbdc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bc3c2be63375fbdc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c7942c3476b8e784(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C7942C3476B8E784,
        GROUP_NAME,
        "count_rust_i_error_result_expected_c7942c3476b8e784"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c7942c3476b8e784)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c7942c3476b8e784)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c7942c3476b8e784)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c7942c3476b8e784)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c7942c3476b8e784)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c7942c3476b8e784)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c7942c3476b8e784)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c7942c3476b8e784)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c7942c3476b8e784)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c7942c3476b8e784)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c7942c3476b8e784)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c7942c3476b8e784)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c7942c3476b8e784)]
    fn rust_c7942c3476b8e784(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c7942c3476b8e784"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c7942c3476b8e784(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C7942C3476B8E784,
        GROUP_NAME,
        "count_rust_i_error_result_expected_c7942c3476b8e784"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c7942c3476b8e784)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c7942c3476b8e784)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c7942c3476b8e784)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c7942c3476b8e784)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c7942c3476b8e784)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c7942c3476b8e784)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c7942c3476b8e784)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c7942c3476b8e784)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c7942c3476b8e784)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c7942c3476b8e784)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c7942c3476b8e784)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c7942c3476b8e784)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c7942c3476b8e784)]
    fn reference_c7942c3476b8e784(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c7942c3476b8e784"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_767b97f33511d7a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_767B97F33511D7A1,
        GROUP_NAME,
        "count_rust_i_nvme_d_n_767b97f33511d7a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_767b97f33511d7a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_767b97f33511d7a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_767b97f33511d7a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_767b97f33511d7a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_767b97f33511d7a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_767b97f33511d7a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_767b97f33511d7a1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_767b97f33511d7a1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_767b97f33511d7a1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_767b97f33511d7a1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_767b97f33511d7a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_767b97f33511d7a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_767b97f33511d7a1)]
    fn rust_767b97f33511d7a1(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_767b97f33511d7a1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_767b97f33511d7a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_767B97F33511D7A1,
        GROUP_NAME,
        "count_rust_i_nvme_d_n_767b97f33511d7a1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_767b97f33511d7a1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_767b97f33511d7a1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_767b97f33511d7a1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_767b97f33511d7a1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_767b97f33511d7a1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_767b97f33511d7a1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_767b97f33511d7a1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_767b97f33511d7a1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_767b97f33511d7a1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_767b97f33511d7a1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_767b97f33511d7a1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_767b97f33511d7a1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_767b97f33511d7a1)]
    fn reference_767b97f33511d7a1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_767b97f33511d7a1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_01392f438c069350(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_01392F438C069350,
        GROUP_NAME,
        "count_rust_i_dm_d_md_01392f438c069350"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_01392f438c069350)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_01392f438c069350)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_01392f438c069350)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_01392f438c069350)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_01392f438c069350)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_01392f438c069350)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_01392f438c069350)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_01392f438c069350)]
    #[bench::space_run(args = (8usize), setup = setup_rust_01392f438c069350)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_01392f438c069350)]
    #[bench::alternating(args = (10usize), setup = setup_rust_01392f438c069350)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_01392f438c069350)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_01392f438c069350)]
    fn rust_01392f438c069350(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_01392f438c069350"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_01392f438c069350(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_01392F438C069350,
        GROUP_NAME,
        "count_rust_i_dm_d_md_01392f438c069350"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_01392f438c069350)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_01392f438c069350)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_01392f438c069350)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_01392f438c069350)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_01392f438c069350)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_01392f438c069350)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_01392f438c069350)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_01392f438c069350)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_01392f438c069350)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_01392f438c069350)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_01392f438c069350)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_01392f438c069350)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_01392f438c069350)]
    fn reference_01392f438c069350(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_01392f438c069350"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c460e79bdbda5c50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C460E79BDBDA5C50,
        GROUP_NAME,
        "count_rust_i_user_assistant_c460e79bdbda5c50"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c460e79bdbda5c50)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c460e79bdbda5c50)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c460e79bdbda5c50)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c460e79bdbda5c50)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c460e79bdbda5c50)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c460e79bdbda5c50)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c460e79bdbda5c50)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c460e79bdbda5c50)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c460e79bdbda5c50)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c460e79bdbda5c50)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c460e79bdbda5c50)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c460e79bdbda5c50)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c460e79bdbda5c50)]
    fn rust_c460e79bdbda5c50(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c460e79bdbda5c50"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c460e79bdbda5c50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C460E79BDBDA5C50,
        GROUP_NAME,
        "count_rust_i_user_assistant_c460e79bdbda5c50"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c460e79bdbda5c50)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c460e79bdbda5c50)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c460e79bdbda5c50)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c460e79bdbda5c50)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c460e79bdbda5c50)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c460e79bdbda5c50)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c460e79bdbda5c50)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c460e79bdbda5c50)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c460e79bdbda5c50)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c460e79bdbda5c50)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c460e79bdbda5c50)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c460e79bdbda5c50)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c460e79bdbda5c50)]
    fn reference_c460e79bdbda5c50(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c460e79bdbda5c50"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b5278c99078970f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B5278C99078970F8, GROUP_NAME, "count_rust_d_s_b5278c99078970f8")]
    #[bench::empty(args = (0usize), setup = setup_rust_b5278c99078970f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b5278c99078970f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b5278c99078970f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b5278c99078970f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b5278c99078970f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b5278c99078970f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b5278c99078970f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b5278c99078970f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b5278c99078970f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b5278c99078970f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b5278c99078970f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b5278c99078970f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b5278c99078970f8)]
    fn rust_b5278c99078970f8(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b5278c99078970f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b5278c99078970f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B5278C99078970F8,
        GROUP_NAME,
        "count_rust_d_s_b5278c99078970f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b5278c99078970f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b5278c99078970f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b5278c99078970f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b5278c99078970f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b5278c99078970f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b5278c99078970f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b5278c99078970f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b5278c99078970f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b5278c99078970f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b5278c99078970f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b5278c99078970f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b5278c99078970f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b5278c99078970f8)]
    fn reference_b5278c99078970f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b5278c99078970f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9c133946eaa52820(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9C133946EAA52820,
        GROUP_NAME,
        "count_rust_the_go_pro_font_9c133946eaa52820"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9c133946eaa52820)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9c133946eaa52820)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9c133946eaa52820)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9c133946eaa52820)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9c133946eaa52820)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9c133946eaa52820)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9c133946eaa52820)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9c133946eaa52820)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9c133946eaa52820)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9c133946eaa52820)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9c133946eaa52820)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9c133946eaa52820)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9c133946eaa52820)]
    fn rust_9c133946eaa52820(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9c133946eaa52820"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9c133946eaa52820(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9C133946EAA52820,
        GROUP_NAME,
        "count_rust_the_go_pro_font_9c133946eaa52820"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9c133946eaa52820)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9c133946eaa52820)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9c133946eaa52820)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9c133946eaa52820)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9c133946eaa52820)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9c133946eaa52820)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9c133946eaa52820)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9c133946eaa52820)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9c133946eaa52820)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9c133946eaa52820)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9c133946eaa52820)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9c133946eaa52820)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9c133946eaa52820)]
    fn reference_9c133946eaa52820(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9c133946eaa52820"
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
                criterion::BenchmarkId::new(RUST_46FFBBAB00787E41.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_46ffbbab00787e41(regime);
                    bencher.iter(|| rust_46ffbbab00787e41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_46FFBBAB00787E41.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_46ffbbab00787e41(regime);
                    bencher.iter(|| reference_46ffbbab00787e41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC3840DBF69ACE4D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec3840dbf69ace4d(regime);
                    bencher.iter(|| rust_ec3840dbf69ace4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC3840DBF69ACE4D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec3840dbf69ace4d(regime);
                    bencher.iter(|| reference_ec3840dbf69ace4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D1F4F4AE997D344D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d1f4f4ae997d344d(regime);
                    bencher.iter(|| rust_d1f4f4ae997d344d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D1F4F4AE997D344D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d1f4f4ae997d344d(regime);
                    bencher.iter(|| reference_d1f4f4ae997d344d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1ECF34F6B53F68F1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1ecf34f6b53f68f1(regime);
                    bencher.iter(|| rust_1ecf34f6b53f68f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1ECF34F6B53F68F1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1ecf34f6b53f68f1(regime);
                    bencher.iter(|| reference_1ecf34f6b53f68f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_392CA2F93290D650.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_392ca2f93290d650(regime);
                    bencher.iter(|| rust_392ca2f93290d650(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_392CA2F93290D650.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_392ca2f93290d650(regime);
                    bencher.iter(|| reference_392ca2f93290d650(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C7E50FE16E2A06BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c7e50fe16e2a06bc(regime);
                    bencher.iter(|| rust_c7e50fe16e2a06bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C7E50FE16E2A06BC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c7e50fe16e2a06bc(regime);
                    bencher.iter(|| reference_c7e50fe16e2a06bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FE7A3AED5DDB1BC8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fe7a3aed5ddb1bc8(regime);
                    bencher.iter(|| rust_fe7a3aed5ddb1bc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FE7A3AED5DDB1BC8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fe7a3aed5ddb1bc8(regime);
                    bencher.iter(|| reference_fe7a3aed5ddb1bc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_902E30F0743E2FE7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_902e30f0743e2fe7(regime);
                    bencher.iter(|| rust_902e30f0743e2fe7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_902E30F0743E2FE7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_902e30f0743e2fe7(regime);
                    bencher.iter(|| reference_902e30f0743e2fe7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_79B5D7AEF6FF9CB7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_79b5d7aef6ff9cb7(regime);
                    bencher.iter(|| rust_79b5d7aef6ff9cb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_79B5D7AEF6FF9CB7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_79b5d7aef6ff9cb7(regime);
                    bencher.iter(|| reference_79b5d7aef6ff9cb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_41528B024642653E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_41528b024642653e(regime);
                    bencher.iter(|| rust_41528b024642653e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41528B024642653E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41528b024642653e(regime);
                    bencher.iter(|| reference_41528b024642653e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_14E2B0BAA76CD9A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_14e2b0baa76cd9a3(regime);
                    bencher.iter(|| rust_14e2b0baa76cd9a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_14E2B0BAA76CD9A3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_14e2b0baa76cd9a3(regime);
                    bencher.iter(|| reference_14e2b0baa76cd9a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09C027F772AFFAF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09c027f772affaf7(regime);
                    bencher.iter(|| rust_09c027f772affaf7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09C027F772AFFAF7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09c027f772affaf7(regime);
                    bencher.iter(|| reference_09c027f772affaf7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D2A8AA02CD297C44.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d2a8aa02cd297c44(regime);
                    bencher.iter(|| rust_d2a8aa02cd297c44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D2A8AA02CD297C44.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d2a8aa02cd297c44(regime);
                    bencher.iter(|| reference_d2a8aa02cd297c44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1E88C223047FE034.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1e88c223047fe034(regime);
                    bencher.iter(|| rust_1e88c223047fe034(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1E88C223047FE034.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1e88c223047fe034(regime);
                    bencher.iter(|| reference_1e88c223047fe034(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DCCED7F0F8E4CE1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dcced7f0f8e4ce1f(regime);
                    bencher.iter(|| rust_dcced7f0f8e4ce1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DCCED7F0F8E4CE1F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dcced7f0f8e4ce1f(regime);
                    bencher.iter(|| reference_dcced7f0f8e4ce1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7F3412962F40CD0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7f3412962f40cd0(regime);
                    bencher.iter(|| rust_a7f3412962f40cd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7F3412962F40CD0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7f3412962f40cd0(regime);
                    bencher.iter(|| reference_a7f3412962f40cd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8AE313F20D489D8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8ae313f20d489d8f(regime);
                    bencher.iter(|| rust_8ae313f20d489d8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8AE313F20D489D8F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8ae313f20d489d8f(regime);
                    bencher.iter(|| reference_8ae313f20d489d8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ED8AFA776F5931B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ed8afa776f5931b7(regime);
                    bencher.iter(|| rust_ed8afa776f5931b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ED8AFA776F5931B7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ed8afa776f5931b7(regime);
                    bencher.iter(|| reference_ed8afa776f5931b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_552A472F88152D10.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_552a472f88152d10(regime);
                    bencher.iter(|| rust_552a472f88152d10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_552A472F88152D10.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_552a472f88152d10(regime);
                    bencher.iter(|| reference_552a472f88152d10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2CD76FC8DF5D9F1D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2cd76fc8df5d9f1d(regime);
                    bencher.iter(|| rust_2cd76fc8df5d9f1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2CD76FC8DF5D9F1D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2cd76fc8df5d9f1d(regime);
                    bencher.iter(|| reference_2cd76fc8df5d9f1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_095F46DFBE40576F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_095f46dfbe40576f(regime);
                    bencher.iter(|| rust_095f46dfbe40576f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_095F46DFBE40576F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_095f46dfbe40576f(regime);
                    bencher.iter(|| reference_095f46dfbe40576f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E88183A6969CE308.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e88183a6969ce308(regime);
                    bencher.iter(|| rust_e88183a6969ce308(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E88183A6969CE308.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e88183a6969ce308(regime);
                    bencher.iter(|| reference_e88183a6969ce308(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_536945F01275F5A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_536945f01275f5a9(regime);
                    bencher.iter(|| rust_536945f01275f5a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_536945F01275F5A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_536945f01275f5a9(regime);
                    bencher.iter(|| reference_536945f01275f5a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3BBC2DC77828A268.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3bbc2dc77828a268(regime);
                    bencher.iter(|| rust_3bbc2dc77828a268(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3BBC2DC77828A268.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3bbc2dc77828a268(regime);
                    bencher.iter(|| reference_3bbc2dc77828a268(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FEF53C1C8BAB3815.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fef53c1c8bab3815(regime);
                    bencher.iter(|| rust_fef53c1c8bab3815(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FEF53C1C8BAB3815.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fef53c1c8bab3815(regime);
                    bencher.iter(|| reference_fef53c1c8bab3815(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BC3C2BE63375FBDC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bc3c2be63375fbdc(regime);
                    bencher.iter(|| rust_bc3c2be63375fbdc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BC3C2BE63375FBDC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bc3c2be63375fbdc(regime);
                    bencher.iter(|| reference_bc3c2be63375fbdc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C7942C3476B8E784.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c7942c3476b8e784(regime);
                    bencher.iter(|| rust_c7942c3476b8e784(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C7942C3476B8E784.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c7942c3476b8e784(regime);
                    bencher.iter(|| reference_c7942c3476b8e784(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_767B97F33511D7A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_767b97f33511d7a1(regime);
                    bencher.iter(|| rust_767b97f33511d7a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_767B97F33511D7A1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_767b97f33511d7a1(regime);
                    bencher.iter(|| reference_767b97f33511d7a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_01392F438C069350.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_01392f438c069350(regime);
                    bencher.iter(|| rust_01392f438c069350(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_01392F438C069350.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_01392f438c069350(regime);
                    bencher.iter(|| reference_01392f438c069350(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C460E79BDBDA5C50.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c460e79bdbda5c50(regime);
                    bencher.iter(|| rust_c460e79bdbda5c50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C460E79BDBDA5C50.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c460e79bdbda5c50(regime);
                    bencher.iter(|| reference_c460e79bdbda5c50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B5278C99078970F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b5278c99078970f8(regime);
                    bencher.iter(|| rust_b5278c99078970f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B5278C99078970F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b5278c99078970f8(regime);
                    bencher.iter(|| reference_b5278c99078970f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9C133946EAA52820.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9c133946eaa52820(regime);
                    bencher.iter(|| rust_9c133946eaa52820(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9C133946EAA52820.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9c133946eaa52820(regime);
                    bencher.iter(|| reference_9c133946eaa52820(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_46FFBBAB00787E41 , REFERENCE_46FFBBAB00787E41 , RUST_EC3840DBF69ACE4D , REFERENCE_EC3840DBF69ACE4D , RUST_D1F4F4AE997D344D , REFERENCE_D1F4F4AE997D344D , RUST_1ECF34F6B53F68F1 , REFERENCE_1ECF34F6B53F68F1 , RUST_392CA2F93290D650 , REFERENCE_392CA2F93290D650 , RUST_C7E50FE16E2A06BC , REFERENCE_C7E50FE16E2A06BC , RUST_FE7A3AED5DDB1BC8 , REFERENCE_FE7A3AED5DDB1BC8 , RUST_902E30F0743E2FE7 , REFERENCE_902E30F0743E2FE7 , RUST_79B5D7AEF6FF9CB7 , REFERENCE_79B5D7AEF6FF9CB7 , RUST_41528B024642653E , REFERENCE_41528B024642653E , RUST_14E2B0BAA76CD9A3 , REFERENCE_14E2B0BAA76CD9A3 , RUST_09C027F772AFFAF7 , REFERENCE_09C027F772AFFAF7 , RUST_D2A8AA02CD297C44 , REFERENCE_D2A8AA02CD297C44 , RUST_1E88C223047FE034 , REFERENCE_1E88C223047FE034 , RUST_DCCED7F0F8E4CE1F , REFERENCE_DCCED7F0F8E4CE1F , RUST_A7F3412962F40CD0 , REFERENCE_A7F3412962F40CD0 , RUST_8AE313F20D489D8F , REFERENCE_8AE313F20D489D8F , RUST_ED8AFA776F5931B7 , REFERENCE_ED8AFA776F5931B7 , RUST_552A472F88152D10 , REFERENCE_552A472F88152D10 , RUST_2CD76FC8DF5D9F1D , REFERENCE_2CD76FC8DF5D9F1D , RUST_095F46DFBE40576F , REFERENCE_095F46DFBE40576F , RUST_E88183A6969CE308 , REFERENCE_E88183A6969CE308 , RUST_536945F01275F5A9 , REFERENCE_536945F01275F5A9 , RUST_3BBC2DC77828A268 , REFERENCE_3BBC2DC77828A268 , RUST_FEF53C1C8BAB3815 , REFERENCE_FEF53C1C8BAB3815 , RUST_BC3C2BE63375FBDC , REFERENCE_BC3C2BE63375FBDC , RUST_C7942C3476B8E784 , REFERENCE_C7942C3476B8E784 , RUST_767B97F33511D7A1 , REFERENCE_767B97F33511D7A1 , RUST_01392F438C069350 , REFERENCE_01392F438C069350 , RUST_C460E79BDBDA5C50 , REFERENCE_C460E79BDBDA5C50 , RUST_B5278C99078970F8 , REFERENCE_B5278C99078970F8 , RUST_9C133946EAA52820 , REFERENCE_9C133946EAA52820] , } , } ,);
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
