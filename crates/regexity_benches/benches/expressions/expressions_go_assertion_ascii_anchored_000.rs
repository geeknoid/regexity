//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_assertion_ascii_anchored_000";
regexity::regex!(Native0, "^\\$argon2id\\$", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^\\$argon2id\\$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^%", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^%", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^a", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^a", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^\\/\\/sys\\t", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^\\/\\/sys\\t", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^/api/health", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^/api/health", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^\"HTTP", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^\"HTTP", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^! Undefined control sequence", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^! Undefined control sequence", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^v1\\.", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^v1\\.", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^\\$sha256-crypt\\$", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^\\$sha256-crypt\\$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^\\$md5-crypt\\$", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^\\$md5-crypt\\$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^\\$md5\\$", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^\\$md5\\$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^\\$pbkdf2-sha256\\$", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^\\$pbkdf2-sha256\\$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^\\$argon2i\\$", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^\\$argon2i\\$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^\\$firescrypt\\$", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^\\$firescrypt\\$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^\\/\\/sysnb\\t", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^\\/\\/sysnb\\t", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^\\$sha512-crypt\\$", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^\\$sha512-crypt\\$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^http://", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^http://", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^/public/plugins/", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^/public/plugins/", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^\\/\\/sys ", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^\\/\\/sys ", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^! ", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^! ", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^\\*", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^\\*", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^hello", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^hello", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^/debug/pprof", dialect = Go);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^/debug/pprof", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^/public/", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^/public/", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^/public/build/", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^/public/build/", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^\\/\\/sysnb ", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^\\/\\/sysnb ", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^/healthz", dialect = Go);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^/healthz", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^\\$scrypt\\$", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^\\$scrypt\\$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^/metrics", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^/metrics", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^/sys/config/cors$", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^/sys/config/cors$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^checkbox$", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^checkbox$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^/sys/internal/counters/activity/export$",
    dialect = Go
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "^/sys/internal/counters/activity/export$",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 11708usize,
        id: "06a447c329a4d069",
        pattern: "^\\$argon2id\\$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ory/kratos/blob/b86338da04a040247a07f46100a86dcfb3875909/hash/hash_comparator.go",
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
        index: 16629usize,
        id: "0956ef07b5e3fb2c",
        pattern: "^%",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/ingress-gce/blob/af13298161bc2f6cd4a5a090a7e8bc4ca5b88e18/hack/tools/vendor/honnef.co/go/tools/printf/printf.go#L198",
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
        index: 16720usize,
        id: "09572b07b5e46120",
        pattern: "^a",
        engine: "Go regexp (RE2)",
        url: "https://github.com/lc1993929/goProjects/blob/5472a02aad5014d8413761011e23326405913c23/pkg/mod/github.com/spf13/afero@v1.9.2/ro_regexp_test.go#L76",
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
        index: 16504usize,
        id: "0c88d50f80161f0a",
        pattern: "^\\/\\/sys\\t",
        engine: "Go regexp (RE2)",
        url: "https://github.com/bayars/goblog/blob/57bb97ef4ee7c9d68025a254bc06393ac1cee8f0/pkg/mod/golang.org/x/sys@v0.15.0/unix/mksyscall_solaris.go#L115",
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
        index: 15643usize,
        id: "14a473f41ed39da5",
        pattern: "^/api/health",
        engine: "Go regexp (RE2)",
        url: "https://github.com/grafana/grafana/blob/5e3a02f81d2aadf4bf24fe49ed97d872556f5bf9/pkg/middleware/request_tracing.go#L55",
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
        index: 8627usize,
        id: "26988361a6e3de79",
        pattern: "^\"HTTP",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/parser/lowercase_camel_json.go",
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
        index: 16644usize,
        id: "358f2a2c296cc162",
        pattern: "^! Undefined control sequence",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tamnd/bourbaki-solver/blob/86f443ae646c42e6ac3ab23c6ba4ef3cf5c2e94b/book/build.go#L154",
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
        index: 15954usize,
        id: "3bcb66f60989767a",
        pattern: "^v1\\.",
        engine: "Go regexp (RE2)",
        url: "https://github.com/akuity/kargo/blob/5b02ab5e39c81f603bd0d8833dddc4ead7711ea8/pkg/controller/git/commit/semver_selector_test.go#L132",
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
        index: 11718usize,
        id: "426b4ef16ecce10b",
        pattern: "^\\$sha256-crypt\\$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ory/kratos/blob/b86338da04a040247a07f46100a86dcfb3875909/hash/hash_comparator.go",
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
        index: 11711usize,
        id: "44a6022e9c03bcde",
        pattern: "^\\$md5-crypt\\$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ory/kratos/blob/b86338da04a040247a07f46100a86dcfb3875909/hash/hash_comparator.go",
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
        index: 11712usize,
        id: "66b4707f2944df9f",
        pattern: "^\\$md5\\$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ory/kratos/blob/b86338da04a040247a07f46100a86dcfb3875909/hash/hash_comparator.go",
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
        index: 11713usize,
        id: "688eb3772a12eb5c",
        pattern: "^\\$pbkdf2-sha256\\$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ory/kratos/blob/b86338da04a040247a07f46100a86dcfb3875909/hash/hash_comparator.go",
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
        index: 11707usize,
        id: "710cbc88fb1dcab7",
        pattern: "^\\$argon2i\\$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ory/kratos/blob/b86338da04a040247a07f46100a86dcfb3875909/hash/hash_comparator.go",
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
        index: 11709usize,
        id: "8ef0da280d9f186a",
        pattern: "^\\$firescrypt\\$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ory/kratos/blob/b86338da04a040247a07f46100a86dcfb3875909/hash/hash_comparator.go",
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
        index: 16503usize,
        id: "90e398b19400535a",
        pattern: "^\\/\\/sysnb\\t",
        engine: "Go regexp (RE2)",
        url: "https://github.com/bayars/goblog/blob/57bb97ef4ee7c9d68025a254bc06393ac1cee8f0/pkg/mod/golang.org/x/sys@v0.15.0/unix/mksyscall_solaris.go#L114",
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
        index: 11719usize,
        id: "97e82cd220fa175e",
        pattern: "^\\$sha512-crypt\\$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ory/kratos/blob/b86338da04a040247a07f46100a86dcfb3875909/hash/hash_comparator.go",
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
        index: 15959usize,
        id: "a2341920a11f1aaf",
        pattern: "^http://",
        engine: "Go regexp (RE2)",
        url: "https://github.com/knative/eventing/blob/973bbbc1f791c274578360917c7d492828b48cb0/test/conformance/helpers/tracing/traces.go#L87",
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
        index: 15637usize,
        id: "a9ad79f92c269429",
        pattern: "^/public/plugins/",
        engine: "Go regexp (RE2)",
        url: "https://github.com/grafana/grafana/blob/5e3a02f81d2aadf4bf24fe49ed97d872556f5bf9/pkg/middleware/request_tracing.go#L49",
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
        index: 16026usize,
        id: "ac4808df144d55c6",
        pattern: "^\\/\\/sys ",
        engine: "Go regexp (RE2)",
        url: "https://github.com/wu1du2/iddb/blob/f4f18e365c639129756995e2db5ac73dde04c9e8/src/golang.org/x/sys/unix/mksyscall_solaris.go#L117",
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
        index: 16645usize,
        id: "c2a59e1a125808c0",
        pattern: "^! ",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tamnd/bourbaki-solver/blob/86f443ae646c42e6ac3ab23c6ba4ef3cf5c2e94b/book/build.go#L155",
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
        index: 16028usize,
        id: "c375321a1308a077",
        pattern: "^\\*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/wu1du2/iddb/blob/f4f18e365c639129756995e2db5ac73dde04c9e8/src/golang.org/x/sys/unix/mksyscall_solaris.go#L193",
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
        index: 16360usize,
        id: "c5008751002c5fcf",
        pattern: "^hello",
        engine: "Go regexp (RE2)",
        url: "https://github.com/nhatthm/httpmock/blob/4a1ad470207f34bc2e4619870900da5048bf01a9/matcher/body_test.go#L44",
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
        index: 15646usize,
        id: "c961aa7ca0b3f73d",
        pattern: "^/debug/pprof",
        engine: "Go regexp (RE2)",
        url: "https://github.com/grafana/grafana/blob/5e3a02f81d2aadf4bf24fe49ed97d872556f5bf9/pkg/middleware/request_tracing.go#L59",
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
        index: 15640usize,
        id: "cc8393115f149cc4",
        pattern: "^/public/",
        engine: "Go regexp (RE2)",
        url: "https://github.com/grafana/grafana/blob/5e3a02f81d2aadf4bf24fe49ed97d872556f5bf9/pkg/middleware/request_tracing.go#L52",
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
        index: 15638usize,
        id: "dc8265b9790a2501",
        pattern: "^/public/build/",
        engine: "Go regexp (RE2)",
        url: "https://github.com/grafana/grafana/blob/5e3a02f81d2aadf4bf24fe49ed97d872556f5bf9/pkg/middleware/request_tracing.go#L50",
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
        index: 16025usize,
        id: "dcef0156eb281836",
        pattern: "^\\/\\/sysnb ",
        engine: "Go regexp (RE2)",
        url: "https://github.com/wu1du2/iddb/blob/f4f18e365c639129756995e2db5ac73dde04c9e8/src/golang.org/x/sys/unix/mksyscall_solaris.go#L116",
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
        index: 15642usize,
        id: "dd95916ef445f4ce",
        pattern: "^/healthz",
        engine: "Go regexp (RE2)",
        url: "https://github.com/grafana/grafana/blob/5e3a02f81d2aadf4bf24fe49ed97d872556f5bf9/pkg/middleware/request_tracing.go#L54",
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
        index: 11716usize,
        id: "ed4dc38b7dcf759e",
        pattern: "^\\$scrypt\\$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ory/kratos/blob/b86338da04a040247a07f46100a86dcfb3875909/hash/hash_comparator.go",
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
        index: 15641usize,
        id: "fced44ce771be167",
        pattern: "^/metrics",
        engine: "Go regexp (RE2)",
        url: "https://github.com/grafana/grafana/blob/5e3a02f81d2aadf4bf24fe49ed97d872556f5bf9/pkg/middleware/request_tracing.go#L53",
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
        index: 15655usize,
        id: "064f84a4cf833f3a",
        pattern: "^/sys/config/cors$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/e96dd83d431ac20e9e83cd63c2fbf051081590e4/api/sudo_paths.go#L28",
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
        index: 15718usize,
        id: "1342116cfd5af420",
        pattern: "^checkbox$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/88974d2db9d3ac481c53855ee6271b4a34031058/modules/markup/sanitizer_default.go#L28",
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
        index: 15656usize,
        id: "2370f3404c080e14",
        pattern: "^/sys/internal/counters/activity/export$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/e96dd83d431ac20e9e83cd63c2fbf051081590e4/api/sudo_paths.go#L32",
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
    fn setup_rust_06a447c329a4d069(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_06A447C329A4D069,
        GROUP_NAME,
        "count_rust_argon2id_06a447c329a4d069"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_06a447c329a4d069)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_06a447c329a4d069)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_06a447c329a4d069)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_06a447c329a4d069)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_06a447c329a4d069)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_06a447c329a4d069)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_06a447c329a4d069)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_06a447c329a4d069)]
    #[bench::space_run(args = (8usize), setup = setup_rust_06a447c329a4d069)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_06a447c329a4d069)]
    #[bench::alternating(args = (10usize), setup = setup_rust_06a447c329a4d069)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_06a447c329a4d069)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_06a447c329a4d069)]
    fn rust_06a447c329a4d069(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_06a447c329a4d069"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_06a447c329a4d069(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_06A447C329A4D069,
        GROUP_NAME,
        "count_rust_argon2id_06a447c329a4d069"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_06a447c329a4d069)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_06a447c329a4d069)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_06a447c329a4d069)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_06a447c329a4d069)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_06a447c329a4d069)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_06a447c329a4d069)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_06a447c329a4d069)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_06a447c329a4d069)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_06a447c329a4d069)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_06a447c329a4d069)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_06a447c329a4d069)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_06a447c329a4d069)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_06a447c329a4d069)]
    fn reference_06a447c329a4d069(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_06a447c329a4d069"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0956ef07b5e3fb2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0956EF07B5E3FB2C,
        GROUP_NAME,
        "count_rust_pattern_0956ef07b5e3fb2c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0956ef07b5e3fb2c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0956ef07b5e3fb2c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0956ef07b5e3fb2c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0956ef07b5e3fb2c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0956ef07b5e3fb2c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0956ef07b5e3fb2c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0956ef07b5e3fb2c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0956ef07b5e3fb2c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0956ef07b5e3fb2c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0956ef07b5e3fb2c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0956ef07b5e3fb2c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0956ef07b5e3fb2c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0956ef07b5e3fb2c)]
    fn rust_0956ef07b5e3fb2c(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0956ef07b5e3fb2c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0956ef07b5e3fb2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0956EF07B5E3FB2C,
        GROUP_NAME,
        "count_rust_pattern_0956ef07b5e3fb2c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0956ef07b5e3fb2c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0956ef07b5e3fb2c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0956ef07b5e3fb2c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0956ef07b5e3fb2c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0956ef07b5e3fb2c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0956ef07b5e3fb2c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0956ef07b5e3fb2c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0956ef07b5e3fb2c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0956ef07b5e3fb2c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0956ef07b5e3fb2c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0956ef07b5e3fb2c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0956ef07b5e3fb2c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0956ef07b5e3fb2c)]
    fn reference_0956ef07b5e3fb2c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0956ef07b5e3fb2c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09572b07b5e46120(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_09572B07B5E46120, GROUP_NAME, "count_rust_a_09572b07b5e46120")]
    #[bench::empty(args = (0usize), setup = setup_rust_09572b07b5e46120)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09572b07b5e46120)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09572b07b5e46120)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09572b07b5e46120)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09572b07b5e46120)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09572b07b5e46120)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09572b07b5e46120)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09572b07b5e46120)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09572b07b5e46120)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09572b07b5e46120)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09572b07b5e46120)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09572b07b5e46120)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09572b07b5e46120)]
    fn rust_09572b07b5e46120(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09572b07b5e46120"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09572b07b5e46120(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09572B07B5E46120,
        GROUP_NAME,
        "count_rust_a_09572b07b5e46120"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09572b07b5e46120)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09572b07b5e46120)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09572b07b5e46120)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09572b07b5e46120)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09572b07b5e46120)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09572b07b5e46120)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09572b07b5e46120)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09572b07b5e46120)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09572b07b5e46120)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09572b07b5e46120)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09572b07b5e46120)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09572b07b5e46120)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09572b07b5e46120)]
    fn reference_09572b07b5e46120(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09572b07b5e46120"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0c88d50f80161f0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0C88D50F80161F0A, GROUP_NAME, "count_rust_sys_t_0c88d50f80161f0a")]
    #[bench::empty(args = (0usize), setup = setup_rust_0c88d50f80161f0a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0c88d50f80161f0a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0c88d50f80161f0a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0c88d50f80161f0a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0c88d50f80161f0a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0c88d50f80161f0a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0c88d50f80161f0a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0c88d50f80161f0a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0c88d50f80161f0a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0c88d50f80161f0a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0c88d50f80161f0a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0c88d50f80161f0a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0c88d50f80161f0a)]
    fn rust_0c88d50f80161f0a(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0c88d50f80161f0a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0c88d50f80161f0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0C88D50F80161F0A,
        GROUP_NAME,
        "count_rust_sys_t_0c88d50f80161f0a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0c88d50f80161f0a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0c88d50f80161f0a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0c88d50f80161f0a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0c88d50f80161f0a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0c88d50f80161f0a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0c88d50f80161f0a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0c88d50f80161f0a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0c88d50f80161f0a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0c88d50f80161f0a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0c88d50f80161f0a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0c88d50f80161f0a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0c88d50f80161f0a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0c88d50f80161f0a)]
    fn reference_0c88d50f80161f0a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0c88d50f80161f0a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_14a473f41ed39da5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_14A473F41ED39DA5,
        GROUP_NAME,
        "count_rust_api_health_14a473f41ed39da5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_14a473f41ed39da5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_14a473f41ed39da5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_14a473f41ed39da5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_14a473f41ed39da5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_14a473f41ed39da5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_14a473f41ed39da5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_14a473f41ed39da5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_14a473f41ed39da5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_14a473f41ed39da5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_14a473f41ed39da5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_14a473f41ed39da5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_14a473f41ed39da5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_14a473f41ed39da5)]
    fn rust_14a473f41ed39da5(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_14a473f41ed39da5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_14a473f41ed39da5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_14A473F41ED39DA5,
        GROUP_NAME,
        "count_rust_api_health_14a473f41ed39da5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_14a473f41ed39da5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_14a473f41ed39da5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_14a473f41ed39da5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_14a473f41ed39da5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_14a473f41ed39da5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_14a473f41ed39da5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_14a473f41ed39da5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_14a473f41ed39da5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_14a473f41ed39da5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_14a473f41ed39da5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_14a473f41ed39da5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_14a473f41ed39da5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_14a473f41ed39da5)]
    fn reference_14a473f41ed39da5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_14a473f41ed39da5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_26988361a6e3de79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_26988361A6E3DE79, GROUP_NAME, "count_rust_http_26988361a6e3de79")]
    #[bench::empty(args = (0usize), setup = setup_rust_26988361a6e3de79)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_26988361a6e3de79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_26988361a6e3de79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_26988361a6e3de79)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_26988361a6e3de79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_26988361a6e3de79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_26988361a6e3de79)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_26988361a6e3de79)]
    #[bench::space_run(args = (8usize), setup = setup_rust_26988361a6e3de79)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_26988361a6e3de79)]
    #[bench::alternating(args = (10usize), setup = setup_rust_26988361a6e3de79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_26988361a6e3de79)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_26988361a6e3de79)]
    fn rust_26988361a6e3de79(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_26988361a6e3de79"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_26988361a6e3de79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_26988361A6E3DE79,
        GROUP_NAME,
        "count_rust_http_26988361a6e3de79"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_26988361a6e3de79)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_26988361a6e3de79)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_26988361a6e3de79)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_26988361a6e3de79)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_26988361a6e3de79)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_26988361a6e3de79)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_26988361a6e3de79)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_26988361a6e3de79)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_26988361a6e3de79)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_26988361a6e3de79)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_26988361a6e3de79)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_26988361a6e3de79)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_26988361a6e3de79)]
    fn reference_26988361a6e3de79(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_26988361a6e3de79"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_358f2a2c296cc162(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_358F2A2C296CC162,
        GROUP_NAME,
        "count_rust_undefined_control_sequence_358f2a2c296cc162"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_358f2a2c296cc162)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_358f2a2c296cc162)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_358f2a2c296cc162)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_358f2a2c296cc162)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_358f2a2c296cc162)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_358f2a2c296cc162)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_358f2a2c296cc162)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_358f2a2c296cc162)]
    #[bench::space_run(args = (8usize), setup = setup_rust_358f2a2c296cc162)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_358f2a2c296cc162)]
    #[bench::alternating(args = (10usize), setup = setup_rust_358f2a2c296cc162)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_358f2a2c296cc162)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_358f2a2c296cc162)]
    fn rust_358f2a2c296cc162(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_358f2a2c296cc162"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_358f2a2c296cc162(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_358F2A2C296CC162,
        GROUP_NAME,
        "count_rust_undefined_control_sequence_358f2a2c296cc162"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_358f2a2c296cc162)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_358f2a2c296cc162)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_358f2a2c296cc162)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_358f2a2c296cc162)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_358f2a2c296cc162)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_358f2a2c296cc162)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_358f2a2c296cc162)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_358f2a2c296cc162)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_358f2a2c296cc162)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_358f2a2c296cc162)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_358f2a2c296cc162)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_358f2a2c296cc162)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_358f2a2c296cc162)]
    fn reference_358f2a2c296cc162(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_358f2a2c296cc162"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3bcb66f60989767a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3BCB66F60989767A, GROUP_NAME, "count_rust_v1_3bcb66f60989767a")]
    #[bench::empty(args = (0usize), setup = setup_rust_3bcb66f60989767a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3bcb66f60989767a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3bcb66f60989767a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3bcb66f60989767a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3bcb66f60989767a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3bcb66f60989767a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3bcb66f60989767a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3bcb66f60989767a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3bcb66f60989767a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3bcb66f60989767a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3bcb66f60989767a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3bcb66f60989767a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3bcb66f60989767a)]
    fn rust_3bcb66f60989767a(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3bcb66f60989767a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3bcb66f60989767a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3BCB66F60989767A,
        GROUP_NAME,
        "count_rust_v1_3bcb66f60989767a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3bcb66f60989767a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3bcb66f60989767a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3bcb66f60989767a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3bcb66f60989767a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3bcb66f60989767a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3bcb66f60989767a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3bcb66f60989767a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3bcb66f60989767a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3bcb66f60989767a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3bcb66f60989767a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3bcb66f60989767a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3bcb66f60989767a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3bcb66f60989767a)]
    fn reference_3bcb66f60989767a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3bcb66f60989767a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_426b4ef16ecce10b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_426B4EF16ECCE10B,
        GROUP_NAME,
        "count_rust_sha256_crypt_426b4ef16ecce10b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_426b4ef16ecce10b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_426b4ef16ecce10b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_426b4ef16ecce10b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_426b4ef16ecce10b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_426b4ef16ecce10b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_426b4ef16ecce10b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_426b4ef16ecce10b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_426b4ef16ecce10b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_426b4ef16ecce10b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_426b4ef16ecce10b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_426b4ef16ecce10b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_426b4ef16ecce10b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_426b4ef16ecce10b)]
    fn rust_426b4ef16ecce10b(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_426b4ef16ecce10b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_426b4ef16ecce10b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_426B4EF16ECCE10B,
        GROUP_NAME,
        "count_rust_sha256_crypt_426b4ef16ecce10b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_426b4ef16ecce10b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_426b4ef16ecce10b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_426b4ef16ecce10b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_426b4ef16ecce10b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_426b4ef16ecce10b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_426b4ef16ecce10b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_426b4ef16ecce10b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_426b4ef16ecce10b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_426b4ef16ecce10b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_426b4ef16ecce10b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_426b4ef16ecce10b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_426b4ef16ecce10b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_426b4ef16ecce10b)]
    fn reference_426b4ef16ecce10b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_426b4ef16ecce10b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_44a6022e9c03bcde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_44A6022E9C03BCDE,
        GROUP_NAME,
        "count_rust_md5_crypt_44a6022e9c03bcde"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_44a6022e9c03bcde)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_44a6022e9c03bcde)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_44a6022e9c03bcde)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_44a6022e9c03bcde)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_44a6022e9c03bcde)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_44a6022e9c03bcde)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_44a6022e9c03bcde)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_44a6022e9c03bcde)]
    #[bench::space_run(args = (8usize), setup = setup_rust_44a6022e9c03bcde)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_44a6022e9c03bcde)]
    #[bench::alternating(args = (10usize), setup = setup_rust_44a6022e9c03bcde)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_44a6022e9c03bcde)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_44a6022e9c03bcde)]
    fn rust_44a6022e9c03bcde(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_44a6022e9c03bcde"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_44a6022e9c03bcde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_44A6022E9C03BCDE,
        GROUP_NAME,
        "count_rust_md5_crypt_44a6022e9c03bcde"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_44a6022e9c03bcde)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_44a6022e9c03bcde)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_44a6022e9c03bcde)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_44a6022e9c03bcde)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_44a6022e9c03bcde)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_44a6022e9c03bcde)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_44a6022e9c03bcde)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_44a6022e9c03bcde)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_44a6022e9c03bcde)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_44a6022e9c03bcde)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_44a6022e9c03bcde)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_44a6022e9c03bcde)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_44a6022e9c03bcde)]
    fn reference_44a6022e9c03bcde(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_44a6022e9c03bcde"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_66b4707f2944df9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_66B4707F2944DF9F, GROUP_NAME, "count_rust_md5_66b4707f2944df9f")]
    #[bench::empty(args = (0usize), setup = setup_rust_66b4707f2944df9f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_66b4707f2944df9f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_66b4707f2944df9f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_66b4707f2944df9f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_66b4707f2944df9f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_66b4707f2944df9f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_66b4707f2944df9f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_66b4707f2944df9f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_66b4707f2944df9f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_66b4707f2944df9f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_66b4707f2944df9f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_66b4707f2944df9f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_66b4707f2944df9f)]
    fn rust_66b4707f2944df9f(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_66b4707f2944df9f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_66b4707f2944df9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_66B4707F2944DF9F,
        GROUP_NAME,
        "count_rust_md5_66b4707f2944df9f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_66b4707f2944df9f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_66b4707f2944df9f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_66b4707f2944df9f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_66b4707f2944df9f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_66b4707f2944df9f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_66b4707f2944df9f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_66b4707f2944df9f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_66b4707f2944df9f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_66b4707f2944df9f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_66b4707f2944df9f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_66b4707f2944df9f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_66b4707f2944df9f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_66b4707f2944df9f)]
    fn reference_66b4707f2944df9f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_66b4707f2944df9f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_688eb3772a12eb5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_688EB3772A12EB5C,
        GROUP_NAME,
        "count_rust_pbkdf2_sha256_688eb3772a12eb5c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_688eb3772a12eb5c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_688eb3772a12eb5c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_688eb3772a12eb5c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_688eb3772a12eb5c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_688eb3772a12eb5c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_688eb3772a12eb5c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_688eb3772a12eb5c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_688eb3772a12eb5c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_688eb3772a12eb5c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_688eb3772a12eb5c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_688eb3772a12eb5c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_688eb3772a12eb5c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_688eb3772a12eb5c)]
    fn rust_688eb3772a12eb5c(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_688eb3772a12eb5c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_688eb3772a12eb5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_688EB3772A12EB5C,
        GROUP_NAME,
        "count_rust_pbkdf2_sha256_688eb3772a12eb5c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_688eb3772a12eb5c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_688eb3772a12eb5c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_688eb3772a12eb5c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_688eb3772a12eb5c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_688eb3772a12eb5c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_688eb3772a12eb5c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_688eb3772a12eb5c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_688eb3772a12eb5c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_688eb3772a12eb5c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_688eb3772a12eb5c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_688eb3772a12eb5c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_688eb3772a12eb5c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_688eb3772a12eb5c)]
    fn reference_688eb3772a12eb5c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_688eb3772a12eb5c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_710cbc88fb1dcab7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_710CBC88FB1DCAB7,
        GROUP_NAME,
        "count_rust_argon2i_710cbc88fb1dcab7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_710cbc88fb1dcab7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_710cbc88fb1dcab7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_710cbc88fb1dcab7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_710cbc88fb1dcab7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_710cbc88fb1dcab7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_710cbc88fb1dcab7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_710cbc88fb1dcab7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_710cbc88fb1dcab7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_710cbc88fb1dcab7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_710cbc88fb1dcab7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_710cbc88fb1dcab7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_710cbc88fb1dcab7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_710cbc88fb1dcab7)]
    fn rust_710cbc88fb1dcab7(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_710cbc88fb1dcab7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_710cbc88fb1dcab7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_710CBC88FB1DCAB7,
        GROUP_NAME,
        "count_rust_argon2i_710cbc88fb1dcab7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_710cbc88fb1dcab7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_710cbc88fb1dcab7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_710cbc88fb1dcab7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_710cbc88fb1dcab7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_710cbc88fb1dcab7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_710cbc88fb1dcab7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_710cbc88fb1dcab7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_710cbc88fb1dcab7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_710cbc88fb1dcab7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_710cbc88fb1dcab7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_710cbc88fb1dcab7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_710cbc88fb1dcab7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_710cbc88fb1dcab7)]
    fn reference_710cbc88fb1dcab7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_710cbc88fb1dcab7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8ef0da280d9f186a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8EF0DA280D9F186A,
        GROUP_NAME,
        "count_rust_firescrypt_8ef0da280d9f186a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8ef0da280d9f186a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8ef0da280d9f186a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8ef0da280d9f186a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8ef0da280d9f186a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8ef0da280d9f186a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8ef0da280d9f186a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8ef0da280d9f186a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8ef0da280d9f186a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8ef0da280d9f186a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8ef0da280d9f186a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8ef0da280d9f186a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8ef0da280d9f186a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8ef0da280d9f186a)]
    fn rust_8ef0da280d9f186a(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8ef0da280d9f186a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8ef0da280d9f186a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8EF0DA280D9F186A,
        GROUP_NAME,
        "count_rust_firescrypt_8ef0da280d9f186a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8ef0da280d9f186a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8ef0da280d9f186a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8ef0da280d9f186a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8ef0da280d9f186a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8ef0da280d9f186a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8ef0da280d9f186a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8ef0da280d9f186a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8ef0da280d9f186a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8ef0da280d9f186a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8ef0da280d9f186a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8ef0da280d9f186a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8ef0da280d9f186a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8ef0da280d9f186a)]
    fn reference_8ef0da280d9f186a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8ef0da280d9f186a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_90e398b19400535a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_90E398B19400535A,
        GROUP_NAME,
        "count_rust_sysnb_t_90e398b19400535a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_90e398b19400535a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_90e398b19400535a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_90e398b19400535a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_90e398b19400535a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_90e398b19400535a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_90e398b19400535a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_90e398b19400535a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_90e398b19400535a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_90e398b19400535a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_90e398b19400535a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_90e398b19400535a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_90e398b19400535a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_90e398b19400535a)]
    fn rust_90e398b19400535a(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_90e398b19400535a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_90e398b19400535a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_90E398B19400535A,
        GROUP_NAME,
        "count_rust_sysnb_t_90e398b19400535a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_90e398b19400535a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_90e398b19400535a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_90e398b19400535a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_90e398b19400535a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_90e398b19400535a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_90e398b19400535a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_90e398b19400535a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_90e398b19400535a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_90e398b19400535a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_90e398b19400535a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_90e398b19400535a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_90e398b19400535a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_90e398b19400535a)]
    fn reference_90e398b19400535a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_90e398b19400535a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_97e82cd220fa175e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_97E82CD220FA175E,
        GROUP_NAME,
        "count_rust_sha512_crypt_97e82cd220fa175e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_97e82cd220fa175e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_97e82cd220fa175e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_97e82cd220fa175e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_97e82cd220fa175e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_97e82cd220fa175e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_97e82cd220fa175e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_97e82cd220fa175e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_97e82cd220fa175e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_97e82cd220fa175e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_97e82cd220fa175e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_97e82cd220fa175e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_97e82cd220fa175e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_97e82cd220fa175e)]
    fn rust_97e82cd220fa175e(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_97e82cd220fa175e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_97e82cd220fa175e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_97E82CD220FA175E,
        GROUP_NAME,
        "count_rust_sha512_crypt_97e82cd220fa175e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_97e82cd220fa175e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_97e82cd220fa175e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_97e82cd220fa175e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_97e82cd220fa175e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_97e82cd220fa175e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_97e82cd220fa175e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_97e82cd220fa175e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_97e82cd220fa175e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_97e82cd220fa175e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_97e82cd220fa175e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_97e82cd220fa175e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_97e82cd220fa175e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_97e82cd220fa175e)]
    fn reference_97e82cd220fa175e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_97e82cd220fa175e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2341920a11f1aaf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A2341920A11F1AAF, GROUP_NAME, "count_rust_http_a2341920a11f1aaf")]
    #[bench::empty(args = (0usize), setup = setup_rust_a2341920a11f1aaf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2341920a11f1aaf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2341920a11f1aaf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2341920a11f1aaf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2341920a11f1aaf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2341920a11f1aaf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2341920a11f1aaf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2341920a11f1aaf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2341920a11f1aaf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2341920a11f1aaf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2341920a11f1aaf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2341920a11f1aaf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2341920a11f1aaf)]
    fn rust_a2341920a11f1aaf(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2341920a11f1aaf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2341920a11f1aaf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2341920A11F1AAF,
        GROUP_NAME,
        "count_rust_http_a2341920a11f1aaf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2341920a11f1aaf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2341920a11f1aaf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2341920a11f1aaf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2341920a11f1aaf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2341920a11f1aaf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2341920a11f1aaf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2341920a11f1aaf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2341920a11f1aaf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2341920a11f1aaf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2341920a11f1aaf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2341920a11f1aaf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2341920a11f1aaf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2341920a11f1aaf)]
    fn reference_a2341920a11f1aaf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2341920a11f1aaf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a9ad79f92c269429(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A9AD79F92C269429,
        GROUP_NAME,
        "count_rust_public_plugins_a9ad79f92c269429"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a9ad79f92c269429)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a9ad79f92c269429)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a9ad79f92c269429)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a9ad79f92c269429)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a9ad79f92c269429)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a9ad79f92c269429)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a9ad79f92c269429)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a9ad79f92c269429)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a9ad79f92c269429)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a9ad79f92c269429)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a9ad79f92c269429)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a9ad79f92c269429)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a9ad79f92c269429)]
    fn rust_a9ad79f92c269429(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a9ad79f92c269429"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a9ad79f92c269429(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A9AD79F92C269429,
        GROUP_NAME,
        "count_rust_public_plugins_a9ad79f92c269429"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a9ad79f92c269429)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a9ad79f92c269429)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a9ad79f92c269429)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a9ad79f92c269429)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a9ad79f92c269429)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a9ad79f92c269429)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a9ad79f92c269429)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a9ad79f92c269429)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a9ad79f92c269429)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a9ad79f92c269429)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a9ad79f92c269429)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a9ad79f92c269429)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a9ad79f92c269429)]
    fn reference_a9ad79f92c269429(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a9ad79f92c269429"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ac4808df144d55c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AC4808DF144D55C6, GROUP_NAME, "count_rust_sys_ac4808df144d55c6")]
    #[bench::empty(args = (0usize), setup = setup_rust_ac4808df144d55c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ac4808df144d55c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ac4808df144d55c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ac4808df144d55c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ac4808df144d55c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ac4808df144d55c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ac4808df144d55c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ac4808df144d55c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ac4808df144d55c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ac4808df144d55c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ac4808df144d55c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ac4808df144d55c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ac4808df144d55c6)]
    fn rust_ac4808df144d55c6(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ac4808df144d55c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ac4808df144d55c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AC4808DF144D55C6,
        GROUP_NAME,
        "count_rust_sys_ac4808df144d55c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ac4808df144d55c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ac4808df144d55c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ac4808df144d55c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ac4808df144d55c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ac4808df144d55c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ac4808df144d55c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ac4808df144d55c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ac4808df144d55c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ac4808df144d55c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ac4808df144d55c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ac4808df144d55c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ac4808df144d55c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ac4808df144d55c6)]
    fn reference_ac4808df144d55c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ac4808df144d55c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c2a59e1a125808c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C2A59E1A125808C0,
        GROUP_NAME,
        "count_rust_pattern_c2a59e1a125808c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c2a59e1a125808c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c2a59e1a125808c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c2a59e1a125808c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c2a59e1a125808c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c2a59e1a125808c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c2a59e1a125808c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c2a59e1a125808c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c2a59e1a125808c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c2a59e1a125808c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c2a59e1a125808c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c2a59e1a125808c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c2a59e1a125808c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c2a59e1a125808c0)]
    fn rust_c2a59e1a125808c0(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c2a59e1a125808c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c2a59e1a125808c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C2A59E1A125808C0,
        GROUP_NAME,
        "count_rust_pattern_c2a59e1a125808c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c2a59e1a125808c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c2a59e1a125808c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c2a59e1a125808c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c2a59e1a125808c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c2a59e1a125808c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c2a59e1a125808c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c2a59e1a125808c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c2a59e1a125808c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c2a59e1a125808c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c2a59e1a125808c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c2a59e1a125808c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c2a59e1a125808c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c2a59e1a125808c0)]
    fn reference_c2a59e1a125808c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c2a59e1a125808c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c375321a1308a077(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C375321A1308A077,
        GROUP_NAME,
        "count_rust_pattern_c375321a1308a077"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c375321a1308a077)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c375321a1308a077)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c375321a1308a077)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c375321a1308a077)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c375321a1308a077)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c375321a1308a077)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c375321a1308a077)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c375321a1308a077)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c375321a1308a077)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c375321a1308a077)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c375321a1308a077)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c375321a1308a077)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c375321a1308a077)]
    fn rust_c375321a1308a077(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c375321a1308a077"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c375321a1308a077(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C375321A1308A077,
        GROUP_NAME,
        "count_rust_pattern_c375321a1308a077"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c375321a1308a077)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c375321a1308a077)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c375321a1308a077)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c375321a1308a077)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c375321a1308a077)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c375321a1308a077)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c375321a1308a077)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c375321a1308a077)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c375321a1308a077)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c375321a1308a077)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c375321a1308a077)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c375321a1308a077)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c375321a1308a077)]
    fn reference_c375321a1308a077(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c375321a1308a077"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c5008751002c5fcf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C5008751002C5FCF, GROUP_NAME, "count_rust_hello_c5008751002c5fcf")]
    #[bench::empty(args = (0usize), setup = setup_rust_c5008751002c5fcf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c5008751002c5fcf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c5008751002c5fcf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c5008751002c5fcf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c5008751002c5fcf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c5008751002c5fcf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c5008751002c5fcf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c5008751002c5fcf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c5008751002c5fcf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c5008751002c5fcf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c5008751002c5fcf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c5008751002c5fcf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c5008751002c5fcf)]
    fn rust_c5008751002c5fcf(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c5008751002c5fcf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c5008751002c5fcf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C5008751002C5FCF,
        GROUP_NAME,
        "count_rust_hello_c5008751002c5fcf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c5008751002c5fcf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c5008751002c5fcf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c5008751002c5fcf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c5008751002c5fcf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c5008751002c5fcf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c5008751002c5fcf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c5008751002c5fcf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c5008751002c5fcf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c5008751002c5fcf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c5008751002c5fcf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c5008751002c5fcf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c5008751002c5fcf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c5008751002c5fcf)]
    fn reference_c5008751002c5fcf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c5008751002c5fcf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c961aa7ca0b3f73d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C961AA7CA0B3F73D,
        GROUP_NAME,
        "count_rust_debug_pprof_c961aa7ca0b3f73d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c961aa7ca0b3f73d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c961aa7ca0b3f73d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c961aa7ca0b3f73d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c961aa7ca0b3f73d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c961aa7ca0b3f73d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c961aa7ca0b3f73d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c961aa7ca0b3f73d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c961aa7ca0b3f73d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c961aa7ca0b3f73d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c961aa7ca0b3f73d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c961aa7ca0b3f73d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c961aa7ca0b3f73d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c961aa7ca0b3f73d)]
    fn rust_c961aa7ca0b3f73d(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c961aa7ca0b3f73d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c961aa7ca0b3f73d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C961AA7CA0B3F73D,
        GROUP_NAME,
        "count_rust_debug_pprof_c961aa7ca0b3f73d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c961aa7ca0b3f73d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c961aa7ca0b3f73d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c961aa7ca0b3f73d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c961aa7ca0b3f73d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c961aa7ca0b3f73d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c961aa7ca0b3f73d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c961aa7ca0b3f73d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c961aa7ca0b3f73d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c961aa7ca0b3f73d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c961aa7ca0b3f73d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c961aa7ca0b3f73d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c961aa7ca0b3f73d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c961aa7ca0b3f73d)]
    fn reference_c961aa7ca0b3f73d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c961aa7ca0b3f73d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc8393115f149cc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC8393115F149CC4,
        GROUP_NAME,
        "count_rust_public_cc8393115f149cc4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc8393115f149cc4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc8393115f149cc4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc8393115f149cc4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc8393115f149cc4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc8393115f149cc4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc8393115f149cc4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc8393115f149cc4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc8393115f149cc4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc8393115f149cc4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc8393115f149cc4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc8393115f149cc4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc8393115f149cc4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc8393115f149cc4)]
    fn rust_cc8393115f149cc4(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc8393115f149cc4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc8393115f149cc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC8393115F149CC4,
        GROUP_NAME,
        "count_rust_public_cc8393115f149cc4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc8393115f149cc4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc8393115f149cc4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc8393115f149cc4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc8393115f149cc4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc8393115f149cc4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc8393115f149cc4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc8393115f149cc4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc8393115f149cc4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc8393115f149cc4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc8393115f149cc4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc8393115f149cc4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc8393115f149cc4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc8393115f149cc4)]
    fn reference_cc8393115f149cc4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc8393115f149cc4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dc8265b9790a2501(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DC8265B9790A2501,
        GROUP_NAME,
        "count_rust_public_build_dc8265b9790a2501"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dc8265b9790a2501)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dc8265b9790a2501)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dc8265b9790a2501)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dc8265b9790a2501)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dc8265b9790a2501)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dc8265b9790a2501)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dc8265b9790a2501)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dc8265b9790a2501)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dc8265b9790a2501)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dc8265b9790a2501)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dc8265b9790a2501)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dc8265b9790a2501)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dc8265b9790a2501)]
    fn rust_dc8265b9790a2501(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dc8265b9790a2501"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dc8265b9790a2501(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DC8265B9790A2501,
        GROUP_NAME,
        "count_rust_public_build_dc8265b9790a2501"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dc8265b9790a2501)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dc8265b9790a2501)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dc8265b9790a2501)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dc8265b9790a2501)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dc8265b9790a2501)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dc8265b9790a2501)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dc8265b9790a2501)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dc8265b9790a2501)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dc8265b9790a2501)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dc8265b9790a2501)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dc8265b9790a2501)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dc8265b9790a2501)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dc8265b9790a2501)]
    fn reference_dc8265b9790a2501(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dc8265b9790a2501"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dcef0156eb281836(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DCEF0156EB281836, GROUP_NAME, "count_rust_sysnb_dcef0156eb281836")]
    #[bench::empty(args = (0usize), setup = setup_rust_dcef0156eb281836)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dcef0156eb281836)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dcef0156eb281836)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dcef0156eb281836)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dcef0156eb281836)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dcef0156eb281836)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dcef0156eb281836)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dcef0156eb281836)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dcef0156eb281836)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dcef0156eb281836)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dcef0156eb281836)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dcef0156eb281836)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dcef0156eb281836)]
    fn rust_dcef0156eb281836(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dcef0156eb281836"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dcef0156eb281836(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DCEF0156EB281836,
        GROUP_NAME,
        "count_rust_sysnb_dcef0156eb281836"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dcef0156eb281836)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dcef0156eb281836)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dcef0156eb281836)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dcef0156eb281836)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dcef0156eb281836)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dcef0156eb281836)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dcef0156eb281836)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dcef0156eb281836)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dcef0156eb281836)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dcef0156eb281836)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dcef0156eb281836)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dcef0156eb281836)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dcef0156eb281836)]
    fn reference_dcef0156eb281836(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dcef0156eb281836"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dd95916ef445f4ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DD95916EF445F4CE,
        GROUP_NAME,
        "count_rust_healthz_dd95916ef445f4ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dd95916ef445f4ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd95916ef445f4ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd95916ef445f4ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd95916ef445f4ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd95916ef445f4ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd95916ef445f4ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd95916ef445f4ce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd95916ef445f4ce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd95916ef445f4ce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd95916ef445f4ce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd95916ef445f4ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd95916ef445f4ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd95916ef445f4ce)]
    fn rust_dd95916ef445f4ce(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd95916ef445f4ce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd95916ef445f4ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD95916EF445F4CE,
        GROUP_NAME,
        "count_rust_healthz_dd95916ef445f4ce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd95916ef445f4ce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd95916ef445f4ce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd95916ef445f4ce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd95916ef445f4ce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd95916ef445f4ce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd95916ef445f4ce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd95916ef445f4ce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd95916ef445f4ce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd95916ef445f4ce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd95916ef445f4ce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd95916ef445f4ce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd95916ef445f4ce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd95916ef445f4ce)]
    fn reference_dd95916ef445f4ce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd95916ef445f4ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ed4dc38b7dcf759e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ED4DC38B7DCF759E,
        GROUP_NAME,
        "count_rust_scrypt_ed4dc38b7dcf759e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ed4dc38b7dcf759e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ed4dc38b7dcf759e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ed4dc38b7dcf759e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ed4dc38b7dcf759e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ed4dc38b7dcf759e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ed4dc38b7dcf759e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ed4dc38b7dcf759e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ed4dc38b7dcf759e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ed4dc38b7dcf759e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ed4dc38b7dcf759e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ed4dc38b7dcf759e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ed4dc38b7dcf759e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ed4dc38b7dcf759e)]
    fn rust_ed4dc38b7dcf759e(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ed4dc38b7dcf759e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ed4dc38b7dcf759e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ED4DC38B7DCF759E,
        GROUP_NAME,
        "count_rust_scrypt_ed4dc38b7dcf759e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ed4dc38b7dcf759e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ed4dc38b7dcf759e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ed4dc38b7dcf759e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ed4dc38b7dcf759e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ed4dc38b7dcf759e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ed4dc38b7dcf759e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ed4dc38b7dcf759e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ed4dc38b7dcf759e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ed4dc38b7dcf759e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ed4dc38b7dcf759e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ed4dc38b7dcf759e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ed4dc38b7dcf759e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ed4dc38b7dcf759e)]
    fn reference_ed4dc38b7dcf759e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ed4dc38b7dcf759e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fced44ce771be167(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FCED44CE771BE167,
        GROUP_NAME,
        "count_rust_metrics_fced44ce771be167"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fced44ce771be167)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fced44ce771be167)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fced44ce771be167)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fced44ce771be167)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fced44ce771be167)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fced44ce771be167)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fced44ce771be167)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fced44ce771be167)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fced44ce771be167)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fced44ce771be167)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fced44ce771be167)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fced44ce771be167)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fced44ce771be167)]
    fn rust_fced44ce771be167(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fced44ce771be167"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fced44ce771be167(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FCED44CE771BE167,
        GROUP_NAME,
        "count_rust_metrics_fced44ce771be167"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fced44ce771be167)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fced44ce771be167)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fced44ce771be167)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fced44ce771be167)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fced44ce771be167)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fced44ce771be167)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fced44ce771be167)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fced44ce771be167)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fced44ce771be167)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fced44ce771be167)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fced44ce771be167)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fced44ce771be167)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fced44ce771be167)]
    fn reference_fced44ce771be167(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fced44ce771be167"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_064f84a4cf833f3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_064F84A4CF833F3A,
        GROUP_NAME,
        "count_rust_sys_config_cors_064f84a4cf833f3a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_064f84a4cf833f3a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_064f84a4cf833f3a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_064f84a4cf833f3a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_064f84a4cf833f3a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_064f84a4cf833f3a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_064f84a4cf833f3a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_064f84a4cf833f3a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_064f84a4cf833f3a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_064f84a4cf833f3a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_064f84a4cf833f3a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_064f84a4cf833f3a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_064f84a4cf833f3a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_064f84a4cf833f3a)]
    fn rust_064f84a4cf833f3a(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_064f84a4cf833f3a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_064f84a4cf833f3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_064F84A4CF833F3A,
        GROUP_NAME,
        "count_rust_sys_config_cors_064f84a4cf833f3a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_064f84a4cf833f3a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_064f84a4cf833f3a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_064f84a4cf833f3a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_064f84a4cf833f3a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_064f84a4cf833f3a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_064f84a4cf833f3a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_064f84a4cf833f3a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_064f84a4cf833f3a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_064f84a4cf833f3a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_064f84a4cf833f3a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_064f84a4cf833f3a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_064f84a4cf833f3a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_064f84a4cf833f3a)]
    fn reference_064f84a4cf833f3a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_064f84a4cf833f3a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1342116cfd5af420(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1342116CFD5AF420,
        GROUP_NAME,
        "count_rust_checkbox_1342116cfd5af420"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1342116cfd5af420)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1342116cfd5af420)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1342116cfd5af420)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1342116cfd5af420)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1342116cfd5af420)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1342116cfd5af420)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1342116cfd5af420)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1342116cfd5af420)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1342116cfd5af420)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1342116cfd5af420)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1342116cfd5af420)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1342116cfd5af420)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1342116cfd5af420)]
    fn rust_1342116cfd5af420(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1342116cfd5af420"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1342116cfd5af420(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1342116CFD5AF420,
        GROUP_NAME,
        "count_rust_checkbox_1342116cfd5af420"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1342116cfd5af420)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1342116cfd5af420)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1342116cfd5af420)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1342116cfd5af420)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1342116cfd5af420)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1342116cfd5af420)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1342116cfd5af420)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1342116cfd5af420)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1342116cfd5af420)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1342116cfd5af420)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1342116cfd5af420)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1342116cfd5af420)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1342116cfd5af420)]
    fn reference_1342116cfd5af420(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1342116cfd5af420"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2370f3404c080e14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2370F3404C080E14,
        GROUP_NAME,
        "count_rust_sys_internal_counters_activi_2370f3404c080e14"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2370f3404c080e14)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2370f3404c080e14)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2370f3404c080e14)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2370f3404c080e14)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2370f3404c080e14)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2370f3404c080e14)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2370f3404c080e14)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2370f3404c080e14)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2370f3404c080e14)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2370f3404c080e14)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2370f3404c080e14)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2370f3404c080e14)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2370f3404c080e14)]
    fn rust_2370f3404c080e14(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2370f3404c080e14"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2370f3404c080e14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2370F3404C080E14,
        GROUP_NAME,
        "count_rust_sys_internal_counters_activi_2370f3404c080e14"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2370f3404c080e14)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2370f3404c080e14)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2370f3404c080e14)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2370f3404c080e14)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2370f3404c080e14)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2370f3404c080e14)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2370f3404c080e14)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2370f3404c080e14)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2370f3404c080e14)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2370f3404c080e14)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2370f3404c080e14)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2370f3404c080e14)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2370f3404c080e14)]
    fn reference_2370f3404c080e14(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2370f3404c080e14"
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
                criterion::BenchmarkId::new(RUST_06A447C329A4D069.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_06a447c329a4d069(regime);
                    bencher.iter(|| rust_06a447c329a4d069(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_06A447C329A4D069.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_06a447c329a4d069(regime);
                    bencher.iter(|| reference_06a447c329a4d069(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0956EF07B5E3FB2C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0956ef07b5e3fb2c(regime);
                    bencher.iter(|| rust_0956ef07b5e3fb2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0956EF07B5E3FB2C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0956ef07b5e3fb2c(regime);
                    bencher.iter(|| reference_0956ef07b5e3fb2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09572B07B5E46120.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09572b07b5e46120(regime);
                    bencher.iter(|| rust_09572b07b5e46120(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09572B07B5E46120.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09572b07b5e46120(regime);
                    bencher.iter(|| reference_09572b07b5e46120(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0C88D50F80161F0A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0c88d50f80161f0a(regime);
                    bencher.iter(|| rust_0c88d50f80161f0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0C88D50F80161F0A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0c88d50f80161f0a(regime);
                    bencher.iter(|| reference_0c88d50f80161f0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_14A473F41ED39DA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_14a473f41ed39da5(regime);
                    bencher.iter(|| rust_14a473f41ed39da5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_14A473F41ED39DA5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_14a473f41ed39da5(regime);
                    bencher.iter(|| reference_14a473f41ed39da5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_26988361A6E3DE79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_26988361a6e3de79(regime);
                    bencher.iter(|| rust_26988361a6e3de79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_26988361A6E3DE79.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_26988361a6e3de79(regime);
                    bencher.iter(|| reference_26988361a6e3de79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_358F2A2C296CC162.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_358f2a2c296cc162(regime);
                    bencher.iter(|| rust_358f2a2c296cc162(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_358F2A2C296CC162.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_358f2a2c296cc162(regime);
                    bencher.iter(|| reference_358f2a2c296cc162(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3BCB66F60989767A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3bcb66f60989767a(regime);
                    bencher.iter(|| rust_3bcb66f60989767a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3BCB66F60989767A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3bcb66f60989767a(regime);
                    bencher.iter(|| reference_3bcb66f60989767a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_426B4EF16ECCE10B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_426b4ef16ecce10b(regime);
                    bencher.iter(|| rust_426b4ef16ecce10b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_426B4EF16ECCE10B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_426b4ef16ecce10b(regime);
                    bencher.iter(|| reference_426b4ef16ecce10b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_44A6022E9C03BCDE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_44a6022e9c03bcde(regime);
                    bencher.iter(|| rust_44a6022e9c03bcde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_44A6022E9C03BCDE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_44a6022e9c03bcde(regime);
                    bencher.iter(|| reference_44a6022e9c03bcde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_66B4707F2944DF9F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_66b4707f2944df9f(regime);
                    bencher.iter(|| rust_66b4707f2944df9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_66B4707F2944DF9F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_66b4707f2944df9f(regime);
                    bencher.iter(|| reference_66b4707f2944df9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_688EB3772A12EB5C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_688eb3772a12eb5c(regime);
                    bencher.iter(|| rust_688eb3772a12eb5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_688EB3772A12EB5C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_688eb3772a12eb5c(regime);
                    bencher.iter(|| reference_688eb3772a12eb5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_710CBC88FB1DCAB7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_710cbc88fb1dcab7(regime);
                    bencher.iter(|| rust_710cbc88fb1dcab7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_710CBC88FB1DCAB7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_710cbc88fb1dcab7(regime);
                    bencher.iter(|| reference_710cbc88fb1dcab7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8EF0DA280D9F186A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8ef0da280d9f186a(regime);
                    bencher.iter(|| rust_8ef0da280d9f186a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8EF0DA280D9F186A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8ef0da280d9f186a(regime);
                    bencher.iter(|| reference_8ef0da280d9f186a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_90E398B19400535A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_90e398b19400535a(regime);
                    bencher.iter(|| rust_90e398b19400535a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_90E398B19400535A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_90e398b19400535a(regime);
                    bencher.iter(|| reference_90e398b19400535a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_97E82CD220FA175E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_97e82cd220fa175e(regime);
                    bencher.iter(|| rust_97e82cd220fa175e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_97E82CD220FA175E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_97e82cd220fa175e(regime);
                    bencher.iter(|| reference_97e82cd220fa175e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2341920A11F1AAF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2341920a11f1aaf(regime);
                    bencher.iter(|| rust_a2341920a11f1aaf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2341920A11F1AAF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2341920a11f1aaf(regime);
                    bencher.iter(|| reference_a2341920a11f1aaf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A9AD79F92C269429.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a9ad79f92c269429(regime);
                    bencher.iter(|| rust_a9ad79f92c269429(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A9AD79F92C269429.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a9ad79f92c269429(regime);
                    bencher.iter(|| reference_a9ad79f92c269429(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AC4808DF144D55C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ac4808df144d55c6(regime);
                    bencher.iter(|| rust_ac4808df144d55c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AC4808DF144D55C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ac4808df144d55c6(regime);
                    bencher.iter(|| reference_ac4808df144d55c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C2A59E1A125808C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c2a59e1a125808c0(regime);
                    bencher.iter(|| rust_c2a59e1a125808c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C2A59E1A125808C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c2a59e1a125808c0(regime);
                    bencher.iter(|| reference_c2a59e1a125808c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C375321A1308A077.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c375321a1308a077(regime);
                    bencher.iter(|| rust_c375321a1308a077(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C375321A1308A077.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c375321a1308a077(regime);
                    bencher.iter(|| reference_c375321a1308a077(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C5008751002C5FCF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c5008751002c5fcf(regime);
                    bencher.iter(|| rust_c5008751002c5fcf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C5008751002C5FCF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c5008751002c5fcf(regime);
                    bencher.iter(|| reference_c5008751002c5fcf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C961AA7CA0B3F73D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c961aa7ca0b3f73d(regime);
                    bencher.iter(|| rust_c961aa7ca0b3f73d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C961AA7CA0B3F73D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c961aa7ca0b3f73d(regime);
                    bencher.iter(|| reference_c961aa7ca0b3f73d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC8393115F149CC4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc8393115f149cc4(regime);
                    bencher.iter(|| rust_cc8393115f149cc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC8393115F149CC4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc8393115f149cc4(regime);
                    bencher.iter(|| reference_cc8393115f149cc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DC8265B9790A2501.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dc8265b9790a2501(regime);
                    bencher.iter(|| rust_dc8265b9790a2501(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DC8265B9790A2501.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dc8265b9790a2501(regime);
                    bencher.iter(|| reference_dc8265b9790a2501(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DCEF0156EB281836.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dcef0156eb281836(regime);
                    bencher.iter(|| rust_dcef0156eb281836(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DCEF0156EB281836.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dcef0156eb281836(regime);
                    bencher.iter(|| reference_dcef0156eb281836(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DD95916EF445F4CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd95916ef445f4ce(regime);
                    bencher.iter(|| rust_dd95916ef445f4ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD95916EF445F4CE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd95916ef445f4ce(regime);
                    bencher.iter(|| reference_dd95916ef445f4ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ED4DC38B7DCF759E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ed4dc38b7dcf759e(regime);
                    bencher.iter(|| rust_ed4dc38b7dcf759e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ED4DC38B7DCF759E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ed4dc38b7dcf759e(regime);
                    bencher.iter(|| reference_ed4dc38b7dcf759e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FCED44CE771BE167.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fced44ce771be167(regime);
                    bencher.iter(|| rust_fced44ce771be167(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FCED44CE771BE167.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fced44ce771be167(regime);
                    bencher.iter(|| reference_fced44ce771be167(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_064F84A4CF833F3A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_064f84a4cf833f3a(regime);
                    bencher.iter(|| rust_064f84a4cf833f3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_064F84A4CF833F3A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_064f84a4cf833f3a(regime);
                    bencher.iter(|| reference_064f84a4cf833f3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1342116CFD5AF420.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1342116cfd5af420(regime);
                    bencher.iter(|| rust_1342116cfd5af420(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1342116CFD5AF420.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1342116cfd5af420(regime);
                    bencher.iter(|| reference_1342116cfd5af420(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2370F3404C080E14.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2370f3404c080e14(regime);
                    bencher.iter(|| rust_2370f3404c080e14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2370F3404C080E14.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2370f3404c080e14(regime);
                    bencher.iter(|| reference_2370f3404c080e14(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_06A447C329A4D069 , REFERENCE_06A447C329A4D069 , RUST_0956EF07B5E3FB2C , REFERENCE_0956EF07B5E3FB2C , RUST_09572B07B5E46120 , REFERENCE_09572B07B5E46120 , RUST_0C88D50F80161F0A , REFERENCE_0C88D50F80161F0A , RUST_14A473F41ED39DA5 , REFERENCE_14A473F41ED39DA5 , RUST_26988361A6E3DE79 , REFERENCE_26988361A6E3DE79 , RUST_358F2A2C296CC162 , REFERENCE_358F2A2C296CC162 , RUST_3BCB66F60989767A , REFERENCE_3BCB66F60989767A , RUST_426B4EF16ECCE10B , REFERENCE_426B4EF16ECCE10B , RUST_44A6022E9C03BCDE , REFERENCE_44A6022E9C03BCDE , RUST_66B4707F2944DF9F , REFERENCE_66B4707F2944DF9F , RUST_688EB3772A12EB5C , REFERENCE_688EB3772A12EB5C , RUST_710CBC88FB1DCAB7 , REFERENCE_710CBC88FB1DCAB7 , RUST_8EF0DA280D9F186A , REFERENCE_8EF0DA280D9F186A , RUST_90E398B19400535A , REFERENCE_90E398B19400535A , RUST_97E82CD220FA175E , REFERENCE_97E82CD220FA175E , RUST_A2341920A11F1AAF , REFERENCE_A2341920A11F1AAF , RUST_A9AD79F92C269429 , REFERENCE_A9AD79F92C269429 , RUST_AC4808DF144D55C6 , REFERENCE_AC4808DF144D55C6 , RUST_C2A59E1A125808C0 , REFERENCE_C2A59E1A125808C0 , RUST_C375321A1308A077 , REFERENCE_C375321A1308A077 , RUST_C5008751002C5FCF , REFERENCE_C5008751002C5FCF , RUST_C961AA7CA0B3F73D , REFERENCE_C961AA7CA0B3F73D , RUST_CC8393115F149CC4 , REFERENCE_CC8393115F149CC4 , RUST_DC8265B9790A2501 , REFERENCE_DC8265B9790A2501 , RUST_DCEF0156EB281836 , REFERENCE_DCEF0156EB281836 , RUST_DD95916EF445F4CE , REFERENCE_DD95916EF445F4CE , RUST_ED4DC38B7DCF759E , REFERENCE_ED4DC38B7DCF759E , RUST_FCED44CE771BE167 , REFERENCE_FCED44CE771BE167 , RUST_064F84A4CF833F3A , REFERENCE_064F84A4CF833F3A , RUST_1342116CFD5AF420 , REFERENCE_1342116CFD5AF420 , RUST_2370F3404C080E14 , REFERENCE_2370F3404C080E14] , } , } ,);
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
