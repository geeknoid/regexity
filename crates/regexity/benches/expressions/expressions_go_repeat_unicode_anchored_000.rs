//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_unicode_anchored_000";
regexity::regex!(
    Native0,
    "(/apis/.*/v0alpha1/namespaces/.*/queryconvert$)",
    dialect = Go
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(/apis/.*/v0alpha1/namespaces/.*/queryconvert$)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(?m)(^\\s+)#\\s*", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(?m)(^\\s+)#\\s*", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(?s)(<([A-Za-z][A-Za-z0-9]*)\\b[^>]*\\sdata-i18n=\"([A-Za-z0-9_.]+)\"[^>]*>)([^<]*)(</([A-Za-z][A-Za-z0-9]*)\\s*>)",
    dialect = Go
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "(?s)(<([A-Za-z][A-Za-z0-9]*)\\b[^>]*\\sdata-i18n=\"([A-Za-z0-9_.]+)\"[^>]*>)([^<]*)(</([A-Za-z][A-Za-z0-9]*)\\s*>)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(/v[\\d]+)$", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(/v[\\d]+)$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "(/apis/scope.grafana.app/v0alpha1/namespaces/.*/)find/(.*)$",
    dialect = Go
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "(/apis/scope.grafana.app/v0alpha1/namespaces/.*/)find/(.*)$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "(/apis/query.grafana.app/v0alpha1/namespaces/.*/)sqlschemas$",
    dialect = Go
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "(/apis/query.grafana.app/v0alpha1/namespaces/.*/)sqlschemas$",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "(/apis/query.grafana.app/v0alpha1/namespaces/.*/)query/name$",
    dialect = Go
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "(/apis/query.grafana.app/v0alpha1/namespaces/.*/)query/name$",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(.*)-([0-9]+)$", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(.*)-([0-9]+)$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(.*)\\.d(\\d+)$", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(.*)\\.d(\\d+)$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^(\\d+\\.\\d+)", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^(\\d+\\.\\d+)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^(\\d+\\.\\d+\\.(\\d+\\.\\d+)) Build (\\d+\\.\\d+)$",
    dialect = Go
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^(\\d+\\.\\d+\\.(\\d+\\.\\d+)) Build (\\d+\\.\\d+)$",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^(\\w{3} \\d{2} \\d{2}:\\d{2}:\\d{2}) ",
    dialect = Go
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^(\\w{3} \\d{2} \\d{2}:\\d{2}:\\d{2}) ",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^([a-zA-Z0-9\\._-]*[^-*])-(\\d\\S*(?:-SNAPSHOT)?).jar$",
    dialect = Go
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^([a-zA-Z0-9\\._-]*[^-*])-(\\d\\S*(?:-SNAPSHOT)?).jar$",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^(disk\\d+)", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^(disk\\d+)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^(/[^/]+/[^/]+/)legacy\\.", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^(/[^/]+/[^/]+/)legacy\\.", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^(<svg .* height=)(\"\\d*\")", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^(<svg .* height=)(\"\\d*\")", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^(\\[ ?([^\\]]+?) ?\\])", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^(\\[ ?([^\\]]+?) ?\\])", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^(.+?)\\s+\\(([0-9A-Fa-f-]+)\\)$", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^(.+?)\\s+\\(([0-9A-Fa-f-]+)\\)$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^(.+?)\\.([A-Za-z0-9-_]{11})$", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^(.+?)\\.([A-Za-z0-9-_]{11})$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^([A-Za-z0-9_]+)(.+)", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^([A-Za-z0-9_]+)(.+)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^([\\/*]+).*([*\\/]+)$", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^([\\/*]+).*([*\\/]+)$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^([ \\t]+)\\S", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^([ \\t]+)\\S", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^([a-zA-Z0-9_]+)@([a-zA-Z0-9._-]+):(.*)$",
    dialect = Go
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^([a-zA-Z0-9_]+)@([a-zA-Z0-9._-]+):(.*)$",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^([a-zA-Z_]+)=(.*)$", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^([a-zA-Z_]+)=(.*)$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^([0-9a-f]{4,}) (.*)$", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^([0-9a-f]{4,}) (.*)$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^(\\d+)([dhwm])$", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^(\\d+)([dhwm])$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^([^!<>=]+)([!<>=]+)(.+?)$", dialect = Go);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^([^!<>=]+)([!<>=]+)(.+?)$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^([\\d.]+)", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^([\\d.]+)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^(\\d+)", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^(\\d+)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^([\\d.]+)$", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^([\\d.]+)$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^([\\w-]+)$", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^([\\w-]+)$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^([A-Za-z0-9_\\s]+)[:|\\s]+(\\d+)[%|\\s]+(.+)",
    dialect = Go
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "^([A-Za-z0-9_\\s]+)[:|\\s]+(\\d+)[%|\\s]+(.+)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 15751usize,
        id: "b4016515585a1ff9",
        pattern: "(/apis/.*/v0alpha1/namespaces/.*/queryconvert$)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/grafana/grafana/blob/5e3a02f81d2aadf4bf24fe49ed97d872556f5bf9/pkg/services/apiserver/builder/helper.go#L80",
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
        index: 1647usize,
        id: "dc2a8ece65378a1f",
        pattern: "(?m)(^\\s+)#\\s*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/testutil/testutil.go",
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
        index: 16015usize,
        id: "43c4620cd1440487",
        pattern: "(?s)(<([A-Za-z][A-Za-z0-9]*)\\b[^>]*\\sdata-i18n=\"([A-Za-z0-9_.]+)\"[^>]*>)([^<]*)(</([A-Za-z][A-Za-z0-9]*)\\s*>)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/timoheimonen/securememo.app/blob/633b23914ab956111c50f07f986af2b75f1fe6e8/internal/server/i18n.go#L107",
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
        index: 742usize,
        id: "5b25089eb7b05916",
        pattern: "(/v[\\d]+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/dependency/parser/golang/mod/parse.go",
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
        index: 15747usize,
        id: "c9f45c05d135e6e8",
        pattern: "(/apis/scope.grafana.app/v0alpha1/namespaces/.*/)find/(.*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/grafana/grafana/blob/5e3a02f81d2aadf4bf24fe49ed97d872556f5bf9/pkg/services/apiserver/builder/helper.go#L49",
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
        index: 15750usize,
        id: "6196eb94f68c1d4b",
        pattern: "(/apis/query.grafana.app/v0alpha1/namespaces/.*/)sqlschemas$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/grafana/grafana/blob/5e3a02f81d2aadf4bf24fe49ed97d872556f5bf9/pkg/services/apiserver/builder/helper.go#L71",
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
        index: 15749usize,
        id: "8014df1b5995cd4d",
        pattern: "(/apis/query.grafana.app/v0alpha1/namespaces/.*/)query/name$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/grafana/grafana/blob/5e3a02f81d2aadf4bf24fe49ed97d872556f5bf9/pkg/services/apiserver/builder/helper.go#L65",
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
        index: 644usize,
        id: "ab05d68549e39d7f",
        pattern: "(.*)-([0-9]+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/pkg/controller/statefulset/stateful_set_utils.go",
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
        index: 16589usize,
        id: "a6d8135c43789db8",
        pattern: "(.*)\\.d(\\d+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/flash7777/reva-eu/blob/a33d8108dd91510a65a31ed182fc1d1ab4054193/pkg/storage/fs/owncloudsql/filecache/filecache.go#L616",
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
        index: 9988usize,
        id: "cbaf15ebbd3484b2",
        pattern: "^(\\d+\\.\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/tools/pipeline/internal/pkg/releases/list_updated_versions.go",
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
        index: 9990usize,
        id: "18c133a8a1516a68",
        pattern: "^(\\d+\\.\\d+\\.(\\d+\\.\\d+)) Build (\\d+\\.\\d+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/lib/buildinfo/osversion_windows.go",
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
        index: 16343usize,
        id: "c523e773435389a2",
        pattern: "^(\\w{3} \\d{2} \\d{2}:\\d{2}:\\d{2}) ",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mend-detection-qa/go_cockroach/blob/98638417ccfb2d72ced99bc89cffe801ba3a1b72/pkg/cmd/roachtest/datadog/datadog.go#L67",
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
        index: 9839usize,
        id: "632bd4f1d56707bb",
        pattern: "^([a-zA-Z0-9\\._-]*[^-*])-(\\d\\S*(?:-SNAPSHOT)?).jar$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/dependency/parser/java/jar/parse.go",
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
        index: 10131usize,
        id: "4c6c5b3b25ac491e",
        pattern: "^(disk\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tailscale/tailscale/blob/af4b7b03633a5fe06e6fc274e27fc369007a0e66/cmd/tailscale/cli/configure-flash-appliance_darwin.go",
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
        index: 8967usize,
        id: "493edcb20a3c6476",
        pattern: "^(/[^/]+/[^/]+/)legacy\\.",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cli/cli/blob/cc831722b71c3fc1603e6473bd1d9da27c0605e5/pkg/cmd/release/download/download.go",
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
        index: 8985usize,
        id: "ed775c2ca494bcf5",
        pattern: "^(<svg .* height=)(\"\\d*\")",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/server/badge/badge.go",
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
        index: 15910usize,
        id: "af80b5da559e0f30",
        pattern: "^(\\[ ?([^\\]]+?) ?\\])",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Xe/x/blob/f93457850bd91d7c0a47d061363242c82f014758/web/parsetorrentname/patterns.go#L31",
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
        index: 16229usize,
        id: "5cee6cbc3ca869f2",
        pattern: "^(.+?)\\s+\\(([0-9A-Fa-f-]+)\\)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ezhi/immich-import-meta/blob/854779f32ec11c880142379f5b8e1a91d5d2c736/xmp.go#L64",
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
        index: 8941usize,
        id: "9758db177e049d79",
        pattern: "^(.+?)\\.([A-Za-z0-9-_]{11})$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/backend/compress/compress.go",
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
        index: 9708usize,
        id: "b25aacbdbde59660",
        pattern: "^([A-Za-z0-9_]+)(.+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/smart/smart.go",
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
        index: 9719usize,
        id: "323d2a4534699ab5",
        pattern: "^([\\/*]+).*([*\\/]+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-delve/delve/blob/3b77598674c20a03bdfa41a5d0e3f42943d532ac/_fixtures/issue406.go",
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
        index: 9613usize,
        id: "5ad888e9d6c174d6",
        pattern: "^([ \\t]+)\\S",
        engine: "Go regexp (RE2)",
        url: "https://github.com/prometheus/prometheus/blob/439e705d3585fe6cdb0186ce1fb46130c08c5a1b/promql/promqltest/test_migrate.go",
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
        index: 9847usize,
        id: "77070e283e1f562d",
        pattern: "^([a-zA-Z0-9_]+)@([a-zA-Z0-9._-]+):(.*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/helm/helm/blob/d62bee21c2dd3ffcd647ae3718288b3760b7d421/internal/plugin/cache/cache.go",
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
        index: 9856usize,
        id: "3495878b975514d4",
        pattern: "^([a-zA-Z_]+)=(.*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/fstest/testserver/testserver.go",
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
        index: 9685usize,
        id: "3faa8f2ca03367ed",
        pattern: "^([0-9a-f]{4,}) (.*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/bin/not-in-stable.go",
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
        index: 16036usize,
        id: "f08b60ca1401f3c4",
        pattern: "^(\\d+)([dhwm])$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Servosity/msp-skills/blob/0fd316826d9993758a1c75863e03223c38bf1edb/skills/xero/cli/internal/cli/sync.go#L1393",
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
        index: 9760usize,
        id: "c2bd3f0fd11ff9ea",
        pattern: "^([^!<>=]+)([!<>=]+)(.+?)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/client-go/util/jsonpath/parser.go",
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
        index: 15931usize,
        id: "3f9ad2bca408d909",
        pattern: "^([\\d.]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Duncan-Ireri/nexus-shell/blob/33e037d9118aefafc8d0a9d48b53090713b442c1/core/cmd/nexus/commands_common.go#L242",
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
        index: 9950usize,
        id: "5e570233ce44b2c3",
        pattern: "^(\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/apiserver/pkg/endpoints/deprecation/deprecation.go",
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
        index: 15930usize,
        id: "1ced438abb090777",
        pattern: "^([\\d.]+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Duncan-Ireri/nexus-shell/blob/33e037d9118aefafc8d0a9d48b53090713b442c1/core/cmd/nexus/commands_common.go#L234",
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
        index: 9735usize,
        id: "95a906be70e8eea5",
        pattern: "^([\\w-]+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-delve/delve/blob/3b77598674c20a03bdfa41a5d0e3f42943d532ac/_fixtures/issue406.go",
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
        index: 9707usize,
        id: "a9ea4a89b7d192ba",
        pattern: "^([A-Za-z0-9_\\s]+)[:|\\s]+(\\d+)[%|\\s]+(.+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/smart/smart.go",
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
    fn setup_rust_b4016515585a1ff9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B4016515585A1FF9,
        GROUP_NAME,
        "count_rust_apis_v0alpha1_namespaces_que_b4016515585a1ff9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b4016515585a1ff9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b4016515585a1ff9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b4016515585a1ff9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b4016515585a1ff9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b4016515585a1ff9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b4016515585a1ff9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b4016515585a1ff9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b4016515585a1ff9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b4016515585a1ff9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b4016515585a1ff9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b4016515585a1ff9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b4016515585a1ff9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b4016515585a1ff9)]
    fn rust_b4016515585a1ff9(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b4016515585a1ff9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b4016515585a1ff9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B4016515585A1FF9,
        GROUP_NAME,
        "count_rust_apis_v0alpha1_namespaces_que_b4016515585a1ff9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b4016515585a1ff9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b4016515585a1ff9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b4016515585a1ff9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b4016515585a1ff9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b4016515585a1ff9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b4016515585a1ff9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b4016515585a1ff9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b4016515585a1ff9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b4016515585a1ff9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b4016515585a1ff9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b4016515585a1ff9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b4016515585a1ff9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b4016515585a1ff9)]
    fn reference_b4016515585a1ff9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b4016515585a1ff9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dc2a8ece65378a1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DC2A8ECE65378A1F, GROUP_NAME, "count_rust_m_s_s_dc2a8ece65378a1f")]
    #[bench::empty(args = (0usize), setup = setup_rust_dc2a8ece65378a1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dc2a8ece65378a1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dc2a8ece65378a1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dc2a8ece65378a1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dc2a8ece65378a1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dc2a8ece65378a1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dc2a8ece65378a1f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dc2a8ece65378a1f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dc2a8ece65378a1f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dc2a8ece65378a1f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dc2a8ece65378a1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dc2a8ece65378a1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dc2a8ece65378a1f)]
    fn rust_dc2a8ece65378a1f(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dc2a8ece65378a1f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dc2a8ece65378a1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DC2A8ECE65378A1F,
        GROUP_NAME,
        "count_rust_m_s_s_dc2a8ece65378a1f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dc2a8ece65378a1f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dc2a8ece65378a1f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dc2a8ece65378a1f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dc2a8ece65378a1f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dc2a8ece65378a1f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dc2a8ece65378a1f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dc2a8ece65378a1f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dc2a8ece65378a1f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dc2a8ece65378a1f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dc2a8ece65378a1f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dc2a8ece65378a1f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dc2a8ece65378a1f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dc2a8ece65378a1f)]
    fn reference_dc2a8ece65378a1f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dc2a8ece65378a1f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_43c4620cd1440487(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_43C4620CD1440487,
        GROUP_NAME,
        "count_rust_s_a_za_z_43c4620cd1440487"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_43c4620cd1440487)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_43c4620cd1440487)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_43c4620cd1440487)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_43c4620cd1440487)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_43c4620cd1440487)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_43c4620cd1440487)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_43c4620cd1440487)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_43c4620cd1440487)]
    #[bench::space_run(args = (8usize), setup = setup_rust_43c4620cd1440487)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_43c4620cd1440487)]
    #[bench::alternating(args = (10usize), setup = setup_rust_43c4620cd1440487)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_43c4620cd1440487)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_43c4620cd1440487)]
    fn rust_43c4620cd1440487(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_43c4620cd1440487"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_43c4620cd1440487(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_43C4620CD1440487,
        GROUP_NAME,
        "count_rust_s_a_za_z_43c4620cd1440487"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_43c4620cd1440487)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_43c4620cd1440487)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_43c4620cd1440487)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_43c4620cd1440487)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_43c4620cd1440487)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_43c4620cd1440487)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_43c4620cd1440487)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_43c4620cd1440487)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_43c4620cd1440487)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_43c4620cd1440487)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_43c4620cd1440487)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_43c4620cd1440487)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_43c4620cd1440487)]
    fn reference_43c4620cd1440487(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_43c4620cd1440487"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5b25089eb7b05916(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5B25089EB7B05916, GROUP_NAME, "count_rust_v_d_5b25089eb7b05916")]
    #[bench::empty(args = (0usize), setup = setup_rust_5b25089eb7b05916)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5b25089eb7b05916)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5b25089eb7b05916)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5b25089eb7b05916)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5b25089eb7b05916)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5b25089eb7b05916)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5b25089eb7b05916)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5b25089eb7b05916)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5b25089eb7b05916)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5b25089eb7b05916)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5b25089eb7b05916)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5b25089eb7b05916)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5b25089eb7b05916)]
    fn rust_5b25089eb7b05916(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5b25089eb7b05916"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5b25089eb7b05916(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5B25089EB7B05916,
        GROUP_NAME,
        "count_rust_v_d_5b25089eb7b05916"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5b25089eb7b05916)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5b25089eb7b05916)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5b25089eb7b05916)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5b25089eb7b05916)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5b25089eb7b05916)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5b25089eb7b05916)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5b25089eb7b05916)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5b25089eb7b05916)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5b25089eb7b05916)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5b25089eb7b05916)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5b25089eb7b05916)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5b25089eb7b05916)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5b25089eb7b05916)]
    fn reference_5b25089eb7b05916(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5b25089eb7b05916"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c9f45c05d135e6e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C9F45C05D135E6E8,
        GROUP_NAME,
        "count_rust_apis_scope_grafana_app_c9f45c05d135e6e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c9f45c05d135e6e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c9f45c05d135e6e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c9f45c05d135e6e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c9f45c05d135e6e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c9f45c05d135e6e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c9f45c05d135e6e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c9f45c05d135e6e8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c9f45c05d135e6e8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c9f45c05d135e6e8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c9f45c05d135e6e8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c9f45c05d135e6e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c9f45c05d135e6e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c9f45c05d135e6e8)]
    fn rust_c9f45c05d135e6e8(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c9f45c05d135e6e8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c9f45c05d135e6e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C9F45C05D135E6E8,
        GROUP_NAME,
        "count_rust_apis_scope_grafana_app_c9f45c05d135e6e8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c9f45c05d135e6e8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c9f45c05d135e6e8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c9f45c05d135e6e8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c9f45c05d135e6e8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c9f45c05d135e6e8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c9f45c05d135e6e8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c9f45c05d135e6e8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c9f45c05d135e6e8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c9f45c05d135e6e8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c9f45c05d135e6e8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c9f45c05d135e6e8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c9f45c05d135e6e8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c9f45c05d135e6e8)]
    fn reference_c9f45c05d135e6e8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c9f45c05d135e6e8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6196eb94f68c1d4b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6196EB94F68C1D4B,
        GROUP_NAME,
        "count_rust_apis_query_grafana_app_6196eb94f68c1d4b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6196eb94f68c1d4b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6196eb94f68c1d4b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6196eb94f68c1d4b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6196eb94f68c1d4b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6196eb94f68c1d4b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6196eb94f68c1d4b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6196eb94f68c1d4b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6196eb94f68c1d4b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6196eb94f68c1d4b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6196eb94f68c1d4b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6196eb94f68c1d4b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6196eb94f68c1d4b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6196eb94f68c1d4b)]
    fn rust_6196eb94f68c1d4b(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6196eb94f68c1d4b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6196eb94f68c1d4b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6196EB94F68C1D4B,
        GROUP_NAME,
        "count_rust_apis_query_grafana_app_6196eb94f68c1d4b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6196eb94f68c1d4b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6196eb94f68c1d4b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6196eb94f68c1d4b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6196eb94f68c1d4b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6196eb94f68c1d4b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6196eb94f68c1d4b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6196eb94f68c1d4b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6196eb94f68c1d4b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6196eb94f68c1d4b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6196eb94f68c1d4b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6196eb94f68c1d4b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6196eb94f68c1d4b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6196eb94f68c1d4b)]
    fn reference_6196eb94f68c1d4b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6196eb94f68c1d4b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8014df1b5995cd4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8014DF1B5995CD4D,
        GROUP_NAME,
        "count_rust_apis_query_grafana_app_8014df1b5995cd4d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8014df1b5995cd4d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8014df1b5995cd4d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8014df1b5995cd4d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8014df1b5995cd4d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8014df1b5995cd4d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8014df1b5995cd4d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8014df1b5995cd4d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8014df1b5995cd4d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8014df1b5995cd4d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8014df1b5995cd4d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8014df1b5995cd4d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8014df1b5995cd4d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8014df1b5995cd4d)]
    fn rust_8014df1b5995cd4d(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8014df1b5995cd4d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8014df1b5995cd4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8014DF1B5995CD4D,
        GROUP_NAME,
        "count_rust_apis_query_grafana_app_8014df1b5995cd4d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8014df1b5995cd4d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8014df1b5995cd4d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8014df1b5995cd4d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8014df1b5995cd4d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8014df1b5995cd4d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8014df1b5995cd4d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8014df1b5995cd4d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8014df1b5995cd4d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8014df1b5995cd4d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8014df1b5995cd4d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8014df1b5995cd4d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8014df1b5995cd4d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8014df1b5995cd4d)]
    fn reference_8014df1b5995cd4d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8014df1b5995cd4d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ab05d68549e39d7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AB05D68549E39D7F, GROUP_NAME, "count_rust_0_9_ab05d68549e39d7f")]
    #[bench::empty(args = (0usize), setup = setup_rust_ab05d68549e39d7f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ab05d68549e39d7f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ab05d68549e39d7f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ab05d68549e39d7f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ab05d68549e39d7f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ab05d68549e39d7f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ab05d68549e39d7f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ab05d68549e39d7f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ab05d68549e39d7f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ab05d68549e39d7f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ab05d68549e39d7f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ab05d68549e39d7f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ab05d68549e39d7f)]
    fn rust_ab05d68549e39d7f(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ab05d68549e39d7f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ab05d68549e39d7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AB05D68549E39D7F,
        GROUP_NAME,
        "count_rust_0_9_ab05d68549e39d7f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ab05d68549e39d7f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ab05d68549e39d7f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ab05d68549e39d7f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ab05d68549e39d7f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ab05d68549e39d7f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ab05d68549e39d7f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ab05d68549e39d7f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ab05d68549e39d7f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ab05d68549e39d7f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ab05d68549e39d7f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ab05d68549e39d7f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ab05d68549e39d7f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ab05d68549e39d7f)]
    fn reference_ab05d68549e39d7f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ab05d68549e39d7f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a6d8135c43789db8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A6D8135C43789DB8, GROUP_NAME, "count_rust_d_d_a6d8135c43789db8")]
    #[bench::empty(args = (0usize), setup = setup_rust_a6d8135c43789db8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a6d8135c43789db8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a6d8135c43789db8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a6d8135c43789db8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a6d8135c43789db8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a6d8135c43789db8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a6d8135c43789db8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a6d8135c43789db8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a6d8135c43789db8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a6d8135c43789db8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a6d8135c43789db8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a6d8135c43789db8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a6d8135c43789db8)]
    fn rust_a6d8135c43789db8(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a6d8135c43789db8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a6d8135c43789db8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A6D8135C43789DB8,
        GROUP_NAME,
        "count_rust_d_d_a6d8135c43789db8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a6d8135c43789db8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a6d8135c43789db8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a6d8135c43789db8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a6d8135c43789db8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a6d8135c43789db8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a6d8135c43789db8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a6d8135c43789db8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a6d8135c43789db8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a6d8135c43789db8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a6d8135c43789db8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a6d8135c43789db8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a6d8135c43789db8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a6d8135c43789db8)]
    fn reference_a6d8135c43789db8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a6d8135c43789db8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cbaf15ebbd3484b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CBAF15EBBD3484B2, GROUP_NAME, "count_rust_d_d_cbaf15ebbd3484b2")]
    #[bench::empty(args = (0usize), setup = setup_rust_cbaf15ebbd3484b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cbaf15ebbd3484b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cbaf15ebbd3484b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cbaf15ebbd3484b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cbaf15ebbd3484b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cbaf15ebbd3484b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cbaf15ebbd3484b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cbaf15ebbd3484b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cbaf15ebbd3484b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cbaf15ebbd3484b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cbaf15ebbd3484b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cbaf15ebbd3484b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cbaf15ebbd3484b2)]
    fn rust_cbaf15ebbd3484b2(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cbaf15ebbd3484b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cbaf15ebbd3484b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CBAF15EBBD3484B2,
        GROUP_NAME,
        "count_rust_d_d_cbaf15ebbd3484b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cbaf15ebbd3484b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cbaf15ebbd3484b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cbaf15ebbd3484b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cbaf15ebbd3484b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cbaf15ebbd3484b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cbaf15ebbd3484b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cbaf15ebbd3484b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cbaf15ebbd3484b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cbaf15ebbd3484b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cbaf15ebbd3484b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cbaf15ebbd3484b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cbaf15ebbd3484b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cbaf15ebbd3484b2)]
    fn reference_cbaf15ebbd3484b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cbaf15ebbd3484b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_18c133a8a1516a68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_18C133A8A1516A68,
        GROUP_NAME,
        "count_rust_d_d_d_d_18c133a8a1516a68"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_18c133a8a1516a68)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_18c133a8a1516a68)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_18c133a8a1516a68)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_18c133a8a1516a68)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_18c133a8a1516a68)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_18c133a8a1516a68)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_18c133a8a1516a68)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_18c133a8a1516a68)]
    #[bench::space_run(args = (8usize), setup = setup_rust_18c133a8a1516a68)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_18c133a8a1516a68)]
    #[bench::alternating(args = (10usize), setup = setup_rust_18c133a8a1516a68)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_18c133a8a1516a68)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_18c133a8a1516a68)]
    fn rust_18c133a8a1516a68(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_18c133a8a1516a68"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_18c133a8a1516a68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_18C133A8A1516A68,
        GROUP_NAME,
        "count_rust_d_d_d_d_18c133a8a1516a68"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_18c133a8a1516a68)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_18c133a8a1516a68)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_18c133a8a1516a68)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_18c133a8a1516a68)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_18c133a8a1516a68)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_18c133a8a1516a68)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_18c133a8a1516a68)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_18c133a8a1516a68)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_18c133a8a1516a68)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_18c133a8a1516a68)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_18c133a8a1516a68)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_18c133a8a1516a68)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_18c133a8a1516a68)]
    fn reference_18c133a8a1516a68(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_18c133a8a1516a68"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c523e773435389a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C523E773435389A2,
        GROUP_NAME,
        "count_rust_w_3_d_2_c523e773435389a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c523e773435389a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c523e773435389a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c523e773435389a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c523e773435389a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c523e773435389a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c523e773435389a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c523e773435389a2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c523e773435389a2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c523e773435389a2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c523e773435389a2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c523e773435389a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c523e773435389a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c523e773435389a2)]
    fn rust_c523e773435389a2(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c523e773435389a2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c523e773435389a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C523E773435389A2,
        GROUP_NAME,
        "count_rust_w_3_d_2_c523e773435389a2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c523e773435389a2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c523e773435389a2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c523e773435389a2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c523e773435389a2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c523e773435389a2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c523e773435389a2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c523e773435389a2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c523e773435389a2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c523e773435389a2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c523e773435389a2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c523e773435389a2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c523e773435389a2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c523e773435389a2)]
    fn reference_c523e773435389a2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c523e773435389a2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_632bd4f1d56707bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_632BD4F1D56707BB,
        GROUP_NAME,
        "count_rust_a_za_z0_9_632bd4f1d56707bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_632bd4f1d56707bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_632bd4f1d56707bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_632bd4f1d56707bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_632bd4f1d56707bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_632bd4f1d56707bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_632bd4f1d56707bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_632bd4f1d56707bb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_632bd4f1d56707bb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_632bd4f1d56707bb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_632bd4f1d56707bb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_632bd4f1d56707bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_632bd4f1d56707bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_632bd4f1d56707bb)]
    fn rust_632bd4f1d56707bb(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_632bd4f1d56707bb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_632bd4f1d56707bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_632BD4F1D56707BB,
        GROUP_NAME,
        "count_rust_a_za_z0_9_632bd4f1d56707bb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_632bd4f1d56707bb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_632bd4f1d56707bb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_632bd4f1d56707bb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_632bd4f1d56707bb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_632bd4f1d56707bb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_632bd4f1d56707bb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_632bd4f1d56707bb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_632bd4f1d56707bb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_632bd4f1d56707bb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_632bd4f1d56707bb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_632bd4f1d56707bb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_632bd4f1d56707bb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_632bd4f1d56707bb)]
    fn reference_632bd4f1d56707bb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_632bd4f1d56707bb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4c6c5b3b25ac491e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4C6C5B3B25AC491E,
        GROUP_NAME,
        "count_rust_disk_d_4c6c5b3b25ac491e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4c6c5b3b25ac491e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4c6c5b3b25ac491e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4c6c5b3b25ac491e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4c6c5b3b25ac491e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4c6c5b3b25ac491e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4c6c5b3b25ac491e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4c6c5b3b25ac491e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4c6c5b3b25ac491e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4c6c5b3b25ac491e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4c6c5b3b25ac491e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4c6c5b3b25ac491e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4c6c5b3b25ac491e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4c6c5b3b25ac491e)]
    fn rust_4c6c5b3b25ac491e(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4c6c5b3b25ac491e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4c6c5b3b25ac491e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4C6C5B3B25AC491E,
        GROUP_NAME,
        "count_rust_disk_d_4c6c5b3b25ac491e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4c6c5b3b25ac491e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4c6c5b3b25ac491e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4c6c5b3b25ac491e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4c6c5b3b25ac491e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4c6c5b3b25ac491e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4c6c5b3b25ac491e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4c6c5b3b25ac491e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4c6c5b3b25ac491e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4c6c5b3b25ac491e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4c6c5b3b25ac491e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4c6c5b3b25ac491e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4c6c5b3b25ac491e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4c6c5b3b25ac491e)]
    fn reference_4c6c5b3b25ac491e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4c6c5b3b25ac491e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_493edcb20a3c6476(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_493EDCB20A3C6476,
        GROUP_NAME,
        "count_rust_legacy_493edcb20a3c6476"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_493edcb20a3c6476)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_493edcb20a3c6476)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_493edcb20a3c6476)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_493edcb20a3c6476)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_493edcb20a3c6476)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_493edcb20a3c6476)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_493edcb20a3c6476)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_493edcb20a3c6476)]
    #[bench::space_run(args = (8usize), setup = setup_rust_493edcb20a3c6476)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_493edcb20a3c6476)]
    #[bench::alternating(args = (10usize), setup = setup_rust_493edcb20a3c6476)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_493edcb20a3c6476)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_493edcb20a3c6476)]
    fn rust_493edcb20a3c6476(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_493edcb20a3c6476"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_493edcb20a3c6476(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_493EDCB20A3C6476,
        GROUP_NAME,
        "count_rust_legacy_493edcb20a3c6476"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_493edcb20a3c6476)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_493edcb20a3c6476)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_493edcb20a3c6476)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_493edcb20a3c6476)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_493edcb20a3c6476)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_493edcb20a3c6476)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_493edcb20a3c6476)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_493edcb20a3c6476)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_493edcb20a3c6476)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_493edcb20a3c6476)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_493edcb20a3c6476)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_493edcb20a3c6476)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_493edcb20a3c6476)]
    fn reference_493edcb20a3c6476(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_493edcb20a3c6476"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ed775c2ca494bcf5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ED775C2CA494BCF5,
        GROUP_NAME,
        "count_rust_svg_height_d_ed775c2ca494bcf5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ed775c2ca494bcf5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ed775c2ca494bcf5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ed775c2ca494bcf5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ed775c2ca494bcf5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ed775c2ca494bcf5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ed775c2ca494bcf5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ed775c2ca494bcf5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ed775c2ca494bcf5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ed775c2ca494bcf5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ed775c2ca494bcf5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ed775c2ca494bcf5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ed775c2ca494bcf5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ed775c2ca494bcf5)]
    fn rust_ed775c2ca494bcf5(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ed775c2ca494bcf5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ed775c2ca494bcf5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ED775C2CA494BCF5,
        GROUP_NAME,
        "count_rust_svg_height_d_ed775c2ca494bcf5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ed775c2ca494bcf5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ed775c2ca494bcf5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ed775c2ca494bcf5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ed775c2ca494bcf5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ed775c2ca494bcf5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ed775c2ca494bcf5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ed775c2ca494bcf5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ed775c2ca494bcf5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ed775c2ca494bcf5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ed775c2ca494bcf5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ed775c2ca494bcf5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ed775c2ca494bcf5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ed775c2ca494bcf5)]
    fn reference_ed775c2ca494bcf5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ed775c2ca494bcf5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af80b5da559e0f30(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AF80B5DA559E0F30,
        GROUP_NAME,
        "count_rust_pattern_af80b5da559e0f30"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_af80b5da559e0f30)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af80b5da559e0f30)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af80b5da559e0f30)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af80b5da559e0f30)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af80b5da559e0f30)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af80b5da559e0f30)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af80b5da559e0f30)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af80b5da559e0f30)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af80b5da559e0f30)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af80b5da559e0f30)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af80b5da559e0f30)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af80b5da559e0f30)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af80b5da559e0f30)]
    fn rust_af80b5da559e0f30(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af80b5da559e0f30"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af80b5da559e0f30(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF80B5DA559E0F30,
        GROUP_NAME,
        "count_rust_pattern_af80b5da559e0f30"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af80b5da559e0f30)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af80b5da559e0f30)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af80b5da559e0f30)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af80b5da559e0f30)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af80b5da559e0f30)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af80b5da559e0f30)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af80b5da559e0f30)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af80b5da559e0f30)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af80b5da559e0f30)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af80b5da559e0f30)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af80b5da559e0f30)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af80b5da559e0f30)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af80b5da559e0f30)]
    fn reference_af80b5da559e0f30(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af80b5da559e0f30"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5cee6cbc3ca869f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5CEE6CBC3CA869F2,
        GROUP_NAME,
        "count_rust_s_0_9a_fa_5cee6cbc3ca869f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5cee6cbc3ca869f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5cee6cbc3ca869f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5cee6cbc3ca869f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5cee6cbc3ca869f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5cee6cbc3ca869f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5cee6cbc3ca869f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5cee6cbc3ca869f2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5cee6cbc3ca869f2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5cee6cbc3ca869f2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5cee6cbc3ca869f2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5cee6cbc3ca869f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5cee6cbc3ca869f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5cee6cbc3ca869f2)]
    fn rust_5cee6cbc3ca869f2(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5cee6cbc3ca869f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5cee6cbc3ca869f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5CEE6CBC3CA869F2,
        GROUP_NAME,
        "count_rust_s_0_9a_fa_5cee6cbc3ca869f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5cee6cbc3ca869f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5cee6cbc3ca869f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5cee6cbc3ca869f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5cee6cbc3ca869f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5cee6cbc3ca869f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5cee6cbc3ca869f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5cee6cbc3ca869f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5cee6cbc3ca869f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5cee6cbc3ca869f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5cee6cbc3ca869f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5cee6cbc3ca869f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5cee6cbc3ca869f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5cee6cbc3ca869f2)]
    fn reference_5cee6cbc3ca869f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5cee6cbc3ca869f2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9758db177e049d79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9758DB177E049D79,
        GROUP_NAME,
        "count_rust_a_za_z0_9_9758db177e049d79"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9758db177e049d79)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9758db177e049d79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9758db177e049d79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9758db177e049d79)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9758db177e049d79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9758db177e049d79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9758db177e049d79)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9758db177e049d79)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9758db177e049d79)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9758db177e049d79)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9758db177e049d79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9758db177e049d79)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9758db177e049d79)]
    fn rust_9758db177e049d79(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9758db177e049d79"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9758db177e049d79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9758DB177E049D79,
        GROUP_NAME,
        "count_rust_a_za_z0_9_9758db177e049d79"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9758db177e049d79)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9758db177e049d79)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9758db177e049d79)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9758db177e049d79)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9758db177e049d79)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9758db177e049d79)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9758db177e049d79)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9758db177e049d79)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9758db177e049d79)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9758db177e049d79)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9758db177e049d79)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9758db177e049d79)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9758db177e049d79)]
    fn reference_9758db177e049d79(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9758db177e049d79"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b25aacbdbde59660(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B25AACBDBDE59660,
        GROUP_NAME,
        "count_rust_a_za_z0_9_b25aacbdbde59660"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b25aacbdbde59660)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b25aacbdbde59660)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b25aacbdbde59660)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b25aacbdbde59660)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b25aacbdbde59660)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b25aacbdbde59660)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b25aacbdbde59660)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b25aacbdbde59660)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b25aacbdbde59660)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b25aacbdbde59660)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b25aacbdbde59660)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b25aacbdbde59660)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b25aacbdbde59660)]
    fn rust_b25aacbdbde59660(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b25aacbdbde59660"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b25aacbdbde59660(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B25AACBDBDE59660,
        GROUP_NAME,
        "count_rust_a_za_z0_9_b25aacbdbde59660"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b25aacbdbde59660)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b25aacbdbde59660)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b25aacbdbde59660)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b25aacbdbde59660)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b25aacbdbde59660)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b25aacbdbde59660)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b25aacbdbde59660)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b25aacbdbde59660)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b25aacbdbde59660)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b25aacbdbde59660)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b25aacbdbde59660)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b25aacbdbde59660)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b25aacbdbde59660)]
    fn reference_b25aacbdbde59660(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b25aacbdbde59660"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_323d2a4534699ab5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_323D2A4534699AB5,
        GROUP_NAME,
        "count_rust_pattern_323d2a4534699ab5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_323d2a4534699ab5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_323d2a4534699ab5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_323d2a4534699ab5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_323d2a4534699ab5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_323d2a4534699ab5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_323d2a4534699ab5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_323d2a4534699ab5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_323d2a4534699ab5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_323d2a4534699ab5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_323d2a4534699ab5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_323d2a4534699ab5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_323d2a4534699ab5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_323d2a4534699ab5)]
    fn rust_323d2a4534699ab5(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_323d2a4534699ab5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_323d2a4534699ab5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_323D2A4534699AB5,
        GROUP_NAME,
        "count_rust_pattern_323d2a4534699ab5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_323d2a4534699ab5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_323d2a4534699ab5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_323d2a4534699ab5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_323d2a4534699ab5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_323d2a4534699ab5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_323d2a4534699ab5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_323d2a4534699ab5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_323d2a4534699ab5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_323d2a4534699ab5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_323d2a4534699ab5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_323d2a4534699ab5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_323d2a4534699ab5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_323d2a4534699ab5)]
    fn reference_323d2a4534699ab5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_323d2a4534699ab5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ad888e9d6c174d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5AD888E9D6C174D6, GROUP_NAME, "count_rust_t_s_5ad888e9d6c174d6")]
    #[bench::empty(args = (0usize), setup = setup_rust_5ad888e9d6c174d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ad888e9d6c174d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ad888e9d6c174d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ad888e9d6c174d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ad888e9d6c174d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ad888e9d6c174d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ad888e9d6c174d6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ad888e9d6c174d6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ad888e9d6c174d6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ad888e9d6c174d6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ad888e9d6c174d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ad888e9d6c174d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ad888e9d6c174d6)]
    fn rust_5ad888e9d6c174d6(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ad888e9d6c174d6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ad888e9d6c174d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5AD888E9D6C174D6,
        GROUP_NAME,
        "count_rust_t_s_5ad888e9d6c174d6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ad888e9d6c174d6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ad888e9d6c174d6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ad888e9d6c174d6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ad888e9d6c174d6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ad888e9d6c174d6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ad888e9d6c174d6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ad888e9d6c174d6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ad888e9d6c174d6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ad888e9d6c174d6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ad888e9d6c174d6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ad888e9d6c174d6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ad888e9d6c174d6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ad888e9d6c174d6)]
    fn reference_5ad888e9d6c174d6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ad888e9d6c174d6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_77070e283e1f562d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_77070E283E1F562D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_77070e283e1f562d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_77070e283e1f562d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_77070e283e1f562d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_77070e283e1f562d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_77070e283e1f562d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_77070e283e1f562d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_77070e283e1f562d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_77070e283e1f562d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_77070e283e1f562d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_77070e283e1f562d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_77070e283e1f562d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_77070e283e1f562d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_77070e283e1f562d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_77070e283e1f562d)]
    fn rust_77070e283e1f562d(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_77070e283e1f562d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_77070e283e1f562d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_77070E283E1F562D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_77070e283e1f562d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_77070e283e1f562d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_77070e283e1f562d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_77070e283e1f562d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_77070e283e1f562d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_77070e283e1f562d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_77070e283e1f562d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_77070e283e1f562d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_77070e283e1f562d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_77070e283e1f562d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_77070e283e1f562d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_77070e283e1f562d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_77070e283e1f562d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_77070e283e1f562d)]
    fn reference_77070e283e1f562d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_77070e283e1f562d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3495878b975514d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3495878B975514D4,
        GROUP_NAME,
        "count_rust_a_za_z_3495878b975514d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3495878b975514d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3495878b975514d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3495878b975514d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3495878b975514d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3495878b975514d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3495878b975514d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3495878b975514d4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3495878b975514d4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3495878b975514d4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3495878b975514d4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3495878b975514d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3495878b975514d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3495878b975514d4)]
    fn rust_3495878b975514d4(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3495878b975514d4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3495878b975514d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3495878B975514D4,
        GROUP_NAME,
        "count_rust_a_za_z_3495878b975514d4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3495878b975514d4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3495878b975514d4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3495878b975514d4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3495878b975514d4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3495878b975514d4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3495878b975514d4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3495878b975514d4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3495878b975514d4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3495878b975514d4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3495878b975514d4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3495878b975514d4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3495878b975514d4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3495878b975514d4)]
    fn reference_3495878b975514d4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3495878b975514d4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3faa8f2ca03367ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3FAA8F2CA03367ED,
        GROUP_NAME,
        "count_rust_0_9a_f_4_3faa8f2ca03367ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3faa8f2ca03367ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3faa8f2ca03367ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3faa8f2ca03367ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3faa8f2ca03367ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3faa8f2ca03367ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3faa8f2ca03367ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3faa8f2ca03367ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3faa8f2ca03367ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3faa8f2ca03367ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3faa8f2ca03367ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3faa8f2ca03367ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3faa8f2ca03367ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3faa8f2ca03367ed)]
    fn rust_3faa8f2ca03367ed(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3faa8f2ca03367ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3faa8f2ca03367ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3FAA8F2CA03367ED,
        GROUP_NAME,
        "count_rust_0_9a_f_4_3faa8f2ca03367ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3faa8f2ca03367ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3faa8f2ca03367ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3faa8f2ca03367ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3faa8f2ca03367ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3faa8f2ca03367ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3faa8f2ca03367ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3faa8f2ca03367ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3faa8f2ca03367ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3faa8f2ca03367ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3faa8f2ca03367ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3faa8f2ca03367ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3faa8f2ca03367ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3faa8f2ca03367ed)]
    fn reference_3faa8f2ca03367ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3faa8f2ca03367ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f08b60ca1401f3c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F08B60CA1401F3C4,
        GROUP_NAME,
        "count_rust_d_dhwm_f08b60ca1401f3c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f08b60ca1401f3c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f08b60ca1401f3c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f08b60ca1401f3c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f08b60ca1401f3c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f08b60ca1401f3c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f08b60ca1401f3c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f08b60ca1401f3c4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f08b60ca1401f3c4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f08b60ca1401f3c4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f08b60ca1401f3c4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f08b60ca1401f3c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f08b60ca1401f3c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f08b60ca1401f3c4)]
    fn rust_f08b60ca1401f3c4(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f08b60ca1401f3c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f08b60ca1401f3c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F08B60CA1401F3C4,
        GROUP_NAME,
        "count_rust_d_dhwm_f08b60ca1401f3c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f08b60ca1401f3c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f08b60ca1401f3c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f08b60ca1401f3c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f08b60ca1401f3c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f08b60ca1401f3c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f08b60ca1401f3c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f08b60ca1401f3c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f08b60ca1401f3c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f08b60ca1401f3c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f08b60ca1401f3c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f08b60ca1401f3c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f08b60ca1401f3c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f08b60ca1401f3c4)]
    fn reference_f08b60ca1401f3c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f08b60ca1401f3c4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c2bd3f0fd11ff9ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C2BD3F0FD11FF9EA,
        GROUP_NAME,
        "count_rust_pattern_c2bd3f0fd11ff9ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c2bd3f0fd11ff9ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c2bd3f0fd11ff9ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c2bd3f0fd11ff9ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c2bd3f0fd11ff9ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c2bd3f0fd11ff9ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c2bd3f0fd11ff9ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c2bd3f0fd11ff9ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c2bd3f0fd11ff9ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c2bd3f0fd11ff9ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c2bd3f0fd11ff9ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c2bd3f0fd11ff9ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c2bd3f0fd11ff9ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c2bd3f0fd11ff9ea)]
    fn rust_c2bd3f0fd11ff9ea(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c2bd3f0fd11ff9ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c2bd3f0fd11ff9ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C2BD3F0FD11FF9EA,
        GROUP_NAME,
        "count_rust_pattern_c2bd3f0fd11ff9ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c2bd3f0fd11ff9ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c2bd3f0fd11ff9ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c2bd3f0fd11ff9ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c2bd3f0fd11ff9ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c2bd3f0fd11ff9ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c2bd3f0fd11ff9ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c2bd3f0fd11ff9ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c2bd3f0fd11ff9ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c2bd3f0fd11ff9ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c2bd3f0fd11ff9ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c2bd3f0fd11ff9ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c2bd3f0fd11ff9ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c2bd3f0fd11ff9ea)]
    fn reference_c2bd3f0fd11ff9ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c2bd3f0fd11ff9ea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3f9ad2bca408d909(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3F9AD2BCA408D909, GROUP_NAME, "count_rust_d_3f9ad2bca408d909")]
    #[bench::empty(args = (0usize), setup = setup_rust_3f9ad2bca408d909)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3f9ad2bca408d909)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3f9ad2bca408d909)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3f9ad2bca408d909)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3f9ad2bca408d909)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3f9ad2bca408d909)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3f9ad2bca408d909)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3f9ad2bca408d909)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3f9ad2bca408d909)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3f9ad2bca408d909)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3f9ad2bca408d909)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3f9ad2bca408d909)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3f9ad2bca408d909)]
    fn rust_3f9ad2bca408d909(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3f9ad2bca408d909"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f9ad2bca408d909(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F9AD2BCA408D909,
        GROUP_NAME,
        "count_rust_d_3f9ad2bca408d909"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f9ad2bca408d909)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f9ad2bca408d909)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f9ad2bca408d909)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f9ad2bca408d909)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f9ad2bca408d909)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f9ad2bca408d909)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f9ad2bca408d909)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f9ad2bca408d909)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f9ad2bca408d909)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f9ad2bca408d909)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f9ad2bca408d909)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f9ad2bca408d909)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f9ad2bca408d909)]
    fn reference_3f9ad2bca408d909(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f9ad2bca408d909"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e570233ce44b2c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5E570233CE44B2C3, GROUP_NAME, "count_rust_d_5e570233ce44b2c3")]
    #[bench::empty(args = (0usize), setup = setup_rust_5e570233ce44b2c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e570233ce44b2c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e570233ce44b2c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e570233ce44b2c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e570233ce44b2c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e570233ce44b2c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e570233ce44b2c3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e570233ce44b2c3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e570233ce44b2c3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e570233ce44b2c3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e570233ce44b2c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e570233ce44b2c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e570233ce44b2c3)]
    fn rust_5e570233ce44b2c3(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e570233ce44b2c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e570233ce44b2c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E570233CE44B2C3,
        GROUP_NAME,
        "count_rust_d_5e570233ce44b2c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e570233ce44b2c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e570233ce44b2c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e570233ce44b2c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e570233ce44b2c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e570233ce44b2c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e570233ce44b2c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e570233ce44b2c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e570233ce44b2c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e570233ce44b2c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e570233ce44b2c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e570233ce44b2c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e570233ce44b2c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e570233ce44b2c3)]
    fn reference_5e570233ce44b2c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e570233ce44b2c3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1ced438abb090777(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1CED438ABB090777, GROUP_NAME, "count_rust_d_1ced438abb090777")]
    #[bench::empty(args = (0usize), setup = setup_rust_1ced438abb090777)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1ced438abb090777)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1ced438abb090777)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1ced438abb090777)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1ced438abb090777)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1ced438abb090777)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1ced438abb090777)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1ced438abb090777)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1ced438abb090777)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1ced438abb090777)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1ced438abb090777)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1ced438abb090777)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1ced438abb090777)]
    fn rust_1ced438abb090777(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1ced438abb090777"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1ced438abb090777(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1CED438ABB090777,
        GROUP_NAME,
        "count_rust_d_1ced438abb090777"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1ced438abb090777)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1ced438abb090777)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1ced438abb090777)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1ced438abb090777)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1ced438abb090777)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1ced438abb090777)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1ced438abb090777)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1ced438abb090777)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1ced438abb090777)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1ced438abb090777)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1ced438abb090777)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1ced438abb090777)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1ced438abb090777)]
    fn reference_1ced438abb090777(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1ced438abb090777"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_95a906be70e8eea5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_95A906BE70E8EEA5, GROUP_NAME, "count_rust_w_95a906be70e8eea5")]
    #[bench::empty(args = (0usize), setup = setup_rust_95a906be70e8eea5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_95a906be70e8eea5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_95a906be70e8eea5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_95a906be70e8eea5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_95a906be70e8eea5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_95a906be70e8eea5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_95a906be70e8eea5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_95a906be70e8eea5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_95a906be70e8eea5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_95a906be70e8eea5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_95a906be70e8eea5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_95a906be70e8eea5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_95a906be70e8eea5)]
    fn rust_95a906be70e8eea5(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_95a906be70e8eea5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_95a906be70e8eea5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_95A906BE70E8EEA5,
        GROUP_NAME,
        "count_rust_w_95a906be70e8eea5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_95a906be70e8eea5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_95a906be70e8eea5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_95a906be70e8eea5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_95a906be70e8eea5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_95a906be70e8eea5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_95a906be70e8eea5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_95a906be70e8eea5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_95a906be70e8eea5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_95a906be70e8eea5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_95a906be70e8eea5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_95a906be70e8eea5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_95a906be70e8eea5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_95a906be70e8eea5)]
    fn reference_95a906be70e8eea5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_95a906be70e8eea5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a9ea4a89b7d192ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A9EA4A89B7D192BA,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a9ea4a89b7d192ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a9ea4a89b7d192ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a9ea4a89b7d192ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a9ea4a89b7d192ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a9ea4a89b7d192ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a9ea4a89b7d192ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a9ea4a89b7d192ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a9ea4a89b7d192ba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a9ea4a89b7d192ba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a9ea4a89b7d192ba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a9ea4a89b7d192ba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a9ea4a89b7d192ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a9ea4a89b7d192ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a9ea4a89b7d192ba)]
    fn rust_a9ea4a89b7d192ba(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a9ea4a89b7d192ba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a9ea4a89b7d192ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A9EA4A89B7D192BA,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a9ea4a89b7d192ba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a9ea4a89b7d192ba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a9ea4a89b7d192ba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a9ea4a89b7d192ba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a9ea4a89b7d192ba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a9ea4a89b7d192ba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a9ea4a89b7d192ba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a9ea4a89b7d192ba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a9ea4a89b7d192ba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a9ea4a89b7d192ba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a9ea4a89b7d192ba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a9ea4a89b7d192ba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a9ea4a89b7d192ba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a9ea4a89b7d192ba)]
    fn reference_a9ea4a89b7d192ba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a9ea4a89b7d192ba"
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
                criterion::BenchmarkId::new(RUST_B4016515585A1FF9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b4016515585a1ff9(regime);
                    bencher.iter(|| rust_b4016515585a1ff9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B4016515585A1FF9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b4016515585a1ff9(regime);
                    bencher.iter(|| reference_b4016515585a1ff9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DC2A8ECE65378A1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dc2a8ece65378a1f(regime);
                    bencher.iter(|| rust_dc2a8ece65378a1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DC2A8ECE65378A1F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dc2a8ece65378a1f(regime);
                    bencher.iter(|| reference_dc2a8ece65378a1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_43C4620CD1440487.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_43c4620cd1440487(regime);
                    bencher.iter(|| rust_43c4620cd1440487(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_43C4620CD1440487.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_43c4620cd1440487(regime);
                    bencher.iter(|| reference_43c4620cd1440487(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5B25089EB7B05916.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5b25089eb7b05916(regime);
                    bencher.iter(|| rust_5b25089eb7b05916(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5B25089EB7B05916.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5b25089eb7b05916(regime);
                    bencher.iter(|| reference_5b25089eb7b05916(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C9F45C05D135E6E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c9f45c05d135e6e8(regime);
                    bencher.iter(|| rust_c9f45c05d135e6e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C9F45C05D135E6E8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c9f45c05d135e6e8(regime);
                    bencher.iter(|| reference_c9f45c05d135e6e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6196EB94F68C1D4B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6196eb94f68c1d4b(regime);
                    bencher.iter(|| rust_6196eb94f68c1d4b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6196EB94F68C1D4B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6196eb94f68c1d4b(regime);
                    bencher.iter(|| reference_6196eb94f68c1d4b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8014DF1B5995CD4D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8014df1b5995cd4d(regime);
                    bencher.iter(|| rust_8014df1b5995cd4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8014DF1B5995CD4D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8014df1b5995cd4d(regime);
                    bencher.iter(|| reference_8014df1b5995cd4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AB05D68549E39D7F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ab05d68549e39d7f(regime);
                    bencher.iter(|| rust_ab05d68549e39d7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AB05D68549E39D7F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ab05d68549e39d7f(regime);
                    bencher.iter(|| reference_ab05d68549e39d7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A6D8135C43789DB8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a6d8135c43789db8(regime);
                    bencher.iter(|| rust_a6d8135c43789db8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A6D8135C43789DB8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a6d8135c43789db8(regime);
                    bencher.iter(|| reference_a6d8135c43789db8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CBAF15EBBD3484B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cbaf15ebbd3484b2(regime);
                    bencher.iter(|| rust_cbaf15ebbd3484b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CBAF15EBBD3484B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cbaf15ebbd3484b2(regime);
                    bencher.iter(|| reference_cbaf15ebbd3484b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_18C133A8A1516A68.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_18c133a8a1516a68(regime);
                    bencher.iter(|| rust_18c133a8a1516a68(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_18C133A8A1516A68.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_18c133a8a1516a68(regime);
                    bencher.iter(|| reference_18c133a8a1516a68(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C523E773435389A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c523e773435389a2(regime);
                    bencher.iter(|| rust_c523e773435389a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C523E773435389A2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c523e773435389a2(regime);
                    bencher.iter(|| reference_c523e773435389a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_632BD4F1D56707BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_632bd4f1d56707bb(regime);
                    bencher.iter(|| rust_632bd4f1d56707bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_632BD4F1D56707BB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_632bd4f1d56707bb(regime);
                    bencher.iter(|| reference_632bd4f1d56707bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4C6C5B3B25AC491E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4c6c5b3b25ac491e(regime);
                    bencher.iter(|| rust_4c6c5b3b25ac491e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4C6C5B3B25AC491E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4c6c5b3b25ac491e(regime);
                    bencher.iter(|| reference_4c6c5b3b25ac491e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_493EDCB20A3C6476.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_493edcb20a3c6476(regime);
                    bencher.iter(|| rust_493edcb20a3c6476(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_493EDCB20A3C6476.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_493edcb20a3c6476(regime);
                    bencher.iter(|| reference_493edcb20a3c6476(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ED775C2CA494BCF5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ed775c2ca494bcf5(regime);
                    bencher.iter(|| rust_ed775c2ca494bcf5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ED775C2CA494BCF5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ed775c2ca494bcf5(regime);
                    bencher.iter(|| reference_ed775c2ca494bcf5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF80B5DA559E0F30.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af80b5da559e0f30(regime);
                    bencher.iter(|| rust_af80b5da559e0f30(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF80B5DA559E0F30.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af80b5da559e0f30(regime);
                    bencher.iter(|| reference_af80b5da559e0f30(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5CEE6CBC3CA869F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5cee6cbc3ca869f2(regime);
                    bencher.iter(|| rust_5cee6cbc3ca869f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5CEE6CBC3CA869F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5cee6cbc3ca869f2(regime);
                    bencher.iter(|| reference_5cee6cbc3ca869f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9758DB177E049D79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9758db177e049d79(regime);
                    bencher.iter(|| rust_9758db177e049d79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9758DB177E049D79.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9758db177e049d79(regime);
                    bencher.iter(|| reference_9758db177e049d79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B25AACBDBDE59660.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b25aacbdbde59660(regime);
                    bencher.iter(|| rust_b25aacbdbde59660(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B25AACBDBDE59660.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b25aacbdbde59660(regime);
                    bencher.iter(|| reference_b25aacbdbde59660(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_323D2A4534699AB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_323d2a4534699ab5(regime);
                    bencher.iter(|| rust_323d2a4534699ab5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_323D2A4534699AB5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_323d2a4534699ab5(regime);
                    bencher.iter(|| reference_323d2a4534699ab5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5AD888E9D6C174D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ad888e9d6c174d6(regime);
                    bencher.iter(|| rust_5ad888e9d6c174d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5AD888E9D6C174D6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ad888e9d6c174d6(regime);
                    bencher.iter(|| reference_5ad888e9d6c174d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_77070E283E1F562D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_77070e283e1f562d(regime);
                    bencher.iter(|| rust_77070e283e1f562d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_77070E283E1F562D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_77070e283e1f562d(regime);
                    bencher.iter(|| reference_77070e283e1f562d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3495878B975514D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3495878b975514d4(regime);
                    bencher.iter(|| rust_3495878b975514d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3495878B975514D4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3495878b975514d4(regime);
                    bencher.iter(|| reference_3495878b975514d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3FAA8F2CA03367ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3faa8f2ca03367ed(regime);
                    bencher.iter(|| rust_3faa8f2ca03367ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3FAA8F2CA03367ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3faa8f2ca03367ed(regime);
                    bencher.iter(|| reference_3faa8f2ca03367ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F08B60CA1401F3C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f08b60ca1401f3c4(regime);
                    bencher.iter(|| rust_f08b60ca1401f3c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F08B60CA1401F3C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f08b60ca1401f3c4(regime);
                    bencher.iter(|| reference_f08b60ca1401f3c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C2BD3F0FD11FF9EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c2bd3f0fd11ff9ea(regime);
                    bencher.iter(|| rust_c2bd3f0fd11ff9ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C2BD3F0FD11FF9EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c2bd3f0fd11ff9ea(regime);
                    bencher.iter(|| reference_c2bd3f0fd11ff9ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3F9AD2BCA408D909.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3f9ad2bca408d909(regime);
                    bencher.iter(|| rust_3f9ad2bca408d909(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F9AD2BCA408D909.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f9ad2bca408d909(regime);
                    bencher.iter(|| reference_3f9ad2bca408d909(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E570233CE44B2C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e570233ce44b2c3(regime);
                    bencher.iter(|| rust_5e570233ce44b2c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E570233CE44B2C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e570233ce44b2c3(regime);
                    bencher.iter(|| reference_5e570233ce44b2c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1CED438ABB090777.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1ced438abb090777(regime);
                    bencher.iter(|| rust_1ced438abb090777(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1CED438ABB090777.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1ced438abb090777(regime);
                    bencher.iter(|| reference_1ced438abb090777(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_95A906BE70E8EEA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_95a906be70e8eea5(regime);
                    bencher.iter(|| rust_95a906be70e8eea5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_95A906BE70E8EEA5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_95a906be70e8eea5(regime);
                    bencher.iter(|| reference_95a906be70e8eea5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A9EA4A89B7D192BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a9ea4a89b7d192ba(regime);
                    bencher.iter(|| rust_a9ea4a89b7d192ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A9EA4A89B7D192BA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a9ea4a89b7d192ba(regime);
                    bencher.iter(|| reference_a9ea4a89b7d192ba(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_B4016515585A1FF9 , REFERENCE_B4016515585A1FF9 , RUST_DC2A8ECE65378A1F , REFERENCE_DC2A8ECE65378A1F , RUST_43C4620CD1440487 , REFERENCE_43C4620CD1440487 , RUST_5B25089EB7B05916 , REFERENCE_5B25089EB7B05916 , RUST_C9F45C05D135E6E8 , REFERENCE_C9F45C05D135E6E8 , RUST_6196EB94F68C1D4B , REFERENCE_6196EB94F68C1D4B , RUST_8014DF1B5995CD4D , REFERENCE_8014DF1B5995CD4D , RUST_AB05D68549E39D7F , REFERENCE_AB05D68549E39D7F , RUST_A6D8135C43789DB8 , REFERENCE_A6D8135C43789DB8 , RUST_CBAF15EBBD3484B2 , REFERENCE_CBAF15EBBD3484B2 , RUST_18C133A8A1516A68 , REFERENCE_18C133A8A1516A68 , RUST_C523E773435389A2 , REFERENCE_C523E773435389A2 , RUST_632BD4F1D56707BB , REFERENCE_632BD4F1D56707BB , RUST_4C6C5B3B25AC491E , REFERENCE_4C6C5B3B25AC491E , RUST_493EDCB20A3C6476 , REFERENCE_493EDCB20A3C6476 , RUST_ED775C2CA494BCF5 , REFERENCE_ED775C2CA494BCF5 , RUST_AF80B5DA559E0F30 , REFERENCE_AF80B5DA559E0F30 , RUST_5CEE6CBC3CA869F2 , REFERENCE_5CEE6CBC3CA869F2 , RUST_9758DB177E049D79 , REFERENCE_9758DB177E049D79 , RUST_B25AACBDBDE59660 , REFERENCE_B25AACBDBDE59660 , RUST_323D2A4534699AB5 , REFERENCE_323D2A4534699AB5 , RUST_5AD888E9D6C174D6 , REFERENCE_5AD888E9D6C174D6 , RUST_77070E283E1F562D , REFERENCE_77070E283E1F562D , RUST_3495878B975514D4 , REFERENCE_3495878B975514D4 , RUST_3FAA8F2CA03367ED , REFERENCE_3FAA8F2CA03367ED , RUST_F08B60CA1401F3C4 , REFERENCE_F08B60CA1401F3C4 , RUST_C2BD3F0FD11FF9EA , REFERENCE_C2BD3F0FD11FF9EA , RUST_3F9AD2BCA408D909 , REFERENCE_3F9AD2BCA408D909 , RUST_5E570233CE44B2C3 , REFERENCE_5E570233CE44B2C3 , RUST_1CED438ABB090777 , REFERENCE_1CED438ABB090777 , RUST_95A906BE70E8EEA5 , REFERENCE_95A906BE70E8EEA5 , RUST_A9EA4A89B7D192BA , REFERENCE_A9EA4A89B7D192BA] , } , } ,);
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
