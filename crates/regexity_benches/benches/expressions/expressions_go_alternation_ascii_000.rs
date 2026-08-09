//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_alternation_ascii_000";
regexity::regex!(
    Native0,
    "(\\$\\{?([a-zA-Z_][a-zA-Z0-9_]*|[1-9])}?)",
    dialect = Go
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(\\$\\{?([a-zA-Z_][a-zA-Z0-9_]*|[1-9])}?)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(no address found for host|could not resolve host|connection refused|connection reset by peer|could not connect to any address found for host|timeout awaiting response headers|i/o timeout)",
    dialect = Go
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(no address found for host|could not resolve host|connection refused|connection reset by peer|could not connect to any address found for host|timeout awaiting response headers|i/o timeout)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(https*|ftp)://[0-9A-Za-z.-]+/([A-Za-z]+)/v?([0-9A-Za-z_.-]+)/",
    dialect = Go
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "(https*|ftp)://[0-9A-Za-z.-]+/([A-Za-z]+)/v?([0-9A-Za-z_.-]+)/",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(nonce-|nonce=\")[A-Za-z0-9+/=_-]+", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(nonce-|nonce=\")[A-Za-z0-9+/=_-]+", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(length|capacity) [0-9]+", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(length|capacity) [0-9]+", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(start|end|range|step)\\(\\)", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(start|end|range|step)\\(\\)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "-?(?:half|single|double)", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "-?(?:half|single|double)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "bytes ([0-9]+)-([0-9]+)/([0-9]+|\\\\*)",
    dialect = Go
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "bytes ([0-9]+)-([0-9]+)/([0-9]+|\\\\*)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "log\\.Printf\\(\"(SetPending|DeletePending|AddImportedRef|AddHeldKey)",
    dialect = Go
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "log\\.Printf\\(\"(SetPending|DeletePending|AddImportedRef|AddHeldKey)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "dbConn\\.(Exec|InsertGame|Query|QueryRow)\\(",
    dialect = Go
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "dbConn\\.(Exec|InsertGame|Query|QueryRow)\\(",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "\\[GNUPG:] (GOODSIG|BADSIG|EXPSIG|EXPKEYSIG|REVKEYSIG|ERRSIG) ([0-9A-F]+) ",
    dialect = Go
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "\\[GNUPG:] (GOODSIG|BADSIG|EXPSIG|EXPKEYSIG|REVKEYSIG|ERRSIG) ([0-9A-F]+) ",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "-----BEGIN [A-Z0-9 ]*(?:PRIVATE KEY|CERTIFICATE)-----",
    dialect = Go
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "-----BEGIN [A-Z0-9 ]*(?:PRIVATE KEY|CERTIFICATE)-----",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\.Must(?:Put|Delete)\\(", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\.Must(?:Put|Delete)\\(", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "([+-][0-9]+)|(-?/[1-9][0-9]*)", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "([+-][0-9]+)|(-?/[1-9][0-9]*)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "(,?[_ ]+(?:or|and)[_ ]+)|(,[ ]*)", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "(,?[_ ]+(?:or|and)[_ ]+)|(,[ ]*)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "VPCOMPRESS[BWDQ]|VCOMPRESSP[SD]|VPEXPAND[BWDQ]|VEXPANDP[SD]",
    dialect = Go
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "VPCOMPRESS[BWDQ]|VCOMPRESSP[SD]|VPEXPAND[BWDQ]|VEXPANDP[SD]",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "\\$\\$\\$[A-Za-z_][A-Za-z0-9_]*|\\$\\$\\$|\\$[A-Za-z_][A-Za-z0-9_]*",
    dialect = Go
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "\\$\\$\\$[A-Za-z_][A-Za-z0-9_]*|\\$\\$\\$|\\$[A-Za-z_][A-Za-z0-9_]*",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "&#x[0-9a-fA-F]*;|\\\\u[0-9a-fA-F]{4}|\\\\U[0-9a-fA-F]{8}|\\\\x[0-9a-fA-F]{2}|\\\\[0-7]{3}|\\\\[abtnvfr]",
    dialect = Go
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "&#x[0-9a-fA-F]*;|\\\\u[0-9a-fA-F]{4}|\\\\U[0-9a-fA-F]{8}|\\\\x[0-9a-fA-F]{2}|\\\\[0-7]{3}|\\\\[abtnvfr]",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "VPCMP(EQ|GT|U)?[BWDQ]|VCMPP[SD]", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "VPCMP(EQ|GT|U)?[BWDQ]|VCMPP[SD]", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "[a-zA-Z]+|[0-9]+", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "[a-zA-Z]+|[0-9]+", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "[0-9a-zA-Z]+|\\%|\\+|\\-", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "[0-9a-zA-Z]+|\\%|\\+|\\-", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "\\x1bPtmux;\\x1b\\x1b|\\x1b(_G|P[0-9;]*q)|\\x1b]1337;",
    dialect = Go
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "\\x1bPtmux;\\x1b\\x1b|\\x1b(_G|P[0-9;]*q)|\\x1b]1337;",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "(?s)not found:|could not determine executable",
    dialect = Go
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "(?s)not found:|could not determine executable",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "active|pending", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "active|pending", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "Invalid zone plan for action|failed to make http request",
    dialect = Go
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "Invalid zone plan for action|failed to make http request",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "ln -s|<\\(", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "ln -s|<\\(", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "docs|examples", dialect = Go);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "docs|examples", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, ">\\(|<\\(", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, ">\\(|<\\(", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "disabled|pending-disabled", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "disabled|pending-disabled", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "Executable doesn't exist|could not determine executable to run|\\[cloudprober-internal-error\\]",
    dialect = Go
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "Executable doesn't exist|could not determine executable to run|\\[cloudprober-internal-error\\]",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "&&|\\|\\||;|\\|", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "&&|\\|\\||;|\\|", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
static ENTRIES: [support::Entry; 31usize] = [
    support::Entry {
        local: 0usize,
        index: 2582usize,
        id: "ab95ee54bd7421b4",
        pattern: "(\\$\\{?([a-zA-Z_][a-zA-Z0-9_]*|[1-9])}?)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/traefik/traefik/blob/f2d0794417e4d06343e6e7c4722143f5b34bee45/pkg/middlewares/ingressnginx/interpolation.go",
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
        index: 3157usize,
        id: "3c157161fefb22e8",
        pattern: "(no address found for host|could not resolve host|connection refused|connection reset by peer|could not connect to any address found for host|timeout awaiting response headers|i/o timeout)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/projectdiscovery/nuclei/blob/84b464e6bdc2e9e964d4be19b1a603b2483f79fb/pkg/protocols/common/hosterrorscache/hosterrorscache.go",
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
        index: 3075usize,
        id: "1af6f777ec4e2b83",
        pattern: "(https*|ftp)://[0-9A-Za-z.-]+/([A-Za-z]+)/v?([0-9A-Za-z_.-]+)/",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/fanal/analyzer/repo/apk/apk.go",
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
        index: 16078usize,
        id: "2eccabe921e69e1a",
        pattern: "(nonce-|nonce=\")[A-Za-z0-9+/=_-]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/uppertoe/pstonn/blob/9884a7612206b30bd8306e5f101f8147166c7ea1/internal/server/golden_test.go#L343",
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
        index: 3120usize,
        id: "95ac1f1d296f66f9",
        pattern: "(length|capacity) [0-9]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/cmd/infra/stcrashreceiver/sentry.go",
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
        index: 3191usize,
        id: "f1583c5c4a9e7a6f",
        pattern: "(start|end|range|step)\\(\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/prometheus/prometheus/blob/439e705d3585fe6cdb0186ce1fb46130c08c5a1b/promql/promqltest/test.go",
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
        index: 15737usize,
        id: "b045b5361e5423b9",
        pattern: "-?(?:half|single|double)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golang/go/blob/603439a1c6f2d37c7f02e246342847056ed04c21/src/simd/archsimd/_gen/simdgen/arm64/instruction.go#L20",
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
        index: 13126usize,
        id: "db50b366dfd87bee",
        pattern: "bytes ([0-9]+)-([0-9]+)/([0-9]+|\\\\*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/minio/minio/blob/7aac2a2c5b7c882e68c1ce017d8256be2feea27f/cmd/bucket-replication-utils.go",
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
        index: 16074usize,
        id: "ed7c4c2721c347cf",
        pattern: "log\\.Printf\\(\"(SetPending|DeletePending|AddImportedRef|AddHeldKey)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/RomanSpies/BankingSync/blob/9e45ae362fd549ad6f29564ce434725cf706ce8a/sync_test.go#L4036",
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
        index: 16382usize,
        id: "29b4bb7992d53470",
        pattern: "dbConn\\.(Exec|InsertGame|Query|QueryRow)\\(",
        engine: "Go regexp (RE2)",
        url: "https://github.com/LeGeRyChEeSe/vrhub-server/blob/abc5e368deea981da049c1e322aaef3d300a4bbc/internal/api/setup_test.go#L1778",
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
        index: 7386usize,
        id: "f56784a1a23a8e6f",
        pattern: "\\[GNUPG:] (GOODSIG|BADSIG|EXPSIG|EXPKEYSIG|REVKEYSIG|ERRSIG) ([0-9A-F]+) ",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/util/git/client.go",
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
        index: 16141usize,
        id: "791be50834a9f807",
        pattern: "-----BEGIN [A-Z0-9 ]*(?:PRIVATE KEY|CERTIFICATE)-----",
        engine: "Go regexp (RE2)",
        url: "https://github.com/issacnitin/RealDiff/blob/64b7bc2946ce61536f6b7baf9d938c7baf632013/src/RealDiff.Go/internal/runtime/canonical/canonical.go#L40",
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
        index: 15986usize,
        id: "811bdb274d416632",
        pattern: "\\.Must(?:Put|Delete)\\(",
        engine: "Go regexp (RE2)",
        url: "https://github.com/e6qu/bleephub/blob/ce6308b198fd0b38c7bbf728487b2946fc611ca6/internal/server/reliability_architecture_contract_test.go#L12",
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
        index: 2294usize,
        id: "2e26f1f7d57a3118",
        pattern: "([+-][0-9]+)|(-?/[1-9][0-9]*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/junegunn/fzf/blob/f7ae439ff5b2f8298716d39783a546db793b0625/src/terminal.go",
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
        index: 613usize,
        id: "2371a65b07d3ebbe",
        pattern: "(,?[_ ]+(?:or|and)[_ ]+)|(,[ ]*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/licensing/normalize.go",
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
        index: 15707usize,
        id: "ad004249a2357ff7",
        pattern: "VPCOMPRESS[BWDQ]|VCOMPRESSP[SD]|VPEXPAND[BWDQ]|VEXPANDP[SD]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golang/go/blob/603439a1c6f2d37c7f02e246342847056ed04c21/src/simd/archsimd/_gen/simdgen/xed.go#L241",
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
        index: 16553usize,
        id: "aaf0f8fc09720fd5",
        pattern: "\\$\\$\\$[A-Za-z_][A-Za-z0-9_]*|\\$\\$\\$|\\$[A-Za-z_][A-Za-z0-9_]*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/modu-ai/moai-adk/blob/48239c7dc7428c8751a04f6321887c2d36123884/internal/hook/security/prefilter.go#L360",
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
        index: 16349usize,
        id: "fbdee78cdb4ff215",
        pattern: "&#x[0-9a-fA-F]*;|\\\\u[0-9a-fA-F]{4}|\\\\U[0-9a-fA-F]{8}|\\\\x[0-9a-fA-F]{2}|\\\\[0-7]{3}|\\\\[abtnvfr]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Snehal1112/task-manage/blob/78954172951733ff92b0ec643a112273924456bc/pkg/mod/golang.org/x/text@v0.14.0/unicode/cldr/base.go#L94",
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
        index: 15708usize,
        id: "aba1fa40571b1404",
        pattern: "VPCMP(EQ|GT|U)?[BWDQ]|VCMPP[SD]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golang/go/blob/603439a1c6f2d37c7f02e246342847056ed04c21/src/simd/archsimd/_gen/simdgen/xed.go#L242",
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
        index: 6173usize,
        id: "bf7592e45893108f",
        pattern: "[a-zA-Z]+|[0-9]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/indexer/code/bleve/code_token.go",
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
        index: 5516usize,
        id: "aba0d3a0f7950faf",
        pattern: "[0-9a-zA-Z]+|\\%|\\+|\\-",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/turbostat/turbostat.go",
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
        index: 8410usize,
        id: "f6acecd9b27be682",
        pattern: "\\x1bPtmux;\\x1b\\x1b|\\x1b(_G|P[0-9;]*q)|\\x1b]1337;",
        engine: "Go regexp (RE2)",
        url: "https://github.com/junegunn/fzf/blob/f7ae439ff5b2f8298716d39783a546db793b0625/src/terminal.go",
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
        index: 1744usize,
        id: "207119c4e9a03ce0",
        pattern: "(?s)not found:|could not determine executable",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/common/hexec/exec.go",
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
        index: 15960usize,
        id: "41d122553d4167e0",
        pattern: "active|pending",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cloudflare/terraform-provider-cloudflare/blob/4f360d592a7d968c684a9b212c26808534b7c0d3/internal/services/zone_dnssec/resource_test.go#L58",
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
        index: 15962usize,
        id: "41fad77c412c1e41",
        pattern: "Invalid zone plan for action|failed to make http request",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cloudflare/terraform-provider-cloudflare/blob/4f360d592a7d968c684a9b212c26808534b7c0d3/internal/services/zone_dnssec/resource_test.go#L267",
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
        index: 16716usize,
        id: "774345350a4c9385",
        pattern: "ln -s|<\\(",
        engine: "Go regexp (RE2)",
        url: "https://github.com/naamfung/dsc/blob/25faa18b9d2cdfb022d286cbcbb64d736a192f55/libs/sh/interp/interp_test.go#L4439",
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
        index: 13220usize,
        id: "86d13ce5bc39d075",
        pattern: "docs|examples",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/codegen/methods.go",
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
        index: 16717usize,
        id: "d64dc37ddb1ecfc1",
        pattern: ">\\(|<\\(",
        engine: "Go regexp (RE2)",
        url: "https://github.com/naamfung/dsc/blob/25faa18b9d2cdfb022d286cbcbb64d736a192f55/libs/sh/interp/interp_test.go#L4442",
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
        index: 15961usize,
        id: "eff0f99589dd4515",
        pattern: "disabled|pending-disabled",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cloudflare/terraform-provider-cloudflare/blob/4f360d592a7d968c684a9b212c26808534b7c0d3/internal/services/zone_dnssec/resource_test.go#L147",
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
        index: 16200usize,
        id: "00cabb9a2b4f58f7",
        pattern: "Executable doesn't exist|could not determine executable to run|\\[cloudprober-internal-error\\]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cloudprober/cloudprober/blob/577f676921eaef53bfe1b42f2d7b5198eb312d1a/probes/browser/browser.go#L67",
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
        index: 16560usize,
        id: "d73ade82118a18ca",
        pattern: "&&|\\|\\||;|\\|",
        engine: "Go regexp (RE2)",
        url: "https://github.com/vshulcz/deja-vu/blob/78f6d639e6caf4d722a77806cd5cff13b535dc5b/internal/sources/claude_decode.go#L522",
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
];
mod measurements {
    use super::*;
    fn setup_rust_ab95ee54bd7421b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AB95EE54BD7421B4,
        GROUP_NAME,
        "count_rust_a_za_z_a_ab95ee54bd7421b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ab95ee54bd7421b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ab95ee54bd7421b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ab95ee54bd7421b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ab95ee54bd7421b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ab95ee54bd7421b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ab95ee54bd7421b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ab95ee54bd7421b4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ab95ee54bd7421b4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ab95ee54bd7421b4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ab95ee54bd7421b4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ab95ee54bd7421b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ab95ee54bd7421b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ab95ee54bd7421b4)]
    fn rust_ab95ee54bd7421b4(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ab95ee54bd7421b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ab95ee54bd7421b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AB95EE54BD7421B4,
        GROUP_NAME,
        "count_rust_a_za_z_a_ab95ee54bd7421b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ab95ee54bd7421b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ab95ee54bd7421b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ab95ee54bd7421b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ab95ee54bd7421b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ab95ee54bd7421b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ab95ee54bd7421b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ab95ee54bd7421b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ab95ee54bd7421b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ab95ee54bd7421b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ab95ee54bd7421b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ab95ee54bd7421b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ab95ee54bd7421b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ab95ee54bd7421b4)]
    fn reference_ab95ee54bd7421b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ab95ee54bd7421b4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3c157161fefb22e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3C157161FEFB22E8,
        GROUP_NAME,
        "count_rust_no_address_found_for_3c157161fefb22e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3c157161fefb22e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3c157161fefb22e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3c157161fefb22e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3c157161fefb22e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3c157161fefb22e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3c157161fefb22e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3c157161fefb22e8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3c157161fefb22e8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3c157161fefb22e8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3c157161fefb22e8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3c157161fefb22e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3c157161fefb22e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3c157161fefb22e8)]
    fn rust_3c157161fefb22e8(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3c157161fefb22e8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3c157161fefb22e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3C157161FEFB22E8,
        GROUP_NAME,
        "count_rust_no_address_found_for_3c157161fefb22e8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3c157161fefb22e8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3c157161fefb22e8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3c157161fefb22e8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3c157161fefb22e8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3c157161fefb22e8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3c157161fefb22e8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3c157161fefb22e8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3c157161fefb22e8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3c157161fefb22e8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3c157161fefb22e8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3c157161fefb22e8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3c157161fefb22e8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3c157161fefb22e8)]
    fn reference_3c157161fefb22e8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3c157161fefb22e8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1af6f777ec4e2b83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1AF6F777EC4E2B83,
        GROUP_NAME,
        "count_rust_https_ftp_0_9a_1af6f777ec4e2b83"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1af6f777ec4e2b83)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1af6f777ec4e2b83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1af6f777ec4e2b83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1af6f777ec4e2b83)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1af6f777ec4e2b83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1af6f777ec4e2b83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1af6f777ec4e2b83)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1af6f777ec4e2b83)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1af6f777ec4e2b83)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1af6f777ec4e2b83)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1af6f777ec4e2b83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1af6f777ec4e2b83)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1af6f777ec4e2b83)]
    fn rust_1af6f777ec4e2b83(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1af6f777ec4e2b83"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1af6f777ec4e2b83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1AF6F777EC4E2B83,
        GROUP_NAME,
        "count_rust_https_ftp_0_9a_1af6f777ec4e2b83"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1af6f777ec4e2b83)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1af6f777ec4e2b83)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1af6f777ec4e2b83)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1af6f777ec4e2b83)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1af6f777ec4e2b83)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1af6f777ec4e2b83)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1af6f777ec4e2b83)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1af6f777ec4e2b83)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1af6f777ec4e2b83)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1af6f777ec4e2b83)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1af6f777ec4e2b83)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1af6f777ec4e2b83)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1af6f777ec4e2b83)]
    fn reference_1af6f777ec4e2b83(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1af6f777ec4e2b83"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2eccabe921e69e1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2ECCABE921E69E1A,
        GROUP_NAME,
        "count_rust_nonce_nonce_a_za_2eccabe921e69e1a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2eccabe921e69e1a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2eccabe921e69e1a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2eccabe921e69e1a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2eccabe921e69e1a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2eccabe921e69e1a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2eccabe921e69e1a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2eccabe921e69e1a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2eccabe921e69e1a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2eccabe921e69e1a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2eccabe921e69e1a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2eccabe921e69e1a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2eccabe921e69e1a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2eccabe921e69e1a)]
    fn rust_2eccabe921e69e1a(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2eccabe921e69e1a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2eccabe921e69e1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2ECCABE921E69E1A,
        GROUP_NAME,
        "count_rust_nonce_nonce_a_za_2eccabe921e69e1a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2eccabe921e69e1a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2eccabe921e69e1a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2eccabe921e69e1a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2eccabe921e69e1a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2eccabe921e69e1a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2eccabe921e69e1a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2eccabe921e69e1a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2eccabe921e69e1a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2eccabe921e69e1a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2eccabe921e69e1a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2eccabe921e69e1a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2eccabe921e69e1a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2eccabe921e69e1a)]
    fn reference_2eccabe921e69e1a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2eccabe921e69e1a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_95ac1f1d296f66f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_95AC1F1D296F66F9,
        GROUP_NAME,
        "count_rust_length_capacity_0_9_95ac1f1d296f66f9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_95ac1f1d296f66f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_95ac1f1d296f66f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_95ac1f1d296f66f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_95ac1f1d296f66f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_95ac1f1d296f66f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_95ac1f1d296f66f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_95ac1f1d296f66f9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_95ac1f1d296f66f9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_95ac1f1d296f66f9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_95ac1f1d296f66f9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_95ac1f1d296f66f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_95ac1f1d296f66f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_95ac1f1d296f66f9)]
    fn rust_95ac1f1d296f66f9(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_95ac1f1d296f66f9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_95ac1f1d296f66f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_95AC1F1D296F66F9,
        GROUP_NAME,
        "count_rust_length_capacity_0_9_95ac1f1d296f66f9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_95ac1f1d296f66f9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_95ac1f1d296f66f9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_95ac1f1d296f66f9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_95ac1f1d296f66f9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_95ac1f1d296f66f9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_95ac1f1d296f66f9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_95ac1f1d296f66f9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_95ac1f1d296f66f9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_95ac1f1d296f66f9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_95ac1f1d296f66f9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_95ac1f1d296f66f9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_95ac1f1d296f66f9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_95ac1f1d296f66f9)]
    fn reference_95ac1f1d296f66f9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_95ac1f1d296f66f9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f1583c5c4a9e7a6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F1583C5C4A9E7A6F,
        GROUP_NAME,
        "count_rust_start_end_range_step_f1583c5c4a9e7a6f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f1583c5c4a9e7a6f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f1583c5c4a9e7a6f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f1583c5c4a9e7a6f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f1583c5c4a9e7a6f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f1583c5c4a9e7a6f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f1583c5c4a9e7a6f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f1583c5c4a9e7a6f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f1583c5c4a9e7a6f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f1583c5c4a9e7a6f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f1583c5c4a9e7a6f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f1583c5c4a9e7a6f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f1583c5c4a9e7a6f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f1583c5c4a9e7a6f)]
    fn rust_f1583c5c4a9e7a6f(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f1583c5c4a9e7a6f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f1583c5c4a9e7a6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F1583C5C4A9E7A6F,
        GROUP_NAME,
        "count_rust_start_end_range_step_f1583c5c4a9e7a6f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f1583c5c4a9e7a6f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f1583c5c4a9e7a6f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f1583c5c4a9e7a6f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f1583c5c4a9e7a6f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f1583c5c4a9e7a6f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f1583c5c4a9e7a6f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f1583c5c4a9e7a6f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f1583c5c4a9e7a6f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f1583c5c4a9e7a6f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f1583c5c4a9e7a6f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f1583c5c4a9e7a6f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f1583c5c4a9e7a6f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f1583c5c4a9e7a6f)]
    fn reference_f1583c5c4a9e7a6f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f1583c5c4a9e7a6f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b045b5361e5423b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B045B5361E5423B9,
        GROUP_NAME,
        "count_rust_half_single_double_b045b5361e5423b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b045b5361e5423b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b045b5361e5423b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b045b5361e5423b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b045b5361e5423b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b045b5361e5423b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b045b5361e5423b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b045b5361e5423b9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b045b5361e5423b9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b045b5361e5423b9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b045b5361e5423b9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b045b5361e5423b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b045b5361e5423b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b045b5361e5423b9)]
    fn rust_b045b5361e5423b9(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b045b5361e5423b9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b045b5361e5423b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B045B5361E5423B9,
        GROUP_NAME,
        "count_rust_half_single_double_b045b5361e5423b9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b045b5361e5423b9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b045b5361e5423b9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b045b5361e5423b9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b045b5361e5423b9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b045b5361e5423b9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b045b5361e5423b9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b045b5361e5423b9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b045b5361e5423b9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b045b5361e5423b9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b045b5361e5423b9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b045b5361e5423b9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b045b5361e5423b9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b045b5361e5423b9)]
    fn reference_b045b5361e5423b9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b045b5361e5423b9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_db50b366dfd87bee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DB50B366DFD87BEE,
        GROUP_NAME,
        "count_rust_bytes_0_9_0_db50b366dfd87bee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_db50b366dfd87bee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_db50b366dfd87bee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_db50b366dfd87bee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_db50b366dfd87bee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_db50b366dfd87bee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_db50b366dfd87bee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_db50b366dfd87bee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_db50b366dfd87bee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_db50b366dfd87bee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_db50b366dfd87bee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_db50b366dfd87bee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_db50b366dfd87bee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_db50b366dfd87bee)]
    fn rust_db50b366dfd87bee(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_db50b366dfd87bee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_db50b366dfd87bee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DB50B366DFD87BEE,
        GROUP_NAME,
        "count_rust_bytes_0_9_0_db50b366dfd87bee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_db50b366dfd87bee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_db50b366dfd87bee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_db50b366dfd87bee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_db50b366dfd87bee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_db50b366dfd87bee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_db50b366dfd87bee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_db50b366dfd87bee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_db50b366dfd87bee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_db50b366dfd87bee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_db50b366dfd87bee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_db50b366dfd87bee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_db50b366dfd87bee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_db50b366dfd87bee)]
    fn reference_db50b366dfd87bee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_db50b366dfd87bee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ed7c4c2721c347cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ED7C4C2721C347CF,
        GROUP_NAME,
        "count_rust_log_printf_setpending_delete_ed7c4c2721c347cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ed7c4c2721c347cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ed7c4c2721c347cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ed7c4c2721c347cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ed7c4c2721c347cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ed7c4c2721c347cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ed7c4c2721c347cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ed7c4c2721c347cf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ed7c4c2721c347cf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ed7c4c2721c347cf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ed7c4c2721c347cf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ed7c4c2721c347cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ed7c4c2721c347cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ed7c4c2721c347cf)]
    fn rust_ed7c4c2721c347cf(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ed7c4c2721c347cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ed7c4c2721c347cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ED7C4C2721C347CF,
        GROUP_NAME,
        "count_rust_log_printf_setpending_delete_ed7c4c2721c347cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ed7c4c2721c347cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ed7c4c2721c347cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ed7c4c2721c347cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ed7c4c2721c347cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ed7c4c2721c347cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ed7c4c2721c347cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ed7c4c2721c347cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ed7c4c2721c347cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ed7c4c2721c347cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ed7c4c2721c347cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ed7c4c2721c347cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ed7c4c2721c347cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ed7c4c2721c347cf)]
    fn reference_ed7c4c2721c347cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ed7c4c2721c347cf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29b4bb7992d53470(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_29B4BB7992D53470,
        GROUP_NAME,
        "count_rust_dbconn_exec_insertgame_query_29b4bb7992d53470"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_29b4bb7992d53470)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29b4bb7992d53470)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29b4bb7992d53470)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29b4bb7992d53470)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29b4bb7992d53470)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29b4bb7992d53470)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29b4bb7992d53470)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29b4bb7992d53470)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29b4bb7992d53470)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29b4bb7992d53470)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29b4bb7992d53470)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29b4bb7992d53470)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29b4bb7992d53470)]
    fn rust_29b4bb7992d53470(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29b4bb7992d53470"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29b4bb7992d53470(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29B4BB7992D53470,
        GROUP_NAME,
        "count_rust_dbconn_exec_insertgame_query_29b4bb7992d53470"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29b4bb7992d53470)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29b4bb7992d53470)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29b4bb7992d53470)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29b4bb7992d53470)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29b4bb7992d53470)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29b4bb7992d53470)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29b4bb7992d53470)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29b4bb7992d53470)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29b4bb7992d53470)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29b4bb7992d53470)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29b4bb7992d53470)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29b4bb7992d53470)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29b4bb7992d53470)]
    fn reference_29b4bb7992d53470(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29b4bb7992d53470"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f56784a1a23a8e6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F56784A1A23A8E6F,
        GROUP_NAME,
        "count_rust_gnupg_goodsig_badsig_expsig_f56784a1a23a8e6f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f56784a1a23a8e6f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f56784a1a23a8e6f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f56784a1a23a8e6f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f56784a1a23a8e6f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f56784a1a23a8e6f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f56784a1a23a8e6f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f56784a1a23a8e6f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f56784a1a23a8e6f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f56784a1a23a8e6f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f56784a1a23a8e6f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f56784a1a23a8e6f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f56784a1a23a8e6f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f56784a1a23a8e6f)]
    fn rust_f56784a1a23a8e6f(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f56784a1a23a8e6f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f56784a1a23a8e6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F56784A1A23A8E6F,
        GROUP_NAME,
        "count_rust_gnupg_goodsig_badsig_expsig_f56784a1a23a8e6f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f56784a1a23a8e6f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f56784a1a23a8e6f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f56784a1a23a8e6f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f56784a1a23a8e6f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f56784a1a23a8e6f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f56784a1a23a8e6f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f56784a1a23a8e6f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f56784a1a23a8e6f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f56784a1a23a8e6f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f56784a1a23a8e6f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f56784a1a23a8e6f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f56784a1a23a8e6f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f56784a1a23a8e6f)]
    fn reference_f56784a1a23a8e6f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f56784a1a23a8e6f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_791be50834a9f807(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_791BE50834A9F807,
        GROUP_NAME,
        "count_rust_begin_a_z0_9_791be50834a9f807"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_791be50834a9f807)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_791be50834a9f807)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_791be50834a9f807)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_791be50834a9f807)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_791be50834a9f807)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_791be50834a9f807)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_791be50834a9f807)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_791be50834a9f807)]
    #[bench::space_run(args = (8usize), setup = setup_rust_791be50834a9f807)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_791be50834a9f807)]
    #[bench::alternating(args = (10usize), setup = setup_rust_791be50834a9f807)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_791be50834a9f807)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_791be50834a9f807)]
    fn rust_791be50834a9f807(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_791be50834a9f807"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_791be50834a9f807(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_791BE50834A9F807,
        GROUP_NAME,
        "count_rust_begin_a_z0_9_791be50834a9f807"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_791be50834a9f807)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_791be50834a9f807)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_791be50834a9f807)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_791be50834a9f807)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_791be50834a9f807)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_791be50834a9f807)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_791be50834a9f807)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_791be50834a9f807)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_791be50834a9f807)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_791be50834a9f807)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_791be50834a9f807)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_791be50834a9f807)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_791be50834a9f807)]
    fn reference_791be50834a9f807(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_791be50834a9f807"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_811bdb274d416632(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_811BDB274D416632,
        GROUP_NAME,
        "count_rust_must_put_delete_811bdb274d416632"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_811bdb274d416632)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_811bdb274d416632)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_811bdb274d416632)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_811bdb274d416632)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_811bdb274d416632)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_811bdb274d416632)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_811bdb274d416632)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_811bdb274d416632)]
    #[bench::space_run(args = (8usize), setup = setup_rust_811bdb274d416632)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_811bdb274d416632)]
    #[bench::alternating(args = (10usize), setup = setup_rust_811bdb274d416632)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_811bdb274d416632)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_811bdb274d416632)]
    fn rust_811bdb274d416632(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_811bdb274d416632"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_811bdb274d416632(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_811BDB274D416632,
        GROUP_NAME,
        "count_rust_must_put_delete_811bdb274d416632"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_811bdb274d416632)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_811bdb274d416632)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_811bdb274d416632)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_811bdb274d416632)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_811bdb274d416632)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_811bdb274d416632)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_811bdb274d416632)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_811bdb274d416632)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_811bdb274d416632)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_811bdb274d416632)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_811bdb274d416632)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_811bdb274d416632)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_811bdb274d416632)]
    fn reference_811bdb274d416632(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_811bdb274d416632"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2e26f1f7d57a3118(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2E26F1F7D57A3118,
        GROUP_NAME,
        "count_rust_0_9_1_9_2e26f1f7d57a3118"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2e26f1f7d57a3118)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2e26f1f7d57a3118)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2e26f1f7d57a3118)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2e26f1f7d57a3118)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2e26f1f7d57a3118)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2e26f1f7d57a3118)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2e26f1f7d57a3118)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2e26f1f7d57a3118)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2e26f1f7d57a3118)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2e26f1f7d57a3118)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2e26f1f7d57a3118)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2e26f1f7d57a3118)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2e26f1f7d57a3118)]
    fn rust_2e26f1f7d57a3118(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2e26f1f7d57a3118"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2e26f1f7d57a3118(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2E26F1F7D57A3118,
        GROUP_NAME,
        "count_rust_0_9_1_9_2e26f1f7d57a3118"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2e26f1f7d57a3118)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2e26f1f7d57a3118)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2e26f1f7d57a3118)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2e26f1f7d57a3118)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2e26f1f7d57a3118)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2e26f1f7d57a3118)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2e26f1f7d57a3118)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2e26f1f7d57a3118)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2e26f1f7d57a3118)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2e26f1f7d57a3118)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2e26f1f7d57a3118)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2e26f1f7d57a3118)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2e26f1f7d57a3118)]
    fn reference_2e26f1f7d57a3118(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2e26f1f7d57a3118"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2371a65b07d3ebbe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2371A65B07D3EBBE,
        GROUP_NAME,
        "count_rust_or_and_2371a65b07d3ebbe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2371a65b07d3ebbe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2371a65b07d3ebbe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2371a65b07d3ebbe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2371a65b07d3ebbe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2371a65b07d3ebbe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2371a65b07d3ebbe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2371a65b07d3ebbe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2371a65b07d3ebbe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2371a65b07d3ebbe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2371a65b07d3ebbe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2371a65b07d3ebbe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2371a65b07d3ebbe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2371a65b07d3ebbe)]
    fn rust_2371a65b07d3ebbe(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2371a65b07d3ebbe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2371a65b07d3ebbe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2371A65B07D3EBBE,
        GROUP_NAME,
        "count_rust_or_and_2371a65b07d3ebbe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2371a65b07d3ebbe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2371a65b07d3ebbe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2371a65b07d3ebbe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2371a65b07d3ebbe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2371a65b07d3ebbe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2371a65b07d3ebbe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2371a65b07d3ebbe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2371a65b07d3ebbe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2371a65b07d3ebbe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2371a65b07d3ebbe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2371a65b07d3ebbe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2371a65b07d3ebbe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2371a65b07d3ebbe)]
    fn reference_2371a65b07d3ebbe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2371a65b07d3ebbe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ad004249a2357ff7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AD004249A2357FF7,
        GROUP_NAME,
        "count_rust_vpcompress_bwdq_vcompressp_s_ad004249a2357ff7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ad004249a2357ff7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad004249a2357ff7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad004249a2357ff7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad004249a2357ff7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad004249a2357ff7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad004249a2357ff7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad004249a2357ff7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad004249a2357ff7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad004249a2357ff7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad004249a2357ff7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad004249a2357ff7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad004249a2357ff7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad004249a2357ff7)]
    fn rust_ad004249a2357ff7(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad004249a2357ff7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad004249a2357ff7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD004249A2357FF7,
        GROUP_NAME,
        "count_rust_vpcompress_bwdq_vcompressp_s_ad004249a2357ff7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad004249a2357ff7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad004249a2357ff7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad004249a2357ff7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad004249a2357ff7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad004249a2357ff7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad004249a2357ff7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad004249a2357ff7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad004249a2357ff7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad004249a2357ff7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad004249a2357ff7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad004249a2357ff7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad004249a2357ff7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad004249a2357ff7)]
    fn reference_ad004249a2357ff7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad004249a2357ff7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aaf0f8fc09720fd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AAF0F8FC09720FD5,
        GROUP_NAME,
        "count_rust_a_za_z_a_aaf0f8fc09720fd5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aaf0f8fc09720fd5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aaf0f8fc09720fd5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aaf0f8fc09720fd5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aaf0f8fc09720fd5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aaf0f8fc09720fd5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aaf0f8fc09720fd5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aaf0f8fc09720fd5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aaf0f8fc09720fd5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aaf0f8fc09720fd5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aaf0f8fc09720fd5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aaf0f8fc09720fd5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aaf0f8fc09720fd5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aaf0f8fc09720fd5)]
    fn rust_aaf0f8fc09720fd5(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aaf0f8fc09720fd5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aaf0f8fc09720fd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AAF0F8FC09720FD5,
        GROUP_NAME,
        "count_rust_a_za_z_a_aaf0f8fc09720fd5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aaf0f8fc09720fd5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aaf0f8fc09720fd5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aaf0f8fc09720fd5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aaf0f8fc09720fd5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aaf0f8fc09720fd5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aaf0f8fc09720fd5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aaf0f8fc09720fd5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aaf0f8fc09720fd5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aaf0f8fc09720fd5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aaf0f8fc09720fd5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aaf0f8fc09720fd5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aaf0f8fc09720fd5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aaf0f8fc09720fd5)]
    fn reference_aaf0f8fc09720fd5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aaf0f8fc09720fd5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fbdee78cdb4ff215(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FBDEE78CDB4FF215,
        GROUP_NAME,
        "count_rust_x_0_9a_fa_fbdee78cdb4ff215"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fbdee78cdb4ff215)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fbdee78cdb4ff215)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fbdee78cdb4ff215)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fbdee78cdb4ff215)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fbdee78cdb4ff215)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fbdee78cdb4ff215)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fbdee78cdb4ff215)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fbdee78cdb4ff215)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fbdee78cdb4ff215)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fbdee78cdb4ff215)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fbdee78cdb4ff215)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fbdee78cdb4ff215)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fbdee78cdb4ff215)]
    fn rust_fbdee78cdb4ff215(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fbdee78cdb4ff215"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fbdee78cdb4ff215(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FBDEE78CDB4FF215,
        GROUP_NAME,
        "count_rust_x_0_9a_fa_fbdee78cdb4ff215"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fbdee78cdb4ff215)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fbdee78cdb4ff215)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fbdee78cdb4ff215)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fbdee78cdb4ff215)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fbdee78cdb4ff215)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fbdee78cdb4ff215)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fbdee78cdb4ff215)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fbdee78cdb4ff215)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fbdee78cdb4ff215)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fbdee78cdb4ff215)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fbdee78cdb4ff215)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fbdee78cdb4ff215)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fbdee78cdb4ff215)]
    fn reference_fbdee78cdb4ff215(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fbdee78cdb4ff215"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aba1fa40571b1404(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ABA1FA40571B1404,
        GROUP_NAME,
        "count_rust_vpcmp_eq_gt_u_aba1fa40571b1404"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aba1fa40571b1404)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aba1fa40571b1404)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aba1fa40571b1404)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aba1fa40571b1404)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aba1fa40571b1404)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aba1fa40571b1404)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aba1fa40571b1404)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aba1fa40571b1404)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aba1fa40571b1404)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aba1fa40571b1404)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aba1fa40571b1404)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aba1fa40571b1404)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aba1fa40571b1404)]
    fn rust_aba1fa40571b1404(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aba1fa40571b1404"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aba1fa40571b1404(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ABA1FA40571B1404,
        GROUP_NAME,
        "count_rust_vpcmp_eq_gt_u_aba1fa40571b1404"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aba1fa40571b1404)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aba1fa40571b1404)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aba1fa40571b1404)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aba1fa40571b1404)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aba1fa40571b1404)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aba1fa40571b1404)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aba1fa40571b1404)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aba1fa40571b1404)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aba1fa40571b1404)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aba1fa40571b1404)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aba1fa40571b1404)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aba1fa40571b1404)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aba1fa40571b1404)]
    fn reference_aba1fa40571b1404(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aba1fa40571b1404"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bf7592e45893108f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BF7592E45893108F,
        GROUP_NAME,
        "count_rust_a_za_z_0_bf7592e45893108f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bf7592e45893108f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bf7592e45893108f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bf7592e45893108f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bf7592e45893108f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bf7592e45893108f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bf7592e45893108f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bf7592e45893108f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bf7592e45893108f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bf7592e45893108f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bf7592e45893108f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bf7592e45893108f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bf7592e45893108f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bf7592e45893108f)]
    fn rust_bf7592e45893108f(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bf7592e45893108f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bf7592e45893108f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BF7592E45893108F,
        GROUP_NAME,
        "count_rust_a_za_z_0_bf7592e45893108f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bf7592e45893108f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bf7592e45893108f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bf7592e45893108f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bf7592e45893108f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bf7592e45893108f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bf7592e45893108f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bf7592e45893108f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bf7592e45893108f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bf7592e45893108f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bf7592e45893108f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bf7592e45893108f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bf7592e45893108f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bf7592e45893108f)]
    fn reference_bf7592e45893108f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bf7592e45893108f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aba0d3a0f7950faf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ABA0D3A0F7950FAF,
        GROUP_NAME,
        "count_rust_0_9a_za_z_aba0d3a0f7950faf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aba0d3a0f7950faf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aba0d3a0f7950faf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aba0d3a0f7950faf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aba0d3a0f7950faf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aba0d3a0f7950faf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aba0d3a0f7950faf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aba0d3a0f7950faf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aba0d3a0f7950faf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aba0d3a0f7950faf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aba0d3a0f7950faf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aba0d3a0f7950faf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aba0d3a0f7950faf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aba0d3a0f7950faf)]
    fn rust_aba0d3a0f7950faf(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aba0d3a0f7950faf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aba0d3a0f7950faf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ABA0D3A0F7950FAF,
        GROUP_NAME,
        "count_rust_0_9a_za_z_aba0d3a0f7950faf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aba0d3a0f7950faf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aba0d3a0f7950faf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aba0d3a0f7950faf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aba0d3a0f7950faf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aba0d3a0f7950faf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aba0d3a0f7950faf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aba0d3a0f7950faf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aba0d3a0f7950faf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aba0d3a0f7950faf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aba0d3a0f7950faf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aba0d3a0f7950faf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aba0d3a0f7950faf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aba0d3a0f7950faf)]
    fn reference_aba0d3a0f7950faf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aba0d3a0f7950faf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f6acecd9b27be682(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F6ACECD9B27BE682,
        GROUP_NAME,
        "count_rust_x1bptmux_x1b_x1b_x1b_f6acecd9b27be682"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f6acecd9b27be682)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f6acecd9b27be682)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f6acecd9b27be682)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f6acecd9b27be682)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f6acecd9b27be682)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f6acecd9b27be682)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f6acecd9b27be682)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f6acecd9b27be682)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f6acecd9b27be682)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f6acecd9b27be682)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f6acecd9b27be682)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f6acecd9b27be682)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f6acecd9b27be682)]
    fn rust_f6acecd9b27be682(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f6acecd9b27be682"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f6acecd9b27be682(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F6ACECD9B27BE682,
        GROUP_NAME,
        "count_rust_x1bptmux_x1b_x1b_x1b_f6acecd9b27be682"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f6acecd9b27be682)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f6acecd9b27be682)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f6acecd9b27be682)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f6acecd9b27be682)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f6acecd9b27be682)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f6acecd9b27be682)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f6acecd9b27be682)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f6acecd9b27be682)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f6acecd9b27be682)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f6acecd9b27be682)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f6acecd9b27be682)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f6acecd9b27be682)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f6acecd9b27be682)]
    fn reference_f6acecd9b27be682(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f6acecd9b27be682"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_207119c4e9a03ce0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_207119C4E9A03CE0,
        GROUP_NAME,
        "count_rust_s_not_found_could_207119c4e9a03ce0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_207119c4e9a03ce0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_207119c4e9a03ce0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_207119c4e9a03ce0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_207119c4e9a03ce0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_207119c4e9a03ce0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_207119c4e9a03ce0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_207119c4e9a03ce0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_207119c4e9a03ce0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_207119c4e9a03ce0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_207119c4e9a03ce0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_207119c4e9a03ce0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_207119c4e9a03ce0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_207119c4e9a03ce0)]
    fn rust_207119c4e9a03ce0(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_207119c4e9a03ce0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_207119c4e9a03ce0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_207119C4E9A03CE0,
        GROUP_NAME,
        "count_rust_s_not_found_could_207119c4e9a03ce0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_207119c4e9a03ce0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_207119c4e9a03ce0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_207119c4e9a03ce0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_207119c4e9a03ce0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_207119c4e9a03ce0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_207119c4e9a03ce0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_207119c4e9a03ce0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_207119c4e9a03ce0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_207119c4e9a03ce0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_207119c4e9a03ce0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_207119c4e9a03ce0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_207119c4e9a03ce0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_207119c4e9a03ce0)]
    fn reference_207119c4e9a03ce0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_207119c4e9a03ce0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_41d122553d4167e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_41D122553D4167E0,
        GROUP_NAME,
        "count_rust_active_pending_41d122553d4167e0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_41d122553d4167e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_41d122553d4167e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_41d122553d4167e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_41d122553d4167e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_41d122553d4167e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_41d122553d4167e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_41d122553d4167e0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_41d122553d4167e0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_41d122553d4167e0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_41d122553d4167e0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_41d122553d4167e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_41d122553d4167e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_41d122553d4167e0)]
    fn rust_41d122553d4167e0(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_41d122553d4167e0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41d122553d4167e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41D122553D4167E0,
        GROUP_NAME,
        "count_rust_active_pending_41d122553d4167e0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41d122553d4167e0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41d122553d4167e0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41d122553d4167e0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41d122553d4167e0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41d122553d4167e0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41d122553d4167e0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41d122553d4167e0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41d122553d4167e0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41d122553d4167e0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41d122553d4167e0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41d122553d4167e0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41d122553d4167e0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41d122553d4167e0)]
    fn reference_41d122553d4167e0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41d122553d4167e0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_41fad77c412c1e41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_41FAD77C412C1E41,
        GROUP_NAME,
        "count_rust_invalid_zone_plan_for_41fad77c412c1e41"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_41fad77c412c1e41)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_41fad77c412c1e41)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_41fad77c412c1e41)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_41fad77c412c1e41)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_41fad77c412c1e41)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_41fad77c412c1e41)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_41fad77c412c1e41)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_41fad77c412c1e41)]
    #[bench::space_run(args = (8usize), setup = setup_rust_41fad77c412c1e41)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_41fad77c412c1e41)]
    #[bench::alternating(args = (10usize), setup = setup_rust_41fad77c412c1e41)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_41fad77c412c1e41)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_41fad77c412c1e41)]
    fn rust_41fad77c412c1e41(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_41fad77c412c1e41"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41fad77c412c1e41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41FAD77C412C1E41,
        GROUP_NAME,
        "count_rust_invalid_zone_plan_for_41fad77c412c1e41"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41fad77c412c1e41)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41fad77c412c1e41)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41fad77c412c1e41)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41fad77c412c1e41)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41fad77c412c1e41)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41fad77c412c1e41)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41fad77c412c1e41)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41fad77c412c1e41)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41fad77c412c1e41)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41fad77c412c1e41)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41fad77c412c1e41)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41fad77c412c1e41)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41fad77c412c1e41)]
    fn reference_41fad77c412c1e41(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41fad77c412c1e41"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_774345350a4c9385(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_774345350A4C9385, GROUP_NAME, "count_rust_ln_s_774345350a4c9385")]
    #[bench::empty(args = (0usize), setup = setup_rust_774345350a4c9385)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_774345350a4c9385)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_774345350a4c9385)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_774345350a4c9385)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_774345350a4c9385)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_774345350a4c9385)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_774345350a4c9385)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_774345350a4c9385)]
    #[bench::space_run(args = (8usize), setup = setup_rust_774345350a4c9385)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_774345350a4c9385)]
    #[bench::alternating(args = (10usize), setup = setup_rust_774345350a4c9385)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_774345350a4c9385)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_774345350a4c9385)]
    fn rust_774345350a4c9385(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_774345350a4c9385"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_774345350a4c9385(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_774345350A4C9385,
        GROUP_NAME,
        "count_rust_ln_s_774345350a4c9385"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_774345350a4c9385)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_774345350a4c9385)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_774345350a4c9385)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_774345350a4c9385)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_774345350a4c9385)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_774345350a4c9385)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_774345350a4c9385)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_774345350a4c9385)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_774345350a4c9385)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_774345350a4c9385)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_774345350a4c9385)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_774345350a4c9385)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_774345350a4c9385)]
    fn reference_774345350a4c9385(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_774345350a4c9385"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_86d13ce5bc39d075(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_86D13CE5BC39D075,
        GROUP_NAME,
        "count_rust_docs_examples_86d13ce5bc39d075"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_86d13ce5bc39d075)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_86d13ce5bc39d075)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_86d13ce5bc39d075)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_86d13ce5bc39d075)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_86d13ce5bc39d075)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_86d13ce5bc39d075)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_86d13ce5bc39d075)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_86d13ce5bc39d075)]
    #[bench::space_run(args = (8usize), setup = setup_rust_86d13ce5bc39d075)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_86d13ce5bc39d075)]
    #[bench::alternating(args = (10usize), setup = setup_rust_86d13ce5bc39d075)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_86d13ce5bc39d075)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_86d13ce5bc39d075)]
    fn rust_86d13ce5bc39d075(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_86d13ce5bc39d075"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_86d13ce5bc39d075(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_86D13CE5BC39D075,
        GROUP_NAME,
        "count_rust_docs_examples_86d13ce5bc39d075"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_86d13ce5bc39d075)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_86d13ce5bc39d075)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_86d13ce5bc39d075)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_86d13ce5bc39d075)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_86d13ce5bc39d075)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_86d13ce5bc39d075)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_86d13ce5bc39d075)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_86d13ce5bc39d075)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_86d13ce5bc39d075)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_86d13ce5bc39d075)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_86d13ce5bc39d075)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_86d13ce5bc39d075)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_86d13ce5bc39d075)]
    fn reference_86d13ce5bc39d075(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_86d13ce5bc39d075"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d64dc37ddb1ecfc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D64DC37DDB1ECFC1,
        GROUP_NAME,
        "count_rust_pattern_d64dc37ddb1ecfc1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d64dc37ddb1ecfc1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d64dc37ddb1ecfc1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d64dc37ddb1ecfc1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d64dc37ddb1ecfc1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d64dc37ddb1ecfc1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d64dc37ddb1ecfc1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d64dc37ddb1ecfc1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d64dc37ddb1ecfc1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d64dc37ddb1ecfc1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d64dc37ddb1ecfc1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d64dc37ddb1ecfc1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d64dc37ddb1ecfc1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d64dc37ddb1ecfc1)]
    fn rust_d64dc37ddb1ecfc1(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d64dc37ddb1ecfc1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d64dc37ddb1ecfc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D64DC37DDB1ECFC1,
        GROUP_NAME,
        "count_rust_pattern_d64dc37ddb1ecfc1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d64dc37ddb1ecfc1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d64dc37ddb1ecfc1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d64dc37ddb1ecfc1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d64dc37ddb1ecfc1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d64dc37ddb1ecfc1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d64dc37ddb1ecfc1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d64dc37ddb1ecfc1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d64dc37ddb1ecfc1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d64dc37ddb1ecfc1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d64dc37ddb1ecfc1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d64dc37ddb1ecfc1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d64dc37ddb1ecfc1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d64dc37ddb1ecfc1)]
    fn reference_d64dc37ddb1ecfc1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d64dc37ddb1ecfc1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eff0f99589dd4515(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EFF0F99589DD4515,
        GROUP_NAME,
        "count_rust_disabled_pending_disabled_eff0f99589dd4515"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eff0f99589dd4515)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eff0f99589dd4515)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eff0f99589dd4515)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eff0f99589dd4515)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eff0f99589dd4515)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eff0f99589dd4515)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eff0f99589dd4515)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eff0f99589dd4515)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eff0f99589dd4515)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eff0f99589dd4515)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eff0f99589dd4515)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eff0f99589dd4515)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eff0f99589dd4515)]
    fn rust_eff0f99589dd4515(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eff0f99589dd4515"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eff0f99589dd4515(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EFF0F99589DD4515,
        GROUP_NAME,
        "count_rust_disabled_pending_disabled_eff0f99589dd4515"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eff0f99589dd4515)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eff0f99589dd4515)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eff0f99589dd4515)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eff0f99589dd4515)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eff0f99589dd4515)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eff0f99589dd4515)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eff0f99589dd4515)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eff0f99589dd4515)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eff0f99589dd4515)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eff0f99589dd4515)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eff0f99589dd4515)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eff0f99589dd4515)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eff0f99589dd4515)]
    fn reference_eff0f99589dd4515(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eff0f99589dd4515"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_00cabb9a2b4f58f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_00CABB9A2B4F58F7,
        GROUP_NAME,
        "count_rust_executable_doesn_t_exist_00cabb9a2b4f58f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_00cabb9a2b4f58f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_00cabb9a2b4f58f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_00cabb9a2b4f58f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_00cabb9a2b4f58f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_00cabb9a2b4f58f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_00cabb9a2b4f58f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_00cabb9a2b4f58f7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_00cabb9a2b4f58f7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_00cabb9a2b4f58f7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_00cabb9a2b4f58f7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_00cabb9a2b4f58f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_00cabb9a2b4f58f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_00cabb9a2b4f58f7)]
    fn rust_00cabb9a2b4f58f7(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_00cabb9a2b4f58f7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_00cabb9a2b4f58f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_00CABB9A2B4F58F7,
        GROUP_NAME,
        "count_rust_executable_doesn_t_exist_00cabb9a2b4f58f7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_00cabb9a2b4f58f7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_00cabb9a2b4f58f7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_00cabb9a2b4f58f7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_00cabb9a2b4f58f7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_00cabb9a2b4f58f7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_00cabb9a2b4f58f7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_00cabb9a2b4f58f7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_00cabb9a2b4f58f7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_00cabb9a2b4f58f7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_00cabb9a2b4f58f7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_00cabb9a2b4f58f7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_00cabb9a2b4f58f7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_00cabb9a2b4f58f7)]
    fn reference_00cabb9a2b4f58f7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_00cabb9a2b4f58f7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d73ade82118a18ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D73ADE82118A18CA,
        GROUP_NAME,
        "count_rust_pattern_d73ade82118a18ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d73ade82118a18ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d73ade82118a18ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d73ade82118a18ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d73ade82118a18ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d73ade82118a18ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d73ade82118a18ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d73ade82118a18ca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d73ade82118a18ca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d73ade82118a18ca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d73ade82118a18ca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d73ade82118a18ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d73ade82118a18ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d73ade82118a18ca)]
    fn rust_d73ade82118a18ca(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d73ade82118a18ca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d73ade82118a18ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D73ADE82118A18CA,
        GROUP_NAME,
        "count_rust_pattern_d73ade82118a18ca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d73ade82118a18ca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d73ade82118a18ca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d73ade82118a18ca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d73ade82118a18ca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d73ade82118a18ca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d73ade82118a18ca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d73ade82118a18ca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d73ade82118a18ca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d73ade82118a18ca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d73ade82118a18ca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d73ade82118a18ca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d73ade82118a18ca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d73ade82118a18ca)]
    fn reference_d73ade82118a18ca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d73ade82118a18ca"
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
                criterion::BenchmarkId::new(RUST_AB95EE54BD7421B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ab95ee54bd7421b4(regime);
                    bencher.iter(|| rust_ab95ee54bd7421b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AB95EE54BD7421B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ab95ee54bd7421b4(regime);
                    bencher.iter(|| reference_ab95ee54bd7421b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3C157161FEFB22E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3c157161fefb22e8(regime);
                    bencher.iter(|| rust_3c157161fefb22e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3C157161FEFB22E8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3c157161fefb22e8(regime);
                    bencher.iter(|| reference_3c157161fefb22e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1AF6F777EC4E2B83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1af6f777ec4e2b83(regime);
                    bencher.iter(|| rust_1af6f777ec4e2b83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1AF6F777EC4E2B83.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1af6f777ec4e2b83(regime);
                    bencher.iter(|| reference_1af6f777ec4e2b83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2ECCABE921E69E1A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2eccabe921e69e1a(regime);
                    bencher.iter(|| rust_2eccabe921e69e1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2ECCABE921E69E1A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2eccabe921e69e1a(regime);
                    bencher.iter(|| reference_2eccabe921e69e1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_95AC1F1D296F66F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_95ac1f1d296f66f9(regime);
                    bencher.iter(|| rust_95ac1f1d296f66f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_95AC1F1D296F66F9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_95ac1f1d296f66f9(regime);
                    bencher.iter(|| reference_95ac1f1d296f66f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F1583C5C4A9E7A6F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f1583c5c4a9e7a6f(regime);
                    bencher.iter(|| rust_f1583c5c4a9e7a6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F1583C5C4A9E7A6F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f1583c5c4a9e7a6f(regime);
                    bencher.iter(|| reference_f1583c5c4a9e7a6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B045B5361E5423B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b045b5361e5423b9(regime);
                    bencher.iter(|| rust_b045b5361e5423b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B045B5361E5423B9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b045b5361e5423b9(regime);
                    bencher.iter(|| reference_b045b5361e5423b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DB50B366DFD87BEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_db50b366dfd87bee(regime);
                    bencher.iter(|| rust_db50b366dfd87bee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DB50B366DFD87BEE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_db50b366dfd87bee(regime);
                    bencher.iter(|| reference_db50b366dfd87bee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ED7C4C2721C347CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ed7c4c2721c347cf(regime);
                    bencher.iter(|| rust_ed7c4c2721c347cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ED7C4C2721C347CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ed7c4c2721c347cf(regime);
                    bencher.iter(|| reference_ed7c4c2721c347cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29B4BB7992D53470.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29b4bb7992d53470(regime);
                    bencher.iter(|| rust_29b4bb7992d53470(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29B4BB7992D53470.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29b4bb7992d53470(regime);
                    bencher.iter(|| reference_29b4bb7992d53470(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F56784A1A23A8E6F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f56784a1a23a8e6f(regime);
                    bencher.iter(|| rust_f56784a1a23a8e6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F56784A1A23A8E6F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f56784a1a23a8e6f(regime);
                    bencher.iter(|| reference_f56784a1a23a8e6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_791BE50834A9F807.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_791be50834a9f807(regime);
                    bencher.iter(|| rust_791be50834a9f807(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_791BE50834A9F807.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_791be50834a9f807(regime);
                    bencher.iter(|| reference_791be50834a9f807(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_811BDB274D416632.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_811bdb274d416632(regime);
                    bencher.iter(|| rust_811bdb274d416632(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_811BDB274D416632.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_811bdb274d416632(regime);
                    bencher.iter(|| reference_811bdb274d416632(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2E26F1F7D57A3118.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2e26f1f7d57a3118(regime);
                    bencher.iter(|| rust_2e26f1f7d57a3118(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2E26F1F7D57A3118.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2e26f1f7d57a3118(regime);
                    bencher.iter(|| reference_2e26f1f7d57a3118(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2371A65B07D3EBBE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2371a65b07d3ebbe(regime);
                    bencher.iter(|| rust_2371a65b07d3ebbe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2371A65B07D3EBBE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2371a65b07d3ebbe(regime);
                    bencher.iter(|| reference_2371a65b07d3ebbe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AD004249A2357FF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad004249a2357ff7(regime);
                    bencher.iter(|| rust_ad004249a2357ff7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD004249A2357FF7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad004249a2357ff7(regime);
                    bencher.iter(|| reference_ad004249a2357ff7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AAF0F8FC09720FD5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aaf0f8fc09720fd5(regime);
                    bencher.iter(|| rust_aaf0f8fc09720fd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AAF0F8FC09720FD5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aaf0f8fc09720fd5(regime);
                    bencher.iter(|| reference_aaf0f8fc09720fd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FBDEE78CDB4FF215.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fbdee78cdb4ff215(regime);
                    bencher.iter(|| rust_fbdee78cdb4ff215(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FBDEE78CDB4FF215.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fbdee78cdb4ff215(regime);
                    bencher.iter(|| reference_fbdee78cdb4ff215(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ABA1FA40571B1404.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aba1fa40571b1404(regime);
                    bencher.iter(|| rust_aba1fa40571b1404(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ABA1FA40571B1404.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aba1fa40571b1404(regime);
                    bencher.iter(|| reference_aba1fa40571b1404(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BF7592E45893108F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bf7592e45893108f(regime);
                    bencher.iter(|| rust_bf7592e45893108f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BF7592E45893108F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bf7592e45893108f(regime);
                    bencher.iter(|| reference_bf7592e45893108f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ABA0D3A0F7950FAF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aba0d3a0f7950faf(regime);
                    bencher.iter(|| rust_aba0d3a0f7950faf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ABA0D3A0F7950FAF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aba0d3a0f7950faf(regime);
                    bencher.iter(|| reference_aba0d3a0f7950faf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F6ACECD9B27BE682.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f6acecd9b27be682(regime);
                    bencher.iter(|| rust_f6acecd9b27be682(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F6ACECD9B27BE682.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f6acecd9b27be682(regime);
                    bencher.iter(|| reference_f6acecd9b27be682(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_207119C4E9A03CE0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_207119c4e9a03ce0(regime);
                    bencher.iter(|| rust_207119c4e9a03ce0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_207119C4E9A03CE0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_207119c4e9a03ce0(regime);
                    bencher.iter(|| reference_207119c4e9a03ce0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_41D122553D4167E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_41d122553d4167e0(regime);
                    bencher.iter(|| rust_41d122553d4167e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41D122553D4167E0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41d122553d4167e0(regime);
                    bencher.iter(|| reference_41d122553d4167e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_41FAD77C412C1E41.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_41fad77c412c1e41(regime);
                    bencher.iter(|| rust_41fad77c412c1e41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41FAD77C412C1E41.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41fad77c412c1e41(regime);
                    bencher.iter(|| reference_41fad77c412c1e41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_774345350A4C9385.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_774345350a4c9385(regime);
                    bencher.iter(|| rust_774345350a4c9385(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_774345350A4C9385.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_774345350a4c9385(regime);
                    bencher.iter(|| reference_774345350a4c9385(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_86D13CE5BC39D075.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_86d13ce5bc39d075(regime);
                    bencher.iter(|| rust_86d13ce5bc39d075(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_86D13CE5BC39D075.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_86d13ce5bc39d075(regime);
                    bencher.iter(|| reference_86d13ce5bc39d075(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D64DC37DDB1ECFC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d64dc37ddb1ecfc1(regime);
                    bencher.iter(|| rust_d64dc37ddb1ecfc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D64DC37DDB1ECFC1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d64dc37ddb1ecfc1(regime);
                    bencher.iter(|| reference_d64dc37ddb1ecfc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EFF0F99589DD4515.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eff0f99589dd4515(regime);
                    bencher.iter(|| rust_eff0f99589dd4515(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EFF0F99589DD4515.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eff0f99589dd4515(regime);
                    bencher.iter(|| reference_eff0f99589dd4515(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_00CABB9A2B4F58F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_00cabb9a2b4f58f7(regime);
                    bencher.iter(|| rust_00cabb9a2b4f58f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_00CABB9A2B4F58F7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_00cabb9a2b4f58f7(regime);
                    bencher.iter(|| reference_00cabb9a2b4f58f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D73ADE82118A18CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d73ade82118a18ca(regime);
                    bencher.iter(|| rust_d73ade82118a18ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D73ADE82118A18CA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d73ade82118a18ca(regime);
                    bencher.iter(|| reference_d73ade82118a18ca(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_AB95EE54BD7421B4 , REFERENCE_AB95EE54BD7421B4 , RUST_3C157161FEFB22E8 , REFERENCE_3C157161FEFB22E8 , RUST_1AF6F777EC4E2B83 , REFERENCE_1AF6F777EC4E2B83 , RUST_2ECCABE921E69E1A , REFERENCE_2ECCABE921E69E1A , RUST_95AC1F1D296F66F9 , REFERENCE_95AC1F1D296F66F9 , RUST_F1583C5C4A9E7A6F , REFERENCE_F1583C5C4A9E7A6F , RUST_B045B5361E5423B9 , REFERENCE_B045B5361E5423B9 , RUST_DB50B366DFD87BEE , REFERENCE_DB50B366DFD87BEE , RUST_ED7C4C2721C347CF , REFERENCE_ED7C4C2721C347CF , RUST_29B4BB7992D53470 , REFERENCE_29B4BB7992D53470 , RUST_F56784A1A23A8E6F , REFERENCE_F56784A1A23A8E6F , RUST_791BE50834A9F807 , REFERENCE_791BE50834A9F807 , RUST_811BDB274D416632 , REFERENCE_811BDB274D416632 , RUST_2E26F1F7D57A3118 , REFERENCE_2E26F1F7D57A3118 , RUST_2371A65B07D3EBBE , REFERENCE_2371A65B07D3EBBE , RUST_AD004249A2357FF7 , REFERENCE_AD004249A2357FF7 , RUST_AAF0F8FC09720FD5 , REFERENCE_AAF0F8FC09720FD5 , RUST_FBDEE78CDB4FF215 , REFERENCE_FBDEE78CDB4FF215 , RUST_ABA1FA40571B1404 , REFERENCE_ABA1FA40571B1404 , RUST_BF7592E45893108F , REFERENCE_BF7592E45893108F , RUST_ABA0D3A0F7950FAF , REFERENCE_ABA0D3A0F7950FAF , RUST_F6ACECD9B27BE682 , REFERENCE_F6ACECD9B27BE682 , RUST_207119C4E9A03CE0 , REFERENCE_207119C4E9A03CE0 , RUST_41D122553D4167E0 , REFERENCE_41D122553D4167E0 , RUST_41FAD77C412C1E41 , REFERENCE_41FAD77C412C1E41 , RUST_774345350A4C9385 , REFERENCE_774345350A4C9385 , RUST_86D13CE5BC39D075 , REFERENCE_86D13CE5BC39D075 , RUST_D64DC37DDB1ECFC1 , REFERENCE_D64DC37DDB1ECFC1 , RUST_EFF0F99589DD4515 , REFERENCE_EFF0F99589DD4515 , RUST_00CABB9A2B4F58F7 , REFERENCE_00CABB9A2B4F58F7 , RUST_D73ADE82118A18CA , REFERENCE_D73ADE82118A18CA] , } , } ,);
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
