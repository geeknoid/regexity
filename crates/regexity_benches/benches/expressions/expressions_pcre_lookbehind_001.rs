//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_lookbehind_001";
regexity::regex!(Native0, "(?<!\\.)\\b(inline)\\b", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "(?<!\\.)\\b(on|beacon_checkin|beacon_error|beacon_indicator|beacon_initial|beacon_initial_empty|beacon_input|beacon_mode|beacon_output|beacon_output_alt|beacon_output_jobs|beacon_output_ls|beacon_output_ps|beacon_tasked|beacons|disconnect|event_action|event_beacon_initial|event_join|event_newsite|event_notify|event_nouser|event_private|event_public|event_quit|heartbeat_10m|heartbeat_10s|heartbeat_15m|heartbeat_15s|heartbeat_1m|heartbeat_1s|heartbeat_20m|heartbeat_30m|heartbeat_30s|heartbeat_5m|heartbeat_5s|heartbeat_60m|keylogger_hit|profiler_hit|ready|sendmail_done|sendmail_post|sendmail_pre|sendmail_start|ssh_checkin|ssh_error|ssh_indicator|ssh_initial|ssh_input|ssh_output|ssh_output_alt|ssh_tasked|web_hit)\\s*\\w+",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "(?<!\\.)\\b(formatDate|parseDate|ticks)",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "(?<!\\.)\\b(agApplications|agC2info|agCredentials|agServices|agSessions|agTargets|agTokens|attack_describe|attack_detect|attack_mitigate|attack_name|attack_tactics|attack_url|bookmark|br|describe|h1|h2|h3|h4|kvtable|landscape|layout|list_unordered|nobreak|output|p|p_formatted|table|ts)",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "(?<!\\.min)\\.(js|css)$", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "(?<!\\.git|\\.atom)", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "(?<!\\S)(\\d+(?:\\s+\\d+)+)(?=[\\s.,!?]|$)",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "(?<!\\\\)((?:\\\\\\\\)*)'", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "(?<!\\\\)(?:\\\\\\\\)*", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "(?<!\\\\)(?:_|%)", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "(?<!\\\\)(?>\\\\\\\\)*\\\\x{([a-fA-F0-9]+)}",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, "(?<!\\\\)/", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "(?<!\\\\)\\{([a-z0-9-_]+)\\}", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "(?<!\\^)[\\]>]+", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "(?<!\\w)(?:\\+?6?01\\d[-\\s]?\\d{3,4}[-\\s]?\\d{4}|\\+?6?0\\d[-\\s]?\\d{4}[-\\s]?\\d{4}|1[-\\s]?[348]00[-\\s]?\\d{2}[-\\s]?\\d{4}|154\\d{2})(?!\\w)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "(?<!\\w)@[^\\\"\\d][a-zA-Z_]\\w*\\b",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "(?<!\\{|\\+|\\-|\\->)\\b(?=m\\s*[^\\sa-zA-Z0-9])",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Native17, "(?<!`)@_\\w+_", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "(?<!href=\"|\">)(?<!\\b[[:punct:]])(?<!http://|https://|ftp://|nntp://)www\\.[^\\s\\n\\%\\ <]+[^\\s<\\n\\%\\,\\.\\ ](?<!\\))",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Native19,
    "(?<=# SUMMARY BEGIN\\n).*(?=\\n# SUMMARY END)",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "(?<=# RERUN BEGIN\\n).+(?=\\n# RERUN END)",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "(?<=# FAILURES BEGIN\\n\\n).*(?=# FAILURES END)",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Native22,
    "(?<=(?<!\\\\)\\\\\\\\),|(?<!\\\\),",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "(?<=[, ]|^)([a-zA-Z-]+|\\*)(?:;q=([0-9.]+))?(?:$|\\s*,\\s*)",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Native24,
    "(?<=[\\w]:|[0-9])\\s*(\\*|!|(?i)REM\\s+?).*",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Native25,
    "(?<=[a-zA-Z])(?=\\d)|(?<=\\d)(?=[a-zA-Z])",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "(?<=[A-Z])(?=[A-Z][a-z])|(?<=[a-z\\d])(?=[A-Z])",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Native27, "(?<=\\$)(\\w+)+", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Native28, "(?<=\\* )(.*)", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Native29, "(?<=\\pL)(\\p{Lu})", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Native30,
    "(?<=\\p{Ll})\\p{Lu}|(?<=\\p{L})\\p{Lu}(?=\\p{Ll})",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Native31, "(?<=\\w)([A-Z])", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 1165usize,
        id: "eff9e839fe3822c0",
        pattern: "(?<!\\.)\\b(inline)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/darkoperator/vscode-language-aggressor/blob/43714d511744a910fac15e8927ded847ba800a90/syntaxes/cna.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_0),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<!\\.)\\b(inline)\\b\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 1166usize,
        id: "582736dff3eef531",
        pattern: "(?<!\\.)\\b(on|beacon_checkin|beacon_error|beacon_indicator|beacon_initial|beacon_initial_empty|beacon_input|beacon_mode|beacon_output|beacon_output_alt|beacon_output_jobs|beacon_output_ls|beacon_output_ps|beacon_tasked|beacons|disconnect|event_action|event_beacon_initial|event_join|event_newsite|event_notify|event_nouser|event_private|event_public|event_quit|heartbeat_10m|heartbeat_10s|heartbeat_15m|heartbeat_15s|heartbeat_1m|heartbeat_1s|heartbeat_20m|heartbeat_30m|heartbeat_30s|heartbeat_5m|heartbeat_5s|heartbeat_60m|keylogger_hit|profiler_hit|ready|sendmail_done|sendmail_post|sendmail_pre|sendmail_start|ssh_checkin|ssh_error|ssh_indicator|ssh_initial|ssh_input|ssh_output|ssh_output_alt|ssh_tasked|web_hit)\\s*\\w+",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/darkoperator/vscode-language-aggressor/blob/43714d511744a910fac15e8927ded847ba800a90/syntaxes/cna.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_1),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<!\\.)\\b(on|beacon_checkin|beacon_error|beacon_indicator|beacon_initial|beacon_initial_empty|beacon_input|beacon_mode|beacon_output|beacon_output_alt|beacon_output_jobs|beacon_output_ls|beacon_output_ps|beacon_tasked|beacons|disconnect|event_action|event_beacon_initial|event_join|event_newsite|event_notify|event_nouser|event_private|event_public|event_quit|heartbeat_10m|heartbeat_10s|heartbeat_15m|heartbeat_15s|heartbeat_1m|heartbeat_1s|heartbeat_20m|heartbeat_30m|heartbeat_30s|heartbeat_5m|heartbeat_5s|heartbeat_60m|keylogger_hit|profiler_hit|ready|sendmail_done|sendmail_post|sendmail_pre|sendmail_start|ssh_checkin|ssh_error|ssh_indicator|ssh_initial|ssh_input|ssh_output|ssh_output_alt|ssh_tasked|web_hit)\\s*\\w+\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 1164usize,
        id: "57f64de075ca677f",
        pattern: "(?<!\\.)\\b(formatDate|parseDate|ticks)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/darkoperator/vscode-language-aggressor/blob/43714d511744a910fac15e8927ded847ba800a90/syntaxes/cna.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_2),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<!\\.)\\b(formatDate|parseDate|ticks)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 1163usize,
        id: "77d9f91c25c44406",
        pattern: "(?<!\\.)\\b(agApplications|agC2info|agCredentials|agServices|agSessions|agTargets|agTokens|attack_describe|attack_detect|attack_mitigate|attack_name|attack_tactics|attack_url|bookmark|br|describe|h1|h2|h3|h4|kvtable|landscape|layout|list_unordered|nobreak|output|p|p_formatted|table|ts)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/darkoperator/vscode-language-aggressor/blob/43714d511744a910fac15e8927ded847ba800a90/syntaxes/cna.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_3),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<!\\.)\\b(agApplications|agC2info|agCredentials|agServices|agSessions|agTargets|agTokens|attack_describe|attack_detect|attack_mitigate|attack_name|attack_tactics|attack_url|bookmark|br|describe|h1|h2|h3|h4|kvtable|landscape|layout|list_unordered|nobreak|output|p|p_formatted|table|ts)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 1168usize,
        id: "12a50ebffbbbe025",
        pattern: "(?<!\\.min)\\.(js|css)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/include/rcmail.php",
        dialect: "pcre",
        native: Some(native_count_4),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<!\\.min)\\.(js|css)$\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 1167usize,
        id: "a83c739c69873075",
        pattern: "(?<!\\.git|\\.atom)",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/path_regex.rb",
        dialect: "pcre",
        native: Some(native_count_5),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<!\\.git|\\.atom)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 14788usize,
        id: "f2e7487b64537c81",
        pattern: "(?<!\\S)(\\d+(?:\\s+\\d+)+)(?=[\\s.,!?]|$)",
        engine: "Rust fancy-regex",
        url: "https://github.com/Revolab-Sdn-Bhd/revo-norm/blob/7842f290a19ba3e0f35e8a8de40aad510454604d/revonorm-core/src/normalize.rs#L107",
        dialect: "pcre",
        native: Some(native_count_6),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<!\\S)(\\d+(?:\\s+\\d+)+)(?=[\\s.,!?]|$)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 1174usize,
        id: "723f978877098fec",
        pattern: "(?<!\\\\)((?:\\\\\\\\)*)'",
        engine: "Ruby Onigmo",
        url: "https://github.com/rubocop/rubocop/blob/503d95b7ae5b714a01c58e542194ec6f3be03213/lib/rubocop/cop/style/redundant_regexp_argument.rb",
        dialect: "pcre",
        native: Some(native_count_7),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<!\\\\)((?:\\\\\\\\)*)'\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 1176usize,
        id: "7a76956e3ac439dc",
        pattern: "(?<!\\\\)(?:\\\\\\\\)*",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/ValuesAndExpressions/ProhibitEscapedCharacters.pm",
        dialect: "pcre",
        native: Some(native_count_8),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<!\\\\)(?:\\\\\\\\)*\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 1178usize,
        id: "77f1e935000bceea",
        pattern: "(?<!\\\\)(?:_|%)",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Server/Privileges.php",
        dialect: "pcre",
        native: Some(native_count_9),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<!\\\\)(?:_|%)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 1180usize,
        id: "d26594372203a214",
        pattern: "(?<!\\\\)(?>\\\\\\\\)*\\\\x{([a-fA-F0-9]+)}",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/libs/HTML/QuickForm2/Rule/NotRegex.php",
        dialect: "pcre",
        native: Some(native_count_10),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<!\\\\)(?>\\\\\\\\)*\\\\x{([a-fA-F0-9]+)}\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 1186usize,
        id: "3990d831f1b9388f",
        pattern: "(?<!\\\\)/",
        engine: "Rust fancy-regex",
        url: "https://github.com/sigoden/aichat/blob/82976d349ad97ac9aae0655ad631dace5e2a6385/src/client/common.rs#L35",
        dialect: "pcre",
        native: Some(native_count_11),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<!\\\\)/\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 1203usize,
        id: "dd260c9b2227bc48",
        pattern: "(?<!\\\\)\\{([a-z0-9-_]+)\\}",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Log/Engine/BaseLog.php",
        dialect: "pcre",
        native: Some(native_count_12),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<!\\\\)\\{([a-z0-9-_]+)\\}\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 1204usize,
        id: "08728a2232a89370",
        pattern: "(?<!\\^)[\\]>]+",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/File/Path.pm",
        dialect: "pcre",
        native: Some(native_count_13),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<!\\^)[\\]>]+\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 14818usize,
        id: "2dc2a6246d6d23b6",
        pattern: "(?<!\\w)(?:\\+?6?01\\d[-\\s]?\\d{3,4}[-\\s]?\\d{4}|\\+?6?0\\d[-\\s]?\\d{4}[-\\s]?\\d{4}|1[-\\s]?[348]00[-\\s]?\\d{2}[-\\s]?\\d{4}|154\\d{2})(?!\\w)",
        engine: "Rust fancy-regex",
        url: "https://github.com/Revolab-Sdn-Bhd/revo-norm/blob/7842f290a19ba3e0f35e8a8de40aad510454604d/revonorm-core/src/entities.rs#L112",
        dialect: "pcre",
        native: Some(native_count_14),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<!\\w)(?:\\+?6?01\\d[-\\s]?\\d{3,4}[-\\s]?\\d{4}|\\+?6?0\\d[-\\s]?\\d{4}[-\\s]?\\d{4}|1[-\\s]?[348]00[-\\s]?\\d{2}[-\\s]?\\d{4}|154\\d{2})(?!\\w)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 1208usize,
        id: "cf4a73c1c2b813b3",
        pattern: "(?<!\\w)@[^\\\"\\d][a-zA-Z_]\\w*\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/ziglang/sublime-zig-language/blob/c16d871ccccb3749f5a4b824f3fd44b143114565/Syntaxes/Zig.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_15),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<!\\w)@[^\\\"\\d][a-zA-Z_]\\w*\\b\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 1209usize,
        id: "b587f31eb92f7fc6",
        pattern: "(?<!\\{|\\+|\\-|\\->)\\b(?=m\\s*[^\\sa-zA-Z0-9])",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/bscan/PerlNavigator/blob/60360a31913316f58e196e8986dcc1447415d6cf/server/perl.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_16),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<!\\{|\\+|\\-|\\->)\\b(?=m\\s*[^\\sa-zA-Z0-9])\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 1217usize,
        id: "4213c3419769fc42",
        pattern: "(?<!`)@_\\w+_",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/services/markdown_processor/fixer/base.rb",
        dialect: "pcre",
        native: Some(native_count_17),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<!`)@_\\w+_\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 1220usize,
        id: "69ac5cdc12074875",
        pattern: "(?<!href=\"|\">)(?<!\\b[[:punct:]])(?<!http://|https://|ftp://|nntp://)www\\.[^\\s\\n\\%\\ <]+[^\\s<\\n\\%\\,\\.\\ ](?<!\\))",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/View/Helper/TextHelper.php",
        dialect: "pcre",
        native: Some(native_count_18),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<!href=\"|\">)(?<!\\b[[:punct:]])(?<!http://|https://|ftp://|nntp://)www\\.[^\\s\\n\\%\\ <]+[^\\s<\\n\\%\\,\\.\\ ](?<!\\))\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 1224usize,
        id: "857afa8f0ad7fb43",
        pattern: "(?<=# SUMMARY BEGIN\\n).*(?=\\n# SUMMARY END)",
        engine: "Ruby Onigmo",
        url: "https://github.com/rubocop/rubocop/blob/503d95b7ae5b714a01c58e542194ec6f3be03213/tasks/spec_runner.rake",
        dialect: "pcre",
        native: Some(native_count_19),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<=# SUMMARY BEGIN\\n).*(?=\\n# SUMMARY END)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 1223usize,
        id: "8976de8fc0231b0a",
        pattern: "(?<=# RERUN BEGIN\\n).+(?=\\n# RERUN END)",
        engine: "Ruby Onigmo",
        url: "https://github.com/rubocop/rubocop/blob/503d95b7ae5b714a01c58e542194ec6f3be03213/tasks/spec_runner.rake",
        dialect: "pcre",
        native: Some(native_count_20),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<=# RERUN BEGIN\\n).+(?=\\n# RERUN END)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 1222usize,
        id: "da42e76514220659",
        pattern: "(?<=# FAILURES BEGIN\\n\\n).*(?=# FAILURES END)",
        engine: "Ruby Onigmo",
        url: "https://github.com/rubocop/rubocop/blob/503d95b7ae5b714a01c58e542194ec6f3be03213/tasks/spec_runner.rake",
        dialect: "pcre",
        native: Some(native_count_21),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<=# FAILURES BEGIN\\n\\n).*(?=# FAILURES END)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 1226usize,
        id: "441f3cbb47f5323c",
        pattern: "(?<=(?<!\\\\)\\\\\\\\),|(?<!\\\\),",
        engine: "PHP PCRE2",
        url: "https://github.com/squizlabs/PHP_CodeSniffer/blob/c6c65ca0dc8608ba87631523b97b2f8d5351a854/src/Config.php",
        dialect: "pcre",
        native: Some(native_count_22),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<=(?<!\\\\)\\\\\\\\),|(?<!\\\\),\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 1237usize,
        id: "0228452cc6a388bb",
        pattern: "(?<=[, ]|^)([a-zA-Z-]+|\\*)(?:;q=([0-9.]+))?(?:$|\\s*,\\s*)",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/lib/Drupal/Component/Utility/UserAgent.php",
        dialect: "pcre",
        native: Some(native_count_23),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<=[, ]|^)([a-zA-Z-]+|\\*)(?:;q=([0-9.]+))?(?:$|\\s*,\\s*)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 1249usize,
        id: "3b178d4fe12d22e8",
        pattern: "(?<=[\\w]:|[0-9])\\s*(\\*|!|(?i)REM\\s+?).*",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/mvextensions/mvbasic/blob/eabc68942a32b6420b832145f2defdff4ed6dff9/Syntaxes/QM.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_24),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<=[\\w]:|[0-9])\\s*(\\*|!|(?i)REM\\s+?).*\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 14824usize,
        id: "0fbffcd7e0c69033",
        pattern: "(?<=[a-zA-Z])(?=\\d)|(?<=\\d)(?=[a-zA-Z])",
        engine: "Rust fancy-regex",
        url: "https://github.com/Revolab-Sdn-Bhd/revo-norm/blob/7842f290a19ba3e0f35e8a8de40aad510454604d/revonorm-core/src/entities.rs#L422",
        dialect: "pcre",
        native: Some(native_count_25),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<=[a-zA-Z])(?=\\d)|(?<=\\d)(?=[a-zA-Z])\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 1247usize,
        id: "0336370004dbfc25",
        pattern: "(?<=[A-Z])(?=[A-Z][a-z])|(?<=[a-z\\d])(?=[A-Z])",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activesupport/lib/active_support/inflector/methods.rb",
        dialect: "pcre",
        native: Some(native_count_26),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<=[A-Z])(?=[A-Z][a-z])|(?<=[a-z\\d])(?=[A-Z])\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 1253usize,
        id: "64411639eb40727c",
        pattern: "(?<=\\$)(\\w+)+",
        engine: "PHP PCRE2",
        url: "https://github.com/mockery/mockery/blob/c6401d35bcd28bd997382f2dae3545355ee77865/library/Mockery/Generator/StringManipulation/Pass/MagicMethodTypeHintsPass.php",
        dialect: "pcre",
        native: Some(native_count_27),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<=\\$)(\\w+)+\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 1256usize,
        id: "10a61b5925a64e65",
        pattern: "(?<=\\* )(.*)",
        engine: "Ruby Onigmo",
        url: "https://github.com/sinatra/sinatra/blob/cb22afd7902b566b6eaba6c4ea89739494a65d12/Rakefile",
        dialect: "pcre",
        native: Some(native_count_28),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<=\\* )(.*)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 29usize,
        index: 1268usize,
        id: "46ec1addadb8b0b4",
        pattern: "(?<=\\pL)(\\p{Lu})",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/helpers/BaseInflector.php",
        dialect: "pcre",
        native: Some(native_count_29),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<=\\pL)(\\p{Lu})\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 1269usize,
        id: "a13445045a79a5c4",
        pattern: "(?<=\\p{Ll})\\p{Lu}|(?<=\\p{L})\\p{Lu}(?=\\p{Ll})",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/helpers/BaseInflector.php",
        dialect: "pcre",
        native: Some(native_count_30),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<=\\p{Ll})\\p{Lu}|(?<=\\p{L})\\p{Lu}(?=\\p{Ll})\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 31usize,
        index: 1273usize,
        id: "af887b5076429356",
        pattern: "(?<=\\w)([A-Z])",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Utility/Inflector.php",
        dialect: "pcre",
        native: Some(native_count_31),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<=\\w)([A-Z])\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_eff9e839fe3822c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EFF9E839FE3822C0,
        GROUP_NAME,
        "count_pcre_b_inline_b_eff9e839fe3822c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eff9e839fe3822c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eff9e839fe3822c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eff9e839fe3822c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eff9e839fe3822c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eff9e839fe3822c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eff9e839fe3822c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eff9e839fe3822c0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eff9e839fe3822c0)]
    #[bench::space_run(args = (8usize), setup = setup_native_eff9e839fe3822c0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eff9e839fe3822c0)]
    #[bench::alternating(args = (10usize), setup = setup_native_eff9e839fe3822c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eff9e839fe3822c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eff9e839fe3822c0)]
    fn native_eff9e839fe3822c0(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eff9e839fe3822c0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_582736dff3eef531(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_582736DFF3EEF531,
        GROUP_NAME,
        "count_pcre_b_on_beacon_checkin_582736dff3eef531"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_582736dff3eef531)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_582736dff3eef531)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_582736dff3eef531)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_582736dff3eef531)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_582736dff3eef531)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_582736dff3eef531)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_582736dff3eef531)]
    #[bench::zero_run(args = (7usize), setup = setup_native_582736dff3eef531)]
    #[bench::space_run(args = (8usize), setup = setup_native_582736dff3eef531)]
    #[bench::newline_run(args = (9usize), setup = setup_native_582736dff3eef531)]
    #[bench::alternating(args = (10usize), setup = setup_native_582736dff3eef531)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_582736dff3eef531)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_582736dff3eef531)]
    fn native_582736dff3eef531(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_582736dff3eef531"
        );
        std::hint::black_box(result)
    }
    fn setup_native_57f64de075ca677f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_57F64DE075CA677F,
        GROUP_NAME,
        "count_pcre_b_formatdate_parsedate_ticks_57f64de075ca677f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_57f64de075ca677f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_57f64de075ca677f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_57f64de075ca677f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_57f64de075ca677f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_57f64de075ca677f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_57f64de075ca677f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_57f64de075ca677f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_57f64de075ca677f)]
    #[bench::space_run(args = (8usize), setup = setup_native_57f64de075ca677f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_57f64de075ca677f)]
    #[bench::alternating(args = (10usize), setup = setup_native_57f64de075ca677f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_57f64de075ca677f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_57f64de075ca677f)]
    fn native_57f64de075ca677f(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_57f64de075ca677f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_77d9f91c25c44406(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_77D9F91C25C44406,
        GROUP_NAME,
        "count_pcre_b_agapplications_agc2info_ag_77d9f91c25c44406"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_77d9f91c25c44406)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_77d9f91c25c44406)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_77d9f91c25c44406)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_77d9f91c25c44406)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_77d9f91c25c44406)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_77d9f91c25c44406)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_77d9f91c25c44406)]
    #[bench::zero_run(args = (7usize), setup = setup_native_77d9f91c25c44406)]
    #[bench::space_run(args = (8usize), setup = setup_native_77d9f91c25c44406)]
    #[bench::newline_run(args = (9usize), setup = setup_native_77d9f91c25c44406)]
    #[bench::alternating(args = (10usize), setup = setup_native_77d9f91c25c44406)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_77d9f91c25c44406)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_77d9f91c25c44406)]
    fn native_77d9f91c25c44406(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_77d9f91c25c44406"
        );
        std::hint::black_box(result)
    }
    fn setup_native_12a50ebffbbbe025(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_12A50EBFFBBBE025,
        GROUP_NAME,
        "count_pcre_min_js_css_12a50ebffbbbe025"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_12a50ebffbbbe025)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_12a50ebffbbbe025)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_12a50ebffbbbe025)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_12a50ebffbbbe025)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_12a50ebffbbbe025)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_12a50ebffbbbe025)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_12a50ebffbbbe025)]
    #[bench::zero_run(args = (7usize), setup = setup_native_12a50ebffbbbe025)]
    #[bench::space_run(args = (8usize), setup = setup_native_12a50ebffbbbe025)]
    #[bench::newline_run(args = (9usize), setup = setup_native_12a50ebffbbbe025)]
    #[bench::alternating(args = (10usize), setup = setup_native_12a50ebffbbbe025)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_12a50ebffbbbe025)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_12a50ebffbbbe025)]
    fn native_12a50ebffbbbe025(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_12a50ebffbbbe025"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a83c739c69873075(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A83C739C69873075,
        GROUP_NAME,
        "count_pcre_git_atom_a83c739c69873075"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a83c739c69873075)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a83c739c69873075)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a83c739c69873075)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a83c739c69873075)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a83c739c69873075)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a83c739c69873075)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a83c739c69873075)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a83c739c69873075)]
    #[bench::space_run(args = (8usize), setup = setup_native_a83c739c69873075)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a83c739c69873075)]
    #[bench::alternating(args = (10usize), setup = setup_native_a83c739c69873075)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a83c739c69873075)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a83c739c69873075)]
    fn native_a83c739c69873075(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a83c739c69873075"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f2e7487b64537c81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F2E7487B64537C81,
        GROUP_NAME,
        "count_pcre_s_d_s_d_f2e7487b64537c81"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f2e7487b64537c81)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f2e7487b64537c81)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f2e7487b64537c81)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f2e7487b64537c81)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f2e7487b64537c81)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f2e7487b64537c81)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f2e7487b64537c81)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f2e7487b64537c81)]
    #[bench::space_run(args = (8usize), setup = setup_native_f2e7487b64537c81)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f2e7487b64537c81)]
    #[bench::alternating(args = (10usize), setup = setup_native_f2e7487b64537c81)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f2e7487b64537c81)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f2e7487b64537c81)]
    fn native_f2e7487b64537c81(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f2e7487b64537c81"
        );
        std::hint::black_box(result)
    }
    fn setup_native_723f978877098fec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_723F978877098FEC,
        GROUP_NAME,
        "count_pcre_pattern_723f978877098fec"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_723f978877098fec)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_723f978877098fec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_723f978877098fec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_723f978877098fec)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_723f978877098fec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_723f978877098fec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_723f978877098fec)]
    #[bench::zero_run(args = (7usize), setup = setup_native_723f978877098fec)]
    #[bench::space_run(args = (8usize), setup = setup_native_723f978877098fec)]
    #[bench::newline_run(args = (9usize), setup = setup_native_723f978877098fec)]
    #[bench::alternating(args = (10usize), setup = setup_native_723f978877098fec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_723f978877098fec)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_723f978877098fec)]
    fn native_723f978877098fec(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_723f978877098fec"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7a76956e3ac439dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A76956E3AC439DC,
        GROUP_NAME,
        "count_pcre_pattern_7a76956e3ac439dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a76956e3ac439dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a76956e3ac439dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a76956e3ac439dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a76956e3ac439dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a76956e3ac439dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a76956e3ac439dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a76956e3ac439dc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a76956e3ac439dc)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a76956e3ac439dc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a76956e3ac439dc)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a76956e3ac439dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a76956e3ac439dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a76956e3ac439dc)]
    fn native_7a76956e3ac439dc(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a76956e3ac439dc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_77f1e935000bceea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_77F1E935000BCEEA,
        GROUP_NAME,
        "count_pcre_pattern_77f1e935000bceea"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_77f1e935000bceea)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_77f1e935000bceea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_77f1e935000bceea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_77f1e935000bceea)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_77f1e935000bceea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_77f1e935000bceea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_77f1e935000bceea)]
    #[bench::zero_run(args = (7usize), setup = setup_native_77f1e935000bceea)]
    #[bench::space_run(args = (8usize), setup = setup_native_77f1e935000bceea)]
    #[bench::newline_run(args = (9usize), setup = setup_native_77f1e935000bceea)]
    #[bench::alternating(args = (10usize), setup = setup_native_77f1e935000bceea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_77f1e935000bceea)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_77f1e935000bceea)]
    fn native_77f1e935000bceea(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_77f1e935000bceea"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d26594372203a214(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D26594372203A214,
        GROUP_NAME,
        "count_pcre_x_a_fa_f0_d26594372203a214"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d26594372203a214)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d26594372203a214)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d26594372203a214)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d26594372203a214)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d26594372203a214)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d26594372203a214)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d26594372203a214)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d26594372203a214)]
    #[bench::space_run(args = (8usize), setup = setup_native_d26594372203a214)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d26594372203a214)]
    #[bench::alternating(args = (10usize), setup = setup_native_d26594372203a214)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d26594372203a214)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d26594372203a214)]
    fn native_d26594372203a214(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d26594372203a214"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3990d831f1b9388f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3990D831F1B9388F,
        GROUP_NAME,
        "count_pcre_pattern_3990d831f1b9388f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3990d831f1b9388f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3990d831f1b9388f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3990d831f1b9388f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3990d831f1b9388f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3990d831f1b9388f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3990d831f1b9388f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3990d831f1b9388f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3990d831f1b9388f)]
    #[bench::space_run(args = (8usize), setup = setup_native_3990d831f1b9388f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3990d831f1b9388f)]
    #[bench::alternating(args = (10usize), setup = setup_native_3990d831f1b9388f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3990d831f1b9388f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3990d831f1b9388f)]
    fn native_3990d831f1b9388f(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3990d831f1b9388f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dd260c9b2227bc48(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DD260C9B2227BC48,
        GROUP_NAME,
        "count_pcre_a_z0_9_dd260c9b2227bc48"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dd260c9b2227bc48)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dd260c9b2227bc48)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dd260c9b2227bc48)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dd260c9b2227bc48)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dd260c9b2227bc48)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dd260c9b2227bc48)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dd260c9b2227bc48)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dd260c9b2227bc48)]
    #[bench::space_run(args = (8usize), setup = setup_native_dd260c9b2227bc48)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dd260c9b2227bc48)]
    #[bench::alternating(args = (10usize), setup = setup_native_dd260c9b2227bc48)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dd260c9b2227bc48)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dd260c9b2227bc48)]
    fn native_dd260c9b2227bc48(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dd260c9b2227bc48"
        );
        std::hint::black_box(result)
    }
    fn setup_native_08728a2232a89370(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_08728A2232A89370,
        GROUP_NAME,
        "count_pcre_pattern_08728a2232a89370"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_08728a2232a89370)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_08728a2232a89370)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_08728a2232a89370)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_08728a2232a89370)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_08728a2232a89370)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_08728a2232a89370)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_08728a2232a89370)]
    #[bench::zero_run(args = (7usize), setup = setup_native_08728a2232a89370)]
    #[bench::space_run(args = (8usize), setup = setup_native_08728a2232a89370)]
    #[bench::newline_run(args = (9usize), setup = setup_native_08728a2232a89370)]
    #[bench::alternating(args = (10usize), setup = setup_native_08728a2232a89370)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_08728a2232a89370)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_08728a2232a89370)]
    fn native_08728a2232a89370(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_08728a2232a89370"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2dc2a6246d6d23b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2DC2A6246D6D23B6,
        GROUP_NAME,
        "count_pcre_w_6_01_d_2dc2a6246d6d23b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2dc2a6246d6d23b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2dc2a6246d6d23b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2dc2a6246d6d23b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2dc2a6246d6d23b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2dc2a6246d6d23b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2dc2a6246d6d23b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2dc2a6246d6d23b6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2dc2a6246d6d23b6)]
    #[bench::space_run(args = (8usize), setup = setup_native_2dc2a6246d6d23b6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2dc2a6246d6d23b6)]
    #[bench::alternating(args = (10usize), setup = setup_native_2dc2a6246d6d23b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2dc2a6246d6d23b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2dc2a6246d6d23b6)]
    fn native_2dc2a6246d6d23b6(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2dc2a6246d6d23b6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cf4a73c1c2b813b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CF4A73C1C2B813B3,
        GROUP_NAME,
        "count_pcre_w_d_a_za_cf4a73c1c2b813b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cf4a73c1c2b813b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cf4a73c1c2b813b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cf4a73c1c2b813b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cf4a73c1c2b813b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cf4a73c1c2b813b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cf4a73c1c2b813b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cf4a73c1c2b813b3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cf4a73c1c2b813b3)]
    #[bench::space_run(args = (8usize), setup = setup_native_cf4a73c1c2b813b3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cf4a73c1c2b813b3)]
    #[bench::alternating(args = (10usize), setup = setup_native_cf4a73c1c2b813b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cf4a73c1c2b813b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cf4a73c1c2b813b3)]
    fn native_cf4a73c1c2b813b3(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cf4a73c1c2b813b3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b587f31eb92f7fc6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B587F31EB92F7FC6,
        GROUP_NAME,
        "count_pcre_b_m_s_sa_b587f31eb92f7fc6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b587f31eb92f7fc6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b587f31eb92f7fc6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b587f31eb92f7fc6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b587f31eb92f7fc6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b587f31eb92f7fc6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b587f31eb92f7fc6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b587f31eb92f7fc6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b587f31eb92f7fc6)]
    #[bench::space_run(args = (8usize), setup = setup_native_b587f31eb92f7fc6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b587f31eb92f7fc6)]
    #[bench::alternating(args = (10usize), setup = setup_native_b587f31eb92f7fc6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b587f31eb92f7fc6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b587f31eb92f7fc6)]
    fn native_b587f31eb92f7fc6(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b587f31eb92f7fc6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4213c3419769fc42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_4213C3419769FC42, GROUP_NAME, "count_pcre_w_4213c3419769fc42")]
    #[bench::empty(args = (0usize), setup = setup_native_4213c3419769fc42)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4213c3419769fc42)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4213c3419769fc42)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4213c3419769fc42)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4213c3419769fc42)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4213c3419769fc42)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4213c3419769fc42)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4213c3419769fc42)]
    #[bench::space_run(args = (8usize), setup = setup_native_4213c3419769fc42)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4213c3419769fc42)]
    #[bench::alternating(args = (10usize), setup = setup_native_4213c3419769fc42)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4213c3419769fc42)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4213c3419769fc42)]
    fn native_4213c3419769fc42(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4213c3419769fc42"
        );
        std::hint::black_box(result)
    }
    fn setup_native_69ac5cdc12074875(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_69AC5CDC12074875,
        GROUP_NAME,
        "count_pcre_href_b_punct_http_69ac5cdc12074875"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_69ac5cdc12074875)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_69ac5cdc12074875)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_69ac5cdc12074875)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_69ac5cdc12074875)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_69ac5cdc12074875)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_69ac5cdc12074875)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_69ac5cdc12074875)]
    #[bench::zero_run(args = (7usize), setup = setup_native_69ac5cdc12074875)]
    #[bench::space_run(args = (8usize), setup = setup_native_69ac5cdc12074875)]
    #[bench::newline_run(args = (9usize), setup = setup_native_69ac5cdc12074875)]
    #[bench::alternating(args = (10usize), setup = setup_native_69ac5cdc12074875)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_69ac5cdc12074875)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_69ac5cdc12074875)]
    fn native_69ac5cdc12074875(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_69ac5cdc12074875"
        );
        std::hint::black_box(result)
    }
    fn setup_native_857afa8f0ad7fb43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_857AFA8F0AD7FB43,
        GROUP_NAME,
        "count_pcre_summary_begin_n_n_857afa8f0ad7fb43"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_857afa8f0ad7fb43)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_857afa8f0ad7fb43)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_857afa8f0ad7fb43)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_857afa8f0ad7fb43)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_857afa8f0ad7fb43)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_857afa8f0ad7fb43)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_857afa8f0ad7fb43)]
    #[bench::zero_run(args = (7usize), setup = setup_native_857afa8f0ad7fb43)]
    #[bench::space_run(args = (8usize), setup = setup_native_857afa8f0ad7fb43)]
    #[bench::newline_run(args = (9usize), setup = setup_native_857afa8f0ad7fb43)]
    #[bench::alternating(args = (10usize), setup = setup_native_857afa8f0ad7fb43)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_857afa8f0ad7fb43)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_857afa8f0ad7fb43)]
    fn native_857afa8f0ad7fb43(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_857afa8f0ad7fb43"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8976de8fc0231b0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8976DE8FC0231B0A,
        GROUP_NAME,
        "count_pcre_rerun_begin_n_n_8976de8fc0231b0a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8976de8fc0231b0a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8976de8fc0231b0a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8976de8fc0231b0a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8976de8fc0231b0a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8976de8fc0231b0a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8976de8fc0231b0a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8976de8fc0231b0a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8976de8fc0231b0a)]
    #[bench::space_run(args = (8usize), setup = setup_native_8976de8fc0231b0a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8976de8fc0231b0a)]
    #[bench::alternating(args = (10usize), setup = setup_native_8976de8fc0231b0a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8976de8fc0231b0a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8976de8fc0231b0a)]
    fn native_8976de8fc0231b0a(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8976de8fc0231b0a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_da42e76514220659(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DA42E76514220659,
        GROUP_NAME,
        "count_pcre_failures_begin_n_n_da42e76514220659"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_da42e76514220659)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_da42e76514220659)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_da42e76514220659)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_da42e76514220659)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_da42e76514220659)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_da42e76514220659)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_da42e76514220659)]
    #[bench::zero_run(args = (7usize), setup = setup_native_da42e76514220659)]
    #[bench::space_run(args = (8usize), setup = setup_native_da42e76514220659)]
    #[bench::newline_run(args = (9usize), setup = setup_native_da42e76514220659)]
    #[bench::alternating(args = (10usize), setup = setup_native_da42e76514220659)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_da42e76514220659)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_da42e76514220659)]
    fn native_da42e76514220659(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_da42e76514220659"
        );
        std::hint::black_box(result)
    }
    fn setup_native_441f3cbb47f5323c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_441F3CBB47F5323C,
        GROUP_NAME,
        "count_pcre_pattern_441f3cbb47f5323c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_441f3cbb47f5323c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_441f3cbb47f5323c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_441f3cbb47f5323c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_441f3cbb47f5323c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_441f3cbb47f5323c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_441f3cbb47f5323c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_441f3cbb47f5323c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_441f3cbb47f5323c)]
    #[bench::space_run(args = (8usize), setup = setup_native_441f3cbb47f5323c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_441f3cbb47f5323c)]
    #[bench::alternating(args = (10usize), setup = setup_native_441f3cbb47f5323c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_441f3cbb47f5323c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_441f3cbb47f5323c)]
    fn native_441f3cbb47f5323c(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_441f3cbb47f5323c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0228452cc6a388bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0228452CC6A388BB,
        GROUP_NAME,
        "count_pcre_a_za_z_q_0228452cc6a388bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0228452cc6a388bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0228452cc6a388bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0228452cc6a388bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0228452cc6a388bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0228452cc6a388bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0228452cc6a388bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0228452cc6a388bb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0228452cc6a388bb)]
    #[bench::space_run(args = (8usize), setup = setup_native_0228452cc6a388bb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0228452cc6a388bb)]
    #[bench::alternating(args = (10usize), setup = setup_native_0228452cc6a388bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0228452cc6a388bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0228452cc6a388bb)]
    fn native_0228452cc6a388bb(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0228452cc6a388bb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3b178d4fe12d22e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3B178D4FE12D22E8,
        GROUP_NAME,
        "count_pcre_w_0_9_s_3b178d4fe12d22e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3b178d4fe12d22e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3b178d4fe12d22e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3b178d4fe12d22e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3b178d4fe12d22e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3b178d4fe12d22e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3b178d4fe12d22e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3b178d4fe12d22e8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3b178d4fe12d22e8)]
    #[bench::space_run(args = (8usize), setup = setup_native_3b178d4fe12d22e8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3b178d4fe12d22e8)]
    #[bench::alternating(args = (10usize), setup = setup_native_3b178d4fe12d22e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3b178d4fe12d22e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3b178d4fe12d22e8)]
    fn native_3b178d4fe12d22e8(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3b178d4fe12d22e8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0fbffcd7e0c69033(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0FBFFCD7E0C69033,
        GROUP_NAME,
        "count_pcre_a_za_z_d_0fbffcd7e0c69033"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0fbffcd7e0c69033)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0fbffcd7e0c69033)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0fbffcd7e0c69033)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0fbffcd7e0c69033)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0fbffcd7e0c69033)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0fbffcd7e0c69033)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0fbffcd7e0c69033)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0fbffcd7e0c69033)]
    #[bench::space_run(args = (8usize), setup = setup_native_0fbffcd7e0c69033)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0fbffcd7e0c69033)]
    #[bench::alternating(args = (10usize), setup = setup_native_0fbffcd7e0c69033)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0fbffcd7e0c69033)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0fbffcd7e0c69033)]
    fn native_0fbffcd7e0c69033(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0fbffcd7e0c69033"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0336370004dbfc25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0336370004DBFC25,
        GROUP_NAME,
        "count_pcre_a_z_a_z_0336370004dbfc25"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0336370004dbfc25)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0336370004dbfc25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0336370004dbfc25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0336370004dbfc25)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0336370004dbfc25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0336370004dbfc25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0336370004dbfc25)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0336370004dbfc25)]
    #[bench::space_run(args = (8usize), setup = setup_native_0336370004dbfc25)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0336370004dbfc25)]
    #[bench::alternating(args = (10usize), setup = setup_native_0336370004dbfc25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0336370004dbfc25)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0336370004dbfc25)]
    fn native_0336370004dbfc25(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0336370004dbfc25"
        );
        std::hint::black_box(result)
    }
    fn setup_native_64411639eb40727c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_64411639EB40727C, GROUP_NAME, "count_pcre_w_64411639eb40727c")]
    #[bench::empty(args = (0usize), setup = setup_native_64411639eb40727c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_64411639eb40727c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_64411639eb40727c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_64411639eb40727c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_64411639eb40727c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_64411639eb40727c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_64411639eb40727c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_64411639eb40727c)]
    #[bench::space_run(args = (8usize), setup = setup_native_64411639eb40727c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_64411639eb40727c)]
    #[bench::alternating(args = (10usize), setup = setup_native_64411639eb40727c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_64411639eb40727c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_64411639eb40727c)]
    fn native_64411639eb40727c(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_64411639eb40727c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_10a61b5925a64e65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_10A61B5925A64E65,
        GROUP_NAME,
        "count_pcre_pattern_10a61b5925a64e65"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_10a61b5925a64e65)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_10a61b5925a64e65)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_10a61b5925a64e65)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_10a61b5925a64e65)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_10a61b5925a64e65)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_10a61b5925a64e65)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_10a61b5925a64e65)]
    #[bench::zero_run(args = (7usize), setup = setup_native_10a61b5925a64e65)]
    #[bench::space_run(args = (8usize), setup = setup_native_10a61b5925a64e65)]
    #[bench::newline_run(args = (9usize), setup = setup_native_10a61b5925a64e65)]
    #[bench::alternating(args = (10usize), setup = setup_native_10a61b5925a64e65)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_10a61b5925a64e65)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_10a61b5925a64e65)]
    fn native_10a61b5925a64e65(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_10a61b5925a64e65"
        );
        std::hint::black_box(result)
    }
    fn setup_native_46ec1addadb8b0b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_46EC1ADDADB8B0B4,
        GROUP_NAME,
        "count_pcre_pl_p_lu_46ec1addadb8b0b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_46ec1addadb8b0b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_46ec1addadb8b0b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_46ec1addadb8b0b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_46ec1addadb8b0b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_46ec1addadb8b0b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_46ec1addadb8b0b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_46ec1addadb8b0b4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_46ec1addadb8b0b4)]
    #[bench::space_run(args = (8usize), setup = setup_native_46ec1addadb8b0b4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_46ec1addadb8b0b4)]
    #[bench::alternating(args = (10usize), setup = setup_native_46ec1addadb8b0b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_46ec1addadb8b0b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_46ec1addadb8b0b4)]
    fn native_46ec1addadb8b0b4(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_46ec1addadb8b0b4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a13445045a79a5c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A13445045A79A5C4,
        GROUP_NAME,
        "count_pcre_p_ll_p_lu_a13445045a79a5c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a13445045a79a5c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a13445045a79a5c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a13445045a79a5c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a13445045a79a5c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a13445045a79a5c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a13445045a79a5c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a13445045a79a5c4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a13445045a79a5c4)]
    #[bench::space_run(args = (8usize), setup = setup_native_a13445045a79a5c4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a13445045a79a5c4)]
    #[bench::alternating(args = (10usize), setup = setup_native_a13445045a79a5c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a13445045a79a5c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a13445045a79a5c4)]
    fn native_a13445045a79a5c4(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a13445045a79a5c4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_af887b5076429356(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AF887B5076429356,
        GROUP_NAME,
        "count_pcre_w_a_z_af887b5076429356"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_af887b5076429356)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_af887b5076429356)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_af887b5076429356)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_af887b5076429356)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_af887b5076429356)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_af887b5076429356)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_af887b5076429356)]
    #[bench::zero_run(args = (7usize), setup = setup_native_af887b5076429356)]
    #[bench::space_run(args = (8usize), setup = setup_native_af887b5076429356)]
    #[bench::newline_run(args = (9usize), setup = setup_native_af887b5076429356)]
    #[bench::alternating(args = (10usize), setup = setup_native_af887b5076429356)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_af887b5076429356)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_af887b5076429356)]
    fn native_af887b5076429356(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_af887b5076429356"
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
                criterion::BenchmarkId::new(NATIVE_EFF9E839FE3822C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eff9e839fe3822c0(regime);
                    bencher.iter(|| native_eff9e839fe3822c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_582736DFF3EEF531.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_582736dff3eef531(regime);
                    bencher.iter(|| native_582736dff3eef531(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_57F64DE075CA677F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_57f64de075ca677f(regime);
                    bencher.iter(|| native_57f64de075ca677f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_77D9F91C25C44406.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_77d9f91c25c44406(regime);
                    bencher.iter(|| native_77d9f91c25c44406(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_12A50EBFFBBBE025.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_12a50ebffbbbe025(regime);
                    bencher.iter(|| native_12a50ebffbbbe025(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A83C739C69873075.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a83c739c69873075(regime);
                    bencher.iter(|| native_a83c739c69873075(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F2E7487B64537C81.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f2e7487b64537c81(regime);
                    bencher.iter(|| native_f2e7487b64537c81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_723F978877098FEC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_723f978877098fec(regime);
                    bencher.iter(|| native_723f978877098fec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7A76956E3AC439DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a76956e3ac439dc(regime);
                    bencher.iter(|| native_7a76956e3ac439dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_77F1E935000BCEEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_77f1e935000bceea(regime);
                    bencher.iter(|| native_77f1e935000bceea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D26594372203A214.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d26594372203a214(regime);
                    bencher.iter(|| native_d26594372203a214(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3990D831F1B9388F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3990d831f1b9388f(regime);
                    bencher.iter(|| native_3990d831f1b9388f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DD260C9B2227BC48.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dd260c9b2227bc48(regime);
                    bencher.iter(|| native_dd260c9b2227bc48(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_08728A2232A89370.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_08728a2232a89370(regime);
                    bencher.iter(|| native_08728a2232a89370(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2DC2A6246D6D23B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2dc2a6246d6d23b6(regime);
                    bencher.iter(|| native_2dc2a6246d6d23b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CF4A73C1C2B813B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cf4a73c1c2b813b3(regime);
                    bencher.iter(|| native_cf4a73c1c2b813b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B587F31EB92F7FC6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b587f31eb92f7fc6(regime);
                    bencher.iter(|| native_b587f31eb92f7fc6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4213C3419769FC42.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4213c3419769fc42(regime);
                    bencher.iter(|| native_4213c3419769fc42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_69AC5CDC12074875.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_69ac5cdc12074875(regime);
                    bencher.iter(|| native_69ac5cdc12074875(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_857AFA8F0AD7FB43.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_857afa8f0ad7fb43(regime);
                    bencher.iter(|| native_857afa8f0ad7fb43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8976DE8FC0231B0A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8976de8fc0231b0a(regime);
                    bencher.iter(|| native_8976de8fc0231b0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DA42E76514220659.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_da42e76514220659(regime);
                    bencher.iter(|| native_da42e76514220659(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_441F3CBB47F5323C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_441f3cbb47f5323c(regime);
                    bencher.iter(|| native_441f3cbb47f5323c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0228452CC6A388BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0228452cc6a388bb(regime);
                    bencher.iter(|| native_0228452cc6a388bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3B178D4FE12D22E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3b178d4fe12d22e8(regime);
                    bencher.iter(|| native_3b178d4fe12d22e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0FBFFCD7E0C69033.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0fbffcd7e0c69033(regime);
                    bencher.iter(|| native_0fbffcd7e0c69033(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0336370004DBFC25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0336370004dbfc25(regime);
                    bencher.iter(|| native_0336370004dbfc25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_64411639EB40727C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_64411639eb40727c(regime);
                    bencher.iter(|| native_64411639eb40727c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_10A61B5925A64E65.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_10a61b5925a64e65(regime);
                    bencher.iter(|| native_10a61b5925a64e65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_46EC1ADDADB8B0B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_46ec1addadb8b0b4(regime);
                    bencher.iter(|| native_46ec1addadb8b0b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A13445045A79A5C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a13445045a79a5c4(regime);
                    bencher.iter(|| native_a13445045a79a5c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AF887B5076429356.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_af887b5076429356(regime);
                    bencher.iter(|| native_af887b5076429356(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_EFF9E839FE3822C0 , NATIVE_582736DFF3EEF531 , NATIVE_57F64DE075CA677F , NATIVE_77D9F91C25C44406 , NATIVE_12A50EBFFBBBE025 , NATIVE_A83C739C69873075 , NATIVE_F2E7487B64537C81 , NATIVE_723F978877098FEC , NATIVE_7A76956E3AC439DC , NATIVE_77F1E935000BCEEA , NATIVE_D26594372203A214 , NATIVE_3990D831F1B9388F , NATIVE_DD260C9B2227BC48 , NATIVE_08728A2232A89370 , NATIVE_2DC2A6246D6D23B6 , NATIVE_CF4A73C1C2B813B3 , NATIVE_B587F31EB92F7FC6 , NATIVE_4213C3419769FC42 , NATIVE_69AC5CDC12074875 , NATIVE_857AFA8F0AD7FB43 , NATIVE_8976DE8FC0231B0A , NATIVE_DA42E76514220659 , NATIVE_441F3CBB47F5323C , NATIVE_0228452CC6A388BB , NATIVE_3B178D4FE12D22E8 , NATIVE_0FBFFCD7E0C69033 , NATIVE_0336370004DBFC25 , NATIVE_64411639EB40727C , NATIVE_10A61B5925A64E65 , NATIVE_46EC1ADDADB8B0B4 , NATIVE_A13445045A79A5C4 , NATIVE_AF887B5076429356] , } , } ,);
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
