//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_unicode_011";
regexity::regex!(Native0, "GR1348941[\\w-]{20}", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "GR1348941[\\w-]{20}", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "glpat-[\\w-]{20}", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "glpat-[\\w-]{20}", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\[[^\\[\\]]{1,10}\\]", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\[[^\\[\\]]{1,10}\\]", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "-v\\d{4}-\\d{2}-\\d{2}-\\d{6}-\\d{3}",
    dialect = Go
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "-v\\d{4}-\\d{2}-\\d{2}-\\d{6}-\\d{3}",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "<a [^>]*?href=\"([^\">]*?)\">(.*?)</a>",
    dialect = Go
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "<a [^>]*?href=\"([^\">]*?)\">(.*?)</a>",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(?s)<\\?xml.*?>", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(?s)<\\?xml.*?>", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "(?s)<button class=\"language-toggle nav-link\" aria-expanded=\"false\" aria-haspopup=\"true\">.*?</button>",
    dialect = Go
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "(?s)<button class=\"language-toggle nav-link\" aria-expanded=\"false\" aria-haspopup=\"true\">.*?</button>",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "executing \"__hdeferred/.*?\" ", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "executing \"__hdeferred/.*?\" ", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "(?s)id=\"contributor-list\">.*?</div>",
    dialect = Go
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "(?s)id=\"contributor-list\">.*?</div>",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "(?s)<!--.*?-->", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "(?s)<!--.*?-->", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\{\\{.*?\\}\\}", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\{\\{.*?\\}\\}", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "(?s)<div class=\"language-menu\">.*?</div>",
    dialect = Go
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "(?s)<div class=\"language-menu\">.*?</div>",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    ": template: .*?:\\d+:\\d+: executing \".*?\"",
    dialect = Go
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    ": template: .*?:\\d+:\\d+: executing \".*?\"",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, ": template: .*?:\\d+:\\d*", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, ": template: .*?:\\d+:\\d*", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "pdfaid:part[\\s>=\"']*([0-9]+)", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "pdfaid:part[\\s>=\"']*([0-9]+)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "pdfaid:conformance[\\s>=\"']*([A-Za-z]+)",
    dialect = Go
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "pdfaid:conformance[\\s>=\"']*([A-Za-z]+)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "Device:\\s*(\\w+)", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "Device:\\s*(\\w+)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "=\\W*(\\d+)\\D*=\\W*(\\d+)\\D*=\\W*(\\d+)",
    dialect = Go
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "=\\W*(\\d+)\\D*=\\W*(\\d+)\\D*=\\W*(\\d+)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "=\\W*(\\d+)\\D*ms\\D*=\\W*(\\d+)\\D*ms\\D*=\\W*(\\d+)\\D*ms",
    dialect = Go
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "=\\W*(\\d+)\\D*ms\\D*=\\W*(\\d+)\\D*ms\\D*=\\W*(\\d+)\\D*ms",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\[\\s*(\\d+)/\\s*(\\d+)\\]", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\[\\s*(\\d+)/\\s*(\\d+)\\]", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "action/.*", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "action/.*", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "update/.*", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "update/.*", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\{\\{\\s*", dialect = Go);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\{\\{\\s*", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "(?m)\\*\\*>(?:[^\\n]*)", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "(?m)\\*\\*>(?:[^\\n]*)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "delete/.*", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "delete/.*", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "/\\*# sourceMappingURL=.*\\n?", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "/\\*# sourceMappingURL=.*\\n?", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "//# sourceMappingURL=.*\\n?", dialect = Go);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "//# sourceMappingURL=.*\\n?", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "Steuernummer\\s*:?\\s*[\\d/]{10,15}",
    dialect = Go
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "Steuernummer\\s*:?\\s*[\\d/]{10,15}",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "switch[^\\n]*[^|]\\|[^|]\\s*\\w", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "switch[^\\n]*[^|]\\|[^|]\\s*\\w", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "https://.*\\.sharepoint\\.com(/.*)", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "https://.*\\.sharepoint\\.com(/.*)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "Name:\\s*\"([a-z_0-9]+)\"", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "Name:\\s*\"([a-z_0-9]+)\"", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "libc\\.so[^ ]* => ([^ ]+)", dialect = Go);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "libc\\.so[^ ]* => ([^ ]+)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 16437usize,
        id: "89ff0f056abbd21c",
        pattern: "GR1348941[\\w-]{20}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/betterleaks/betterleaks/blob/2ba7943682b82a3659a89dae8fc680de1ef6b781/cmd/generate/config/rules/gitlab.go#L254",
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
        index: 16433usize,
        id: "d9ad1cbf00b49f22",
        pattern: "glpat-[\\w-]{20}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/betterleaks/betterleaks/blob/2ba7943682b82a3659a89dae8fc680de1ef6b781/cmd/generate/config/rules/gitlab.go#L174",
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
        index: 16007usize,
        id: "74b2be76cdd764d1",
        pattern: "\\[[^\\[\\]]{1,10}\\]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/runzhliu/welink/blob/0f282bb5e8468d0826ce386bcdae7d55ad0a74a1/backend/service/contact_service.go#L26",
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
        index: 3410usize,
        id: "bcbb1aa68d7b4779",
        pattern: "-v\\d{4}-\\d{2}-\\d{2}-\\d{6}-\\d{3}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/lib/version/version.go",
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
        index: 4346usize,
        id: "be305e87c8e93d7b",
        pattern: "<a [^>]*?href=\"([^\">]*?)\">(.*?)</a>",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/services/webhook/matrix.go",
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
        index: 1721usize,
        id: "06c664ae4907dc67",
        pattern: "(?s)<\\?xml.*?>",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/svg/processor.go",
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
        index: 16018usize,
        id: "1842031273cba914",
        pattern: "(?s)<button class=\"language-toggle nav-link\" aria-expanded=\"false\" aria-haspopup=\"true\">.*?</button>",
        engine: "Go regexp (RE2)",
        url: "https://github.com/timoheimonen/securememo.app/blob/633b23914ab956111c50f07f986af2b75f1fe6e8/internal/server/i18n.go#L217",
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
        index: 13253usize,
        id: "570052939d165bce",
        pattern: "executing \"__hdeferred/.*?\" ",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/common/herrors/errors.go",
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
        index: 1742usize,
        id: "5ddd08b876e9bea1",
        pattern: "(?s)id=\"contributor-list\">.*?</div>",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/script/authors.go",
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
        index: 1719usize,
        id: "af9724796a476e7e",
        pattern: "(?s)<!--.*?-->",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/svg/processor.go",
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
        index: 16080usize,
        id: "d9eabec53df00902",
        pattern: "\\{\\{.*?\\}\\}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/zenryokukikai/omoikane/blob/2e16a007977cb5358379f9fd9379fa6f3d8e342c/internal/dashboard/class_css_guard_test.go#L108",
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
        index: 16019usize,
        id: "ea13a07a727ce5ad",
        pattern: "(?s)<div class=\"language-menu\">.*?</div>",
        engine: "Go regexp (RE2)",
        url: "https://github.com/timoheimonen/securememo.app/blob/633b23914ab956111c50f07f986af2b75f1fe6e8/internal/server/i18n.go#L218",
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
        index: 3708usize,
        id: "6139804ee32ad3c1",
        pattern: ": template: .*?:\\d+:\\d+: executing \".*?\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/commands/server.go",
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
        index: 3707usize,
        id: "a4541477efcd3f93",
        pattern: ": template: .*?:\\d+:\\d*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/commands/server.go",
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
        index: 15772usize,
        id: "20c7012223a5c3ed",
        pattern: "pdfaid:part[\\s>=\"']*([0-9]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gotenberg/gotenberg/blob/0b16b0ab34e6016cd8c05ed998bfd56ba422229e/pkg/modules/qpdf/qpdf.go#L864",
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
        index: 15773usize,
        id: "cbeba6dc5f9f5089",
        pattern: "pdfaid:conformance[\\s>=\"']*([A-Za-z]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gotenberg/gotenberg/blob/0b16b0ab34e6016cd8c05ed998bfd56ba422229e/pkg/modules/qpdf/qpdf.go#L865",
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
        index: 16320usize,
        id: "fc4f9a47106cb4ad",
        pattern: "Device:\\s*(\\w+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ruohki/xysat-go/blob/3c99a0d2568058fd6f337737485122d6befded28/internal/sysinfo/sysinfo.go#L876",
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
        index: 4501usize,
        id: "06926b80abe23fc7",
        pattern: "=\\W*(\\d+)\\D*=\\W*(\\d+)\\D*=\\W*(\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/ping/ping_windows.go",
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
        index: 4502usize,
        id: "fbebe3621db374fb",
        pattern: "=\\W*(\\d+)\\D*ms\\D*=\\W*(\\d+)\\D*ms\\D*=\\W*(\\d+)\\D*ms",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/ping/ping_windows.go",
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
        index: 15719usize,
        id: "42e1814a3dd352ac",
        pattern: "\\[\\s*(\\d+)/\\s*(\\d+)\\]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ollama/ollama/blob/f96e7aa0513b9973a0ccc71be414c2ecb9d65b1a/server/quantization.go#L27",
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
        index: 13051usize,
        id: "0eccea8f12af2910",
        pattern: "action/.*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/pkg/apis/application/v1alpha1/types.go",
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
        index: 13843usize,
        id: "4931f8e0b8b605b5",
        pattern: "update/.*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/pkg/apis/application/v1alpha1/types.go",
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
        index: 16556usize,
        id: "509651588274903e",
        pattern: "\\{\\{\\s*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/zzet/gortex/blob/f9e3f442f49b3ebeca85869a45ba41e1abaa24a7/internal/agents/pi/adapter.go#L212",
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
        index: 15819usize,
        id: "c1d1ff87958a4b88",
        pattern: "(?m)\\*\\*>(?:[^\\n]*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/1024XEngineer/ClawPet/blob/0f133473014e443de79a1ee7f5121f2dbc4bb740/pkg/channels/telegram/parse_markdown_to_md_v2.go#L48",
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
        index: 13206usize,
        id: "f77b1aee54774f2b",
        pattern: "delete/.*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/pkg/apis/application/v1alpha1/types.go",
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
        index: 3604usize,
        id: "0427cfba84cce85b",
        pattern: "/\\*# sourceMappingURL=.*\\n?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/resources/resource_transformers/js/build.go",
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
        index: 3586usize,
        id: "40926b06bc6a8498",
        pattern: "//# sourceMappingURL=.*\\n?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/resources/resource_transformers/js/build.go",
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
        index: 16270usize,
        id: "39d59d6cb14e35ee",
        pattern: "Steuernummer\\s*:?\\s*[\\d/]{10,15}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L87",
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
        index: 16173usize,
        id: "1ff2fcc670b42f1b",
        pattern: "switch[^\\n]*[^|]\\|[^|]\\s*\\w",
        engine: "Go regexp (RE2)",
        url: "https://github.com/devcell-sh/devcell/blob/ba680af1e92284515e78615e506a27135be32c76/internal/vm/qemu/devenv_test.go#L410",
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
        index: 13382usize,
        id: "b011cfc29621706a",
        pattern: "https://.*\\.sharepoint\\.com(/.*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/backend/onedrive/onedrive.go",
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
        index: 16467usize,
        id: "598d4681e0c9888e",
        pattern: "Name:\\s*\"([a-z_0-9]+)\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/theopenlane/core/blob/c53c07b8c7181ed0fffb9f339e39e35b881a7e2e/internal/ent/generate/entdrop/main.go#L894",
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
        index: 15682usize,
        id: "743c884cb9c66078",
        pattern: "libc\\.so[^ ]* => ([^ ]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golang/go/blob/603439a1c6f2d37c7f02e246342847056ed04c21/src/cmd/go/internal/bug/bug.go#L210",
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
    fn setup_rust_89ff0f056abbd21c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_89FF0F056ABBD21C,
        GROUP_NAME,
        "count_rust_gr1348941_w_20_89ff0f056abbd21c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_89ff0f056abbd21c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_89ff0f056abbd21c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_89ff0f056abbd21c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_89ff0f056abbd21c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_89ff0f056abbd21c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_89ff0f056abbd21c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_89ff0f056abbd21c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_89ff0f056abbd21c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_89ff0f056abbd21c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_89ff0f056abbd21c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_89ff0f056abbd21c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_89ff0f056abbd21c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_89ff0f056abbd21c)]
    fn rust_89ff0f056abbd21c(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_89ff0f056abbd21c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_89ff0f056abbd21c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_89FF0F056ABBD21C,
        GROUP_NAME,
        "count_rust_gr1348941_w_20_89ff0f056abbd21c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_89ff0f056abbd21c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_89ff0f056abbd21c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_89ff0f056abbd21c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_89ff0f056abbd21c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_89ff0f056abbd21c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_89ff0f056abbd21c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_89ff0f056abbd21c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_89ff0f056abbd21c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_89ff0f056abbd21c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_89ff0f056abbd21c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_89ff0f056abbd21c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_89ff0f056abbd21c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_89ff0f056abbd21c)]
    fn reference_89ff0f056abbd21c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_89ff0f056abbd21c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d9ad1cbf00b49f22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D9AD1CBF00B49F22,
        GROUP_NAME,
        "count_rust_glpat_w_20_d9ad1cbf00b49f22"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d9ad1cbf00b49f22)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d9ad1cbf00b49f22)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d9ad1cbf00b49f22)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d9ad1cbf00b49f22)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d9ad1cbf00b49f22)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d9ad1cbf00b49f22)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d9ad1cbf00b49f22)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d9ad1cbf00b49f22)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d9ad1cbf00b49f22)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d9ad1cbf00b49f22)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d9ad1cbf00b49f22)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d9ad1cbf00b49f22)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d9ad1cbf00b49f22)]
    fn rust_d9ad1cbf00b49f22(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d9ad1cbf00b49f22"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d9ad1cbf00b49f22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D9AD1CBF00B49F22,
        GROUP_NAME,
        "count_rust_glpat_w_20_d9ad1cbf00b49f22"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d9ad1cbf00b49f22)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d9ad1cbf00b49f22)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d9ad1cbf00b49f22)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d9ad1cbf00b49f22)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d9ad1cbf00b49f22)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d9ad1cbf00b49f22)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d9ad1cbf00b49f22)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d9ad1cbf00b49f22)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d9ad1cbf00b49f22)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d9ad1cbf00b49f22)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d9ad1cbf00b49f22)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d9ad1cbf00b49f22)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d9ad1cbf00b49f22)]
    fn reference_d9ad1cbf00b49f22(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d9ad1cbf00b49f22"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_74b2be76cdd764d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_74B2BE76CDD764D1, GROUP_NAME, "count_rust_1_10_74b2be76cdd764d1")]
    #[bench::empty(args = (0usize), setup = setup_rust_74b2be76cdd764d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_74b2be76cdd764d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_74b2be76cdd764d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_74b2be76cdd764d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_74b2be76cdd764d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_74b2be76cdd764d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_74b2be76cdd764d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_74b2be76cdd764d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_74b2be76cdd764d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_74b2be76cdd764d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_74b2be76cdd764d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_74b2be76cdd764d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_74b2be76cdd764d1)]
    fn rust_74b2be76cdd764d1(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_74b2be76cdd764d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_74b2be76cdd764d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_74B2BE76CDD764D1,
        GROUP_NAME,
        "count_rust_1_10_74b2be76cdd764d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_74b2be76cdd764d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_74b2be76cdd764d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_74b2be76cdd764d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_74b2be76cdd764d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_74b2be76cdd764d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_74b2be76cdd764d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_74b2be76cdd764d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_74b2be76cdd764d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_74b2be76cdd764d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_74b2be76cdd764d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_74b2be76cdd764d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_74b2be76cdd764d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_74b2be76cdd764d1)]
    fn reference_74b2be76cdd764d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_74b2be76cdd764d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bcbb1aa68d7b4779(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BCBB1AA68D7B4779,
        GROUP_NAME,
        "count_rust_v_d_4_d_bcbb1aa68d7b4779"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bcbb1aa68d7b4779)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bcbb1aa68d7b4779)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bcbb1aa68d7b4779)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bcbb1aa68d7b4779)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bcbb1aa68d7b4779)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bcbb1aa68d7b4779)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bcbb1aa68d7b4779)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bcbb1aa68d7b4779)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bcbb1aa68d7b4779)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bcbb1aa68d7b4779)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bcbb1aa68d7b4779)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bcbb1aa68d7b4779)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bcbb1aa68d7b4779)]
    fn rust_bcbb1aa68d7b4779(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bcbb1aa68d7b4779"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bcbb1aa68d7b4779(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BCBB1AA68D7B4779,
        GROUP_NAME,
        "count_rust_v_d_4_d_bcbb1aa68d7b4779"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bcbb1aa68d7b4779)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bcbb1aa68d7b4779)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bcbb1aa68d7b4779)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bcbb1aa68d7b4779)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bcbb1aa68d7b4779)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bcbb1aa68d7b4779)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bcbb1aa68d7b4779)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bcbb1aa68d7b4779)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bcbb1aa68d7b4779)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bcbb1aa68d7b4779)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bcbb1aa68d7b4779)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bcbb1aa68d7b4779)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bcbb1aa68d7b4779)]
    fn reference_bcbb1aa68d7b4779(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bcbb1aa68d7b4779"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be305e87c8e93d7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BE305E87C8E93D7B,
        GROUP_NAME,
        "count_rust_a_href_a_be305e87c8e93d7b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_be305e87c8e93d7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be305e87c8e93d7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be305e87c8e93d7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be305e87c8e93d7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be305e87c8e93d7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be305e87c8e93d7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be305e87c8e93d7b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be305e87c8e93d7b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be305e87c8e93d7b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be305e87c8e93d7b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be305e87c8e93d7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be305e87c8e93d7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be305e87c8e93d7b)]
    fn rust_be305e87c8e93d7b(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be305e87c8e93d7b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be305e87c8e93d7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE305E87C8E93D7B,
        GROUP_NAME,
        "count_rust_a_href_a_be305e87c8e93d7b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be305e87c8e93d7b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be305e87c8e93d7b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be305e87c8e93d7b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be305e87c8e93d7b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be305e87c8e93d7b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be305e87c8e93d7b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be305e87c8e93d7b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be305e87c8e93d7b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be305e87c8e93d7b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be305e87c8e93d7b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be305e87c8e93d7b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be305e87c8e93d7b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be305e87c8e93d7b)]
    fn reference_be305e87c8e93d7b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be305e87c8e93d7b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_06c664ae4907dc67(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_06C664AE4907DC67, GROUP_NAME, "count_rust_s_xml_06c664ae4907dc67")]
    #[bench::empty(args = (0usize), setup = setup_rust_06c664ae4907dc67)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_06c664ae4907dc67)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_06c664ae4907dc67)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_06c664ae4907dc67)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_06c664ae4907dc67)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_06c664ae4907dc67)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_06c664ae4907dc67)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_06c664ae4907dc67)]
    #[bench::space_run(args = (8usize), setup = setup_rust_06c664ae4907dc67)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_06c664ae4907dc67)]
    #[bench::alternating(args = (10usize), setup = setup_rust_06c664ae4907dc67)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_06c664ae4907dc67)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_06c664ae4907dc67)]
    fn rust_06c664ae4907dc67(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_06c664ae4907dc67"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_06c664ae4907dc67(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_06C664AE4907DC67,
        GROUP_NAME,
        "count_rust_s_xml_06c664ae4907dc67"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_06c664ae4907dc67)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_06c664ae4907dc67)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_06c664ae4907dc67)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_06c664ae4907dc67)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_06c664ae4907dc67)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_06c664ae4907dc67)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_06c664ae4907dc67)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_06c664ae4907dc67)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_06c664ae4907dc67)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_06c664ae4907dc67)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_06c664ae4907dc67)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_06c664ae4907dc67)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_06c664ae4907dc67)]
    fn reference_06c664ae4907dc67(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_06c664ae4907dc67"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1842031273cba914(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1842031273CBA914,
        GROUP_NAME,
        "count_rust_s_button_class_language_1842031273cba914"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1842031273cba914)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1842031273cba914)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1842031273cba914)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1842031273cba914)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1842031273cba914)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1842031273cba914)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1842031273cba914)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1842031273cba914)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1842031273cba914)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1842031273cba914)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1842031273cba914)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1842031273cba914)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1842031273cba914)]
    fn rust_1842031273cba914(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1842031273cba914"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1842031273cba914(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1842031273CBA914,
        GROUP_NAME,
        "count_rust_s_button_class_language_1842031273cba914"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1842031273cba914)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1842031273cba914)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1842031273cba914)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1842031273cba914)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1842031273cba914)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1842031273cba914)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1842031273cba914)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1842031273cba914)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1842031273cba914)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1842031273cba914)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1842031273cba914)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1842031273cba914)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1842031273cba914)]
    fn reference_1842031273cba914(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1842031273cba914"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_570052939d165bce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_570052939D165BCE,
        GROUP_NAME,
        "count_rust_executing_hdeferred_570052939d165bce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_570052939d165bce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_570052939d165bce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_570052939d165bce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_570052939d165bce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_570052939d165bce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_570052939d165bce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_570052939d165bce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_570052939d165bce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_570052939d165bce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_570052939d165bce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_570052939d165bce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_570052939d165bce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_570052939d165bce)]
    fn rust_570052939d165bce(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_570052939d165bce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_570052939d165bce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_570052939D165BCE,
        GROUP_NAME,
        "count_rust_executing_hdeferred_570052939d165bce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_570052939d165bce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_570052939d165bce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_570052939d165bce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_570052939d165bce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_570052939d165bce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_570052939d165bce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_570052939d165bce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_570052939d165bce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_570052939d165bce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_570052939d165bce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_570052939d165bce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_570052939d165bce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_570052939d165bce)]
    fn reference_570052939d165bce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_570052939d165bce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ddd08b876e9bea1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5DDD08B876E9BEA1,
        GROUP_NAME,
        "count_rust_s_id_contributor_list_5ddd08b876e9bea1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5ddd08b876e9bea1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ddd08b876e9bea1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ddd08b876e9bea1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ddd08b876e9bea1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ddd08b876e9bea1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ddd08b876e9bea1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ddd08b876e9bea1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ddd08b876e9bea1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ddd08b876e9bea1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ddd08b876e9bea1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ddd08b876e9bea1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ddd08b876e9bea1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ddd08b876e9bea1)]
    fn rust_5ddd08b876e9bea1(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ddd08b876e9bea1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ddd08b876e9bea1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5DDD08B876E9BEA1,
        GROUP_NAME,
        "count_rust_s_id_contributor_list_5ddd08b876e9bea1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ddd08b876e9bea1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ddd08b876e9bea1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ddd08b876e9bea1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ddd08b876e9bea1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ddd08b876e9bea1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ddd08b876e9bea1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ddd08b876e9bea1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ddd08b876e9bea1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ddd08b876e9bea1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ddd08b876e9bea1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ddd08b876e9bea1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ddd08b876e9bea1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ddd08b876e9bea1)]
    fn reference_5ddd08b876e9bea1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ddd08b876e9bea1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af9724796a476e7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AF9724796A476E7E, GROUP_NAME, "count_rust_s_af9724796a476e7e")]
    #[bench::empty(args = (0usize), setup = setup_rust_af9724796a476e7e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af9724796a476e7e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af9724796a476e7e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af9724796a476e7e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af9724796a476e7e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af9724796a476e7e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af9724796a476e7e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af9724796a476e7e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af9724796a476e7e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af9724796a476e7e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af9724796a476e7e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af9724796a476e7e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af9724796a476e7e)]
    fn rust_af9724796a476e7e(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af9724796a476e7e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af9724796a476e7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF9724796A476E7E,
        GROUP_NAME,
        "count_rust_s_af9724796a476e7e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af9724796a476e7e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af9724796a476e7e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af9724796a476e7e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af9724796a476e7e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af9724796a476e7e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af9724796a476e7e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af9724796a476e7e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af9724796a476e7e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af9724796a476e7e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af9724796a476e7e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af9724796a476e7e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af9724796a476e7e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af9724796a476e7e)]
    fn reference_af9724796a476e7e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af9724796a476e7e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d9eabec53df00902(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D9EABEC53DF00902,
        GROUP_NAME,
        "count_rust_pattern_d9eabec53df00902"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d9eabec53df00902)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d9eabec53df00902)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d9eabec53df00902)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d9eabec53df00902)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d9eabec53df00902)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d9eabec53df00902)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d9eabec53df00902)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d9eabec53df00902)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d9eabec53df00902)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d9eabec53df00902)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d9eabec53df00902)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d9eabec53df00902)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d9eabec53df00902)]
    fn rust_d9eabec53df00902(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d9eabec53df00902"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d9eabec53df00902(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D9EABEC53DF00902,
        GROUP_NAME,
        "count_rust_pattern_d9eabec53df00902"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d9eabec53df00902)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d9eabec53df00902)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d9eabec53df00902)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d9eabec53df00902)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d9eabec53df00902)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d9eabec53df00902)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d9eabec53df00902)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d9eabec53df00902)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d9eabec53df00902)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d9eabec53df00902)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d9eabec53df00902)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d9eabec53df00902)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d9eabec53df00902)]
    fn reference_d9eabec53df00902(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d9eabec53df00902"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ea13a07a727ce5ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EA13A07A727CE5AD,
        GROUP_NAME,
        "count_rust_s_div_class_language_ea13a07a727ce5ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ea13a07a727ce5ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ea13a07a727ce5ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ea13a07a727ce5ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ea13a07a727ce5ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ea13a07a727ce5ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ea13a07a727ce5ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ea13a07a727ce5ad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ea13a07a727ce5ad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ea13a07a727ce5ad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ea13a07a727ce5ad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ea13a07a727ce5ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ea13a07a727ce5ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ea13a07a727ce5ad)]
    fn rust_ea13a07a727ce5ad(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ea13a07a727ce5ad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ea13a07a727ce5ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EA13A07A727CE5AD,
        GROUP_NAME,
        "count_rust_s_div_class_language_ea13a07a727ce5ad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ea13a07a727ce5ad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ea13a07a727ce5ad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ea13a07a727ce5ad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ea13a07a727ce5ad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ea13a07a727ce5ad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ea13a07a727ce5ad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ea13a07a727ce5ad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ea13a07a727ce5ad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ea13a07a727ce5ad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ea13a07a727ce5ad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ea13a07a727ce5ad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ea13a07a727ce5ad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ea13a07a727ce5ad)]
    fn reference_ea13a07a727ce5ad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ea13a07a727ce5ad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6139804ee32ad3c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6139804EE32AD3C1,
        GROUP_NAME,
        "count_rust_template_d_d_executing_6139804ee32ad3c1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6139804ee32ad3c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6139804ee32ad3c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6139804ee32ad3c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6139804ee32ad3c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6139804ee32ad3c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6139804ee32ad3c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6139804ee32ad3c1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6139804ee32ad3c1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6139804ee32ad3c1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6139804ee32ad3c1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6139804ee32ad3c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6139804ee32ad3c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6139804ee32ad3c1)]
    fn rust_6139804ee32ad3c1(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6139804ee32ad3c1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6139804ee32ad3c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6139804EE32AD3C1,
        GROUP_NAME,
        "count_rust_template_d_d_executing_6139804ee32ad3c1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6139804ee32ad3c1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6139804ee32ad3c1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6139804ee32ad3c1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6139804ee32ad3c1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6139804ee32ad3c1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6139804ee32ad3c1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6139804ee32ad3c1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6139804ee32ad3c1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6139804ee32ad3c1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6139804ee32ad3c1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6139804ee32ad3c1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6139804ee32ad3c1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6139804ee32ad3c1)]
    fn reference_6139804ee32ad3c1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6139804ee32ad3c1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a4541477efcd3f93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A4541477EFCD3F93,
        GROUP_NAME,
        "count_rust_template_d_d_a4541477efcd3f93"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a4541477efcd3f93)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a4541477efcd3f93)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a4541477efcd3f93)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a4541477efcd3f93)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a4541477efcd3f93)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a4541477efcd3f93)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a4541477efcd3f93)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a4541477efcd3f93)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a4541477efcd3f93)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a4541477efcd3f93)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a4541477efcd3f93)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a4541477efcd3f93)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a4541477efcd3f93)]
    fn rust_a4541477efcd3f93(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a4541477efcd3f93"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a4541477efcd3f93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A4541477EFCD3F93,
        GROUP_NAME,
        "count_rust_template_d_d_a4541477efcd3f93"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a4541477efcd3f93)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a4541477efcd3f93)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a4541477efcd3f93)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a4541477efcd3f93)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a4541477efcd3f93)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a4541477efcd3f93)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a4541477efcd3f93)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a4541477efcd3f93)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a4541477efcd3f93)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a4541477efcd3f93)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a4541477efcd3f93)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a4541477efcd3f93)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a4541477efcd3f93)]
    fn reference_a4541477efcd3f93(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a4541477efcd3f93"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_20c7012223a5c3ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_20C7012223A5C3ED,
        GROUP_NAME,
        "count_rust_pdfaid_part_s_0_20c7012223a5c3ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_20c7012223a5c3ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_20c7012223a5c3ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_20c7012223a5c3ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_20c7012223a5c3ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_20c7012223a5c3ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_20c7012223a5c3ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_20c7012223a5c3ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_20c7012223a5c3ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_20c7012223a5c3ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_20c7012223a5c3ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_20c7012223a5c3ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_20c7012223a5c3ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_20c7012223a5c3ed)]
    fn rust_20c7012223a5c3ed(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_20c7012223a5c3ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_20c7012223a5c3ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_20C7012223A5C3ED,
        GROUP_NAME,
        "count_rust_pdfaid_part_s_0_20c7012223a5c3ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_20c7012223a5c3ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_20c7012223a5c3ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_20c7012223a5c3ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_20c7012223a5c3ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_20c7012223a5c3ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_20c7012223a5c3ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_20c7012223a5c3ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_20c7012223a5c3ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_20c7012223a5c3ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_20c7012223a5c3ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_20c7012223a5c3ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_20c7012223a5c3ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_20c7012223a5c3ed)]
    fn reference_20c7012223a5c3ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_20c7012223a5c3ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cbeba6dc5f9f5089(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CBEBA6DC5F9F5089,
        GROUP_NAME,
        "count_rust_pdfaid_conformance_s_a_cbeba6dc5f9f5089"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cbeba6dc5f9f5089)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cbeba6dc5f9f5089)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cbeba6dc5f9f5089)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cbeba6dc5f9f5089)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cbeba6dc5f9f5089)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cbeba6dc5f9f5089)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cbeba6dc5f9f5089)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cbeba6dc5f9f5089)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cbeba6dc5f9f5089)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cbeba6dc5f9f5089)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cbeba6dc5f9f5089)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cbeba6dc5f9f5089)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cbeba6dc5f9f5089)]
    fn rust_cbeba6dc5f9f5089(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cbeba6dc5f9f5089"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cbeba6dc5f9f5089(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CBEBA6DC5F9F5089,
        GROUP_NAME,
        "count_rust_pdfaid_conformance_s_a_cbeba6dc5f9f5089"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cbeba6dc5f9f5089)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cbeba6dc5f9f5089)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cbeba6dc5f9f5089)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cbeba6dc5f9f5089)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cbeba6dc5f9f5089)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cbeba6dc5f9f5089)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cbeba6dc5f9f5089)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cbeba6dc5f9f5089)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cbeba6dc5f9f5089)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cbeba6dc5f9f5089)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cbeba6dc5f9f5089)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cbeba6dc5f9f5089)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cbeba6dc5f9f5089)]
    fn reference_cbeba6dc5f9f5089(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cbeba6dc5f9f5089"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fc4f9a47106cb4ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FC4F9A47106CB4AD,
        GROUP_NAME,
        "count_rust_device_s_w_fc4f9a47106cb4ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fc4f9a47106cb4ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fc4f9a47106cb4ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fc4f9a47106cb4ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fc4f9a47106cb4ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fc4f9a47106cb4ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fc4f9a47106cb4ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fc4f9a47106cb4ad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fc4f9a47106cb4ad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fc4f9a47106cb4ad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fc4f9a47106cb4ad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fc4f9a47106cb4ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fc4f9a47106cb4ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fc4f9a47106cb4ad)]
    fn rust_fc4f9a47106cb4ad(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fc4f9a47106cb4ad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc4f9a47106cb4ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC4F9A47106CB4AD,
        GROUP_NAME,
        "count_rust_device_s_w_fc4f9a47106cb4ad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc4f9a47106cb4ad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc4f9a47106cb4ad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc4f9a47106cb4ad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc4f9a47106cb4ad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc4f9a47106cb4ad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc4f9a47106cb4ad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc4f9a47106cb4ad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc4f9a47106cb4ad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc4f9a47106cb4ad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc4f9a47106cb4ad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc4f9a47106cb4ad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc4f9a47106cb4ad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc4f9a47106cb4ad)]
    fn reference_fc4f9a47106cb4ad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc4f9a47106cb4ad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_06926b80abe23fc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_06926B80ABE23FC7,
        GROUP_NAME,
        "count_rust_w_d_d_w_06926b80abe23fc7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_06926b80abe23fc7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_06926b80abe23fc7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_06926b80abe23fc7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_06926b80abe23fc7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_06926b80abe23fc7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_06926b80abe23fc7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_06926b80abe23fc7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_06926b80abe23fc7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_06926b80abe23fc7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_06926b80abe23fc7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_06926b80abe23fc7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_06926b80abe23fc7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_06926b80abe23fc7)]
    fn rust_06926b80abe23fc7(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_06926b80abe23fc7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_06926b80abe23fc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_06926B80ABE23FC7,
        GROUP_NAME,
        "count_rust_w_d_d_w_06926b80abe23fc7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_06926b80abe23fc7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_06926b80abe23fc7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_06926b80abe23fc7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_06926b80abe23fc7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_06926b80abe23fc7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_06926b80abe23fc7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_06926b80abe23fc7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_06926b80abe23fc7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_06926b80abe23fc7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_06926b80abe23fc7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_06926b80abe23fc7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_06926b80abe23fc7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_06926b80abe23fc7)]
    fn reference_06926b80abe23fc7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_06926b80abe23fc7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fbebe3621db374fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FBEBE3621DB374FB,
        GROUP_NAME,
        "count_rust_w_d_d_ms_fbebe3621db374fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fbebe3621db374fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fbebe3621db374fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fbebe3621db374fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fbebe3621db374fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fbebe3621db374fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fbebe3621db374fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fbebe3621db374fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fbebe3621db374fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fbebe3621db374fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fbebe3621db374fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fbebe3621db374fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fbebe3621db374fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fbebe3621db374fb)]
    fn rust_fbebe3621db374fb(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fbebe3621db374fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fbebe3621db374fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FBEBE3621DB374FB,
        GROUP_NAME,
        "count_rust_w_d_d_ms_fbebe3621db374fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fbebe3621db374fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fbebe3621db374fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fbebe3621db374fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fbebe3621db374fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fbebe3621db374fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fbebe3621db374fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fbebe3621db374fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fbebe3621db374fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fbebe3621db374fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fbebe3621db374fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fbebe3621db374fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fbebe3621db374fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fbebe3621db374fb)]
    fn reference_fbebe3621db374fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fbebe3621db374fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_42e1814a3dd352ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_42E1814A3DD352AC,
        GROUP_NAME,
        "count_rust_s_d_s_d_42e1814a3dd352ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_42e1814a3dd352ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_42e1814a3dd352ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_42e1814a3dd352ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_42e1814a3dd352ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_42e1814a3dd352ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_42e1814a3dd352ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_42e1814a3dd352ac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_42e1814a3dd352ac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_42e1814a3dd352ac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_42e1814a3dd352ac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_42e1814a3dd352ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_42e1814a3dd352ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_42e1814a3dd352ac)]
    fn rust_42e1814a3dd352ac(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_42e1814a3dd352ac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_42e1814a3dd352ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_42E1814A3DD352AC,
        GROUP_NAME,
        "count_rust_s_d_s_d_42e1814a3dd352ac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_42e1814a3dd352ac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_42e1814a3dd352ac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_42e1814a3dd352ac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_42e1814a3dd352ac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_42e1814a3dd352ac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_42e1814a3dd352ac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_42e1814a3dd352ac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_42e1814a3dd352ac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_42e1814a3dd352ac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_42e1814a3dd352ac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_42e1814a3dd352ac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_42e1814a3dd352ac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_42e1814a3dd352ac)]
    fn reference_42e1814a3dd352ac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_42e1814a3dd352ac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0eccea8f12af2910(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0ECCEA8F12AF2910,
        GROUP_NAME,
        "count_rust_action_0eccea8f12af2910"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0eccea8f12af2910)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0eccea8f12af2910)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0eccea8f12af2910)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0eccea8f12af2910)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0eccea8f12af2910)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0eccea8f12af2910)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0eccea8f12af2910)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0eccea8f12af2910)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0eccea8f12af2910)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0eccea8f12af2910)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0eccea8f12af2910)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0eccea8f12af2910)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0eccea8f12af2910)]
    fn rust_0eccea8f12af2910(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0eccea8f12af2910"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0eccea8f12af2910(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0ECCEA8F12AF2910,
        GROUP_NAME,
        "count_rust_action_0eccea8f12af2910"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0eccea8f12af2910)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0eccea8f12af2910)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0eccea8f12af2910)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0eccea8f12af2910)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0eccea8f12af2910)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0eccea8f12af2910)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0eccea8f12af2910)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0eccea8f12af2910)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0eccea8f12af2910)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0eccea8f12af2910)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0eccea8f12af2910)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0eccea8f12af2910)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0eccea8f12af2910)]
    fn reference_0eccea8f12af2910(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0eccea8f12af2910"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4931f8e0b8b605b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4931F8E0B8B605B5,
        GROUP_NAME,
        "count_rust_update_4931f8e0b8b605b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4931f8e0b8b605b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4931f8e0b8b605b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4931f8e0b8b605b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4931f8e0b8b605b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4931f8e0b8b605b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4931f8e0b8b605b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4931f8e0b8b605b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4931f8e0b8b605b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4931f8e0b8b605b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4931f8e0b8b605b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4931f8e0b8b605b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4931f8e0b8b605b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4931f8e0b8b605b5)]
    fn rust_4931f8e0b8b605b5(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4931f8e0b8b605b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4931f8e0b8b605b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4931F8E0B8B605B5,
        GROUP_NAME,
        "count_rust_update_4931f8e0b8b605b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4931f8e0b8b605b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4931f8e0b8b605b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4931f8e0b8b605b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4931f8e0b8b605b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4931f8e0b8b605b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4931f8e0b8b605b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4931f8e0b8b605b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4931f8e0b8b605b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4931f8e0b8b605b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4931f8e0b8b605b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4931f8e0b8b605b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4931f8e0b8b605b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4931f8e0b8b605b5)]
    fn reference_4931f8e0b8b605b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4931f8e0b8b605b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_509651588274903e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_509651588274903E, GROUP_NAME, "count_rust_s_509651588274903e")]
    #[bench::empty(args = (0usize), setup = setup_rust_509651588274903e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_509651588274903e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_509651588274903e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_509651588274903e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_509651588274903e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_509651588274903e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_509651588274903e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_509651588274903e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_509651588274903e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_509651588274903e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_509651588274903e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_509651588274903e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_509651588274903e)]
    fn rust_509651588274903e(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_509651588274903e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_509651588274903e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_509651588274903E,
        GROUP_NAME,
        "count_rust_s_509651588274903e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_509651588274903e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_509651588274903e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_509651588274903e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_509651588274903e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_509651588274903e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_509651588274903e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_509651588274903e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_509651588274903e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_509651588274903e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_509651588274903e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_509651588274903e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_509651588274903e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_509651588274903e)]
    fn reference_509651588274903e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_509651588274903e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c1d1ff87958a4b88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C1D1FF87958A4B88, GROUP_NAME, "count_rust_m_n_c1d1ff87958a4b88")]
    #[bench::empty(args = (0usize), setup = setup_rust_c1d1ff87958a4b88)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c1d1ff87958a4b88)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c1d1ff87958a4b88)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c1d1ff87958a4b88)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c1d1ff87958a4b88)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c1d1ff87958a4b88)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c1d1ff87958a4b88)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c1d1ff87958a4b88)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c1d1ff87958a4b88)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c1d1ff87958a4b88)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c1d1ff87958a4b88)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c1d1ff87958a4b88)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c1d1ff87958a4b88)]
    fn rust_c1d1ff87958a4b88(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c1d1ff87958a4b88"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c1d1ff87958a4b88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C1D1FF87958A4B88,
        GROUP_NAME,
        "count_rust_m_n_c1d1ff87958a4b88"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c1d1ff87958a4b88)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c1d1ff87958a4b88)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c1d1ff87958a4b88)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c1d1ff87958a4b88)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c1d1ff87958a4b88)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c1d1ff87958a4b88)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c1d1ff87958a4b88)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c1d1ff87958a4b88)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c1d1ff87958a4b88)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c1d1ff87958a4b88)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c1d1ff87958a4b88)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c1d1ff87958a4b88)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c1d1ff87958a4b88)]
    fn reference_c1d1ff87958a4b88(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c1d1ff87958a4b88"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f77b1aee54774f2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F77B1AEE54774F2B,
        GROUP_NAME,
        "count_rust_delete_f77b1aee54774f2b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f77b1aee54774f2b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f77b1aee54774f2b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f77b1aee54774f2b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f77b1aee54774f2b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f77b1aee54774f2b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f77b1aee54774f2b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f77b1aee54774f2b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f77b1aee54774f2b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f77b1aee54774f2b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f77b1aee54774f2b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f77b1aee54774f2b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f77b1aee54774f2b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f77b1aee54774f2b)]
    fn rust_f77b1aee54774f2b(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f77b1aee54774f2b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f77b1aee54774f2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F77B1AEE54774F2B,
        GROUP_NAME,
        "count_rust_delete_f77b1aee54774f2b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f77b1aee54774f2b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f77b1aee54774f2b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f77b1aee54774f2b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f77b1aee54774f2b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f77b1aee54774f2b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f77b1aee54774f2b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f77b1aee54774f2b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f77b1aee54774f2b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f77b1aee54774f2b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f77b1aee54774f2b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f77b1aee54774f2b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f77b1aee54774f2b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f77b1aee54774f2b)]
    fn reference_f77b1aee54774f2b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f77b1aee54774f2b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0427cfba84cce85b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0427CFBA84CCE85B,
        GROUP_NAME,
        "count_rust_sourcemappingurl_n_0427cfba84cce85b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0427cfba84cce85b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0427cfba84cce85b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0427cfba84cce85b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0427cfba84cce85b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0427cfba84cce85b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0427cfba84cce85b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0427cfba84cce85b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0427cfba84cce85b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0427cfba84cce85b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0427cfba84cce85b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0427cfba84cce85b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0427cfba84cce85b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0427cfba84cce85b)]
    fn rust_0427cfba84cce85b(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0427cfba84cce85b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0427cfba84cce85b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0427CFBA84CCE85B,
        GROUP_NAME,
        "count_rust_sourcemappingurl_n_0427cfba84cce85b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0427cfba84cce85b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0427cfba84cce85b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0427cfba84cce85b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0427cfba84cce85b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0427cfba84cce85b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0427cfba84cce85b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0427cfba84cce85b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0427cfba84cce85b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0427cfba84cce85b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0427cfba84cce85b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0427cfba84cce85b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0427cfba84cce85b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0427cfba84cce85b)]
    fn reference_0427cfba84cce85b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0427cfba84cce85b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_40926b06bc6a8498(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_40926B06BC6A8498,
        GROUP_NAME,
        "count_rust_sourcemappingurl_n_40926b06bc6a8498"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_40926b06bc6a8498)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_40926b06bc6a8498)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_40926b06bc6a8498)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_40926b06bc6a8498)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_40926b06bc6a8498)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_40926b06bc6a8498)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_40926b06bc6a8498)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_40926b06bc6a8498)]
    #[bench::space_run(args = (8usize), setup = setup_rust_40926b06bc6a8498)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_40926b06bc6a8498)]
    #[bench::alternating(args = (10usize), setup = setup_rust_40926b06bc6a8498)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_40926b06bc6a8498)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_40926b06bc6a8498)]
    fn rust_40926b06bc6a8498(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_40926b06bc6a8498"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_40926b06bc6a8498(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_40926B06BC6A8498,
        GROUP_NAME,
        "count_rust_sourcemappingurl_n_40926b06bc6a8498"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_40926b06bc6a8498)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_40926b06bc6a8498)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_40926b06bc6a8498)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_40926b06bc6a8498)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_40926b06bc6a8498)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_40926b06bc6a8498)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_40926b06bc6a8498)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_40926b06bc6a8498)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_40926b06bc6a8498)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_40926b06bc6a8498)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_40926b06bc6a8498)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_40926b06bc6a8498)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_40926b06bc6a8498)]
    fn reference_40926b06bc6a8498(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_40926b06bc6a8498"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_39d59d6cb14e35ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_39D59D6CB14E35EE,
        GROUP_NAME,
        "count_rust_steuernummer_s_s_d_39d59d6cb14e35ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_39d59d6cb14e35ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_39d59d6cb14e35ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_39d59d6cb14e35ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_39d59d6cb14e35ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_39d59d6cb14e35ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_39d59d6cb14e35ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_39d59d6cb14e35ee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_39d59d6cb14e35ee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_39d59d6cb14e35ee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_39d59d6cb14e35ee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_39d59d6cb14e35ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_39d59d6cb14e35ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_39d59d6cb14e35ee)]
    fn rust_39d59d6cb14e35ee(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_39d59d6cb14e35ee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_39d59d6cb14e35ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_39D59D6CB14E35EE,
        GROUP_NAME,
        "count_rust_steuernummer_s_s_d_39d59d6cb14e35ee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_39d59d6cb14e35ee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_39d59d6cb14e35ee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_39d59d6cb14e35ee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_39d59d6cb14e35ee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_39d59d6cb14e35ee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_39d59d6cb14e35ee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_39d59d6cb14e35ee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_39d59d6cb14e35ee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_39d59d6cb14e35ee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_39d59d6cb14e35ee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_39d59d6cb14e35ee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_39d59d6cb14e35ee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_39d59d6cb14e35ee)]
    fn reference_39d59d6cb14e35ee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_39d59d6cb14e35ee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1ff2fcc670b42f1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1FF2FCC670B42F1B,
        GROUP_NAME,
        "count_rust_switch_n_s_w_1ff2fcc670b42f1b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1ff2fcc670b42f1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1ff2fcc670b42f1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1ff2fcc670b42f1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1ff2fcc670b42f1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1ff2fcc670b42f1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1ff2fcc670b42f1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1ff2fcc670b42f1b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1ff2fcc670b42f1b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1ff2fcc670b42f1b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1ff2fcc670b42f1b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1ff2fcc670b42f1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1ff2fcc670b42f1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1ff2fcc670b42f1b)]
    fn rust_1ff2fcc670b42f1b(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1ff2fcc670b42f1b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1ff2fcc670b42f1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1FF2FCC670B42F1B,
        GROUP_NAME,
        "count_rust_switch_n_s_w_1ff2fcc670b42f1b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1ff2fcc670b42f1b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1ff2fcc670b42f1b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1ff2fcc670b42f1b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1ff2fcc670b42f1b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1ff2fcc670b42f1b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1ff2fcc670b42f1b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1ff2fcc670b42f1b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1ff2fcc670b42f1b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1ff2fcc670b42f1b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1ff2fcc670b42f1b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1ff2fcc670b42f1b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1ff2fcc670b42f1b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1ff2fcc670b42f1b)]
    fn reference_1ff2fcc670b42f1b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1ff2fcc670b42f1b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b011cfc29621706a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B011CFC29621706A,
        GROUP_NAME,
        "count_rust_https_sharepoint_com_b011cfc29621706a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b011cfc29621706a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b011cfc29621706a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b011cfc29621706a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b011cfc29621706a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b011cfc29621706a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b011cfc29621706a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b011cfc29621706a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b011cfc29621706a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b011cfc29621706a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b011cfc29621706a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b011cfc29621706a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b011cfc29621706a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b011cfc29621706a)]
    fn rust_b011cfc29621706a(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b011cfc29621706a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b011cfc29621706a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B011CFC29621706A,
        GROUP_NAME,
        "count_rust_https_sharepoint_com_b011cfc29621706a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b011cfc29621706a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b011cfc29621706a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b011cfc29621706a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b011cfc29621706a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b011cfc29621706a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b011cfc29621706a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b011cfc29621706a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b011cfc29621706a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b011cfc29621706a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b011cfc29621706a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b011cfc29621706a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b011cfc29621706a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b011cfc29621706a)]
    fn reference_b011cfc29621706a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b011cfc29621706a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_598d4681e0c9888e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_598D4681E0C9888E,
        GROUP_NAME,
        "count_rust_name_s_a_z_598d4681e0c9888e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_598d4681e0c9888e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_598d4681e0c9888e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_598d4681e0c9888e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_598d4681e0c9888e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_598d4681e0c9888e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_598d4681e0c9888e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_598d4681e0c9888e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_598d4681e0c9888e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_598d4681e0c9888e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_598d4681e0c9888e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_598d4681e0c9888e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_598d4681e0c9888e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_598d4681e0c9888e)]
    fn rust_598d4681e0c9888e(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_598d4681e0c9888e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_598d4681e0c9888e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_598D4681E0C9888E,
        GROUP_NAME,
        "count_rust_name_s_a_z_598d4681e0c9888e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_598d4681e0c9888e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_598d4681e0c9888e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_598d4681e0c9888e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_598d4681e0c9888e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_598d4681e0c9888e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_598d4681e0c9888e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_598d4681e0c9888e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_598d4681e0c9888e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_598d4681e0c9888e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_598d4681e0c9888e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_598d4681e0c9888e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_598d4681e0c9888e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_598d4681e0c9888e)]
    fn reference_598d4681e0c9888e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_598d4681e0c9888e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_743c884cb9c66078(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_743C884CB9C66078,
        GROUP_NAME,
        "count_rust_libc_so_743c884cb9c66078"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_743c884cb9c66078)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_743c884cb9c66078)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_743c884cb9c66078)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_743c884cb9c66078)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_743c884cb9c66078)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_743c884cb9c66078)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_743c884cb9c66078)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_743c884cb9c66078)]
    #[bench::space_run(args = (8usize), setup = setup_rust_743c884cb9c66078)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_743c884cb9c66078)]
    #[bench::alternating(args = (10usize), setup = setup_rust_743c884cb9c66078)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_743c884cb9c66078)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_743c884cb9c66078)]
    fn rust_743c884cb9c66078(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_743c884cb9c66078"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_743c884cb9c66078(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_743C884CB9C66078,
        GROUP_NAME,
        "count_rust_libc_so_743c884cb9c66078"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_743c884cb9c66078)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_743c884cb9c66078)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_743c884cb9c66078)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_743c884cb9c66078)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_743c884cb9c66078)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_743c884cb9c66078)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_743c884cb9c66078)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_743c884cb9c66078)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_743c884cb9c66078)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_743c884cb9c66078)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_743c884cb9c66078)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_743c884cb9c66078)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_743c884cb9c66078)]
    fn reference_743c884cb9c66078(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_743c884cb9c66078"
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
                criterion::BenchmarkId::new(RUST_89FF0F056ABBD21C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_89ff0f056abbd21c(regime);
                    bencher.iter(|| rust_89ff0f056abbd21c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_89FF0F056ABBD21C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_89ff0f056abbd21c(regime);
                    bencher.iter(|| reference_89ff0f056abbd21c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D9AD1CBF00B49F22.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d9ad1cbf00b49f22(regime);
                    bencher.iter(|| rust_d9ad1cbf00b49f22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D9AD1CBF00B49F22.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d9ad1cbf00b49f22(regime);
                    bencher.iter(|| reference_d9ad1cbf00b49f22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_74B2BE76CDD764D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_74b2be76cdd764d1(regime);
                    bencher.iter(|| rust_74b2be76cdd764d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_74B2BE76CDD764D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_74b2be76cdd764d1(regime);
                    bencher.iter(|| reference_74b2be76cdd764d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BCBB1AA68D7B4779.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bcbb1aa68d7b4779(regime);
                    bencher.iter(|| rust_bcbb1aa68d7b4779(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BCBB1AA68D7B4779.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bcbb1aa68d7b4779(regime);
                    bencher.iter(|| reference_bcbb1aa68d7b4779(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE305E87C8E93D7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be305e87c8e93d7b(regime);
                    bencher.iter(|| rust_be305e87c8e93d7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE305E87C8E93D7B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be305e87c8e93d7b(regime);
                    bencher.iter(|| reference_be305e87c8e93d7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_06C664AE4907DC67.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_06c664ae4907dc67(regime);
                    bencher.iter(|| rust_06c664ae4907dc67(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_06C664AE4907DC67.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_06c664ae4907dc67(regime);
                    bencher.iter(|| reference_06c664ae4907dc67(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1842031273CBA914.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1842031273cba914(regime);
                    bencher.iter(|| rust_1842031273cba914(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1842031273CBA914.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1842031273cba914(regime);
                    bencher.iter(|| reference_1842031273cba914(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_570052939D165BCE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_570052939d165bce(regime);
                    bencher.iter(|| rust_570052939d165bce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_570052939D165BCE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_570052939d165bce(regime);
                    bencher.iter(|| reference_570052939d165bce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5DDD08B876E9BEA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ddd08b876e9bea1(regime);
                    bencher.iter(|| rust_5ddd08b876e9bea1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5DDD08B876E9BEA1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ddd08b876e9bea1(regime);
                    bencher.iter(|| reference_5ddd08b876e9bea1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF9724796A476E7E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af9724796a476e7e(regime);
                    bencher.iter(|| rust_af9724796a476e7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF9724796A476E7E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af9724796a476e7e(regime);
                    bencher.iter(|| reference_af9724796a476e7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D9EABEC53DF00902.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d9eabec53df00902(regime);
                    bencher.iter(|| rust_d9eabec53df00902(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D9EABEC53DF00902.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d9eabec53df00902(regime);
                    bencher.iter(|| reference_d9eabec53df00902(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EA13A07A727CE5AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ea13a07a727ce5ad(regime);
                    bencher.iter(|| rust_ea13a07a727ce5ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EA13A07A727CE5AD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ea13a07a727ce5ad(regime);
                    bencher.iter(|| reference_ea13a07a727ce5ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6139804EE32AD3C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6139804ee32ad3c1(regime);
                    bencher.iter(|| rust_6139804ee32ad3c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6139804EE32AD3C1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6139804ee32ad3c1(regime);
                    bencher.iter(|| reference_6139804ee32ad3c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A4541477EFCD3F93.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a4541477efcd3f93(regime);
                    bencher.iter(|| rust_a4541477efcd3f93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A4541477EFCD3F93.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a4541477efcd3f93(regime);
                    bencher.iter(|| reference_a4541477efcd3f93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_20C7012223A5C3ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_20c7012223a5c3ed(regime);
                    bencher.iter(|| rust_20c7012223a5c3ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_20C7012223A5C3ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_20c7012223a5c3ed(regime);
                    bencher.iter(|| reference_20c7012223a5c3ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CBEBA6DC5F9F5089.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cbeba6dc5f9f5089(regime);
                    bencher.iter(|| rust_cbeba6dc5f9f5089(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CBEBA6DC5F9F5089.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cbeba6dc5f9f5089(regime);
                    bencher.iter(|| reference_cbeba6dc5f9f5089(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FC4F9A47106CB4AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fc4f9a47106cb4ad(regime);
                    bencher.iter(|| rust_fc4f9a47106cb4ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC4F9A47106CB4AD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc4f9a47106cb4ad(regime);
                    bencher.iter(|| reference_fc4f9a47106cb4ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_06926B80ABE23FC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_06926b80abe23fc7(regime);
                    bencher.iter(|| rust_06926b80abe23fc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_06926B80ABE23FC7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_06926b80abe23fc7(regime);
                    bencher.iter(|| reference_06926b80abe23fc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FBEBE3621DB374FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fbebe3621db374fb(regime);
                    bencher.iter(|| rust_fbebe3621db374fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FBEBE3621DB374FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fbebe3621db374fb(regime);
                    bencher.iter(|| reference_fbebe3621db374fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_42E1814A3DD352AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_42e1814a3dd352ac(regime);
                    bencher.iter(|| rust_42e1814a3dd352ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_42E1814A3DD352AC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_42e1814a3dd352ac(regime);
                    bencher.iter(|| reference_42e1814a3dd352ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0ECCEA8F12AF2910.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0eccea8f12af2910(regime);
                    bencher.iter(|| rust_0eccea8f12af2910(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0ECCEA8F12AF2910.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0eccea8f12af2910(regime);
                    bencher.iter(|| reference_0eccea8f12af2910(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4931F8E0B8B605B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4931f8e0b8b605b5(regime);
                    bencher.iter(|| rust_4931f8e0b8b605b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4931F8E0B8B605B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4931f8e0b8b605b5(regime);
                    bencher.iter(|| reference_4931f8e0b8b605b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_509651588274903E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_509651588274903e(regime);
                    bencher.iter(|| rust_509651588274903e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_509651588274903E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_509651588274903e(regime);
                    bencher.iter(|| reference_509651588274903e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C1D1FF87958A4B88.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c1d1ff87958a4b88(regime);
                    bencher.iter(|| rust_c1d1ff87958a4b88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C1D1FF87958A4B88.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c1d1ff87958a4b88(regime);
                    bencher.iter(|| reference_c1d1ff87958a4b88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F77B1AEE54774F2B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f77b1aee54774f2b(regime);
                    bencher.iter(|| rust_f77b1aee54774f2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F77B1AEE54774F2B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f77b1aee54774f2b(regime);
                    bencher.iter(|| reference_f77b1aee54774f2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0427CFBA84CCE85B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0427cfba84cce85b(regime);
                    bencher.iter(|| rust_0427cfba84cce85b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0427CFBA84CCE85B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0427cfba84cce85b(regime);
                    bencher.iter(|| reference_0427cfba84cce85b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_40926B06BC6A8498.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_40926b06bc6a8498(regime);
                    bencher.iter(|| rust_40926b06bc6a8498(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_40926B06BC6A8498.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_40926b06bc6a8498(regime);
                    bencher.iter(|| reference_40926b06bc6a8498(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_39D59D6CB14E35EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_39d59d6cb14e35ee(regime);
                    bencher.iter(|| rust_39d59d6cb14e35ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_39D59D6CB14E35EE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_39d59d6cb14e35ee(regime);
                    bencher.iter(|| reference_39d59d6cb14e35ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1FF2FCC670B42F1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1ff2fcc670b42f1b(regime);
                    bencher.iter(|| rust_1ff2fcc670b42f1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1FF2FCC670B42F1B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1ff2fcc670b42f1b(regime);
                    bencher.iter(|| reference_1ff2fcc670b42f1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B011CFC29621706A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b011cfc29621706a(regime);
                    bencher.iter(|| rust_b011cfc29621706a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B011CFC29621706A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b011cfc29621706a(regime);
                    bencher.iter(|| reference_b011cfc29621706a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_598D4681E0C9888E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_598d4681e0c9888e(regime);
                    bencher.iter(|| rust_598d4681e0c9888e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_598D4681E0C9888E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_598d4681e0c9888e(regime);
                    bencher.iter(|| reference_598d4681e0c9888e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_743C884CB9C66078.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_743c884cb9c66078(regime);
                    bencher.iter(|| rust_743c884cb9c66078(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_743C884CB9C66078.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_743c884cb9c66078(regime);
                    bencher.iter(|| reference_743c884cb9c66078(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_89FF0F056ABBD21C , REFERENCE_89FF0F056ABBD21C , RUST_D9AD1CBF00B49F22 , REFERENCE_D9AD1CBF00B49F22 , RUST_74B2BE76CDD764D1 , REFERENCE_74B2BE76CDD764D1 , RUST_BCBB1AA68D7B4779 , REFERENCE_BCBB1AA68D7B4779 , RUST_BE305E87C8E93D7B , REFERENCE_BE305E87C8E93D7B , RUST_06C664AE4907DC67 , REFERENCE_06C664AE4907DC67 , RUST_1842031273CBA914 , REFERENCE_1842031273CBA914 , RUST_570052939D165BCE , REFERENCE_570052939D165BCE , RUST_5DDD08B876E9BEA1 , REFERENCE_5DDD08B876E9BEA1 , RUST_AF9724796A476E7E , REFERENCE_AF9724796A476E7E , RUST_D9EABEC53DF00902 , REFERENCE_D9EABEC53DF00902 , RUST_EA13A07A727CE5AD , REFERENCE_EA13A07A727CE5AD , RUST_6139804EE32AD3C1 , REFERENCE_6139804EE32AD3C1 , RUST_A4541477EFCD3F93 , REFERENCE_A4541477EFCD3F93 , RUST_20C7012223A5C3ED , REFERENCE_20C7012223A5C3ED , RUST_CBEBA6DC5F9F5089 , REFERENCE_CBEBA6DC5F9F5089 , RUST_FC4F9A47106CB4AD , REFERENCE_FC4F9A47106CB4AD , RUST_06926B80ABE23FC7 , REFERENCE_06926B80ABE23FC7 , RUST_FBEBE3621DB374FB , REFERENCE_FBEBE3621DB374FB , RUST_42E1814A3DD352AC , REFERENCE_42E1814A3DD352AC , RUST_0ECCEA8F12AF2910 , REFERENCE_0ECCEA8F12AF2910 , RUST_4931F8E0B8B605B5 , REFERENCE_4931F8E0B8B605B5 , RUST_509651588274903E , REFERENCE_509651588274903E , RUST_C1D1FF87958A4B88 , REFERENCE_C1D1FF87958A4B88 , RUST_F77B1AEE54774F2B , REFERENCE_F77B1AEE54774F2B , RUST_0427CFBA84CCE85B , REFERENCE_0427CFBA84CCE85B , RUST_40926B06BC6A8498 , REFERENCE_40926B06BC6A8498 , RUST_39D59D6CB14E35EE , REFERENCE_39D59D6CB14E35EE , RUST_1FF2FCC670B42F1B , REFERENCE_1FF2FCC670B42F1B , RUST_B011CFC29621706A , REFERENCE_B011CFC29621706A , RUST_598D4681E0C9888E , REFERENCE_598D4681E0C9888E , RUST_743C884CB9C66078 , REFERENCE_743C884CB9C66078] , } , } ,);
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
