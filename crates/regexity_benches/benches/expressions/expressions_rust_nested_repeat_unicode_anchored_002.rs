//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_nested_repeat_unicode_anchored_002";
regexity::regex!(
    Native0,
    "(?m)^\\s*(?:export\\s+)?interface\\s+(\\w+)",
    dialect = Rust
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "(?m)^\\s*(?:pub\\s+)?enum\\s+(\\w+)",
    dialect = Rust
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "(?m)^\\s*(?:pub\\s+)?trait\\s+(\\w+)",
    dialect = Rust
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "(?m)^\\s*(?:export\\s+)?type\\s+(\\w+)",
    dialect = Rust
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "(?m)^\\s*(?:pub\\s+)?struct\\s+(\\w+)",
    dialect = Rust
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "(?m)^\\s*(?:async\\s+)?def\\s+(\\w+)\\s*\\(",
    dialect = Rust
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "(?m)^\\s*(?:export\\s+)?(?:const|let|var)\\s+(\\w+)\\s*=\\s*(?:async\\s+)?(?:\\([^)]*\\)|\\w)\\s*=>",
    dialect = Rust
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "(?m)^\\s*import\\s+(?:(?:(?:type\\s+)?(\\w+)|(?:\\{\\s*([^}]+)\\s*\\}))\\s+from\\s+)?['\"]([^'\"]+)['\"];?",
    dialect = Rust
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "(?m)^\\s*impl(?:<[^>]+>)?\\s+(\\w+)",
    dialect = Rust
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "(?m)^func\\s+(?:\\([^)]+\\)\\s+)?(\\w+)\\s*[\\(\\[]",
    dialect = Rust
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "(?m)^    (?:\\x1b\\[[0-9;]*m)?#.+",
    dialect = Rust
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, "\\b(\\d+(?:\\.\\d+)?)%", dialect = Rust);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "(?i)\\b((?:[A-Z0-9]+_)*(?:TOKEN|SECRET|PASSWORD|API_KEY|ACCESS_KEY|KEY)(?:_[A-Z0-9]+)*)\\s*=\\s*[^\\s;&]+",
    dialect = Rust
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "(?i)\\b([a-z][a-z0-9+.-]*://)[^/\\s:@]+(:[^/\\s@]*)?@",
    dialect = Rust
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "\\b(ey[a-zA-Z0-9]{17,}\\.ey[a-zA-Z0-9\\/\\\\_-]{17,}\\.(?:[a-zA-Z0-9\\/\\\\_-]{10,}={0,2})?)(?:['|\\\"|\\n|\\r|\\s|\\x60|;]|$)",
    dialect = Rust
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "(?i)\\b((?:Jalan|Lorong|Taman|Bukit|Kampung|Tingkat|Lintang|Pesisir|Persiaran|Lebuh|Medan|Lengkung|Halaman)\\s+)(?:\\S+\\s+)?([A-Za-z]*)(\\d+)\\s*/\\s*(\\d+)",
    dialect = Rust
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "(?i)\\b(\\d+)(g|:|h)(\\d{1,2})(p|:|m)(\\d{1,2})(?:\\s*(giây|s|g))?\\b",
    dialect = Rust
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "(?i)\\b(\\d{1,2}):(\\d{2})(?::(\\d{2}))?\\s*(am|pm|a\\.m\\.|p\\.m\\.|pagi|petang|siang|sore|malam|tengah\\s+hari)?",
    dialect = Rust
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "(?i)\\b(fetch|nc|ncat|netcat|ftp|sftp|socat|httpie|xh)\\b[^\\n]*?\\b((?:[a-zA-Z0-9](?:[a-zA-Z0-9\\-]*[a-zA-Z0-9])?\\.)+[a-zA-Z]{2,})\\b",
    dialect = Rust
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Native19,
    "(?i)\\b\\d+\\s+ST\\.?\\s+(?:[A-Z0-9.'-]+\\s+){0,6}(?:RD|ROAD|AVE(?:NUE)?|BLVD|BOULEVARD|DR(?:IVE)?|LANE|LN|COURT|CT|CIRCLE|CIR|PKWY|PARKWAY)\\b\\.?(?:\\s+(?:EAST|WEST|NORTH|SOUTH|E|W|N|S)\\b)?",
    dialect = Rust
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "(?i)\\b\\d+[A-Z-]*\\s+(?:(?:HWY|HIGHWAY)\\s+\\d+[A-Z-]*\\b|(?:[A-Z0-9.'-]+\\s+){0,8}(?:ST(?:REET)?|RD|ROAD|AVE(?:NUE)?|BLVD|BOULEVARD|DR(?:IVE)?|LANE|LN|COURT|CT|CIRCLE|CIR|PKWY|PARKWAY)\\b\\.?)(?:\\s+(?:EAST|WEST|NORTH|SOUTH|E|W|N|S)\\b)?",
    dialect = Rust
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Native21, "\\b\\d{1,3}(?:,\\d{3})+\\b", dialect = Rust);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Native22, "\\b\\d{5}(?:-\\d{4})?\\b", dialect = Rust);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "\\b(?:public\\s+|internal\\s+|private\\s+|fileprivate\\s+|open\\s+|final\\s+|static\\s+|class\\s+)*\\b(?:struct|class|actor|enum|protocol|extension|typealias)\\s+([A-Za-z_][A-Za-z0-9_]*)",
    dialect = Rust
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Native24,
    "\\b(?:static\\s+|class\\s+)?func\\s+([A-Za-z_][A-Za-z0-9_]*)",
    dialect = Rust
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Native25,
    "\\b(?:static\\s+|class\\s+)?(?:let|var)\\s+([A-Za-z_][A-Za-z0-9_]*)",
    dialect = Rust
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "(?i)\\bSTORE\\s*(?:#|NO\\.?|NUMBER|:)?\\s*([A-Z0-9-]{3,})\\b",
    dialect = Rust
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Native27,
    "(?i)\\b(?:Jalan|Lorong|Taman|Bukit|Kampung|Tingkat|Lintang|Pesisir|Persiaran|Lebuh|Medan|Lengkung|Halaman)\\s+(?:\\S+\\s+)?(\\d+)\\s*/\\s*(\\d+)\\b|\\b(?:Jalan|Lorong|Taman|Bukit|Kampung|Tingkat|Lintang|Pesisir|Persiaran|Lebuh|Medan|Lengkung|Halaman)\\s+([A-Za-z]*\\d+)\\s*/\\s*(\\d+)\\b",
    dialect = Rust
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Native28,
    "(?i)pts_time:([0-9]+(?:\\.[0-9]+)?).*?\\btype:\\s*([IPB])\\b",
    dialect = Rust
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Native29,
    "[-_]v?\\d+(\\.\\d+)*(-[a-zA-Z0-9]+(\\.\\d+)?)?$",
    dialect = Rust
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Native30,
    "(?i)(~|\\b[a-z]:|[\\w.*-]+)?[/\\\\][/\\\\\\w.*-]*",
    dialect = Rust
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Native31, "-v\\d+(:\\d+)?$", dialect = Rust);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 14547usize,
        id: "249cb640f11ae94e",
        pattern: "(?m)^\\s*(?:export\\s+)?interface\\s+(\\w+)",
        engine: "Rust regex",
        url: "https://github.com/nikolay-e/diffctx/blob/d9af5925a3a57b2c2104b1ab3ac61e38e2669a0d/crates/diffctx-native/src/render.rs#L197",
        dialect: "rust",
        native: Some(native_count_0),
        rust: Some(native_count_0),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14550usize,
        id: "7811072a76a0967f",
        pattern: "(?m)^\\s*(?:pub\\s+)?enum\\s+(\\w+)",
        engine: "Rust regex",
        url: "https://github.com/nikolay-e/diffctx/blob/d9af5925a3a57b2c2104b1ab3ac61e38e2669a0d/crates/diffctx-native/src/render.rs#L202",
        dialect: "rust",
        native: Some(native_count_1),
        rust: Some(native_count_1),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14549usize,
        id: "8dc6eaab626cde7c",
        pattern: "(?m)^\\s*(?:pub\\s+)?trait\\s+(\\w+)",
        engine: "Rust regex",
        url: "https://github.com/nikolay-e/diffctx/blob/d9af5925a3a57b2c2104b1ab3ac61e38e2669a0d/crates/diffctx-native/src/render.rs#L199",
        dialect: "rust",
        native: Some(native_count_2),
        rust: Some(native_count_2),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14553usize,
        id: "a3689fdb412b81d5",
        pattern: "(?m)^\\s*(?:export\\s+)?type\\s+(\\w+)",
        engine: "Rust regex",
        url: "https://github.com/nikolay-e/diffctx/blob/d9af5925a3a57b2c2104b1ab3ac61e38e2669a0d/crates/diffctx-native/src/render.rs#L209",
        dialect: "rust",
        native: Some(native_count_3),
        rust: Some(native_count_3),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14545usize,
        id: "d126dcbf64ccfb77",
        pattern: "(?m)^\\s*(?:pub\\s+)?struct\\s+(\\w+)",
        engine: "Rust regex",
        url: "https://github.com/nikolay-e/diffctx/blob/d9af5925a3a57b2c2104b1ab3ac61e38e2669a0d/crates/diffctx-native/src/render.rs#L193",
        dialect: "rust",
        native: Some(native_count_4),
        rust: Some(native_count_4),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14537usize,
        id: "bf08ab33fc4824a5",
        pattern: "(?m)^\\s*(?:async\\s+)?def\\s+(\\w+)\\s*\\(",
        engine: "Rust regex",
        url: "https://github.com/nikolay-e/diffctx/blob/d9af5925a3a57b2c2104b1ab3ac61e38e2669a0d/crates/diffctx-native/src/render.rs#L181",
        dialect: "rust",
        native: Some(native_count_5),
        rust: Some(native_count_5),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14539usize,
        id: "df29f1506d29605d",
        pattern: "(?m)^\\s*(?:export\\s+)?(?:const|let|var)\\s+(\\w+)\\s*=\\s*(?:async\\s+)?(?:\\([^)]*\\)|\\w)\\s*=>",
        engine: "Rust regex",
        url: "https://github.com/nikolay-e/diffctx/blob/d9af5925a3a57b2c2104b1ab3ac61e38e2669a0d/crates/diffctx-native/src/render.rs#L183",
        dialect: "rust",
        native: Some(native_count_6),
        rust: Some(native_count_6),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14345usize,
        id: "aa08dc930d3d294b",
        pattern: "(?m)^\\s*import\\s+(?:(?:(?:type\\s+)?(\\w+)|(?:\\{\\s*([^}]+)\\s*\\}))\\s+from\\s+)?['\"]([^'\"]+)['\"];?",
        engine: "Rust regex",
        url: "https://github.com/pinoox/neuromesh/blob/0748fe05c36ffcd75d1c1490f68ee815f5f6d915/crates/neuromesh-parser/src/vue.rs#L27",
        dialect: "rust",
        native: Some(native_count_7),
        rust: Some(native_count_7),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14552usize,
        id: "132da000ef97b2f6",
        pattern: "(?m)^\\s*impl(?:<[^>]+>)?\\s+(\\w+)",
        engine: "Rust regex",
        url: "https://github.com/nikolay-e/diffctx/blob/d9af5925a3a57b2c2104b1ab3ac61e38e2669a0d/crates/diffctx-native/src/render.rs#L206",
        dialect: "rust",
        native: Some(native_count_8),
        rust: Some(native_count_8),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14540usize,
        id: "7c76aa054e49364b",
        pattern: "(?m)^func\\s+(?:\\([^)]+\\)\\s+)?(\\w+)\\s*[\\(\\[]",
        engine: "Rust regex",
        url: "https://github.com/nikolay-e/diffctx/blob/d9af5925a3a57b2c2104b1ab3ac61e38e2669a0d/crates/diffctx-native/src/render.rs#L184",
        dialect: "rust",
        native: Some(native_count_9),
        rust: Some(native_count_9),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 1654usize,
        id: "fbe4ac8413191277",
        pattern: "(?m)^    (?:\\x1b\\[[0-9;]*m)?#.+",
        engine: "Rust regex",
        url: "https://github.com/medialab/xan/blob/60a89e5e2644400dec0f227f0d75ef3962ef92ed/src/cmd/help.rs#L607",
        dialect: "rust",
        native: Some(native_count_10),
        rust: Some(native_count_10),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14784usize,
        id: "d06352a2c818c9ec",
        pattern: "\\b(\\d+(?:\\.\\d+)?)%",
        engine: "Rust regex",
        url: "https://github.com/Revolab-Sdn-Bhd/revo-norm/blob/7842f290a19ba3e0f35e8a8de40aad510454604d/revonorm-core/src/normalize.rs#L100",
        dialect: "rust",
        native: Some(native_count_11),
        rust: Some(native_count_11),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14098usize,
        id: "70aa1b2778e96330",
        pattern: "(?i)\\b((?:[A-Z0-9]+_)*(?:TOKEN|SECRET|PASSWORD|API_KEY|ACCESS_KEY|KEY)(?:_[A-Z0-9]+)*)\\s*=\\s*[^\\s;&]+",
        engine: "Rust regex",
        url: "https://github.com/unslothai/unsloth/blob/e1653bcd1da874466da48ee5360ff60fc10d7973/studio/src-tauri/src/diagnostics/redaction.rs#L143",
        dialect: "rust",
        native: Some(native_count_12),
        rust: Some(native_count_12),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14092usize,
        id: "96a30d27986fb764",
        pattern: "(?i)\\b([a-z][a-z0-9+.-]*://)[^/\\s:@]+(:[^/\\s@]*)?@",
        engine: "Rust regex",
        url: "https://github.com/unslothai/unsloth/blob/e1653bcd1da874466da48ee5360ff60fc10d7973/studio/src-tauri/src/diagnostics/redaction.rs#L112",
        dialect: "rust",
        native: Some(native_count_13),
        rust: Some(native_count_13),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 7696usize,
        id: "6cc47c813d1b5d04",
        pattern: "\\b(ey[a-zA-Z0-9]{17,}\\.ey[a-zA-Z0-9\\/\\\\_-]{17,}\\.(?:[a-zA-Z0-9\\/\\\\_-]{10,}={0,2})?)(?:['|\\\"|\\n|\\r|\\s|\\x60|;]|$)",
        engine: "Rust regex",
        url: "https://github.com/biomejs/biome/blob/e2fc03669886732ac9c768aa00f3ffae46241848/crates/biome_js_analyze/src/lint/security/no_secrets.rs#L195",
        dialect: "rust",
        native: Some(native_count_14),
        rust: Some(native_count_14),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14822usize,
        id: "837910b7650285cd",
        pattern: "(?i)\\b((?:Jalan|Lorong|Taman|Bukit|Kampung|Tingkat|Lintang|Pesisir|Persiaran|Lebuh|Medan|Lengkung|Halaman)\\s+)(?:\\S+\\s+)?([A-Za-z]*)(\\d+)\\s*/\\s*(\\d+)",
        engine: "Rust regex",
        url: "https://github.com/Revolab-Sdn-Bhd/revo-norm/blob/7842f290a19ba3e0f35e8a8de40aad510454604d/revonorm-core/src/entities.rs#L274",
        dialect: "rust",
        native: Some(native_count_15),
        rust: Some(native_count_15),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14330usize,
        id: "a9644ac4b4839aa5",
        pattern: "(?i)\\b(\\d+)(g|:|h)(\\d{1,2})(p|:|m)(\\d{1,2})(?:\\s*(giây|s|g))?\\b",
        engine: "Rust regex",
        url: "https://github.com/pnnbao97/sea-g2p/blob/ee2e80b0ac47f1d9403f5c5fd88ecd6265e4e6b1/src/lang/vi/datestime.rs#L76",
        dialect: "rust",
        native: Some(native_count_16),
        rust: Some(native_count_16),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14829usize,
        id: "1168922dc6b67076",
        pattern: "(?i)\\b(\\d{1,2}):(\\d{2})(?::(\\d{2}))?\\s*(am|pm|a\\.m\\.|p\\.m\\.|pagi|petang|siang|sore|malam|tengah\\s+hari)?",
        engine: "Rust regex",
        url: "https://github.com/Revolab-Sdn-Bhd/revo-norm/blob/7842f290a19ba3e0f35e8a8de40aad510454604d/revonorm-core/src/entities.rs#L642",
        dialect: "rust",
        native: Some(native_count_17),
        rust: Some(native_count_17),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14163usize,
        id: "35bed7f1befd9337",
        pattern: "(?i)\\b(fetch|nc|ncat|netcat|ftp|sftp|socat|httpie|xh)\\b[^\\n]*?\\b((?:[a-zA-Z0-9](?:[a-zA-Z0-9\\-]*[a-zA-Z0-9])?\\.)+[a-zA-Z]{2,})\\b",
        engine: "Rust regex",
        url: "https://github.com/aaif-goose/goose/blob/8ae4e4ba02836529790f47109b8785e8b42843a7/crates/goose/src/security/egress_inspector.rs#L145",
        dialect: "rust",
        native: Some(native_count_18),
        rust: Some(native_count_18),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14593usize,
        id: "e2c0eb22278bfe7f",
        pattern: "(?i)\\b\\d+\\s+ST\\.?\\s+(?:[A-Z0-9.'-]+\\s+){0,6}(?:RD|ROAD|AVE(?:NUE)?|BLVD|BOULEVARD|DR(?:IVE)?|LANE|LN|COURT|CT|CIRCLE|CIR|PKWY|PARKWAY)\\b\\.?(?:\\s+(?:EAST|WEST|NORTH|SOUTH|E|W|N|S)\\b)?",
        engine: "Rust regex",
        url: "https://github.com/Endle/beanbeaver-core/blob/9e5ec225c24611bb62ad28c8a8ba47ae05da3628/crates/receipt-core/src/merchant_details.rs#L121",
        dialect: "rust",
        native: Some(native_count_19),
        rust: Some(native_count_19),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14592usize,
        id: "8aca65354046a64f",
        pattern: "(?i)\\b\\d+[A-Z-]*\\s+(?:(?:HWY|HIGHWAY)\\s+\\d+[A-Z-]*\\b|(?:[A-Z0-9.'-]+\\s+){0,8}(?:ST(?:REET)?|RD|ROAD|AVE(?:NUE)?|BLVD|BOULEVARD|DR(?:IVE)?|LANE|LN|COURT|CT|CIRCLE|CIR|PKWY|PARKWAY)\\b\\.?)(?:\\s+(?:EAST|WEST|NORTH|SOUTH|E|W|N|S)\\b)?",
        engine: "Rust regex",
        url: "https://github.com/Endle/beanbeaver-core/blob/9e5ec225c24611bb62ad28c8a8ba47ae05da3628/crates/receipt-core/src/merchant_details.rs#L111",
        dialect: "rust",
        native: Some(native_count_20),
        rust: Some(native_count_20),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14787usize,
        id: "0f5f34e1dd3375f9",
        pattern: "\\b\\d{1,3}(?:,\\d{3})+\\b",
        engine: "Rust regex",
        url: "https://github.com/Revolab-Sdn-Bhd/revo-norm/blob/7842f290a19ba3e0f35e8a8de40aad510454604d/revonorm-core/src/normalize.rs#L105",
        dialect: "rust",
        native: Some(native_count_21),
        rust: Some(native_count_21),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14584usize,
        id: "a5b46fbb34f34772",
        pattern: "\\b\\d{5}(?:-\\d{4})?\\b",
        engine: "Rust regex",
        url: "https://github.com/Endle/beanbeaver-core/blob/9e5ec225c24611bb62ad28c8a8ba47ae05da3628/crates/receipt-core/src/merchant_details.rs#L36",
        dialect: "rust",
        native: Some(native_count_22),
        rust: Some(native_count_22),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14378usize,
        id: "331d9901c5632bf4",
        pattern: "\\b(?:public\\s+|internal\\s+|private\\s+|fileprivate\\s+|open\\s+|final\\s+|static\\s+|class\\s+)*\\b(?:struct|class|actor|enum|protocol|extension|typealias)\\s+([A-Za-z_][A-Za-z0-9_]*)",
        engine: "Rust regex",
        url: "https://github.com/jonathanong/no-mistakes/blob/e691b8cfed84cae682b0713e9299157201cc0557/crates/no-mistakes/src/codebase/swift/source/patterns.rs#L22",
        dialect: "rust",
        native: Some(native_count_23),
        rust: Some(native_count_23),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14379usize,
        id: "56483ab5efd6d9c3",
        pattern: "\\b(?:static\\s+|class\\s+)?func\\s+([A-Za-z_][A-Za-z0-9_]*)",
        engine: "Rust regex",
        url: "https://github.com/jonathanong/no-mistakes/blob/e691b8cfed84cae682b0713e9299157201cc0557/crates/no-mistakes/src/codebase/swift/source/patterns.rs#L29",
        dialect: "rust",
        native: Some(native_count_24),
        rust: Some(native_count_24),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14380usize,
        id: "8b942504aac84faf",
        pattern: "\\b(?:static\\s+|class\\s+)?(?:let|var)\\s+([A-Za-z_][A-Za-z0-9_]*)",
        engine: "Rust regex",
        url: "https://github.com/jonathanong/no-mistakes/blob/e691b8cfed84cae682b0713e9299157201cc0557/crates/no-mistakes/src/codebase/swift/source/patterns.rs#L36",
        dialect: "rust",
        native: Some(native_count_25),
        rust: Some(native_count_25),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14587usize,
        id: "7725d3653e4ec8e7",
        pattern: "(?i)\\bSTORE\\s*(?:#|NO\\.?|NUMBER|:)?\\s*([A-Z0-9-]{3,})\\b",
        engine: "Rust regex",
        url: "https://github.com/Endle/beanbeaver-core/blob/9e5ec225c24611bb62ad28c8a8ba47ae05da3628/crates/receipt-core/src/merchant_details.rs#L76",
        dialect: "rust",
        native: Some(native_count_26),
        rust: Some(native_count_26),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14821usize,
        id: "e0789f9cd51cfdf5",
        pattern: "(?i)\\b(?:Jalan|Lorong|Taman|Bukit|Kampung|Tingkat|Lintang|Pesisir|Persiaran|Lebuh|Medan|Lengkung|Halaman)\\s+(?:\\S+\\s+)?(\\d+)\\s*/\\s*(\\d+)\\b|\\b(?:Jalan|Lorong|Taman|Bukit|Kampung|Tingkat|Lintang|Pesisir|Persiaran|Lebuh|Medan|Lengkung|Halaman)\\s+([A-Za-z]*\\d+)\\s*/\\s*(\\d+)\\b",
        engine: "Rust regex",
        url: "https://github.com/Revolab-Sdn-Bhd/revo-norm/blob/7842f290a19ba3e0f35e8a8de40aad510454604d/revonorm-core/src/entities.rs#L129",
        dialect: "rust",
        native: Some(native_count_27),
        rust: Some(native_count_27),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14653usize,
        id: "a9bacb464bced105",
        pattern: "(?i)pts_time:([0-9]+(?:\\.[0-9]+)?).*?\\btype:\\s*([IPB])\\b",
        engine: "Rust regex",
        url: "https://github.com/a-kowalenko/AeroTandemStudio-v2/blob/fdfa0028bb0dfe73742d6244b949984969bed9c9/src-tauri/src/video/concat.rs#L40",
        dialect: "rust",
        native: Some(native_count_28),
        rust: Some(native_count_28),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 5447usize,
        id: "99fbad45b77963d6",
        pattern: "[-_]v?\\d+(\\.\\d+)*(-[a-zA-Z0-9]+(\\.\\d+)?)?$",
        engine: "Rust regex",
        url: "https://github.com/jdx/mise/blob/1b78447a2850cd245dcf1636ebd699fc09cdc989/src/backend/static_helpers.rs#L21",
        dialect: "rust",
        native: Some(native_count_29),
        rust: Some(native_count_29),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14136usize,
        id: "8c4e4be3ccad7dab",
        pattern: "(?i)(~|\\b[a-z]:|[\\w.*-]+)?[/\\\\][/\\\\\\w.*-]*",
        engine: "Rust regex",
        url: "https://github.com/warpdotdev/warp/blob/066ec71b736fc3755e29f58f733deadbdac3d1af/crates/warp_core/src/semantic_selection/mod.rs#L80",
        dialect: "rust",
        native: Some(native_count_30),
        rust: Some(native_count_30),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14286usize,
        id: "39ace3d6f7090ebe",
        pattern: "-v\\d+(:\\d+)?$",
        engine: "Rust regex",
        url: "https://github.com/aaif-goose/goose/blob/8ae4e4ba02836529790f47109b8785e8b42843a7/crates/goose/src/providers/formats/bedrock.rs#L30",
        dialect: "rust",
        native: Some(native_count_31),
        rust: Some(native_count_31),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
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
    fn setup_native_249cb640f11ae94e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_249CB640F11AE94E,
        GROUP_NAME,
        "count_rust_m_s_export_s_249cb640f11ae94e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_249cb640f11ae94e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_249cb640f11ae94e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_249cb640f11ae94e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_249cb640f11ae94e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_249cb640f11ae94e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_249cb640f11ae94e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_249cb640f11ae94e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_249cb640f11ae94e)]
    #[bench::space_run(args = (8usize), setup = setup_native_249cb640f11ae94e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_249cb640f11ae94e)]
    #[bench::alternating(args = (10usize), setup = setup_native_249cb640f11ae94e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_249cb640f11ae94e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_249cb640f11ae94e)]
    fn native_249cb640f11ae94e(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_249cb640f11ae94e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_249cb640f11ae94e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_249CB640F11AE94E,
        GROUP_NAME,
        "count_rust_m_s_export_s_249cb640f11ae94e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_249cb640f11ae94e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_249cb640f11ae94e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_249cb640f11ae94e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_249cb640f11ae94e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_249cb640f11ae94e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_249cb640f11ae94e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_249cb640f11ae94e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_249cb640f11ae94e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_249cb640f11ae94e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_249cb640f11ae94e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_249cb640f11ae94e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_249cb640f11ae94e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_249cb640f11ae94e)]
    fn reference_249cb640f11ae94e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_249cb640f11ae94e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7811072a76a0967f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7811072A76A0967F,
        GROUP_NAME,
        "count_rust_m_s_pub_s_7811072a76a0967f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7811072a76a0967f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7811072a76a0967f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7811072a76a0967f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7811072a76a0967f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7811072a76a0967f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7811072a76a0967f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7811072a76a0967f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7811072a76a0967f)]
    #[bench::space_run(args = (8usize), setup = setup_native_7811072a76a0967f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7811072a76a0967f)]
    #[bench::alternating(args = (10usize), setup = setup_native_7811072a76a0967f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7811072a76a0967f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7811072a76a0967f)]
    fn native_7811072a76a0967f(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7811072a76a0967f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7811072a76a0967f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7811072A76A0967F,
        GROUP_NAME,
        "count_rust_m_s_pub_s_7811072a76a0967f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7811072a76a0967f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7811072a76a0967f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7811072a76a0967f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7811072a76a0967f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7811072a76a0967f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7811072a76a0967f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7811072a76a0967f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7811072a76a0967f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7811072a76a0967f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7811072a76a0967f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7811072a76a0967f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7811072a76a0967f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7811072a76a0967f)]
    fn reference_7811072a76a0967f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7811072a76a0967f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8dc6eaab626cde7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8DC6EAAB626CDE7C,
        GROUP_NAME,
        "count_rust_m_s_pub_s_8dc6eaab626cde7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8dc6eaab626cde7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8dc6eaab626cde7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8dc6eaab626cde7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8dc6eaab626cde7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8dc6eaab626cde7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8dc6eaab626cde7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8dc6eaab626cde7c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8dc6eaab626cde7c)]
    #[bench::space_run(args = (8usize), setup = setup_native_8dc6eaab626cde7c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8dc6eaab626cde7c)]
    #[bench::alternating(args = (10usize), setup = setup_native_8dc6eaab626cde7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8dc6eaab626cde7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8dc6eaab626cde7c)]
    fn native_8dc6eaab626cde7c(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8dc6eaab626cde7c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8dc6eaab626cde7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8DC6EAAB626CDE7C,
        GROUP_NAME,
        "count_rust_m_s_pub_s_8dc6eaab626cde7c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8dc6eaab626cde7c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8dc6eaab626cde7c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8dc6eaab626cde7c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8dc6eaab626cde7c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8dc6eaab626cde7c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8dc6eaab626cde7c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8dc6eaab626cde7c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8dc6eaab626cde7c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8dc6eaab626cde7c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8dc6eaab626cde7c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8dc6eaab626cde7c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8dc6eaab626cde7c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8dc6eaab626cde7c)]
    fn reference_8dc6eaab626cde7c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8dc6eaab626cde7c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a3689fdb412b81d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A3689FDB412B81D5,
        GROUP_NAME,
        "count_rust_m_s_export_s_a3689fdb412b81d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a3689fdb412b81d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a3689fdb412b81d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a3689fdb412b81d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a3689fdb412b81d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a3689fdb412b81d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a3689fdb412b81d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a3689fdb412b81d5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a3689fdb412b81d5)]
    #[bench::space_run(args = (8usize), setup = setup_native_a3689fdb412b81d5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a3689fdb412b81d5)]
    #[bench::alternating(args = (10usize), setup = setup_native_a3689fdb412b81d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a3689fdb412b81d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a3689fdb412b81d5)]
    fn native_a3689fdb412b81d5(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a3689fdb412b81d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a3689fdb412b81d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A3689FDB412B81D5,
        GROUP_NAME,
        "count_rust_m_s_export_s_a3689fdb412b81d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a3689fdb412b81d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a3689fdb412b81d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a3689fdb412b81d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a3689fdb412b81d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a3689fdb412b81d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a3689fdb412b81d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a3689fdb412b81d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a3689fdb412b81d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a3689fdb412b81d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a3689fdb412b81d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a3689fdb412b81d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a3689fdb412b81d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a3689fdb412b81d5)]
    fn reference_a3689fdb412b81d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a3689fdb412b81d5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d126dcbf64ccfb77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D126DCBF64CCFB77,
        GROUP_NAME,
        "count_rust_m_s_pub_s_d126dcbf64ccfb77"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d126dcbf64ccfb77)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d126dcbf64ccfb77)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d126dcbf64ccfb77)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d126dcbf64ccfb77)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d126dcbf64ccfb77)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d126dcbf64ccfb77)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d126dcbf64ccfb77)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d126dcbf64ccfb77)]
    #[bench::space_run(args = (8usize), setup = setup_native_d126dcbf64ccfb77)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d126dcbf64ccfb77)]
    #[bench::alternating(args = (10usize), setup = setup_native_d126dcbf64ccfb77)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d126dcbf64ccfb77)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d126dcbf64ccfb77)]
    fn native_d126dcbf64ccfb77(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d126dcbf64ccfb77"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d126dcbf64ccfb77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D126DCBF64CCFB77,
        GROUP_NAME,
        "count_rust_m_s_pub_s_d126dcbf64ccfb77"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d126dcbf64ccfb77)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d126dcbf64ccfb77)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d126dcbf64ccfb77)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d126dcbf64ccfb77)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d126dcbf64ccfb77)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d126dcbf64ccfb77)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d126dcbf64ccfb77)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d126dcbf64ccfb77)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d126dcbf64ccfb77)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d126dcbf64ccfb77)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d126dcbf64ccfb77)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d126dcbf64ccfb77)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d126dcbf64ccfb77)]
    fn reference_d126dcbf64ccfb77(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d126dcbf64ccfb77"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bf08ab33fc4824a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BF08AB33FC4824A5,
        GROUP_NAME,
        "count_rust_m_s_async_s_bf08ab33fc4824a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bf08ab33fc4824a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bf08ab33fc4824a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bf08ab33fc4824a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bf08ab33fc4824a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bf08ab33fc4824a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bf08ab33fc4824a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bf08ab33fc4824a5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bf08ab33fc4824a5)]
    #[bench::space_run(args = (8usize), setup = setup_native_bf08ab33fc4824a5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bf08ab33fc4824a5)]
    #[bench::alternating(args = (10usize), setup = setup_native_bf08ab33fc4824a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bf08ab33fc4824a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bf08ab33fc4824a5)]
    fn native_bf08ab33fc4824a5(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bf08ab33fc4824a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bf08ab33fc4824a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BF08AB33FC4824A5,
        GROUP_NAME,
        "count_rust_m_s_async_s_bf08ab33fc4824a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bf08ab33fc4824a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bf08ab33fc4824a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bf08ab33fc4824a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bf08ab33fc4824a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bf08ab33fc4824a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bf08ab33fc4824a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bf08ab33fc4824a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bf08ab33fc4824a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bf08ab33fc4824a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bf08ab33fc4824a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bf08ab33fc4824a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bf08ab33fc4824a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bf08ab33fc4824a5)]
    fn reference_bf08ab33fc4824a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bf08ab33fc4824a5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_df29f1506d29605d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DF29F1506D29605D,
        GROUP_NAME,
        "count_rust_m_s_export_s_df29f1506d29605d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_df29f1506d29605d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_df29f1506d29605d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_df29f1506d29605d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_df29f1506d29605d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_df29f1506d29605d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_df29f1506d29605d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_df29f1506d29605d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_df29f1506d29605d)]
    #[bench::space_run(args = (8usize), setup = setup_native_df29f1506d29605d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_df29f1506d29605d)]
    #[bench::alternating(args = (10usize), setup = setup_native_df29f1506d29605d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_df29f1506d29605d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_df29f1506d29605d)]
    fn native_df29f1506d29605d(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_df29f1506d29605d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df29f1506d29605d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF29F1506D29605D,
        GROUP_NAME,
        "count_rust_m_s_export_s_df29f1506d29605d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df29f1506d29605d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df29f1506d29605d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df29f1506d29605d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df29f1506d29605d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df29f1506d29605d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df29f1506d29605d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df29f1506d29605d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df29f1506d29605d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df29f1506d29605d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df29f1506d29605d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df29f1506d29605d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df29f1506d29605d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df29f1506d29605d)]
    fn reference_df29f1506d29605d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df29f1506d29605d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aa08dc930d3d294b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AA08DC930D3D294B,
        GROUP_NAME,
        "count_rust_m_s_import_s_aa08dc930d3d294b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aa08dc930d3d294b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aa08dc930d3d294b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aa08dc930d3d294b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aa08dc930d3d294b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aa08dc930d3d294b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aa08dc930d3d294b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aa08dc930d3d294b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aa08dc930d3d294b)]
    #[bench::space_run(args = (8usize), setup = setup_native_aa08dc930d3d294b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aa08dc930d3d294b)]
    #[bench::alternating(args = (10usize), setup = setup_native_aa08dc930d3d294b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aa08dc930d3d294b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aa08dc930d3d294b)]
    fn native_aa08dc930d3d294b(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aa08dc930d3d294b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aa08dc930d3d294b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AA08DC930D3D294B,
        GROUP_NAME,
        "count_rust_m_s_import_s_aa08dc930d3d294b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aa08dc930d3d294b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aa08dc930d3d294b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aa08dc930d3d294b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aa08dc930d3d294b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aa08dc930d3d294b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aa08dc930d3d294b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aa08dc930d3d294b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aa08dc930d3d294b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aa08dc930d3d294b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aa08dc930d3d294b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aa08dc930d3d294b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aa08dc930d3d294b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aa08dc930d3d294b)]
    fn reference_aa08dc930d3d294b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aa08dc930d3d294b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_132da000ef97b2f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_132DA000EF97B2F6,
        GROUP_NAME,
        "count_rust_m_s_impl_s_132da000ef97b2f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_132da000ef97b2f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_132da000ef97b2f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_132da000ef97b2f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_132da000ef97b2f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_132da000ef97b2f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_132da000ef97b2f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_132da000ef97b2f6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_132da000ef97b2f6)]
    #[bench::space_run(args = (8usize), setup = setup_native_132da000ef97b2f6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_132da000ef97b2f6)]
    #[bench::alternating(args = (10usize), setup = setup_native_132da000ef97b2f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_132da000ef97b2f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_132da000ef97b2f6)]
    fn native_132da000ef97b2f6(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_132da000ef97b2f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_132da000ef97b2f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_132DA000EF97B2F6,
        GROUP_NAME,
        "count_rust_m_s_impl_s_132da000ef97b2f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_132da000ef97b2f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_132da000ef97b2f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_132da000ef97b2f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_132da000ef97b2f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_132da000ef97b2f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_132da000ef97b2f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_132da000ef97b2f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_132da000ef97b2f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_132da000ef97b2f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_132da000ef97b2f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_132da000ef97b2f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_132da000ef97b2f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_132da000ef97b2f6)]
    fn reference_132da000ef97b2f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_132da000ef97b2f6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7c76aa054e49364b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7C76AA054E49364B,
        GROUP_NAME,
        "count_rust_m_func_s_s_7c76aa054e49364b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7c76aa054e49364b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7c76aa054e49364b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7c76aa054e49364b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7c76aa054e49364b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7c76aa054e49364b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7c76aa054e49364b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7c76aa054e49364b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7c76aa054e49364b)]
    #[bench::space_run(args = (8usize), setup = setup_native_7c76aa054e49364b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7c76aa054e49364b)]
    #[bench::alternating(args = (10usize), setup = setup_native_7c76aa054e49364b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7c76aa054e49364b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7c76aa054e49364b)]
    fn native_7c76aa054e49364b(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7c76aa054e49364b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7c76aa054e49364b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7C76AA054E49364B,
        GROUP_NAME,
        "count_rust_m_func_s_s_7c76aa054e49364b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7c76aa054e49364b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7c76aa054e49364b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7c76aa054e49364b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7c76aa054e49364b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7c76aa054e49364b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7c76aa054e49364b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7c76aa054e49364b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7c76aa054e49364b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7c76aa054e49364b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7c76aa054e49364b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7c76aa054e49364b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7c76aa054e49364b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7c76aa054e49364b)]
    fn reference_7c76aa054e49364b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7c76aa054e49364b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fbe4ac8413191277(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FBE4AC8413191277,
        GROUP_NAME,
        "count_rust_m_x1b_0_9_fbe4ac8413191277"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fbe4ac8413191277)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fbe4ac8413191277)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fbe4ac8413191277)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fbe4ac8413191277)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fbe4ac8413191277)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fbe4ac8413191277)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fbe4ac8413191277)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fbe4ac8413191277)]
    #[bench::space_run(args = (8usize), setup = setup_native_fbe4ac8413191277)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fbe4ac8413191277)]
    #[bench::alternating(args = (10usize), setup = setup_native_fbe4ac8413191277)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fbe4ac8413191277)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fbe4ac8413191277)]
    fn native_fbe4ac8413191277(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fbe4ac8413191277"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fbe4ac8413191277(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FBE4AC8413191277,
        GROUP_NAME,
        "count_rust_m_x1b_0_9_fbe4ac8413191277"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fbe4ac8413191277)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fbe4ac8413191277)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fbe4ac8413191277)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fbe4ac8413191277)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fbe4ac8413191277)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fbe4ac8413191277)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fbe4ac8413191277)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fbe4ac8413191277)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fbe4ac8413191277)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fbe4ac8413191277)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fbe4ac8413191277)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fbe4ac8413191277)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fbe4ac8413191277)]
    fn reference_fbe4ac8413191277(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fbe4ac8413191277"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d06352a2c818c9ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D06352A2C818C9EC,
        GROUP_NAME,
        "count_rust_b_d_d_d06352a2c818c9ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d06352a2c818c9ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d06352a2c818c9ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d06352a2c818c9ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d06352a2c818c9ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d06352a2c818c9ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d06352a2c818c9ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d06352a2c818c9ec)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d06352a2c818c9ec)]
    #[bench::space_run(args = (8usize), setup = setup_native_d06352a2c818c9ec)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d06352a2c818c9ec)]
    #[bench::alternating(args = (10usize), setup = setup_native_d06352a2c818c9ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d06352a2c818c9ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d06352a2c818c9ec)]
    fn native_d06352a2c818c9ec(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d06352a2c818c9ec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d06352a2c818c9ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D06352A2C818C9EC,
        GROUP_NAME,
        "count_rust_b_d_d_d06352a2c818c9ec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d06352a2c818c9ec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d06352a2c818c9ec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d06352a2c818c9ec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d06352a2c818c9ec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d06352a2c818c9ec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d06352a2c818c9ec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d06352a2c818c9ec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d06352a2c818c9ec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d06352a2c818c9ec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d06352a2c818c9ec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d06352a2c818c9ec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d06352a2c818c9ec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d06352a2c818c9ec)]
    fn reference_d06352a2c818c9ec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d06352a2c818c9ec"
        );
        std::hint::black_box(result)
    }
    fn setup_native_70aa1b2778e96330(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_70AA1B2778E96330,
        GROUP_NAME,
        "count_rust_i_b_a_z0_70aa1b2778e96330"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_70aa1b2778e96330)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_70aa1b2778e96330)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_70aa1b2778e96330)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_70aa1b2778e96330)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_70aa1b2778e96330)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_70aa1b2778e96330)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_70aa1b2778e96330)]
    #[bench::zero_run(args = (7usize), setup = setup_native_70aa1b2778e96330)]
    #[bench::space_run(args = (8usize), setup = setup_native_70aa1b2778e96330)]
    #[bench::newline_run(args = (9usize), setup = setup_native_70aa1b2778e96330)]
    #[bench::alternating(args = (10usize), setup = setup_native_70aa1b2778e96330)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_70aa1b2778e96330)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_70aa1b2778e96330)]
    fn native_70aa1b2778e96330(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_70aa1b2778e96330"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_70aa1b2778e96330(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_70AA1B2778E96330,
        GROUP_NAME,
        "count_rust_i_b_a_z0_70aa1b2778e96330"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_70aa1b2778e96330)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_70aa1b2778e96330)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_70aa1b2778e96330)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_70aa1b2778e96330)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_70aa1b2778e96330)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_70aa1b2778e96330)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_70aa1b2778e96330)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_70aa1b2778e96330)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_70aa1b2778e96330)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_70aa1b2778e96330)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_70aa1b2778e96330)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_70aa1b2778e96330)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_70aa1b2778e96330)]
    fn reference_70aa1b2778e96330(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_70aa1b2778e96330"
        );
        std::hint::black_box(result)
    }
    fn setup_native_96a30d27986fb764(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_96A30D27986FB764,
        GROUP_NAME,
        "count_rust_i_b_a_z_96a30d27986fb764"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_96a30d27986fb764)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_96a30d27986fb764)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_96a30d27986fb764)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_96a30d27986fb764)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_96a30d27986fb764)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_96a30d27986fb764)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_96a30d27986fb764)]
    #[bench::zero_run(args = (7usize), setup = setup_native_96a30d27986fb764)]
    #[bench::space_run(args = (8usize), setup = setup_native_96a30d27986fb764)]
    #[bench::newline_run(args = (9usize), setup = setup_native_96a30d27986fb764)]
    #[bench::alternating(args = (10usize), setup = setup_native_96a30d27986fb764)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_96a30d27986fb764)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_96a30d27986fb764)]
    fn native_96a30d27986fb764(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_96a30d27986fb764"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_96a30d27986fb764(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_96A30D27986FB764,
        GROUP_NAME,
        "count_rust_i_b_a_z_96a30d27986fb764"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_96a30d27986fb764)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_96a30d27986fb764)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_96a30d27986fb764)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_96a30d27986fb764)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_96a30d27986fb764)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_96a30d27986fb764)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_96a30d27986fb764)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_96a30d27986fb764)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_96a30d27986fb764)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_96a30d27986fb764)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_96a30d27986fb764)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_96a30d27986fb764)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_96a30d27986fb764)]
    fn reference_96a30d27986fb764(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_96a30d27986fb764"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6cc47c813d1b5d04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6CC47C813D1B5D04,
        GROUP_NAME,
        "count_rust_b_ey_a_za_6cc47c813d1b5d04"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6cc47c813d1b5d04)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6cc47c813d1b5d04)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6cc47c813d1b5d04)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6cc47c813d1b5d04)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6cc47c813d1b5d04)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6cc47c813d1b5d04)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6cc47c813d1b5d04)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6cc47c813d1b5d04)]
    #[bench::space_run(args = (8usize), setup = setup_native_6cc47c813d1b5d04)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6cc47c813d1b5d04)]
    #[bench::alternating(args = (10usize), setup = setup_native_6cc47c813d1b5d04)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6cc47c813d1b5d04)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6cc47c813d1b5d04)]
    fn native_6cc47c813d1b5d04(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6cc47c813d1b5d04"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6cc47c813d1b5d04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6CC47C813D1B5D04,
        GROUP_NAME,
        "count_rust_b_ey_a_za_6cc47c813d1b5d04"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6cc47c813d1b5d04)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6cc47c813d1b5d04)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6cc47c813d1b5d04)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6cc47c813d1b5d04)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6cc47c813d1b5d04)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6cc47c813d1b5d04)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6cc47c813d1b5d04)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6cc47c813d1b5d04)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6cc47c813d1b5d04)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6cc47c813d1b5d04)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6cc47c813d1b5d04)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6cc47c813d1b5d04)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6cc47c813d1b5d04)]
    fn reference_6cc47c813d1b5d04(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6cc47c813d1b5d04"
        );
        std::hint::black_box(result)
    }
    fn setup_native_837910b7650285cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_837910B7650285CD,
        GROUP_NAME,
        "count_rust_i_b_jalan_lorong_837910b7650285cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_837910b7650285cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_837910b7650285cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_837910b7650285cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_837910b7650285cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_837910b7650285cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_837910b7650285cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_837910b7650285cd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_837910b7650285cd)]
    #[bench::space_run(args = (8usize), setup = setup_native_837910b7650285cd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_837910b7650285cd)]
    #[bench::alternating(args = (10usize), setup = setup_native_837910b7650285cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_837910b7650285cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_837910b7650285cd)]
    fn native_837910b7650285cd(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_837910b7650285cd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_837910b7650285cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_837910B7650285CD,
        GROUP_NAME,
        "count_rust_i_b_jalan_lorong_837910b7650285cd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_837910b7650285cd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_837910b7650285cd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_837910b7650285cd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_837910b7650285cd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_837910b7650285cd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_837910b7650285cd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_837910b7650285cd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_837910b7650285cd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_837910b7650285cd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_837910b7650285cd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_837910b7650285cd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_837910b7650285cd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_837910b7650285cd)]
    fn reference_837910b7650285cd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_837910b7650285cd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a9644ac4b4839aa5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A9644AC4B4839AA5,
        GROUP_NAME,
        "count_rust_i_b_d_g_a9644ac4b4839aa5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a9644ac4b4839aa5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a9644ac4b4839aa5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a9644ac4b4839aa5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a9644ac4b4839aa5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a9644ac4b4839aa5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a9644ac4b4839aa5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a9644ac4b4839aa5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a9644ac4b4839aa5)]
    #[bench::space_run(args = (8usize), setup = setup_native_a9644ac4b4839aa5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a9644ac4b4839aa5)]
    #[bench::alternating(args = (10usize), setup = setup_native_a9644ac4b4839aa5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a9644ac4b4839aa5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a9644ac4b4839aa5)]
    fn native_a9644ac4b4839aa5(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a9644ac4b4839aa5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a9644ac4b4839aa5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A9644AC4B4839AA5,
        GROUP_NAME,
        "count_rust_i_b_d_g_a9644ac4b4839aa5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a9644ac4b4839aa5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a9644ac4b4839aa5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a9644ac4b4839aa5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a9644ac4b4839aa5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a9644ac4b4839aa5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a9644ac4b4839aa5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a9644ac4b4839aa5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a9644ac4b4839aa5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a9644ac4b4839aa5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a9644ac4b4839aa5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a9644ac4b4839aa5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a9644ac4b4839aa5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a9644ac4b4839aa5)]
    fn reference_a9644ac4b4839aa5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a9644ac4b4839aa5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1168922dc6b67076(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1168922DC6B67076,
        GROUP_NAME,
        "count_rust_i_b_d_1_1168922dc6b67076"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1168922dc6b67076)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1168922dc6b67076)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1168922dc6b67076)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1168922dc6b67076)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1168922dc6b67076)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1168922dc6b67076)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1168922dc6b67076)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1168922dc6b67076)]
    #[bench::space_run(args = (8usize), setup = setup_native_1168922dc6b67076)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1168922dc6b67076)]
    #[bench::alternating(args = (10usize), setup = setup_native_1168922dc6b67076)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1168922dc6b67076)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1168922dc6b67076)]
    fn native_1168922dc6b67076(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1168922dc6b67076"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1168922dc6b67076(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1168922DC6B67076,
        GROUP_NAME,
        "count_rust_i_b_d_1_1168922dc6b67076"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1168922dc6b67076)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1168922dc6b67076)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1168922dc6b67076)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1168922dc6b67076)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1168922dc6b67076)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1168922dc6b67076)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1168922dc6b67076)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1168922dc6b67076)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1168922dc6b67076)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1168922dc6b67076)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1168922dc6b67076)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1168922dc6b67076)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1168922dc6b67076)]
    fn reference_1168922dc6b67076(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1168922dc6b67076"
        );
        std::hint::black_box(result)
    }
    fn setup_native_35bed7f1befd9337(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_35BED7F1BEFD9337,
        GROUP_NAME,
        "count_rust_i_b_fetch_nc_35bed7f1befd9337"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_35bed7f1befd9337)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_35bed7f1befd9337)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_35bed7f1befd9337)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_35bed7f1befd9337)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_35bed7f1befd9337)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_35bed7f1befd9337)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_35bed7f1befd9337)]
    #[bench::zero_run(args = (7usize), setup = setup_native_35bed7f1befd9337)]
    #[bench::space_run(args = (8usize), setup = setup_native_35bed7f1befd9337)]
    #[bench::newline_run(args = (9usize), setup = setup_native_35bed7f1befd9337)]
    #[bench::alternating(args = (10usize), setup = setup_native_35bed7f1befd9337)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_35bed7f1befd9337)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_35bed7f1befd9337)]
    fn native_35bed7f1befd9337(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_35bed7f1befd9337"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_35bed7f1befd9337(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_35BED7F1BEFD9337,
        GROUP_NAME,
        "count_rust_i_b_fetch_nc_35bed7f1befd9337"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_35bed7f1befd9337)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_35bed7f1befd9337)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_35bed7f1befd9337)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_35bed7f1befd9337)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_35bed7f1befd9337)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_35bed7f1befd9337)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_35bed7f1befd9337)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_35bed7f1befd9337)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_35bed7f1befd9337)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_35bed7f1befd9337)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_35bed7f1befd9337)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_35bed7f1befd9337)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_35bed7f1befd9337)]
    fn reference_35bed7f1befd9337(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_35bed7f1befd9337"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e2c0eb22278bfe7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E2C0EB22278BFE7F,
        GROUP_NAME,
        "count_rust_i_b_d_s_e2c0eb22278bfe7f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e2c0eb22278bfe7f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e2c0eb22278bfe7f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e2c0eb22278bfe7f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e2c0eb22278bfe7f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e2c0eb22278bfe7f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e2c0eb22278bfe7f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e2c0eb22278bfe7f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e2c0eb22278bfe7f)]
    #[bench::space_run(args = (8usize), setup = setup_native_e2c0eb22278bfe7f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e2c0eb22278bfe7f)]
    #[bench::alternating(args = (10usize), setup = setup_native_e2c0eb22278bfe7f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e2c0eb22278bfe7f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e2c0eb22278bfe7f)]
    fn native_e2c0eb22278bfe7f(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e2c0eb22278bfe7f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e2c0eb22278bfe7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E2C0EB22278BFE7F,
        GROUP_NAME,
        "count_rust_i_b_d_s_e2c0eb22278bfe7f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e2c0eb22278bfe7f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e2c0eb22278bfe7f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e2c0eb22278bfe7f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e2c0eb22278bfe7f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e2c0eb22278bfe7f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e2c0eb22278bfe7f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e2c0eb22278bfe7f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e2c0eb22278bfe7f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e2c0eb22278bfe7f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e2c0eb22278bfe7f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e2c0eb22278bfe7f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e2c0eb22278bfe7f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e2c0eb22278bfe7f)]
    fn reference_e2c0eb22278bfe7f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e2c0eb22278bfe7f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8aca65354046a64f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8ACA65354046A64F,
        GROUP_NAME,
        "count_rust_i_b_d_a_8aca65354046a64f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8aca65354046a64f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8aca65354046a64f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8aca65354046a64f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8aca65354046a64f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8aca65354046a64f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8aca65354046a64f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8aca65354046a64f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8aca65354046a64f)]
    #[bench::space_run(args = (8usize), setup = setup_native_8aca65354046a64f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8aca65354046a64f)]
    #[bench::alternating(args = (10usize), setup = setup_native_8aca65354046a64f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8aca65354046a64f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8aca65354046a64f)]
    fn native_8aca65354046a64f(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8aca65354046a64f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8aca65354046a64f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8ACA65354046A64F,
        GROUP_NAME,
        "count_rust_i_b_d_a_8aca65354046a64f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8aca65354046a64f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8aca65354046a64f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8aca65354046a64f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8aca65354046a64f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8aca65354046a64f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8aca65354046a64f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8aca65354046a64f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8aca65354046a64f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8aca65354046a64f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8aca65354046a64f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8aca65354046a64f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8aca65354046a64f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8aca65354046a64f)]
    fn reference_8aca65354046a64f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8aca65354046a64f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0f5f34e1dd3375f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0F5F34E1DD3375F9,
        GROUP_NAME,
        "count_rust_b_d_1_3_0f5f34e1dd3375f9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0f5f34e1dd3375f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0f5f34e1dd3375f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0f5f34e1dd3375f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0f5f34e1dd3375f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0f5f34e1dd3375f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0f5f34e1dd3375f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0f5f34e1dd3375f9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0f5f34e1dd3375f9)]
    #[bench::space_run(args = (8usize), setup = setup_native_0f5f34e1dd3375f9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0f5f34e1dd3375f9)]
    #[bench::alternating(args = (10usize), setup = setup_native_0f5f34e1dd3375f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0f5f34e1dd3375f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0f5f34e1dd3375f9)]
    fn native_0f5f34e1dd3375f9(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0f5f34e1dd3375f9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f5f34e1dd3375f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F5F34E1DD3375F9,
        GROUP_NAME,
        "count_rust_b_d_1_3_0f5f34e1dd3375f9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f5f34e1dd3375f9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f5f34e1dd3375f9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f5f34e1dd3375f9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f5f34e1dd3375f9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f5f34e1dd3375f9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f5f34e1dd3375f9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f5f34e1dd3375f9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f5f34e1dd3375f9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f5f34e1dd3375f9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f5f34e1dd3375f9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f5f34e1dd3375f9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f5f34e1dd3375f9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f5f34e1dd3375f9)]
    fn reference_0f5f34e1dd3375f9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f5f34e1dd3375f9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a5b46fbb34f34772(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A5B46FBB34F34772,
        GROUP_NAME,
        "count_rust_b_d_5_d_a5b46fbb34f34772"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a5b46fbb34f34772)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a5b46fbb34f34772)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a5b46fbb34f34772)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a5b46fbb34f34772)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a5b46fbb34f34772)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a5b46fbb34f34772)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a5b46fbb34f34772)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a5b46fbb34f34772)]
    #[bench::space_run(args = (8usize), setup = setup_native_a5b46fbb34f34772)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a5b46fbb34f34772)]
    #[bench::alternating(args = (10usize), setup = setup_native_a5b46fbb34f34772)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a5b46fbb34f34772)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a5b46fbb34f34772)]
    fn native_a5b46fbb34f34772(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a5b46fbb34f34772"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a5b46fbb34f34772(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A5B46FBB34F34772,
        GROUP_NAME,
        "count_rust_b_d_5_d_a5b46fbb34f34772"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a5b46fbb34f34772)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a5b46fbb34f34772)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a5b46fbb34f34772)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a5b46fbb34f34772)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a5b46fbb34f34772)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a5b46fbb34f34772)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a5b46fbb34f34772)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a5b46fbb34f34772)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a5b46fbb34f34772)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a5b46fbb34f34772)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a5b46fbb34f34772)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a5b46fbb34f34772)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a5b46fbb34f34772)]
    fn reference_a5b46fbb34f34772(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a5b46fbb34f34772"
        );
        std::hint::black_box(result)
    }
    fn setup_native_331d9901c5632bf4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_331D9901C5632BF4,
        GROUP_NAME,
        "count_rust_b_public_s_internal_331d9901c5632bf4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_331d9901c5632bf4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_331d9901c5632bf4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_331d9901c5632bf4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_331d9901c5632bf4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_331d9901c5632bf4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_331d9901c5632bf4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_331d9901c5632bf4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_331d9901c5632bf4)]
    #[bench::space_run(args = (8usize), setup = setup_native_331d9901c5632bf4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_331d9901c5632bf4)]
    #[bench::alternating(args = (10usize), setup = setup_native_331d9901c5632bf4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_331d9901c5632bf4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_331d9901c5632bf4)]
    fn native_331d9901c5632bf4(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_331d9901c5632bf4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_331d9901c5632bf4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_331D9901C5632BF4,
        GROUP_NAME,
        "count_rust_b_public_s_internal_331d9901c5632bf4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_331d9901c5632bf4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_331d9901c5632bf4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_331d9901c5632bf4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_331d9901c5632bf4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_331d9901c5632bf4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_331d9901c5632bf4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_331d9901c5632bf4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_331d9901c5632bf4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_331d9901c5632bf4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_331d9901c5632bf4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_331d9901c5632bf4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_331d9901c5632bf4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_331d9901c5632bf4)]
    fn reference_331d9901c5632bf4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_331d9901c5632bf4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_56483ab5efd6d9c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_56483AB5EFD6D9C3,
        GROUP_NAME,
        "count_rust_b_static_s_class_56483ab5efd6d9c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_56483ab5efd6d9c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_56483ab5efd6d9c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_56483ab5efd6d9c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_56483ab5efd6d9c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_56483ab5efd6d9c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_56483ab5efd6d9c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_56483ab5efd6d9c3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_56483ab5efd6d9c3)]
    #[bench::space_run(args = (8usize), setup = setup_native_56483ab5efd6d9c3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_56483ab5efd6d9c3)]
    #[bench::alternating(args = (10usize), setup = setup_native_56483ab5efd6d9c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_56483ab5efd6d9c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_56483ab5efd6d9c3)]
    fn native_56483ab5efd6d9c3(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_56483ab5efd6d9c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_56483ab5efd6d9c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_56483AB5EFD6D9C3,
        GROUP_NAME,
        "count_rust_b_static_s_class_56483ab5efd6d9c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_56483ab5efd6d9c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_56483ab5efd6d9c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_56483ab5efd6d9c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_56483ab5efd6d9c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_56483ab5efd6d9c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_56483ab5efd6d9c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_56483ab5efd6d9c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_56483ab5efd6d9c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_56483ab5efd6d9c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_56483ab5efd6d9c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_56483ab5efd6d9c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_56483ab5efd6d9c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_56483ab5efd6d9c3)]
    fn reference_56483ab5efd6d9c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_56483ab5efd6d9c3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8b942504aac84faf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8B942504AAC84FAF,
        GROUP_NAME,
        "count_rust_b_static_s_class_8b942504aac84faf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8b942504aac84faf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8b942504aac84faf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8b942504aac84faf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8b942504aac84faf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8b942504aac84faf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8b942504aac84faf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8b942504aac84faf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8b942504aac84faf)]
    #[bench::space_run(args = (8usize), setup = setup_native_8b942504aac84faf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8b942504aac84faf)]
    #[bench::alternating(args = (10usize), setup = setup_native_8b942504aac84faf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8b942504aac84faf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8b942504aac84faf)]
    fn native_8b942504aac84faf(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8b942504aac84faf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b942504aac84faf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B942504AAC84FAF,
        GROUP_NAME,
        "count_rust_b_static_s_class_8b942504aac84faf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b942504aac84faf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b942504aac84faf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b942504aac84faf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b942504aac84faf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b942504aac84faf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b942504aac84faf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b942504aac84faf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b942504aac84faf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b942504aac84faf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b942504aac84faf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b942504aac84faf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b942504aac84faf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b942504aac84faf)]
    fn reference_8b942504aac84faf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b942504aac84faf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7725d3653e4ec8e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7725D3653E4EC8E7,
        GROUP_NAME,
        "count_rust_i_bstore_s_no_7725d3653e4ec8e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7725d3653e4ec8e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7725d3653e4ec8e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7725d3653e4ec8e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7725d3653e4ec8e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7725d3653e4ec8e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7725d3653e4ec8e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7725d3653e4ec8e7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7725d3653e4ec8e7)]
    #[bench::space_run(args = (8usize), setup = setup_native_7725d3653e4ec8e7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7725d3653e4ec8e7)]
    #[bench::alternating(args = (10usize), setup = setup_native_7725d3653e4ec8e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7725d3653e4ec8e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7725d3653e4ec8e7)]
    fn native_7725d3653e4ec8e7(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7725d3653e4ec8e7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7725d3653e4ec8e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7725D3653E4EC8E7,
        GROUP_NAME,
        "count_rust_i_bstore_s_no_7725d3653e4ec8e7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7725d3653e4ec8e7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7725d3653e4ec8e7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7725d3653e4ec8e7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7725d3653e4ec8e7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7725d3653e4ec8e7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7725d3653e4ec8e7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7725d3653e4ec8e7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7725d3653e4ec8e7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7725d3653e4ec8e7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7725d3653e4ec8e7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7725d3653e4ec8e7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7725d3653e4ec8e7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7725d3653e4ec8e7)]
    fn reference_7725d3653e4ec8e7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7725d3653e4ec8e7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e0789f9cd51cfdf5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E0789F9CD51CFDF5,
        GROUP_NAME,
        "count_rust_i_b_jalan_lorong_e0789f9cd51cfdf5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e0789f9cd51cfdf5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e0789f9cd51cfdf5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e0789f9cd51cfdf5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e0789f9cd51cfdf5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e0789f9cd51cfdf5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e0789f9cd51cfdf5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e0789f9cd51cfdf5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e0789f9cd51cfdf5)]
    #[bench::space_run(args = (8usize), setup = setup_native_e0789f9cd51cfdf5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e0789f9cd51cfdf5)]
    #[bench::alternating(args = (10usize), setup = setup_native_e0789f9cd51cfdf5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e0789f9cd51cfdf5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e0789f9cd51cfdf5)]
    fn native_e0789f9cd51cfdf5(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e0789f9cd51cfdf5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0789f9cd51cfdf5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0789F9CD51CFDF5,
        GROUP_NAME,
        "count_rust_i_b_jalan_lorong_e0789f9cd51cfdf5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0789f9cd51cfdf5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0789f9cd51cfdf5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0789f9cd51cfdf5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0789f9cd51cfdf5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0789f9cd51cfdf5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0789f9cd51cfdf5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0789f9cd51cfdf5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0789f9cd51cfdf5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0789f9cd51cfdf5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0789f9cd51cfdf5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0789f9cd51cfdf5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0789f9cd51cfdf5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0789f9cd51cfdf5)]
    fn reference_e0789f9cd51cfdf5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0789f9cd51cfdf5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a9bacb464bced105(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A9BACB464BCED105,
        GROUP_NAME,
        "count_rust_i_pts_time_0_a9bacb464bced105"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a9bacb464bced105)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a9bacb464bced105)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a9bacb464bced105)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a9bacb464bced105)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a9bacb464bced105)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a9bacb464bced105)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a9bacb464bced105)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a9bacb464bced105)]
    #[bench::space_run(args = (8usize), setup = setup_native_a9bacb464bced105)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a9bacb464bced105)]
    #[bench::alternating(args = (10usize), setup = setup_native_a9bacb464bced105)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a9bacb464bced105)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a9bacb464bced105)]
    fn native_a9bacb464bced105(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a9bacb464bced105"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a9bacb464bced105(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A9BACB464BCED105,
        GROUP_NAME,
        "count_rust_i_pts_time_0_a9bacb464bced105"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a9bacb464bced105)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a9bacb464bced105)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a9bacb464bced105)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a9bacb464bced105)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a9bacb464bced105)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a9bacb464bced105)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a9bacb464bced105)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a9bacb464bced105)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a9bacb464bced105)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a9bacb464bced105)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a9bacb464bced105)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a9bacb464bced105)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a9bacb464bced105)]
    fn reference_a9bacb464bced105(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a9bacb464bced105"
        );
        std::hint::black_box(result)
    }
    fn setup_native_99fbad45b77963d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_99FBAD45B77963D6,
        GROUP_NAME,
        "count_rust_v_d_d_a_99fbad45b77963d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_99fbad45b77963d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_99fbad45b77963d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_99fbad45b77963d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_99fbad45b77963d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_99fbad45b77963d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_99fbad45b77963d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_99fbad45b77963d6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_99fbad45b77963d6)]
    #[bench::space_run(args = (8usize), setup = setup_native_99fbad45b77963d6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_99fbad45b77963d6)]
    #[bench::alternating(args = (10usize), setup = setup_native_99fbad45b77963d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_99fbad45b77963d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_99fbad45b77963d6)]
    fn native_99fbad45b77963d6(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_99fbad45b77963d6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_99fbad45b77963d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_99FBAD45B77963D6,
        GROUP_NAME,
        "count_rust_v_d_d_a_99fbad45b77963d6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_99fbad45b77963d6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_99fbad45b77963d6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_99fbad45b77963d6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_99fbad45b77963d6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_99fbad45b77963d6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_99fbad45b77963d6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_99fbad45b77963d6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_99fbad45b77963d6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_99fbad45b77963d6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_99fbad45b77963d6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_99fbad45b77963d6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_99fbad45b77963d6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_99fbad45b77963d6)]
    fn reference_99fbad45b77963d6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_99fbad45b77963d6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8c4e4be3ccad7dab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8C4E4BE3CCAD7DAB,
        GROUP_NAME,
        "count_rust_i_b_a_z_8c4e4be3ccad7dab"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8c4e4be3ccad7dab)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8c4e4be3ccad7dab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8c4e4be3ccad7dab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8c4e4be3ccad7dab)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8c4e4be3ccad7dab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8c4e4be3ccad7dab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8c4e4be3ccad7dab)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8c4e4be3ccad7dab)]
    #[bench::space_run(args = (8usize), setup = setup_native_8c4e4be3ccad7dab)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8c4e4be3ccad7dab)]
    #[bench::alternating(args = (10usize), setup = setup_native_8c4e4be3ccad7dab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8c4e4be3ccad7dab)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8c4e4be3ccad7dab)]
    fn native_8c4e4be3ccad7dab(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8c4e4be3ccad7dab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8c4e4be3ccad7dab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8C4E4BE3CCAD7DAB,
        GROUP_NAME,
        "count_rust_i_b_a_z_8c4e4be3ccad7dab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8c4e4be3ccad7dab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8c4e4be3ccad7dab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8c4e4be3ccad7dab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8c4e4be3ccad7dab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8c4e4be3ccad7dab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8c4e4be3ccad7dab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8c4e4be3ccad7dab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8c4e4be3ccad7dab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8c4e4be3ccad7dab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8c4e4be3ccad7dab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8c4e4be3ccad7dab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8c4e4be3ccad7dab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8c4e4be3ccad7dab)]
    fn reference_8c4e4be3ccad7dab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8c4e4be3ccad7dab"
        );
        std::hint::black_box(result)
    }
    fn setup_native_39ace3d6f7090ebe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_39ACE3D6F7090EBE,
        GROUP_NAME,
        "count_rust_v_d_d_39ace3d6f7090ebe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_39ace3d6f7090ebe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_39ace3d6f7090ebe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_39ace3d6f7090ebe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_39ace3d6f7090ebe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_39ace3d6f7090ebe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_39ace3d6f7090ebe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_39ace3d6f7090ebe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_39ace3d6f7090ebe)]
    #[bench::space_run(args = (8usize), setup = setup_native_39ace3d6f7090ebe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_39ace3d6f7090ebe)]
    #[bench::alternating(args = (10usize), setup = setup_native_39ace3d6f7090ebe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_39ace3d6f7090ebe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_39ace3d6f7090ebe)]
    fn native_39ace3d6f7090ebe(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_39ace3d6f7090ebe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_39ace3d6f7090ebe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_39ACE3D6F7090EBE,
        GROUP_NAME,
        "count_rust_v_d_d_39ace3d6f7090ebe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_39ace3d6f7090ebe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_39ace3d6f7090ebe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_39ace3d6f7090ebe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_39ace3d6f7090ebe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_39ace3d6f7090ebe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_39ace3d6f7090ebe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_39ace3d6f7090ebe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_39ace3d6f7090ebe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_39ace3d6f7090ebe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_39ace3d6f7090ebe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_39ace3d6f7090ebe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_39ace3d6f7090ebe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_39ace3d6f7090ebe)]
    fn reference_39ace3d6f7090ebe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_39ace3d6f7090ebe"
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
                criterion::BenchmarkId::new(NATIVE_249CB640F11AE94E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_249cb640f11ae94e(regime);
                    bencher.iter(|| native_249cb640f11ae94e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_249CB640F11AE94E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_249cb640f11ae94e(regime);
                    bencher.iter(|| reference_249cb640f11ae94e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7811072A76A0967F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7811072a76a0967f(regime);
                    bencher.iter(|| native_7811072a76a0967f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7811072A76A0967F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7811072a76a0967f(regime);
                    bencher.iter(|| reference_7811072a76a0967f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8DC6EAAB626CDE7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8dc6eaab626cde7c(regime);
                    bencher.iter(|| native_8dc6eaab626cde7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8DC6EAAB626CDE7C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8dc6eaab626cde7c(regime);
                    bencher.iter(|| reference_8dc6eaab626cde7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A3689FDB412B81D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a3689fdb412b81d5(regime);
                    bencher.iter(|| native_a3689fdb412b81d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A3689FDB412B81D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a3689fdb412b81d5(regime);
                    bencher.iter(|| reference_a3689fdb412b81d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D126DCBF64CCFB77.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d126dcbf64ccfb77(regime);
                    bencher.iter(|| native_d126dcbf64ccfb77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D126DCBF64CCFB77.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d126dcbf64ccfb77(regime);
                    bencher.iter(|| reference_d126dcbf64ccfb77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BF08AB33FC4824A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bf08ab33fc4824a5(regime);
                    bencher.iter(|| native_bf08ab33fc4824a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BF08AB33FC4824A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bf08ab33fc4824a5(regime);
                    bencher.iter(|| reference_bf08ab33fc4824a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DF29F1506D29605D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_df29f1506d29605d(regime);
                    bencher.iter(|| native_df29f1506d29605d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF29F1506D29605D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df29f1506d29605d(regime);
                    bencher.iter(|| reference_df29f1506d29605d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AA08DC930D3D294B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aa08dc930d3d294b(regime);
                    bencher.iter(|| native_aa08dc930d3d294b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AA08DC930D3D294B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aa08dc930d3d294b(regime);
                    bencher.iter(|| reference_aa08dc930d3d294b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_132DA000EF97B2F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_132da000ef97b2f6(regime);
                    bencher.iter(|| native_132da000ef97b2f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_132DA000EF97B2F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_132da000ef97b2f6(regime);
                    bencher.iter(|| reference_132da000ef97b2f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7C76AA054E49364B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7c76aa054e49364b(regime);
                    bencher.iter(|| native_7c76aa054e49364b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7C76AA054E49364B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7c76aa054e49364b(regime);
                    bencher.iter(|| reference_7c76aa054e49364b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FBE4AC8413191277.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fbe4ac8413191277(regime);
                    bencher.iter(|| native_fbe4ac8413191277(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FBE4AC8413191277.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fbe4ac8413191277(regime);
                    bencher.iter(|| reference_fbe4ac8413191277(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D06352A2C818C9EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d06352a2c818c9ec(regime);
                    bencher.iter(|| native_d06352a2c818c9ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D06352A2C818C9EC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d06352a2c818c9ec(regime);
                    bencher.iter(|| reference_d06352a2c818c9ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_70AA1B2778E96330.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_70aa1b2778e96330(regime);
                    bencher.iter(|| native_70aa1b2778e96330(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_70AA1B2778E96330.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_70aa1b2778e96330(regime);
                    bencher.iter(|| reference_70aa1b2778e96330(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_96A30D27986FB764.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_96a30d27986fb764(regime);
                    bencher.iter(|| native_96a30d27986fb764(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_96A30D27986FB764.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_96a30d27986fb764(regime);
                    bencher.iter(|| reference_96a30d27986fb764(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6CC47C813D1B5D04.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6cc47c813d1b5d04(regime);
                    bencher.iter(|| native_6cc47c813d1b5d04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6CC47C813D1B5D04.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6cc47c813d1b5d04(regime);
                    bencher.iter(|| reference_6cc47c813d1b5d04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_837910B7650285CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_837910b7650285cd(regime);
                    bencher.iter(|| native_837910b7650285cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_837910B7650285CD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_837910b7650285cd(regime);
                    bencher.iter(|| reference_837910b7650285cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A9644AC4B4839AA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a9644ac4b4839aa5(regime);
                    bencher.iter(|| native_a9644ac4b4839aa5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A9644AC4B4839AA5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a9644ac4b4839aa5(regime);
                    bencher.iter(|| reference_a9644ac4b4839aa5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1168922DC6B67076.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1168922dc6b67076(regime);
                    bencher.iter(|| native_1168922dc6b67076(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1168922DC6B67076.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1168922dc6b67076(regime);
                    bencher.iter(|| reference_1168922dc6b67076(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_35BED7F1BEFD9337.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_35bed7f1befd9337(regime);
                    bencher.iter(|| native_35bed7f1befd9337(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_35BED7F1BEFD9337.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_35bed7f1befd9337(regime);
                    bencher.iter(|| reference_35bed7f1befd9337(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E2C0EB22278BFE7F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e2c0eb22278bfe7f(regime);
                    bencher.iter(|| native_e2c0eb22278bfe7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E2C0EB22278BFE7F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e2c0eb22278bfe7f(regime);
                    bencher.iter(|| reference_e2c0eb22278bfe7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8ACA65354046A64F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8aca65354046a64f(regime);
                    bencher.iter(|| native_8aca65354046a64f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8ACA65354046A64F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8aca65354046a64f(regime);
                    bencher.iter(|| reference_8aca65354046a64f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0F5F34E1DD3375F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0f5f34e1dd3375f9(regime);
                    bencher.iter(|| native_0f5f34e1dd3375f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F5F34E1DD3375F9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f5f34e1dd3375f9(regime);
                    bencher.iter(|| reference_0f5f34e1dd3375f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A5B46FBB34F34772.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a5b46fbb34f34772(regime);
                    bencher.iter(|| native_a5b46fbb34f34772(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A5B46FBB34F34772.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a5b46fbb34f34772(regime);
                    bencher.iter(|| reference_a5b46fbb34f34772(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_331D9901C5632BF4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_331d9901c5632bf4(regime);
                    bencher.iter(|| native_331d9901c5632bf4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_331D9901C5632BF4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_331d9901c5632bf4(regime);
                    bencher.iter(|| reference_331d9901c5632bf4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_56483AB5EFD6D9C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_56483ab5efd6d9c3(regime);
                    bencher.iter(|| native_56483ab5efd6d9c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_56483AB5EFD6D9C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_56483ab5efd6d9c3(regime);
                    bencher.iter(|| reference_56483ab5efd6d9c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8B942504AAC84FAF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8b942504aac84faf(regime);
                    bencher.iter(|| native_8b942504aac84faf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B942504AAC84FAF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b942504aac84faf(regime);
                    bencher.iter(|| reference_8b942504aac84faf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7725D3653E4EC8E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7725d3653e4ec8e7(regime);
                    bencher.iter(|| native_7725d3653e4ec8e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7725D3653E4EC8E7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7725d3653e4ec8e7(regime);
                    bencher.iter(|| reference_7725d3653e4ec8e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E0789F9CD51CFDF5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e0789f9cd51cfdf5(regime);
                    bencher.iter(|| native_e0789f9cd51cfdf5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0789F9CD51CFDF5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0789f9cd51cfdf5(regime);
                    bencher.iter(|| reference_e0789f9cd51cfdf5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A9BACB464BCED105.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a9bacb464bced105(regime);
                    bencher.iter(|| native_a9bacb464bced105(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A9BACB464BCED105.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a9bacb464bced105(regime);
                    bencher.iter(|| reference_a9bacb464bced105(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_99FBAD45B77963D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_99fbad45b77963d6(regime);
                    bencher.iter(|| native_99fbad45b77963d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_99FBAD45B77963D6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_99fbad45b77963d6(regime);
                    bencher.iter(|| reference_99fbad45b77963d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8C4E4BE3CCAD7DAB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8c4e4be3ccad7dab(regime);
                    bencher.iter(|| native_8c4e4be3ccad7dab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8C4E4BE3CCAD7DAB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8c4e4be3ccad7dab(regime);
                    bencher.iter(|| reference_8c4e4be3ccad7dab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_39ACE3D6F7090EBE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_39ace3d6f7090ebe(regime);
                    bencher.iter(|| native_39ace3d6f7090ebe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_39ACE3D6F7090EBE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_39ace3d6f7090ebe(regime);
                    bencher.iter(|| reference_39ace3d6f7090ebe(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_249CB640F11AE94E , REFERENCE_249CB640F11AE94E , NATIVE_7811072A76A0967F , REFERENCE_7811072A76A0967F , NATIVE_8DC6EAAB626CDE7C , REFERENCE_8DC6EAAB626CDE7C , NATIVE_A3689FDB412B81D5 , REFERENCE_A3689FDB412B81D5 , NATIVE_D126DCBF64CCFB77 , REFERENCE_D126DCBF64CCFB77 , NATIVE_BF08AB33FC4824A5 , REFERENCE_BF08AB33FC4824A5 , NATIVE_DF29F1506D29605D , REFERENCE_DF29F1506D29605D , NATIVE_AA08DC930D3D294B , REFERENCE_AA08DC930D3D294B , NATIVE_132DA000EF97B2F6 , REFERENCE_132DA000EF97B2F6 , NATIVE_7C76AA054E49364B , REFERENCE_7C76AA054E49364B , NATIVE_FBE4AC8413191277 , REFERENCE_FBE4AC8413191277 , NATIVE_D06352A2C818C9EC , REFERENCE_D06352A2C818C9EC , NATIVE_70AA1B2778E96330 , REFERENCE_70AA1B2778E96330 , NATIVE_96A30D27986FB764 , REFERENCE_96A30D27986FB764 , NATIVE_6CC47C813D1B5D04 , REFERENCE_6CC47C813D1B5D04 , NATIVE_837910B7650285CD , REFERENCE_837910B7650285CD , NATIVE_A9644AC4B4839AA5 , REFERENCE_A9644AC4B4839AA5 , NATIVE_1168922DC6B67076 , REFERENCE_1168922DC6B67076 , NATIVE_35BED7F1BEFD9337 , REFERENCE_35BED7F1BEFD9337 , NATIVE_E2C0EB22278BFE7F , REFERENCE_E2C0EB22278BFE7F , NATIVE_8ACA65354046A64F , REFERENCE_8ACA65354046A64F , NATIVE_0F5F34E1DD3375F9 , REFERENCE_0F5F34E1DD3375F9 , NATIVE_A5B46FBB34F34772 , REFERENCE_A5B46FBB34F34772 , NATIVE_331D9901C5632BF4 , REFERENCE_331D9901C5632BF4 , NATIVE_56483AB5EFD6D9C3 , REFERENCE_56483AB5EFD6D9C3 , NATIVE_8B942504AAC84FAF , REFERENCE_8B942504AAC84FAF , NATIVE_7725D3653E4EC8E7 , REFERENCE_7725D3653E4EC8E7 , NATIVE_E0789F9CD51CFDF5 , REFERENCE_E0789F9CD51CFDF5 , NATIVE_A9BACB464BCED105 , REFERENCE_A9BACB464BCED105 , NATIVE_99FBAD45B77963D6 , REFERENCE_99FBAD45B77963D6 , NATIVE_8C4E4BE3CCAD7DAB , REFERENCE_8C4E4BE3CCAD7DAB , NATIVE_39ACE3D6F7090EBE , REFERENCE_39ACE3D6F7090EBE] , } , } ,);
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
