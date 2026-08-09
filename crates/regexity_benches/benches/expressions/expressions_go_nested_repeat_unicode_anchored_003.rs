//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_nested_repeat_unicode_anchored_003";
regexity::regex!(
    Native0,
    "^v\\d+\\.\\d+\\.\\d+(-[a-z]+[\\d\\.]+)?$",
    dialect = Go
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^v\\d+\\.\\d+\\.\\d+(-[a-z]+[\\d\\.]+)?$",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^Telegraf v\\d+\\.\\d+\\.\\d+(?:\\s+<!-- .* -->\\s*)?$",
    dialect = Go
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^Telegraf v\\d+\\.\\d+\\.\\d+(?:\\s+<!-- .* -->\\s*)?$",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^service:_nomad-.+-sidecar-proxy(:[\\d]+)?$",
    dialect = Go
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^service:_nomad-.+-sidecar-proxy(:[\\d]+)?$",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^//\\s*(nolint)(:\\s*[\\w-]+\\s*(?:,\\s*[\\w-]+\\s*)*)?\\b",
    dialect = Go
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^//\\s*(nolint)(:\\s*[\\w-]+\\s*(?:,\\s*[\\w-]+\\s*)*)?\\b",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^//\\s*(Copyright|This file is part of).*?\\n(?://.*?\\n)*\\n*",
    dialect = Go
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^//\\s*(Copyright|This file is part of).*?\\n(?://.*?\\n)*\\n*",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^//\\s*nolint(?::(\\s*[\\w-]+\\s*(?:,\\s*[\\w-]+\\s*)*))?\\s*(//.*)?\\s*\\n?$",
    dialect = Go
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^//\\s*nolint(?::(\\s*[\\w-]+\\s*(?:,\\s*[\\w-]+\\s*)*))?\\s*(//.*)?\\s*\\n?$",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^TestCore([A-Z].*)?$", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^TestCore([A-Z].*)?$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^<(https?://[^/]+)?([^>]+)>", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^<(https?://[^/]+)?([^>]+)>", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^<(/)?([^ ]+?)(?:(\\s*/)| .*?)?>", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^<(/)?([^ ]+?)(?:(\\s*/)| .*?)?>", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^\\/\\/sys(nb)?\\t(\\w+)\\(([^()]*)\\)\\s*(?:\\(([^()]+)\\))?\\s*(?:=\\s*(?:(\\w*)\\.)?(\\w*))?$",
    dialect = Go
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^\\/\\/sys(nb)?\\t(\\w+)\\(([^()]*)\\)\\s*(?:\\(([^()]+)\\))?\\s*(?:=\\s*(?:(\\w*)\\.)?(\\w*))?$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^\\/\\/sys(nb)? (\\w+)\\(([^()]*)\\)\\s*(?:\\(([^()]+)\\))?\\s*(?:=\\s*(?:(\\w*)\\.)?(\\w*))?$",
    dialect = Go
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^\\/\\/sys(nb)? (\\w+)\\(([^()]*)\\)\\s*(?:\\(([^()]+)\\))?\\s*(?:=\\s*(?:(\\w*)\\.)?(\\w*))?$",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "\\APackage(?:@swift-(\\d+(?:\\.\\d+)?(?:\\.\\d+)?))?\\.swift\\z",
    dialect = Go
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "\\APackage(?:@swift-(\\d+(?:\\.\\d+)?(?:\\.\\d+)?))?\\.swift\\z",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^eval(?:_(fail|warn|ordered|info))?\\s+instant\\s+(?:at\\s+(.+?))?\\s+(.+)$",
    dialect = Go
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^eval(?:_(fail|warn|ordered|info))?\\s+instant\\s+(?:at\\s+(.+?))?\\s+(.+)$",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^/sys/raw(?:/.+)?$", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^/sys/raw(?:/.+)?$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^/sys/leases/lookup(?:/.+)?$", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^/sys/leases/lookup(?:/.+)?$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^s\\d(-s\\d)??(:c\\d{1,4}(\\.c\\d{1,4})?(,c\\d{1,4}(\\.c\\d{1,4})?)*)?$",
    dialect = Go
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "^s\\d(-s\\d)??(:c\\d{1,4}(\\.c\\d{1,4})?(,c\\d{1,4}(\\.c\\d{1,4})?)*)?$",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "(?im)^([\\s\\S]+?)(?:\\s+collate\\s+([\\w]+))?(?:\\s+(asc|desc))?$",
    dialect = Go
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "(?im)^([\\s\\S]+?)(?:\\s+collate\\s+([\\w]+))?(?:\\s+(asc|desc))?$",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "(?mi)^(note|tip|info|warning|danger|bug|success|example)( \"[^\"]+\")*:\\s*(.+)$",
    dialect = Go
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "(?mi)^(note|tip|info|warning|danger|bug|success|example)( \"[^\"]+\")*:\\s*(.+)$",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "(?m)^(.*\n)*Members:\n", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "(?m)^(.*\n)*Members:\n", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "(?im)^\\s*(?:›\\s*)?\\d+\\.\\s+switch to gpt-[^\\s]*mini\\b",
    dialect = Go
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "(?im)^\\s*(?:›\\s*)?\\d+\\.\\s+switch to gpt-[^\\s]*mini\\b",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "(?m)^\\s*import\\s+(?:static\\s+)?([\\w.\\*]+)",
    dialect = Go
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "(?m)^\\s*import\\s+(?:static\\s+)?([\\w.\\*]+)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "(?m)^\\s*(?:\\t+at\\s.*|goroutine\\s+\\d+.*|\\.\\.\\.[/\\w.\\-]+\\.go:\\d+(?:\\s+.*)?)$",
    dialect = Go
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "(?m)^\\s*(?:\\t+at\\s.*|goroutine\\s+\\d+.*|\\.\\.\\.[/\\w.\\-]+\\.go:\\d+(?:\\s+.*)?)$",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "(?m)^sbx version:\\s*v?(\\d+)\\.(\\d+)\\.(\\d+)(-[0-9A-Za-z.-]+)?(?:\\+[0-9A-Za-z.-]+)?(?:\\s|$)",
    dialect = Go
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "(?m)^sbx version:\\s*v?(\\d+)\\.(\\d+)\\.(\\d+)(-[0-9A-Za-z.-]+)?(?:\\+[0-9A-Za-z.-]+)?(?:\\s|$)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "(?m)^---\\r?\\n(\\s*\\r?\\n)?", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "(?m)^---\\r?\\n(\\s*\\r?\\n)?", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "(?m)^(?: {4}|\\t).*(?:\\n(?: {4}|\\t).*)*",
    dialect = Go
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "(?m)^(?: {4}|\\t).*(?:\\n(?: {4}|\\t).*)*",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "(?i)\\b((\\d+(?:\\.\\d+)?(?:GB|MB)))\\b",
    dialect = Go
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "(?i)\\b((\\d+(?:\\.\\d+)?(?:GB|MB)))\\b",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "(?i)\\b((MP3|DD5\\.?1|Dual[\\- ]Audio|LiNE|DTS|AAC[.-]LC|AAC(?:\\.?2\\.0)?|AC3(?:\\.5\\.1)?))\\b",
    dialect = Go
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "(?i)\\b((MP3|DD5\\.?1|Dual[\\- ]Audio|LiNE|DTS|AAC[.-]LC|AAC(?:\\.?2\\.0)?|AC3(?:\\.5\\.1)?))\\b",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "(?i)\\b(((?:PPV\\.)?[HP]DTV|(?:HD)?CAM|B[DR]Rip|(?:HD-?)?TS|(?:PPV )?WEB-?DL(?: DVDRip)?|HDRip|DVDRip|DVDRIP|CamRip|W[EB]BRip|BluRay|DvDScr|telesync))\\b",
    dialect = Go
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "(?i)\\b(((?:PPV\\.)?[HP]DTV|(?:HD)?CAM|B[DR]Rip|(?:HD-?)?TS|(?:PPV )?WEB-?DL(?: DVDRip)?|HDRip|DVDRip|DVDRIP|CamRip|W[EB]BRip|BluRay|DvDScr|telesync))\\b",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "(?i)\\b(EXTENDED(:?.CUT)?)\\b", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "(?i)\\b(EXTENDED(:?.CUT)?)\\b", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "\\b([-\\w.!#$%&'*+/=?^{|}~]*@[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?(?:\\.[a-zA-Z0-9]{2,}(?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?)+)\\b",
    dialect = Go
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "\\b([-\\w.!#$%&'*+/=?^{|}~]*@[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?(?:\\.[a-zA-Z0-9]{2,}(?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?)+)\\b",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "(?i)\\b(api[_-]?key|access[_-]?token|refresh[_-]?token|id[_-]?token|authorization|secret|password|passwd|pwd|token)\\b\\s*[:=]\\s*(?:Bearer\\s+)?['\"]?[^'\"\\s,;]+['\"]?",
    dialect = Go
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "(?i)\\b(api[_-]?key|access[_-]?token|refresh[_-]?token|id[_-]?token|authorization|secret|password|passwd|pwd|token)\\b\\s*[:=]\\s*(?:Bearer\\s+)?['\"]?[^'\"\\s,;]+['\"]?",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "\\b(19|20)\\d{2}\\d{2}\\d{2}(\\.\\d+)?\\b",
    dialect = Go
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "\\b(19|20)\\d{2}\\d{2}\\d{2}(\\.\\d+)?\\b",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 12932usize,
        id: "773ea4423aa96ab1",
        pattern: "^v\\d+\\.\\d+\\.\\d+(-[a-z]+[\\d\\.]+)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/lib/build/build.go",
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
        index: 10862usize,
        id: "bdb1576cd4e3a567",
        pattern: "^Telegraf v\\d+\\.\\d+\\.\\d+(?:\\s+<!-- .* -->\\s*)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/tools/readme_linter/rules.go",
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
        index: 12844usize,
        id: "9cf6a6c570638290",
        pattern: "^service:_nomad-.+-sidecar-proxy(:[\\d]+)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/command/agent/consul/service_client.go",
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
        index: 10443usize,
        id: "6ba1b501d2037589",
        pattern: "^//\\s*(nolint)(:\\s*[\\w-]+\\s*(?:,\\s*[\\w-]+\\s*)*)?\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golangci/golangci-lint/blob/f34e0bb6c3f4a48513018de81894f5bca1e186c1/pkg/golinters/nolintlint/internal/nolintlint.go",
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
        index: 10442usize,
        id: "5d61d450ddc2d704",
        pattern: "^//\\s*(Copyright|This file is part of).*?\\n(?://.*?\\n)*\\n*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ethereum/go-ethereum/blob/af7c0fd8ee09de71b1034dbe6d1112556b49b59f/build/update-license.go",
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
        index: 10444usize,
        id: "0c64c780c57f01a7",
        pattern: "^//\\s*nolint(?::(\\s*[\\w-]+\\s*(?:,\\s*[\\w-]+\\s*)*))?\\s*(//.*)?\\s*\\n?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golangci/golangci-lint/blob/f34e0bb6c3f4a48513018de81894f5bca1e186c1/pkg/golinters/nolintlint/internal/nolintlint.go",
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
        index: 10864usize,
        id: "8e7910402c582c88",
        pattern: "^TestCore([A-Z].*)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/tools/codechecker/pkg/gonotestcore/analyzer.go",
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
        index: 10575usize,
        id: "1ba5e60a6cc9f25f",
        pattern: "^<(https?://[^/]+)?([^>]+)>",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tailscale/tailscale/blob/af4b7b03633a5fe06e6fc274e27fc369007a0e66/drive/driveimpl/compositedav/rewriting.go",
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
        index: 10565usize,
        id: "c695b2f6aeccf80a",
        pattern: "^<(/)?([^ ]+?)(?:(\\s*/)| .*?)?>",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/tpl/strings/truncate.go",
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
        index: 16505usize,
        id: "c4308f1865f2594b",
        pattern: "^\\/\\/sys(nb)?\\t(\\w+)\\(([^()]*)\\)\\s*(?:\\(([^()]+)\\))?\\s*(?:=\\s*(?:(\\w*)\\.)?(\\w*))?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/bayars/goblog/blob/57bb97ef4ee7c9d68025a254bc06393ac1cee8f0/pkg/mod/golang.org/x/sys@v0.15.0/unix/mksyscall_solaris.go#L122",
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
        index: 16027usize,
        id: "f9340e2ebdfe95ef",
        pattern: "^\\/\\/sys(nb)? (\\w+)\\(([^()]*)\\)\\s*(?:\\(([^()]+)\\))?\\s*(?:=\\s*(?:(\\w*)\\.)?(\\w*))?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/wu1du2/iddb/blob/f4f18e365c639129756995e2db5ac73dde04c9e8/src/golang.org/x/sys/unix/mksyscall_solaris.go#L124",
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
        index: 7088usize,
        id: "77f3dad25b0f00b8",
        pattern: "\\APackage(?:@swift-(\\d+(?:\\.\\d+)?(?:\\.\\d+)?))?\\.swift\\z",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/packages/swift/metadata.go",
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
        index: 12497usize,
        id: "3118a13ce622d2d7",
        pattern: "^eval(?:_(fail|warn|ordered|info))?\\s+instant\\s+(?:at\\s+(.+?))?\\s+(.+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/prometheus/prometheus/blob/439e705d3585fe6cdb0186ce1fb46130c08c5a1b/promql/promqltest/test.go",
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
        index: 10484usize,
        id: "266a691804490e25",
        pattern: "^/sys/raw(?:/.+)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/api/sudo_paths.go",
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
        index: 10475usize,
        id: "394ba6ce37b8045d",
        pattern: "^/sys/leases/lookup(?:/.+)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/api/sudo_paths.go",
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
        index: 12837usize,
        id: "3485fd6ec22bd84e",
        pattern: "^s\\d(-s\\d)??(:c\\d{1,4}(\\.c\\d{1,4})?(,c\\d{1,4}(\\.c\\d{1,4})?)*)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/containerd/containerd/blob/f414a6fc0c49cf9ecc006e9e872eda9ca04bdd1e/internal/cri/server/helpers.go",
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
        index: 1619usize,
        id: "1882e3cbae83e430",
        pattern: "(?im)^([\\s\\S]+?)(?:\\s+collate\\s+([\\w]+))?(?:\\s+(asc|desc))?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pocketbase/pocketbase/blob/bc8ffed4e7265a70a6e8de76c0b0b48b945e19ef/tools/dbutils/index.go",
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
        index: 16446usize,
        id: "83f55f9dd057c4ba",
        pattern: "(?mi)^(note|tip|info|warning|danger|bug|success|example)( \"[^\"]+\")*:\\s*(.+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aiven/aiven-operator/blob/7aaa656c3f34dd2c7caa627a0ead1882cfcaaa5d/generators/docs/generator.go#L241",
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
        index: 1664usize,
        id: "c09097d75327b8f0",
        pattern: "(?m)^(.*\n)*Members:\n",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/pkg/proxy/ipvs/ipset/ipset.go",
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
        index: 16654usize,
        id: "be3991a363d92768",
        pattern: "(?im)^\\s*(?:›\\s*)?\\d+\\.\\s+switch to gpt-[^\\s]*mini\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/jim80net/flotilla/blob/0c7c0ae7cbff9ea0cc77092fa28f8356f2269b84/internal/surface/codex.go#L205",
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
        index: 16548usize,
        id: "a37ca5bcad1de3ae",
        pattern: "(?m)^\\s*import\\s+(?:static\\s+)?([\\w.\\*]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/zzet/gortex/blob/f9e3f442f49b3ebeca85869a45ba41e1abaa24a7/internal/parser/languages/groovy.go#L16",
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
        index: 16656usize,
        id: "bb275193ab0ce61f",
        pattern: "(?m)^\\s*(?:\\t+at\\s.*|goroutine\\s+\\d+.*|\\.\\.\\.[/\\w.\\-]+\\.go:\\d+(?:\\s+.*)?)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/TokenDanceLab/AgentHub/blob/4b3f236b66cd417b600beb032e0c278891849ce9/edge-server/internal/lifecycle/subagent_result_sanitize.go#L18",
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
        index: 16056usize,
        id: "ccb5bbb178c6a6ad",
        pattern: "(?m)^sbx version:\\s*v?(\\d+)\\.(\\d+)\\.(\\d+)(-[0-9A-Za-z.-]+)?(?:\\+[0-9A-Za-z.-]+)?(?:\\s|$)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/jamessawle/sbxflow/blob/4beb699b81612519011aee340257d02769ece1c7/internal/application/doctor/checks.go#L20",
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
        index: 1669usize,
        id: "5ef19bacc3622a58",
        pattern: "(?m)^---\\r?\\n(\\s*\\r?\\n)?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cli/cli/blob/cc831722b71c3fc1603e6473bd1d9da27c0605e5/pkg/githubtemplate/github_template.go",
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
        index: 1666usize,
        id: "791d6451834de0b6",
        pattern: "(?m)^(?: {4}|\\t).*(?:\\n(?: {4}|\\t).*)*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ory/kratos/blob/b86338da04a040247a07f46100a86dcfb3875909/oryx/clidoc/md_docs.go",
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
        index: 15909usize,
        id: "6a72abd6ec2f7b41",
        pattern: "(?i)\\b((\\d+(?:\\.\\d+)?(?:GB|MB)))\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Xe/x/blob/f93457850bd91d7c0a47d061363242c82f014758/web/parsetorrentname/patterns.go#L30",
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
        index: 15907usize,
        id: "e54607c1faea6901",
        pattern: "(?i)\\b((MP3|DD5\\.?1|Dual[\\- ]Audio|LiNE|DTS|AAC[.-]LC|AAC(?:\\.?2\\.0)?|AC3(?:\\.5\\.1)?))\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Xe/x/blob/f93457850bd91d7c0a47d061363242c82f014758/web/parsetorrentname/patterns.go#L28",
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
        index: 15905usize,
        id: "ed861549aab67c0f",
        pattern: "(?i)\\b(((?:PPV\\.)?[HP]DTV|(?:HD)?CAM|B[DR]Rip|(?:HD-?)?TS|(?:PPV )?WEB-?DL(?: DVDRip)?|HDRip|DVDRip|DVDRIP|CamRip|W[EB]BRip|BluRay|DvDScr|telesync))\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Xe/x/blob/f93457850bd91d7c0a47d061363242c82f014758/web/parsetorrentname/patterns.go#L26",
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
        index: 15915usize,
        id: "edbfbab440fa8417",
        pattern: "(?i)\\b(EXTENDED(:?.CUT)?)\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Xe/x/blob/f93457850bd91d7c0a47d061363242c82f014758/web/parsetorrentname/patterns.go#L38",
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
        index: 7648usize,
        id: "41c2a63f4c6d9ea1",
        pattern: "\\b([-\\w.!#$%&'*+/=?^{|}~]*@[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?(?:\\.[a-zA-Z0-9]{2,}(?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?)+)\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/markup/html.go",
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
        index: 16386usize,
        id: "84eb2cd712777cdc",
        pattern: "(?i)\\b(api[_-]?key|access[_-]?token|refresh[_-]?token|id[_-]?token|authorization|secret|password|passwd|pwd|token)\\b\\s*[:=]\\s*(?:Bearer\\s+)?['\"]?[^'\"\\s,;]+['\"]?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/esengine/DeepSeek-Reasonix/blob/eac151f2c04bfe4b6dbec86401652c4a74b61731/desktop/crash_app.go#L33",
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
        index: 16222usize,
        id: "89e1a93a450be073",
        pattern: "\\b(19|20)\\d{2}\\d{2}\\d{2}(\\.\\d+)?\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Tabatskyi/foss-seeder/blob/0becad1dd109a079ca8efdd2833ee2d6d7579a4f/src/internal/web/handlers.go#L302",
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
    fn setup_rust_773ea4423aa96ab1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_773EA4423AA96AB1,
        GROUP_NAME,
        "count_rust_v_d_d_d_773ea4423aa96ab1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_773ea4423aa96ab1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_773ea4423aa96ab1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_773ea4423aa96ab1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_773ea4423aa96ab1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_773ea4423aa96ab1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_773ea4423aa96ab1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_773ea4423aa96ab1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_773ea4423aa96ab1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_773ea4423aa96ab1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_773ea4423aa96ab1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_773ea4423aa96ab1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_773ea4423aa96ab1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_773ea4423aa96ab1)]
    fn rust_773ea4423aa96ab1(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_773ea4423aa96ab1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_773ea4423aa96ab1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_773EA4423AA96AB1,
        GROUP_NAME,
        "count_rust_v_d_d_d_773ea4423aa96ab1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_773ea4423aa96ab1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_773ea4423aa96ab1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_773ea4423aa96ab1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_773ea4423aa96ab1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_773ea4423aa96ab1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_773ea4423aa96ab1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_773ea4423aa96ab1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_773ea4423aa96ab1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_773ea4423aa96ab1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_773ea4423aa96ab1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_773ea4423aa96ab1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_773ea4423aa96ab1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_773ea4423aa96ab1)]
    fn reference_773ea4423aa96ab1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_773ea4423aa96ab1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bdb1576cd4e3a567(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BDB1576CD4E3A567,
        GROUP_NAME,
        "count_rust_telegraf_v_d_d_bdb1576cd4e3a567"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bdb1576cd4e3a567)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bdb1576cd4e3a567)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bdb1576cd4e3a567)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bdb1576cd4e3a567)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bdb1576cd4e3a567)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bdb1576cd4e3a567)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bdb1576cd4e3a567)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bdb1576cd4e3a567)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bdb1576cd4e3a567)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bdb1576cd4e3a567)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bdb1576cd4e3a567)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bdb1576cd4e3a567)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bdb1576cd4e3a567)]
    fn rust_bdb1576cd4e3a567(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bdb1576cd4e3a567"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bdb1576cd4e3a567(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BDB1576CD4E3A567,
        GROUP_NAME,
        "count_rust_telegraf_v_d_d_bdb1576cd4e3a567"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bdb1576cd4e3a567)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bdb1576cd4e3a567)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bdb1576cd4e3a567)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bdb1576cd4e3a567)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bdb1576cd4e3a567)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bdb1576cd4e3a567)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bdb1576cd4e3a567)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bdb1576cd4e3a567)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bdb1576cd4e3a567)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bdb1576cd4e3a567)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bdb1576cd4e3a567)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bdb1576cd4e3a567)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bdb1576cd4e3a567)]
    fn reference_bdb1576cd4e3a567(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bdb1576cd4e3a567"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9cf6a6c570638290(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9CF6A6C570638290,
        GROUP_NAME,
        "count_rust_service_nomad_sidecar_proxy_9cf6a6c570638290"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9cf6a6c570638290)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9cf6a6c570638290)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9cf6a6c570638290)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9cf6a6c570638290)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9cf6a6c570638290)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9cf6a6c570638290)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9cf6a6c570638290)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9cf6a6c570638290)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9cf6a6c570638290)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9cf6a6c570638290)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9cf6a6c570638290)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9cf6a6c570638290)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9cf6a6c570638290)]
    fn rust_9cf6a6c570638290(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9cf6a6c570638290"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9cf6a6c570638290(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9CF6A6C570638290,
        GROUP_NAME,
        "count_rust_service_nomad_sidecar_proxy_9cf6a6c570638290"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9cf6a6c570638290)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9cf6a6c570638290)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9cf6a6c570638290)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9cf6a6c570638290)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9cf6a6c570638290)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9cf6a6c570638290)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9cf6a6c570638290)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9cf6a6c570638290)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9cf6a6c570638290)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9cf6a6c570638290)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9cf6a6c570638290)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9cf6a6c570638290)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9cf6a6c570638290)]
    fn reference_9cf6a6c570638290(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9cf6a6c570638290"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6ba1b501d2037589(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6BA1B501D2037589,
        GROUP_NAME,
        "count_rust_s_nolint_s_w_6ba1b501d2037589"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6ba1b501d2037589)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6ba1b501d2037589)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6ba1b501d2037589)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6ba1b501d2037589)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6ba1b501d2037589)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6ba1b501d2037589)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6ba1b501d2037589)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6ba1b501d2037589)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6ba1b501d2037589)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6ba1b501d2037589)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6ba1b501d2037589)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6ba1b501d2037589)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6ba1b501d2037589)]
    fn rust_6ba1b501d2037589(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6ba1b501d2037589"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6ba1b501d2037589(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6BA1B501D2037589,
        GROUP_NAME,
        "count_rust_s_nolint_s_w_6ba1b501d2037589"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6ba1b501d2037589)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6ba1b501d2037589)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6ba1b501d2037589)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6ba1b501d2037589)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6ba1b501d2037589)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6ba1b501d2037589)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6ba1b501d2037589)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6ba1b501d2037589)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6ba1b501d2037589)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6ba1b501d2037589)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6ba1b501d2037589)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6ba1b501d2037589)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6ba1b501d2037589)]
    fn reference_6ba1b501d2037589(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6ba1b501d2037589"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5d61d450ddc2d704(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5D61D450DDC2D704,
        GROUP_NAME,
        "count_rust_s_copyright_this_file_5d61d450ddc2d704"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5d61d450ddc2d704)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5d61d450ddc2d704)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5d61d450ddc2d704)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5d61d450ddc2d704)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5d61d450ddc2d704)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5d61d450ddc2d704)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5d61d450ddc2d704)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5d61d450ddc2d704)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5d61d450ddc2d704)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5d61d450ddc2d704)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5d61d450ddc2d704)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5d61d450ddc2d704)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5d61d450ddc2d704)]
    fn rust_5d61d450ddc2d704(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5d61d450ddc2d704"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5d61d450ddc2d704(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5D61D450DDC2D704,
        GROUP_NAME,
        "count_rust_s_copyright_this_file_5d61d450ddc2d704"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5d61d450ddc2d704)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5d61d450ddc2d704)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5d61d450ddc2d704)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5d61d450ddc2d704)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5d61d450ddc2d704)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5d61d450ddc2d704)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5d61d450ddc2d704)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5d61d450ddc2d704)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5d61d450ddc2d704)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5d61d450ddc2d704)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5d61d450ddc2d704)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5d61d450ddc2d704)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5d61d450ddc2d704)]
    fn reference_5d61d450ddc2d704(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5d61d450ddc2d704"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0c64c780c57f01a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0C64C780C57F01A7,
        GROUP_NAME,
        "count_rust_s_nolint_s_w_0c64c780c57f01a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0c64c780c57f01a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0c64c780c57f01a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0c64c780c57f01a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0c64c780c57f01a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0c64c780c57f01a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0c64c780c57f01a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0c64c780c57f01a7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0c64c780c57f01a7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0c64c780c57f01a7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0c64c780c57f01a7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0c64c780c57f01a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0c64c780c57f01a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0c64c780c57f01a7)]
    fn rust_0c64c780c57f01a7(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0c64c780c57f01a7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0c64c780c57f01a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0C64C780C57F01A7,
        GROUP_NAME,
        "count_rust_s_nolint_s_w_0c64c780c57f01a7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0c64c780c57f01a7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0c64c780c57f01a7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0c64c780c57f01a7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0c64c780c57f01a7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0c64c780c57f01a7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0c64c780c57f01a7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0c64c780c57f01a7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0c64c780c57f01a7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0c64c780c57f01a7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0c64c780c57f01a7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0c64c780c57f01a7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0c64c780c57f01a7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0c64c780c57f01a7)]
    fn reference_0c64c780c57f01a7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0c64c780c57f01a7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8e7910402c582c88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8E7910402C582C88,
        GROUP_NAME,
        "count_rust_testcore_a_z_8e7910402c582c88"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8e7910402c582c88)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8e7910402c582c88)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8e7910402c582c88)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8e7910402c582c88)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8e7910402c582c88)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8e7910402c582c88)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8e7910402c582c88)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8e7910402c582c88)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8e7910402c582c88)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8e7910402c582c88)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8e7910402c582c88)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8e7910402c582c88)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8e7910402c582c88)]
    fn rust_8e7910402c582c88(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8e7910402c582c88"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8e7910402c582c88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8E7910402C582C88,
        GROUP_NAME,
        "count_rust_testcore_a_z_8e7910402c582c88"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8e7910402c582c88)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8e7910402c582c88)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8e7910402c582c88)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8e7910402c582c88)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8e7910402c582c88)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8e7910402c582c88)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8e7910402c582c88)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8e7910402c582c88)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8e7910402c582c88)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8e7910402c582c88)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8e7910402c582c88)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8e7910402c582c88)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8e7910402c582c88)]
    fn reference_8e7910402c582c88(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8e7910402c582c88"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1ba5e60a6cc9f25f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1BA5E60A6CC9F25F, GROUP_NAME, "count_rust_https_1ba5e60a6cc9f25f")]
    #[bench::empty(args = (0usize), setup = setup_rust_1ba5e60a6cc9f25f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1ba5e60a6cc9f25f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1ba5e60a6cc9f25f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1ba5e60a6cc9f25f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1ba5e60a6cc9f25f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1ba5e60a6cc9f25f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1ba5e60a6cc9f25f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1ba5e60a6cc9f25f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1ba5e60a6cc9f25f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1ba5e60a6cc9f25f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1ba5e60a6cc9f25f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1ba5e60a6cc9f25f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1ba5e60a6cc9f25f)]
    fn rust_1ba5e60a6cc9f25f(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1ba5e60a6cc9f25f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1ba5e60a6cc9f25f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1BA5E60A6CC9F25F,
        GROUP_NAME,
        "count_rust_https_1ba5e60a6cc9f25f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1ba5e60a6cc9f25f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1ba5e60a6cc9f25f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1ba5e60a6cc9f25f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1ba5e60a6cc9f25f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1ba5e60a6cc9f25f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1ba5e60a6cc9f25f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1ba5e60a6cc9f25f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1ba5e60a6cc9f25f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1ba5e60a6cc9f25f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1ba5e60a6cc9f25f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1ba5e60a6cc9f25f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1ba5e60a6cc9f25f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1ba5e60a6cc9f25f)]
    fn reference_1ba5e60a6cc9f25f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1ba5e60a6cc9f25f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c695b2f6aeccf80a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C695B2F6AECCF80A, GROUP_NAME, "count_rust_s_c695b2f6aeccf80a")]
    #[bench::empty(args = (0usize), setup = setup_rust_c695b2f6aeccf80a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c695b2f6aeccf80a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c695b2f6aeccf80a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c695b2f6aeccf80a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c695b2f6aeccf80a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c695b2f6aeccf80a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c695b2f6aeccf80a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c695b2f6aeccf80a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c695b2f6aeccf80a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c695b2f6aeccf80a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c695b2f6aeccf80a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c695b2f6aeccf80a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c695b2f6aeccf80a)]
    fn rust_c695b2f6aeccf80a(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c695b2f6aeccf80a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c695b2f6aeccf80a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C695B2F6AECCF80A,
        GROUP_NAME,
        "count_rust_s_c695b2f6aeccf80a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c695b2f6aeccf80a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c695b2f6aeccf80a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c695b2f6aeccf80a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c695b2f6aeccf80a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c695b2f6aeccf80a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c695b2f6aeccf80a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c695b2f6aeccf80a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c695b2f6aeccf80a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c695b2f6aeccf80a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c695b2f6aeccf80a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c695b2f6aeccf80a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c695b2f6aeccf80a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c695b2f6aeccf80a)]
    fn reference_c695b2f6aeccf80a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c695b2f6aeccf80a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c4308f1865f2594b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C4308F1865F2594B,
        GROUP_NAME,
        "count_rust_sys_nb_t_w_c4308f1865f2594b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c4308f1865f2594b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c4308f1865f2594b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c4308f1865f2594b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c4308f1865f2594b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c4308f1865f2594b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c4308f1865f2594b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c4308f1865f2594b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c4308f1865f2594b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c4308f1865f2594b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c4308f1865f2594b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c4308f1865f2594b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c4308f1865f2594b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c4308f1865f2594b)]
    fn rust_c4308f1865f2594b(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c4308f1865f2594b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c4308f1865f2594b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C4308F1865F2594B,
        GROUP_NAME,
        "count_rust_sys_nb_t_w_c4308f1865f2594b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c4308f1865f2594b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c4308f1865f2594b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c4308f1865f2594b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c4308f1865f2594b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c4308f1865f2594b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c4308f1865f2594b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c4308f1865f2594b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c4308f1865f2594b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c4308f1865f2594b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c4308f1865f2594b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c4308f1865f2594b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c4308f1865f2594b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c4308f1865f2594b)]
    fn reference_c4308f1865f2594b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c4308f1865f2594b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f9340e2ebdfe95ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F9340E2EBDFE95EF,
        GROUP_NAME,
        "count_rust_sys_nb_w_s_f9340e2ebdfe95ef"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f9340e2ebdfe95ef)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f9340e2ebdfe95ef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f9340e2ebdfe95ef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f9340e2ebdfe95ef)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f9340e2ebdfe95ef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f9340e2ebdfe95ef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f9340e2ebdfe95ef)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f9340e2ebdfe95ef)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f9340e2ebdfe95ef)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f9340e2ebdfe95ef)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f9340e2ebdfe95ef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f9340e2ebdfe95ef)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f9340e2ebdfe95ef)]
    fn rust_f9340e2ebdfe95ef(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f9340e2ebdfe95ef"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f9340e2ebdfe95ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F9340E2EBDFE95EF,
        GROUP_NAME,
        "count_rust_sys_nb_w_s_f9340e2ebdfe95ef"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f9340e2ebdfe95ef)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f9340e2ebdfe95ef)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f9340e2ebdfe95ef)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f9340e2ebdfe95ef)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f9340e2ebdfe95ef)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f9340e2ebdfe95ef)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f9340e2ebdfe95ef)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f9340e2ebdfe95ef)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f9340e2ebdfe95ef)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f9340e2ebdfe95ef)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f9340e2ebdfe95ef)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f9340e2ebdfe95ef)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f9340e2ebdfe95ef)]
    fn reference_f9340e2ebdfe95ef(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f9340e2ebdfe95ef"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_77f3dad25b0f00b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_77F3DAD25B0F00B8,
        GROUP_NAME,
        "count_rust_apackage_swift_d_d_77f3dad25b0f00b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_77f3dad25b0f00b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_77f3dad25b0f00b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_77f3dad25b0f00b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_77f3dad25b0f00b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_77f3dad25b0f00b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_77f3dad25b0f00b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_77f3dad25b0f00b8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_77f3dad25b0f00b8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_77f3dad25b0f00b8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_77f3dad25b0f00b8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_77f3dad25b0f00b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_77f3dad25b0f00b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_77f3dad25b0f00b8)]
    fn rust_77f3dad25b0f00b8(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_77f3dad25b0f00b8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_77f3dad25b0f00b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_77F3DAD25B0F00B8,
        GROUP_NAME,
        "count_rust_apackage_swift_d_d_77f3dad25b0f00b8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_77f3dad25b0f00b8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_77f3dad25b0f00b8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_77f3dad25b0f00b8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_77f3dad25b0f00b8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_77f3dad25b0f00b8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_77f3dad25b0f00b8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_77f3dad25b0f00b8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_77f3dad25b0f00b8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_77f3dad25b0f00b8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_77f3dad25b0f00b8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_77f3dad25b0f00b8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_77f3dad25b0f00b8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_77f3dad25b0f00b8)]
    fn reference_77f3dad25b0f00b8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_77f3dad25b0f00b8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3118a13ce622d2d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3118A13CE622D2D7,
        GROUP_NAME,
        "count_rust_eval_fail_warn_ordered_3118a13ce622d2d7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3118a13ce622d2d7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3118a13ce622d2d7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3118a13ce622d2d7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3118a13ce622d2d7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3118a13ce622d2d7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3118a13ce622d2d7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3118a13ce622d2d7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3118a13ce622d2d7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3118a13ce622d2d7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3118a13ce622d2d7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3118a13ce622d2d7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3118a13ce622d2d7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3118a13ce622d2d7)]
    fn rust_3118a13ce622d2d7(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3118a13ce622d2d7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3118a13ce622d2d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3118A13CE622D2D7,
        GROUP_NAME,
        "count_rust_eval_fail_warn_ordered_3118a13ce622d2d7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3118a13ce622d2d7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3118a13ce622d2d7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3118a13ce622d2d7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3118a13ce622d2d7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3118a13ce622d2d7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3118a13ce622d2d7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3118a13ce622d2d7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3118a13ce622d2d7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3118a13ce622d2d7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3118a13ce622d2d7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3118a13ce622d2d7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3118a13ce622d2d7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3118a13ce622d2d7)]
    fn reference_3118a13ce622d2d7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3118a13ce622d2d7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_266a691804490e25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_266A691804490E25,
        GROUP_NAME,
        "count_rust_sys_raw_266a691804490e25"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_266a691804490e25)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_266a691804490e25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_266a691804490e25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_266a691804490e25)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_266a691804490e25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_266a691804490e25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_266a691804490e25)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_266a691804490e25)]
    #[bench::space_run(args = (8usize), setup = setup_rust_266a691804490e25)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_266a691804490e25)]
    #[bench::alternating(args = (10usize), setup = setup_rust_266a691804490e25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_266a691804490e25)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_266a691804490e25)]
    fn rust_266a691804490e25(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_266a691804490e25"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_266a691804490e25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_266A691804490E25,
        GROUP_NAME,
        "count_rust_sys_raw_266a691804490e25"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_266a691804490e25)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_266a691804490e25)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_266a691804490e25)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_266a691804490e25)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_266a691804490e25)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_266a691804490e25)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_266a691804490e25)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_266a691804490e25)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_266a691804490e25)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_266a691804490e25)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_266a691804490e25)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_266a691804490e25)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_266a691804490e25)]
    fn reference_266a691804490e25(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_266a691804490e25"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_394ba6ce37b8045d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_394BA6CE37B8045D,
        GROUP_NAME,
        "count_rust_sys_leases_lookup_394ba6ce37b8045d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_394ba6ce37b8045d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_394ba6ce37b8045d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_394ba6ce37b8045d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_394ba6ce37b8045d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_394ba6ce37b8045d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_394ba6ce37b8045d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_394ba6ce37b8045d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_394ba6ce37b8045d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_394ba6ce37b8045d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_394ba6ce37b8045d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_394ba6ce37b8045d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_394ba6ce37b8045d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_394ba6ce37b8045d)]
    fn rust_394ba6ce37b8045d(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_394ba6ce37b8045d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_394ba6ce37b8045d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_394BA6CE37B8045D,
        GROUP_NAME,
        "count_rust_sys_leases_lookup_394ba6ce37b8045d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_394ba6ce37b8045d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_394ba6ce37b8045d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_394ba6ce37b8045d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_394ba6ce37b8045d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_394ba6ce37b8045d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_394ba6ce37b8045d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_394ba6ce37b8045d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_394ba6ce37b8045d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_394ba6ce37b8045d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_394ba6ce37b8045d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_394ba6ce37b8045d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_394ba6ce37b8045d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_394ba6ce37b8045d)]
    fn reference_394ba6ce37b8045d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_394ba6ce37b8045d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3485fd6ec22bd84e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3485FD6EC22BD84E,
        GROUP_NAME,
        "count_rust_s_d_s_d_3485fd6ec22bd84e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3485fd6ec22bd84e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3485fd6ec22bd84e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3485fd6ec22bd84e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3485fd6ec22bd84e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3485fd6ec22bd84e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3485fd6ec22bd84e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3485fd6ec22bd84e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3485fd6ec22bd84e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3485fd6ec22bd84e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3485fd6ec22bd84e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3485fd6ec22bd84e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3485fd6ec22bd84e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3485fd6ec22bd84e)]
    fn rust_3485fd6ec22bd84e(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3485fd6ec22bd84e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3485fd6ec22bd84e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3485FD6EC22BD84E,
        GROUP_NAME,
        "count_rust_s_d_s_d_3485fd6ec22bd84e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3485fd6ec22bd84e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3485fd6ec22bd84e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3485fd6ec22bd84e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3485fd6ec22bd84e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3485fd6ec22bd84e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3485fd6ec22bd84e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3485fd6ec22bd84e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3485fd6ec22bd84e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3485fd6ec22bd84e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3485fd6ec22bd84e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3485fd6ec22bd84e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3485fd6ec22bd84e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3485fd6ec22bd84e)]
    fn reference_3485fd6ec22bd84e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3485fd6ec22bd84e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1882e3cbae83e430(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1882E3CBAE83E430,
        GROUP_NAME,
        "count_rust_im_s_s_s_1882e3cbae83e430"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1882e3cbae83e430)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1882e3cbae83e430)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1882e3cbae83e430)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1882e3cbae83e430)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1882e3cbae83e430)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1882e3cbae83e430)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1882e3cbae83e430)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1882e3cbae83e430)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1882e3cbae83e430)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1882e3cbae83e430)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1882e3cbae83e430)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1882e3cbae83e430)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1882e3cbae83e430)]
    fn rust_1882e3cbae83e430(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1882e3cbae83e430"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1882e3cbae83e430(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1882E3CBAE83E430,
        GROUP_NAME,
        "count_rust_im_s_s_s_1882e3cbae83e430"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1882e3cbae83e430)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1882e3cbae83e430)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1882e3cbae83e430)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1882e3cbae83e430)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1882e3cbae83e430)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1882e3cbae83e430)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1882e3cbae83e430)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1882e3cbae83e430)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1882e3cbae83e430)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1882e3cbae83e430)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1882e3cbae83e430)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1882e3cbae83e430)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1882e3cbae83e430)]
    fn reference_1882e3cbae83e430(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1882e3cbae83e430"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_83f55f9dd057c4ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_83F55F9DD057C4BA,
        GROUP_NAME,
        "count_rust_mi_note_tip_info_83f55f9dd057c4ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_83f55f9dd057c4ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_83f55f9dd057c4ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_83f55f9dd057c4ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_83f55f9dd057c4ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_83f55f9dd057c4ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_83f55f9dd057c4ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_83f55f9dd057c4ba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_83f55f9dd057c4ba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_83f55f9dd057c4ba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_83f55f9dd057c4ba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_83f55f9dd057c4ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_83f55f9dd057c4ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_83f55f9dd057c4ba)]
    fn rust_83f55f9dd057c4ba(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_83f55f9dd057c4ba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_83f55f9dd057c4ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_83F55F9DD057C4BA,
        GROUP_NAME,
        "count_rust_mi_note_tip_info_83f55f9dd057c4ba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_83f55f9dd057c4ba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_83f55f9dd057c4ba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_83f55f9dd057c4ba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_83f55f9dd057c4ba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_83f55f9dd057c4ba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_83f55f9dd057c4ba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_83f55f9dd057c4ba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_83f55f9dd057c4ba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_83f55f9dd057c4ba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_83f55f9dd057c4ba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_83f55f9dd057c4ba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_83f55f9dd057c4ba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_83f55f9dd057c4ba)]
    fn reference_83f55f9dd057c4ba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_83f55f9dd057c4ba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c09097d75327b8f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C09097D75327B8F0,
        GROUP_NAME,
        "count_rust_m_members_c09097d75327b8f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c09097d75327b8f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c09097d75327b8f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c09097d75327b8f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c09097d75327b8f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c09097d75327b8f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c09097d75327b8f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c09097d75327b8f0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c09097d75327b8f0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c09097d75327b8f0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c09097d75327b8f0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c09097d75327b8f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c09097d75327b8f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c09097d75327b8f0)]
    fn rust_c09097d75327b8f0(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c09097d75327b8f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c09097d75327b8f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C09097D75327B8F0,
        GROUP_NAME,
        "count_rust_m_members_c09097d75327b8f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c09097d75327b8f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c09097d75327b8f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c09097d75327b8f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c09097d75327b8f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c09097d75327b8f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c09097d75327b8f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c09097d75327b8f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c09097d75327b8f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c09097d75327b8f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c09097d75327b8f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c09097d75327b8f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c09097d75327b8f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c09097d75327b8f0)]
    fn reference_c09097d75327b8f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c09097d75327b8f0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be3991a363d92768(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BE3991A363D92768,
        GROUP_NAME,
        "count_rust_im_s_s_d_be3991a363d92768"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_be3991a363d92768)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be3991a363d92768)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be3991a363d92768)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be3991a363d92768)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be3991a363d92768)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be3991a363d92768)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be3991a363d92768)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be3991a363d92768)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be3991a363d92768)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be3991a363d92768)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be3991a363d92768)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be3991a363d92768)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be3991a363d92768)]
    fn rust_be3991a363d92768(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be3991a363d92768"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be3991a363d92768(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE3991A363D92768,
        GROUP_NAME,
        "count_rust_im_s_s_d_be3991a363d92768"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be3991a363d92768)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be3991a363d92768)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be3991a363d92768)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be3991a363d92768)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be3991a363d92768)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be3991a363d92768)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be3991a363d92768)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be3991a363d92768)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be3991a363d92768)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be3991a363d92768)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be3991a363d92768)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be3991a363d92768)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be3991a363d92768)]
    fn reference_be3991a363d92768(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be3991a363d92768"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a37ca5bcad1de3ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A37CA5BCAD1DE3AE,
        GROUP_NAME,
        "count_rust_m_s_import_s_a37ca5bcad1de3ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a37ca5bcad1de3ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a37ca5bcad1de3ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a37ca5bcad1de3ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a37ca5bcad1de3ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a37ca5bcad1de3ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a37ca5bcad1de3ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a37ca5bcad1de3ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a37ca5bcad1de3ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a37ca5bcad1de3ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a37ca5bcad1de3ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a37ca5bcad1de3ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a37ca5bcad1de3ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a37ca5bcad1de3ae)]
    fn rust_a37ca5bcad1de3ae(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a37ca5bcad1de3ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a37ca5bcad1de3ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A37CA5BCAD1DE3AE,
        GROUP_NAME,
        "count_rust_m_s_import_s_a37ca5bcad1de3ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a37ca5bcad1de3ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a37ca5bcad1de3ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a37ca5bcad1de3ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a37ca5bcad1de3ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a37ca5bcad1de3ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a37ca5bcad1de3ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a37ca5bcad1de3ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a37ca5bcad1de3ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a37ca5bcad1de3ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a37ca5bcad1de3ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a37ca5bcad1de3ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a37ca5bcad1de3ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a37ca5bcad1de3ae)]
    fn reference_a37ca5bcad1de3ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a37ca5bcad1de3ae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bb275193ab0ce61f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BB275193AB0CE61F,
        GROUP_NAME,
        "count_rust_m_s_t_at_bb275193ab0ce61f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bb275193ab0ce61f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bb275193ab0ce61f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bb275193ab0ce61f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bb275193ab0ce61f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bb275193ab0ce61f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bb275193ab0ce61f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bb275193ab0ce61f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bb275193ab0ce61f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bb275193ab0ce61f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bb275193ab0ce61f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bb275193ab0ce61f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bb275193ab0ce61f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bb275193ab0ce61f)]
    fn rust_bb275193ab0ce61f(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bb275193ab0ce61f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb275193ab0ce61f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB275193AB0CE61F,
        GROUP_NAME,
        "count_rust_m_s_t_at_bb275193ab0ce61f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb275193ab0ce61f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb275193ab0ce61f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb275193ab0ce61f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb275193ab0ce61f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb275193ab0ce61f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb275193ab0ce61f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb275193ab0ce61f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb275193ab0ce61f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb275193ab0ce61f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb275193ab0ce61f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb275193ab0ce61f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb275193ab0ce61f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb275193ab0ce61f)]
    fn reference_bb275193ab0ce61f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb275193ab0ce61f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ccb5bbb178c6a6ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CCB5BBB178C6A6AD,
        GROUP_NAME,
        "count_rust_m_sbx_version_s_ccb5bbb178c6a6ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ccb5bbb178c6a6ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ccb5bbb178c6a6ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ccb5bbb178c6a6ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ccb5bbb178c6a6ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ccb5bbb178c6a6ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ccb5bbb178c6a6ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ccb5bbb178c6a6ad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ccb5bbb178c6a6ad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ccb5bbb178c6a6ad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ccb5bbb178c6a6ad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ccb5bbb178c6a6ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ccb5bbb178c6a6ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ccb5bbb178c6a6ad)]
    fn rust_ccb5bbb178c6a6ad(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ccb5bbb178c6a6ad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ccb5bbb178c6a6ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CCB5BBB178C6A6AD,
        GROUP_NAME,
        "count_rust_m_sbx_version_s_ccb5bbb178c6a6ad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ccb5bbb178c6a6ad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ccb5bbb178c6a6ad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ccb5bbb178c6a6ad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ccb5bbb178c6a6ad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ccb5bbb178c6a6ad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ccb5bbb178c6a6ad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ccb5bbb178c6a6ad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ccb5bbb178c6a6ad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ccb5bbb178c6a6ad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ccb5bbb178c6a6ad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ccb5bbb178c6a6ad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ccb5bbb178c6a6ad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ccb5bbb178c6a6ad)]
    fn reference_ccb5bbb178c6a6ad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ccb5bbb178c6a6ad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ef19bacc3622a58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5EF19BACC3622A58,
        GROUP_NAME,
        "count_rust_m_r_n_s_5ef19bacc3622a58"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5ef19bacc3622a58)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ef19bacc3622a58)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ef19bacc3622a58)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ef19bacc3622a58)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ef19bacc3622a58)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ef19bacc3622a58)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ef19bacc3622a58)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ef19bacc3622a58)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ef19bacc3622a58)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ef19bacc3622a58)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ef19bacc3622a58)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ef19bacc3622a58)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ef19bacc3622a58)]
    fn rust_5ef19bacc3622a58(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ef19bacc3622a58"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ef19bacc3622a58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5EF19BACC3622A58,
        GROUP_NAME,
        "count_rust_m_r_n_s_5ef19bacc3622a58"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ef19bacc3622a58)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ef19bacc3622a58)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ef19bacc3622a58)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ef19bacc3622a58)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ef19bacc3622a58)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ef19bacc3622a58)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ef19bacc3622a58)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ef19bacc3622a58)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ef19bacc3622a58)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ef19bacc3622a58)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ef19bacc3622a58)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ef19bacc3622a58)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ef19bacc3622a58)]
    fn reference_5ef19bacc3622a58(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ef19bacc3622a58"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_791d6451834de0b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_791D6451834DE0B6,
        GROUP_NAME,
        "count_rust_m_4_t_n_791d6451834de0b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_791d6451834de0b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_791d6451834de0b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_791d6451834de0b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_791d6451834de0b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_791d6451834de0b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_791d6451834de0b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_791d6451834de0b6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_791d6451834de0b6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_791d6451834de0b6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_791d6451834de0b6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_791d6451834de0b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_791d6451834de0b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_791d6451834de0b6)]
    fn rust_791d6451834de0b6(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_791d6451834de0b6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_791d6451834de0b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_791D6451834DE0B6,
        GROUP_NAME,
        "count_rust_m_4_t_n_791d6451834de0b6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_791d6451834de0b6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_791d6451834de0b6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_791d6451834de0b6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_791d6451834de0b6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_791d6451834de0b6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_791d6451834de0b6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_791d6451834de0b6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_791d6451834de0b6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_791d6451834de0b6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_791d6451834de0b6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_791d6451834de0b6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_791d6451834de0b6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_791d6451834de0b6)]
    fn reference_791d6451834de0b6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_791d6451834de0b6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a72abd6ec2f7b41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6A72ABD6EC2F7B41,
        GROUP_NAME,
        "count_rust_i_b_d_d_6a72abd6ec2f7b41"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6a72abd6ec2f7b41)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a72abd6ec2f7b41)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a72abd6ec2f7b41)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a72abd6ec2f7b41)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a72abd6ec2f7b41)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a72abd6ec2f7b41)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a72abd6ec2f7b41)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a72abd6ec2f7b41)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a72abd6ec2f7b41)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a72abd6ec2f7b41)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a72abd6ec2f7b41)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a72abd6ec2f7b41)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a72abd6ec2f7b41)]
    fn rust_6a72abd6ec2f7b41(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a72abd6ec2f7b41"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a72abd6ec2f7b41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A72ABD6EC2F7B41,
        GROUP_NAME,
        "count_rust_i_b_d_d_6a72abd6ec2f7b41"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a72abd6ec2f7b41)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a72abd6ec2f7b41)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a72abd6ec2f7b41)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a72abd6ec2f7b41)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a72abd6ec2f7b41)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a72abd6ec2f7b41)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a72abd6ec2f7b41)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a72abd6ec2f7b41)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a72abd6ec2f7b41)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a72abd6ec2f7b41)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a72abd6ec2f7b41)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a72abd6ec2f7b41)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a72abd6ec2f7b41)]
    fn reference_6a72abd6ec2f7b41(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a72abd6ec2f7b41"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e54607c1faea6901(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E54607C1FAEA6901,
        GROUP_NAME,
        "count_rust_i_b_mp3_dd5_e54607c1faea6901"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e54607c1faea6901)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e54607c1faea6901)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e54607c1faea6901)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e54607c1faea6901)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e54607c1faea6901)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e54607c1faea6901)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e54607c1faea6901)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e54607c1faea6901)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e54607c1faea6901)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e54607c1faea6901)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e54607c1faea6901)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e54607c1faea6901)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e54607c1faea6901)]
    fn rust_e54607c1faea6901(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e54607c1faea6901"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e54607c1faea6901(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E54607C1FAEA6901,
        GROUP_NAME,
        "count_rust_i_b_mp3_dd5_e54607c1faea6901"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e54607c1faea6901)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e54607c1faea6901)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e54607c1faea6901)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e54607c1faea6901)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e54607c1faea6901)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e54607c1faea6901)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e54607c1faea6901)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e54607c1faea6901)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e54607c1faea6901)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e54607c1faea6901)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e54607c1faea6901)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e54607c1faea6901)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e54607c1faea6901)]
    fn reference_e54607c1faea6901(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e54607c1faea6901"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ed861549aab67c0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ED861549AAB67C0F,
        GROUP_NAME,
        "count_rust_i_b_ppv_hp_ed861549aab67c0f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ed861549aab67c0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ed861549aab67c0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ed861549aab67c0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ed861549aab67c0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ed861549aab67c0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ed861549aab67c0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ed861549aab67c0f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ed861549aab67c0f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ed861549aab67c0f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ed861549aab67c0f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ed861549aab67c0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ed861549aab67c0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ed861549aab67c0f)]
    fn rust_ed861549aab67c0f(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ed861549aab67c0f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ed861549aab67c0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ED861549AAB67C0F,
        GROUP_NAME,
        "count_rust_i_b_ppv_hp_ed861549aab67c0f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ed861549aab67c0f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ed861549aab67c0f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ed861549aab67c0f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ed861549aab67c0f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ed861549aab67c0f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ed861549aab67c0f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ed861549aab67c0f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ed861549aab67c0f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ed861549aab67c0f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ed861549aab67c0f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ed861549aab67c0f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ed861549aab67c0f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ed861549aab67c0f)]
    fn reference_ed861549aab67c0f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ed861549aab67c0f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_edbfbab440fa8417(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EDBFBAB440FA8417,
        GROUP_NAME,
        "count_rust_i_b_extended_cut_edbfbab440fa8417"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_edbfbab440fa8417)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_edbfbab440fa8417)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_edbfbab440fa8417)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_edbfbab440fa8417)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_edbfbab440fa8417)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_edbfbab440fa8417)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_edbfbab440fa8417)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_edbfbab440fa8417)]
    #[bench::space_run(args = (8usize), setup = setup_rust_edbfbab440fa8417)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_edbfbab440fa8417)]
    #[bench::alternating(args = (10usize), setup = setup_rust_edbfbab440fa8417)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_edbfbab440fa8417)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_edbfbab440fa8417)]
    fn rust_edbfbab440fa8417(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_edbfbab440fa8417"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_edbfbab440fa8417(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EDBFBAB440FA8417,
        GROUP_NAME,
        "count_rust_i_b_extended_cut_edbfbab440fa8417"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_edbfbab440fa8417)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_edbfbab440fa8417)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_edbfbab440fa8417)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_edbfbab440fa8417)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_edbfbab440fa8417)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_edbfbab440fa8417)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_edbfbab440fa8417)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_edbfbab440fa8417)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_edbfbab440fa8417)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_edbfbab440fa8417)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_edbfbab440fa8417)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_edbfbab440fa8417)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_edbfbab440fa8417)]
    fn reference_edbfbab440fa8417(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_edbfbab440fa8417"
        );
        std::hint::black_box(result)
    }
    fn setup_native_41c2a63f4c6d9ea1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_41C2A63F4C6D9EA1,
        GROUP_NAME,
        "count_go_b_w_a_za_41c2a63f4c6d9ea1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_41c2a63f4c6d9ea1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_41c2a63f4c6d9ea1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_41c2a63f4c6d9ea1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_41c2a63f4c6d9ea1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_41c2a63f4c6d9ea1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_41c2a63f4c6d9ea1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_41c2a63f4c6d9ea1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_41c2a63f4c6d9ea1)]
    #[bench::space_run(args = (8usize), setup = setup_native_41c2a63f4c6d9ea1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_41c2a63f4c6d9ea1)]
    #[bench::alternating(args = (10usize), setup = setup_native_41c2a63f4c6d9ea1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_41c2a63f4c6d9ea1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_41c2a63f4c6d9ea1)]
    fn native_41c2a63f4c6d9ea1(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_41c2a63f4c6d9ea1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_41c2a63f4c6d9ea1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_41C2A63F4C6D9EA1,
        GROUP_NAME,
        "count_rust_b_w_a_za_41c2a63f4c6d9ea1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_41c2a63f4c6d9ea1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_41c2a63f4c6d9ea1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_41c2a63f4c6d9ea1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_41c2a63f4c6d9ea1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_41c2a63f4c6d9ea1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_41c2a63f4c6d9ea1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_41c2a63f4c6d9ea1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_41c2a63f4c6d9ea1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_41c2a63f4c6d9ea1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_41c2a63f4c6d9ea1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_41c2a63f4c6d9ea1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_41c2a63f4c6d9ea1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_41c2a63f4c6d9ea1)]
    fn rust_41c2a63f4c6d9ea1(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_41c2a63f4c6d9ea1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41c2a63f4c6d9ea1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41C2A63F4C6D9EA1,
        GROUP_NAME,
        "count_rust_b_w_a_za_41c2a63f4c6d9ea1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41c2a63f4c6d9ea1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41c2a63f4c6d9ea1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41c2a63f4c6d9ea1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41c2a63f4c6d9ea1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41c2a63f4c6d9ea1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41c2a63f4c6d9ea1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41c2a63f4c6d9ea1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41c2a63f4c6d9ea1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41c2a63f4c6d9ea1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41c2a63f4c6d9ea1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41c2a63f4c6d9ea1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41c2a63f4c6d9ea1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41c2a63f4c6d9ea1)]
    fn reference_41c2a63f4c6d9ea1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41c2a63f4c6d9ea1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_84eb2cd712777cdc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_84EB2CD712777CDC,
        GROUP_NAME,
        "count_rust_i_b_api_key_84eb2cd712777cdc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_84eb2cd712777cdc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_84eb2cd712777cdc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_84eb2cd712777cdc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_84eb2cd712777cdc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_84eb2cd712777cdc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_84eb2cd712777cdc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_84eb2cd712777cdc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_84eb2cd712777cdc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_84eb2cd712777cdc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_84eb2cd712777cdc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_84eb2cd712777cdc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_84eb2cd712777cdc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_84eb2cd712777cdc)]
    fn rust_84eb2cd712777cdc(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_84eb2cd712777cdc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_84eb2cd712777cdc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_84EB2CD712777CDC,
        GROUP_NAME,
        "count_rust_i_b_api_key_84eb2cd712777cdc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_84eb2cd712777cdc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_84eb2cd712777cdc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_84eb2cd712777cdc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_84eb2cd712777cdc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_84eb2cd712777cdc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_84eb2cd712777cdc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_84eb2cd712777cdc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_84eb2cd712777cdc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_84eb2cd712777cdc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_84eb2cd712777cdc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_84eb2cd712777cdc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_84eb2cd712777cdc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_84eb2cd712777cdc)]
    fn reference_84eb2cd712777cdc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_84eb2cd712777cdc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_89e1a93a450be073(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_89E1A93A450BE073,
        GROUP_NAME,
        "count_rust_b_19_20_d_89e1a93a450be073"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_89e1a93a450be073)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_89e1a93a450be073)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_89e1a93a450be073)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_89e1a93a450be073)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_89e1a93a450be073)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_89e1a93a450be073)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_89e1a93a450be073)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_89e1a93a450be073)]
    #[bench::space_run(args = (8usize), setup = setup_rust_89e1a93a450be073)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_89e1a93a450be073)]
    #[bench::alternating(args = (10usize), setup = setup_rust_89e1a93a450be073)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_89e1a93a450be073)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_89e1a93a450be073)]
    fn rust_89e1a93a450be073(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_89e1a93a450be073"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_89e1a93a450be073(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_89E1A93A450BE073,
        GROUP_NAME,
        "count_rust_b_19_20_d_89e1a93a450be073"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_89e1a93a450be073)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_89e1a93a450be073)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_89e1a93a450be073)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_89e1a93a450be073)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_89e1a93a450be073)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_89e1a93a450be073)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_89e1a93a450be073)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_89e1a93a450be073)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_89e1a93a450be073)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_89e1a93a450be073)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_89e1a93a450be073)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_89e1a93a450be073)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_89e1a93a450be073)]
    fn reference_89e1a93a450be073(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_89e1a93a450be073"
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
                criterion::BenchmarkId::new(RUST_773EA4423AA96AB1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_773ea4423aa96ab1(regime);
                    bencher.iter(|| rust_773ea4423aa96ab1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_773EA4423AA96AB1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_773ea4423aa96ab1(regime);
                    bencher.iter(|| reference_773ea4423aa96ab1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BDB1576CD4E3A567.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bdb1576cd4e3a567(regime);
                    bencher.iter(|| rust_bdb1576cd4e3a567(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BDB1576CD4E3A567.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bdb1576cd4e3a567(regime);
                    bencher.iter(|| reference_bdb1576cd4e3a567(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9CF6A6C570638290.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9cf6a6c570638290(regime);
                    bencher.iter(|| rust_9cf6a6c570638290(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9CF6A6C570638290.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9cf6a6c570638290(regime);
                    bencher.iter(|| reference_9cf6a6c570638290(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6BA1B501D2037589.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6ba1b501d2037589(regime);
                    bencher.iter(|| rust_6ba1b501d2037589(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6BA1B501D2037589.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6ba1b501d2037589(regime);
                    bencher.iter(|| reference_6ba1b501d2037589(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5D61D450DDC2D704.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5d61d450ddc2d704(regime);
                    bencher.iter(|| rust_5d61d450ddc2d704(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5D61D450DDC2D704.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5d61d450ddc2d704(regime);
                    bencher.iter(|| reference_5d61d450ddc2d704(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0C64C780C57F01A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0c64c780c57f01a7(regime);
                    bencher.iter(|| rust_0c64c780c57f01a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0C64C780C57F01A7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0c64c780c57f01a7(regime);
                    bencher.iter(|| reference_0c64c780c57f01a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8E7910402C582C88.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8e7910402c582c88(regime);
                    bencher.iter(|| rust_8e7910402c582c88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8E7910402C582C88.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8e7910402c582c88(regime);
                    bencher.iter(|| reference_8e7910402c582c88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1BA5E60A6CC9F25F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1ba5e60a6cc9f25f(regime);
                    bencher.iter(|| rust_1ba5e60a6cc9f25f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1BA5E60A6CC9F25F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1ba5e60a6cc9f25f(regime);
                    bencher.iter(|| reference_1ba5e60a6cc9f25f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C695B2F6AECCF80A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c695b2f6aeccf80a(regime);
                    bencher.iter(|| rust_c695b2f6aeccf80a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C695B2F6AECCF80A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c695b2f6aeccf80a(regime);
                    bencher.iter(|| reference_c695b2f6aeccf80a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C4308F1865F2594B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c4308f1865f2594b(regime);
                    bencher.iter(|| rust_c4308f1865f2594b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C4308F1865F2594B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c4308f1865f2594b(regime);
                    bencher.iter(|| reference_c4308f1865f2594b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F9340E2EBDFE95EF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f9340e2ebdfe95ef(regime);
                    bencher.iter(|| rust_f9340e2ebdfe95ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F9340E2EBDFE95EF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f9340e2ebdfe95ef(regime);
                    bencher.iter(|| reference_f9340e2ebdfe95ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_77F3DAD25B0F00B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_77f3dad25b0f00b8(regime);
                    bencher.iter(|| rust_77f3dad25b0f00b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_77F3DAD25B0F00B8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_77f3dad25b0f00b8(regime);
                    bencher.iter(|| reference_77f3dad25b0f00b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3118A13CE622D2D7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3118a13ce622d2d7(regime);
                    bencher.iter(|| rust_3118a13ce622d2d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3118A13CE622D2D7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3118a13ce622d2d7(regime);
                    bencher.iter(|| reference_3118a13ce622d2d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_266A691804490E25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_266a691804490e25(regime);
                    bencher.iter(|| rust_266a691804490e25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_266A691804490E25.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_266a691804490e25(regime);
                    bencher.iter(|| reference_266a691804490e25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_394BA6CE37B8045D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_394ba6ce37b8045d(regime);
                    bencher.iter(|| rust_394ba6ce37b8045d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_394BA6CE37B8045D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_394ba6ce37b8045d(regime);
                    bencher.iter(|| reference_394ba6ce37b8045d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3485FD6EC22BD84E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3485fd6ec22bd84e(regime);
                    bencher.iter(|| rust_3485fd6ec22bd84e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3485FD6EC22BD84E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3485fd6ec22bd84e(regime);
                    bencher.iter(|| reference_3485fd6ec22bd84e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1882E3CBAE83E430.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1882e3cbae83e430(regime);
                    bencher.iter(|| rust_1882e3cbae83e430(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1882E3CBAE83E430.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1882e3cbae83e430(regime);
                    bencher.iter(|| reference_1882e3cbae83e430(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_83F55F9DD057C4BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_83f55f9dd057c4ba(regime);
                    bencher.iter(|| rust_83f55f9dd057c4ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_83F55F9DD057C4BA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_83f55f9dd057c4ba(regime);
                    bencher.iter(|| reference_83f55f9dd057c4ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C09097D75327B8F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c09097d75327b8f0(regime);
                    bencher.iter(|| rust_c09097d75327b8f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C09097D75327B8F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c09097d75327b8f0(regime);
                    bencher.iter(|| reference_c09097d75327b8f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE3991A363D92768.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be3991a363d92768(regime);
                    bencher.iter(|| rust_be3991a363d92768(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE3991A363D92768.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be3991a363d92768(regime);
                    bencher.iter(|| reference_be3991a363d92768(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A37CA5BCAD1DE3AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a37ca5bcad1de3ae(regime);
                    bencher.iter(|| rust_a37ca5bcad1de3ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A37CA5BCAD1DE3AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a37ca5bcad1de3ae(regime);
                    bencher.iter(|| reference_a37ca5bcad1de3ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BB275193AB0CE61F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bb275193ab0ce61f(regime);
                    bencher.iter(|| rust_bb275193ab0ce61f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB275193AB0CE61F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb275193ab0ce61f(regime);
                    bencher.iter(|| reference_bb275193ab0ce61f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CCB5BBB178C6A6AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ccb5bbb178c6a6ad(regime);
                    bencher.iter(|| rust_ccb5bbb178c6a6ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CCB5BBB178C6A6AD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ccb5bbb178c6a6ad(regime);
                    bencher.iter(|| reference_ccb5bbb178c6a6ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5EF19BACC3622A58.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ef19bacc3622a58(regime);
                    bencher.iter(|| rust_5ef19bacc3622a58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5EF19BACC3622A58.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ef19bacc3622a58(regime);
                    bencher.iter(|| reference_5ef19bacc3622a58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_791D6451834DE0B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_791d6451834de0b6(regime);
                    bencher.iter(|| rust_791d6451834de0b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_791D6451834DE0B6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_791d6451834de0b6(regime);
                    bencher.iter(|| reference_791d6451834de0b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A72ABD6EC2F7B41.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a72abd6ec2f7b41(regime);
                    bencher.iter(|| rust_6a72abd6ec2f7b41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A72ABD6EC2F7B41.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a72abd6ec2f7b41(regime);
                    bencher.iter(|| reference_6a72abd6ec2f7b41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E54607C1FAEA6901.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e54607c1faea6901(regime);
                    bencher.iter(|| rust_e54607c1faea6901(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E54607C1FAEA6901.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e54607c1faea6901(regime);
                    bencher.iter(|| reference_e54607c1faea6901(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ED861549AAB67C0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ed861549aab67c0f(regime);
                    bencher.iter(|| rust_ed861549aab67c0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ED861549AAB67C0F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ed861549aab67c0f(regime);
                    bencher.iter(|| reference_ed861549aab67c0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EDBFBAB440FA8417.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_edbfbab440fa8417(regime);
                    bencher.iter(|| rust_edbfbab440fa8417(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EDBFBAB440FA8417.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_edbfbab440fa8417(regime);
                    bencher.iter(|| reference_edbfbab440fa8417(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_41C2A63F4C6D9EA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_41c2a63f4c6d9ea1(regime);
                    bencher.iter(|| native_41c2a63f4c6d9ea1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_41C2A63F4C6D9EA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_41c2a63f4c6d9ea1(regime);
                    bencher.iter(|| rust_41c2a63f4c6d9ea1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41C2A63F4C6D9EA1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41c2a63f4c6d9ea1(regime);
                    bencher.iter(|| reference_41c2a63f4c6d9ea1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_84EB2CD712777CDC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_84eb2cd712777cdc(regime);
                    bencher.iter(|| rust_84eb2cd712777cdc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_84EB2CD712777CDC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_84eb2cd712777cdc(regime);
                    bencher.iter(|| reference_84eb2cd712777cdc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_89E1A93A450BE073.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_89e1a93a450be073(regime);
                    bencher.iter(|| rust_89e1a93a450be073(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_89E1A93A450BE073.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_89e1a93a450be073(regime);
                    bencher.iter(|| reference_89e1a93a450be073(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_773EA4423AA96AB1 , REFERENCE_773EA4423AA96AB1 , RUST_BDB1576CD4E3A567 , REFERENCE_BDB1576CD4E3A567 , RUST_9CF6A6C570638290 , REFERENCE_9CF6A6C570638290 , RUST_6BA1B501D2037589 , REFERENCE_6BA1B501D2037589 , RUST_5D61D450DDC2D704 , REFERENCE_5D61D450DDC2D704 , RUST_0C64C780C57F01A7 , REFERENCE_0C64C780C57F01A7 , RUST_8E7910402C582C88 , REFERENCE_8E7910402C582C88 , RUST_1BA5E60A6CC9F25F , REFERENCE_1BA5E60A6CC9F25F , RUST_C695B2F6AECCF80A , REFERENCE_C695B2F6AECCF80A , RUST_C4308F1865F2594B , REFERENCE_C4308F1865F2594B , RUST_F9340E2EBDFE95EF , REFERENCE_F9340E2EBDFE95EF , RUST_77F3DAD25B0F00B8 , REFERENCE_77F3DAD25B0F00B8 , RUST_3118A13CE622D2D7 , REFERENCE_3118A13CE622D2D7 , RUST_266A691804490E25 , REFERENCE_266A691804490E25 , RUST_394BA6CE37B8045D , REFERENCE_394BA6CE37B8045D , RUST_3485FD6EC22BD84E , REFERENCE_3485FD6EC22BD84E , RUST_1882E3CBAE83E430 , REFERENCE_1882E3CBAE83E430 , RUST_83F55F9DD057C4BA , REFERENCE_83F55F9DD057C4BA , RUST_C09097D75327B8F0 , REFERENCE_C09097D75327B8F0 , RUST_BE3991A363D92768 , REFERENCE_BE3991A363D92768 , RUST_A37CA5BCAD1DE3AE , REFERENCE_A37CA5BCAD1DE3AE , RUST_BB275193AB0CE61F , REFERENCE_BB275193AB0CE61F , RUST_CCB5BBB178C6A6AD , REFERENCE_CCB5BBB178C6A6AD , RUST_5EF19BACC3622A58 , REFERENCE_5EF19BACC3622A58 , RUST_791D6451834DE0B6 , REFERENCE_791D6451834DE0B6 , RUST_6A72ABD6EC2F7B41 , REFERENCE_6A72ABD6EC2F7B41 , RUST_E54607C1FAEA6901 , REFERENCE_E54607C1FAEA6901 , RUST_ED861549AAB67C0F , REFERENCE_ED861549AAB67C0F , RUST_EDBFBAB440FA8417 , REFERENCE_EDBFBAB440FA8417 , NATIVE_41C2A63F4C6D9EA1 , RUST_41C2A63F4C6D9EA1 , REFERENCE_41C2A63F4C6D9EA1 , RUST_84EB2CD712777CDC , REFERENCE_84EB2CD712777CDC , RUST_89E1A93A450BE073 , REFERENCE_89E1A93A450BE073] , } , } ,);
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
