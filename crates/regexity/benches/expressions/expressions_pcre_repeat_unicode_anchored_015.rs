//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_anchored_015";
regexity::regex!(Native0, "^\\/page\\/(\\d+)$", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^\\/page\\/(\\d+)$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\Amin_post_count:(\\d+)\\z", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\Amin_post_count:(\\d+)\\z", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^homebrew/homebrew/([\\w+-.@]+)$", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^homebrew/homebrew/([\\w+-.@]+)$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^widgetGoal_(\\d+)$", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^widgetGoal_(\\d+)$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^twitter:(.+)$", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^twitter:(.+)$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^user-(\\d+)$", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^user-(\\d+)$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\Amax_views:(\\d+)\\z", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\Amax_views:(\\d+)\\z", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\Amin_posts:(\\d+)\\z", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\Amin_posts:(\\d+)\\z", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^border-(.+)$", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^border-(.+)$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^format(\\d+)$", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^format(\\d+)$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\Agroup_messages:(.+)\\z", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\Agroup_messages:(.+)\\z", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^custom_dimension_(\\d+)$", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^custom_dimension_(\\d+)$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\Auser:(.+)\\z", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\Auser:(.+)\\z", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^HTTP\\/([\\d.]+)$", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^HTTP\\/([\\d.]+)$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "\\A\\#([\\p{L}\\p{M}0-9\\-:=]+)\\z",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\A\\#([\\p{L}\\p{M}0-9\\-:=]+)\\z", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^ERROR: (\\d+)$", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^ERROR: (\\d+)$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\Amin_views:(\\d+)\\z", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\Amin_views:(\\d+)\\z", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^vcard://(.+)$", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^vcard://(.+)$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\Agroup:(.+)\\z", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\Agroup:(.+)\\z", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^rcmfile(\\w+)$", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^rcmfile(\\w+)$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\Amax_posts:(\\d+)\\z", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\Amax_posts:(\\d+)\\z", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^optionsmenu(.+)$", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^optionsmenu(.+)$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^border-(\\d+)$", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^border-(\\d+)$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^flex-(\\d+)$", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^flex-(\\d+)$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\ABearer (.+)\\z", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\ABearer (.+)\\z", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^>(\\S+)\\s+(\\d+)\\s+(\\d+)\\s+(\\d+)\\s+(\\d+)\\s+(\\d+)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^>(\\S+)\\s+(\\d+)\\s+(\\d+)\\s+(\\d+)\\s+(\\d+)\\s+(\\d+)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^SOURCEINFO=(\\S+)\\s+(\\S+)\\s+(\\S+)\\s+(\\S+)\\s+(.*)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^SOURCEINFO=(\\S+)\\s+(\\S+)\\s+(\\S+)\\s+(\\S+)\\s+(.*)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^>(\\S+)\\s+(.*)", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^>(\\S+)\\s+(.*)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^# \\$OpenBSD: (\\w+)[(.rc),]?", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^# \\$OpenBSD: (\\w+)[(.rc),]?", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\Agitdir: (.+)\\n?\\z", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\Agitdir: (.+)\\n?\\z", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\A/video/(?<id>\\d+)/?\\z", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\A/video/(?<id>\\d+)/?\\z", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^HTTP\\/([\\d.]+) ([0-9]+)(.*)", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^HTTP\\/([\\d.]+) ([0-9]+)(.*)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 11838usize,
        id: "34448bc163c58756",
        pattern: "^\\/page\\/(\\d+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-admin/site-editor.php",
        dialect: "pcre",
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
        index: 7261usize,
        id: "3ece00d803e1d5d5",
        pattern: "\\Amin_post_count:(\\d+)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/search.rb",
        dialect: "pcre",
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
        index: 12566usize,
        id: "3fbe5cdddd0f24e6",
        pattern: "^homebrew/homebrew/([\\w+-.@]+)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/bundle/dsl.rb",
        dialect: "pcre",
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
        index: 12950usize,
        id: "6b8e08f782262e37",
        pattern: "^widgetGoal_(\\d+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/plugins/ScheduledReports/WidgetReportMapper.php",
        dialect: "pcre",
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
        index: 12883usize,
        id: "747bc0e036c49738",
        pattern: "^twitter:(.+)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/onebox/engine/standard_embed.rb",
        dialect: "pcre",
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
        index: 12901usize,
        id: "85f4e7505b0ca85d",
        pattern: "^user-(\\d+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/comment.php",
        dialect: "pcre",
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
        index: 7260usize,
        id: "8f6b220c9ad4676d",
        pattern: "\\Amax_views:(\\d+)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/search.rb",
        dialect: "pcre",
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
        index: 7262usize,
        id: "92eefb3a66fe227e",
        pattern: "\\Amin_posts:(\\d+)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/search.rb",
        dialect: "pcre",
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
        index: 12401usize,
        id: "a2d67db46e86af84",
        pattern: "^border-(.+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Tui/Style/TailwindStylesheet.php",
        dialect: "pcre",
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
        index: 12521usize,
        id: "ab96cef3b65a850e",
        pattern: "^format(\\d+)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/fluent/fluentd/blob/ed864f0e8dfae73a276d7f563cc3bb22f0a39df7/lib/fluent/plugin/parser_multiline.rb",
        dialect: "pcre",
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
        index: 7214usize,
        id: "b1db2b2353b902b0",
        pattern: "\\Agroup_messages:(.+)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/search.rb",
        dialect: "pcre",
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
        index: 12434usize,
        id: "b5e5fd70707b264a",
        pattern: "^custom_dimension_(\\d+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/plugins/CustomDimensions/Dao/LogTable.php",
        dialect: "pcre",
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
        index: 7267usize,
        id: "bc9980e83c45b8a9",
        pattern: "\\Auser:(.+)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/search.rb",
        dialect: "pcre",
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
        index: 10739usize,
        id: "be5e8fa4106edeec",
        pattern: "^HTTP\\/([\\d.]+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Http/ServerRequest.php",
        dialect: "pcre",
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
        index: 7171usize,
        id: "c8e481dcce43c342",
        pattern: "\\A\\#([\\p{L}\\p{M}0-9\\-:=]+)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/search.rb",
        dialect: "pcre",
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
        index: 10710usize,
        id: "cdd639738927d5e7",
        pattern: "^ERROR: (\\d+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Notifier/Bridge/SmsBiuras/SmsBiurasTransport.php",
        dialect: "pcre",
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
        index: 7263usize,
        id: "da4a30d7a25ab03b",
        pattern: "\\Amin_views:(\\d+)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/search.rb",
        dialect: "pcre",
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
        index: 12936usize,
        id: "da99209d17e57375",
        pattern: "^vcard://(.+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/vcard_attachments/vcard_attachments.php",
        dialect: "pcre",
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
        index: 7213usize,
        id: "e758bbeb37f8cde9",
        pattern: "\\Agroup:(.+)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/search.rb",
        dialect: "pcre",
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
        index: 12814usize,
        id: "ec5763d73fe2dc48",
        pattern: "^rcmfile(\\w+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/actions/settings/upload_display.php",
        dialect: "pcre",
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
        index: 7259usize,
        id: "f0c3829c7c716330",
        pattern: "\\Amax_posts:(\\d+)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/search.rb",
        dialect: "pcre",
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
        index: 12759usize,
        id: "f6e1ba0622703d38",
        pattern: "^optionsmenu(.+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/actions/mail/index.php",
        dialect: "pcre",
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
        index: 12402usize,
        id: "f98dec53ae6a890a",
        pattern: "^border-(\\d+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Tui/Style/TailwindStylesheet.php",
        dialect: "pcre",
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
        index: 12519usize,
        id: "fb0d8e1e6a042665",
        pattern: "^flex-(\\d+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Tui/Style/TailwindStylesheet.php",
        dialect: "pcre",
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
        index: 7073usize,
        id: "fc2dddb9574fd6a9",
        pattern: "\\ABearer (.+)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/actionpack/lib/action_dispatch/http/request.rb",
        dialect: "pcre",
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
        index: 10618usize,
        id: "dacd0e26c1b74ed0",
        pattern: "^>(\\S+)\\s+(\\d+)\\s+(\\d+)\\s+(\\d+)\\s+(\\d+)\\s+(\\d+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Tools/Lucy.pm",
        dialect: "pcre",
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
        index: 10848usize,
        id: "5e1e23dd5638fc00",
        pattern: "^SOURCEINFO=(\\S+)\\s+(\\S+)\\s+(\\S+)\\s+(\\S+)\\s+(.*)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/AlignIO/po.pm",
        dialect: "pcre",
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
        index: 10617usize,
        id: "dee3c7c2c9eb8b33",
        pattern: "^>(\\S+)\\s+(.*)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/SearchIO/erpin.pm",
        dialect: "pcre",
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
        index: 8648usize,
        id: "2c70c7823dd4a74f",
        pattern: "^# \\$OpenBSD: (\\w+)[(.rc),]?",
        engine: "Ruby Onigmo",
        url: "https://github.com/chef/chef/blob/7660208e142a6c48eaee90b27a19e4f88624bee0/lib/chef/provider/service/openbsd.rb",
        dialect: "pcre",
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
        index: 7212usize,
        id: "0bdc7a0628cfa63a",
        pattern: "\\Agitdir: (.+)\\n?\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/tap.rb",
        dialect: "pcre",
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
        index: 7068usize,
        id: "87746ce207914bbf",
        pattern: "\\A/video/(?<id>\\d+)/?\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/pretty_text.rb",
        dialect: "pcre",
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
        index: 10738usize,
        id: "fbfb0b0a90ec4767",
        pattern: "^HTTP\\/([\\d.]+) ([0-9]+)(.*)",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Http/Client/Response.php",
        dialect: "pcre",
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
    fn setup_native_34448bc163c58756(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_34448BC163C58756,
        GROUP_NAME,
        "count_pcre_page_d_34448bc163c58756"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_34448bc163c58756)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_34448bc163c58756)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_34448bc163c58756)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_34448bc163c58756)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_34448bc163c58756)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_34448bc163c58756)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_34448bc163c58756)]
    #[bench::zero_run(args = (7usize), setup = setup_native_34448bc163c58756)]
    #[bench::space_run(args = (8usize), setup = setup_native_34448bc163c58756)]
    #[bench::newline_run(args = (9usize), setup = setup_native_34448bc163c58756)]
    #[bench::alternating(args = (10usize), setup = setup_native_34448bc163c58756)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_34448bc163c58756)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_34448bc163c58756)]
    fn native_34448bc163c58756(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_34448bc163c58756"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_34448bc163c58756(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_34448BC163C58756,
        GROUP_NAME,
        "count_rust_page_d_34448bc163c58756"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_34448bc163c58756)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_34448bc163c58756)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_34448bc163c58756)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_34448bc163c58756)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_34448bc163c58756)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_34448bc163c58756)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_34448bc163c58756)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_34448bc163c58756)]
    #[bench::space_run(args = (8usize), setup = setup_rust_34448bc163c58756)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_34448bc163c58756)]
    #[bench::alternating(args = (10usize), setup = setup_rust_34448bc163c58756)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_34448bc163c58756)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_34448bc163c58756)]
    fn rust_34448bc163c58756(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_34448bc163c58756"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34448bc163c58756(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34448BC163C58756,
        GROUP_NAME,
        "count_rust_page_d_34448bc163c58756"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34448bc163c58756)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34448bc163c58756)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34448bc163c58756)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34448bc163c58756)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34448bc163c58756)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34448bc163c58756)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34448bc163c58756)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34448bc163c58756)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34448bc163c58756)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34448bc163c58756)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34448bc163c58756)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34448bc163c58756)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34448bc163c58756)]
    fn reference_34448bc163c58756(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34448bc163c58756"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3ece00d803e1d5d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3ECE00D803E1D5D5,
        GROUP_NAME,
        "count_pcre_amin_post_count_d_3ece00d803e1d5d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3ece00d803e1d5d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3ece00d803e1d5d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3ece00d803e1d5d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3ece00d803e1d5d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3ece00d803e1d5d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3ece00d803e1d5d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3ece00d803e1d5d5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3ece00d803e1d5d5)]
    #[bench::space_run(args = (8usize), setup = setup_native_3ece00d803e1d5d5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3ece00d803e1d5d5)]
    #[bench::alternating(args = (10usize), setup = setup_native_3ece00d803e1d5d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3ece00d803e1d5d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3ece00d803e1d5d5)]
    fn native_3ece00d803e1d5d5(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3ece00d803e1d5d5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3ece00d803e1d5d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3ECE00D803E1D5D5,
        GROUP_NAME,
        "count_rust_amin_post_count_d_3ece00d803e1d5d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3ece00d803e1d5d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3ece00d803e1d5d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3ece00d803e1d5d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3ece00d803e1d5d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3ece00d803e1d5d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3ece00d803e1d5d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3ece00d803e1d5d5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3ece00d803e1d5d5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3ece00d803e1d5d5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3ece00d803e1d5d5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3ece00d803e1d5d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3ece00d803e1d5d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3ece00d803e1d5d5)]
    fn rust_3ece00d803e1d5d5(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3ece00d803e1d5d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3ece00d803e1d5d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3ECE00D803E1D5D5,
        GROUP_NAME,
        "count_rust_amin_post_count_d_3ece00d803e1d5d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3ece00d803e1d5d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3ece00d803e1d5d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3ece00d803e1d5d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3ece00d803e1d5d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3ece00d803e1d5d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3ece00d803e1d5d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3ece00d803e1d5d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3ece00d803e1d5d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3ece00d803e1d5d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3ece00d803e1d5d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3ece00d803e1d5d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3ece00d803e1d5d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3ece00d803e1d5d5)]
    fn reference_3ece00d803e1d5d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3ece00d803e1d5d5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3fbe5cdddd0f24e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3FBE5CDDDD0F24E6,
        GROUP_NAME,
        "count_pcre_homebrew_homebrew_w_3fbe5cdddd0f24e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3fbe5cdddd0f24e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3fbe5cdddd0f24e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3fbe5cdddd0f24e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3fbe5cdddd0f24e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3fbe5cdddd0f24e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3fbe5cdddd0f24e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3fbe5cdddd0f24e6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3fbe5cdddd0f24e6)]
    #[bench::space_run(args = (8usize), setup = setup_native_3fbe5cdddd0f24e6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3fbe5cdddd0f24e6)]
    #[bench::alternating(args = (10usize), setup = setup_native_3fbe5cdddd0f24e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3fbe5cdddd0f24e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3fbe5cdddd0f24e6)]
    fn native_3fbe5cdddd0f24e6(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3fbe5cdddd0f24e6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3fbe5cdddd0f24e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3FBE5CDDDD0F24E6,
        GROUP_NAME,
        "count_rust_homebrew_homebrew_w_3fbe5cdddd0f24e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3fbe5cdddd0f24e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3fbe5cdddd0f24e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3fbe5cdddd0f24e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3fbe5cdddd0f24e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3fbe5cdddd0f24e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3fbe5cdddd0f24e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3fbe5cdddd0f24e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3fbe5cdddd0f24e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3fbe5cdddd0f24e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3fbe5cdddd0f24e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3fbe5cdddd0f24e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3fbe5cdddd0f24e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3fbe5cdddd0f24e6)]
    fn rust_3fbe5cdddd0f24e6(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3fbe5cdddd0f24e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3fbe5cdddd0f24e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3FBE5CDDDD0F24E6,
        GROUP_NAME,
        "count_rust_homebrew_homebrew_w_3fbe5cdddd0f24e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3fbe5cdddd0f24e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3fbe5cdddd0f24e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3fbe5cdddd0f24e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3fbe5cdddd0f24e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3fbe5cdddd0f24e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3fbe5cdddd0f24e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3fbe5cdddd0f24e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3fbe5cdddd0f24e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3fbe5cdddd0f24e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3fbe5cdddd0f24e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3fbe5cdddd0f24e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3fbe5cdddd0f24e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3fbe5cdddd0f24e6)]
    fn reference_3fbe5cdddd0f24e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3fbe5cdddd0f24e6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6b8e08f782262e37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6B8E08F782262E37,
        GROUP_NAME,
        "count_pcre_widgetgoal_d_6b8e08f782262e37"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6b8e08f782262e37)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6b8e08f782262e37)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6b8e08f782262e37)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6b8e08f782262e37)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6b8e08f782262e37)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6b8e08f782262e37)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6b8e08f782262e37)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6b8e08f782262e37)]
    #[bench::space_run(args = (8usize), setup = setup_native_6b8e08f782262e37)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6b8e08f782262e37)]
    #[bench::alternating(args = (10usize), setup = setup_native_6b8e08f782262e37)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6b8e08f782262e37)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6b8e08f782262e37)]
    fn native_6b8e08f782262e37(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6b8e08f782262e37"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6b8e08f782262e37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6B8E08F782262E37,
        GROUP_NAME,
        "count_rust_widgetgoal_d_6b8e08f782262e37"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6b8e08f782262e37)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6b8e08f782262e37)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6b8e08f782262e37)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6b8e08f782262e37)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6b8e08f782262e37)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6b8e08f782262e37)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6b8e08f782262e37)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6b8e08f782262e37)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6b8e08f782262e37)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6b8e08f782262e37)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6b8e08f782262e37)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6b8e08f782262e37)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6b8e08f782262e37)]
    fn rust_6b8e08f782262e37(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6b8e08f782262e37"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6b8e08f782262e37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6B8E08F782262E37,
        GROUP_NAME,
        "count_rust_widgetgoal_d_6b8e08f782262e37"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6b8e08f782262e37)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6b8e08f782262e37)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6b8e08f782262e37)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6b8e08f782262e37)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6b8e08f782262e37)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6b8e08f782262e37)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6b8e08f782262e37)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6b8e08f782262e37)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6b8e08f782262e37)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6b8e08f782262e37)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6b8e08f782262e37)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6b8e08f782262e37)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6b8e08f782262e37)]
    fn reference_6b8e08f782262e37(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6b8e08f782262e37"
        );
        std::hint::black_box(result)
    }
    fn setup_native_747bc0e036c49738(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_747BC0E036C49738,
        GROUP_NAME,
        "count_pcre_twitter_747bc0e036c49738"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_747bc0e036c49738)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_747bc0e036c49738)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_747bc0e036c49738)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_747bc0e036c49738)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_747bc0e036c49738)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_747bc0e036c49738)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_747bc0e036c49738)]
    #[bench::zero_run(args = (7usize), setup = setup_native_747bc0e036c49738)]
    #[bench::space_run(args = (8usize), setup = setup_native_747bc0e036c49738)]
    #[bench::newline_run(args = (9usize), setup = setup_native_747bc0e036c49738)]
    #[bench::alternating(args = (10usize), setup = setup_native_747bc0e036c49738)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_747bc0e036c49738)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_747bc0e036c49738)]
    fn native_747bc0e036c49738(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_747bc0e036c49738"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_747bc0e036c49738(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_747BC0E036C49738,
        GROUP_NAME,
        "count_rust_twitter_747bc0e036c49738"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_747bc0e036c49738)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_747bc0e036c49738)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_747bc0e036c49738)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_747bc0e036c49738)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_747bc0e036c49738)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_747bc0e036c49738)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_747bc0e036c49738)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_747bc0e036c49738)]
    #[bench::space_run(args = (8usize), setup = setup_rust_747bc0e036c49738)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_747bc0e036c49738)]
    #[bench::alternating(args = (10usize), setup = setup_rust_747bc0e036c49738)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_747bc0e036c49738)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_747bc0e036c49738)]
    fn rust_747bc0e036c49738(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_747bc0e036c49738"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_747bc0e036c49738(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_747BC0E036C49738,
        GROUP_NAME,
        "count_rust_twitter_747bc0e036c49738"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_747bc0e036c49738)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_747bc0e036c49738)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_747bc0e036c49738)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_747bc0e036c49738)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_747bc0e036c49738)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_747bc0e036c49738)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_747bc0e036c49738)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_747bc0e036c49738)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_747bc0e036c49738)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_747bc0e036c49738)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_747bc0e036c49738)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_747bc0e036c49738)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_747bc0e036c49738)]
    fn reference_747bc0e036c49738(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_747bc0e036c49738"
        );
        std::hint::black_box(result)
    }
    fn setup_native_85f4e7505b0ca85d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_85F4E7505B0CA85D,
        GROUP_NAME,
        "count_pcre_user_d_85f4e7505b0ca85d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_85f4e7505b0ca85d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_85f4e7505b0ca85d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_85f4e7505b0ca85d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_85f4e7505b0ca85d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_85f4e7505b0ca85d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_85f4e7505b0ca85d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_85f4e7505b0ca85d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_85f4e7505b0ca85d)]
    #[bench::space_run(args = (8usize), setup = setup_native_85f4e7505b0ca85d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_85f4e7505b0ca85d)]
    #[bench::alternating(args = (10usize), setup = setup_native_85f4e7505b0ca85d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_85f4e7505b0ca85d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_85f4e7505b0ca85d)]
    fn native_85f4e7505b0ca85d(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_85f4e7505b0ca85d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_85f4e7505b0ca85d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_85F4E7505B0CA85D,
        GROUP_NAME,
        "count_rust_user_d_85f4e7505b0ca85d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_85f4e7505b0ca85d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_85f4e7505b0ca85d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_85f4e7505b0ca85d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_85f4e7505b0ca85d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_85f4e7505b0ca85d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_85f4e7505b0ca85d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_85f4e7505b0ca85d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_85f4e7505b0ca85d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_85f4e7505b0ca85d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_85f4e7505b0ca85d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_85f4e7505b0ca85d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_85f4e7505b0ca85d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_85f4e7505b0ca85d)]
    fn rust_85f4e7505b0ca85d(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_85f4e7505b0ca85d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_85f4e7505b0ca85d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_85F4E7505B0CA85D,
        GROUP_NAME,
        "count_rust_user_d_85f4e7505b0ca85d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_85f4e7505b0ca85d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_85f4e7505b0ca85d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_85f4e7505b0ca85d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_85f4e7505b0ca85d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_85f4e7505b0ca85d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_85f4e7505b0ca85d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_85f4e7505b0ca85d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_85f4e7505b0ca85d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_85f4e7505b0ca85d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_85f4e7505b0ca85d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_85f4e7505b0ca85d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_85f4e7505b0ca85d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_85f4e7505b0ca85d)]
    fn reference_85f4e7505b0ca85d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_85f4e7505b0ca85d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8f6b220c9ad4676d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8F6B220C9AD4676D,
        GROUP_NAME,
        "count_pcre_amax_views_d_z_8f6b220c9ad4676d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8f6b220c9ad4676d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8f6b220c9ad4676d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8f6b220c9ad4676d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8f6b220c9ad4676d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8f6b220c9ad4676d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8f6b220c9ad4676d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8f6b220c9ad4676d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8f6b220c9ad4676d)]
    #[bench::space_run(args = (8usize), setup = setup_native_8f6b220c9ad4676d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8f6b220c9ad4676d)]
    #[bench::alternating(args = (10usize), setup = setup_native_8f6b220c9ad4676d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8f6b220c9ad4676d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8f6b220c9ad4676d)]
    fn native_8f6b220c9ad4676d(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8f6b220c9ad4676d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8f6b220c9ad4676d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8F6B220C9AD4676D,
        GROUP_NAME,
        "count_rust_amax_views_d_z_8f6b220c9ad4676d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8f6b220c9ad4676d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8f6b220c9ad4676d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8f6b220c9ad4676d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8f6b220c9ad4676d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8f6b220c9ad4676d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8f6b220c9ad4676d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8f6b220c9ad4676d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8f6b220c9ad4676d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8f6b220c9ad4676d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8f6b220c9ad4676d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8f6b220c9ad4676d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8f6b220c9ad4676d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8f6b220c9ad4676d)]
    fn rust_8f6b220c9ad4676d(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8f6b220c9ad4676d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8f6b220c9ad4676d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8F6B220C9AD4676D,
        GROUP_NAME,
        "count_rust_amax_views_d_z_8f6b220c9ad4676d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8f6b220c9ad4676d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8f6b220c9ad4676d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8f6b220c9ad4676d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8f6b220c9ad4676d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8f6b220c9ad4676d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8f6b220c9ad4676d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8f6b220c9ad4676d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8f6b220c9ad4676d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8f6b220c9ad4676d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8f6b220c9ad4676d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8f6b220c9ad4676d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8f6b220c9ad4676d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8f6b220c9ad4676d)]
    fn reference_8f6b220c9ad4676d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8f6b220c9ad4676d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_92eefb3a66fe227e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_92EEFB3A66FE227E,
        GROUP_NAME,
        "count_pcre_amin_posts_d_z_92eefb3a66fe227e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_92eefb3a66fe227e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_92eefb3a66fe227e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_92eefb3a66fe227e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_92eefb3a66fe227e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_92eefb3a66fe227e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_92eefb3a66fe227e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_92eefb3a66fe227e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_92eefb3a66fe227e)]
    #[bench::space_run(args = (8usize), setup = setup_native_92eefb3a66fe227e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_92eefb3a66fe227e)]
    #[bench::alternating(args = (10usize), setup = setup_native_92eefb3a66fe227e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_92eefb3a66fe227e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_92eefb3a66fe227e)]
    fn native_92eefb3a66fe227e(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_92eefb3a66fe227e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_92eefb3a66fe227e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_92EEFB3A66FE227E,
        GROUP_NAME,
        "count_rust_amin_posts_d_z_92eefb3a66fe227e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_92eefb3a66fe227e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_92eefb3a66fe227e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_92eefb3a66fe227e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_92eefb3a66fe227e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_92eefb3a66fe227e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_92eefb3a66fe227e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_92eefb3a66fe227e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_92eefb3a66fe227e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_92eefb3a66fe227e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_92eefb3a66fe227e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_92eefb3a66fe227e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_92eefb3a66fe227e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_92eefb3a66fe227e)]
    fn rust_92eefb3a66fe227e(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_92eefb3a66fe227e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_92eefb3a66fe227e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_92EEFB3A66FE227E,
        GROUP_NAME,
        "count_rust_amin_posts_d_z_92eefb3a66fe227e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_92eefb3a66fe227e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_92eefb3a66fe227e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_92eefb3a66fe227e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_92eefb3a66fe227e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_92eefb3a66fe227e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_92eefb3a66fe227e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_92eefb3a66fe227e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_92eefb3a66fe227e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_92eefb3a66fe227e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_92eefb3a66fe227e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_92eefb3a66fe227e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_92eefb3a66fe227e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_92eefb3a66fe227e)]
    fn reference_92eefb3a66fe227e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_92eefb3a66fe227e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a2d67db46e86af84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A2D67DB46E86AF84,
        GROUP_NAME,
        "count_pcre_border_a2d67db46e86af84"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a2d67db46e86af84)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a2d67db46e86af84)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a2d67db46e86af84)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a2d67db46e86af84)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a2d67db46e86af84)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a2d67db46e86af84)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a2d67db46e86af84)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a2d67db46e86af84)]
    #[bench::space_run(args = (8usize), setup = setup_native_a2d67db46e86af84)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a2d67db46e86af84)]
    #[bench::alternating(args = (10usize), setup = setup_native_a2d67db46e86af84)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a2d67db46e86af84)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a2d67db46e86af84)]
    fn native_a2d67db46e86af84(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a2d67db46e86af84"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2d67db46e86af84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A2D67DB46E86AF84,
        GROUP_NAME,
        "count_rust_border_a2d67db46e86af84"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a2d67db46e86af84)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2d67db46e86af84)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2d67db46e86af84)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2d67db46e86af84)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2d67db46e86af84)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2d67db46e86af84)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2d67db46e86af84)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2d67db46e86af84)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2d67db46e86af84)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2d67db46e86af84)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2d67db46e86af84)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2d67db46e86af84)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2d67db46e86af84)]
    fn rust_a2d67db46e86af84(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2d67db46e86af84"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2d67db46e86af84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2D67DB46E86AF84,
        GROUP_NAME,
        "count_rust_border_a2d67db46e86af84"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2d67db46e86af84)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2d67db46e86af84)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2d67db46e86af84)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2d67db46e86af84)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2d67db46e86af84)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2d67db46e86af84)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2d67db46e86af84)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2d67db46e86af84)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2d67db46e86af84)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2d67db46e86af84)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2d67db46e86af84)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2d67db46e86af84)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2d67db46e86af84)]
    fn reference_a2d67db46e86af84(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2d67db46e86af84"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ab96cef3b65a850e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AB96CEF3B65A850E,
        GROUP_NAME,
        "count_pcre_format_d_ab96cef3b65a850e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ab96cef3b65a850e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ab96cef3b65a850e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ab96cef3b65a850e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ab96cef3b65a850e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ab96cef3b65a850e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ab96cef3b65a850e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ab96cef3b65a850e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ab96cef3b65a850e)]
    #[bench::space_run(args = (8usize), setup = setup_native_ab96cef3b65a850e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ab96cef3b65a850e)]
    #[bench::alternating(args = (10usize), setup = setup_native_ab96cef3b65a850e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ab96cef3b65a850e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ab96cef3b65a850e)]
    fn native_ab96cef3b65a850e(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ab96cef3b65a850e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ab96cef3b65a850e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AB96CEF3B65A850E,
        GROUP_NAME,
        "count_rust_format_d_ab96cef3b65a850e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ab96cef3b65a850e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ab96cef3b65a850e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ab96cef3b65a850e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ab96cef3b65a850e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ab96cef3b65a850e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ab96cef3b65a850e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ab96cef3b65a850e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ab96cef3b65a850e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ab96cef3b65a850e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ab96cef3b65a850e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ab96cef3b65a850e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ab96cef3b65a850e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ab96cef3b65a850e)]
    fn rust_ab96cef3b65a850e(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ab96cef3b65a850e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ab96cef3b65a850e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AB96CEF3B65A850E,
        GROUP_NAME,
        "count_rust_format_d_ab96cef3b65a850e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ab96cef3b65a850e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ab96cef3b65a850e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ab96cef3b65a850e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ab96cef3b65a850e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ab96cef3b65a850e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ab96cef3b65a850e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ab96cef3b65a850e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ab96cef3b65a850e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ab96cef3b65a850e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ab96cef3b65a850e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ab96cef3b65a850e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ab96cef3b65a850e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ab96cef3b65a850e)]
    fn reference_ab96cef3b65a850e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ab96cef3b65a850e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b1db2b2353b902b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B1DB2B2353B902B0,
        GROUP_NAME,
        "count_rust_agroup_messages_z_b1db2b2353b902b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b1db2b2353b902b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b1db2b2353b902b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b1db2b2353b902b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b1db2b2353b902b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b1db2b2353b902b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b1db2b2353b902b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b1db2b2353b902b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b1db2b2353b902b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b1db2b2353b902b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b1db2b2353b902b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b1db2b2353b902b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b1db2b2353b902b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b1db2b2353b902b0)]
    fn rust_b1db2b2353b902b0(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b1db2b2353b902b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1db2b2353b902b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1DB2B2353B902B0,
        GROUP_NAME,
        "count_rust_agroup_messages_z_b1db2b2353b902b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1db2b2353b902b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1db2b2353b902b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1db2b2353b902b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1db2b2353b902b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1db2b2353b902b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1db2b2353b902b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1db2b2353b902b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1db2b2353b902b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1db2b2353b902b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1db2b2353b902b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1db2b2353b902b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1db2b2353b902b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1db2b2353b902b0)]
    fn reference_b1db2b2353b902b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1db2b2353b902b0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b5e5fd70707b264a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B5E5FD70707B264A,
        GROUP_NAME,
        "count_pcre_custom_dimension_d_b5e5fd70707b264a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b5e5fd70707b264a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b5e5fd70707b264a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b5e5fd70707b264a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b5e5fd70707b264a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b5e5fd70707b264a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b5e5fd70707b264a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b5e5fd70707b264a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b5e5fd70707b264a)]
    #[bench::space_run(args = (8usize), setup = setup_native_b5e5fd70707b264a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b5e5fd70707b264a)]
    #[bench::alternating(args = (10usize), setup = setup_native_b5e5fd70707b264a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b5e5fd70707b264a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b5e5fd70707b264a)]
    fn native_b5e5fd70707b264a(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b5e5fd70707b264a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b5e5fd70707b264a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B5E5FD70707B264A,
        GROUP_NAME,
        "count_rust_custom_dimension_d_b5e5fd70707b264a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b5e5fd70707b264a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b5e5fd70707b264a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b5e5fd70707b264a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b5e5fd70707b264a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b5e5fd70707b264a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b5e5fd70707b264a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b5e5fd70707b264a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b5e5fd70707b264a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b5e5fd70707b264a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b5e5fd70707b264a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b5e5fd70707b264a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b5e5fd70707b264a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b5e5fd70707b264a)]
    fn rust_b5e5fd70707b264a(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b5e5fd70707b264a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b5e5fd70707b264a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B5E5FD70707B264A,
        GROUP_NAME,
        "count_rust_custom_dimension_d_b5e5fd70707b264a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b5e5fd70707b264a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b5e5fd70707b264a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b5e5fd70707b264a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b5e5fd70707b264a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b5e5fd70707b264a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b5e5fd70707b264a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b5e5fd70707b264a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b5e5fd70707b264a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b5e5fd70707b264a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b5e5fd70707b264a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b5e5fd70707b264a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b5e5fd70707b264a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b5e5fd70707b264a)]
    fn reference_b5e5fd70707b264a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b5e5fd70707b264a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bc9980e83c45b8a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BC9980E83C45B8A9,
        GROUP_NAME,
        "count_rust_auser_z_bc9980e83c45b8a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bc9980e83c45b8a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bc9980e83c45b8a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bc9980e83c45b8a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bc9980e83c45b8a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bc9980e83c45b8a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bc9980e83c45b8a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bc9980e83c45b8a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bc9980e83c45b8a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bc9980e83c45b8a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bc9980e83c45b8a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bc9980e83c45b8a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bc9980e83c45b8a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bc9980e83c45b8a9)]
    fn rust_bc9980e83c45b8a9(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bc9980e83c45b8a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bc9980e83c45b8a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BC9980E83C45B8A9,
        GROUP_NAME,
        "count_rust_auser_z_bc9980e83c45b8a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bc9980e83c45b8a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bc9980e83c45b8a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bc9980e83c45b8a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bc9980e83c45b8a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bc9980e83c45b8a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bc9980e83c45b8a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bc9980e83c45b8a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bc9980e83c45b8a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bc9980e83c45b8a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bc9980e83c45b8a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bc9980e83c45b8a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bc9980e83c45b8a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bc9980e83c45b8a9)]
    fn reference_bc9980e83c45b8a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bc9980e83c45b8a9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_be5e8fa4106edeec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BE5E8FA4106EDEEC,
        GROUP_NAME,
        "count_pcre_http_d_be5e8fa4106edeec"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_be5e8fa4106edeec)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_be5e8fa4106edeec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_be5e8fa4106edeec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_be5e8fa4106edeec)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_be5e8fa4106edeec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_be5e8fa4106edeec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_be5e8fa4106edeec)]
    #[bench::zero_run(args = (7usize), setup = setup_native_be5e8fa4106edeec)]
    #[bench::space_run(args = (8usize), setup = setup_native_be5e8fa4106edeec)]
    #[bench::newline_run(args = (9usize), setup = setup_native_be5e8fa4106edeec)]
    #[bench::alternating(args = (10usize), setup = setup_native_be5e8fa4106edeec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_be5e8fa4106edeec)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_be5e8fa4106edeec)]
    fn native_be5e8fa4106edeec(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_be5e8fa4106edeec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be5e8fa4106edeec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BE5E8FA4106EDEEC,
        GROUP_NAME,
        "count_rust_http_d_be5e8fa4106edeec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_be5e8fa4106edeec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be5e8fa4106edeec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be5e8fa4106edeec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be5e8fa4106edeec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be5e8fa4106edeec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be5e8fa4106edeec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be5e8fa4106edeec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be5e8fa4106edeec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be5e8fa4106edeec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be5e8fa4106edeec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be5e8fa4106edeec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be5e8fa4106edeec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be5e8fa4106edeec)]
    fn rust_be5e8fa4106edeec(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be5e8fa4106edeec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be5e8fa4106edeec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE5E8FA4106EDEEC,
        GROUP_NAME,
        "count_rust_http_d_be5e8fa4106edeec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be5e8fa4106edeec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be5e8fa4106edeec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be5e8fa4106edeec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be5e8fa4106edeec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be5e8fa4106edeec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be5e8fa4106edeec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be5e8fa4106edeec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be5e8fa4106edeec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be5e8fa4106edeec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be5e8fa4106edeec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be5e8fa4106edeec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be5e8fa4106edeec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be5e8fa4106edeec)]
    fn reference_be5e8fa4106edeec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be5e8fa4106edeec"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c8e481dcce43c342(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C8E481DCCE43C342,
        GROUP_NAME,
        "count_pcre_a_p_l_p_c8e481dcce43c342"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c8e481dcce43c342)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c8e481dcce43c342)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c8e481dcce43c342)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c8e481dcce43c342)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c8e481dcce43c342)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c8e481dcce43c342)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c8e481dcce43c342)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c8e481dcce43c342)]
    #[bench::space_run(args = (8usize), setup = setup_native_c8e481dcce43c342)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c8e481dcce43c342)]
    #[bench::alternating(args = (10usize), setup = setup_native_c8e481dcce43c342)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c8e481dcce43c342)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c8e481dcce43c342)]
    fn native_c8e481dcce43c342(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c8e481dcce43c342"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c8e481dcce43c342(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C8E481DCCE43C342,
        GROUP_NAME,
        "count_rust_a_p_l_p_c8e481dcce43c342"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c8e481dcce43c342)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c8e481dcce43c342)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c8e481dcce43c342)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c8e481dcce43c342)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c8e481dcce43c342)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c8e481dcce43c342)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c8e481dcce43c342)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c8e481dcce43c342)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c8e481dcce43c342)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c8e481dcce43c342)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c8e481dcce43c342)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c8e481dcce43c342)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c8e481dcce43c342)]
    fn rust_c8e481dcce43c342(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c8e481dcce43c342"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c8e481dcce43c342(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C8E481DCCE43C342,
        GROUP_NAME,
        "count_rust_a_p_l_p_c8e481dcce43c342"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c8e481dcce43c342)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c8e481dcce43c342)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c8e481dcce43c342)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c8e481dcce43c342)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c8e481dcce43c342)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c8e481dcce43c342)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c8e481dcce43c342)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c8e481dcce43c342)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c8e481dcce43c342)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c8e481dcce43c342)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c8e481dcce43c342)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c8e481dcce43c342)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c8e481dcce43c342)]
    fn reference_c8e481dcce43c342(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c8e481dcce43c342"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cdd639738927d5e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CDD639738927D5E7,
        GROUP_NAME,
        "count_pcre_error_d_cdd639738927d5e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cdd639738927d5e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cdd639738927d5e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cdd639738927d5e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cdd639738927d5e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cdd639738927d5e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cdd639738927d5e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cdd639738927d5e7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cdd639738927d5e7)]
    #[bench::space_run(args = (8usize), setup = setup_native_cdd639738927d5e7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cdd639738927d5e7)]
    #[bench::alternating(args = (10usize), setup = setup_native_cdd639738927d5e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cdd639738927d5e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cdd639738927d5e7)]
    fn native_cdd639738927d5e7(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cdd639738927d5e7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cdd639738927d5e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CDD639738927D5E7,
        GROUP_NAME,
        "count_rust_error_d_cdd639738927d5e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cdd639738927d5e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cdd639738927d5e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cdd639738927d5e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cdd639738927d5e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cdd639738927d5e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cdd639738927d5e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cdd639738927d5e7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cdd639738927d5e7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cdd639738927d5e7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cdd639738927d5e7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cdd639738927d5e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cdd639738927d5e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cdd639738927d5e7)]
    fn rust_cdd639738927d5e7(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cdd639738927d5e7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cdd639738927d5e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CDD639738927D5E7,
        GROUP_NAME,
        "count_rust_error_d_cdd639738927d5e7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cdd639738927d5e7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cdd639738927d5e7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cdd639738927d5e7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cdd639738927d5e7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cdd639738927d5e7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cdd639738927d5e7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cdd639738927d5e7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cdd639738927d5e7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cdd639738927d5e7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cdd639738927d5e7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cdd639738927d5e7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cdd639738927d5e7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cdd639738927d5e7)]
    fn reference_cdd639738927d5e7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cdd639738927d5e7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_da4a30d7a25ab03b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DA4A30D7A25AB03B,
        GROUP_NAME,
        "count_pcre_amin_views_d_z_da4a30d7a25ab03b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_da4a30d7a25ab03b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_da4a30d7a25ab03b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_da4a30d7a25ab03b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_da4a30d7a25ab03b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_da4a30d7a25ab03b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_da4a30d7a25ab03b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_da4a30d7a25ab03b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_da4a30d7a25ab03b)]
    #[bench::space_run(args = (8usize), setup = setup_native_da4a30d7a25ab03b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_da4a30d7a25ab03b)]
    #[bench::alternating(args = (10usize), setup = setup_native_da4a30d7a25ab03b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_da4a30d7a25ab03b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_da4a30d7a25ab03b)]
    fn native_da4a30d7a25ab03b(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_da4a30d7a25ab03b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_da4a30d7a25ab03b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DA4A30D7A25AB03B,
        GROUP_NAME,
        "count_rust_amin_views_d_z_da4a30d7a25ab03b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_da4a30d7a25ab03b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_da4a30d7a25ab03b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_da4a30d7a25ab03b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_da4a30d7a25ab03b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_da4a30d7a25ab03b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_da4a30d7a25ab03b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_da4a30d7a25ab03b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_da4a30d7a25ab03b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_da4a30d7a25ab03b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_da4a30d7a25ab03b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_da4a30d7a25ab03b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_da4a30d7a25ab03b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_da4a30d7a25ab03b)]
    fn rust_da4a30d7a25ab03b(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_da4a30d7a25ab03b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_da4a30d7a25ab03b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DA4A30D7A25AB03B,
        GROUP_NAME,
        "count_rust_amin_views_d_z_da4a30d7a25ab03b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_da4a30d7a25ab03b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_da4a30d7a25ab03b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_da4a30d7a25ab03b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_da4a30d7a25ab03b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_da4a30d7a25ab03b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_da4a30d7a25ab03b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_da4a30d7a25ab03b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_da4a30d7a25ab03b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_da4a30d7a25ab03b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_da4a30d7a25ab03b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_da4a30d7a25ab03b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_da4a30d7a25ab03b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_da4a30d7a25ab03b)]
    fn reference_da4a30d7a25ab03b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_da4a30d7a25ab03b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_da99209d17e57375(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DA99209D17E57375,
        GROUP_NAME,
        "count_pcre_vcard_da99209d17e57375"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_da99209d17e57375)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_da99209d17e57375)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_da99209d17e57375)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_da99209d17e57375)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_da99209d17e57375)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_da99209d17e57375)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_da99209d17e57375)]
    #[bench::zero_run(args = (7usize), setup = setup_native_da99209d17e57375)]
    #[bench::space_run(args = (8usize), setup = setup_native_da99209d17e57375)]
    #[bench::newline_run(args = (9usize), setup = setup_native_da99209d17e57375)]
    #[bench::alternating(args = (10usize), setup = setup_native_da99209d17e57375)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_da99209d17e57375)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_da99209d17e57375)]
    fn native_da99209d17e57375(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_da99209d17e57375"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_da99209d17e57375(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DA99209D17E57375, GROUP_NAME, "count_rust_vcard_da99209d17e57375")]
    #[bench::empty(args = (0usize), setup = setup_rust_da99209d17e57375)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_da99209d17e57375)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_da99209d17e57375)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_da99209d17e57375)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_da99209d17e57375)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_da99209d17e57375)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_da99209d17e57375)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_da99209d17e57375)]
    #[bench::space_run(args = (8usize), setup = setup_rust_da99209d17e57375)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_da99209d17e57375)]
    #[bench::alternating(args = (10usize), setup = setup_rust_da99209d17e57375)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_da99209d17e57375)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_da99209d17e57375)]
    fn rust_da99209d17e57375(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_da99209d17e57375"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_da99209d17e57375(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DA99209D17E57375,
        GROUP_NAME,
        "count_rust_vcard_da99209d17e57375"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_da99209d17e57375)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_da99209d17e57375)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_da99209d17e57375)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_da99209d17e57375)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_da99209d17e57375)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_da99209d17e57375)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_da99209d17e57375)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_da99209d17e57375)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_da99209d17e57375)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_da99209d17e57375)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_da99209d17e57375)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_da99209d17e57375)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_da99209d17e57375)]
    fn reference_da99209d17e57375(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_da99209d17e57375"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e758bbeb37f8cde9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E758BBEB37F8CDE9,
        GROUP_NAME,
        "count_rust_agroup_z_e758bbeb37f8cde9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e758bbeb37f8cde9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e758bbeb37f8cde9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e758bbeb37f8cde9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e758bbeb37f8cde9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e758bbeb37f8cde9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e758bbeb37f8cde9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e758bbeb37f8cde9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e758bbeb37f8cde9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e758bbeb37f8cde9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e758bbeb37f8cde9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e758bbeb37f8cde9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e758bbeb37f8cde9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e758bbeb37f8cde9)]
    fn rust_e758bbeb37f8cde9(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e758bbeb37f8cde9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e758bbeb37f8cde9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E758BBEB37F8CDE9,
        GROUP_NAME,
        "count_rust_agroup_z_e758bbeb37f8cde9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e758bbeb37f8cde9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e758bbeb37f8cde9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e758bbeb37f8cde9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e758bbeb37f8cde9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e758bbeb37f8cde9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e758bbeb37f8cde9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e758bbeb37f8cde9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e758bbeb37f8cde9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e758bbeb37f8cde9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e758bbeb37f8cde9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e758bbeb37f8cde9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e758bbeb37f8cde9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e758bbeb37f8cde9)]
    fn reference_e758bbeb37f8cde9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e758bbeb37f8cde9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ec5763d73fe2dc48(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EC5763D73FE2DC48,
        GROUP_NAME,
        "count_pcre_rcmfile_w_ec5763d73fe2dc48"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ec5763d73fe2dc48)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ec5763d73fe2dc48)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ec5763d73fe2dc48)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ec5763d73fe2dc48)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ec5763d73fe2dc48)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ec5763d73fe2dc48)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ec5763d73fe2dc48)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ec5763d73fe2dc48)]
    #[bench::space_run(args = (8usize), setup = setup_native_ec5763d73fe2dc48)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ec5763d73fe2dc48)]
    #[bench::alternating(args = (10usize), setup = setup_native_ec5763d73fe2dc48)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ec5763d73fe2dc48)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ec5763d73fe2dc48)]
    fn native_ec5763d73fe2dc48(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ec5763d73fe2dc48"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec5763d73fe2dc48(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC5763D73FE2DC48,
        GROUP_NAME,
        "count_rust_rcmfile_w_ec5763d73fe2dc48"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec5763d73fe2dc48)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec5763d73fe2dc48)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec5763d73fe2dc48)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec5763d73fe2dc48)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec5763d73fe2dc48)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec5763d73fe2dc48)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec5763d73fe2dc48)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec5763d73fe2dc48)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec5763d73fe2dc48)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec5763d73fe2dc48)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec5763d73fe2dc48)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec5763d73fe2dc48)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec5763d73fe2dc48)]
    fn rust_ec5763d73fe2dc48(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec5763d73fe2dc48"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec5763d73fe2dc48(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC5763D73FE2DC48,
        GROUP_NAME,
        "count_rust_rcmfile_w_ec5763d73fe2dc48"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec5763d73fe2dc48)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec5763d73fe2dc48)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec5763d73fe2dc48)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec5763d73fe2dc48)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec5763d73fe2dc48)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec5763d73fe2dc48)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec5763d73fe2dc48)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec5763d73fe2dc48)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec5763d73fe2dc48)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec5763d73fe2dc48)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec5763d73fe2dc48)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec5763d73fe2dc48)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec5763d73fe2dc48)]
    fn reference_ec5763d73fe2dc48(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec5763d73fe2dc48"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f0c3829c7c716330(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F0C3829C7C716330,
        GROUP_NAME,
        "count_pcre_amax_posts_d_z_f0c3829c7c716330"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f0c3829c7c716330)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f0c3829c7c716330)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f0c3829c7c716330)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f0c3829c7c716330)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f0c3829c7c716330)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f0c3829c7c716330)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f0c3829c7c716330)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f0c3829c7c716330)]
    #[bench::space_run(args = (8usize), setup = setup_native_f0c3829c7c716330)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f0c3829c7c716330)]
    #[bench::alternating(args = (10usize), setup = setup_native_f0c3829c7c716330)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f0c3829c7c716330)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f0c3829c7c716330)]
    fn native_f0c3829c7c716330(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f0c3829c7c716330"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f0c3829c7c716330(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F0C3829C7C716330,
        GROUP_NAME,
        "count_rust_amax_posts_d_z_f0c3829c7c716330"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f0c3829c7c716330)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f0c3829c7c716330)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f0c3829c7c716330)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f0c3829c7c716330)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f0c3829c7c716330)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f0c3829c7c716330)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f0c3829c7c716330)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f0c3829c7c716330)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f0c3829c7c716330)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f0c3829c7c716330)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f0c3829c7c716330)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f0c3829c7c716330)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f0c3829c7c716330)]
    fn rust_f0c3829c7c716330(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f0c3829c7c716330"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f0c3829c7c716330(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F0C3829C7C716330,
        GROUP_NAME,
        "count_rust_amax_posts_d_z_f0c3829c7c716330"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f0c3829c7c716330)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f0c3829c7c716330)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f0c3829c7c716330)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f0c3829c7c716330)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f0c3829c7c716330)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f0c3829c7c716330)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f0c3829c7c716330)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f0c3829c7c716330)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f0c3829c7c716330)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f0c3829c7c716330)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f0c3829c7c716330)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f0c3829c7c716330)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f0c3829c7c716330)]
    fn reference_f0c3829c7c716330(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f0c3829c7c716330"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f6e1ba0622703d38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F6E1BA0622703D38,
        GROUP_NAME,
        "count_pcre_optionsmenu_f6e1ba0622703d38"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f6e1ba0622703d38)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f6e1ba0622703d38)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f6e1ba0622703d38)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f6e1ba0622703d38)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f6e1ba0622703d38)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f6e1ba0622703d38)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f6e1ba0622703d38)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f6e1ba0622703d38)]
    #[bench::space_run(args = (8usize), setup = setup_native_f6e1ba0622703d38)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f6e1ba0622703d38)]
    #[bench::alternating(args = (10usize), setup = setup_native_f6e1ba0622703d38)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f6e1ba0622703d38)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f6e1ba0622703d38)]
    fn native_f6e1ba0622703d38(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f6e1ba0622703d38"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f6e1ba0622703d38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F6E1BA0622703D38,
        GROUP_NAME,
        "count_rust_optionsmenu_f6e1ba0622703d38"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f6e1ba0622703d38)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f6e1ba0622703d38)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f6e1ba0622703d38)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f6e1ba0622703d38)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f6e1ba0622703d38)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f6e1ba0622703d38)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f6e1ba0622703d38)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f6e1ba0622703d38)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f6e1ba0622703d38)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f6e1ba0622703d38)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f6e1ba0622703d38)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f6e1ba0622703d38)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f6e1ba0622703d38)]
    fn rust_f6e1ba0622703d38(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f6e1ba0622703d38"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f6e1ba0622703d38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F6E1BA0622703D38,
        GROUP_NAME,
        "count_rust_optionsmenu_f6e1ba0622703d38"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f6e1ba0622703d38)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f6e1ba0622703d38)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f6e1ba0622703d38)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f6e1ba0622703d38)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f6e1ba0622703d38)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f6e1ba0622703d38)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f6e1ba0622703d38)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f6e1ba0622703d38)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f6e1ba0622703d38)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f6e1ba0622703d38)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f6e1ba0622703d38)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f6e1ba0622703d38)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f6e1ba0622703d38)]
    fn reference_f6e1ba0622703d38(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f6e1ba0622703d38"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f98dec53ae6a890a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F98DEC53AE6A890A,
        GROUP_NAME,
        "count_pcre_border_d_f98dec53ae6a890a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f98dec53ae6a890a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f98dec53ae6a890a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f98dec53ae6a890a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f98dec53ae6a890a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f98dec53ae6a890a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f98dec53ae6a890a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f98dec53ae6a890a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f98dec53ae6a890a)]
    #[bench::space_run(args = (8usize), setup = setup_native_f98dec53ae6a890a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f98dec53ae6a890a)]
    #[bench::alternating(args = (10usize), setup = setup_native_f98dec53ae6a890a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f98dec53ae6a890a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f98dec53ae6a890a)]
    fn native_f98dec53ae6a890a(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f98dec53ae6a890a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f98dec53ae6a890a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F98DEC53AE6A890A,
        GROUP_NAME,
        "count_rust_border_d_f98dec53ae6a890a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f98dec53ae6a890a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f98dec53ae6a890a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f98dec53ae6a890a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f98dec53ae6a890a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f98dec53ae6a890a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f98dec53ae6a890a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f98dec53ae6a890a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f98dec53ae6a890a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f98dec53ae6a890a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f98dec53ae6a890a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f98dec53ae6a890a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f98dec53ae6a890a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f98dec53ae6a890a)]
    fn rust_f98dec53ae6a890a(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f98dec53ae6a890a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f98dec53ae6a890a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F98DEC53AE6A890A,
        GROUP_NAME,
        "count_rust_border_d_f98dec53ae6a890a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f98dec53ae6a890a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f98dec53ae6a890a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f98dec53ae6a890a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f98dec53ae6a890a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f98dec53ae6a890a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f98dec53ae6a890a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f98dec53ae6a890a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f98dec53ae6a890a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f98dec53ae6a890a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f98dec53ae6a890a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f98dec53ae6a890a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f98dec53ae6a890a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f98dec53ae6a890a)]
    fn reference_f98dec53ae6a890a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f98dec53ae6a890a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fb0d8e1e6a042665(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FB0D8E1E6A042665,
        GROUP_NAME,
        "count_pcre_flex_d_fb0d8e1e6a042665"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fb0d8e1e6a042665)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fb0d8e1e6a042665)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fb0d8e1e6a042665)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fb0d8e1e6a042665)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fb0d8e1e6a042665)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fb0d8e1e6a042665)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fb0d8e1e6a042665)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fb0d8e1e6a042665)]
    #[bench::space_run(args = (8usize), setup = setup_native_fb0d8e1e6a042665)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fb0d8e1e6a042665)]
    #[bench::alternating(args = (10usize), setup = setup_native_fb0d8e1e6a042665)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fb0d8e1e6a042665)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fb0d8e1e6a042665)]
    fn native_fb0d8e1e6a042665(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fb0d8e1e6a042665"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fb0d8e1e6a042665(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FB0D8E1E6A042665,
        GROUP_NAME,
        "count_rust_flex_d_fb0d8e1e6a042665"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fb0d8e1e6a042665)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fb0d8e1e6a042665)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fb0d8e1e6a042665)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fb0d8e1e6a042665)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fb0d8e1e6a042665)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fb0d8e1e6a042665)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fb0d8e1e6a042665)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fb0d8e1e6a042665)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fb0d8e1e6a042665)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fb0d8e1e6a042665)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fb0d8e1e6a042665)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fb0d8e1e6a042665)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fb0d8e1e6a042665)]
    fn rust_fb0d8e1e6a042665(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fb0d8e1e6a042665"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fb0d8e1e6a042665(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FB0D8E1E6A042665,
        GROUP_NAME,
        "count_rust_flex_d_fb0d8e1e6a042665"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fb0d8e1e6a042665)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fb0d8e1e6a042665)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fb0d8e1e6a042665)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fb0d8e1e6a042665)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fb0d8e1e6a042665)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fb0d8e1e6a042665)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fb0d8e1e6a042665)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fb0d8e1e6a042665)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fb0d8e1e6a042665)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fb0d8e1e6a042665)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fb0d8e1e6a042665)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fb0d8e1e6a042665)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fb0d8e1e6a042665)]
    fn reference_fb0d8e1e6a042665(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fb0d8e1e6a042665"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fc2dddb9574fd6a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FC2DDDB9574FD6A9,
        GROUP_NAME,
        "count_rust_abearer_z_fc2dddb9574fd6a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fc2dddb9574fd6a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fc2dddb9574fd6a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fc2dddb9574fd6a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fc2dddb9574fd6a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fc2dddb9574fd6a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fc2dddb9574fd6a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fc2dddb9574fd6a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fc2dddb9574fd6a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fc2dddb9574fd6a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fc2dddb9574fd6a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fc2dddb9574fd6a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fc2dddb9574fd6a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fc2dddb9574fd6a9)]
    fn rust_fc2dddb9574fd6a9(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fc2dddb9574fd6a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc2dddb9574fd6a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC2DDDB9574FD6A9,
        GROUP_NAME,
        "count_rust_abearer_z_fc2dddb9574fd6a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc2dddb9574fd6a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc2dddb9574fd6a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc2dddb9574fd6a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc2dddb9574fd6a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc2dddb9574fd6a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc2dddb9574fd6a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc2dddb9574fd6a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc2dddb9574fd6a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc2dddb9574fd6a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc2dddb9574fd6a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc2dddb9574fd6a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc2dddb9574fd6a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc2dddb9574fd6a9)]
    fn reference_fc2dddb9574fd6a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc2dddb9574fd6a9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dacd0e26c1b74ed0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DACD0E26C1B74ED0,
        GROUP_NAME,
        "count_pcre_s_s_d_s_dacd0e26c1b74ed0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dacd0e26c1b74ed0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dacd0e26c1b74ed0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dacd0e26c1b74ed0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dacd0e26c1b74ed0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dacd0e26c1b74ed0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dacd0e26c1b74ed0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dacd0e26c1b74ed0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dacd0e26c1b74ed0)]
    #[bench::space_run(args = (8usize), setup = setup_native_dacd0e26c1b74ed0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dacd0e26c1b74ed0)]
    #[bench::alternating(args = (10usize), setup = setup_native_dacd0e26c1b74ed0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dacd0e26c1b74ed0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dacd0e26c1b74ed0)]
    fn native_dacd0e26c1b74ed0(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dacd0e26c1b74ed0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dacd0e26c1b74ed0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DACD0E26C1B74ED0,
        GROUP_NAME,
        "count_rust_s_s_d_s_dacd0e26c1b74ed0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dacd0e26c1b74ed0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dacd0e26c1b74ed0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dacd0e26c1b74ed0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dacd0e26c1b74ed0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dacd0e26c1b74ed0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dacd0e26c1b74ed0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dacd0e26c1b74ed0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dacd0e26c1b74ed0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dacd0e26c1b74ed0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dacd0e26c1b74ed0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dacd0e26c1b74ed0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dacd0e26c1b74ed0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dacd0e26c1b74ed0)]
    fn rust_dacd0e26c1b74ed0(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dacd0e26c1b74ed0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dacd0e26c1b74ed0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DACD0E26C1B74ED0,
        GROUP_NAME,
        "count_rust_s_s_d_s_dacd0e26c1b74ed0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dacd0e26c1b74ed0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dacd0e26c1b74ed0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dacd0e26c1b74ed0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dacd0e26c1b74ed0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dacd0e26c1b74ed0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dacd0e26c1b74ed0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dacd0e26c1b74ed0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dacd0e26c1b74ed0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dacd0e26c1b74ed0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dacd0e26c1b74ed0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dacd0e26c1b74ed0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dacd0e26c1b74ed0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dacd0e26c1b74ed0)]
    fn reference_dacd0e26c1b74ed0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dacd0e26c1b74ed0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5e1e23dd5638fc00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5E1E23DD5638FC00,
        GROUP_NAME,
        "count_pcre_sourceinfo_s_s_s_5e1e23dd5638fc00"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5e1e23dd5638fc00)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5e1e23dd5638fc00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5e1e23dd5638fc00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5e1e23dd5638fc00)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5e1e23dd5638fc00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5e1e23dd5638fc00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5e1e23dd5638fc00)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5e1e23dd5638fc00)]
    #[bench::space_run(args = (8usize), setup = setup_native_5e1e23dd5638fc00)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5e1e23dd5638fc00)]
    #[bench::alternating(args = (10usize), setup = setup_native_5e1e23dd5638fc00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5e1e23dd5638fc00)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5e1e23dd5638fc00)]
    fn native_5e1e23dd5638fc00(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5e1e23dd5638fc00"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e1e23dd5638fc00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5E1E23DD5638FC00,
        GROUP_NAME,
        "count_rust_sourceinfo_s_s_s_5e1e23dd5638fc00"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5e1e23dd5638fc00)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e1e23dd5638fc00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e1e23dd5638fc00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e1e23dd5638fc00)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e1e23dd5638fc00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e1e23dd5638fc00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e1e23dd5638fc00)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e1e23dd5638fc00)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e1e23dd5638fc00)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e1e23dd5638fc00)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e1e23dd5638fc00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e1e23dd5638fc00)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e1e23dd5638fc00)]
    fn rust_5e1e23dd5638fc00(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e1e23dd5638fc00"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e1e23dd5638fc00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E1E23DD5638FC00,
        GROUP_NAME,
        "count_rust_sourceinfo_s_s_s_5e1e23dd5638fc00"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e1e23dd5638fc00)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e1e23dd5638fc00)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e1e23dd5638fc00)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e1e23dd5638fc00)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e1e23dd5638fc00)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e1e23dd5638fc00)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e1e23dd5638fc00)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e1e23dd5638fc00)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e1e23dd5638fc00)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e1e23dd5638fc00)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e1e23dd5638fc00)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e1e23dd5638fc00)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e1e23dd5638fc00)]
    fn reference_5e1e23dd5638fc00(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e1e23dd5638fc00"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dee3c7c2c9eb8b33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DEE3C7C2C9EB8B33, GROUP_NAME, "count_rust_s_s_dee3c7c2c9eb8b33")]
    #[bench::empty(args = (0usize), setup = setup_rust_dee3c7c2c9eb8b33)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dee3c7c2c9eb8b33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dee3c7c2c9eb8b33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dee3c7c2c9eb8b33)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dee3c7c2c9eb8b33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dee3c7c2c9eb8b33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dee3c7c2c9eb8b33)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dee3c7c2c9eb8b33)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dee3c7c2c9eb8b33)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dee3c7c2c9eb8b33)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dee3c7c2c9eb8b33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dee3c7c2c9eb8b33)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dee3c7c2c9eb8b33)]
    fn rust_dee3c7c2c9eb8b33(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dee3c7c2c9eb8b33"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dee3c7c2c9eb8b33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DEE3C7C2C9EB8B33,
        GROUP_NAME,
        "count_rust_s_s_dee3c7c2c9eb8b33"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dee3c7c2c9eb8b33)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dee3c7c2c9eb8b33)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dee3c7c2c9eb8b33)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dee3c7c2c9eb8b33)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dee3c7c2c9eb8b33)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dee3c7c2c9eb8b33)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dee3c7c2c9eb8b33)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dee3c7c2c9eb8b33)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dee3c7c2c9eb8b33)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dee3c7c2c9eb8b33)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dee3c7c2c9eb8b33)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dee3c7c2c9eb8b33)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dee3c7c2c9eb8b33)]
    fn reference_dee3c7c2c9eb8b33(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dee3c7c2c9eb8b33"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2c70c7823dd4a74f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2C70C7823DD4A74F,
        GROUP_NAME,
        "count_pcre_openbsd_w_rc_2c70c7823dd4a74f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2c70c7823dd4a74f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2c70c7823dd4a74f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2c70c7823dd4a74f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2c70c7823dd4a74f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2c70c7823dd4a74f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2c70c7823dd4a74f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2c70c7823dd4a74f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2c70c7823dd4a74f)]
    #[bench::space_run(args = (8usize), setup = setup_native_2c70c7823dd4a74f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2c70c7823dd4a74f)]
    #[bench::alternating(args = (10usize), setup = setup_native_2c70c7823dd4a74f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2c70c7823dd4a74f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2c70c7823dd4a74f)]
    fn native_2c70c7823dd4a74f(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2c70c7823dd4a74f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2c70c7823dd4a74f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2C70C7823DD4A74F,
        GROUP_NAME,
        "count_rust_openbsd_w_rc_2c70c7823dd4a74f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2c70c7823dd4a74f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2c70c7823dd4a74f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2c70c7823dd4a74f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2c70c7823dd4a74f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2c70c7823dd4a74f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2c70c7823dd4a74f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2c70c7823dd4a74f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2c70c7823dd4a74f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2c70c7823dd4a74f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2c70c7823dd4a74f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2c70c7823dd4a74f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2c70c7823dd4a74f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2c70c7823dd4a74f)]
    fn rust_2c70c7823dd4a74f(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2c70c7823dd4a74f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2c70c7823dd4a74f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2C70C7823DD4A74F,
        GROUP_NAME,
        "count_rust_openbsd_w_rc_2c70c7823dd4a74f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2c70c7823dd4a74f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2c70c7823dd4a74f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2c70c7823dd4a74f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2c70c7823dd4a74f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2c70c7823dd4a74f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2c70c7823dd4a74f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2c70c7823dd4a74f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2c70c7823dd4a74f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2c70c7823dd4a74f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2c70c7823dd4a74f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2c70c7823dd4a74f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2c70c7823dd4a74f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2c70c7823dd4a74f)]
    fn reference_2c70c7823dd4a74f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2c70c7823dd4a74f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0bdc7a0628cfa63a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0BDC7A0628CFA63A,
        GROUP_NAME,
        "count_rust_agitdir_n_z_0bdc7a0628cfa63a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0bdc7a0628cfa63a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0bdc7a0628cfa63a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0bdc7a0628cfa63a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0bdc7a0628cfa63a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0bdc7a0628cfa63a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0bdc7a0628cfa63a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0bdc7a0628cfa63a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0bdc7a0628cfa63a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0bdc7a0628cfa63a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0bdc7a0628cfa63a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0bdc7a0628cfa63a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0bdc7a0628cfa63a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0bdc7a0628cfa63a)]
    fn rust_0bdc7a0628cfa63a(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0bdc7a0628cfa63a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0bdc7a0628cfa63a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0BDC7A0628CFA63A,
        GROUP_NAME,
        "count_rust_agitdir_n_z_0bdc7a0628cfa63a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0bdc7a0628cfa63a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0bdc7a0628cfa63a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0bdc7a0628cfa63a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0bdc7a0628cfa63a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0bdc7a0628cfa63a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0bdc7a0628cfa63a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0bdc7a0628cfa63a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0bdc7a0628cfa63a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0bdc7a0628cfa63a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0bdc7a0628cfa63a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0bdc7a0628cfa63a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0bdc7a0628cfa63a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0bdc7a0628cfa63a)]
    fn reference_0bdc7a0628cfa63a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0bdc7a0628cfa63a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_87746ce207914bbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_87746CE207914BBF,
        GROUP_NAME,
        "count_pcre_a_video_id_d_87746ce207914bbf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_87746ce207914bbf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_87746ce207914bbf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_87746ce207914bbf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_87746ce207914bbf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_87746ce207914bbf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_87746ce207914bbf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_87746ce207914bbf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_87746ce207914bbf)]
    #[bench::space_run(args = (8usize), setup = setup_native_87746ce207914bbf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_87746ce207914bbf)]
    #[bench::alternating(args = (10usize), setup = setup_native_87746ce207914bbf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_87746ce207914bbf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_87746ce207914bbf)]
    fn native_87746ce207914bbf(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_87746ce207914bbf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_87746ce207914bbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_87746CE207914BBF,
        GROUP_NAME,
        "count_rust_a_video_id_d_87746ce207914bbf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_87746ce207914bbf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_87746ce207914bbf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_87746ce207914bbf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_87746ce207914bbf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_87746ce207914bbf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_87746ce207914bbf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_87746ce207914bbf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_87746ce207914bbf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_87746ce207914bbf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_87746ce207914bbf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_87746ce207914bbf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_87746ce207914bbf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_87746ce207914bbf)]
    fn rust_87746ce207914bbf(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_87746ce207914bbf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_87746ce207914bbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_87746CE207914BBF,
        GROUP_NAME,
        "count_rust_a_video_id_d_87746ce207914bbf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_87746ce207914bbf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_87746ce207914bbf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_87746ce207914bbf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_87746ce207914bbf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_87746ce207914bbf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_87746ce207914bbf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_87746ce207914bbf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_87746ce207914bbf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_87746ce207914bbf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_87746ce207914bbf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_87746ce207914bbf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_87746ce207914bbf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_87746ce207914bbf)]
    fn reference_87746ce207914bbf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_87746ce207914bbf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fbfb0b0a90ec4767(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FBFB0B0A90EC4767,
        GROUP_NAME,
        "count_pcre_http_d_0_9_fbfb0b0a90ec4767"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fbfb0b0a90ec4767)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fbfb0b0a90ec4767)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fbfb0b0a90ec4767)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fbfb0b0a90ec4767)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fbfb0b0a90ec4767)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fbfb0b0a90ec4767)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fbfb0b0a90ec4767)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fbfb0b0a90ec4767)]
    #[bench::space_run(args = (8usize), setup = setup_native_fbfb0b0a90ec4767)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fbfb0b0a90ec4767)]
    #[bench::alternating(args = (10usize), setup = setup_native_fbfb0b0a90ec4767)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fbfb0b0a90ec4767)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fbfb0b0a90ec4767)]
    fn native_fbfb0b0a90ec4767(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fbfb0b0a90ec4767"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fbfb0b0a90ec4767(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FBFB0B0A90EC4767,
        GROUP_NAME,
        "count_rust_http_d_0_9_fbfb0b0a90ec4767"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fbfb0b0a90ec4767)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fbfb0b0a90ec4767)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fbfb0b0a90ec4767)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fbfb0b0a90ec4767)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fbfb0b0a90ec4767)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fbfb0b0a90ec4767)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fbfb0b0a90ec4767)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fbfb0b0a90ec4767)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fbfb0b0a90ec4767)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fbfb0b0a90ec4767)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fbfb0b0a90ec4767)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fbfb0b0a90ec4767)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fbfb0b0a90ec4767)]
    fn rust_fbfb0b0a90ec4767(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fbfb0b0a90ec4767"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fbfb0b0a90ec4767(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FBFB0B0A90EC4767,
        GROUP_NAME,
        "count_rust_http_d_0_9_fbfb0b0a90ec4767"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fbfb0b0a90ec4767)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fbfb0b0a90ec4767)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fbfb0b0a90ec4767)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fbfb0b0a90ec4767)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fbfb0b0a90ec4767)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fbfb0b0a90ec4767)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fbfb0b0a90ec4767)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fbfb0b0a90ec4767)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fbfb0b0a90ec4767)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fbfb0b0a90ec4767)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fbfb0b0a90ec4767)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fbfb0b0a90ec4767)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fbfb0b0a90ec4767)]
    fn reference_fbfb0b0a90ec4767(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fbfb0b0a90ec4767"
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
                criterion::BenchmarkId::new(NATIVE_34448BC163C58756.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_34448bc163c58756(regime);
                    bencher.iter(|| native_34448bc163c58756(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_34448BC163C58756.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_34448bc163c58756(regime);
                    bencher.iter(|| rust_34448bc163c58756(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34448BC163C58756.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34448bc163c58756(regime);
                    bencher.iter(|| reference_34448bc163c58756(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3ECE00D803E1D5D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3ece00d803e1d5d5(regime);
                    bencher.iter(|| native_3ece00d803e1d5d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3ECE00D803E1D5D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3ece00d803e1d5d5(regime);
                    bencher.iter(|| rust_3ece00d803e1d5d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3ECE00D803E1D5D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3ece00d803e1d5d5(regime);
                    bencher.iter(|| reference_3ece00d803e1d5d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3FBE5CDDDD0F24E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3fbe5cdddd0f24e6(regime);
                    bencher.iter(|| native_3fbe5cdddd0f24e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3FBE5CDDDD0F24E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3fbe5cdddd0f24e6(regime);
                    bencher.iter(|| rust_3fbe5cdddd0f24e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3FBE5CDDDD0F24E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3fbe5cdddd0f24e6(regime);
                    bencher.iter(|| reference_3fbe5cdddd0f24e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6B8E08F782262E37.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6b8e08f782262e37(regime);
                    bencher.iter(|| native_6b8e08f782262e37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6B8E08F782262E37.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6b8e08f782262e37(regime);
                    bencher.iter(|| rust_6b8e08f782262e37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6B8E08F782262E37.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6b8e08f782262e37(regime);
                    bencher.iter(|| reference_6b8e08f782262e37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_747BC0E036C49738.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_747bc0e036c49738(regime);
                    bencher.iter(|| native_747bc0e036c49738(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_747BC0E036C49738.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_747bc0e036c49738(regime);
                    bencher.iter(|| rust_747bc0e036c49738(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_747BC0E036C49738.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_747bc0e036c49738(regime);
                    bencher.iter(|| reference_747bc0e036c49738(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_85F4E7505B0CA85D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_85f4e7505b0ca85d(regime);
                    bencher.iter(|| native_85f4e7505b0ca85d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_85F4E7505B0CA85D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_85f4e7505b0ca85d(regime);
                    bencher.iter(|| rust_85f4e7505b0ca85d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_85F4E7505B0CA85D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_85f4e7505b0ca85d(regime);
                    bencher.iter(|| reference_85f4e7505b0ca85d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8F6B220C9AD4676D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8f6b220c9ad4676d(regime);
                    bencher.iter(|| native_8f6b220c9ad4676d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8F6B220C9AD4676D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8f6b220c9ad4676d(regime);
                    bencher.iter(|| rust_8f6b220c9ad4676d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8F6B220C9AD4676D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8f6b220c9ad4676d(regime);
                    bencher.iter(|| reference_8f6b220c9ad4676d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_92EEFB3A66FE227E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_92eefb3a66fe227e(regime);
                    bencher.iter(|| native_92eefb3a66fe227e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_92EEFB3A66FE227E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_92eefb3a66fe227e(regime);
                    bencher.iter(|| rust_92eefb3a66fe227e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_92EEFB3A66FE227E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_92eefb3a66fe227e(regime);
                    bencher.iter(|| reference_92eefb3a66fe227e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A2D67DB46E86AF84.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a2d67db46e86af84(regime);
                    bencher.iter(|| native_a2d67db46e86af84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2D67DB46E86AF84.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2d67db46e86af84(regime);
                    bencher.iter(|| rust_a2d67db46e86af84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2D67DB46E86AF84.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2d67db46e86af84(regime);
                    bencher.iter(|| reference_a2d67db46e86af84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AB96CEF3B65A850E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ab96cef3b65a850e(regime);
                    bencher.iter(|| native_ab96cef3b65a850e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AB96CEF3B65A850E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ab96cef3b65a850e(regime);
                    bencher.iter(|| rust_ab96cef3b65a850e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AB96CEF3B65A850E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ab96cef3b65a850e(regime);
                    bencher.iter(|| reference_ab96cef3b65a850e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B1DB2B2353B902B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b1db2b2353b902b0(regime);
                    bencher.iter(|| rust_b1db2b2353b902b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1DB2B2353B902B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1db2b2353b902b0(regime);
                    bencher.iter(|| reference_b1db2b2353b902b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B5E5FD70707B264A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b5e5fd70707b264a(regime);
                    bencher.iter(|| native_b5e5fd70707b264a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B5E5FD70707B264A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b5e5fd70707b264a(regime);
                    bencher.iter(|| rust_b5e5fd70707b264a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B5E5FD70707B264A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b5e5fd70707b264a(regime);
                    bencher.iter(|| reference_b5e5fd70707b264a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BC9980E83C45B8A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bc9980e83c45b8a9(regime);
                    bencher.iter(|| rust_bc9980e83c45b8a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BC9980E83C45B8A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bc9980e83c45b8a9(regime);
                    bencher.iter(|| reference_bc9980e83c45b8a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BE5E8FA4106EDEEC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_be5e8fa4106edeec(regime);
                    bencher.iter(|| native_be5e8fa4106edeec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE5E8FA4106EDEEC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be5e8fa4106edeec(regime);
                    bencher.iter(|| rust_be5e8fa4106edeec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE5E8FA4106EDEEC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be5e8fa4106edeec(regime);
                    bencher.iter(|| reference_be5e8fa4106edeec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C8E481DCCE43C342.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c8e481dcce43c342(regime);
                    bencher.iter(|| native_c8e481dcce43c342(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C8E481DCCE43C342.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c8e481dcce43c342(regime);
                    bencher.iter(|| rust_c8e481dcce43c342(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C8E481DCCE43C342.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c8e481dcce43c342(regime);
                    bencher.iter(|| reference_c8e481dcce43c342(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CDD639738927D5E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cdd639738927d5e7(regime);
                    bencher.iter(|| native_cdd639738927d5e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CDD639738927D5E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cdd639738927d5e7(regime);
                    bencher.iter(|| rust_cdd639738927d5e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CDD639738927D5E7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cdd639738927d5e7(regime);
                    bencher.iter(|| reference_cdd639738927d5e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DA4A30D7A25AB03B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_da4a30d7a25ab03b(regime);
                    bencher.iter(|| native_da4a30d7a25ab03b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DA4A30D7A25AB03B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_da4a30d7a25ab03b(regime);
                    bencher.iter(|| rust_da4a30d7a25ab03b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DA4A30D7A25AB03B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_da4a30d7a25ab03b(regime);
                    bencher.iter(|| reference_da4a30d7a25ab03b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DA99209D17E57375.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_da99209d17e57375(regime);
                    bencher.iter(|| native_da99209d17e57375(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DA99209D17E57375.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_da99209d17e57375(regime);
                    bencher.iter(|| rust_da99209d17e57375(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DA99209D17E57375.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_da99209d17e57375(regime);
                    bencher.iter(|| reference_da99209d17e57375(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E758BBEB37F8CDE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e758bbeb37f8cde9(regime);
                    bencher.iter(|| rust_e758bbeb37f8cde9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E758BBEB37F8CDE9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e758bbeb37f8cde9(regime);
                    bencher.iter(|| reference_e758bbeb37f8cde9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EC5763D73FE2DC48.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ec5763d73fe2dc48(regime);
                    bencher.iter(|| native_ec5763d73fe2dc48(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC5763D73FE2DC48.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec5763d73fe2dc48(regime);
                    bencher.iter(|| rust_ec5763d73fe2dc48(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC5763D73FE2DC48.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec5763d73fe2dc48(regime);
                    bencher.iter(|| reference_ec5763d73fe2dc48(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F0C3829C7C716330.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f0c3829c7c716330(regime);
                    bencher.iter(|| native_f0c3829c7c716330(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F0C3829C7C716330.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f0c3829c7c716330(regime);
                    bencher.iter(|| rust_f0c3829c7c716330(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F0C3829C7C716330.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f0c3829c7c716330(regime);
                    bencher.iter(|| reference_f0c3829c7c716330(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F6E1BA0622703D38.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f6e1ba0622703d38(regime);
                    bencher.iter(|| native_f6e1ba0622703d38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F6E1BA0622703D38.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f6e1ba0622703d38(regime);
                    bencher.iter(|| rust_f6e1ba0622703d38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F6E1BA0622703D38.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f6e1ba0622703d38(regime);
                    bencher.iter(|| reference_f6e1ba0622703d38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F98DEC53AE6A890A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f98dec53ae6a890a(regime);
                    bencher.iter(|| native_f98dec53ae6a890a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F98DEC53AE6A890A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f98dec53ae6a890a(regime);
                    bencher.iter(|| rust_f98dec53ae6a890a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F98DEC53AE6A890A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f98dec53ae6a890a(regime);
                    bencher.iter(|| reference_f98dec53ae6a890a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FB0D8E1E6A042665.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fb0d8e1e6a042665(regime);
                    bencher.iter(|| native_fb0d8e1e6a042665(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FB0D8E1E6A042665.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fb0d8e1e6a042665(regime);
                    bencher.iter(|| rust_fb0d8e1e6a042665(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FB0D8E1E6A042665.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fb0d8e1e6a042665(regime);
                    bencher.iter(|| reference_fb0d8e1e6a042665(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FC2DDDB9574FD6A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fc2dddb9574fd6a9(regime);
                    bencher.iter(|| rust_fc2dddb9574fd6a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC2DDDB9574FD6A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc2dddb9574fd6a9(regime);
                    bencher.iter(|| reference_fc2dddb9574fd6a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DACD0E26C1B74ED0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dacd0e26c1b74ed0(regime);
                    bencher.iter(|| native_dacd0e26c1b74ed0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DACD0E26C1B74ED0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dacd0e26c1b74ed0(regime);
                    bencher.iter(|| rust_dacd0e26c1b74ed0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DACD0E26C1B74ED0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dacd0e26c1b74ed0(regime);
                    bencher.iter(|| reference_dacd0e26c1b74ed0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5E1E23DD5638FC00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5e1e23dd5638fc00(regime);
                    bencher.iter(|| native_5e1e23dd5638fc00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E1E23DD5638FC00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e1e23dd5638fc00(regime);
                    bencher.iter(|| rust_5e1e23dd5638fc00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E1E23DD5638FC00.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e1e23dd5638fc00(regime);
                    bencher.iter(|| reference_5e1e23dd5638fc00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DEE3C7C2C9EB8B33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dee3c7c2c9eb8b33(regime);
                    bencher.iter(|| rust_dee3c7c2c9eb8b33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DEE3C7C2C9EB8B33.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dee3c7c2c9eb8b33(regime);
                    bencher.iter(|| reference_dee3c7c2c9eb8b33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2C70C7823DD4A74F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2c70c7823dd4a74f(regime);
                    bencher.iter(|| native_2c70c7823dd4a74f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2C70C7823DD4A74F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2c70c7823dd4a74f(regime);
                    bencher.iter(|| rust_2c70c7823dd4a74f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2C70C7823DD4A74F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2c70c7823dd4a74f(regime);
                    bencher.iter(|| reference_2c70c7823dd4a74f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0BDC7A0628CFA63A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0bdc7a0628cfa63a(regime);
                    bencher.iter(|| rust_0bdc7a0628cfa63a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0BDC7A0628CFA63A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0bdc7a0628cfa63a(regime);
                    bencher.iter(|| reference_0bdc7a0628cfa63a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_87746CE207914BBF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_87746ce207914bbf(regime);
                    bencher.iter(|| native_87746ce207914bbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_87746CE207914BBF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_87746ce207914bbf(regime);
                    bencher.iter(|| rust_87746ce207914bbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_87746CE207914BBF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_87746ce207914bbf(regime);
                    bencher.iter(|| reference_87746ce207914bbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FBFB0B0A90EC4767.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fbfb0b0a90ec4767(regime);
                    bencher.iter(|| native_fbfb0b0a90ec4767(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FBFB0B0A90EC4767.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fbfb0b0a90ec4767(regime);
                    bencher.iter(|| rust_fbfb0b0a90ec4767(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FBFB0B0A90EC4767.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fbfb0b0a90ec4767(regime);
                    bencher.iter(|| reference_fbfb0b0a90ec4767(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_34448BC163C58756 , RUST_34448BC163C58756 , REFERENCE_34448BC163C58756 , NATIVE_3ECE00D803E1D5D5 , RUST_3ECE00D803E1D5D5 , REFERENCE_3ECE00D803E1D5D5 , NATIVE_3FBE5CDDDD0F24E6 , RUST_3FBE5CDDDD0F24E6 , REFERENCE_3FBE5CDDDD0F24E6 , NATIVE_6B8E08F782262E37 , RUST_6B8E08F782262E37 , REFERENCE_6B8E08F782262E37 , NATIVE_747BC0E036C49738 , RUST_747BC0E036C49738 , REFERENCE_747BC0E036C49738 , NATIVE_85F4E7505B0CA85D , RUST_85F4E7505B0CA85D , REFERENCE_85F4E7505B0CA85D , NATIVE_8F6B220C9AD4676D , RUST_8F6B220C9AD4676D , REFERENCE_8F6B220C9AD4676D , NATIVE_92EEFB3A66FE227E , RUST_92EEFB3A66FE227E , REFERENCE_92EEFB3A66FE227E , NATIVE_A2D67DB46E86AF84 , RUST_A2D67DB46E86AF84 , REFERENCE_A2D67DB46E86AF84 , NATIVE_AB96CEF3B65A850E , RUST_AB96CEF3B65A850E , REFERENCE_AB96CEF3B65A850E , RUST_B1DB2B2353B902B0 , REFERENCE_B1DB2B2353B902B0 , NATIVE_B5E5FD70707B264A , RUST_B5E5FD70707B264A , REFERENCE_B5E5FD70707B264A , RUST_BC9980E83C45B8A9 , REFERENCE_BC9980E83C45B8A9 , NATIVE_BE5E8FA4106EDEEC , RUST_BE5E8FA4106EDEEC , REFERENCE_BE5E8FA4106EDEEC , NATIVE_C8E481DCCE43C342 , RUST_C8E481DCCE43C342 , REFERENCE_C8E481DCCE43C342 , NATIVE_CDD639738927D5E7 , RUST_CDD639738927D5E7 , REFERENCE_CDD639738927D5E7 , NATIVE_DA4A30D7A25AB03B , RUST_DA4A30D7A25AB03B , REFERENCE_DA4A30D7A25AB03B , NATIVE_DA99209D17E57375 , RUST_DA99209D17E57375 , REFERENCE_DA99209D17E57375 , RUST_E758BBEB37F8CDE9 , REFERENCE_E758BBEB37F8CDE9 , NATIVE_EC5763D73FE2DC48 , RUST_EC5763D73FE2DC48 , REFERENCE_EC5763D73FE2DC48 , NATIVE_F0C3829C7C716330 , RUST_F0C3829C7C716330 , REFERENCE_F0C3829C7C716330 , NATIVE_F6E1BA0622703D38 , RUST_F6E1BA0622703D38 , REFERENCE_F6E1BA0622703D38 , NATIVE_F98DEC53AE6A890A , RUST_F98DEC53AE6A890A , REFERENCE_F98DEC53AE6A890A , NATIVE_FB0D8E1E6A042665 , RUST_FB0D8E1E6A042665 , REFERENCE_FB0D8E1E6A042665 , RUST_FC2DDDB9574FD6A9 , REFERENCE_FC2DDDB9574FD6A9 , NATIVE_DACD0E26C1B74ED0 , RUST_DACD0E26C1B74ED0 , REFERENCE_DACD0E26C1B74ED0 , NATIVE_5E1E23DD5638FC00 , RUST_5E1E23DD5638FC00 , REFERENCE_5E1E23DD5638FC00 , RUST_DEE3C7C2C9EB8B33 , REFERENCE_DEE3C7C2C9EB8B33 , NATIVE_2C70C7823DD4A74F , RUST_2C70C7823DD4A74F , REFERENCE_2C70C7823DD4A74F , RUST_0BDC7A0628CFA63A , REFERENCE_0BDC7A0628CFA63A , NATIVE_87746CE207914BBF , RUST_87746CE207914BBF , REFERENCE_87746CE207914BBF , NATIVE_FBFB0B0A90EC4767 , RUST_FBFB0B0A90EC4767 , REFERENCE_FBFB0B0A90EC4767] , } , } ,);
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
