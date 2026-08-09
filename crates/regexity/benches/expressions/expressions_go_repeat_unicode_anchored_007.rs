//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_unicode_anchored_007";
regexity::regex!(Native0, "^spec\\.scheduling(.*)$", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^spec\\.scheduling(.*)$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^XCNT\\.(?P<_vcl>[\\w\\-]*)(\\.)*(?P<group>[\\w\\-.+]*)\\.(?P<_field>[\\w\\-.+]*)\\.val",
    dialect = Go
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^XCNT\\.(?P<_vcl>[\\w\\-]*)(\\.)*(?P<group>[\\w\\-.+]*)\\.(?P<_field>[\\w\\-.+]*)\\.val",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^template: (.*):([1-9][0-9]*):([1-9][0-9]*): (executing .*)",
    dialect = Go
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^template: (.*):([1-9][0-9]*):([1-9][0-9]*): (executing .*)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^template: (.*):([0-9]+): (expected end; found (.*))",
    dialect = Go
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^template: (.*):([0-9]+): (expected end; found (.*))",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^template: (.*):([0-9]+): (function \"(.*)\" not defined)",
    dialect = Go
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^template: (.*):([0-9]+): (function \"(.*)\" not defined)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^template: (.*):([0-9]+): (unexpected \"(.*)\" in operand)",
    dialect = Go
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^template: (.*):([0-9]+): (unexpected \"(.*)\" in operand)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^template: (.*):([0-9]+): (.*)", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^template: (.*):([0-9]+): (.*)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^VBE\\.(?P<_vcl>[\\w\\-]*)\\.(?P<backend>[\\w\\-]*)\\.([\\w\\-]*)",
    dialect = Go
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^VBE\\.(?P<_vcl>[\\w\\-]*)\\.(?P<backend>[\\w\\-]*)\\.([\\w\\-]*)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^KVSTORE\\.(?P<id>[\\w\\-]*)\\.(?P<_vcl>[\\w\\-]*)\\.([\\w\\-]*)",
    dialect = Go
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "^KVSTORE\\.(?P<id>[\\w\\-]*)\\.(?P<_vcl>[\\w\\-]*)\\.([\\w\\-]*)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^shoot--(?P<project>.*)--(?P<shoot_and_workerpool>.*)-z(?P<zone_index>.)-(?P<pool_hash>.{5})-(?P<vm_hash>.{5})$",
    dialect = Go
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^shoot--(?P<project>.*)--(?P<shoot_and_workerpool>.*)-z(?P<zone_index>.)-(?P<pool_hash>.{5})-(?P<vm_hash>.{5})$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^executing \"(.*)\" at <(.*)>: ", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^executing \"(.*)\" at <(.*)>: ", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^<svg width=\"([^\"]*)\"", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^<svg width=\"([^\"]*)\"", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^USE \\[([^\\]]*)\\]$", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^USE \\[([^\\]]*)\\]$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^'([^']*)'$", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^'([^']*)'$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^stop-the-world \\((.*)\\)$", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^stop-the-world \\((.*)\\)$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^extension(.*)\\.js$", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^extension(.*)\\.js$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^VBE\\.(?P<_vcl>[\\w\\-]*)\\.goto\\.[[:alnum:]]+\\.\\((?P<backend>\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}\\.\\d{1,3})\\)\\.\\((?P<server>.*)\\)\\.\\(ttl:\\d*\\.\\d*.*\\)",
    dialect = Go
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "^VBE\\.(?P<_vcl>[\\w\\-]*)\\.goto\\.[[:alnum:]]+\\.\\((?P<backend>\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}\\.\\d{1,3})\\)\\.\\((?P<server>.*)\\)\\.\\(ttl:\\d*\\.\\d*.*\\)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^\\[(.*)]:\\d+$", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^\\[(.*)]:\\d+$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^derp([^.]*)\\.tailscale\\.com\\.?$",
    dialect = Go
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^derp([^.]*)\\.tailscale\\.com\\.?$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "(?is)^<!doctype\\s[^>]*>", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "(?is)^<!doctype\\s[^>]*>", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^\\$2[aby]\\$\\d+\\$.{50,}", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^\\$2[aby]\\$\\d+\\$.{50,}", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^HTTP/[0-9.]+\\s+(\\d+)", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^HTTP/[0-9.]+\\s+(\\d+)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "\\Ahttps://github\\.com/[a-zA-Z0-9_.-]+/[a-zA-Z0-9_.-]+/issues/\\d+\\z",
    dialect = Go
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "\\Ahttps://github\\.com/[a-zA-Z0-9_.-]+/[a-zA-Z0-9_.-]+/issues/\\d+\\z",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^temporal version\\s+(\\d+\\.\\d+\\.\\d+\\S*)",
    dialect = Go
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^temporal version\\s+(\\d+\\.\\d+\\.\\d+\\S*)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^User Capacity:\\s+([0-9,]+)\\s+bytes.*$",
    dialect = Go
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^User Capacity:\\s+([0-9,]+)\\s+bytes.*$",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^pub\\s+([a-z0-9]+)\\s\\d+-\\d+-\\d+\\s\\[[A-Z]+\\].*$",
    dialect = Go
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^pub\\s+([a-z0-9]+)\\s\\d+-\\d+-\\d+\\s\\[[A-Z]+\\].*$",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^Device is in\\s+(\\w+)", dialect = Go);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^Device is in\\s+(\\w+)", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^Chain\\s+(\\S+)", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^Chain\\s+(\\S+)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^sleep\\s+(\\d+)$", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^sleep\\s+(\\d+)$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^SMART support is:\\s+(\\w+)$", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^SMART support is:\\s+(\\w+)$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^Chain\\s+(\\S+)\\s+", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^Chain\\s+(\\S+)\\s+", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^pkg:\\s+(\\S+)\\s*$", dialect = Go);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^pkg:\\s+(\\S+)\\s*$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 12853usize,
        id: "f8bc4681b03f23a3",
        pattern: "^spec\\.scheduling(.*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/pkg/apis/node/validation/validation.go",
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
        index: 10901usize,
        id: "d7e13a77f20c69f8",
        pattern: "^XCNT\\.(?P<_vcl>[\\w\\-]*)(\\.)*(?P<group>[\\w\\-.+]*)\\.(?P<_field>[\\w\\-.+]*)\\.val",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/varnish/varnish.go",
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
        index: 12868usize,
        id: "ac75edaacabd43a7",
        pattern: "^template: (.*):([1-9][0-9]*):([1-9][0-9]*): (executing .*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/templates/htmlrenderer.go",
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
        index: 12865usize,
        id: "76f7fc8397f3fdea",
        pattern: "^template: (.*):([0-9]+): (expected end; found (.*))",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/templates/htmlrenderer.go",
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
        index: 12866usize,
        id: "0c0c675ef1edf8ea",
        pattern: "^template: (.*):([0-9]+): (function \"(.*)\" not defined)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/templates/htmlrenderer.go",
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
        index: 12867usize,
        id: "1df885f7488ed887",
        pattern: "^template: (.*):([0-9]+): (unexpected \"(.*)\" in operand)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/templates/htmlrenderer.go",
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
        index: 12864usize,
        id: "c013ce47429a6565",
        pattern: "^template: (.*):([0-9]+): (.*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/templates/htmlrenderer.go",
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
        index: 10888usize,
        id: "0fb518da8f836c05",
        pattern: "^VBE\\.(?P<_vcl>[\\w\\-]*)\\.(?P<backend>[\\w\\-]*)\\.([\\w\\-]*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/varnish/varnish.go",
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
        index: 10787usize,
        id: "e68ba4a21c6214f7",
        pattern: "^KVSTORE\\.(?P<id>[\\w\\-]*)\\.(?P<_vcl>[\\w\\-]*)\\.([\\w\\-]*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/varnish/varnish.go",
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
        index: 16572usize,
        id: "76150baaabf85068",
        pattern: "^shoot--(?P<project>.*)--(?P<shoot_and_workerpool>.*)-z(?P<zone_index>.)-(?P<pool_hash>.{5})-(?P<vm_hash>.{5})$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gardener/inventory/blob/933f544690cf5f010001d216eeba506f51f1b211/pkg/gardener/utils/utils.go#L56",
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
        index: 12501usize,
        id: "aa85eebe1ea79a6a",
        pattern: "^executing \"(.*)\" at <(.*)>: ",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/templates/htmlrenderer.go",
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
        index: 10604usize,
        id: "fb39dcb3bec6592d",
        pattern: "^<svg width=\"([^\"]*)\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/server/badge/badge.go",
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
        index: 16375usize,
        id: "0947cdaf447c81d6",
        pattern: "^USE \\[([^\\]]*)\\]$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/radix29/gossms/blob/41898581bae6eac52fd8473c049e04c0bc727ae7/internal/tui/fakedb_test.go#L213",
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
        index: 8720usize,
        id: "6b82a65c5eeb5a15",
        pattern: "^'([^']*)'$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/client-go/util/jsonpath/parser.go",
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
        index: 15714usize,
        id: "701896ea3606c286",
        pattern: "^stop-the-world \\((.*)\\)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golang/go/blob/603439a1c6f2d37c7f02e246342847056ed04c21/src/internal/trace/event.go#L507",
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
        index: 12506usize,
        id: "79fad2d9017dcf74",
        pattern: "^extension(.*)\\.js$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/server/server.go",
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
        index: 10889usize,
        id: "632b6b976ef8837f",
        pattern: "^VBE\\.(?P<_vcl>[\\w\\-]*)\\.goto\\.[[:alnum:]]+\\.\\((?P<backend>\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}\\.\\d{1,3})\\)\\.\\((?P<server>.*)\\)\\.\\(ttl:\\d*\\.\\d*.*\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/varnish/varnish.go",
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
        index: 11877usize,
        id: "703a06c8ef2f008b",
        pattern: "^\\[(.*)]:\\d+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/util/db/certificate.go",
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
        index: 12470usize,
        id: "177014f61119e36d",
        pattern: "^derp([^.]*)\\.tailscale\\.com\\.?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tailscale/tailscale/blob/af4b7b03633a5fe06e6fc274e27fc369007a0e66/cmd/derper/derper.go",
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
        index: 1630usize,
        id: "3266af0c001cf5cb",
        pattern: "(?is)^<!doctype\\s[^>]*>",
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
        index: 11697usize,
        id: "f7e3a1a90d68ae21",
        pattern: "^\\$2[aby]\\$\\d+\\$.{50,}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/lib/config/guiconfiguration.go",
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
        index: 10734usize,
        id: "dde424ee6655895d",
        pattern: "^HTTP/[0-9.]+\\s+(\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/backend/webdav/api/types.go",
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
        index: 7230usize,
        id: "f600d82524f085ca",
        pattern: "\\Ahttps://github\\.com/[a-zA-Z0-9_.-]+/[a-zA-Z0-9_.-]+/issues/\\d+\\z",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tailscale/tailscale/blob/af4b7b03633a5fe06e6fc274e27fc369007a0e66/cmd/testwrapper/flakytest/flakytest.go",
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
        index: 12869usize,
        id: "737a4c119b6c6750",
        pattern: "^temporal version\\s+(\\d+\\.\\d+\\.\\d+\\S*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/temporalio/temporal/blob/30e0884ac084ecb923b717c3f3f446f72d615e4d/.github/actions/build-docker-images/scripts/main.go",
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
        index: 10886usize,
        id: "f4184be70ae69197",
        pattern: "^User Capacity:\\s+([0-9,]+)\\s+bytes.*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/smart/smart.go",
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
        index: 12803usize,
        id: "a008c2398682126a",
        pattern: "^pub\\s+([a-z0-9]+)\\s\\d+-\\d+-\\d+\\s\\[[A-Z]+\\].*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/util/sourceintegrity/gpg.go",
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
        index: 10707usize,
        id: "b42e5d8d41c9162f",
        pattern: "^Device is in\\s+(\\w+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/smart/smart.go",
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
        index: 10692usize,
        id: "e5cce728eedde591",
        pattern: "^Chain\\s+(\\S+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/iptables/iptables.go",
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
        index: 16143usize,
        id: "28949edd249bc8ce",
        pattern: "^sleep\\s+(\\d+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/dsswift/ion/blob/f43a2a94bd98a4546c8b9b58db3d3bca9434e04c/engine/internal/tools/bash_sleep_gate.go#L50",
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
        index: 10847usize,
        id: "e49cfd38d0bcfd90",
        pattern: "^SMART support is:\\s+(\\w+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/smart/smart.go",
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
        index: 15833usize,
        id: "bff50f2947a165e5",
        pattern: "^Chain\\s+(\\S+)\\s+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/urnetwork/warp/blob/1282bc30232582afeb321f3afc9521c7201161f1/warpctl/run.go#L2086",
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
        index: 16403usize,
        id: "5089f4ee60a7cc61",
        pattern: "^pkg:\\s+(\\S+)\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/test-infra/blob/5ac82dcc21be4d390f90297e23d722c75c2d8117/pkg/benchmarkjunit/parse.go#L34",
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
    fn setup_rust_f8bc4681b03f23a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F8BC4681B03F23A3,
        GROUP_NAME,
        "count_rust_spec_scheduling_f8bc4681b03f23a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f8bc4681b03f23a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f8bc4681b03f23a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f8bc4681b03f23a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f8bc4681b03f23a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f8bc4681b03f23a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f8bc4681b03f23a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f8bc4681b03f23a3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f8bc4681b03f23a3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f8bc4681b03f23a3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f8bc4681b03f23a3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f8bc4681b03f23a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f8bc4681b03f23a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f8bc4681b03f23a3)]
    fn rust_f8bc4681b03f23a3(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f8bc4681b03f23a3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f8bc4681b03f23a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F8BC4681B03F23A3,
        GROUP_NAME,
        "count_rust_spec_scheduling_f8bc4681b03f23a3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f8bc4681b03f23a3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f8bc4681b03f23a3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f8bc4681b03f23a3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f8bc4681b03f23a3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f8bc4681b03f23a3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f8bc4681b03f23a3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f8bc4681b03f23a3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f8bc4681b03f23a3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f8bc4681b03f23a3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f8bc4681b03f23a3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f8bc4681b03f23a3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f8bc4681b03f23a3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f8bc4681b03f23a3)]
    fn reference_f8bc4681b03f23a3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f8bc4681b03f23a3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d7e13a77f20c69f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D7E13A77F20C69F8,
        GROUP_NAME,
        "count_rust_xcnt_p_vcl_w_d7e13a77f20c69f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d7e13a77f20c69f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d7e13a77f20c69f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d7e13a77f20c69f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d7e13a77f20c69f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d7e13a77f20c69f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d7e13a77f20c69f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d7e13a77f20c69f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d7e13a77f20c69f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d7e13a77f20c69f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d7e13a77f20c69f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d7e13a77f20c69f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d7e13a77f20c69f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d7e13a77f20c69f8)]
    fn rust_d7e13a77f20c69f8(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d7e13a77f20c69f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d7e13a77f20c69f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D7E13A77F20C69F8,
        GROUP_NAME,
        "count_rust_xcnt_p_vcl_w_d7e13a77f20c69f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d7e13a77f20c69f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d7e13a77f20c69f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d7e13a77f20c69f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d7e13a77f20c69f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d7e13a77f20c69f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d7e13a77f20c69f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d7e13a77f20c69f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d7e13a77f20c69f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d7e13a77f20c69f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d7e13a77f20c69f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d7e13a77f20c69f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d7e13a77f20c69f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d7e13a77f20c69f8)]
    fn reference_d7e13a77f20c69f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d7e13a77f20c69f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ac75edaacabd43a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AC75EDAACABD43A7,
        GROUP_NAME,
        "count_rust_template_1_9_0_ac75edaacabd43a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ac75edaacabd43a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ac75edaacabd43a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ac75edaacabd43a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ac75edaacabd43a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ac75edaacabd43a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ac75edaacabd43a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ac75edaacabd43a7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ac75edaacabd43a7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ac75edaacabd43a7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ac75edaacabd43a7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ac75edaacabd43a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ac75edaacabd43a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ac75edaacabd43a7)]
    fn rust_ac75edaacabd43a7(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ac75edaacabd43a7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ac75edaacabd43a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AC75EDAACABD43A7,
        GROUP_NAME,
        "count_rust_template_1_9_0_ac75edaacabd43a7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ac75edaacabd43a7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ac75edaacabd43a7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ac75edaacabd43a7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ac75edaacabd43a7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ac75edaacabd43a7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ac75edaacabd43a7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ac75edaacabd43a7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ac75edaacabd43a7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ac75edaacabd43a7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ac75edaacabd43a7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ac75edaacabd43a7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ac75edaacabd43a7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ac75edaacabd43a7)]
    fn reference_ac75edaacabd43a7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ac75edaacabd43a7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_76f7fc8397f3fdea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_76F7FC8397F3FDEA,
        GROUP_NAME,
        "count_rust_template_0_9_expected_76f7fc8397f3fdea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_76f7fc8397f3fdea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_76f7fc8397f3fdea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_76f7fc8397f3fdea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_76f7fc8397f3fdea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_76f7fc8397f3fdea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_76f7fc8397f3fdea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_76f7fc8397f3fdea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_76f7fc8397f3fdea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_76f7fc8397f3fdea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_76f7fc8397f3fdea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_76f7fc8397f3fdea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_76f7fc8397f3fdea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_76f7fc8397f3fdea)]
    fn rust_76f7fc8397f3fdea(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_76f7fc8397f3fdea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_76f7fc8397f3fdea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_76F7FC8397F3FDEA,
        GROUP_NAME,
        "count_rust_template_0_9_expected_76f7fc8397f3fdea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_76f7fc8397f3fdea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_76f7fc8397f3fdea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_76f7fc8397f3fdea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_76f7fc8397f3fdea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_76f7fc8397f3fdea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_76f7fc8397f3fdea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_76f7fc8397f3fdea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_76f7fc8397f3fdea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_76f7fc8397f3fdea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_76f7fc8397f3fdea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_76f7fc8397f3fdea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_76f7fc8397f3fdea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_76f7fc8397f3fdea)]
    fn reference_76f7fc8397f3fdea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_76f7fc8397f3fdea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0c0c675ef1edf8ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0C0C675EF1EDF8EA,
        GROUP_NAME,
        "count_rust_template_0_9_function_0c0c675ef1edf8ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0c0c675ef1edf8ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0c0c675ef1edf8ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0c0c675ef1edf8ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0c0c675ef1edf8ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0c0c675ef1edf8ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0c0c675ef1edf8ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0c0c675ef1edf8ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0c0c675ef1edf8ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0c0c675ef1edf8ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0c0c675ef1edf8ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0c0c675ef1edf8ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0c0c675ef1edf8ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0c0c675ef1edf8ea)]
    fn rust_0c0c675ef1edf8ea(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0c0c675ef1edf8ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0c0c675ef1edf8ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0C0C675EF1EDF8EA,
        GROUP_NAME,
        "count_rust_template_0_9_function_0c0c675ef1edf8ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0c0c675ef1edf8ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0c0c675ef1edf8ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0c0c675ef1edf8ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0c0c675ef1edf8ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0c0c675ef1edf8ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0c0c675ef1edf8ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0c0c675ef1edf8ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0c0c675ef1edf8ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0c0c675ef1edf8ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0c0c675ef1edf8ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0c0c675ef1edf8ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0c0c675ef1edf8ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0c0c675ef1edf8ea)]
    fn reference_0c0c675ef1edf8ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0c0c675ef1edf8ea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1df885f7488ed887(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1DF885F7488ED887,
        GROUP_NAME,
        "count_rust_template_0_9_unexpected_1df885f7488ed887"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1df885f7488ed887)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1df885f7488ed887)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1df885f7488ed887)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1df885f7488ed887)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1df885f7488ed887)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1df885f7488ed887)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1df885f7488ed887)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1df885f7488ed887)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1df885f7488ed887)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1df885f7488ed887)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1df885f7488ed887)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1df885f7488ed887)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1df885f7488ed887)]
    fn rust_1df885f7488ed887(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1df885f7488ed887"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1df885f7488ed887(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1DF885F7488ED887,
        GROUP_NAME,
        "count_rust_template_0_9_unexpected_1df885f7488ed887"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1df885f7488ed887)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1df885f7488ed887)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1df885f7488ed887)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1df885f7488ed887)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1df885f7488ed887)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1df885f7488ed887)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1df885f7488ed887)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1df885f7488ed887)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1df885f7488ed887)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1df885f7488ed887)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1df885f7488ed887)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1df885f7488ed887)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1df885f7488ed887)]
    fn reference_1df885f7488ed887(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1df885f7488ed887"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c013ce47429a6565(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C013CE47429A6565,
        GROUP_NAME,
        "count_rust_template_0_9_c013ce47429a6565"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c013ce47429a6565)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c013ce47429a6565)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c013ce47429a6565)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c013ce47429a6565)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c013ce47429a6565)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c013ce47429a6565)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c013ce47429a6565)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c013ce47429a6565)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c013ce47429a6565)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c013ce47429a6565)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c013ce47429a6565)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c013ce47429a6565)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c013ce47429a6565)]
    fn rust_c013ce47429a6565(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c013ce47429a6565"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c013ce47429a6565(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C013CE47429A6565,
        GROUP_NAME,
        "count_rust_template_0_9_c013ce47429a6565"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c013ce47429a6565)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c013ce47429a6565)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c013ce47429a6565)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c013ce47429a6565)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c013ce47429a6565)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c013ce47429a6565)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c013ce47429a6565)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c013ce47429a6565)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c013ce47429a6565)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c013ce47429a6565)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c013ce47429a6565)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c013ce47429a6565)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c013ce47429a6565)]
    fn reference_c013ce47429a6565(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c013ce47429a6565"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0fb518da8f836c05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0FB518DA8F836C05,
        GROUP_NAME,
        "count_rust_vbe_p_vcl_w_0fb518da8f836c05"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0fb518da8f836c05)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0fb518da8f836c05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0fb518da8f836c05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0fb518da8f836c05)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0fb518da8f836c05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0fb518da8f836c05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0fb518da8f836c05)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0fb518da8f836c05)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0fb518da8f836c05)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0fb518da8f836c05)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0fb518da8f836c05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0fb518da8f836c05)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0fb518da8f836c05)]
    fn rust_0fb518da8f836c05(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0fb518da8f836c05"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0fb518da8f836c05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0FB518DA8F836C05,
        GROUP_NAME,
        "count_rust_vbe_p_vcl_w_0fb518da8f836c05"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0fb518da8f836c05)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0fb518da8f836c05)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0fb518da8f836c05)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0fb518da8f836c05)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0fb518da8f836c05)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0fb518da8f836c05)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0fb518da8f836c05)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0fb518da8f836c05)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0fb518da8f836c05)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0fb518da8f836c05)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0fb518da8f836c05)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0fb518da8f836c05)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0fb518da8f836c05)]
    fn reference_0fb518da8f836c05(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0fb518da8f836c05"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e68ba4a21c6214f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E68BA4A21C6214F7,
        GROUP_NAME,
        "count_rust_kvstore_p_id_w_e68ba4a21c6214f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e68ba4a21c6214f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e68ba4a21c6214f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e68ba4a21c6214f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e68ba4a21c6214f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e68ba4a21c6214f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e68ba4a21c6214f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e68ba4a21c6214f7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e68ba4a21c6214f7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e68ba4a21c6214f7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e68ba4a21c6214f7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e68ba4a21c6214f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e68ba4a21c6214f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e68ba4a21c6214f7)]
    fn rust_e68ba4a21c6214f7(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e68ba4a21c6214f7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e68ba4a21c6214f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E68BA4A21C6214F7,
        GROUP_NAME,
        "count_rust_kvstore_p_id_w_e68ba4a21c6214f7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e68ba4a21c6214f7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e68ba4a21c6214f7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e68ba4a21c6214f7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e68ba4a21c6214f7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e68ba4a21c6214f7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e68ba4a21c6214f7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e68ba4a21c6214f7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e68ba4a21c6214f7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e68ba4a21c6214f7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e68ba4a21c6214f7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e68ba4a21c6214f7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e68ba4a21c6214f7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e68ba4a21c6214f7)]
    fn reference_e68ba4a21c6214f7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e68ba4a21c6214f7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_76150baaabf85068(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_76150BAAABF85068,
        GROUP_NAME,
        "count_rust_shoot_p_project_p_76150baaabf85068"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_76150baaabf85068)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_76150baaabf85068)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_76150baaabf85068)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_76150baaabf85068)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_76150baaabf85068)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_76150baaabf85068)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_76150baaabf85068)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_76150baaabf85068)]
    #[bench::space_run(args = (8usize), setup = setup_rust_76150baaabf85068)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_76150baaabf85068)]
    #[bench::alternating(args = (10usize), setup = setup_rust_76150baaabf85068)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_76150baaabf85068)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_76150baaabf85068)]
    fn rust_76150baaabf85068(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_76150baaabf85068"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_76150baaabf85068(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_76150BAAABF85068,
        GROUP_NAME,
        "count_rust_shoot_p_project_p_76150baaabf85068"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_76150baaabf85068)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_76150baaabf85068)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_76150baaabf85068)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_76150baaabf85068)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_76150baaabf85068)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_76150baaabf85068)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_76150baaabf85068)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_76150baaabf85068)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_76150baaabf85068)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_76150baaabf85068)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_76150baaabf85068)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_76150baaabf85068)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_76150baaabf85068)]
    fn reference_76150baaabf85068(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_76150baaabf85068"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aa85eebe1ea79a6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AA85EEBE1EA79A6A,
        GROUP_NAME,
        "count_rust_executing_at_aa85eebe1ea79a6a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aa85eebe1ea79a6a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aa85eebe1ea79a6a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aa85eebe1ea79a6a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aa85eebe1ea79a6a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aa85eebe1ea79a6a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aa85eebe1ea79a6a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aa85eebe1ea79a6a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aa85eebe1ea79a6a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aa85eebe1ea79a6a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aa85eebe1ea79a6a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aa85eebe1ea79a6a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aa85eebe1ea79a6a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aa85eebe1ea79a6a)]
    fn rust_aa85eebe1ea79a6a(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aa85eebe1ea79a6a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aa85eebe1ea79a6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AA85EEBE1EA79A6A,
        GROUP_NAME,
        "count_rust_executing_at_aa85eebe1ea79a6a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aa85eebe1ea79a6a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aa85eebe1ea79a6a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aa85eebe1ea79a6a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aa85eebe1ea79a6a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aa85eebe1ea79a6a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aa85eebe1ea79a6a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aa85eebe1ea79a6a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aa85eebe1ea79a6a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aa85eebe1ea79a6a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aa85eebe1ea79a6a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aa85eebe1ea79a6a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aa85eebe1ea79a6a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aa85eebe1ea79a6a)]
    fn reference_aa85eebe1ea79a6a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aa85eebe1ea79a6a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fb39dcb3bec6592d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FB39DCB3BEC6592D,
        GROUP_NAME,
        "count_rust_svg_width_fb39dcb3bec6592d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fb39dcb3bec6592d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fb39dcb3bec6592d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fb39dcb3bec6592d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fb39dcb3bec6592d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fb39dcb3bec6592d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fb39dcb3bec6592d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fb39dcb3bec6592d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fb39dcb3bec6592d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fb39dcb3bec6592d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fb39dcb3bec6592d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fb39dcb3bec6592d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fb39dcb3bec6592d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fb39dcb3bec6592d)]
    fn rust_fb39dcb3bec6592d(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fb39dcb3bec6592d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fb39dcb3bec6592d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FB39DCB3BEC6592D,
        GROUP_NAME,
        "count_rust_svg_width_fb39dcb3bec6592d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fb39dcb3bec6592d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fb39dcb3bec6592d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fb39dcb3bec6592d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fb39dcb3bec6592d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fb39dcb3bec6592d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fb39dcb3bec6592d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fb39dcb3bec6592d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fb39dcb3bec6592d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fb39dcb3bec6592d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fb39dcb3bec6592d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fb39dcb3bec6592d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fb39dcb3bec6592d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fb39dcb3bec6592d)]
    fn reference_fb39dcb3bec6592d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fb39dcb3bec6592d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0947cdaf447c81d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0947CDAF447C81D6, GROUP_NAME, "count_rust_use_0947cdaf447c81d6")]
    #[bench::empty(args = (0usize), setup = setup_rust_0947cdaf447c81d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0947cdaf447c81d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0947cdaf447c81d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0947cdaf447c81d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0947cdaf447c81d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0947cdaf447c81d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0947cdaf447c81d6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0947cdaf447c81d6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0947cdaf447c81d6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0947cdaf447c81d6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0947cdaf447c81d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0947cdaf447c81d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0947cdaf447c81d6)]
    fn rust_0947cdaf447c81d6(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0947cdaf447c81d6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0947cdaf447c81d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0947CDAF447C81D6,
        GROUP_NAME,
        "count_rust_use_0947cdaf447c81d6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0947cdaf447c81d6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0947cdaf447c81d6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0947cdaf447c81d6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0947cdaf447c81d6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0947cdaf447c81d6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0947cdaf447c81d6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0947cdaf447c81d6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0947cdaf447c81d6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0947cdaf447c81d6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0947cdaf447c81d6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0947cdaf447c81d6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0947cdaf447c81d6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0947cdaf447c81d6)]
    fn reference_0947cdaf447c81d6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0947cdaf447c81d6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6b82a65c5eeb5a15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6B82A65C5EEB5A15,
        GROUP_NAME,
        "count_rust_pattern_6b82a65c5eeb5a15"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6b82a65c5eeb5a15)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6b82a65c5eeb5a15)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6b82a65c5eeb5a15)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6b82a65c5eeb5a15)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6b82a65c5eeb5a15)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6b82a65c5eeb5a15)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6b82a65c5eeb5a15)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6b82a65c5eeb5a15)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6b82a65c5eeb5a15)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6b82a65c5eeb5a15)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6b82a65c5eeb5a15)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6b82a65c5eeb5a15)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6b82a65c5eeb5a15)]
    fn rust_6b82a65c5eeb5a15(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6b82a65c5eeb5a15"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6b82a65c5eeb5a15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6B82A65C5EEB5A15,
        GROUP_NAME,
        "count_rust_pattern_6b82a65c5eeb5a15"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6b82a65c5eeb5a15)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6b82a65c5eeb5a15)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6b82a65c5eeb5a15)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6b82a65c5eeb5a15)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6b82a65c5eeb5a15)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6b82a65c5eeb5a15)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6b82a65c5eeb5a15)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6b82a65c5eeb5a15)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6b82a65c5eeb5a15)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6b82a65c5eeb5a15)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6b82a65c5eeb5a15)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6b82a65c5eeb5a15)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6b82a65c5eeb5a15)]
    fn reference_6b82a65c5eeb5a15(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6b82a65c5eeb5a15"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_701896ea3606c286(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_701896EA3606C286,
        GROUP_NAME,
        "count_rust_stop_the_world_701896ea3606c286"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_701896ea3606c286)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_701896ea3606c286)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_701896ea3606c286)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_701896ea3606c286)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_701896ea3606c286)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_701896ea3606c286)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_701896ea3606c286)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_701896ea3606c286)]
    #[bench::space_run(args = (8usize), setup = setup_rust_701896ea3606c286)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_701896ea3606c286)]
    #[bench::alternating(args = (10usize), setup = setup_rust_701896ea3606c286)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_701896ea3606c286)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_701896ea3606c286)]
    fn rust_701896ea3606c286(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_701896ea3606c286"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_701896ea3606c286(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_701896EA3606C286,
        GROUP_NAME,
        "count_rust_stop_the_world_701896ea3606c286"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_701896ea3606c286)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_701896ea3606c286)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_701896ea3606c286)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_701896ea3606c286)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_701896ea3606c286)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_701896ea3606c286)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_701896ea3606c286)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_701896ea3606c286)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_701896ea3606c286)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_701896ea3606c286)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_701896ea3606c286)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_701896ea3606c286)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_701896ea3606c286)]
    fn reference_701896ea3606c286(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_701896ea3606c286"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_79fad2d9017dcf74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_79FAD2D9017DCF74,
        GROUP_NAME,
        "count_rust_extension_js_79fad2d9017dcf74"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_79fad2d9017dcf74)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_79fad2d9017dcf74)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_79fad2d9017dcf74)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_79fad2d9017dcf74)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_79fad2d9017dcf74)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_79fad2d9017dcf74)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_79fad2d9017dcf74)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_79fad2d9017dcf74)]
    #[bench::space_run(args = (8usize), setup = setup_rust_79fad2d9017dcf74)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_79fad2d9017dcf74)]
    #[bench::alternating(args = (10usize), setup = setup_rust_79fad2d9017dcf74)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_79fad2d9017dcf74)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_79fad2d9017dcf74)]
    fn rust_79fad2d9017dcf74(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_79fad2d9017dcf74"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_79fad2d9017dcf74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_79FAD2D9017DCF74,
        GROUP_NAME,
        "count_rust_extension_js_79fad2d9017dcf74"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_79fad2d9017dcf74)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_79fad2d9017dcf74)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_79fad2d9017dcf74)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_79fad2d9017dcf74)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_79fad2d9017dcf74)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_79fad2d9017dcf74)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_79fad2d9017dcf74)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_79fad2d9017dcf74)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_79fad2d9017dcf74)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_79fad2d9017dcf74)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_79fad2d9017dcf74)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_79fad2d9017dcf74)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_79fad2d9017dcf74)]
    fn reference_79fad2d9017dcf74(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_79fad2d9017dcf74"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_632b6b976ef8837f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_632B6B976EF8837F,
        GROUP_NAME,
        "count_rust_vbe_p_vcl_w_632b6b976ef8837f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_632b6b976ef8837f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_632b6b976ef8837f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_632b6b976ef8837f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_632b6b976ef8837f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_632b6b976ef8837f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_632b6b976ef8837f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_632b6b976ef8837f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_632b6b976ef8837f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_632b6b976ef8837f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_632b6b976ef8837f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_632b6b976ef8837f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_632b6b976ef8837f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_632b6b976ef8837f)]
    fn rust_632b6b976ef8837f(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_632b6b976ef8837f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_632b6b976ef8837f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_632B6B976EF8837F,
        GROUP_NAME,
        "count_rust_vbe_p_vcl_w_632b6b976ef8837f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_632b6b976ef8837f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_632b6b976ef8837f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_632b6b976ef8837f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_632b6b976ef8837f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_632b6b976ef8837f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_632b6b976ef8837f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_632b6b976ef8837f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_632b6b976ef8837f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_632b6b976ef8837f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_632b6b976ef8837f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_632b6b976ef8837f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_632b6b976ef8837f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_632b6b976ef8837f)]
    fn reference_632b6b976ef8837f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_632b6b976ef8837f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_703a06c8ef2f008b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_703A06C8EF2F008B, GROUP_NAME, "count_rust_d_703a06c8ef2f008b")]
    #[bench::empty(args = (0usize), setup = setup_rust_703a06c8ef2f008b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_703a06c8ef2f008b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_703a06c8ef2f008b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_703a06c8ef2f008b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_703a06c8ef2f008b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_703a06c8ef2f008b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_703a06c8ef2f008b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_703a06c8ef2f008b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_703a06c8ef2f008b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_703a06c8ef2f008b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_703a06c8ef2f008b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_703a06c8ef2f008b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_703a06c8ef2f008b)]
    fn rust_703a06c8ef2f008b(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_703a06c8ef2f008b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_703a06c8ef2f008b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_703A06C8EF2F008B,
        GROUP_NAME,
        "count_rust_d_703a06c8ef2f008b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_703a06c8ef2f008b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_703a06c8ef2f008b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_703a06c8ef2f008b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_703a06c8ef2f008b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_703a06c8ef2f008b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_703a06c8ef2f008b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_703a06c8ef2f008b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_703a06c8ef2f008b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_703a06c8ef2f008b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_703a06c8ef2f008b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_703a06c8ef2f008b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_703a06c8ef2f008b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_703a06c8ef2f008b)]
    fn reference_703a06c8ef2f008b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_703a06c8ef2f008b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_177014f61119e36d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_177014F61119E36D,
        GROUP_NAME,
        "count_rust_derp_tailscale_com_177014f61119e36d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_177014f61119e36d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_177014f61119e36d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_177014f61119e36d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_177014f61119e36d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_177014f61119e36d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_177014f61119e36d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_177014f61119e36d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_177014f61119e36d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_177014f61119e36d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_177014f61119e36d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_177014f61119e36d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_177014f61119e36d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_177014f61119e36d)]
    fn rust_177014f61119e36d(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_177014f61119e36d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_177014f61119e36d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_177014F61119E36D,
        GROUP_NAME,
        "count_rust_derp_tailscale_com_177014f61119e36d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_177014f61119e36d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_177014f61119e36d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_177014f61119e36d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_177014f61119e36d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_177014f61119e36d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_177014f61119e36d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_177014f61119e36d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_177014f61119e36d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_177014f61119e36d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_177014f61119e36d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_177014f61119e36d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_177014f61119e36d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_177014f61119e36d)]
    fn reference_177014f61119e36d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_177014f61119e36d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3266af0c001cf5cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3266AF0C001CF5CB,
        GROUP_NAME,
        "count_rust_is_doctype_s_3266af0c001cf5cb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3266af0c001cf5cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3266af0c001cf5cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3266af0c001cf5cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3266af0c001cf5cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3266af0c001cf5cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3266af0c001cf5cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3266af0c001cf5cb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3266af0c001cf5cb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3266af0c001cf5cb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3266af0c001cf5cb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3266af0c001cf5cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3266af0c001cf5cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3266af0c001cf5cb)]
    fn rust_3266af0c001cf5cb(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3266af0c001cf5cb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3266af0c001cf5cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3266AF0C001CF5CB,
        GROUP_NAME,
        "count_rust_is_doctype_s_3266af0c001cf5cb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3266af0c001cf5cb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3266af0c001cf5cb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3266af0c001cf5cb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3266af0c001cf5cb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3266af0c001cf5cb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3266af0c001cf5cb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3266af0c001cf5cb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3266af0c001cf5cb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3266af0c001cf5cb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3266af0c001cf5cb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3266af0c001cf5cb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3266af0c001cf5cb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3266af0c001cf5cb)]
    fn reference_3266af0c001cf5cb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3266af0c001cf5cb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f7e3a1a90d68ae21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F7E3A1A90D68AE21,
        GROUP_NAME,
        "count_rust_2_aby_d_50_f7e3a1a90d68ae21"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f7e3a1a90d68ae21)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f7e3a1a90d68ae21)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f7e3a1a90d68ae21)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f7e3a1a90d68ae21)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f7e3a1a90d68ae21)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f7e3a1a90d68ae21)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f7e3a1a90d68ae21)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f7e3a1a90d68ae21)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f7e3a1a90d68ae21)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f7e3a1a90d68ae21)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f7e3a1a90d68ae21)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f7e3a1a90d68ae21)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f7e3a1a90d68ae21)]
    fn rust_f7e3a1a90d68ae21(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f7e3a1a90d68ae21"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7e3a1a90d68ae21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7E3A1A90D68AE21,
        GROUP_NAME,
        "count_rust_2_aby_d_50_f7e3a1a90d68ae21"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7e3a1a90d68ae21)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7e3a1a90d68ae21)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7e3a1a90d68ae21)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7e3a1a90d68ae21)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7e3a1a90d68ae21)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7e3a1a90d68ae21)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7e3a1a90d68ae21)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7e3a1a90d68ae21)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7e3a1a90d68ae21)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7e3a1a90d68ae21)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7e3a1a90d68ae21)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7e3a1a90d68ae21)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7e3a1a90d68ae21)]
    fn reference_f7e3a1a90d68ae21(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7e3a1a90d68ae21"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dde424ee6655895d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DDE424EE6655895D,
        GROUP_NAME,
        "count_rust_http_0_9_s_dde424ee6655895d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dde424ee6655895d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dde424ee6655895d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dde424ee6655895d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dde424ee6655895d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dde424ee6655895d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dde424ee6655895d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dde424ee6655895d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dde424ee6655895d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dde424ee6655895d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dde424ee6655895d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dde424ee6655895d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dde424ee6655895d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dde424ee6655895d)]
    fn rust_dde424ee6655895d(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dde424ee6655895d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dde424ee6655895d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DDE424EE6655895D,
        GROUP_NAME,
        "count_rust_http_0_9_s_dde424ee6655895d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dde424ee6655895d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dde424ee6655895d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dde424ee6655895d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dde424ee6655895d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dde424ee6655895d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dde424ee6655895d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dde424ee6655895d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dde424ee6655895d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dde424ee6655895d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dde424ee6655895d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dde424ee6655895d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dde424ee6655895d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dde424ee6655895d)]
    fn reference_dde424ee6655895d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dde424ee6655895d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f600d82524f085ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F600D82524F085CA,
        GROUP_NAME,
        "count_rust_ahttps_github_com_a_f600d82524f085ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f600d82524f085ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f600d82524f085ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f600d82524f085ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f600d82524f085ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f600d82524f085ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f600d82524f085ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f600d82524f085ca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f600d82524f085ca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f600d82524f085ca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f600d82524f085ca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f600d82524f085ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f600d82524f085ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f600d82524f085ca)]
    fn rust_f600d82524f085ca(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f600d82524f085ca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f600d82524f085ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F600D82524F085CA,
        GROUP_NAME,
        "count_rust_ahttps_github_com_a_f600d82524f085ca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f600d82524f085ca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f600d82524f085ca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f600d82524f085ca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f600d82524f085ca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f600d82524f085ca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f600d82524f085ca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f600d82524f085ca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f600d82524f085ca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f600d82524f085ca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f600d82524f085ca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f600d82524f085ca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f600d82524f085ca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f600d82524f085ca)]
    fn reference_f600d82524f085ca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f600d82524f085ca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_737a4c119b6c6750(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_737A4C119B6C6750,
        GROUP_NAME,
        "count_rust_temporal_version_s_d_737a4c119b6c6750"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_737a4c119b6c6750)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_737a4c119b6c6750)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_737a4c119b6c6750)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_737a4c119b6c6750)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_737a4c119b6c6750)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_737a4c119b6c6750)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_737a4c119b6c6750)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_737a4c119b6c6750)]
    #[bench::space_run(args = (8usize), setup = setup_rust_737a4c119b6c6750)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_737a4c119b6c6750)]
    #[bench::alternating(args = (10usize), setup = setup_rust_737a4c119b6c6750)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_737a4c119b6c6750)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_737a4c119b6c6750)]
    fn rust_737a4c119b6c6750(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_737a4c119b6c6750"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_737a4c119b6c6750(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_737A4C119B6C6750,
        GROUP_NAME,
        "count_rust_temporal_version_s_d_737a4c119b6c6750"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_737a4c119b6c6750)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_737a4c119b6c6750)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_737a4c119b6c6750)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_737a4c119b6c6750)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_737a4c119b6c6750)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_737a4c119b6c6750)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_737a4c119b6c6750)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_737a4c119b6c6750)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_737a4c119b6c6750)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_737a4c119b6c6750)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_737a4c119b6c6750)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_737a4c119b6c6750)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_737a4c119b6c6750)]
    fn reference_737a4c119b6c6750(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_737a4c119b6c6750"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f4184be70ae69197(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F4184BE70AE69197,
        GROUP_NAME,
        "count_rust_user_capacity_s_0_f4184be70ae69197"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f4184be70ae69197)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f4184be70ae69197)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f4184be70ae69197)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f4184be70ae69197)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f4184be70ae69197)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f4184be70ae69197)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f4184be70ae69197)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f4184be70ae69197)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f4184be70ae69197)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f4184be70ae69197)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f4184be70ae69197)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f4184be70ae69197)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f4184be70ae69197)]
    fn rust_f4184be70ae69197(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f4184be70ae69197"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f4184be70ae69197(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F4184BE70AE69197,
        GROUP_NAME,
        "count_rust_user_capacity_s_0_f4184be70ae69197"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f4184be70ae69197)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f4184be70ae69197)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f4184be70ae69197)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f4184be70ae69197)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f4184be70ae69197)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f4184be70ae69197)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f4184be70ae69197)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f4184be70ae69197)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f4184be70ae69197)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f4184be70ae69197)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f4184be70ae69197)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f4184be70ae69197)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f4184be70ae69197)]
    fn reference_f4184be70ae69197(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f4184be70ae69197"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a008c2398682126a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A008C2398682126A,
        GROUP_NAME,
        "count_rust_pub_s_a_z0_a008c2398682126a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a008c2398682126a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a008c2398682126a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a008c2398682126a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a008c2398682126a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a008c2398682126a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a008c2398682126a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a008c2398682126a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a008c2398682126a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a008c2398682126a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a008c2398682126a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a008c2398682126a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a008c2398682126a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a008c2398682126a)]
    fn rust_a008c2398682126a(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a008c2398682126a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a008c2398682126a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A008C2398682126A,
        GROUP_NAME,
        "count_rust_pub_s_a_z0_a008c2398682126a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a008c2398682126a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a008c2398682126a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a008c2398682126a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a008c2398682126a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a008c2398682126a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a008c2398682126a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a008c2398682126a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a008c2398682126a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a008c2398682126a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a008c2398682126a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a008c2398682126a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a008c2398682126a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a008c2398682126a)]
    fn reference_a008c2398682126a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a008c2398682126a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b42e5d8d41c9162f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B42E5D8D41C9162F,
        GROUP_NAME,
        "count_rust_device_is_in_s_b42e5d8d41c9162f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b42e5d8d41c9162f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b42e5d8d41c9162f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b42e5d8d41c9162f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b42e5d8d41c9162f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b42e5d8d41c9162f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b42e5d8d41c9162f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b42e5d8d41c9162f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b42e5d8d41c9162f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b42e5d8d41c9162f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b42e5d8d41c9162f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b42e5d8d41c9162f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b42e5d8d41c9162f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b42e5d8d41c9162f)]
    fn rust_b42e5d8d41c9162f(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b42e5d8d41c9162f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b42e5d8d41c9162f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B42E5D8D41C9162F,
        GROUP_NAME,
        "count_rust_device_is_in_s_b42e5d8d41c9162f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b42e5d8d41c9162f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b42e5d8d41c9162f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b42e5d8d41c9162f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b42e5d8d41c9162f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b42e5d8d41c9162f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b42e5d8d41c9162f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b42e5d8d41c9162f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b42e5d8d41c9162f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b42e5d8d41c9162f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b42e5d8d41c9162f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b42e5d8d41c9162f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b42e5d8d41c9162f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b42e5d8d41c9162f)]
    fn reference_b42e5d8d41c9162f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b42e5d8d41c9162f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e5cce728eedde591(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E5CCE728EEDDE591,
        GROUP_NAME,
        "count_rust_chain_s_s_e5cce728eedde591"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e5cce728eedde591)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e5cce728eedde591)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e5cce728eedde591)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e5cce728eedde591)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e5cce728eedde591)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e5cce728eedde591)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e5cce728eedde591)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e5cce728eedde591)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e5cce728eedde591)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e5cce728eedde591)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e5cce728eedde591)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e5cce728eedde591)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e5cce728eedde591)]
    fn rust_e5cce728eedde591(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e5cce728eedde591"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e5cce728eedde591(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E5CCE728EEDDE591,
        GROUP_NAME,
        "count_rust_chain_s_s_e5cce728eedde591"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e5cce728eedde591)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e5cce728eedde591)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e5cce728eedde591)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e5cce728eedde591)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e5cce728eedde591)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e5cce728eedde591)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e5cce728eedde591)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e5cce728eedde591)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e5cce728eedde591)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e5cce728eedde591)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e5cce728eedde591)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e5cce728eedde591)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e5cce728eedde591)]
    fn reference_e5cce728eedde591(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e5cce728eedde591"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_28949edd249bc8ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_28949EDD249BC8CE,
        GROUP_NAME,
        "count_rust_sleep_s_d_28949edd249bc8ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_28949edd249bc8ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_28949edd249bc8ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_28949edd249bc8ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_28949edd249bc8ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_28949edd249bc8ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_28949edd249bc8ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_28949edd249bc8ce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_28949edd249bc8ce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_28949edd249bc8ce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_28949edd249bc8ce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_28949edd249bc8ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_28949edd249bc8ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_28949edd249bc8ce)]
    fn rust_28949edd249bc8ce(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_28949edd249bc8ce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28949edd249bc8ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28949EDD249BC8CE,
        GROUP_NAME,
        "count_rust_sleep_s_d_28949edd249bc8ce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28949edd249bc8ce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28949edd249bc8ce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28949edd249bc8ce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28949edd249bc8ce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28949edd249bc8ce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28949edd249bc8ce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28949edd249bc8ce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28949edd249bc8ce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28949edd249bc8ce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28949edd249bc8ce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28949edd249bc8ce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28949edd249bc8ce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28949edd249bc8ce)]
    fn reference_28949edd249bc8ce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28949edd249bc8ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e49cfd38d0bcfd90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E49CFD38D0BCFD90,
        GROUP_NAME,
        "count_rust_smart_support_is_s_e49cfd38d0bcfd90"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e49cfd38d0bcfd90)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e49cfd38d0bcfd90)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e49cfd38d0bcfd90)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e49cfd38d0bcfd90)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e49cfd38d0bcfd90)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e49cfd38d0bcfd90)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e49cfd38d0bcfd90)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e49cfd38d0bcfd90)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e49cfd38d0bcfd90)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e49cfd38d0bcfd90)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e49cfd38d0bcfd90)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e49cfd38d0bcfd90)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e49cfd38d0bcfd90)]
    fn rust_e49cfd38d0bcfd90(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e49cfd38d0bcfd90"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e49cfd38d0bcfd90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E49CFD38D0BCFD90,
        GROUP_NAME,
        "count_rust_smart_support_is_s_e49cfd38d0bcfd90"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e49cfd38d0bcfd90)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e49cfd38d0bcfd90)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e49cfd38d0bcfd90)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e49cfd38d0bcfd90)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e49cfd38d0bcfd90)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e49cfd38d0bcfd90)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e49cfd38d0bcfd90)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e49cfd38d0bcfd90)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e49cfd38d0bcfd90)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e49cfd38d0bcfd90)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e49cfd38d0bcfd90)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e49cfd38d0bcfd90)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e49cfd38d0bcfd90)]
    fn reference_e49cfd38d0bcfd90(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e49cfd38d0bcfd90"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bff50f2947a165e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BFF50F2947A165E5,
        GROUP_NAME,
        "count_rust_chain_s_s_s_bff50f2947a165e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bff50f2947a165e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bff50f2947a165e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bff50f2947a165e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bff50f2947a165e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bff50f2947a165e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bff50f2947a165e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bff50f2947a165e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bff50f2947a165e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bff50f2947a165e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bff50f2947a165e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bff50f2947a165e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bff50f2947a165e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bff50f2947a165e5)]
    fn rust_bff50f2947a165e5(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bff50f2947a165e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bff50f2947a165e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BFF50F2947A165E5,
        GROUP_NAME,
        "count_rust_chain_s_s_s_bff50f2947a165e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bff50f2947a165e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bff50f2947a165e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bff50f2947a165e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bff50f2947a165e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bff50f2947a165e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bff50f2947a165e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bff50f2947a165e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bff50f2947a165e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bff50f2947a165e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bff50f2947a165e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bff50f2947a165e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bff50f2947a165e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bff50f2947a165e5)]
    fn reference_bff50f2947a165e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bff50f2947a165e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5089f4ee60a7cc61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5089F4EE60A7CC61,
        GROUP_NAME,
        "count_rust_pkg_s_s_s_5089f4ee60a7cc61"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5089f4ee60a7cc61)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5089f4ee60a7cc61)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5089f4ee60a7cc61)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5089f4ee60a7cc61)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5089f4ee60a7cc61)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5089f4ee60a7cc61)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5089f4ee60a7cc61)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5089f4ee60a7cc61)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5089f4ee60a7cc61)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5089f4ee60a7cc61)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5089f4ee60a7cc61)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5089f4ee60a7cc61)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5089f4ee60a7cc61)]
    fn rust_5089f4ee60a7cc61(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5089f4ee60a7cc61"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5089f4ee60a7cc61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5089F4EE60A7CC61,
        GROUP_NAME,
        "count_rust_pkg_s_s_s_5089f4ee60a7cc61"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5089f4ee60a7cc61)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5089f4ee60a7cc61)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5089f4ee60a7cc61)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5089f4ee60a7cc61)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5089f4ee60a7cc61)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5089f4ee60a7cc61)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5089f4ee60a7cc61)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5089f4ee60a7cc61)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5089f4ee60a7cc61)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5089f4ee60a7cc61)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5089f4ee60a7cc61)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5089f4ee60a7cc61)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5089f4ee60a7cc61)]
    fn reference_5089f4ee60a7cc61(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5089f4ee60a7cc61"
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
                criterion::BenchmarkId::new(RUST_F8BC4681B03F23A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f8bc4681b03f23a3(regime);
                    bencher.iter(|| rust_f8bc4681b03f23a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F8BC4681B03F23A3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f8bc4681b03f23a3(regime);
                    bencher.iter(|| reference_f8bc4681b03f23a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D7E13A77F20C69F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d7e13a77f20c69f8(regime);
                    bencher.iter(|| rust_d7e13a77f20c69f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D7E13A77F20C69F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d7e13a77f20c69f8(regime);
                    bencher.iter(|| reference_d7e13a77f20c69f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AC75EDAACABD43A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ac75edaacabd43a7(regime);
                    bencher.iter(|| rust_ac75edaacabd43a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AC75EDAACABD43A7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ac75edaacabd43a7(regime);
                    bencher.iter(|| reference_ac75edaacabd43a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_76F7FC8397F3FDEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_76f7fc8397f3fdea(regime);
                    bencher.iter(|| rust_76f7fc8397f3fdea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_76F7FC8397F3FDEA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_76f7fc8397f3fdea(regime);
                    bencher.iter(|| reference_76f7fc8397f3fdea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0C0C675EF1EDF8EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0c0c675ef1edf8ea(regime);
                    bencher.iter(|| rust_0c0c675ef1edf8ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0C0C675EF1EDF8EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0c0c675ef1edf8ea(regime);
                    bencher.iter(|| reference_0c0c675ef1edf8ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1DF885F7488ED887.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1df885f7488ed887(regime);
                    bencher.iter(|| rust_1df885f7488ed887(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1DF885F7488ED887.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1df885f7488ed887(regime);
                    bencher.iter(|| reference_1df885f7488ed887(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C013CE47429A6565.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c013ce47429a6565(regime);
                    bencher.iter(|| rust_c013ce47429a6565(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C013CE47429A6565.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c013ce47429a6565(regime);
                    bencher.iter(|| reference_c013ce47429a6565(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0FB518DA8F836C05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0fb518da8f836c05(regime);
                    bencher.iter(|| rust_0fb518da8f836c05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0FB518DA8F836C05.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0fb518da8f836c05(regime);
                    bencher.iter(|| reference_0fb518da8f836c05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E68BA4A21C6214F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e68ba4a21c6214f7(regime);
                    bencher.iter(|| rust_e68ba4a21c6214f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E68BA4A21C6214F7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e68ba4a21c6214f7(regime);
                    bencher.iter(|| reference_e68ba4a21c6214f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_76150BAAABF85068.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_76150baaabf85068(regime);
                    bencher.iter(|| rust_76150baaabf85068(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_76150BAAABF85068.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_76150baaabf85068(regime);
                    bencher.iter(|| reference_76150baaabf85068(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AA85EEBE1EA79A6A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aa85eebe1ea79a6a(regime);
                    bencher.iter(|| rust_aa85eebe1ea79a6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AA85EEBE1EA79A6A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aa85eebe1ea79a6a(regime);
                    bencher.iter(|| reference_aa85eebe1ea79a6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FB39DCB3BEC6592D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fb39dcb3bec6592d(regime);
                    bencher.iter(|| rust_fb39dcb3bec6592d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FB39DCB3BEC6592D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fb39dcb3bec6592d(regime);
                    bencher.iter(|| reference_fb39dcb3bec6592d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0947CDAF447C81D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0947cdaf447c81d6(regime);
                    bencher.iter(|| rust_0947cdaf447c81d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0947CDAF447C81D6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0947cdaf447c81d6(regime);
                    bencher.iter(|| reference_0947cdaf447c81d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6B82A65C5EEB5A15.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6b82a65c5eeb5a15(regime);
                    bencher.iter(|| rust_6b82a65c5eeb5a15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6B82A65C5EEB5A15.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6b82a65c5eeb5a15(regime);
                    bencher.iter(|| reference_6b82a65c5eeb5a15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_701896EA3606C286.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_701896ea3606c286(regime);
                    bencher.iter(|| rust_701896ea3606c286(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_701896EA3606C286.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_701896ea3606c286(regime);
                    bencher.iter(|| reference_701896ea3606c286(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_79FAD2D9017DCF74.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_79fad2d9017dcf74(regime);
                    bencher.iter(|| rust_79fad2d9017dcf74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_79FAD2D9017DCF74.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_79fad2d9017dcf74(regime);
                    bencher.iter(|| reference_79fad2d9017dcf74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_632B6B976EF8837F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_632b6b976ef8837f(regime);
                    bencher.iter(|| rust_632b6b976ef8837f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_632B6B976EF8837F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_632b6b976ef8837f(regime);
                    bencher.iter(|| reference_632b6b976ef8837f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_703A06C8EF2F008B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_703a06c8ef2f008b(regime);
                    bencher.iter(|| rust_703a06c8ef2f008b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_703A06C8EF2F008B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_703a06c8ef2f008b(regime);
                    bencher.iter(|| reference_703a06c8ef2f008b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_177014F61119E36D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_177014f61119e36d(regime);
                    bencher.iter(|| rust_177014f61119e36d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_177014F61119E36D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_177014f61119e36d(regime);
                    bencher.iter(|| reference_177014f61119e36d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3266AF0C001CF5CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3266af0c001cf5cb(regime);
                    bencher.iter(|| rust_3266af0c001cf5cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3266AF0C001CF5CB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3266af0c001cf5cb(regime);
                    bencher.iter(|| reference_3266af0c001cf5cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F7E3A1A90D68AE21.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f7e3a1a90d68ae21(regime);
                    bencher.iter(|| rust_f7e3a1a90d68ae21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7E3A1A90D68AE21.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7e3a1a90d68ae21(regime);
                    bencher.iter(|| reference_f7e3a1a90d68ae21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DDE424EE6655895D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dde424ee6655895d(regime);
                    bencher.iter(|| rust_dde424ee6655895d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DDE424EE6655895D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dde424ee6655895d(regime);
                    bencher.iter(|| reference_dde424ee6655895d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F600D82524F085CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f600d82524f085ca(regime);
                    bencher.iter(|| rust_f600d82524f085ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F600D82524F085CA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f600d82524f085ca(regime);
                    bencher.iter(|| reference_f600d82524f085ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_737A4C119B6C6750.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_737a4c119b6c6750(regime);
                    bencher.iter(|| rust_737a4c119b6c6750(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_737A4C119B6C6750.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_737a4c119b6c6750(regime);
                    bencher.iter(|| reference_737a4c119b6c6750(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F4184BE70AE69197.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f4184be70ae69197(regime);
                    bencher.iter(|| rust_f4184be70ae69197(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F4184BE70AE69197.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f4184be70ae69197(regime);
                    bencher.iter(|| reference_f4184be70ae69197(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A008C2398682126A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a008c2398682126a(regime);
                    bencher.iter(|| rust_a008c2398682126a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A008C2398682126A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a008c2398682126a(regime);
                    bencher.iter(|| reference_a008c2398682126a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B42E5D8D41C9162F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b42e5d8d41c9162f(regime);
                    bencher.iter(|| rust_b42e5d8d41c9162f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B42E5D8D41C9162F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b42e5d8d41c9162f(regime);
                    bencher.iter(|| reference_b42e5d8d41c9162f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E5CCE728EEDDE591.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e5cce728eedde591(regime);
                    bencher.iter(|| rust_e5cce728eedde591(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E5CCE728EEDDE591.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e5cce728eedde591(regime);
                    bencher.iter(|| reference_e5cce728eedde591(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_28949EDD249BC8CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_28949edd249bc8ce(regime);
                    bencher.iter(|| rust_28949edd249bc8ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28949EDD249BC8CE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28949edd249bc8ce(regime);
                    bencher.iter(|| reference_28949edd249bc8ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E49CFD38D0BCFD90.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e49cfd38d0bcfd90(regime);
                    bencher.iter(|| rust_e49cfd38d0bcfd90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E49CFD38D0BCFD90.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e49cfd38d0bcfd90(regime);
                    bencher.iter(|| reference_e49cfd38d0bcfd90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BFF50F2947A165E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bff50f2947a165e5(regime);
                    bencher.iter(|| rust_bff50f2947a165e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BFF50F2947A165E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bff50f2947a165e5(regime);
                    bencher.iter(|| reference_bff50f2947a165e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5089F4EE60A7CC61.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5089f4ee60a7cc61(regime);
                    bencher.iter(|| rust_5089f4ee60a7cc61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5089F4EE60A7CC61.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5089f4ee60a7cc61(regime);
                    bencher.iter(|| reference_5089f4ee60a7cc61(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_F8BC4681B03F23A3 , REFERENCE_F8BC4681B03F23A3 , RUST_D7E13A77F20C69F8 , REFERENCE_D7E13A77F20C69F8 , RUST_AC75EDAACABD43A7 , REFERENCE_AC75EDAACABD43A7 , RUST_76F7FC8397F3FDEA , REFERENCE_76F7FC8397F3FDEA , RUST_0C0C675EF1EDF8EA , REFERENCE_0C0C675EF1EDF8EA , RUST_1DF885F7488ED887 , REFERENCE_1DF885F7488ED887 , RUST_C013CE47429A6565 , REFERENCE_C013CE47429A6565 , RUST_0FB518DA8F836C05 , REFERENCE_0FB518DA8F836C05 , RUST_E68BA4A21C6214F7 , REFERENCE_E68BA4A21C6214F7 , RUST_76150BAAABF85068 , REFERENCE_76150BAAABF85068 , RUST_AA85EEBE1EA79A6A , REFERENCE_AA85EEBE1EA79A6A , RUST_FB39DCB3BEC6592D , REFERENCE_FB39DCB3BEC6592D , RUST_0947CDAF447C81D6 , REFERENCE_0947CDAF447C81D6 , RUST_6B82A65C5EEB5A15 , REFERENCE_6B82A65C5EEB5A15 , RUST_701896EA3606C286 , REFERENCE_701896EA3606C286 , RUST_79FAD2D9017DCF74 , REFERENCE_79FAD2D9017DCF74 , RUST_632B6B976EF8837F , REFERENCE_632B6B976EF8837F , RUST_703A06C8EF2F008B , REFERENCE_703A06C8EF2F008B , RUST_177014F61119E36D , REFERENCE_177014F61119E36D , RUST_3266AF0C001CF5CB , REFERENCE_3266AF0C001CF5CB , RUST_F7E3A1A90D68AE21 , REFERENCE_F7E3A1A90D68AE21 , RUST_DDE424EE6655895D , REFERENCE_DDE424EE6655895D , RUST_F600D82524F085CA , REFERENCE_F600D82524F085CA , RUST_737A4C119B6C6750 , REFERENCE_737A4C119B6C6750 , RUST_F4184BE70AE69197 , REFERENCE_F4184BE70AE69197 , RUST_A008C2398682126A , REFERENCE_A008C2398682126A , RUST_B42E5D8D41C9162F , REFERENCE_B42E5D8D41C9162F , RUST_E5CCE728EEDDE591 , REFERENCE_E5CCE728EEDDE591 , RUST_28949EDD249BC8CE , REFERENCE_28949EDD249BC8CE , RUST_E49CFD38D0BCFD90 , REFERENCE_E49CFD38D0BCFD90 , RUST_BFF50F2947A165E5 , REFERENCE_BFF50F2947A165E5 , RUST_5089F4EE60A7CC61 , REFERENCE_5089F4EE60A7CC61] , } , } ,);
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
