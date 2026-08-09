//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_alternation_unicode_anchored_000";
regexity::regex!(Native0, "(^.hg(tags|sub|substate)$)", dialect = Rust);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "(?i)(^Available versions:|-src|[-\\\\.]dev|-latest|-stm|[-\\\\.]rc|-milestone|-alpha|-beta|[-\\\\.]pre|-next|-test|-nightly|-canary|-experimental|-insider|-edge|snapshot|SNAPSHOT|master|\\d(?:alpha|beta|rc)\\d*\\b)",
    dialect = Rust
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "(?i)(^Available versions:|-src|-dev|-latest|-stm|[-\\\\.]rc|-milestone|-alpha|-beta|[-\\\\.]pre|-next|-test|snapshot|SNAPSHOT|master)",
    dialect = Rust
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "(\\bmatch\\b|\\bif\\b|\\belse\\b|=>|\\breturn\\b|\\.\\?|\\?\\s*;)",
    dialect = Rust
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "(?i)(\\b(?:native_path_lease|nativePathLease)[\\\"']?\\s*[:=]\\s*[\\\"']?)[A-Za-z0-9_-]+\\.[A-Za-z0-9_-]+",
    dialect = Rust
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "(?is)(<img\\b[^>]*\\bsrc\\s*=\\s*)(?:\"([^\"]+)\"|'([^']+)'|([^\\s\"'=<>`]+))",
    dialect = Rust
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "([0-9])\\s+(st|nd|rd|th|s)\\b", dialect = Rust);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "(?u)( {2,})(?: [+*{?]|[^+*{?]|$)", dialect = Rust);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "(^|[^\\w])(?P<key>(?:webpack|rspack)[A-Z][A-Za-z]+|\"(?:webpack|rspack)[A-Z][A-Za-z]+\"|'(?:webpack|rspack)[A-Z][A-Za-z]+')\\s*:",
    dialect = Rust
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "(^|_)(?i)(pas+wo?r?d|pass(phrase)?|pwd|token|secrete?)($|_)",
    dialect = Rust
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "([^a-zA-Z0-9_$]|^)sqlBaseProperties",
    dialect = Rust
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, "(```|~~~)\\p{any}*(```|~~~|$)", dialect = Rust);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "(?i)^(COMMIT TRANSACTION|COMMIT);?",
    dialect = Rust
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "(?i)^(ja|jp|jap|japanese)", dialect = Rust);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "(?i)^([0-9]+(\\.[0-9])?) ?(b|kb|mb|gb|kib|mib|gib)?$",
    dialect = Rust
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "^(\\d+/\\w+)\\s+(open|filtered|open\\|filtered)\\s+(\\S+)\\s*(.*)$",
    dialect = Rust
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "^(\\s*[-+*]|\\s*\\d+\\.)\\s+", dialect = Rust);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "^(?P<file>.+?)\\((?P<line>\\d+),(?P<col>\\d+)\\): (?P<cat>error|warning|message) TS(?P<code>\\d+): (?P<msg>.*)$",
    dialect = Rust
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "^(.+?)\\((\\d+),(\\d+)\\):\\s+(error|warning)\\s+(TS\\d+):\\s+(.+)$",
    dialect = Rust
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Native19,
    "^([a-zA-Z0-9_-]+)\\s*=\\s*(?:\"([^\"]+)\"|.*version\\s*=\\s*\"([^\"]+)\")",
    dialect = Rust
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Native20, "^(\\d+)(ms|s|min|h|d)$", dialect = Rust);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "^([^\\[]*)\\[((?:\\[[^\\]]*\\])|[^\\]]+)\\](.*)$",
    dialect = Rust
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Native22,
    "(?i)^([+-]?)(\\d+)(b|[kmgt]i?b?)$",
    dialect = Rust
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "^((?i)CON|PRN|AUX|NUL|COM[1-9]|LPT[1-9])([.][^.]*|)$",
    dialect = Rust
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Native24,
    "(?i)^(ABORT TRANSACTION|ROLLBACK);?",
    dialect = Rust
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Native25,
    "(?i)^(START TRANSACTION.*|BEGIN);?",
    dialect = Rust
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "^(linux-.*|platform[0-9]{3}-(clang|clang-12|gcc)(-nosan)?(-split-dwarf)?)$",
    dialect = Rust
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Native27,
    "^(v0.[0-4].\\d+|\\d+\\.\\d+\\.\\d+|NEXT_RUFF_VERSION)$",
    dialect = Rust
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Native28,
    "^((?i)[A-Z0-9]|[A-Z0-9][A-Z0-9._-]*[A-Z0-9])$",
    dialect = Rust
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Native29,
    "^(docker|podman)\\s+run\\s+.*?['\"]?(bash|zsh|fish)['\"]?$",
    dialect = Rust
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Native30,
    "^(docker|podman)\\s+exec\\s+.*?['\"]?(bash|zsh|fish)['\"]?$",
    dialect = Rust
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Native31,
    "^(checkpoint|restartpoint) complete: wrote (\\d+) buffers \\(([\\d.]+)%\\); (\\d+) WAL file\\(s\\) added, (\\d+) removed, (\\d+) recycled; write=([\\d.]+) s, sync=([\\d.]+) s, total=([\\d.]+) s; sync files=(\\d+), longest=([\\d.]+) s, average=([\\d.]+) s; distance=(\\d+) kB, estimate=(\\d+) kB",
    dialect = Rust
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2888usize,
        id: "1b931c77eb1f1654",
        pattern: "(^.hg(tags|sub|substate)$)",
        engine: "Rust regex",
        url: "https://github.com/facebook/sapling/blob/ec5a6d75a0f6cccccdeeb78195281fcc4b532f93/eden/mononoke/features/hooks/src/implementations/no_insecure_filenames.rs#L32",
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
        index: 1461usize,
        id: "9d7c46ffa1ad87f9",
        pattern: "(?i)(^Available versions:|-src|[-\\\\.]dev|-latest|-stm|[-\\\\.]rc|-milestone|-alpha|-beta|[-\\\\.]pre|-next|-test|-nightly|-canary|-experimental|-insider|-edge|snapshot|SNAPSHOT|master|\\d(?:alpha|beta|rc)\\d*\\b)",
        engine: "Rust regex",
        url: "https://github.com/jdx/mise/blob/1b78447a2850cd245dcf1636ebd699fc09cdc989/src/plugins/mod.rs#L282",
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
        index: 1460usize,
        id: "836356c1d9fb7389",
        pattern: "(?i)(^Available versions:|-src|-dev|-latest|-stm|[-\\\\.]rc|-milestone|-alpha|-beta|[-\\\\.]pre|-next|-test|snapshot|SNAPSHOT|master)",
        engine: "Rust regex",
        url: "https://github.com/jdx/mise/blob/1b78447a2850cd245dcf1636ebd699fc09cdc989/src/plugins/core/java.rs#L37",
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
        index: 14368usize,
        id: "9727d69a99a4a1e0",
        pattern: "(\\bmatch\\b|\\bif\\b|\\belse\\b|=>|\\breturn\\b|\\.\\?|\\?\\s*;)",
        engine: "Rust regex",
        url: "https://github.com/codecoradev/cora-code/blob/400910f1eaa6810e752b650a01b7f013af1bcc9c/src/engine/enclosing.rs#L18",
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
        index: 14099usize,
        id: "210792446ed70a5a",
        pattern: "(?i)(\\b(?:native_path_lease|nativePathLease)[\\\"']?\\s*[:=]\\s*[\\\"']?)[A-Za-z0-9_-]+\\.[A-Za-z0-9_-]+",
        engine: "Rust regex",
        url: "https://github.com/unslothai/unsloth/blob/e1653bcd1da874466da48ee5360ff60fc10d7973/studio/src-tauri/src/diagnostics/redaction.rs#L150",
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
        index: 14566usize,
        id: "1873ff98d330c96c",
        pattern: "(?is)(<img\\b[^>]*\\bsrc\\s*=\\s*)(?:\"([^\"]+)\"|'([^']+)'|([^\\s\"'=<>`]+))",
        engine: "Rust regex",
        url: "https://github.com/alexncode/CYOA-Manager/blob/627ec29e5ebed41723adcc87cc986ed61a4205c9/src-tauri/src/commands.rs#L3840",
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
        index: 14758usize,
        id: "b3e8e663708691cb",
        pattern: "([0-9])\\s+(st|nd|rd|th|s)\\b",
        engine: "Rust regex",
        url: "https://github.com/akmathur1/Kiku-/blob/cd500ae0f50757d97935d37cc0a43f12261dffc6/src/normalize.rs#L556",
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
        index: 1753usize,
        id: "15be42b630c21a97",
        pattern: "(?u)( {2,})(?: [+*{?]|[^+*{?]|$)",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno_lint/blob/2dd8ec6b3796d4ae3a455456fa63b22f123e5cab/src/rules/no_regex_spaces.rs#L45",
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
        index: 2951usize,
        id: "aac3b8085fbc9d59",
        pattern: "(^|[^\\w])(?P<key>(?:webpack|rspack)[A-Z][A-Za-z]+|\"(?:webpack|rspack)[A-Z][A-Za-z]+\"|'(?:webpack|rspack)[A-Z][A-Za-z]+')\\s*:",
        engine: "Rust regex",
        url: "https://github.com/web-infra-dev/rspack/blob/19f07b50cccabb05ec3eae47c79fb4d0a6889d11/crates/rspack_plugin_javascript/src/magic_comment.rs#L385",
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
        index: 14796usize,
        id: "730d27e94cb8c764",
        pattern: "(^|_)(?i)(pas+wo?r?d|pass(phrase)?|pwd|token|secrete?)($|_)",
        engine: "Rust regex",
        url: "https://github.com/rwightman/wruff/blob/ac3fdaab779edf877906244623697ea7c511c487/crates/ruff_linter/src/rules/flake8_bandit/helpers.rs#L8",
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
        index: 14531usize,
        id: "c8372480288b207d",
        pattern: "([^a-zA-Z0-9_$]|^)sqlBaseProperties",
        engine: "Rust regex",
        url: "https://github.com/forklaunch/forklaunch/blob/0cc070b30f08e932e93390e673c7a5bb76a466cc/cli/src/core/template.rs#L49",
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
        index: 14880usize,
        id: "e491804d444c2b05",
        pattern: "(```|~~~)\\p{any}*(```|~~~|$)",
        engine: "Rust regex",
        url: "https://github.com/pexip/os-ruff/blob/0f2c8280925262924ac4ad72c3b4c25b120c965f/crates/ruff_python_formatter/tests/normalizer.rs#L242",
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
        index: 1528usize,
        id: "f5fe1027ced4a05f",
        pattern: "(?i)^(COMMIT TRANSACTION|COMMIT);?",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/postgres/fixtures.rs#L57",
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
        index: 14502usize,
        id: "bdb7362a940f2b00",
        pattern: "(?i)^(ja|jp|jap|japanese)",
        engine: "Rust regex",
        url: "https://github.com/harborstremio/harbor/blob/0117755855d3f43960bad3f9f62b69ef851d5991/harbor-core/src/trust.rs#L107",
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
        index: 1560usize,
        id: "62086cdc52d20406",
        pattern: "(?i)^([0-9]+(\\.[0-9])?) ?(b|kb|mb|gb|kib|mib|gib)?$",
        engine: "Rust regex",
        url: "https://github.com/rust-lang/cargo/blob/94ba974179df2adb3c911fadf361f03b84aa8f14/src/workspace/gc.rs#L378",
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
        index: 14559usize,
        id: "27078445b2ceea12",
        pattern: "^(\\d+/\\w+)\\s+(open|filtered|open\\|filtered)\\s+(\\S+)\\s*(.*)$",
        engine: "Rust regex",
        url: "https://github.com/Hacck3y/pentoken/blob/810204ac108c3bb8190562b512626270edda47f9/src/cmds/security/nmap_cmd.rs#L11",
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
        index: 14647usize,
        id: "d5126d7074b42ceb",
        pattern: "^(\\s*[-+*]|\\s*\\d+\\.)\\s+",
        engine: "Rust regex",
        url: "https://github.com/aftababu/SlashNotes_Collab_Project/blob/e6edc1e2c54eab679ba7bb5c4a8f0e9bf6e94965/src-tauri/src/lib.rs#L593",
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
        index: 14059usize,
        id: "0aa6f9b16894317f",
        pattern: "^(?P<file>.+?)\\((?P<line>\\d+),(?P<col>\\d+)\\): (?P<cat>error|warning|message) TS(?P<code>\\d+): (?P<msg>.*)$",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno/blob/1aa88c0388ba56970ec1bc7e8196bf688cb22ac9/cli/tsc/native.rs#L241",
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
        index: 14417usize,
        id: "b4908d711fc89f9b",
        pattern: "^(.+?)\\((\\d+),(\\d+)\\):\\s+(error|warning)\\s+(TS\\d+):\\s+(.+)$",
        engine: "Rust regex",
        url: "https://github.com/JWEB0689/rtk/blob/047f4545ce01e4b542e4d38e77db626aa85659c9/src/cmds/js/tsc_cmd.rs#L13",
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
        index: 14138usize,
        id: "f1aeab2cb61199f1",
        pattern: "^([a-zA-Z0-9_-]+)\\s*=\\s*(?:\"([^\"]+)\"|.*version\\s*=\\s*\"([^\"]+)\")",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/system/deps.rs#L86",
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
        index: 9962usize,
        id: "e0512f659fa3bd19",
        pattern: "^(\\d+)(ms|s|min|h|d)$",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/operator/src/statement/set.rs#L38",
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
        index: 14143usize,
        id: "8514af756f066b7a",
        pattern: "^([^\\[]*)\\[((?:\\[[^\\]]*\\])|[^\\]]+)\\](.*)$",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/crates/next-core/src/next_app/metadata/mod.rs#L145",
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
        index: 1559usize,
        id: "bb19898e48781b8d",
        pattern: "(?i)^([+-]?)(\\d+)(b|[kmgt]i?b?)$",
        engine: "Rust regex",
        url: "https://github.com/sharkdp/fd/blob/ee20f426ddf338ac7ead5c5f00ea49258005caaf/src/filter/size.rs#L35",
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
        index: 8790usize,
        id: "6837c081a3d85dca",
        pattern: "^((?i)CON|PRN|AUX|NUL|COM[1-9]|LPT[1-9])([.][^.]*|)$",
        engine: "Rust regex",
        url: "https://github.com/facebook/sapling/blob/ec5a6d75a0f6cccccdeeb78195281fcc4b532f93/eden/mononoke/mononoke_types/src/path/mpath_element.rs#L211",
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
        index: 1527usize,
        id: "e296d4cf55aba0bb",
        pattern: "(?i)^(ABORT TRANSACTION|ROLLBACK);?",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/postgres/fixtures.rs#L59",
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
        index: 1555usize,
        id: "ebeb8d8b0bf0c6b6",
        pattern: "(?i)^(START TRANSACTION.*|BEGIN);?",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/postgres/fixtures.rs#L55",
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
        index: 10222usize,
        id: "eb77a5da624d656e",
        pattern: "^(linux-.*|platform[0-9]{3}-(clang|clang-12|gcc)(-nosan)?(-split-dwarf)?)$",
        engine: "Rust regex",
        url: "https://github.com/facebook/buck2/blob/6200659522f23add84a9cd842e6689ba7556caca/app/buck2_core/src/provider/flavors.rs#L27",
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
        index: 14440usize,
        id: "5456c23460ae6943",
        pattern: "^(v0.[0-4].\\d+|\\d+\\.\\d+\\.\\d+|NEXT_RUFF_VERSION)$",
        engine: "Rust regex",
        url: "https://github.com/AA-Turner/top-pypi-sdists-2000/blob/8e24612801ce69a33564f1e177c7139e6f12b1de/extracted/ru/ruff/crates/ruff_macros/src/violation_metadata.rs#L162",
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
        index: 8791usize,
        id: "a05bb062b9aea417",
        pattern: "^((?i)[A-Z0-9]|[A-Z0-9][A-Z0-9._-]*[A-Z0-9])$",
        engine: "Rust regex",
        url: "https://github.com/PyO3/maturin/blob/479658ad9bce22c6e4955b2e47182111c166e37c/src/new_project.rs#L278",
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
        index: 14199usize,
        id: "aae9916242ad4d11",
        pattern: "^(docker|podman)\\s+run\\s+.*?['\"]?(bash|zsh|fish)['\"]?$",
        engine: "Rust regex",
        url: "https://github.com/warpdotdev/warp/blob/066ec71b736fc3755e29f58f733deadbdac3d1af/app/src/terminal/warpify/settings.rs#L253",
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
        index: 14200usize,
        id: "f64d9eac685e4cf7",
        pattern: "^(docker|podman)\\s+exec\\s+.*?['\"]?(bash|zsh|fish)['\"]?$",
        engine: "Rust regex",
        url: "https://github.com/warpdotdev/warp/blob/066ec71b736fc3755e29f58f733deadbdac3d1af/app/src/terminal/warpify/settings.rs#L257",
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
        index: 14229usize,
        id: "190885e65fbfa878",
        pattern: "^(checkpoint|restartpoint) complete: wrote (\\d+) buffers \\(([\\d.]+)%\\); (\\d+) WAL file\\(s\\) added, (\\d+) removed, (\\d+) recycled; write=([\\d.]+) s, sync=([\\d.]+) s, total=([\\d.]+) s; sync files=(\\d+), longest=([\\d.]+) s, average=([\\d.]+) s; distance=(\\d+) kB, estimate=(\\d+) kB",
        engine: "Rust regex",
        url: "https://github.com/PostHog/posthog/blob/bb9b07e671770c3fca26b2f1cc52a7a9000be94d/rust/pgcollector/src/logs/parse.rs#L255",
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
    fn setup_native_1b931c77eb1f1654(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1B931C77EB1F1654,
        GROUP_NAME,
        "count_rust_hg_tags_sub_substate_1b931c77eb1f1654"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1b931c77eb1f1654)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1b931c77eb1f1654)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1b931c77eb1f1654)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1b931c77eb1f1654)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1b931c77eb1f1654)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1b931c77eb1f1654)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1b931c77eb1f1654)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1b931c77eb1f1654)]
    #[bench::space_run(args = (8usize), setup = setup_native_1b931c77eb1f1654)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1b931c77eb1f1654)]
    #[bench::alternating(args = (10usize), setup = setup_native_1b931c77eb1f1654)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1b931c77eb1f1654)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1b931c77eb1f1654)]
    fn native_1b931c77eb1f1654(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1b931c77eb1f1654"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b931c77eb1f1654(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B931C77EB1F1654,
        GROUP_NAME,
        "count_rust_hg_tags_sub_substate_1b931c77eb1f1654"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b931c77eb1f1654)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b931c77eb1f1654)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b931c77eb1f1654)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b931c77eb1f1654)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b931c77eb1f1654)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b931c77eb1f1654)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b931c77eb1f1654)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b931c77eb1f1654)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b931c77eb1f1654)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b931c77eb1f1654)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b931c77eb1f1654)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b931c77eb1f1654)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b931c77eb1f1654)]
    fn reference_1b931c77eb1f1654(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b931c77eb1f1654"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9d7c46ffa1ad87f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9D7C46FFA1AD87F9,
        GROUP_NAME,
        "count_rust_i_available_versions_src_9d7c46ffa1ad87f9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9d7c46ffa1ad87f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9d7c46ffa1ad87f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9d7c46ffa1ad87f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9d7c46ffa1ad87f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9d7c46ffa1ad87f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9d7c46ffa1ad87f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9d7c46ffa1ad87f9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9d7c46ffa1ad87f9)]
    #[bench::space_run(args = (8usize), setup = setup_native_9d7c46ffa1ad87f9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9d7c46ffa1ad87f9)]
    #[bench::alternating(args = (10usize), setup = setup_native_9d7c46ffa1ad87f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9d7c46ffa1ad87f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9d7c46ffa1ad87f9)]
    fn native_9d7c46ffa1ad87f9(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9d7c46ffa1ad87f9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d7c46ffa1ad87f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D7C46FFA1AD87F9,
        GROUP_NAME,
        "count_rust_i_available_versions_src_9d7c46ffa1ad87f9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d7c46ffa1ad87f9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d7c46ffa1ad87f9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d7c46ffa1ad87f9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d7c46ffa1ad87f9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d7c46ffa1ad87f9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d7c46ffa1ad87f9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d7c46ffa1ad87f9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d7c46ffa1ad87f9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d7c46ffa1ad87f9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d7c46ffa1ad87f9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d7c46ffa1ad87f9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d7c46ffa1ad87f9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d7c46ffa1ad87f9)]
    fn reference_9d7c46ffa1ad87f9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d7c46ffa1ad87f9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_836356c1d9fb7389(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_836356C1D9FB7389,
        GROUP_NAME,
        "count_rust_i_available_versions_src_836356c1d9fb7389"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_836356c1d9fb7389)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_836356c1d9fb7389)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_836356c1d9fb7389)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_836356c1d9fb7389)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_836356c1d9fb7389)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_836356c1d9fb7389)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_836356c1d9fb7389)]
    #[bench::zero_run(args = (7usize), setup = setup_native_836356c1d9fb7389)]
    #[bench::space_run(args = (8usize), setup = setup_native_836356c1d9fb7389)]
    #[bench::newline_run(args = (9usize), setup = setup_native_836356c1d9fb7389)]
    #[bench::alternating(args = (10usize), setup = setup_native_836356c1d9fb7389)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_836356c1d9fb7389)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_836356c1d9fb7389)]
    fn native_836356c1d9fb7389(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_836356c1d9fb7389"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_836356c1d9fb7389(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_836356C1D9FB7389,
        GROUP_NAME,
        "count_rust_i_available_versions_src_836356c1d9fb7389"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_836356c1d9fb7389)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_836356c1d9fb7389)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_836356c1d9fb7389)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_836356c1d9fb7389)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_836356c1d9fb7389)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_836356c1d9fb7389)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_836356c1d9fb7389)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_836356c1d9fb7389)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_836356c1d9fb7389)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_836356c1d9fb7389)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_836356c1d9fb7389)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_836356c1d9fb7389)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_836356c1d9fb7389)]
    fn reference_836356c1d9fb7389(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_836356c1d9fb7389"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9727d69a99a4a1e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9727D69A99A4A1E0,
        GROUP_NAME,
        "count_rust_bmatch_b_bif_b_9727d69a99a4a1e0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9727d69a99a4a1e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9727d69a99a4a1e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9727d69a99a4a1e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9727d69a99a4a1e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9727d69a99a4a1e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9727d69a99a4a1e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9727d69a99a4a1e0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9727d69a99a4a1e0)]
    #[bench::space_run(args = (8usize), setup = setup_native_9727d69a99a4a1e0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9727d69a99a4a1e0)]
    #[bench::alternating(args = (10usize), setup = setup_native_9727d69a99a4a1e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9727d69a99a4a1e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9727d69a99a4a1e0)]
    fn native_9727d69a99a4a1e0(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9727d69a99a4a1e0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9727d69a99a4a1e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9727D69A99A4A1E0,
        GROUP_NAME,
        "count_rust_bmatch_b_bif_b_9727d69a99a4a1e0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9727d69a99a4a1e0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9727d69a99a4a1e0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9727d69a99a4a1e0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9727d69a99a4a1e0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9727d69a99a4a1e0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9727d69a99a4a1e0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9727d69a99a4a1e0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9727d69a99a4a1e0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9727d69a99a4a1e0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9727d69a99a4a1e0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9727d69a99a4a1e0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9727d69a99a4a1e0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9727d69a99a4a1e0)]
    fn reference_9727d69a99a4a1e0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9727d69a99a4a1e0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_210792446ed70a5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_210792446ED70A5A,
        GROUP_NAME,
        "count_rust_i_b_native_path_210792446ed70a5a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_210792446ed70a5a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_210792446ed70a5a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_210792446ed70a5a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_210792446ed70a5a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_210792446ed70a5a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_210792446ed70a5a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_210792446ed70a5a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_210792446ed70a5a)]
    #[bench::space_run(args = (8usize), setup = setup_native_210792446ed70a5a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_210792446ed70a5a)]
    #[bench::alternating(args = (10usize), setup = setup_native_210792446ed70a5a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_210792446ed70a5a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_210792446ed70a5a)]
    fn native_210792446ed70a5a(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_210792446ed70a5a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_210792446ed70a5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_210792446ED70A5A,
        GROUP_NAME,
        "count_rust_i_b_native_path_210792446ed70a5a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_210792446ed70a5a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_210792446ed70a5a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_210792446ed70a5a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_210792446ed70a5a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_210792446ed70a5a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_210792446ed70a5a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_210792446ed70a5a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_210792446ed70a5a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_210792446ed70a5a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_210792446ed70a5a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_210792446ed70a5a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_210792446ed70a5a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_210792446ed70a5a)]
    fn reference_210792446ed70a5a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_210792446ed70a5a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1873ff98d330c96c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1873FF98D330C96C,
        GROUP_NAME,
        "count_rust_is_img_b_bsrc_1873ff98d330c96c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1873ff98d330c96c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1873ff98d330c96c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1873ff98d330c96c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1873ff98d330c96c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1873ff98d330c96c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1873ff98d330c96c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1873ff98d330c96c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1873ff98d330c96c)]
    #[bench::space_run(args = (8usize), setup = setup_native_1873ff98d330c96c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1873ff98d330c96c)]
    #[bench::alternating(args = (10usize), setup = setup_native_1873ff98d330c96c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1873ff98d330c96c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1873ff98d330c96c)]
    fn native_1873ff98d330c96c(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1873ff98d330c96c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1873ff98d330c96c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1873FF98D330C96C,
        GROUP_NAME,
        "count_rust_is_img_b_bsrc_1873ff98d330c96c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1873ff98d330c96c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1873ff98d330c96c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1873ff98d330c96c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1873ff98d330c96c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1873ff98d330c96c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1873ff98d330c96c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1873ff98d330c96c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1873ff98d330c96c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1873ff98d330c96c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1873ff98d330c96c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1873ff98d330c96c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1873ff98d330c96c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1873ff98d330c96c)]
    fn reference_1873ff98d330c96c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1873ff98d330c96c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b3e8e663708691cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B3E8E663708691CB,
        GROUP_NAME,
        "count_rust_0_9_s_st_b3e8e663708691cb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b3e8e663708691cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b3e8e663708691cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b3e8e663708691cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b3e8e663708691cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b3e8e663708691cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b3e8e663708691cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b3e8e663708691cb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b3e8e663708691cb)]
    #[bench::space_run(args = (8usize), setup = setup_native_b3e8e663708691cb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b3e8e663708691cb)]
    #[bench::alternating(args = (10usize), setup = setup_native_b3e8e663708691cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b3e8e663708691cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b3e8e663708691cb)]
    fn native_b3e8e663708691cb(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b3e8e663708691cb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b3e8e663708691cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B3E8E663708691CB,
        GROUP_NAME,
        "count_rust_0_9_s_st_b3e8e663708691cb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b3e8e663708691cb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b3e8e663708691cb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b3e8e663708691cb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b3e8e663708691cb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b3e8e663708691cb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b3e8e663708691cb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b3e8e663708691cb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b3e8e663708691cb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b3e8e663708691cb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b3e8e663708691cb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b3e8e663708691cb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b3e8e663708691cb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b3e8e663708691cb)]
    fn reference_b3e8e663708691cb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b3e8e663708691cb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_15be42b630c21a97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_15BE42B630C21A97, GROUP_NAME, "count_rust_u_2_15be42b630c21a97")]
    #[bench::empty(args = (0usize), setup = setup_native_15be42b630c21a97)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_15be42b630c21a97)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_15be42b630c21a97)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_15be42b630c21a97)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_15be42b630c21a97)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_15be42b630c21a97)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_15be42b630c21a97)]
    #[bench::zero_run(args = (7usize), setup = setup_native_15be42b630c21a97)]
    #[bench::space_run(args = (8usize), setup = setup_native_15be42b630c21a97)]
    #[bench::newline_run(args = (9usize), setup = setup_native_15be42b630c21a97)]
    #[bench::alternating(args = (10usize), setup = setup_native_15be42b630c21a97)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_15be42b630c21a97)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_15be42b630c21a97)]
    fn native_15be42b630c21a97(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_15be42b630c21a97"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_15be42b630c21a97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_15BE42B630C21A97,
        GROUP_NAME,
        "count_rust_u_2_15be42b630c21a97"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_15be42b630c21a97)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_15be42b630c21a97)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_15be42b630c21a97)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_15be42b630c21a97)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_15be42b630c21a97)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_15be42b630c21a97)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_15be42b630c21a97)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_15be42b630c21a97)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_15be42b630c21a97)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_15be42b630c21a97)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_15be42b630c21a97)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_15be42b630c21a97)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_15be42b630c21a97)]
    fn reference_15be42b630c21a97(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_15be42b630c21a97"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aac3b8085fbc9d59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AAC3B8085FBC9D59,
        GROUP_NAME,
        "count_rust_w_p_key_webpack_aac3b8085fbc9d59"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aac3b8085fbc9d59)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aac3b8085fbc9d59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aac3b8085fbc9d59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aac3b8085fbc9d59)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aac3b8085fbc9d59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aac3b8085fbc9d59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aac3b8085fbc9d59)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aac3b8085fbc9d59)]
    #[bench::space_run(args = (8usize), setup = setup_native_aac3b8085fbc9d59)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aac3b8085fbc9d59)]
    #[bench::alternating(args = (10usize), setup = setup_native_aac3b8085fbc9d59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aac3b8085fbc9d59)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aac3b8085fbc9d59)]
    fn native_aac3b8085fbc9d59(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aac3b8085fbc9d59"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aac3b8085fbc9d59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AAC3B8085FBC9D59,
        GROUP_NAME,
        "count_rust_w_p_key_webpack_aac3b8085fbc9d59"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aac3b8085fbc9d59)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aac3b8085fbc9d59)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aac3b8085fbc9d59)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aac3b8085fbc9d59)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aac3b8085fbc9d59)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aac3b8085fbc9d59)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aac3b8085fbc9d59)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aac3b8085fbc9d59)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aac3b8085fbc9d59)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aac3b8085fbc9d59)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aac3b8085fbc9d59)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aac3b8085fbc9d59)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aac3b8085fbc9d59)]
    fn reference_aac3b8085fbc9d59(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aac3b8085fbc9d59"
        );
        std::hint::black_box(result)
    }
    fn setup_native_730d27e94cb8c764(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_730D27E94CB8C764,
        GROUP_NAME,
        "count_rust_i_pas_wo_r_730d27e94cb8c764"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_730d27e94cb8c764)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_730d27e94cb8c764)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_730d27e94cb8c764)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_730d27e94cb8c764)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_730d27e94cb8c764)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_730d27e94cb8c764)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_730d27e94cb8c764)]
    #[bench::zero_run(args = (7usize), setup = setup_native_730d27e94cb8c764)]
    #[bench::space_run(args = (8usize), setup = setup_native_730d27e94cb8c764)]
    #[bench::newline_run(args = (9usize), setup = setup_native_730d27e94cb8c764)]
    #[bench::alternating(args = (10usize), setup = setup_native_730d27e94cb8c764)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_730d27e94cb8c764)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_730d27e94cb8c764)]
    fn native_730d27e94cb8c764(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_730d27e94cb8c764"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_730d27e94cb8c764(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_730D27E94CB8C764,
        GROUP_NAME,
        "count_rust_i_pas_wo_r_730d27e94cb8c764"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_730d27e94cb8c764)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_730d27e94cb8c764)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_730d27e94cb8c764)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_730d27e94cb8c764)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_730d27e94cb8c764)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_730d27e94cb8c764)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_730d27e94cb8c764)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_730d27e94cb8c764)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_730d27e94cb8c764)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_730d27e94cb8c764)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_730d27e94cb8c764)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_730d27e94cb8c764)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_730d27e94cb8c764)]
    fn reference_730d27e94cb8c764(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_730d27e94cb8c764"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c8372480288b207d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C8372480288B207D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_c8372480288b207d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c8372480288b207d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c8372480288b207d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c8372480288b207d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c8372480288b207d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c8372480288b207d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c8372480288b207d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c8372480288b207d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c8372480288b207d)]
    #[bench::space_run(args = (8usize), setup = setup_native_c8372480288b207d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c8372480288b207d)]
    #[bench::alternating(args = (10usize), setup = setup_native_c8372480288b207d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c8372480288b207d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c8372480288b207d)]
    fn native_c8372480288b207d(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c8372480288b207d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c8372480288b207d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C8372480288B207D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_c8372480288b207d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c8372480288b207d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c8372480288b207d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c8372480288b207d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c8372480288b207d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c8372480288b207d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c8372480288b207d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c8372480288b207d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c8372480288b207d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c8372480288b207d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c8372480288b207d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c8372480288b207d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c8372480288b207d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c8372480288b207d)]
    fn reference_c8372480288b207d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c8372480288b207d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e491804d444c2b05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E491804D444C2B05,
        GROUP_NAME,
        "count_rust_p_any_e491804d444c2b05"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e491804d444c2b05)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e491804d444c2b05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e491804d444c2b05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e491804d444c2b05)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e491804d444c2b05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e491804d444c2b05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e491804d444c2b05)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e491804d444c2b05)]
    #[bench::space_run(args = (8usize), setup = setup_native_e491804d444c2b05)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e491804d444c2b05)]
    #[bench::alternating(args = (10usize), setup = setup_native_e491804d444c2b05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e491804d444c2b05)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e491804d444c2b05)]
    fn native_e491804d444c2b05(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e491804d444c2b05"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e491804d444c2b05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E491804D444C2B05,
        GROUP_NAME,
        "count_rust_p_any_e491804d444c2b05"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e491804d444c2b05)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e491804d444c2b05)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e491804d444c2b05)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e491804d444c2b05)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e491804d444c2b05)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e491804d444c2b05)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e491804d444c2b05)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e491804d444c2b05)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e491804d444c2b05)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e491804d444c2b05)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e491804d444c2b05)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e491804d444c2b05)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e491804d444c2b05)]
    fn reference_e491804d444c2b05(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e491804d444c2b05"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f5fe1027ced4a05f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F5FE1027CED4A05F,
        GROUP_NAME,
        "count_rust_i_commit_transaction_commit_f5fe1027ced4a05f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f5fe1027ced4a05f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f5fe1027ced4a05f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f5fe1027ced4a05f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f5fe1027ced4a05f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f5fe1027ced4a05f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f5fe1027ced4a05f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f5fe1027ced4a05f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f5fe1027ced4a05f)]
    #[bench::space_run(args = (8usize), setup = setup_native_f5fe1027ced4a05f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f5fe1027ced4a05f)]
    #[bench::alternating(args = (10usize), setup = setup_native_f5fe1027ced4a05f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f5fe1027ced4a05f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f5fe1027ced4a05f)]
    fn native_f5fe1027ced4a05f(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f5fe1027ced4a05f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f5fe1027ced4a05f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F5FE1027CED4A05F,
        GROUP_NAME,
        "count_rust_i_commit_transaction_commit_f5fe1027ced4a05f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f5fe1027ced4a05f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f5fe1027ced4a05f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f5fe1027ced4a05f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f5fe1027ced4a05f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f5fe1027ced4a05f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f5fe1027ced4a05f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f5fe1027ced4a05f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f5fe1027ced4a05f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f5fe1027ced4a05f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f5fe1027ced4a05f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f5fe1027ced4a05f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f5fe1027ced4a05f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f5fe1027ced4a05f)]
    fn reference_f5fe1027ced4a05f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f5fe1027ced4a05f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bdb7362a940f2b00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BDB7362A940F2B00,
        GROUP_NAME,
        "count_rust_i_ja_jp_jap_bdb7362a940f2b00"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bdb7362a940f2b00)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bdb7362a940f2b00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bdb7362a940f2b00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bdb7362a940f2b00)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bdb7362a940f2b00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bdb7362a940f2b00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bdb7362a940f2b00)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bdb7362a940f2b00)]
    #[bench::space_run(args = (8usize), setup = setup_native_bdb7362a940f2b00)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bdb7362a940f2b00)]
    #[bench::alternating(args = (10usize), setup = setup_native_bdb7362a940f2b00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bdb7362a940f2b00)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bdb7362a940f2b00)]
    fn native_bdb7362a940f2b00(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bdb7362a940f2b00"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bdb7362a940f2b00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BDB7362A940F2B00,
        GROUP_NAME,
        "count_rust_i_ja_jp_jap_bdb7362a940f2b00"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bdb7362a940f2b00)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bdb7362a940f2b00)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bdb7362a940f2b00)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bdb7362a940f2b00)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bdb7362a940f2b00)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bdb7362a940f2b00)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bdb7362a940f2b00)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bdb7362a940f2b00)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bdb7362a940f2b00)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bdb7362a940f2b00)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bdb7362a940f2b00)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bdb7362a940f2b00)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bdb7362a940f2b00)]
    fn reference_bdb7362a940f2b00(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bdb7362a940f2b00"
        );
        std::hint::black_box(result)
    }
    fn setup_native_62086cdc52d20406(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_62086CDC52D20406,
        GROUP_NAME,
        "count_rust_i_0_9_0_62086cdc52d20406"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_62086cdc52d20406)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_62086cdc52d20406)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_62086cdc52d20406)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_62086cdc52d20406)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_62086cdc52d20406)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_62086cdc52d20406)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_62086cdc52d20406)]
    #[bench::zero_run(args = (7usize), setup = setup_native_62086cdc52d20406)]
    #[bench::space_run(args = (8usize), setup = setup_native_62086cdc52d20406)]
    #[bench::newline_run(args = (9usize), setup = setup_native_62086cdc52d20406)]
    #[bench::alternating(args = (10usize), setup = setup_native_62086cdc52d20406)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_62086cdc52d20406)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_62086cdc52d20406)]
    fn native_62086cdc52d20406(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_62086cdc52d20406"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_62086cdc52d20406(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_62086CDC52D20406,
        GROUP_NAME,
        "count_rust_i_0_9_0_62086cdc52d20406"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_62086cdc52d20406)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_62086cdc52d20406)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_62086cdc52d20406)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_62086cdc52d20406)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_62086cdc52d20406)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_62086cdc52d20406)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_62086cdc52d20406)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_62086cdc52d20406)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_62086cdc52d20406)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_62086cdc52d20406)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_62086cdc52d20406)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_62086cdc52d20406)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_62086cdc52d20406)]
    fn reference_62086cdc52d20406(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_62086cdc52d20406"
        );
        std::hint::black_box(result)
    }
    fn setup_native_27078445b2ceea12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_27078445B2CEEA12,
        GROUP_NAME,
        "count_rust_d_w_s_open_27078445b2ceea12"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_27078445b2ceea12)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_27078445b2ceea12)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_27078445b2ceea12)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_27078445b2ceea12)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_27078445b2ceea12)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_27078445b2ceea12)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_27078445b2ceea12)]
    #[bench::zero_run(args = (7usize), setup = setup_native_27078445b2ceea12)]
    #[bench::space_run(args = (8usize), setup = setup_native_27078445b2ceea12)]
    #[bench::newline_run(args = (9usize), setup = setup_native_27078445b2ceea12)]
    #[bench::alternating(args = (10usize), setup = setup_native_27078445b2ceea12)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_27078445b2ceea12)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_27078445b2ceea12)]
    fn native_27078445b2ceea12(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_27078445b2ceea12"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_27078445b2ceea12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_27078445B2CEEA12,
        GROUP_NAME,
        "count_rust_d_w_s_open_27078445b2ceea12"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_27078445b2ceea12)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_27078445b2ceea12)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_27078445b2ceea12)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_27078445b2ceea12)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_27078445b2ceea12)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_27078445b2ceea12)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_27078445b2ceea12)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_27078445b2ceea12)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_27078445b2ceea12)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_27078445b2ceea12)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_27078445b2ceea12)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_27078445b2ceea12)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_27078445b2ceea12)]
    fn reference_27078445b2ceea12(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_27078445b2ceea12"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d5126d7074b42ceb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D5126D7074B42CEB,
        GROUP_NAME,
        "count_rust_s_s_d_s_d5126d7074b42ceb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d5126d7074b42ceb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d5126d7074b42ceb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d5126d7074b42ceb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d5126d7074b42ceb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d5126d7074b42ceb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d5126d7074b42ceb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d5126d7074b42ceb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d5126d7074b42ceb)]
    #[bench::space_run(args = (8usize), setup = setup_native_d5126d7074b42ceb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d5126d7074b42ceb)]
    #[bench::alternating(args = (10usize), setup = setup_native_d5126d7074b42ceb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d5126d7074b42ceb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d5126d7074b42ceb)]
    fn native_d5126d7074b42ceb(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d5126d7074b42ceb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d5126d7074b42ceb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D5126D7074B42CEB,
        GROUP_NAME,
        "count_rust_s_s_d_s_d5126d7074b42ceb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d5126d7074b42ceb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d5126d7074b42ceb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d5126d7074b42ceb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d5126d7074b42ceb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d5126d7074b42ceb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d5126d7074b42ceb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d5126d7074b42ceb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d5126d7074b42ceb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d5126d7074b42ceb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d5126d7074b42ceb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d5126d7074b42ceb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d5126d7074b42ceb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d5126d7074b42ceb)]
    fn reference_d5126d7074b42ceb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d5126d7074b42ceb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0aa6f9b16894317f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0AA6F9B16894317F,
        GROUP_NAME,
        "count_rust_p_file_p_line_0aa6f9b16894317f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0aa6f9b16894317f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0aa6f9b16894317f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0aa6f9b16894317f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0aa6f9b16894317f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0aa6f9b16894317f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0aa6f9b16894317f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0aa6f9b16894317f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0aa6f9b16894317f)]
    #[bench::space_run(args = (8usize), setup = setup_native_0aa6f9b16894317f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0aa6f9b16894317f)]
    #[bench::alternating(args = (10usize), setup = setup_native_0aa6f9b16894317f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0aa6f9b16894317f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0aa6f9b16894317f)]
    fn native_0aa6f9b16894317f(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0aa6f9b16894317f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0aa6f9b16894317f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0AA6F9B16894317F,
        GROUP_NAME,
        "count_rust_p_file_p_line_0aa6f9b16894317f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0aa6f9b16894317f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0aa6f9b16894317f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0aa6f9b16894317f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0aa6f9b16894317f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0aa6f9b16894317f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0aa6f9b16894317f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0aa6f9b16894317f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0aa6f9b16894317f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0aa6f9b16894317f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0aa6f9b16894317f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0aa6f9b16894317f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0aa6f9b16894317f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0aa6f9b16894317f)]
    fn reference_0aa6f9b16894317f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0aa6f9b16894317f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b4908d711fc89f9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B4908D711FC89F9B,
        GROUP_NAME,
        "count_rust_d_d_s_error_b4908d711fc89f9b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b4908d711fc89f9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b4908d711fc89f9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b4908d711fc89f9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b4908d711fc89f9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b4908d711fc89f9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b4908d711fc89f9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b4908d711fc89f9b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b4908d711fc89f9b)]
    #[bench::space_run(args = (8usize), setup = setup_native_b4908d711fc89f9b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b4908d711fc89f9b)]
    #[bench::alternating(args = (10usize), setup = setup_native_b4908d711fc89f9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b4908d711fc89f9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b4908d711fc89f9b)]
    fn native_b4908d711fc89f9b(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b4908d711fc89f9b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b4908d711fc89f9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B4908D711FC89F9B,
        GROUP_NAME,
        "count_rust_d_d_s_error_b4908d711fc89f9b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b4908d711fc89f9b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b4908d711fc89f9b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b4908d711fc89f9b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b4908d711fc89f9b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b4908d711fc89f9b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b4908d711fc89f9b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b4908d711fc89f9b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b4908d711fc89f9b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b4908d711fc89f9b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b4908d711fc89f9b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b4908d711fc89f9b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b4908d711fc89f9b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b4908d711fc89f9b)]
    fn reference_b4908d711fc89f9b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b4908d711fc89f9b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f1aeab2cb61199f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F1AEAB2CB61199F1,
        GROUP_NAME,
        "count_rust_a_za_z0_9_f1aeab2cb61199f1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f1aeab2cb61199f1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f1aeab2cb61199f1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f1aeab2cb61199f1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f1aeab2cb61199f1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f1aeab2cb61199f1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f1aeab2cb61199f1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f1aeab2cb61199f1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f1aeab2cb61199f1)]
    #[bench::space_run(args = (8usize), setup = setup_native_f1aeab2cb61199f1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f1aeab2cb61199f1)]
    #[bench::alternating(args = (10usize), setup = setup_native_f1aeab2cb61199f1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f1aeab2cb61199f1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f1aeab2cb61199f1)]
    fn native_f1aeab2cb61199f1(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f1aeab2cb61199f1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f1aeab2cb61199f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F1AEAB2CB61199F1,
        GROUP_NAME,
        "count_rust_a_za_z0_9_f1aeab2cb61199f1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f1aeab2cb61199f1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f1aeab2cb61199f1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f1aeab2cb61199f1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f1aeab2cb61199f1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f1aeab2cb61199f1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f1aeab2cb61199f1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f1aeab2cb61199f1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f1aeab2cb61199f1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f1aeab2cb61199f1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f1aeab2cb61199f1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f1aeab2cb61199f1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f1aeab2cb61199f1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f1aeab2cb61199f1)]
    fn reference_f1aeab2cb61199f1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f1aeab2cb61199f1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e0512f659fa3bd19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E0512F659FA3BD19,
        GROUP_NAME,
        "count_rust_d_ms_s_min_e0512f659fa3bd19"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e0512f659fa3bd19)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e0512f659fa3bd19)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e0512f659fa3bd19)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e0512f659fa3bd19)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e0512f659fa3bd19)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e0512f659fa3bd19)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e0512f659fa3bd19)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e0512f659fa3bd19)]
    #[bench::space_run(args = (8usize), setup = setup_native_e0512f659fa3bd19)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e0512f659fa3bd19)]
    #[bench::alternating(args = (10usize), setup = setup_native_e0512f659fa3bd19)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e0512f659fa3bd19)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e0512f659fa3bd19)]
    fn native_e0512f659fa3bd19(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e0512f659fa3bd19"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0512f659fa3bd19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0512F659FA3BD19,
        GROUP_NAME,
        "count_rust_d_ms_s_min_e0512f659fa3bd19"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0512f659fa3bd19)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0512f659fa3bd19)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0512f659fa3bd19)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0512f659fa3bd19)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0512f659fa3bd19)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0512f659fa3bd19)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0512f659fa3bd19)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0512f659fa3bd19)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0512f659fa3bd19)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0512f659fa3bd19)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0512f659fa3bd19)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0512f659fa3bd19)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0512f659fa3bd19)]
    fn reference_e0512f659fa3bd19(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0512f659fa3bd19"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8514af756f066b7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8514AF756F066B7A,
        GROUP_NAME,
        "count_rust_pattern_8514af756f066b7a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8514af756f066b7a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8514af756f066b7a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8514af756f066b7a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8514af756f066b7a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8514af756f066b7a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8514af756f066b7a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8514af756f066b7a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8514af756f066b7a)]
    #[bench::space_run(args = (8usize), setup = setup_native_8514af756f066b7a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8514af756f066b7a)]
    #[bench::alternating(args = (10usize), setup = setup_native_8514af756f066b7a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8514af756f066b7a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8514af756f066b7a)]
    fn native_8514af756f066b7a(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8514af756f066b7a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8514af756f066b7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8514AF756F066B7A,
        GROUP_NAME,
        "count_rust_pattern_8514af756f066b7a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8514af756f066b7a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8514af756f066b7a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8514af756f066b7a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8514af756f066b7a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8514af756f066b7a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8514af756f066b7a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8514af756f066b7a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8514af756f066b7a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8514af756f066b7a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8514af756f066b7a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8514af756f066b7a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8514af756f066b7a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8514af756f066b7a)]
    fn reference_8514af756f066b7a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8514af756f066b7a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bb19898e48781b8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BB19898E48781B8D,
        GROUP_NAME,
        "count_rust_i_d_b_kmgt_bb19898e48781b8d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bb19898e48781b8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bb19898e48781b8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bb19898e48781b8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bb19898e48781b8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bb19898e48781b8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bb19898e48781b8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bb19898e48781b8d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bb19898e48781b8d)]
    #[bench::space_run(args = (8usize), setup = setup_native_bb19898e48781b8d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bb19898e48781b8d)]
    #[bench::alternating(args = (10usize), setup = setup_native_bb19898e48781b8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bb19898e48781b8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bb19898e48781b8d)]
    fn native_bb19898e48781b8d(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bb19898e48781b8d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb19898e48781b8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB19898E48781B8D,
        GROUP_NAME,
        "count_rust_i_d_b_kmgt_bb19898e48781b8d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb19898e48781b8d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb19898e48781b8d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb19898e48781b8d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb19898e48781b8d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb19898e48781b8d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb19898e48781b8d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb19898e48781b8d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb19898e48781b8d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb19898e48781b8d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb19898e48781b8d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb19898e48781b8d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb19898e48781b8d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb19898e48781b8d)]
    fn reference_bb19898e48781b8d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb19898e48781b8d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6837c081a3d85dca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6837C081A3D85DCA,
        GROUP_NAME,
        "count_rust_i_con_prn_aux_6837c081a3d85dca"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6837c081a3d85dca)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6837c081a3d85dca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6837c081a3d85dca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6837c081a3d85dca)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6837c081a3d85dca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6837c081a3d85dca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6837c081a3d85dca)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6837c081a3d85dca)]
    #[bench::space_run(args = (8usize), setup = setup_native_6837c081a3d85dca)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6837c081a3d85dca)]
    #[bench::alternating(args = (10usize), setup = setup_native_6837c081a3d85dca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6837c081a3d85dca)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6837c081a3d85dca)]
    fn native_6837c081a3d85dca(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6837c081a3d85dca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6837c081a3d85dca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6837C081A3D85DCA,
        GROUP_NAME,
        "count_rust_i_con_prn_aux_6837c081a3d85dca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6837c081a3d85dca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6837c081a3d85dca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6837c081a3d85dca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6837c081a3d85dca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6837c081a3d85dca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6837c081a3d85dca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6837c081a3d85dca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6837c081a3d85dca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6837c081a3d85dca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6837c081a3d85dca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6837c081a3d85dca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6837c081a3d85dca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6837c081a3d85dca)]
    fn reference_6837c081a3d85dca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6837c081a3d85dca"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e296d4cf55aba0bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E296D4CF55ABA0BB,
        GROUP_NAME,
        "count_rust_i_abort_transaction_rollback_e296d4cf55aba0bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e296d4cf55aba0bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e296d4cf55aba0bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e296d4cf55aba0bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e296d4cf55aba0bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e296d4cf55aba0bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e296d4cf55aba0bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e296d4cf55aba0bb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e296d4cf55aba0bb)]
    #[bench::space_run(args = (8usize), setup = setup_native_e296d4cf55aba0bb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e296d4cf55aba0bb)]
    #[bench::alternating(args = (10usize), setup = setup_native_e296d4cf55aba0bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e296d4cf55aba0bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e296d4cf55aba0bb)]
    fn native_e296d4cf55aba0bb(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e296d4cf55aba0bb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e296d4cf55aba0bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E296D4CF55ABA0BB,
        GROUP_NAME,
        "count_rust_i_abort_transaction_rollback_e296d4cf55aba0bb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e296d4cf55aba0bb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e296d4cf55aba0bb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e296d4cf55aba0bb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e296d4cf55aba0bb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e296d4cf55aba0bb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e296d4cf55aba0bb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e296d4cf55aba0bb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e296d4cf55aba0bb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e296d4cf55aba0bb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e296d4cf55aba0bb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e296d4cf55aba0bb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e296d4cf55aba0bb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e296d4cf55aba0bb)]
    fn reference_e296d4cf55aba0bb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e296d4cf55aba0bb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ebeb8d8b0bf0c6b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EBEB8D8B0BF0C6B6,
        GROUP_NAME,
        "count_rust_i_start_transaction_begin_ebeb8d8b0bf0c6b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ebeb8d8b0bf0c6b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ebeb8d8b0bf0c6b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ebeb8d8b0bf0c6b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ebeb8d8b0bf0c6b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ebeb8d8b0bf0c6b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ebeb8d8b0bf0c6b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ebeb8d8b0bf0c6b6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ebeb8d8b0bf0c6b6)]
    #[bench::space_run(args = (8usize), setup = setup_native_ebeb8d8b0bf0c6b6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ebeb8d8b0bf0c6b6)]
    #[bench::alternating(args = (10usize), setup = setup_native_ebeb8d8b0bf0c6b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ebeb8d8b0bf0c6b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ebeb8d8b0bf0c6b6)]
    fn native_ebeb8d8b0bf0c6b6(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ebeb8d8b0bf0c6b6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ebeb8d8b0bf0c6b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EBEB8D8B0BF0C6B6,
        GROUP_NAME,
        "count_rust_i_start_transaction_begin_ebeb8d8b0bf0c6b6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ebeb8d8b0bf0c6b6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ebeb8d8b0bf0c6b6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ebeb8d8b0bf0c6b6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ebeb8d8b0bf0c6b6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ebeb8d8b0bf0c6b6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ebeb8d8b0bf0c6b6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ebeb8d8b0bf0c6b6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ebeb8d8b0bf0c6b6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ebeb8d8b0bf0c6b6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ebeb8d8b0bf0c6b6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ebeb8d8b0bf0c6b6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ebeb8d8b0bf0c6b6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ebeb8d8b0bf0c6b6)]
    fn reference_ebeb8d8b0bf0c6b6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ebeb8d8b0bf0c6b6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eb77a5da624d656e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EB77A5DA624D656E,
        GROUP_NAME,
        "count_rust_linux_platform_0_9_eb77a5da624d656e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eb77a5da624d656e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eb77a5da624d656e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eb77a5da624d656e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eb77a5da624d656e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eb77a5da624d656e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eb77a5da624d656e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eb77a5da624d656e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eb77a5da624d656e)]
    #[bench::space_run(args = (8usize), setup = setup_native_eb77a5da624d656e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eb77a5da624d656e)]
    #[bench::alternating(args = (10usize), setup = setup_native_eb77a5da624d656e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eb77a5da624d656e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eb77a5da624d656e)]
    fn native_eb77a5da624d656e(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eb77a5da624d656e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eb77a5da624d656e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EB77A5DA624D656E,
        GROUP_NAME,
        "count_rust_linux_platform_0_9_eb77a5da624d656e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eb77a5da624d656e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eb77a5da624d656e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eb77a5da624d656e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eb77a5da624d656e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eb77a5da624d656e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eb77a5da624d656e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eb77a5da624d656e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eb77a5da624d656e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eb77a5da624d656e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eb77a5da624d656e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eb77a5da624d656e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eb77a5da624d656e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eb77a5da624d656e)]
    fn reference_eb77a5da624d656e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eb77a5da624d656e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5456c23460ae6943(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5456C23460AE6943,
        GROUP_NAME,
        "count_rust_v0_0_4_d_5456c23460ae6943"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5456c23460ae6943)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5456c23460ae6943)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5456c23460ae6943)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5456c23460ae6943)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5456c23460ae6943)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5456c23460ae6943)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5456c23460ae6943)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5456c23460ae6943)]
    #[bench::space_run(args = (8usize), setup = setup_native_5456c23460ae6943)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5456c23460ae6943)]
    #[bench::alternating(args = (10usize), setup = setup_native_5456c23460ae6943)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5456c23460ae6943)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5456c23460ae6943)]
    fn native_5456c23460ae6943(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5456c23460ae6943"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5456c23460ae6943(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5456C23460AE6943,
        GROUP_NAME,
        "count_rust_v0_0_4_d_5456c23460ae6943"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5456c23460ae6943)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5456c23460ae6943)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5456c23460ae6943)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5456c23460ae6943)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5456c23460ae6943)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5456c23460ae6943)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5456c23460ae6943)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5456c23460ae6943)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5456c23460ae6943)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5456c23460ae6943)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5456c23460ae6943)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5456c23460ae6943)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5456c23460ae6943)]
    fn reference_5456c23460ae6943(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5456c23460ae6943"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a05bb062b9aea417(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A05BB062B9AEA417,
        GROUP_NAME,
        "count_rust_i_a_z0_9_a05bb062b9aea417"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a05bb062b9aea417)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a05bb062b9aea417)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a05bb062b9aea417)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a05bb062b9aea417)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a05bb062b9aea417)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a05bb062b9aea417)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a05bb062b9aea417)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a05bb062b9aea417)]
    #[bench::space_run(args = (8usize), setup = setup_native_a05bb062b9aea417)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a05bb062b9aea417)]
    #[bench::alternating(args = (10usize), setup = setup_native_a05bb062b9aea417)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a05bb062b9aea417)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a05bb062b9aea417)]
    fn native_a05bb062b9aea417(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a05bb062b9aea417"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a05bb062b9aea417(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A05BB062B9AEA417,
        GROUP_NAME,
        "count_rust_i_a_z0_9_a05bb062b9aea417"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a05bb062b9aea417)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a05bb062b9aea417)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a05bb062b9aea417)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a05bb062b9aea417)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a05bb062b9aea417)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a05bb062b9aea417)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a05bb062b9aea417)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a05bb062b9aea417)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a05bb062b9aea417)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a05bb062b9aea417)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a05bb062b9aea417)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a05bb062b9aea417)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a05bb062b9aea417)]
    fn reference_a05bb062b9aea417(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a05bb062b9aea417"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aae9916242ad4d11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AAE9916242AD4D11,
        GROUP_NAME,
        "count_rust_docker_podman_s_run_aae9916242ad4d11"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aae9916242ad4d11)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aae9916242ad4d11)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aae9916242ad4d11)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aae9916242ad4d11)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aae9916242ad4d11)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aae9916242ad4d11)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aae9916242ad4d11)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aae9916242ad4d11)]
    #[bench::space_run(args = (8usize), setup = setup_native_aae9916242ad4d11)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aae9916242ad4d11)]
    #[bench::alternating(args = (10usize), setup = setup_native_aae9916242ad4d11)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aae9916242ad4d11)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aae9916242ad4d11)]
    fn native_aae9916242ad4d11(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aae9916242ad4d11"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aae9916242ad4d11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AAE9916242AD4D11,
        GROUP_NAME,
        "count_rust_docker_podman_s_run_aae9916242ad4d11"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aae9916242ad4d11)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aae9916242ad4d11)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aae9916242ad4d11)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aae9916242ad4d11)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aae9916242ad4d11)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aae9916242ad4d11)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aae9916242ad4d11)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aae9916242ad4d11)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aae9916242ad4d11)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aae9916242ad4d11)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aae9916242ad4d11)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aae9916242ad4d11)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aae9916242ad4d11)]
    fn reference_aae9916242ad4d11(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aae9916242ad4d11"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f64d9eac685e4cf7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F64D9EAC685E4CF7,
        GROUP_NAME,
        "count_rust_docker_podman_s_exec_f64d9eac685e4cf7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f64d9eac685e4cf7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f64d9eac685e4cf7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f64d9eac685e4cf7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f64d9eac685e4cf7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f64d9eac685e4cf7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f64d9eac685e4cf7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f64d9eac685e4cf7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f64d9eac685e4cf7)]
    #[bench::space_run(args = (8usize), setup = setup_native_f64d9eac685e4cf7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f64d9eac685e4cf7)]
    #[bench::alternating(args = (10usize), setup = setup_native_f64d9eac685e4cf7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f64d9eac685e4cf7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f64d9eac685e4cf7)]
    fn native_f64d9eac685e4cf7(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f64d9eac685e4cf7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f64d9eac685e4cf7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F64D9EAC685E4CF7,
        GROUP_NAME,
        "count_rust_docker_podman_s_exec_f64d9eac685e4cf7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f64d9eac685e4cf7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f64d9eac685e4cf7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f64d9eac685e4cf7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f64d9eac685e4cf7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f64d9eac685e4cf7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f64d9eac685e4cf7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f64d9eac685e4cf7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f64d9eac685e4cf7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f64d9eac685e4cf7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f64d9eac685e4cf7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f64d9eac685e4cf7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f64d9eac685e4cf7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f64d9eac685e4cf7)]
    fn reference_f64d9eac685e4cf7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f64d9eac685e4cf7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_190885e65fbfa878(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_190885E65FBFA878,
        GROUP_NAME,
        "count_rust_checkpoint_restartpoint_comp_190885e65fbfa878"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_190885e65fbfa878)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_190885e65fbfa878)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_190885e65fbfa878)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_190885e65fbfa878)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_190885e65fbfa878)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_190885e65fbfa878)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_190885e65fbfa878)]
    #[bench::zero_run(args = (7usize), setup = setup_native_190885e65fbfa878)]
    #[bench::space_run(args = (8usize), setup = setup_native_190885e65fbfa878)]
    #[bench::newline_run(args = (9usize), setup = setup_native_190885e65fbfa878)]
    #[bench::alternating(args = (10usize), setup = setup_native_190885e65fbfa878)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_190885e65fbfa878)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_190885e65fbfa878)]
    fn native_190885e65fbfa878(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_190885e65fbfa878"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_190885e65fbfa878(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_190885E65FBFA878,
        GROUP_NAME,
        "count_rust_checkpoint_restartpoint_comp_190885e65fbfa878"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_190885e65fbfa878)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_190885e65fbfa878)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_190885e65fbfa878)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_190885e65fbfa878)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_190885e65fbfa878)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_190885e65fbfa878)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_190885e65fbfa878)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_190885e65fbfa878)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_190885e65fbfa878)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_190885e65fbfa878)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_190885e65fbfa878)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_190885e65fbfa878)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_190885e65fbfa878)]
    fn reference_190885e65fbfa878(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_190885e65fbfa878"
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
                criterion::BenchmarkId::new(NATIVE_1B931C77EB1F1654.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1b931c77eb1f1654(regime);
                    bencher.iter(|| native_1b931c77eb1f1654(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B931C77EB1F1654.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b931c77eb1f1654(regime);
                    bencher.iter(|| reference_1b931c77eb1f1654(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9D7C46FFA1AD87F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9d7c46ffa1ad87f9(regime);
                    bencher.iter(|| native_9d7c46ffa1ad87f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D7C46FFA1AD87F9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d7c46ffa1ad87f9(regime);
                    bencher.iter(|| reference_9d7c46ffa1ad87f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_836356C1D9FB7389.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_836356c1d9fb7389(regime);
                    bencher.iter(|| native_836356c1d9fb7389(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_836356C1D9FB7389.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_836356c1d9fb7389(regime);
                    bencher.iter(|| reference_836356c1d9fb7389(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9727D69A99A4A1E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9727d69a99a4a1e0(regime);
                    bencher.iter(|| native_9727d69a99a4a1e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9727D69A99A4A1E0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9727d69a99a4a1e0(regime);
                    bencher.iter(|| reference_9727d69a99a4a1e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_210792446ED70A5A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_210792446ed70a5a(regime);
                    bencher.iter(|| native_210792446ed70a5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_210792446ED70A5A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_210792446ed70a5a(regime);
                    bencher.iter(|| reference_210792446ed70a5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1873FF98D330C96C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1873ff98d330c96c(regime);
                    bencher.iter(|| native_1873ff98d330c96c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1873FF98D330C96C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1873ff98d330c96c(regime);
                    bencher.iter(|| reference_1873ff98d330c96c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B3E8E663708691CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b3e8e663708691cb(regime);
                    bencher.iter(|| native_b3e8e663708691cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B3E8E663708691CB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b3e8e663708691cb(regime);
                    bencher.iter(|| reference_b3e8e663708691cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_15BE42B630C21A97.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_15be42b630c21a97(regime);
                    bencher.iter(|| native_15be42b630c21a97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_15BE42B630C21A97.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_15be42b630c21a97(regime);
                    bencher.iter(|| reference_15be42b630c21a97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AAC3B8085FBC9D59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aac3b8085fbc9d59(regime);
                    bencher.iter(|| native_aac3b8085fbc9d59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AAC3B8085FBC9D59.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aac3b8085fbc9d59(regime);
                    bencher.iter(|| reference_aac3b8085fbc9d59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_730D27E94CB8C764.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_730d27e94cb8c764(regime);
                    bencher.iter(|| native_730d27e94cb8c764(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_730D27E94CB8C764.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_730d27e94cb8c764(regime);
                    bencher.iter(|| reference_730d27e94cb8c764(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C8372480288B207D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c8372480288b207d(regime);
                    bencher.iter(|| native_c8372480288b207d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C8372480288B207D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c8372480288b207d(regime);
                    bencher.iter(|| reference_c8372480288b207d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E491804D444C2B05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e491804d444c2b05(regime);
                    bencher.iter(|| native_e491804d444c2b05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E491804D444C2B05.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e491804d444c2b05(regime);
                    bencher.iter(|| reference_e491804d444c2b05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F5FE1027CED4A05F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f5fe1027ced4a05f(regime);
                    bencher.iter(|| native_f5fe1027ced4a05f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F5FE1027CED4A05F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f5fe1027ced4a05f(regime);
                    bencher.iter(|| reference_f5fe1027ced4a05f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BDB7362A940F2B00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bdb7362a940f2b00(regime);
                    bencher.iter(|| native_bdb7362a940f2b00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BDB7362A940F2B00.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bdb7362a940f2b00(regime);
                    bencher.iter(|| reference_bdb7362a940f2b00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_62086CDC52D20406.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_62086cdc52d20406(regime);
                    bencher.iter(|| native_62086cdc52d20406(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_62086CDC52D20406.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_62086cdc52d20406(regime);
                    bencher.iter(|| reference_62086cdc52d20406(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_27078445B2CEEA12.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_27078445b2ceea12(regime);
                    bencher.iter(|| native_27078445b2ceea12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_27078445B2CEEA12.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_27078445b2ceea12(regime);
                    bencher.iter(|| reference_27078445b2ceea12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D5126D7074B42CEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d5126d7074b42ceb(regime);
                    bencher.iter(|| native_d5126d7074b42ceb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D5126D7074B42CEB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d5126d7074b42ceb(regime);
                    bencher.iter(|| reference_d5126d7074b42ceb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0AA6F9B16894317F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0aa6f9b16894317f(regime);
                    bencher.iter(|| native_0aa6f9b16894317f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0AA6F9B16894317F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0aa6f9b16894317f(regime);
                    bencher.iter(|| reference_0aa6f9b16894317f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B4908D711FC89F9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b4908d711fc89f9b(regime);
                    bencher.iter(|| native_b4908d711fc89f9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B4908D711FC89F9B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b4908d711fc89f9b(regime);
                    bencher.iter(|| reference_b4908d711fc89f9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F1AEAB2CB61199F1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f1aeab2cb61199f1(regime);
                    bencher.iter(|| native_f1aeab2cb61199f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F1AEAB2CB61199F1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f1aeab2cb61199f1(regime);
                    bencher.iter(|| reference_f1aeab2cb61199f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E0512F659FA3BD19.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e0512f659fa3bd19(regime);
                    bencher.iter(|| native_e0512f659fa3bd19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0512F659FA3BD19.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0512f659fa3bd19(regime);
                    bencher.iter(|| reference_e0512f659fa3bd19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8514AF756F066B7A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8514af756f066b7a(regime);
                    bencher.iter(|| native_8514af756f066b7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8514AF756F066B7A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8514af756f066b7a(regime);
                    bencher.iter(|| reference_8514af756f066b7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BB19898E48781B8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bb19898e48781b8d(regime);
                    bencher.iter(|| native_bb19898e48781b8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB19898E48781B8D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb19898e48781b8d(regime);
                    bencher.iter(|| reference_bb19898e48781b8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6837C081A3D85DCA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6837c081a3d85dca(regime);
                    bencher.iter(|| native_6837c081a3d85dca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6837C081A3D85DCA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6837c081a3d85dca(regime);
                    bencher.iter(|| reference_6837c081a3d85dca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E296D4CF55ABA0BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e296d4cf55aba0bb(regime);
                    bencher.iter(|| native_e296d4cf55aba0bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E296D4CF55ABA0BB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e296d4cf55aba0bb(regime);
                    bencher.iter(|| reference_e296d4cf55aba0bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EBEB8D8B0BF0C6B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ebeb8d8b0bf0c6b6(regime);
                    bencher.iter(|| native_ebeb8d8b0bf0c6b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EBEB8D8B0BF0C6B6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ebeb8d8b0bf0c6b6(regime);
                    bencher.iter(|| reference_ebeb8d8b0bf0c6b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EB77A5DA624D656E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eb77a5da624d656e(regime);
                    bencher.iter(|| native_eb77a5da624d656e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EB77A5DA624D656E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eb77a5da624d656e(regime);
                    bencher.iter(|| reference_eb77a5da624d656e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5456C23460AE6943.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5456c23460ae6943(regime);
                    bencher.iter(|| native_5456c23460ae6943(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5456C23460AE6943.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5456c23460ae6943(regime);
                    bencher.iter(|| reference_5456c23460ae6943(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A05BB062B9AEA417.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a05bb062b9aea417(regime);
                    bencher.iter(|| native_a05bb062b9aea417(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A05BB062B9AEA417.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a05bb062b9aea417(regime);
                    bencher.iter(|| reference_a05bb062b9aea417(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AAE9916242AD4D11.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aae9916242ad4d11(regime);
                    bencher.iter(|| native_aae9916242ad4d11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AAE9916242AD4D11.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aae9916242ad4d11(regime);
                    bencher.iter(|| reference_aae9916242ad4d11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F64D9EAC685E4CF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f64d9eac685e4cf7(regime);
                    bencher.iter(|| native_f64d9eac685e4cf7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F64D9EAC685E4CF7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f64d9eac685e4cf7(regime);
                    bencher.iter(|| reference_f64d9eac685e4cf7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_190885E65FBFA878.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_190885e65fbfa878(regime);
                    bencher.iter(|| native_190885e65fbfa878(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_190885E65FBFA878.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_190885e65fbfa878(regime);
                    bencher.iter(|| reference_190885e65fbfa878(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_1B931C77EB1F1654 , REFERENCE_1B931C77EB1F1654 , NATIVE_9D7C46FFA1AD87F9 , REFERENCE_9D7C46FFA1AD87F9 , NATIVE_836356C1D9FB7389 , REFERENCE_836356C1D9FB7389 , NATIVE_9727D69A99A4A1E0 , REFERENCE_9727D69A99A4A1E0 , NATIVE_210792446ED70A5A , REFERENCE_210792446ED70A5A , NATIVE_1873FF98D330C96C , REFERENCE_1873FF98D330C96C , NATIVE_B3E8E663708691CB , REFERENCE_B3E8E663708691CB , NATIVE_15BE42B630C21A97 , REFERENCE_15BE42B630C21A97 , NATIVE_AAC3B8085FBC9D59 , REFERENCE_AAC3B8085FBC9D59 , NATIVE_730D27E94CB8C764 , REFERENCE_730D27E94CB8C764 , NATIVE_C8372480288B207D , REFERENCE_C8372480288B207D , NATIVE_E491804D444C2B05 , REFERENCE_E491804D444C2B05 , NATIVE_F5FE1027CED4A05F , REFERENCE_F5FE1027CED4A05F , NATIVE_BDB7362A940F2B00 , REFERENCE_BDB7362A940F2B00 , NATIVE_62086CDC52D20406 , REFERENCE_62086CDC52D20406 , NATIVE_27078445B2CEEA12 , REFERENCE_27078445B2CEEA12 , NATIVE_D5126D7074B42CEB , REFERENCE_D5126D7074B42CEB , NATIVE_0AA6F9B16894317F , REFERENCE_0AA6F9B16894317F , NATIVE_B4908D711FC89F9B , REFERENCE_B4908D711FC89F9B , NATIVE_F1AEAB2CB61199F1 , REFERENCE_F1AEAB2CB61199F1 , NATIVE_E0512F659FA3BD19 , REFERENCE_E0512F659FA3BD19 , NATIVE_8514AF756F066B7A , REFERENCE_8514AF756F066B7A , NATIVE_BB19898E48781B8D , REFERENCE_BB19898E48781B8D , NATIVE_6837C081A3D85DCA , REFERENCE_6837C081A3D85DCA , NATIVE_E296D4CF55ABA0BB , REFERENCE_E296D4CF55ABA0BB , NATIVE_EBEB8D8B0BF0C6B6 , REFERENCE_EBEB8D8B0BF0C6B6 , NATIVE_EB77A5DA624D656E , REFERENCE_EB77A5DA624D656E , NATIVE_5456C23460AE6943 , REFERENCE_5456C23460AE6943 , NATIVE_A05BB062B9AEA417 , REFERENCE_A05BB062B9AEA417 , NATIVE_AAE9916242AD4D11 , REFERENCE_AAE9916242AD4D11 , NATIVE_F64D9EAC685E4CF7 , REFERENCE_F64D9EAC685E4CF7 , NATIVE_190885E65FBFA878 , REFERENCE_190885E65FBFA878] , } , } ,);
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
