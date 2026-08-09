//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_class_unicode_000";
regexity::regex!(Native0, "([^\\\\]),", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "([^\\\\]),", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(?i)all rights reserved", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(?i)all rights reserved", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\d.\\d.\\d", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\d.\\d.\\d", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\sbrew@", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\sbrew@", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "[^\\x1b]\\x1b\\\\", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "[^\\x1b]\\x1b\\\\", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\sports@freebsd", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\sports@freebsd", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "\\sreproducible-build@Catfriend1-syncthing-android",
    dialect = Go
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "\\sreproducible-build@Catfriend1-syncthing-android",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\ssyncthing@archlinux", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\ssyncthing@archlinux", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\sdebian@github\\.syncthing\\.net", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\sdebian@github\\.syncthing\\.net", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\steamcity@build\\.syncthing\\.net", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\steamcity@build\\.syncthing\\.net", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\snix@nix", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\snix@nix", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\sdocker@syncthing\\.net", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\sdocker@syncthing\\.net", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "\\sreproducible-build@nel0x-syncthing-android-gplay",
    dialect = Go
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "\\sreproducible-build@nel0x-syncthing-android-gplay",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\svagrant@bookworm", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\svagrant@bookworm", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\w://", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\w://", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\sjenkins@build\\.syncthing\\.net", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\sjenkins@build\\.syncthing\\.net", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "\\sandroid-builder@github\\.syncthing\\.net",
    dialect = Go
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "\\sandroid-builder@github\\.syncthing\\.net",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\sroot@buildkitsandbox", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\sroot@buildkitsandbox", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\sdeb@build\\.syncthing\\.net", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\sdeb@build\\.syncthing\\.net", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "\\sbuilder@github\\.syncthing\\.net",
    dialect = Go
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "\\sbuilder@github\\.syncthing\\.net",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\svagrant@bullseye", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\svagrant@bullseye", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\sdocker@build.syncthing\\.net", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\sdocker@build.syncthing\\.net", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\sdocker@github.syncthing\\.net", dialect = Go);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\sdocker@github.syncthing\\.net", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "upgradeStatus = (\\d)", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "upgradeStatus = (\\d)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\$\\d", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\$\\d", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "personal.[nusi]", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "personal.[nusi]", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "(?i)<svg", dialect = Go);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "(?i)<svg", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "Cannot modify allocated ranges in CreateConnection. Please use UpdateConnection",
    dialect = Go
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "Cannot modify allocated ranges in CreateConnection. Please use UpdateConnection",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "rancherKubernetesEngineConfig.privateRegistries[[0-9]+].password",
    dialect = Go
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "rancherKubernetesEngineConfig.privateRegistries[[0-9]+].password",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "-r\\d007\\d", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "-r\\d007\\d", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "[^(\\w/.)]", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "[^(\\w/.)]", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "\\p{Han}|\\p{Hangul}|\\p{Hiragana}|\\p{Katakana}",
    dialect = Go
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "\\p{Han}|\\p{Hangul}|\\p{Hiragana}|\\p{Katakana}",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2515usize,
        id: "7bbf9cd4db1d2e94",
        pattern: "([^\\\\]),",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/pkg/apis/application/v1alpha1/types.go",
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
        index: 1586usize,
        id: "0b56ba022a866ea4",
        pattern: "(?i)all rights reserved",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/script/copyrights.go",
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
        index: 8041usize,
        id: "159699df8dc05d55",
        pattern: "\\d.\\d.\\d",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/rethinkdb/rethinkdb_server.go",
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
        index: 8347usize,
        id: "27d8ccc3f2a52a54",
        pattern: "\\sbrew@",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/cmd/infra/ursrv/serve/serve.go",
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
        index: 6036usize,
        id: "36049e91e4a07b55",
        pattern: "[^\\x1b]\\x1b\\\\",
        engine: "Go regexp (RE2)",
        url: "https://github.com/junegunn/fzf/blob/f7ae439ff5b2f8298716d39783a546db793b0625/src/terminal.go",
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
        index: 8360usize,
        id: "38aa4c49299e4433",
        pattern: "\\sports@freebsd",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/cmd/infra/ursrv/serve/serve.go",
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
        index: 8361usize,
        id: "3f96cb8e3d4fcb5e",
        pattern: "\\sreproducible-build@Catfriend1-syncthing-android",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/cmd/infra/ursrv/serve/serve.go",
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
        index: 8364usize,
        id: "46c03862a84342bf",
        pattern: "\\ssyncthing@archlinux",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/cmd/infra/ursrv/serve/serve.go",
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
        index: 8351usize,
        id: "47e9f5d54ba8b4a0",
        pattern: "\\sdebian@github\\.syncthing\\.net",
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
        index: 8365usize,
        id: "6c5d5a5d202ad7d2",
        pattern: "\\steamcity@build\\.syncthing\\.net",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/cmd/infra/ursrv/serve/serve.go",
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
        index: 8358usize,
        id: "716ec9ad4ebbba5c",
        pattern: "\\snix@nix",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/cmd/infra/ursrv/serve/serve.go",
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
        index: 8354usize,
        id: "842ce228794b3022",
        pattern: "\\sdocker@syncthing\\.net",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/cmd/infra/ursrv/serve/serve.go",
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
        index: 8362usize,
        id: "9f4388d1c6d66a9a",
        pattern: "\\sreproducible-build@nel0x-syncthing-android-gplay",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/cmd/infra/ursrv/serve/serve.go",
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
        index: 8367usize,
        id: "a3118c21b601815d",
        pattern: "\\svagrant@bookworm",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/cmd/infra/ursrv/serve/serve.go",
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
        index: 8394usize,
        id: "a330f96ea71940a0",
        pattern: "\\w://",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/http_listener_v2/http_listener_v2.go",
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
        index: 8355usize,
        id: "aa1425bf2717c43e",
        pattern: "\\sjenkins@build\\.syncthing\\.net",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/cmd/infra/ursrv/serve/serve.go",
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
        index: 8346usize,
        id: "aaf7556d613bc4a0",
        pattern: "\\sandroid-builder@github\\.syncthing\\.net",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/cmd/infra/ursrv/serve/serve.go",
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
        index: 8363usize,
        id: "abb744f78c2766c3",
        pattern: "\\sroot@buildkitsandbox",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/cmd/infra/ursrv/serve/serve.go",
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
        index: 8350usize,
        id: "b25ec96865dad897",
        pattern: "\\sdeb@build\\.syncthing\\.net",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/cmd/infra/ursrv/serve/serve.go",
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
        index: 8348usize,
        id: "b38e348a52f983d2",
        pattern: "\\sbuilder@github\\.syncthing\\.net",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/cmd/infra/ursrv/serve/serve.go",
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
        index: 8368usize,
        id: "df8d4b44374379a4",
        pattern: "\\svagrant@bullseye",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/cmd/infra/ursrv/serve/serve.go",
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
        index: 8352usize,
        id: "8d89467d1f3b93e0",
        pattern: "\\sdocker@build.syncthing\\.net",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/cmd/infra/ursrv/serve/serve.go",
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
        index: 8353usize,
        id: "df109a43f2ef0955",
        pattern: "\\sdocker@github.syncthing\\.net",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/cmd/infra/ursrv/serve/serve.go",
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
        index: 13844usize,
        id: "e79d79279b60dc69",
        pattern: "upgradeStatus = (\\d)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tailscale/tailscale/blob/af4b7b03633a5fe06e6fc274e27fc369007a0e66/clientupdate/clientupdate.go",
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
        index: 6300usize,
        id: "0422713c98d457a5",
        pattern: "\\$\\d",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cli/cli/blob/cc831722b71c3fc1603e6473bd1d9da27c0605e5/pkg/cmd/root/alias.go",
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
        index: 13637usize,
        id: "14604cedaed1aa26",
        pattern: "personal.[nusi]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ethereum/go-ethereum/blob/af7c0fd8ee09de71b1034dbe6d1112556b49b59f/console/console.go",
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
        index: 15701usize,
        id: "a257a3eed62dd954",
        pattern: "(?i)<svg",
        engine: "Go regexp (RE2)",
        url: "https://github.com/harness/harness/blob/d37bf50c458f12d72d9167024962761052190698/app/api/handler/repo/raw.go#L98",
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
        index: 16086usize,
        id: "d40fc9cfd4d64c20",
        pattern: "Cannot modify allocated ranges in CreateConnection. Please use UpdateConnection",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/terraform-provider-google-nightly/blob/aeac3c1219f7facd0a6d7b7a63949224f32fb343/google-nightly/services/servicenetworking/resource_service_networking_connection_test.go#L102",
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
        index: 16590usize,
        id: "c6f40ff8865e8a36",
        pattern: "rancherKubernetesEngineConfig.privateRegistries[[0-9]+].password",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kerringtonwells/rancher/blob/1a21d7b790a3644cb203f3dec2ef273c7d1d6ce3/pkg/controllers/management/secretmigrator/clusters.go#L44",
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
        index: 3404usize,
        id: "9320c65e54c3de7b",
        pattern: "-r\\d007\\d",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/detector/ospkg/rootio/supplier.go",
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
        index: 5862usize,
        id: "067d2c2436983bb2",
        pattern: "[^(\\w/.)]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/cli-runtime/pkg/genericclioptions/config_flags.go",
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
        index: 8111usize,
        id: "08d425d20ee00ab6",
        pattern: "\\p{Han}|\\p{Hangul}|\\p{Hiragana}|\\p{Katakana}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/hugolib/page__meta.go",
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
    fn setup_rust_7bbf9cd4db1d2e94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7BBF9CD4DB1D2E94,
        GROUP_NAME,
        "count_rust_pattern_7bbf9cd4db1d2e94"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7bbf9cd4db1d2e94)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7bbf9cd4db1d2e94)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7bbf9cd4db1d2e94)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7bbf9cd4db1d2e94)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7bbf9cd4db1d2e94)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7bbf9cd4db1d2e94)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7bbf9cd4db1d2e94)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7bbf9cd4db1d2e94)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7bbf9cd4db1d2e94)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7bbf9cd4db1d2e94)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7bbf9cd4db1d2e94)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7bbf9cd4db1d2e94)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7bbf9cd4db1d2e94)]
    fn rust_7bbf9cd4db1d2e94(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7bbf9cd4db1d2e94"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7bbf9cd4db1d2e94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7BBF9CD4DB1D2E94,
        GROUP_NAME,
        "count_rust_pattern_7bbf9cd4db1d2e94"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7bbf9cd4db1d2e94)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7bbf9cd4db1d2e94)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7bbf9cd4db1d2e94)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7bbf9cd4db1d2e94)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7bbf9cd4db1d2e94)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7bbf9cd4db1d2e94)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7bbf9cd4db1d2e94)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7bbf9cd4db1d2e94)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7bbf9cd4db1d2e94)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7bbf9cd4db1d2e94)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7bbf9cd4db1d2e94)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7bbf9cd4db1d2e94)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7bbf9cd4db1d2e94)]
    fn reference_7bbf9cd4db1d2e94(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7bbf9cd4db1d2e94"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0b56ba022a866ea4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0B56BA022A866EA4,
        GROUP_NAME,
        "count_rust_i_all_rights_reserved_0b56ba022a866ea4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0b56ba022a866ea4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0b56ba022a866ea4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0b56ba022a866ea4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0b56ba022a866ea4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0b56ba022a866ea4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0b56ba022a866ea4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0b56ba022a866ea4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0b56ba022a866ea4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0b56ba022a866ea4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0b56ba022a866ea4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0b56ba022a866ea4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0b56ba022a866ea4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0b56ba022a866ea4)]
    fn rust_0b56ba022a866ea4(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0b56ba022a866ea4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0b56ba022a866ea4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0B56BA022A866EA4,
        GROUP_NAME,
        "count_rust_i_all_rights_reserved_0b56ba022a866ea4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0b56ba022a866ea4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0b56ba022a866ea4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0b56ba022a866ea4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0b56ba022a866ea4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0b56ba022a866ea4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0b56ba022a866ea4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0b56ba022a866ea4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0b56ba022a866ea4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0b56ba022a866ea4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0b56ba022a866ea4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0b56ba022a866ea4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0b56ba022a866ea4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0b56ba022a866ea4)]
    fn reference_0b56ba022a866ea4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0b56ba022a866ea4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_159699df8dc05d55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_159699DF8DC05D55, GROUP_NAME, "count_rust_d_d_d_159699df8dc05d55")]
    #[bench::empty(args = (0usize), setup = setup_rust_159699df8dc05d55)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_159699df8dc05d55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_159699df8dc05d55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_159699df8dc05d55)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_159699df8dc05d55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_159699df8dc05d55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_159699df8dc05d55)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_159699df8dc05d55)]
    #[bench::space_run(args = (8usize), setup = setup_rust_159699df8dc05d55)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_159699df8dc05d55)]
    #[bench::alternating(args = (10usize), setup = setup_rust_159699df8dc05d55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_159699df8dc05d55)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_159699df8dc05d55)]
    fn rust_159699df8dc05d55(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_159699df8dc05d55"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_159699df8dc05d55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_159699DF8DC05D55,
        GROUP_NAME,
        "count_rust_d_d_d_159699df8dc05d55"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_159699df8dc05d55)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_159699df8dc05d55)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_159699df8dc05d55)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_159699df8dc05d55)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_159699df8dc05d55)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_159699df8dc05d55)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_159699df8dc05d55)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_159699df8dc05d55)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_159699df8dc05d55)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_159699df8dc05d55)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_159699df8dc05d55)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_159699df8dc05d55)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_159699df8dc05d55)]
    fn reference_159699df8dc05d55(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_159699df8dc05d55"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_27d8ccc3f2a52a54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_27D8CCC3F2A52A54, GROUP_NAME, "count_rust_sbrew_27d8ccc3f2a52a54")]
    #[bench::empty(args = (0usize), setup = setup_rust_27d8ccc3f2a52a54)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_27d8ccc3f2a52a54)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_27d8ccc3f2a52a54)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_27d8ccc3f2a52a54)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_27d8ccc3f2a52a54)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_27d8ccc3f2a52a54)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_27d8ccc3f2a52a54)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_27d8ccc3f2a52a54)]
    #[bench::space_run(args = (8usize), setup = setup_rust_27d8ccc3f2a52a54)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_27d8ccc3f2a52a54)]
    #[bench::alternating(args = (10usize), setup = setup_rust_27d8ccc3f2a52a54)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_27d8ccc3f2a52a54)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_27d8ccc3f2a52a54)]
    fn rust_27d8ccc3f2a52a54(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_27d8ccc3f2a52a54"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_27d8ccc3f2a52a54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_27D8CCC3F2A52A54,
        GROUP_NAME,
        "count_rust_sbrew_27d8ccc3f2a52a54"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_27d8ccc3f2a52a54)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_27d8ccc3f2a52a54)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_27d8ccc3f2a52a54)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_27d8ccc3f2a52a54)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_27d8ccc3f2a52a54)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_27d8ccc3f2a52a54)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_27d8ccc3f2a52a54)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_27d8ccc3f2a52a54)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_27d8ccc3f2a52a54)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_27d8ccc3f2a52a54)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_27d8ccc3f2a52a54)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_27d8ccc3f2a52a54)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_27d8ccc3f2a52a54)]
    fn reference_27d8ccc3f2a52a54(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_27d8ccc3f2a52a54"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_36049e91e4a07b55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_36049E91E4A07B55,
        GROUP_NAME,
        "count_rust_x1b_x1b_36049e91e4a07b55"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_36049e91e4a07b55)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_36049e91e4a07b55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_36049e91e4a07b55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_36049e91e4a07b55)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_36049e91e4a07b55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_36049e91e4a07b55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_36049e91e4a07b55)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_36049e91e4a07b55)]
    #[bench::space_run(args = (8usize), setup = setup_rust_36049e91e4a07b55)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_36049e91e4a07b55)]
    #[bench::alternating(args = (10usize), setup = setup_rust_36049e91e4a07b55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_36049e91e4a07b55)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_36049e91e4a07b55)]
    fn rust_36049e91e4a07b55(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_36049e91e4a07b55"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_36049e91e4a07b55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_36049E91E4A07B55,
        GROUP_NAME,
        "count_rust_x1b_x1b_36049e91e4a07b55"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_36049e91e4a07b55)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_36049e91e4a07b55)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_36049e91e4a07b55)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_36049e91e4a07b55)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_36049e91e4a07b55)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_36049e91e4a07b55)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_36049e91e4a07b55)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_36049e91e4a07b55)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_36049e91e4a07b55)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_36049e91e4a07b55)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_36049e91e4a07b55)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_36049e91e4a07b55)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_36049e91e4a07b55)]
    fn reference_36049e91e4a07b55(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_36049e91e4a07b55"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_38aa4c49299e4433(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_38AA4C49299E4433,
        GROUP_NAME,
        "count_rust_sports_freebsd_38aa4c49299e4433"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_38aa4c49299e4433)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_38aa4c49299e4433)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_38aa4c49299e4433)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_38aa4c49299e4433)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_38aa4c49299e4433)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_38aa4c49299e4433)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_38aa4c49299e4433)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_38aa4c49299e4433)]
    #[bench::space_run(args = (8usize), setup = setup_rust_38aa4c49299e4433)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_38aa4c49299e4433)]
    #[bench::alternating(args = (10usize), setup = setup_rust_38aa4c49299e4433)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_38aa4c49299e4433)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_38aa4c49299e4433)]
    fn rust_38aa4c49299e4433(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_38aa4c49299e4433"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_38aa4c49299e4433(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_38AA4C49299E4433,
        GROUP_NAME,
        "count_rust_sports_freebsd_38aa4c49299e4433"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_38aa4c49299e4433)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_38aa4c49299e4433)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_38aa4c49299e4433)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_38aa4c49299e4433)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_38aa4c49299e4433)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_38aa4c49299e4433)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_38aa4c49299e4433)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_38aa4c49299e4433)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_38aa4c49299e4433)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_38aa4c49299e4433)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_38aa4c49299e4433)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_38aa4c49299e4433)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_38aa4c49299e4433)]
    fn reference_38aa4c49299e4433(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_38aa4c49299e4433"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3f96cb8e3d4fcb5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3F96CB8E3D4FCB5E,
        GROUP_NAME,
        "count_rust_sreproducible_build_catfrien_3f96cb8e3d4fcb5e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3f96cb8e3d4fcb5e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3f96cb8e3d4fcb5e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3f96cb8e3d4fcb5e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3f96cb8e3d4fcb5e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3f96cb8e3d4fcb5e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3f96cb8e3d4fcb5e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3f96cb8e3d4fcb5e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3f96cb8e3d4fcb5e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3f96cb8e3d4fcb5e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3f96cb8e3d4fcb5e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3f96cb8e3d4fcb5e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3f96cb8e3d4fcb5e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3f96cb8e3d4fcb5e)]
    fn rust_3f96cb8e3d4fcb5e(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3f96cb8e3d4fcb5e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f96cb8e3d4fcb5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F96CB8E3D4FCB5E,
        GROUP_NAME,
        "count_rust_sreproducible_build_catfrien_3f96cb8e3d4fcb5e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f96cb8e3d4fcb5e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f96cb8e3d4fcb5e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f96cb8e3d4fcb5e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f96cb8e3d4fcb5e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f96cb8e3d4fcb5e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f96cb8e3d4fcb5e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f96cb8e3d4fcb5e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f96cb8e3d4fcb5e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f96cb8e3d4fcb5e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f96cb8e3d4fcb5e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f96cb8e3d4fcb5e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f96cb8e3d4fcb5e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f96cb8e3d4fcb5e)]
    fn reference_3f96cb8e3d4fcb5e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f96cb8e3d4fcb5e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_46c03862a84342bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_46C03862A84342BF,
        GROUP_NAME,
        "count_rust_ssyncthing_archlinux_46c03862a84342bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_46c03862a84342bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_46c03862a84342bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_46c03862a84342bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_46c03862a84342bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_46c03862a84342bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_46c03862a84342bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_46c03862a84342bf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_46c03862a84342bf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_46c03862a84342bf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_46c03862a84342bf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_46c03862a84342bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_46c03862a84342bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_46c03862a84342bf)]
    fn rust_46c03862a84342bf(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_46c03862a84342bf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_46c03862a84342bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_46C03862A84342BF,
        GROUP_NAME,
        "count_rust_ssyncthing_archlinux_46c03862a84342bf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_46c03862a84342bf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_46c03862a84342bf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_46c03862a84342bf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_46c03862a84342bf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_46c03862a84342bf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_46c03862a84342bf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_46c03862a84342bf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_46c03862a84342bf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_46c03862a84342bf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_46c03862a84342bf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_46c03862a84342bf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_46c03862a84342bf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_46c03862a84342bf)]
    fn reference_46c03862a84342bf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_46c03862a84342bf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_47e9f5d54ba8b4a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_47E9F5D54BA8B4A0,
        GROUP_NAME,
        "count_rust_sdebian_github_syncthing_net_47e9f5d54ba8b4a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_47e9f5d54ba8b4a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_47e9f5d54ba8b4a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_47e9f5d54ba8b4a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_47e9f5d54ba8b4a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_47e9f5d54ba8b4a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_47e9f5d54ba8b4a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_47e9f5d54ba8b4a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_47e9f5d54ba8b4a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_47e9f5d54ba8b4a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_47e9f5d54ba8b4a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_47e9f5d54ba8b4a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_47e9f5d54ba8b4a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_47e9f5d54ba8b4a0)]
    fn rust_47e9f5d54ba8b4a0(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_47e9f5d54ba8b4a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_47e9f5d54ba8b4a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_47E9F5D54BA8B4A0,
        GROUP_NAME,
        "count_rust_sdebian_github_syncthing_net_47e9f5d54ba8b4a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_47e9f5d54ba8b4a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_47e9f5d54ba8b4a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_47e9f5d54ba8b4a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_47e9f5d54ba8b4a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_47e9f5d54ba8b4a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_47e9f5d54ba8b4a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_47e9f5d54ba8b4a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_47e9f5d54ba8b4a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_47e9f5d54ba8b4a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_47e9f5d54ba8b4a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_47e9f5d54ba8b4a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_47e9f5d54ba8b4a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_47e9f5d54ba8b4a0)]
    fn reference_47e9f5d54ba8b4a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_47e9f5d54ba8b4a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c5d5a5d202ad7d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6C5D5A5D202AD7D2,
        GROUP_NAME,
        "count_rust_steamcity_build_syncthing_ne_6c5d5a5d202ad7d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6c5d5a5d202ad7d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c5d5a5d202ad7d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c5d5a5d202ad7d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c5d5a5d202ad7d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c5d5a5d202ad7d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c5d5a5d202ad7d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c5d5a5d202ad7d2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c5d5a5d202ad7d2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c5d5a5d202ad7d2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c5d5a5d202ad7d2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c5d5a5d202ad7d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c5d5a5d202ad7d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c5d5a5d202ad7d2)]
    fn rust_6c5d5a5d202ad7d2(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c5d5a5d202ad7d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c5d5a5d202ad7d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C5D5A5D202AD7D2,
        GROUP_NAME,
        "count_rust_steamcity_build_syncthing_ne_6c5d5a5d202ad7d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c5d5a5d202ad7d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c5d5a5d202ad7d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c5d5a5d202ad7d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c5d5a5d202ad7d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c5d5a5d202ad7d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c5d5a5d202ad7d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c5d5a5d202ad7d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c5d5a5d202ad7d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c5d5a5d202ad7d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c5d5a5d202ad7d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c5d5a5d202ad7d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c5d5a5d202ad7d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c5d5a5d202ad7d2)]
    fn reference_6c5d5a5d202ad7d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c5d5a5d202ad7d2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_716ec9ad4ebbba5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_716EC9AD4EBBBA5C,
        GROUP_NAME,
        "count_rust_snix_nix_716ec9ad4ebbba5c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_716ec9ad4ebbba5c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_716ec9ad4ebbba5c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_716ec9ad4ebbba5c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_716ec9ad4ebbba5c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_716ec9ad4ebbba5c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_716ec9ad4ebbba5c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_716ec9ad4ebbba5c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_716ec9ad4ebbba5c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_716ec9ad4ebbba5c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_716ec9ad4ebbba5c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_716ec9ad4ebbba5c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_716ec9ad4ebbba5c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_716ec9ad4ebbba5c)]
    fn rust_716ec9ad4ebbba5c(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_716ec9ad4ebbba5c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_716ec9ad4ebbba5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_716EC9AD4EBBBA5C,
        GROUP_NAME,
        "count_rust_snix_nix_716ec9ad4ebbba5c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_716ec9ad4ebbba5c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_716ec9ad4ebbba5c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_716ec9ad4ebbba5c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_716ec9ad4ebbba5c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_716ec9ad4ebbba5c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_716ec9ad4ebbba5c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_716ec9ad4ebbba5c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_716ec9ad4ebbba5c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_716ec9ad4ebbba5c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_716ec9ad4ebbba5c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_716ec9ad4ebbba5c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_716ec9ad4ebbba5c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_716ec9ad4ebbba5c)]
    fn reference_716ec9ad4ebbba5c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_716ec9ad4ebbba5c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_842ce228794b3022(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_842CE228794B3022,
        GROUP_NAME,
        "count_rust_sdocker_syncthing_net_842ce228794b3022"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_842ce228794b3022)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_842ce228794b3022)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_842ce228794b3022)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_842ce228794b3022)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_842ce228794b3022)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_842ce228794b3022)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_842ce228794b3022)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_842ce228794b3022)]
    #[bench::space_run(args = (8usize), setup = setup_rust_842ce228794b3022)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_842ce228794b3022)]
    #[bench::alternating(args = (10usize), setup = setup_rust_842ce228794b3022)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_842ce228794b3022)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_842ce228794b3022)]
    fn rust_842ce228794b3022(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_842ce228794b3022"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_842ce228794b3022(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_842CE228794B3022,
        GROUP_NAME,
        "count_rust_sdocker_syncthing_net_842ce228794b3022"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_842ce228794b3022)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_842ce228794b3022)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_842ce228794b3022)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_842ce228794b3022)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_842ce228794b3022)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_842ce228794b3022)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_842ce228794b3022)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_842ce228794b3022)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_842ce228794b3022)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_842ce228794b3022)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_842ce228794b3022)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_842ce228794b3022)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_842ce228794b3022)]
    fn reference_842ce228794b3022(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_842ce228794b3022"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9f4388d1c6d66a9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9F4388D1C6D66A9A,
        GROUP_NAME,
        "count_rust_sreproducible_build_nel0x_sy_9f4388d1c6d66a9a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9f4388d1c6d66a9a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9f4388d1c6d66a9a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9f4388d1c6d66a9a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9f4388d1c6d66a9a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9f4388d1c6d66a9a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9f4388d1c6d66a9a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9f4388d1c6d66a9a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9f4388d1c6d66a9a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9f4388d1c6d66a9a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9f4388d1c6d66a9a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9f4388d1c6d66a9a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9f4388d1c6d66a9a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9f4388d1c6d66a9a)]
    fn rust_9f4388d1c6d66a9a(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9f4388d1c6d66a9a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9f4388d1c6d66a9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9F4388D1C6D66A9A,
        GROUP_NAME,
        "count_rust_sreproducible_build_nel0x_sy_9f4388d1c6d66a9a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9f4388d1c6d66a9a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9f4388d1c6d66a9a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9f4388d1c6d66a9a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9f4388d1c6d66a9a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9f4388d1c6d66a9a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9f4388d1c6d66a9a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9f4388d1c6d66a9a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9f4388d1c6d66a9a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9f4388d1c6d66a9a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9f4388d1c6d66a9a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9f4388d1c6d66a9a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9f4388d1c6d66a9a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9f4388d1c6d66a9a)]
    fn reference_9f4388d1c6d66a9a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9f4388d1c6d66a9a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a3118c21b601815d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A3118C21B601815D,
        GROUP_NAME,
        "count_rust_svagrant_bookworm_a3118c21b601815d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a3118c21b601815d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a3118c21b601815d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a3118c21b601815d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a3118c21b601815d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a3118c21b601815d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a3118c21b601815d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a3118c21b601815d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a3118c21b601815d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a3118c21b601815d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a3118c21b601815d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a3118c21b601815d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a3118c21b601815d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a3118c21b601815d)]
    fn rust_a3118c21b601815d(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a3118c21b601815d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a3118c21b601815d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A3118C21B601815D,
        GROUP_NAME,
        "count_rust_svagrant_bookworm_a3118c21b601815d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a3118c21b601815d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a3118c21b601815d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a3118c21b601815d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a3118c21b601815d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a3118c21b601815d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a3118c21b601815d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a3118c21b601815d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a3118c21b601815d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a3118c21b601815d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a3118c21b601815d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a3118c21b601815d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a3118c21b601815d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a3118c21b601815d)]
    fn reference_a3118c21b601815d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a3118c21b601815d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a330f96ea71940a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A330F96EA71940A0, GROUP_NAME, "count_rust_w_a330f96ea71940a0")]
    #[bench::empty(args = (0usize), setup = setup_rust_a330f96ea71940a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a330f96ea71940a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a330f96ea71940a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a330f96ea71940a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a330f96ea71940a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a330f96ea71940a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a330f96ea71940a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a330f96ea71940a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a330f96ea71940a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a330f96ea71940a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a330f96ea71940a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a330f96ea71940a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a330f96ea71940a0)]
    fn rust_a330f96ea71940a0(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a330f96ea71940a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a330f96ea71940a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A330F96EA71940A0,
        GROUP_NAME,
        "count_rust_w_a330f96ea71940a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a330f96ea71940a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a330f96ea71940a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a330f96ea71940a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a330f96ea71940a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a330f96ea71940a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a330f96ea71940a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a330f96ea71940a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a330f96ea71940a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a330f96ea71940a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a330f96ea71940a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a330f96ea71940a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a330f96ea71940a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a330f96ea71940a0)]
    fn reference_a330f96ea71940a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a330f96ea71940a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aa1425bf2717c43e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AA1425BF2717C43E,
        GROUP_NAME,
        "count_rust_sjenkins_build_syncthing_net_aa1425bf2717c43e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aa1425bf2717c43e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aa1425bf2717c43e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aa1425bf2717c43e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aa1425bf2717c43e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aa1425bf2717c43e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aa1425bf2717c43e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aa1425bf2717c43e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aa1425bf2717c43e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aa1425bf2717c43e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aa1425bf2717c43e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aa1425bf2717c43e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aa1425bf2717c43e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aa1425bf2717c43e)]
    fn rust_aa1425bf2717c43e(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aa1425bf2717c43e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aa1425bf2717c43e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AA1425BF2717C43E,
        GROUP_NAME,
        "count_rust_sjenkins_build_syncthing_net_aa1425bf2717c43e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aa1425bf2717c43e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aa1425bf2717c43e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aa1425bf2717c43e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aa1425bf2717c43e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aa1425bf2717c43e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aa1425bf2717c43e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aa1425bf2717c43e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aa1425bf2717c43e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aa1425bf2717c43e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aa1425bf2717c43e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aa1425bf2717c43e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aa1425bf2717c43e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aa1425bf2717c43e)]
    fn reference_aa1425bf2717c43e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aa1425bf2717c43e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aaf7556d613bc4a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AAF7556D613BC4A0,
        GROUP_NAME,
        "count_rust_sandroid_builder_github_sync_aaf7556d613bc4a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aaf7556d613bc4a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aaf7556d613bc4a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aaf7556d613bc4a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aaf7556d613bc4a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aaf7556d613bc4a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aaf7556d613bc4a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aaf7556d613bc4a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aaf7556d613bc4a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aaf7556d613bc4a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aaf7556d613bc4a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aaf7556d613bc4a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aaf7556d613bc4a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aaf7556d613bc4a0)]
    fn rust_aaf7556d613bc4a0(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aaf7556d613bc4a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aaf7556d613bc4a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AAF7556D613BC4A0,
        GROUP_NAME,
        "count_rust_sandroid_builder_github_sync_aaf7556d613bc4a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aaf7556d613bc4a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aaf7556d613bc4a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aaf7556d613bc4a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aaf7556d613bc4a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aaf7556d613bc4a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aaf7556d613bc4a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aaf7556d613bc4a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aaf7556d613bc4a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aaf7556d613bc4a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aaf7556d613bc4a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aaf7556d613bc4a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aaf7556d613bc4a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aaf7556d613bc4a0)]
    fn reference_aaf7556d613bc4a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aaf7556d613bc4a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_abb744f78c2766c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ABB744F78C2766C3,
        GROUP_NAME,
        "count_rust_sroot_buildkitsandbox_abb744f78c2766c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_abb744f78c2766c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_abb744f78c2766c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_abb744f78c2766c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_abb744f78c2766c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_abb744f78c2766c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_abb744f78c2766c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_abb744f78c2766c3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_abb744f78c2766c3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_abb744f78c2766c3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_abb744f78c2766c3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_abb744f78c2766c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_abb744f78c2766c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_abb744f78c2766c3)]
    fn rust_abb744f78c2766c3(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_abb744f78c2766c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_abb744f78c2766c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ABB744F78C2766C3,
        GROUP_NAME,
        "count_rust_sroot_buildkitsandbox_abb744f78c2766c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_abb744f78c2766c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_abb744f78c2766c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_abb744f78c2766c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_abb744f78c2766c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_abb744f78c2766c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_abb744f78c2766c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_abb744f78c2766c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_abb744f78c2766c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_abb744f78c2766c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_abb744f78c2766c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_abb744f78c2766c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_abb744f78c2766c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_abb744f78c2766c3)]
    fn reference_abb744f78c2766c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_abb744f78c2766c3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b25ec96865dad897(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B25EC96865DAD897,
        GROUP_NAME,
        "count_rust_sdeb_build_syncthing_net_b25ec96865dad897"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b25ec96865dad897)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b25ec96865dad897)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b25ec96865dad897)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b25ec96865dad897)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b25ec96865dad897)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b25ec96865dad897)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b25ec96865dad897)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b25ec96865dad897)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b25ec96865dad897)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b25ec96865dad897)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b25ec96865dad897)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b25ec96865dad897)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b25ec96865dad897)]
    fn rust_b25ec96865dad897(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b25ec96865dad897"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b25ec96865dad897(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B25EC96865DAD897,
        GROUP_NAME,
        "count_rust_sdeb_build_syncthing_net_b25ec96865dad897"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b25ec96865dad897)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b25ec96865dad897)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b25ec96865dad897)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b25ec96865dad897)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b25ec96865dad897)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b25ec96865dad897)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b25ec96865dad897)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b25ec96865dad897)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b25ec96865dad897)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b25ec96865dad897)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b25ec96865dad897)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b25ec96865dad897)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b25ec96865dad897)]
    fn reference_b25ec96865dad897(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b25ec96865dad897"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b38e348a52f983d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B38E348A52F983D2,
        GROUP_NAME,
        "count_rust_sbuilder_github_syncthing_ne_b38e348a52f983d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b38e348a52f983d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b38e348a52f983d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b38e348a52f983d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b38e348a52f983d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b38e348a52f983d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b38e348a52f983d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b38e348a52f983d2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b38e348a52f983d2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b38e348a52f983d2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b38e348a52f983d2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b38e348a52f983d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b38e348a52f983d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b38e348a52f983d2)]
    fn rust_b38e348a52f983d2(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b38e348a52f983d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b38e348a52f983d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B38E348A52F983D2,
        GROUP_NAME,
        "count_rust_sbuilder_github_syncthing_ne_b38e348a52f983d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b38e348a52f983d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b38e348a52f983d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b38e348a52f983d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b38e348a52f983d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b38e348a52f983d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b38e348a52f983d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b38e348a52f983d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b38e348a52f983d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b38e348a52f983d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b38e348a52f983d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b38e348a52f983d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b38e348a52f983d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b38e348a52f983d2)]
    fn reference_b38e348a52f983d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b38e348a52f983d2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df8d4b44374379a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DF8D4B44374379A4,
        GROUP_NAME,
        "count_rust_svagrant_bullseye_df8d4b44374379a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_df8d4b44374379a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df8d4b44374379a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df8d4b44374379a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df8d4b44374379a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df8d4b44374379a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df8d4b44374379a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df8d4b44374379a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df8d4b44374379a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df8d4b44374379a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df8d4b44374379a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df8d4b44374379a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df8d4b44374379a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df8d4b44374379a4)]
    fn rust_df8d4b44374379a4(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df8d4b44374379a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df8d4b44374379a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF8D4B44374379A4,
        GROUP_NAME,
        "count_rust_svagrant_bullseye_df8d4b44374379a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df8d4b44374379a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df8d4b44374379a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df8d4b44374379a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df8d4b44374379a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df8d4b44374379a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df8d4b44374379a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df8d4b44374379a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df8d4b44374379a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df8d4b44374379a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df8d4b44374379a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df8d4b44374379a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df8d4b44374379a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df8d4b44374379a4)]
    fn reference_df8d4b44374379a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df8d4b44374379a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8d89467d1f3b93e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8D89467D1F3B93E0,
        GROUP_NAME,
        "count_rust_sdocker_build_syncthing_net_8d89467d1f3b93e0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8d89467d1f3b93e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8d89467d1f3b93e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8d89467d1f3b93e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8d89467d1f3b93e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8d89467d1f3b93e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8d89467d1f3b93e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8d89467d1f3b93e0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8d89467d1f3b93e0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8d89467d1f3b93e0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8d89467d1f3b93e0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8d89467d1f3b93e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8d89467d1f3b93e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8d89467d1f3b93e0)]
    fn rust_8d89467d1f3b93e0(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8d89467d1f3b93e0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8d89467d1f3b93e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8D89467D1F3B93E0,
        GROUP_NAME,
        "count_rust_sdocker_build_syncthing_net_8d89467d1f3b93e0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8d89467d1f3b93e0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8d89467d1f3b93e0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8d89467d1f3b93e0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8d89467d1f3b93e0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8d89467d1f3b93e0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8d89467d1f3b93e0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8d89467d1f3b93e0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8d89467d1f3b93e0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8d89467d1f3b93e0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8d89467d1f3b93e0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8d89467d1f3b93e0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8d89467d1f3b93e0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8d89467d1f3b93e0)]
    fn reference_8d89467d1f3b93e0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8d89467d1f3b93e0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df109a43f2ef0955(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DF109A43F2EF0955,
        GROUP_NAME,
        "count_rust_sdocker_github_syncthing_net_df109a43f2ef0955"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_df109a43f2ef0955)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df109a43f2ef0955)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df109a43f2ef0955)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df109a43f2ef0955)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df109a43f2ef0955)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df109a43f2ef0955)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df109a43f2ef0955)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df109a43f2ef0955)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df109a43f2ef0955)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df109a43f2ef0955)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df109a43f2ef0955)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df109a43f2ef0955)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df109a43f2ef0955)]
    fn rust_df109a43f2ef0955(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df109a43f2ef0955"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df109a43f2ef0955(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF109A43F2EF0955,
        GROUP_NAME,
        "count_rust_sdocker_github_syncthing_net_df109a43f2ef0955"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df109a43f2ef0955)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df109a43f2ef0955)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df109a43f2ef0955)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df109a43f2ef0955)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df109a43f2ef0955)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df109a43f2ef0955)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df109a43f2ef0955)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df109a43f2ef0955)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df109a43f2ef0955)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df109a43f2ef0955)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df109a43f2ef0955)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df109a43f2ef0955)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df109a43f2ef0955)]
    fn reference_df109a43f2ef0955(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df109a43f2ef0955"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e79d79279b60dc69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E79D79279B60DC69,
        GROUP_NAME,
        "count_rust_upgradestatus_d_e79d79279b60dc69"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e79d79279b60dc69)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e79d79279b60dc69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e79d79279b60dc69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e79d79279b60dc69)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e79d79279b60dc69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e79d79279b60dc69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e79d79279b60dc69)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e79d79279b60dc69)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e79d79279b60dc69)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e79d79279b60dc69)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e79d79279b60dc69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e79d79279b60dc69)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e79d79279b60dc69)]
    fn rust_e79d79279b60dc69(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e79d79279b60dc69"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e79d79279b60dc69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E79D79279B60DC69,
        GROUP_NAME,
        "count_rust_upgradestatus_d_e79d79279b60dc69"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e79d79279b60dc69)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e79d79279b60dc69)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e79d79279b60dc69)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e79d79279b60dc69)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e79d79279b60dc69)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e79d79279b60dc69)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e79d79279b60dc69)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e79d79279b60dc69)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e79d79279b60dc69)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e79d79279b60dc69)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e79d79279b60dc69)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e79d79279b60dc69)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e79d79279b60dc69)]
    fn reference_e79d79279b60dc69(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e79d79279b60dc69"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0422713c98d457a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0422713C98D457A5, GROUP_NAME, "count_rust_d_0422713c98d457a5")]
    #[bench::empty(args = (0usize), setup = setup_rust_0422713c98d457a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0422713c98d457a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0422713c98d457a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0422713c98d457a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0422713c98d457a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0422713c98d457a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0422713c98d457a5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0422713c98d457a5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0422713c98d457a5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0422713c98d457a5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0422713c98d457a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0422713c98d457a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0422713c98d457a5)]
    fn rust_0422713c98d457a5(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0422713c98d457a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0422713c98d457a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0422713C98D457A5,
        GROUP_NAME,
        "count_rust_d_0422713c98d457a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0422713c98d457a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0422713c98d457a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0422713c98d457a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0422713c98d457a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0422713c98d457a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0422713c98d457a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0422713c98d457a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0422713c98d457a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0422713c98d457a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0422713c98d457a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0422713c98d457a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0422713c98d457a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0422713c98d457a5)]
    fn reference_0422713c98d457a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0422713c98d457a5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_14604cedaed1aa26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_14604CEDAED1AA26,
        GROUP_NAME,
        "count_rust_personal_nusi_14604cedaed1aa26"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_14604cedaed1aa26)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_14604cedaed1aa26)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_14604cedaed1aa26)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_14604cedaed1aa26)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_14604cedaed1aa26)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_14604cedaed1aa26)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_14604cedaed1aa26)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_14604cedaed1aa26)]
    #[bench::space_run(args = (8usize), setup = setup_rust_14604cedaed1aa26)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_14604cedaed1aa26)]
    #[bench::alternating(args = (10usize), setup = setup_rust_14604cedaed1aa26)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_14604cedaed1aa26)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_14604cedaed1aa26)]
    fn rust_14604cedaed1aa26(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_14604cedaed1aa26"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_14604cedaed1aa26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_14604CEDAED1AA26,
        GROUP_NAME,
        "count_rust_personal_nusi_14604cedaed1aa26"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_14604cedaed1aa26)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_14604cedaed1aa26)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_14604cedaed1aa26)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_14604cedaed1aa26)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_14604cedaed1aa26)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_14604cedaed1aa26)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_14604cedaed1aa26)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_14604cedaed1aa26)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_14604cedaed1aa26)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_14604cedaed1aa26)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_14604cedaed1aa26)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_14604cedaed1aa26)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_14604cedaed1aa26)]
    fn reference_14604cedaed1aa26(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_14604cedaed1aa26"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a257a3eed62dd954(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A257A3EED62DD954, GROUP_NAME, "count_rust_i_svg_a257a3eed62dd954")]
    #[bench::empty(args = (0usize), setup = setup_rust_a257a3eed62dd954)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a257a3eed62dd954)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a257a3eed62dd954)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a257a3eed62dd954)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a257a3eed62dd954)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a257a3eed62dd954)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a257a3eed62dd954)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a257a3eed62dd954)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a257a3eed62dd954)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a257a3eed62dd954)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a257a3eed62dd954)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a257a3eed62dd954)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a257a3eed62dd954)]
    fn rust_a257a3eed62dd954(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a257a3eed62dd954"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a257a3eed62dd954(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A257A3EED62DD954,
        GROUP_NAME,
        "count_rust_i_svg_a257a3eed62dd954"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a257a3eed62dd954)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a257a3eed62dd954)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a257a3eed62dd954)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a257a3eed62dd954)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a257a3eed62dd954)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a257a3eed62dd954)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a257a3eed62dd954)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a257a3eed62dd954)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a257a3eed62dd954)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a257a3eed62dd954)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a257a3eed62dd954)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a257a3eed62dd954)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a257a3eed62dd954)]
    fn reference_a257a3eed62dd954(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a257a3eed62dd954"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d40fc9cfd4d64c20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D40FC9CFD4D64C20,
        GROUP_NAME,
        "count_rust_cannot_modify_allocated_rang_d40fc9cfd4d64c20"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d40fc9cfd4d64c20)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d40fc9cfd4d64c20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d40fc9cfd4d64c20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d40fc9cfd4d64c20)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d40fc9cfd4d64c20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d40fc9cfd4d64c20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d40fc9cfd4d64c20)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d40fc9cfd4d64c20)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d40fc9cfd4d64c20)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d40fc9cfd4d64c20)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d40fc9cfd4d64c20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d40fc9cfd4d64c20)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d40fc9cfd4d64c20)]
    fn rust_d40fc9cfd4d64c20(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d40fc9cfd4d64c20"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d40fc9cfd4d64c20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D40FC9CFD4D64C20,
        GROUP_NAME,
        "count_rust_cannot_modify_allocated_rang_d40fc9cfd4d64c20"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d40fc9cfd4d64c20)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d40fc9cfd4d64c20)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d40fc9cfd4d64c20)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d40fc9cfd4d64c20)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d40fc9cfd4d64c20)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d40fc9cfd4d64c20)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d40fc9cfd4d64c20)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d40fc9cfd4d64c20)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d40fc9cfd4d64c20)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d40fc9cfd4d64c20)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d40fc9cfd4d64c20)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d40fc9cfd4d64c20)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d40fc9cfd4d64c20)]
    fn reference_d40fc9cfd4d64c20(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d40fc9cfd4d64c20"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c6f40ff8865e8a36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C6F40FF8865E8A36,
        GROUP_NAME,
        "count_go_rancherkubernetesengineconfi_c6f40ff8865e8a36"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c6f40ff8865e8a36)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c6f40ff8865e8a36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c6f40ff8865e8a36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c6f40ff8865e8a36)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c6f40ff8865e8a36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c6f40ff8865e8a36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c6f40ff8865e8a36)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c6f40ff8865e8a36)]
    #[bench::space_run(args = (8usize), setup = setup_native_c6f40ff8865e8a36)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c6f40ff8865e8a36)]
    #[bench::alternating(args = (10usize), setup = setup_native_c6f40ff8865e8a36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c6f40ff8865e8a36)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c6f40ff8865e8a36)]
    fn native_c6f40ff8865e8a36(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c6f40ff8865e8a36"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c6f40ff8865e8a36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C6F40FF8865E8A36,
        GROUP_NAME,
        "count_rust_rancherkubernetesengineconfi_c6f40ff8865e8a36"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c6f40ff8865e8a36)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c6f40ff8865e8a36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c6f40ff8865e8a36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c6f40ff8865e8a36)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c6f40ff8865e8a36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c6f40ff8865e8a36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c6f40ff8865e8a36)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c6f40ff8865e8a36)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c6f40ff8865e8a36)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c6f40ff8865e8a36)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c6f40ff8865e8a36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c6f40ff8865e8a36)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c6f40ff8865e8a36)]
    fn rust_c6f40ff8865e8a36(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c6f40ff8865e8a36"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c6f40ff8865e8a36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C6F40FF8865E8A36,
        GROUP_NAME,
        "count_rust_rancherkubernetesengineconfi_c6f40ff8865e8a36"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c6f40ff8865e8a36)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c6f40ff8865e8a36)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c6f40ff8865e8a36)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c6f40ff8865e8a36)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c6f40ff8865e8a36)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c6f40ff8865e8a36)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c6f40ff8865e8a36)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c6f40ff8865e8a36)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c6f40ff8865e8a36)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c6f40ff8865e8a36)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c6f40ff8865e8a36)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c6f40ff8865e8a36)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c6f40ff8865e8a36)]
    fn reference_c6f40ff8865e8a36(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c6f40ff8865e8a36"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9320c65e54c3de7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9320C65E54C3DE7B,
        GROUP_NAME,
        "count_rust_r_d007_d_9320c65e54c3de7b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9320c65e54c3de7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9320c65e54c3de7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9320c65e54c3de7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9320c65e54c3de7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9320c65e54c3de7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9320c65e54c3de7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9320c65e54c3de7b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9320c65e54c3de7b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9320c65e54c3de7b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9320c65e54c3de7b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9320c65e54c3de7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9320c65e54c3de7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9320c65e54c3de7b)]
    fn rust_9320c65e54c3de7b(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9320c65e54c3de7b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9320c65e54c3de7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9320C65E54C3DE7B,
        GROUP_NAME,
        "count_rust_r_d007_d_9320c65e54c3de7b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9320c65e54c3de7b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9320c65e54c3de7b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9320c65e54c3de7b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9320c65e54c3de7b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9320c65e54c3de7b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9320c65e54c3de7b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9320c65e54c3de7b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9320c65e54c3de7b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9320c65e54c3de7b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9320c65e54c3de7b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9320c65e54c3de7b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9320c65e54c3de7b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9320c65e54c3de7b)]
    fn reference_9320c65e54c3de7b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9320c65e54c3de7b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_067d2c2436983bb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_067D2C2436983BB2, GROUP_NAME, "count_rust_w_067d2c2436983bb2")]
    #[bench::empty(args = (0usize), setup = setup_rust_067d2c2436983bb2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_067d2c2436983bb2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_067d2c2436983bb2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_067d2c2436983bb2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_067d2c2436983bb2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_067d2c2436983bb2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_067d2c2436983bb2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_067d2c2436983bb2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_067d2c2436983bb2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_067d2c2436983bb2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_067d2c2436983bb2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_067d2c2436983bb2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_067d2c2436983bb2)]
    fn rust_067d2c2436983bb2(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_067d2c2436983bb2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_067d2c2436983bb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_067D2C2436983BB2,
        GROUP_NAME,
        "count_rust_w_067d2c2436983bb2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_067d2c2436983bb2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_067d2c2436983bb2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_067d2c2436983bb2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_067d2c2436983bb2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_067d2c2436983bb2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_067d2c2436983bb2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_067d2c2436983bb2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_067d2c2436983bb2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_067d2c2436983bb2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_067d2c2436983bb2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_067d2c2436983bb2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_067d2c2436983bb2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_067d2c2436983bb2)]
    fn reference_067d2c2436983bb2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_067d2c2436983bb2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_08d425d20ee00ab6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_08D425D20EE00AB6,
        GROUP_NAME,
        "count_rust_p_han_p_hangul_08d425d20ee00ab6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_08d425d20ee00ab6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08d425d20ee00ab6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08d425d20ee00ab6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08d425d20ee00ab6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08d425d20ee00ab6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08d425d20ee00ab6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08d425d20ee00ab6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08d425d20ee00ab6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08d425d20ee00ab6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08d425d20ee00ab6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08d425d20ee00ab6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08d425d20ee00ab6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08d425d20ee00ab6)]
    fn rust_08d425d20ee00ab6(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08d425d20ee00ab6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08d425d20ee00ab6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08D425D20EE00AB6,
        GROUP_NAME,
        "count_rust_p_han_p_hangul_08d425d20ee00ab6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08d425d20ee00ab6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08d425d20ee00ab6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08d425d20ee00ab6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08d425d20ee00ab6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08d425d20ee00ab6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08d425d20ee00ab6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08d425d20ee00ab6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08d425d20ee00ab6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08d425d20ee00ab6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08d425d20ee00ab6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08d425d20ee00ab6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08d425d20ee00ab6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08d425d20ee00ab6)]
    fn reference_08d425d20ee00ab6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08d425d20ee00ab6"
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
                criterion::BenchmarkId::new(RUST_7BBF9CD4DB1D2E94.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7bbf9cd4db1d2e94(regime);
                    bencher.iter(|| rust_7bbf9cd4db1d2e94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7BBF9CD4DB1D2E94.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7bbf9cd4db1d2e94(regime);
                    bencher.iter(|| reference_7bbf9cd4db1d2e94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0B56BA022A866EA4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0b56ba022a866ea4(regime);
                    bencher.iter(|| rust_0b56ba022a866ea4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0B56BA022A866EA4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0b56ba022a866ea4(regime);
                    bencher.iter(|| reference_0b56ba022a866ea4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_159699DF8DC05D55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_159699df8dc05d55(regime);
                    bencher.iter(|| rust_159699df8dc05d55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_159699DF8DC05D55.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_159699df8dc05d55(regime);
                    bencher.iter(|| reference_159699df8dc05d55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_27D8CCC3F2A52A54.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_27d8ccc3f2a52a54(regime);
                    bencher.iter(|| rust_27d8ccc3f2a52a54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_27D8CCC3F2A52A54.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_27d8ccc3f2a52a54(regime);
                    bencher.iter(|| reference_27d8ccc3f2a52a54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_36049E91E4A07B55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_36049e91e4a07b55(regime);
                    bencher.iter(|| rust_36049e91e4a07b55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_36049E91E4A07B55.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_36049e91e4a07b55(regime);
                    bencher.iter(|| reference_36049e91e4a07b55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_38AA4C49299E4433.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_38aa4c49299e4433(regime);
                    bencher.iter(|| rust_38aa4c49299e4433(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_38AA4C49299E4433.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_38aa4c49299e4433(regime);
                    bencher.iter(|| reference_38aa4c49299e4433(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3F96CB8E3D4FCB5E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3f96cb8e3d4fcb5e(regime);
                    bencher.iter(|| rust_3f96cb8e3d4fcb5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F96CB8E3D4FCB5E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f96cb8e3d4fcb5e(regime);
                    bencher.iter(|| reference_3f96cb8e3d4fcb5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_46C03862A84342BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_46c03862a84342bf(regime);
                    bencher.iter(|| rust_46c03862a84342bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_46C03862A84342BF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_46c03862a84342bf(regime);
                    bencher.iter(|| reference_46c03862a84342bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_47E9F5D54BA8B4A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_47e9f5d54ba8b4a0(regime);
                    bencher.iter(|| rust_47e9f5d54ba8b4a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_47E9F5D54BA8B4A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_47e9f5d54ba8b4a0(regime);
                    bencher.iter(|| reference_47e9f5d54ba8b4a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C5D5A5D202AD7D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c5d5a5d202ad7d2(regime);
                    bencher.iter(|| rust_6c5d5a5d202ad7d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C5D5A5D202AD7D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c5d5a5d202ad7d2(regime);
                    bencher.iter(|| reference_6c5d5a5d202ad7d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_716EC9AD4EBBBA5C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_716ec9ad4ebbba5c(regime);
                    bencher.iter(|| rust_716ec9ad4ebbba5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_716EC9AD4EBBBA5C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_716ec9ad4ebbba5c(regime);
                    bencher.iter(|| reference_716ec9ad4ebbba5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_842CE228794B3022.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_842ce228794b3022(regime);
                    bencher.iter(|| rust_842ce228794b3022(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_842CE228794B3022.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_842ce228794b3022(regime);
                    bencher.iter(|| reference_842ce228794b3022(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9F4388D1C6D66A9A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9f4388d1c6d66a9a(regime);
                    bencher.iter(|| rust_9f4388d1c6d66a9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9F4388D1C6D66A9A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9f4388d1c6d66a9a(regime);
                    bencher.iter(|| reference_9f4388d1c6d66a9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A3118C21B601815D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a3118c21b601815d(regime);
                    bencher.iter(|| rust_a3118c21b601815d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A3118C21B601815D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a3118c21b601815d(regime);
                    bencher.iter(|| reference_a3118c21b601815d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A330F96EA71940A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a330f96ea71940a0(regime);
                    bencher.iter(|| rust_a330f96ea71940a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A330F96EA71940A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a330f96ea71940a0(regime);
                    bencher.iter(|| reference_a330f96ea71940a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AA1425BF2717C43E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aa1425bf2717c43e(regime);
                    bencher.iter(|| rust_aa1425bf2717c43e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AA1425BF2717C43E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aa1425bf2717c43e(regime);
                    bencher.iter(|| reference_aa1425bf2717c43e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AAF7556D613BC4A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aaf7556d613bc4a0(regime);
                    bencher.iter(|| rust_aaf7556d613bc4a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AAF7556D613BC4A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aaf7556d613bc4a0(regime);
                    bencher.iter(|| reference_aaf7556d613bc4a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ABB744F78C2766C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_abb744f78c2766c3(regime);
                    bencher.iter(|| rust_abb744f78c2766c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ABB744F78C2766C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_abb744f78c2766c3(regime);
                    bencher.iter(|| reference_abb744f78c2766c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B25EC96865DAD897.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b25ec96865dad897(regime);
                    bencher.iter(|| rust_b25ec96865dad897(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B25EC96865DAD897.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b25ec96865dad897(regime);
                    bencher.iter(|| reference_b25ec96865dad897(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B38E348A52F983D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b38e348a52f983d2(regime);
                    bencher.iter(|| rust_b38e348a52f983d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B38E348A52F983D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b38e348a52f983d2(regime);
                    bencher.iter(|| reference_b38e348a52f983d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF8D4B44374379A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df8d4b44374379a4(regime);
                    bencher.iter(|| rust_df8d4b44374379a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF8D4B44374379A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df8d4b44374379a4(regime);
                    bencher.iter(|| reference_df8d4b44374379a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8D89467D1F3B93E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8d89467d1f3b93e0(regime);
                    bencher.iter(|| rust_8d89467d1f3b93e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8D89467D1F3B93E0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8d89467d1f3b93e0(regime);
                    bencher.iter(|| reference_8d89467d1f3b93e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF109A43F2EF0955.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df109a43f2ef0955(regime);
                    bencher.iter(|| rust_df109a43f2ef0955(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF109A43F2EF0955.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df109a43f2ef0955(regime);
                    bencher.iter(|| reference_df109a43f2ef0955(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E79D79279B60DC69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e79d79279b60dc69(regime);
                    bencher.iter(|| rust_e79d79279b60dc69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E79D79279B60DC69.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e79d79279b60dc69(regime);
                    bencher.iter(|| reference_e79d79279b60dc69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0422713C98D457A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0422713c98d457a5(regime);
                    bencher.iter(|| rust_0422713c98d457a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0422713C98D457A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0422713c98d457a5(regime);
                    bencher.iter(|| reference_0422713c98d457a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_14604CEDAED1AA26.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_14604cedaed1aa26(regime);
                    bencher.iter(|| rust_14604cedaed1aa26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_14604CEDAED1AA26.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_14604cedaed1aa26(regime);
                    bencher.iter(|| reference_14604cedaed1aa26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A257A3EED62DD954.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a257a3eed62dd954(regime);
                    bencher.iter(|| rust_a257a3eed62dd954(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A257A3EED62DD954.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a257a3eed62dd954(regime);
                    bencher.iter(|| reference_a257a3eed62dd954(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D40FC9CFD4D64C20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d40fc9cfd4d64c20(regime);
                    bencher.iter(|| rust_d40fc9cfd4d64c20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D40FC9CFD4D64C20.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d40fc9cfd4d64c20(regime);
                    bencher.iter(|| reference_d40fc9cfd4d64c20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C6F40FF8865E8A36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c6f40ff8865e8a36(regime);
                    bencher.iter(|| native_c6f40ff8865e8a36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C6F40FF8865E8A36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c6f40ff8865e8a36(regime);
                    bencher.iter(|| rust_c6f40ff8865e8a36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C6F40FF8865E8A36.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c6f40ff8865e8a36(regime);
                    bencher.iter(|| reference_c6f40ff8865e8a36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9320C65E54C3DE7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9320c65e54c3de7b(regime);
                    bencher.iter(|| rust_9320c65e54c3de7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9320C65E54C3DE7B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9320c65e54c3de7b(regime);
                    bencher.iter(|| reference_9320c65e54c3de7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_067D2C2436983BB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_067d2c2436983bb2(regime);
                    bencher.iter(|| rust_067d2c2436983bb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_067D2C2436983BB2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_067d2c2436983bb2(regime);
                    bencher.iter(|| reference_067d2c2436983bb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_08D425D20EE00AB6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08d425d20ee00ab6(regime);
                    bencher.iter(|| rust_08d425d20ee00ab6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08D425D20EE00AB6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08d425d20ee00ab6(regime);
                    bencher.iter(|| reference_08d425d20ee00ab6(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_7BBF9CD4DB1D2E94 , REFERENCE_7BBF9CD4DB1D2E94 , RUST_0B56BA022A866EA4 , REFERENCE_0B56BA022A866EA4 , RUST_159699DF8DC05D55 , REFERENCE_159699DF8DC05D55 , RUST_27D8CCC3F2A52A54 , REFERENCE_27D8CCC3F2A52A54 , RUST_36049E91E4A07B55 , REFERENCE_36049E91E4A07B55 , RUST_38AA4C49299E4433 , REFERENCE_38AA4C49299E4433 , RUST_3F96CB8E3D4FCB5E , REFERENCE_3F96CB8E3D4FCB5E , RUST_46C03862A84342BF , REFERENCE_46C03862A84342BF , RUST_47E9F5D54BA8B4A0 , REFERENCE_47E9F5D54BA8B4A0 , RUST_6C5D5A5D202AD7D2 , REFERENCE_6C5D5A5D202AD7D2 , RUST_716EC9AD4EBBBA5C , REFERENCE_716EC9AD4EBBBA5C , RUST_842CE228794B3022 , REFERENCE_842CE228794B3022 , RUST_9F4388D1C6D66A9A , REFERENCE_9F4388D1C6D66A9A , RUST_A3118C21B601815D , REFERENCE_A3118C21B601815D , RUST_A330F96EA71940A0 , REFERENCE_A330F96EA71940A0 , RUST_AA1425BF2717C43E , REFERENCE_AA1425BF2717C43E , RUST_AAF7556D613BC4A0 , REFERENCE_AAF7556D613BC4A0 , RUST_ABB744F78C2766C3 , REFERENCE_ABB744F78C2766C3 , RUST_B25EC96865DAD897 , REFERENCE_B25EC96865DAD897 , RUST_B38E348A52F983D2 , REFERENCE_B38E348A52F983D2 , RUST_DF8D4B44374379A4 , REFERENCE_DF8D4B44374379A4 , RUST_8D89467D1F3B93E0 , REFERENCE_8D89467D1F3B93E0 , RUST_DF109A43F2EF0955 , REFERENCE_DF109A43F2EF0955 , RUST_E79D79279B60DC69 , REFERENCE_E79D79279B60DC69 , RUST_0422713C98D457A5 , REFERENCE_0422713C98D457A5 , RUST_14604CEDAED1AA26 , REFERENCE_14604CEDAED1AA26 , RUST_A257A3EED62DD954 , REFERENCE_A257A3EED62DD954 , RUST_D40FC9CFD4D64C20 , REFERENCE_D40FC9CFD4D64C20 , NATIVE_C6F40FF8865E8A36 , RUST_C6F40FF8865E8A36 , REFERENCE_C6F40FF8865E8A36 , RUST_9320C65E54C3DE7B , REFERENCE_9320C65E54C3DE7B , RUST_067D2C2436983BB2 , REFERENCE_067D2C2436983BB2 , RUST_08D425D20EE00AB6 , REFERENCE_08D425D20EE00AB6] , } , } ,);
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
