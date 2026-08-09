//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_ascii_anchored_009";
regexity::regex!(Native0, "^https?://web\\.archive\\.org", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^https?://web\\.archive\\.org", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^https?://prdownloads\\.", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^https?://prdownloads\\.", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\Ahttps?://github\\.com/", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\Ahttps?://github\\.com/", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^-f(?:no-)?check-new", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^-f(?:no-)?check-new", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\A \\x0D?\\x0A \\z", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\A \\x0D?\\x0A \\z", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^https?:\\/\\/[a-zA-Z0-9.\\/_-]+$", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^https?:\\/\\/[a-zA-Z0-9.\\/_-]+$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^https?://[a-z0-9/._+-]+$", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^https?://[a-z0-9/._+-]+$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "\\Ahttps?://[a-zA-Z0-9.-]+\\.run\\.app/?\\z",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "\\Ahttps?://[a-zA-Z0-9.-]+\\.run\\.app/?\\z",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^https?://(?:www\\.)?twitch\\.tv/videos/([0-9]+)",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "^https?://(?:www\\.)?twitch\\.tv/videos/([0-9]+)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^https?://downloads?\\.sf\\.net", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^https?://downloads?\\.sf\\.net", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^image\\/p?jpe?g$", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^image\\/p?jpe?g$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\b(x*(ix)?v*(iv)?i*)\\b", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\b(x*(ix)?v*(iv)?i*)\\b", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\b(8#[0-9\\_]+)\\b", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\b(8#[0-9\\_]+)\\b", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\b(2#[0-9\\_]+)\\b", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\b(2#[0-9\\_]+)\\b", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\b(16#[0-9A-Fa-f\\_]+)\\b", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\b(16#[0-9A-Fa-f\\_]+)\\b", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\b[01xXzZ]+\\b", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\b[01xXzZ]+\\b", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "\\b[0-9]+'[bBoOdDhH][a-fA-F0-9_xXzZ]+\\b",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "\\b[0-9]+'[bBoOdDhH][a-fA-F0-9_xXzZ]+\\b",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\bDell ([A-Za-z0-9]+)", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\bDell ([A-Za-z0-9]+)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\bdocs/([a-z_/-]+)\\.pod\\b", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\bdocs/([a-z_/-]+)\\.pod\\b", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\bBIRD[ \\-\\.]([A-Za-z0-9]+)", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\bBIRD[ \\-\\.]([A-Za-z0-9]+)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\b'[a-z_][a-zA-Z0-9_']*\\b", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\b'[a-z_][a-zA-Z0-9_']*\\b", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\b(?:K)[0-9]+\\b", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\b(?:K)[0-9]+\\b", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\b(?:H)[0-9ABCDEF]+\\b", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\b(?:H)[0-9ABCDEF]+\\b", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\B@[a-z0-9_-]+", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\B@[a-z0-9_-]+", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "(\\/\\*\\*)+\\/?$", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "(\\/\\*\\*)+\\/?$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "([0-9A-F]\\x00){16,32}$", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "([0-9A-F]\\x00){16,32}$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "[0-9a-f]{40}$", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "[0-9a-f]{40}$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "[0-9a-f]{32}$", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "[0-9a-f]{32}$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "[0-9a-f]{64}$", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "[0-9a-f]{64}$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "_?controller\\z", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "_?controller\\z", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\[(-?[0-9]+)\\]$", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\[(-?[0-9]+)\\]$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, " % ( [A-Z0-9._~-]* ) \\z ", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, " % ( [A-Z0-9._~-]* ) \\z ", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 12653usize,
        id: "a99a7b757223d8c9",
        pattern: "^https?://web\\.archive\\.org",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/formula_auditor.rb",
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
        index: 12652usize,
        id: "bf6f4a671e2b9b1a",
        pattern: "^https?://prdownloads\\.",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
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
        index: 7247usize,
        id: "dbf6c79148a3d577",
        pattern: "\\Ahttps?://github\\.com/",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/app/models/remote_theme.rb",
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
        index: 10364usize,
        id: "e0f7af3ea065bc2e",
        pattern: "^-f(?:no-)?check-new",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/shims/super/cc",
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
        index: 6961usize,
        id: "49f026d016a03142",
        pattern: "\\A \\x0D?\\x0A \\z",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/HTTP/Tiny.pm",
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
        index: 12665usize,
        id: "905738f12ff2fcc3",
        pattern: "^https?:\\/\\/[a-zA-Z0-9.\\/_-]+$",
        engine: "POSIX ERE (awk)",
        url: "https://github.com/nvm-sh/nvm/blob/6798d1dbc99e879f36a7d2eb2231104dc7e78e77/nvm.sh",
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
        index: 12643usize,
        id: "e5f77815b80dd466",
        pattern: "^https?://[a-z0-9/._+-]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_utils.php",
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
        index: 7246usize,
        id: "483005481947840c",
        pattern: "\\Ahttps?://[a-zA-Z0-9.-]+\\.run\\.app/?\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/cloud_run_tag.rb",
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
        index: 12636usize,
        id: "6d12cf87f613788e",
        pattern: "^https?://(?:www\\.)?twitch\\.tv/videos/([0-9]+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/onebox/engine/twitch_video_onebox.rb",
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
        index: 12646usize,
        id: "45e92362218c3b4d",
        pattern: "^https?://downloads?\\.sf\\.net",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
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
        index: 12674usize,
        id: "b876bb14fb25309b",
        pattern: "^image\\/p?jpe?g$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_mime.php",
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
        index: 7751usize,
        id: "b6849af738b76851",
        pattern: "\\b(x*(ix)?v*(iv)?i*)\\b",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/perl/FromCPAN/Mail/Address.pm",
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
        index: 7579usize,
        id: "698eae97252444f9",
        pattern: "\\b(8#[0-9\\_]+)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/Serhioromano/vscode-st/blob/4178d989f74a9986359db0f65b3b0e1f6721d4d7/syntaxes/st.tmLanguage.json",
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
        index: 7574usize,
        id: "dc95d172b81dfa9b",
        pattern: "\\b(2#[0-9\\_]+)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/Serhioromano/vscode-st/blob/4178d989f74a9986359db0f65b3b0e1f6721d4d7/syntaxes/st.tmLanguage.json",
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
        index: 7573usize,
        id: "df101aa3b2b105f8",
        pattern: "\\b(16#[0-9A-Fa-f\\_]+)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/Serhioromano/vscode-st/blob/4178d989f74a9986359db0f65b3b0e1f6721d4d7/syntaxes/st.tmLanguage.json",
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
        index: 7824usize,
        id: "e56d972e68b6daa5",
        pattern: "\\b[01xXzZ]+\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/Digital-EDA/Digital-IDE/blob/a2ac69c5c589929ca92d5b50a6f3c44535a394bb/syntaxes/vvp.tmLanguage.json",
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
        index: 7819usize,
        id: "ee06a8059f35c97b",
        pattern: "\\b[0-9]+'[bBoOdDhH][a-fA-F0-9_xXzZ]+\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/Digital-EDA/Digital-IDE/blob/a2ac69c5c589929ca92d5b50a6f3c44535a394bb/syntaxes/vvp.tmLanguage.json",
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
        index: 7769usize,
        id: "e0cc5a125ce94cb0",
        pattern: "\\bDell ([A-Za-z0-9]+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 7891usize,
        id: "1c023719ff3547cb",
        pattern: "\\bdocs/([a-z_/-]+)\\.pod\\b",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/devel/tools/rt-static-docs",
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
        index: 7761usize,
        id: "764ad3fac82417c9",
        pattern: "\\bBIRD[ \\-\\.]([A-Za-z0-9]+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 7565usize,
        id: "0df10c773ce11b61",
        pattern: "\\b'[a-z_][a-zA-Z0-9_']*\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/INRIA/zelus/blob/5f6e4903103e136f52cdcefc13a9bdcff0f53abd/tools/zelus.tmLanguage.json",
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
        index: 7594usize,
        id: "c75bc4aee4d8013b",
        pattern: "\\b(?:K)[0-9]+\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/Serhioromano/vscode-st/blob/4178d989f74a9986359db0f65b3b0e1f6721d4d7/syntaxes/st.tmLanguage.json",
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
        index: 7592usize,
        id: "f2e1745f77a011d7",
        pattern: "\\b(?:H)[0-9ABCDEF]+\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/Serhioromano/vscode-st/blob/4178d989f74a9986359db0f65b3b0e1f6721d4d7/syntaxes/st.tmLanguage.json",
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
        index: 7275usize,
        id: "494178677c9a98c0",
        pattern: "\\B@[a-z0-9_-]+",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/services/html/parser.rb",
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
        index: 2636usize,
        id: "197ced32abdacb18",
        pattern: "(\\/\\*\\*)+\\/?$",
        engine: "PHP PCRE2",
        url: "https://github.com/vimeo/psalm/blob/7385c402699026d000ccce5f96415257c0ccc0d0/src/Psalm/Config/FileFilter.php",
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
        index: 2320usize,
        id: "fb4400ae6e053bc2",
        pattern: "([0-9A-F]\\x00){16,32}$",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/carbanak_pegasus/carbanak_pegasus.rules",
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
        index: 5513usize,
        id: "440df817136ce74d",
        pattern: "[0-9a-f]{40}$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Tools/ComplexTypeTool.php",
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
        index: 5512usize,
        id: "a124be0e2ad16250",
        pattern: "[0-9a-f]{32}$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Tools/ComplexTypeTool.php",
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
        index: 5514usize,
        id: "bbf3c428708f3c2b",
        pattern: "[0-9a-f]{64}$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Tools/ComplexTypeTool.php",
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
        index: 12988usize,
        id: "c2b944c6b746ab69",
        pattern: "_?controller\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/actionpack/lib/action_dispatch/routing/inspector.rb",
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
        index: 7319usize,
        id: "bf4f901495de6011",
        pattern: "\\[(-?[0-9]+)\\]$",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Database/Query/Grammars/PostgresGrammar.php",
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
        index: 90usize,
        id: "dfb93b5a3951b6e1",
        pattern: " % ( [A-Z0-9._~-]* ) \\z ",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/lib/Mail/SpamAssassin/NetSet.pm",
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
    fn setup_rust_a99a7b757223d8c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A99A7B757223D8C9,
        GROUP_NAME,
        "count_rust_https_web_archive_org_a99a7b757223d8c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a99a7b757223d8c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a99a7b757223d8c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a99a7b757223d8c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a99a7b757223d8c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a99a7b757223d8c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a99a7b757223d8c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a99a7b757223d8c9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a99a7b757223d8c9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a99a7b757223d8c9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a99a7b757223d8c9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a99a7b757223d8c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a99a7b757223d8c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a99a7b757223d8c9)]
    fn rust_a99a7b757223d8c9(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a99a7b757223d8c9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a99a7b757223d8c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A99A7B757223D8C9,
        GROUP_NAME,
        "count_rust_https_web_archive_org_a99a7b757223d8c9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a99a7b757223d8c9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a99a7b757223d8c9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a99a7b757223d8c9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a99a7b757223d8c9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a99a7b757223d8c9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a99a7b757223d8c9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a99a7b757223d8c9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a99a7b757223d8c9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a99a7b757223d8c9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a99a7b757223d8c9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a99a7b757223d8c9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a99a7b757223d8c9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a99a7b757223d8c9)]
    fn reference_a99a7b757223d8c9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a99a7b757223d8c9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bf6f4a671e2b9b1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BF6F4A671E2B9B1A,
        GROUP_NAME,
        "count_rust_https_prdownloads_bf6f4a671e2b9b1a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bf6f4a671e2b9b1a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bf6f4a671e2b9b1a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bf6f4a671e2b9b1a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bf6f4a671e2b9b1a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bf6f4a671e2b9b1a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bf6f4a671e2b9b1a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bf6f4a671e2b9b1a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bf6f4a671e2b9b1a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bf6f4a671e2b9b1a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bf6f4a671e2b9b1a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bf6f4a671e2b9b1a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bf6f4a671e2b9b1a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bf6f4a671e2b9b1a)]
    fn rust_bf6f4a671e2b9b1a(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bf6f4a671e2b9b1a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bf6f4a671e2b9b1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BF6F4A671E2B9B1A,
        GROUP_NAME,
        "count_rust_https_prdownloads_bf6f4a671e2b9b1a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bf6f4a671e2b9b1a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bf6f4a671e2b9b1a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bf6f4a671e2b9b1a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bf6f4a671e2b9b1a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bf6f4a671e2b9b1a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bf6f4a671e2b9b1a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bf6f4a671e2b9b1a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bf6f4a671e2b9b1a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bf6f4a671e2b9b1a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bf6f4a671e2b9b1a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bf6f4a671e2b9b1a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bf6f4a671e2b9b1a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bf6f4a671e2b9b1a)]
    fn reference_bf6f4a671e2b9b1a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bf6f4a671e2b9b1a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dbf6c79148a3d577(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DBF6C79148A3D577,
        GROUP_NAME,
        "count_rust_ahttps_github_com_dbf6c79148a3d577"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dbf6c79148a3d577)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dbf6c79148a3d577)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dbf6c79148a3d577)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dbf6c79148a3d577)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dbf6c79148a3d577)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dbf6c79148a3d577)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dbf6c79148a3d577)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dbf6c79148a3d577)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dbf6c79148a3d577)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dbf6c79148a3d577)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dbf6c79148a3d577)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dbf6c79148a3d577)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dbf6c79148a3d577)]
    fn rust_dbf6c79148a3d577(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dbf6c79148a3d577"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dbf6c79148a3d577(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DBF6C79148A3D577,
        GROUP_NAME,
        "count_rust_ahttps_github_com_dbf6c79148a3d577"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dbf6c79148a3d577)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dbf6c79148a3d577)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dbf6c79148a3d577)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dbf6c79148a3d577)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dbf6c79148a3d577)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dbf6c79148a3d577)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dbf6c79148a3d577)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dbf6c79148a3d577)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dbf6c79148a3d577)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dbf6c79148a3d577)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dbf6c79148a3d577)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dbf6c79148a3d577)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dbf6c79148a3d577)]
    fn reference_dbf6c79148a3d577(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dbf6c79148a3d577"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e0f7af3ea065bc2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E0F7AF3EA065BC2E,
        GROUP_NAME,
        "count_rust_f_no_check_new_e0f7af3ea065bc2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e0f7af3ea065bc2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e0f7af3ea065bc2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e0f7af3ea065bc2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e0f7af3ea065bc2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e0f7af3ea065bc2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e0f7af3ea065bc2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e0f7af3ea065bc2e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e0f7af3ea065bc2e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e0f7af3ea065bc2e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e0f7af3ea065bc2e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e0f7af3ea065bc2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e0f7af3ea065bc2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e0f7af3ea065bc2e)]
    fn rust_e0f7af3ea065bc2e(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e0f7af3ea065bc2e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0f7af3ea065bc2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0F7AF3EA065BC2E,
        GROUP_NAME,
        "count_rust_f_no_check_new_e0f7af3ea065bc2e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0f7af3ea065bc2e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0f7af3ea065bc2e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0f7af3ea065bc2e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0f7af3ea065bc2e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0f7af3ea065bc2e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0f7af3ea065bc2e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0f7af3ea065bc2e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0f7af3ea065bc2e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0f7af3ea065bc2e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0f7af3ea065bc2e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0f7af3ea065bc2e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0f7af3ea065bc2e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0f7af3ea065bc2e)]
    fn reference_e0f7af3ea065bc2e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0f7af3ea065bc2e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_49f026d016a03142(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_49F026D016A03142,
        GROUP_NAME,
        "count_rust_a_x0d_x0a_z_49f026d016a03142"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_49f026d016a03142)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_49f026d016a03142)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_49f026d016a03142)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_49f026d016a03142)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_49f026d016a03142)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_49f026d016a03142)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_49f026d016a03142)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_49f026d016a03142)]
    #[bench::space_run(args = (8usize), setup = setup_rust_49f026d016a03142)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_49f026d016a03142)]
    #[bench::alternating(args = (10usize), setup = setup_rust_49f026d016a03142)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_49f026d016a03142)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_49f026d016a03142)]
    fn rust_49f026d016a03142(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_49f026d016a03142"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_49f026d016a03142(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_49F026D016A03142,
        GROUP_NAME,
        "count_rust_a_x0d_x0a_z_49f026d016a03142"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_49f026d016a03142)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_49f026d016a03142)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_49f026d016a03142)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_49f026d016a03142)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_49f026d016a03142)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_49f026d016a03142)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_49f026d016a03142)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_49f026d016a03142)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_49f026d016a03142)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_49f026d016a03142)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_49f026d016a03142)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_49f026d016a03142)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_49f026d016a03142)]
    fn reference_49f026d016a03142(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_49f026d016a03142"
        );
        std::hint::black_box(result)
    }
    fn setup_native_905738f12ff2fcc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_905738F12FF2FCC3,
        GROUP_NAME,
        "count_pcre_https_a_za_z0_905738f12ff2fcc3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_905738f12ff2fcc3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_905738f12ff2fcc3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_905738f12ff2fcc3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_905738f12ff2fcc3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_905738f12ff2fcc3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_905738f12ff2fcc3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_905738f12ff2fcc3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_905738f12ff2fcc3)]
    #[bench::space_run(args = (8usize), setup = setup_native_905738f12ff2fcc3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_905738f12ff2fcc3)]
    #[bench::alternating(args = (10usize), setup = setup_native_905738f12ff2fcc3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_905738f12ff2fcc3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_905738f12ff2fcc3)]
    fn native_905738f12ff2fcc3(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_905738f12ff2fcc3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_905738f12ff2fcc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_905738F12FF2FCC3,
        GROUP_NAME,
        "count_rust_https_a_za_z0_905738f12ff2fcc3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_905738f12ff2fcc3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_905738f12ff2fcc3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_905738f12ff2fcc3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_905738f12ff2fcc3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_905738f12ff2fcc3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_905738f12ff2fcc3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_905738f12ff2fcc3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_905738f12ff2fcc3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_905738f12ff2fcc3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_905738f12ff2fcc3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_905738f12ff2fcc3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_905738f12ff2fcc3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_905738f12ff2fcc3)]
    fn rust_905738f12ff2fcc3(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_905738f12ff2fcc3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_905738f12ff2fcc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_905738F12FF2FCC3,
        GROUP_NAME,
        "count_rust_https_a_za_z0_905738f12ff2fcc3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_905738f12ff2fcc3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_905738f12ff2fcc3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_905738f12ff2fcc3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_905738f12ff2fcc3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_905738f12ff2fcc3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_905738f12ff2fcc3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_905738f12ff2fcc3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_905738f12ff2fcc3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_905738f12ff2fcc3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_905738f12ff2fcc3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_905738f12ff2fcc3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_905738f12ff2fcc3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_905738f12ff2fcc3)]
    fn reference_905738f12ff2fcc3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_905738f12ff2fcc3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e5f77815b80dd466(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E5F77815B80DD466,
        GROUP_NAME,
        "count_pcre_https_a_z0_9_e5f77815b80dd466"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e5f77815b80dd466)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e5f77815b80dd466)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e5f77815b80dd466)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e5f77815b80dd466)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e5f77815b80dd466)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e5f77815b80dd466)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e5f77815b80dd466)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e5f77815b80dd466)]
    #[bench::space_run(args = (8usize), setup = setup_native_e5f77815b80dd466)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e5f77815b80dd466)]
    #[bench::alternating(args = (10usize), setup = setup_native_e5f77815b80dd466)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e5f77815b80dd466)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e5f77815b80dd466)]
    fn native_e5f77815b80dd466(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e5f77815b80dd466"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e5f77815b80dd466(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E5F77815B80DD466,
        GROUP_NAME,
        "count_rust_https_a_z0_9_e5f77815b80dd466"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e5f77815b80dd466)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e5f77815b80dd466)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e5f77815b80dd466)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e5f77815b80dd466)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e5f77815b80dd466)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e5f77815b80dd466)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e5f77815b80dd466)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e5f77815b80dd466)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e5f77815b80dd466)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e5f77815b80dd466)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e5f77815b80dd466)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e5f77815b80dd466)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e5f77815b80dd466)]
    fn rust_e5f77815b80dd466(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e5f77815b80dd466"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e5f77815b80dd466(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E5F77815B80DD466,
        GROUP_NAME,
        "count_rust_https_a_z0_9_e5f77815b80dd466"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e5f77815b80dd466)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e5f77815b80dd466)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e5f77815b80dd466)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e5f77815b80dd466)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e5f77815b80dd466)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e5f77815b80dd466)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e5f77815b80dd466)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e5f77815b80dd466)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e5f77815b80dd466)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e5f77815b80dd466)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e5f77815b80dd466)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e5f77815b80dd466)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e5f77815b80dd466)]
    fn reference_e5f77815b80dd466(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e5f77815b80dd466"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_483005481947840c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_483005481947840C,
        GROUP_NAME,
        "count_rust_ahttps_a_za_z0_483005481947840c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_483005481947840c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_483005481947840c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_483005481947840c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_483005481947840c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_483005481947840c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_483005481947840c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_483005481947840c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_483005481947840c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_483005481947840c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_483005481947840c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_483005481947840c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_483005481947840c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_483005481947840c)]
    fn rust_483005481947840c(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_483005481947840c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_483005481947840c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_483005481947840C,
        GROUP_NAME,
        "count_rust_ahttps_a_za_z0_483005481947840c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_483005481947840c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_483005481947840c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_483005481947840c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_483005481947840c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_483005481947840c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_483005481947840c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_483005481947840c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_483005481947840c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_483005481947840c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_483005481947840c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_483005481947840c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_483005481947840c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_483005481947840c)]
    fn reference_483005481947840c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_483005481947840c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6d12cf87f613788e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6D12CF87F613788E,
        GROUP_NAME,
        "count_pcre_https_www_twitch_tv_6d12cf87f613788e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6d12cf87f613788e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6d12cf87f613788e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6d12cf87f613788e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6d12cf87f613788e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6d12cf87f613788e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6d12cf87f613788e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6d12cf87f613788e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6d12cf87f613788e)]
    #[bench::space_run(args = (8usize), setup = setup_native_6d12cf87f613788e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6d12cf87f613788e)]
    #[bench::alternating(args = (10usize), setup = setup_native_6d12cf87f613788e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6d12cf87f613788e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6d12cf87f613788e)]
    fn native_6d12cf87f613788e(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6d12cf87f613788e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6d12cf87f613788e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6D12CF87F613788E,
        GROUP_NAME,
        "count_rust_https_www_twitch_tv_6d12cf87f613788e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6d12cf87f613788e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6d12cf87f613788e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6d12cf87f613788e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6d12cf87f613788e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6d12cf87f613788e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6d12cf87f613788e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6d12cf87f613788e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6d12cf87f613788e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6d12cf87f613788e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6d12cf87f613788e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6d12cf87f613788e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6d12cf87f613788e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6d12cf87f613788e)]
    fn rust_6d12cf87f613788e(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6d12cf87f613788e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6d12cf87f613788e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6D12CF87F613788E,
        GROUP_NAME,
        "count_rust_https_www_twitch_tv_6d12cf87f613788e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6d12cf87f613788e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6d12cf87f613788e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6d12cf87f613788e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6d12cf87f613788e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6d12cf87f613788e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6d12cf87f613788e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6d12cf87f613788e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6d12cf87f613788e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6d12cf87f613788e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6d12cf87f613788e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6d12cf87f613788e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6d12cf87f613788e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6d12cf87f613788e)]
    fn reference_6d12cf87f613788e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6d12cf87f613788e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_45e92362218c3b4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_45E92362218C3B4D,
        GROUP_NAME,
        "count_rust_https_downloads_sf_net_45e92362218c3b4d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_45e92362218c3b4d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_45e92362218c3b4d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_45e92362218c3b4d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_45e92362218c3b4d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_45e92362218c3b4d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_45e92362218c3b4d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_45e92362218c3b4d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_45e92362218c3b4d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_45e92362218c3b4d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_45e92362218c3b4d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_45e92362218c3b4d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_45e92362218c3b4d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_45e92362218c3b4d)]
    fn rust_45e92362218c3b4d(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_45e92362218c3b4d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_45e92362218c3b4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_45E92362218C3B4D,
        GROUP_NAME,
        "count_rust_https_downloads_sf_net_45e92362218c3b4d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_45e92362218c3b4d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_45e92362218c3b4d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_45e92362218c3b4d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_45e92362218c3b4d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_45e92362218c3b4d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_45e92362218c3b4d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_45e92362218c3b4d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_45e92362218c3b4d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_45e92362218c3b4d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_45e92362218c3b4d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_45e92362218c3b4d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_45e92362218c3b4d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_45e92362218c3b4d)]
    fn reference_45e92362218c3b4d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_45e92362218c3b4d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b876bb14fb25309b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B876BB14FB25309B,
        GROUP_NAME,
        "count_pcre_image_p_jpe_g_b876bb14fb25309b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b876bb14fb25309b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b876bb14fb25309b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b876bb14fb25309b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b876bb14fb25309b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b876bb14fb25309b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b876bb14fb25309b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b876bb14fb25309b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b876bb14fb25309b)]
    #[bench::space_run(args = (8usize), setup = setup_native_b876bb14fb25309b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b876bb14fb25309b)]
    #[bench::alternating(args = (10usize), setup = setup_native_b876bb14fb25309b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b876bb14fb25309b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b876bb14fb25309b)]
    fn native_b876bb14fb25309b(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b876bb14fb25309b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b876bb14fb25309b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B876BB14FB25309B,
        GROUP_NAME,
        "count_rust_image_p_jpe_g_b876bb14fb25309b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b876bb14fb25309b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b876bb14fb25309b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b876bb14fb25309b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b876bb14fb25309b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b876bb14fb25309b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b876bb14fb25309b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b876bb14fb25309b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b876bb14fb25309b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b876bb14fb25309b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b876bb14fb25309b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b876bb14fb25309b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b876bb14fb25309b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b876bb14fb25309b)]
    fn rust_b876bb14fb25309b(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b876bb14fb25309b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b876bb14fb25309b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B876BB14FB25309B,
        GROUP_NAME,
        "count_rust_image_p_jpe_g_b876bb14fb25309b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b876bb14fb25309b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b876bb14fb25309b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b876bb14fb25309b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b876bb14fb25309b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b876bb14fb25309b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b876bb14fb25309b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b876bb14fb25309b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b876bb14fb25309b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b876bb14fb25309b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b876bb14fb25309b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b876bb14fb25309b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b876bb14fb25309b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b876bb14fb25309b)]
    fn reference_b876bb14fb25309b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b876bb14fb25309b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b6849af738b76851(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B6849AF738B76851,
        GROUP_NAME,
        "count_rust_b_x_ix_v_b6849af738b76851"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b6849af738b76851)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b6849af738b76851)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b6849af738b76851)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b6849af738b76851)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b6849af738b76851)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b6849af738b76851)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b6849af738b76851)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b6849af738b76851)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b6849af738b76851)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b6849af738b76851)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b6849af738b76851)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b6849af738b76851)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b6849af738b76851)]
    fn rust_b6849af738b76851(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b6849af738b76851"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b6849af738b76851(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B6849AF738B76851,
        GROUP_NAME,
        "count_rust_b_x_ix_v_b6849af738b76851"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b6849af738b76851)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b6849af738b76851)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b6849af738b76851)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b6849af738b76851)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b6849af738b76851)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b6849af738b76851)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b6849af738b76851)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b6849af738b76851)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b6849af738b76851)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b6849af738b76851)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b6849af738b76851)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b6849af738b76851)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b6849af738b76851)]
    fn reference_b6849af738b76851(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b6849af738b76851"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_698eae97252444f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_698EAE97252444F9,
        GROUP_NAME,
        "count_rust_b_8_0_9_698eae97252444f9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_698eae97252444f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_698eae97252444f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_698eae97252444f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_698eae97252444f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_698eae97252444f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_698eae97252444f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_698eae97252444f9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_698eae97252444f9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_698eae97252444f9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_698eae97252444f9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_698eae97252444f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_698eae97252444f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_698eae97252444f9)]
    fn rust_698eae97252444f9(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_698eae97252444f9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_698eae97252444f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_698EAE97252444F9,
        GROUP_NAME,
        "count_rust_b_8_0_9_698eae97252444f9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_698eae97252444f9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_698eae97252444f9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_698eae97252444f9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_698eae97252444f9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_698eae97252444f9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_698eae97252444f9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_698eae97252444f9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_698eae97252444f9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_698eae97252444f9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_698eae97252444f9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_698eae97252444f9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_698eae97252444f9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_698eae97252444f9)]
    fn reference_698eae97252444f9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_698eae97252444f9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dc95d172b81dfa9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DC95D172B81DFA9B,
        GROUP_NAME,
        "count_rust_b_2_0_9_dc95d172b81dfa9b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dc95d172b81dfa9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dc95d172b81dfa9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dc95d172b81dfa9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dc95d172b81dfa9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dc95d172b81dfa9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dc95d172b81dfa9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dc95d172b81dfa9b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dc95d172b81dfa9b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dc95d172b81dfa9b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dc95d172b81dfa9b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dc95d172b81dfa9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dc95d172b81dfa9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dc95d172b81dfa9b)]
    fn rust_dc95d172b81dfa9b(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dc95d172b81dfa9b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dc95d172b81dfa9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DC95D172B81DFA9B,
        GROUP_NAME,
        "count_rust_b_2_0_9_dc95d172b81dfa9b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dc95d172b81dfa9b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dc95d172b81dfa9b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dc95d172b81dfa9b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dc95d172b81dfa9b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dc95d172b81dfa9b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dc95d172b81dfa9b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dc95d172b81dfa9b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dc95d172b81dfa9b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dc95d172b81dfa9b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dc95d172b81dfa9b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dc95d172b81dfa9b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dc95d172b81dfa9b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dc95d172b81dfa9b)]
    fn reference_dc95d172b81dfa9b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dc95d172b81dfa9b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df101aa3b2b105f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DF101AA3B2B105F8,
        GROUP_NAME,
        "count_rust_b_16_0_9a_df101aa3b2b105f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_df101aa3b2b105f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df101aa3b2b105f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df101aa3b2b105f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df101aa3b2b105f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df101aa3b2b105f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df101aa3b2b105f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df101aa3b2b105f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df101aa3b2b105f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df101aa3b2b105f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df101aa3b2b105f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df101aa3b2b105f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df101aa3b2b105f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df101aa3b2b105f8)]
    fn rust_df101aa3b2b105f8(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df101aa3b2b105f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df101aa3b2b105f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF101AA3B2B105F8,
        GROUP_NAME,
        "count_rust_b_16_0_9a_df101aa3b2b105f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df101aa3b2b105f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df101aa3b2b105f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df101aa3b2b105f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df101aa3b2b105f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df101aa3b2b105f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df101aa3b2b105f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df101aa3b2b105f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df101aa3b2b105f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df101aa3b2b105f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df101aa3b2b105f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df101aa3b2b105f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df101aa3b2b105f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df101aa3b2b105f8)]
    fn reference_df101aa3b2b105f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df101aa3b2b105f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e56d972e68b6daa5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E56D972E68B6DAA5,
        GROUP_NAME,
        "count_rust_b_01xxzz_b_e56d972e68b6daa5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e56d972e68b6daa5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e56d972e68b6daa5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e56d972e68b6daa5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e56d972e68b6daa5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e56d972e68b6daa5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e56d972e68b6daa5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e56d972e68b6daa5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e56d972e68b6daa5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e56d972e68b6daa5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e56d972e68b6daa5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e56d972e68b6daa5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e56d972e68b6daa5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e56d972e68b6daa5)]
    fn rust_e56d972e68b6daa5(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e56d972e68b6daa5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e56d972e68b6daa5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E56D972E68B6DAA5,
        GROUP_NAME,
        "count_rust_b_01xxzz_b_e56d972e68b6daa5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e56d972e68b6daa5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e56d972e68b6daa5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e56d972e68b6daa5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e56d972e68b6daa5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e56d972e68b6daa5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e56d972e68b6daa5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e56d972e68b6daa5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e56d972e68b6daa5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e56d972e68b6daa5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e56d972e68b6daa5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e56d972e68b6daa5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e56d972e68b6daa5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e56d972e68b6daa5)]
    fn reference_e56d972e68b6daa5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e56d972e68b6daa5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee06a8059f35c97b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EE06A8059F35C97B,
        GROUP_NAME,
        "count_rust_b_0_9_bbooddhh_ee06a8059f35c97b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ee06a8059f35c97b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee06a8059f35c97b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee06a8059f35c97b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee06a8059f35c97b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee06a8059f35c97b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee06a8059f35c97b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee06a8059f35c97b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee06a8059f35c97b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee06a8059f35c97b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee06a8059f35c97b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee06a8059f35c97b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee06a8059f35c97b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee06a8059f35c97b)]
    fn rust_ee06a8059f35c97b(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee06a8059f35c97b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee06a8059f35c97b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE06A8059F35C97B,
        GROUP_NAME,
        "count_rust_b_0_9_bbooddhh_ee06a8059f35c97b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee06a8059f35c97b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee06a8059f35c97b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee06a8059f35c97b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee06a8059f35c97b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee06a8059f35c97b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee06a8059f35c97b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee06a8059f35c97b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee06a8059f35c97b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee06a8059f35c97b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee06a8059f35c97b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee06a8059f35c97b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee06a8059f35c97b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee06a8059f35c97b)]
    fn reference_ee06a8059f35c97b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee06a8059f35c97b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e0cc5a125ce94cb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E0CC5A125CE94CB0,
        GROUP_NAME,
        "count_rust_bdell_a_za_z0_e0cc5a125ce94cb0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e0cc5a125ce94cb0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e0cc5a125ce94cb0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e0cc5a125ce94cb0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e0cc5a125ce94cb0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e0cc5a125ce94cb0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e0cc5a125ce94cb0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e0cc5a125ce94cb0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e0cc5a125ce94cb0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e0cc5a125ce94cb0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e0cc5a125ce94cb0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e0cc5a125ce94cb0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e0cc5a125ce94cb0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e0cc5a125ce94cb0)]
    fn rust_e0cc5a125ce94cb0(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e0cc5a125ce94cb0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0cc5a125ce94cb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0CC5A125CE94CB0,
        GROUP_NAME,
        "count_rust_bdell_a_za_z0_e0cc5a125ce94cb0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0cc5a125ce94cb0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0cc5a125ce94cb0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0cc5a125ce94cb0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0cc5a125ce94cb0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0cc5a125ce94cb0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0cc5a125ce94cb0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0cc5a125ce94cb0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0cc5a125ce94cb0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0cc5a125ce94cb0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0cc5a125ce94cb0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0cc5a125ce94cb0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0cc5a125ce94cb0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0cc5a125ce94cb0)]
    fn reference_e0cc5a125ce94cb0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0cc5a125ce94cb0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1c023719ff3547cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1C023719FF3547CB,
        GROUP_NAME,
        "count_rust_bdocs_a_z_pod_1c023719ff3547cb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1c023719ff3547cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1c023719ff3547cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1c023719ff3547cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1c023719ff3547cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1c023719ff3547cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1c023719ff3547cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1c023719ff3547cb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1c023719ff3547cb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1c023719ff3547cb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1c023719ff3547cb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1c023719ff3547cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1c023719ff3547cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1c023719ff3547cb)]
    fn rust_1c023719ff3547cb(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1c023719ff3547cb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1c023719ff3547cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1C023719FF3547CB,
        GROUP_NAME,
        "count_rust_bdocs_a_z_pod_1c023719ff3547cb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1c023719ff3547cb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1c023719ff3547cb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1c023719ff3547cb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1c023719ff3547cb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1c023719ff3547cb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1c023719ff3547cb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1c023719ff3547cb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1c023719ff3547cb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1c023719ff3547cb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1c023719ff3547cb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1c023719ff3547cb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1c023719ff3547cb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1c023719ff3547cb)]
    fn reference_1c023719ff3547cb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1c023719ff3547cb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_764ad3fac82417c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_764AD3FAC82417C9,
        GROUP_NAME,
        "count_rust_bbird_a_za_z0_764ad3fac82417c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_764ad3fac82417c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_764ad3fac82417c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_764ad3fac82417c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_764ad3fac82417c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_764ad3fac82417c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_764ad3fac82417c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_764ad3fac82417c9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_764ad3fac82417c9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_764ad3fac82417c9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_764ad3fac82417c9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_764ad3fac82417c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_764ad3fac82417c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_764ad3fac82417c9)]
    fn rust_764ad3fac82417c9(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_764ad3fac82417c9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_764ad3fac82417c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_764AD3FAC82417C9,
        GROUP_NAME,
        "count_rust_bbird_a_za_z0_764ad3fac82417c9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_764ad3fac82417c9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_764ad3fac82417c9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_764ad3fac82417c9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_764ad3fac82417c9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_764ad3fac82417c9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_764ad3fac82417c9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_764ad3fac82417c9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_764ad3fac82417c9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_764ad3fac82417c9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_764ad3fac82417c9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_764ad3fac82417c9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_764ad3fac82417c9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_764ad3fac82417c9)]
    fn reference_764ad3fac82417c9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_764ad3fac82417c9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0df10c773ce11b61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0DF10C773CE11B61,
        GROUP_NAME,
        "count_rust_b_a_z_a_0df10c773ce11b61"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0df10c773ce11b61)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0df10c773ce11b61)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0df10c773ce11b61)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0df10c773ce11b61)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0df10c773ce11b61)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0df10c773ce11b61)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0df10c773ce11b61)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0df10c773ce11b61)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0df10c773ce11b61)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0df10c773ce11b61)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0df10c773ce11b61)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0df10c773ce11b61)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0df10c773ce11b61)]
    fn rust_0df10c773ce11b61(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0df10c773ce11b61"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0df10c773ce11b61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0DF10C773CE11B61,
        GROUP_NAME,
        "count_rust_b_a_z_a_0df10c773ce11b61"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0df10c773ce11b61)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0df10c773ce11b61)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0df10c773ce11b61)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0df10c773ce11b61)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0df10c773ce11b61)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0df10c773ce11b61)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0df10c773ce11b61)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0df10c773ce11b61)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0df10c773ce11b61)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0df10c773ce11b61)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0df10c773ce11b61)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0df10c773ce11b61)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0df10c773ce11b61)]
    fn reference_0df10c773ce11b61(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0df10c773ce11b61"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c75bc4aee4d8013b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C75BC4AEE4D8013B,
        GROUP_NAME,
        "count_rust_b_k_0_9_c75bc4aee4d8013b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c75bc4aee4d8013b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c75bc4aee4d8013b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c75bc4aee4d8013b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c75bc4aee4d8013b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c75bc4aee4d8013b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c75bc4aee4d8013b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c75bc4aee4d8013b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c75bc4aee4d8013b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c75bc4aee4d8013b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c75bc4aee4d8013b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c75bc4aee4d8013b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c75bc4aee4d8013b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c75bc4aee4d8013b)]
    fn rust_c75bc4aee4d8013b(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c75bc4aee4d8013b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c75bc4aee4d8013b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C75BC4AEE4D8013B,
        GROUP_NAME,
        "count_rust_b_k_0_9_c75bc4aee4d8013b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c75bc4aee4d8013b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c75bc4aee4d8013b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c75bc4aee4d8013b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c75bc4aee4d8013b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c75bc4aee4d8013b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c75bc4aee4d8013b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c75bc4aee4d8013b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c75bc4aee4d8013b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c75bc4aee4d8013b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c75bc4aee4d8013b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c75bc4aee4d8013b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c75bc4aee4d8013b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c75bc4aee4d8013b)]
    fn reference_c75bc4aee4d8013b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c75bc4aee4d8013b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f2e1745f77a011d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F2E1745F77A011D7,
        GROUP_NAME,
        "count_rust_b_h_0_9abcdef_f2e1745f77a011d7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f2e1745f77a011d7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f2e1745f77a011d7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f2e1745f77a011d7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f2e1745f77a011d7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f2e1745f77a011d7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f2e1745f77a011d7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f2e1745f77a011d7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f2e1745f77a011d7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f2e1745f77a011d7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f2e1745f77a011d7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f2e1745f77a011d7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f2e1745f77a011d7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f2e1745f77a011d7)]
    fn rust_f2e1745f77a011d7(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f2e1745f77a011d7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f2e1745f77a011d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F2E1745F77A011D7,
        GROUP_NAME,
        "count_rust_b_h_0_9abcdef_f2e1745f77a011d7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f2e1745f77a011d7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f2e1745f77a011d7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f2e1745f77a011d7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f2e1745f77a011d7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f2e1745f77a011d7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f2e1745f77a011d7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f2e1745f77a011d7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f2e1745f77a011d7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f2e1745f77a011d7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f2e1745f77a011d7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f2e1745f77a011d7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f2e1745f77a011d7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f2e1745f77a011d7)]
    fn reference_f2e1745f77a011d7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f2e1745f77a011d7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_494178677c9a98c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_494178677C9A98C0,
        GROUP_NAME,
        "count_rust_b_a_z0_9_494178677c9a98c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_494178677c9a98c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_494178677c9a98c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_494178677c9a98c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_494178677c9a98c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_494178677c9a98c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_494178677c9a98c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_494178677c9a98c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_494178677c9a98c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_494178677c9a98c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_494178677c9a98c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_494178677c9a98c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_494178677c9a98c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_494178677c9a98c0)]
    fn rust_494178677c9a98c0(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_494178677c9a98c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_494178677c9a98c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_494178677C9A98C0,
        GROUP_NAME,
        "count_rust_b_a_z0_9_494178677c9a98c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_494178677c9a98c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_494178677c9a98c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_494178677c9a98c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_494178677c9a98c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_494178677c9a98c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_494178677c9a98c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_494178677c9a98c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_494178677c9a98c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_494178677c9a98c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_494178677c9a98c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_494178677c9a98c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_494178677c9a98c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_494178677c9a98c0)]
    fn reference_494178677c9a98c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_494178677c9a98c0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_197ced32abdacb18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_197CED32ABDACB18,
        GROUP_NAME,
        "count_pcre_pattern_197ced32abdacb18"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_197ced32abdacb18)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_197ced32abdacb18)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_197ced32abdacb18)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_197ced32abdacb18)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_197ced32abdacb18)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_197ced32abdacb18)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_197ced32abdacb18)]
    #[bench::zero_run(args = (7usize), setup = setup_native_197ced32abdacb18)]
    #[bench::space_run(args = (8usize), setup = setup_native_197ced32abdacb18)]
    #[bench::newline_run(args = (9usize), setup = setup_native_197ced32abdacb18)]
    #[bench::alternating(args = (10usize), setup = setup_native_197ced32abdacb18)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_197ced32abdacb18)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_197ced32abdacb18)]
    fn native_197ced32abdacb18(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_197ced32abdacb18"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_197ced32abdacb18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_197CED32ABDACB18,
        GROUP_NAME,
        "count_rust_pattern_197ced32abdacb18"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_197ced32abdacb18)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_197ced32abdacb18)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_197ced32abdacb18)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_197ced32abdacb18)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_197ced32abdacb18)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_197ced32abdacb18)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_197ced32abdacb18)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_197ced32abdacb18)]
    #[bench::space_run(args = (8usize), setup = setup_rust_197ced32abdacb18)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_197ced32abdacb18)]
    #[bench::alternating(args = (10usize), setup = setup_rust_197ced32abdacb18)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_197ced32abdacb18)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_197ced32abdacb18)]
    fn rust_197ced32abdacb18(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_197ced32abdacb18"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_197ced32abdacb18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_197CED32ABDACB18,
        GROUP_NAME,
        "count_rust_pattern_197ced32abdacb18"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_197ced32abdacb18)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_197ced32abdacb18)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_197ced32abdacb18)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_197ced32abdacb18)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_197ced32abdacb18)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_197ced32abdacb18)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_197ced32abdacb18)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_197ced32abdacb18)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_197ced32abdacb18)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_197ced32abdacb18)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_197ced32abdacb18)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_197ced32abdacb18)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_197ced32abdacb18)]
    fn reference_197ced32abdacb18(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_197ced32abdacb18"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fb4400ae6e053bc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FB4400AE6E053BC2,
        GROUP_NAME,
        "count_pcre_0_9a_f_x00_fb4400ae6e053bc2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fb4400ae6e053bc2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fb4400ae6e053bc2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fb4400ae6e053bc2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fb4400ae6e053bc2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fb4400ae6e053bc2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fb4400ae6e053bc2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fb4400ae6e053bc2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fb4400ae6e053bc2)]
    #[bench::space_run(args = (8usize), setup = setup_native_fb4400ae6e053bc2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fb4400ae6e053bc2)]
    #[bench::alternating(args = (10usize), setup = setup_native_fb4400ae6e053bc2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fb4400ae6e053bc2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fb4400ae6e053bc2)]
    fn native_fb4400ae6e053bc2(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fb4400ae6e053bc2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fb4400ae6e053bc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FB4400AE6E053BC2,
        GROUP_NAME,
        "count_rust_0_9a_f_x00_fb4400ae6e053bc2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fb4400ae6e053bc2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fb4400ae6e053bc2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fb4400ae6e053bc2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fb4400ae6e053bc2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fb4400ae6e053bc2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fb4400ae6e053bc2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fb4400ae6e053bc2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fb4400ae6e053bc2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fb4400ae6e053bc2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fb4400ae6e053bc2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fb4400ae6e053bc2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fb4400ae6e053bc2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fb4400ae6e053bc2)]
    fn rust_fb4400ae6e053bc2(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fb4400ae6e053bc2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fb4400ae6e053bc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FB4400AE6E053BC2,
        GROUP_NAME,
        "count_rust_0_9a_f_x00_fb4400ae6e053bc2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fb4400ae6e053bc2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fb4400ae6e053bc2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fb4400ae6e053bc2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fb4400ae6e053bc2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fb4400ae6e053bc2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fb4400ae6e053bc2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fb4400ae6e053bc2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fb4400ae6e053bc2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fb4400ae6e053bc2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fb4400ae6e053bc2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fb4400ae6e053bc2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fb4400ae6e053bc2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fb4400ae6e053bc2)]
    fn reference_fb4400ae6e053bc2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fb4400ae6e053bc2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_440df817136ce74d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_440DF817136CE74D,
        GROUP_NAME,
        "count_pcre_0_9a_f_40_440df817136ce74d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_440df817136ce74d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_440df817136ce74d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_440df817136ce74d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_440df817136ce74d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_440df817136ce74d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_440df817136ce74d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_440df817136ce74d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_440df817136ce74d)]
    #[bench::space_run(args = (8usize), setup = setup_native_440df817136ce74d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_440df817136ce74d)]
    #[bench::alternating(args = (10usize), setup = setup_native_440df817136ce74d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_440df817136ce74d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_440df817136ce74d)]
    fn native_440df817136ce74d(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_440df817136ce74d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_440df817136ce74d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_440DF817136CE74D,
        GROUP_NAME,
        "count_rust_0_9a_f_40_440df817136ce74d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_440df817136ce74d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_440df817136ce74d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_440df817136ce74d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_440df817136ce74d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_440df817136ce74d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_440df817136ce74d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_440df817136ce74d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_440df817136ce74d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_440df817136ce74d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_440df817136ce74d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_440df817136ce74d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_440df817136ce74d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_440df817136ce74d)]
    fn rust_440df817136ce74d(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_440df817136ce74d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_440df817136ce74d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_440DF817136CE74D,
        GROUP_NAME,
        "count_rust_0_9a_f_40_440df817136ce74d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_440df817136ce74d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_440df817136ce74d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_440df817136ce74d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_440df817136ce74d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_440df817136ce74d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_440df817136ce74d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_440df817136ce74d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_440df817136ce74d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_440df817136ce74d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_440df817136ce74d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_440df817136ce74d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_440df817136ce74d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_440df817136ce74d)]
    fn reference_440df817136ce74d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_440df817136ce74d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a124be0e2ad16250(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A124BE0E2AD16250,
        GROUP_NAME,
        "count_pcre_0_9a_f_32_a124be0e2ad16250"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a124be0e2ad16250)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a124be0e2ad16250)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a124be0e2ad16250)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a124be0e2ad16250)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a124be0e2ad16250)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a124be0e2ad16250)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a124be0e2ad16250)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a124be0e2ad16250)]
    #[bench::space_run(args = (8usize), setup = setup_native_a124be0e2ad16250)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a124be0e2ad16250)]
    #[bench::alternating(args = (10usize), setup = setup_native_a124be0e2ad16250)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a124be0e2ad16250)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a124be0e2ad16250)]
    fn native_a124be0e2ad16250(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a124be0e2ad16250"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a124be0e2ad16250(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A124BE0E2AD16250,
        GROUP_NAME,
        "count_rust_0_9a_f_32_a124be0e2ad16250"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a124be0e2ad16250)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a124be0e2ad16250)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a124be0e2ad16250)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a124be0e2ad16250)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a124be0e2ad16250)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a124be0e2ad16250)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a124be0e2ad16250)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a124be0e2ad16250)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a124be0e2ad16250)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a124be0e2ad16250)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a124be0e2ad16250)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a124be0e2ad16250)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a124be0e2ad16250)]
    fn rust_a124be0e2ad16250(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a124be0e2ad16250"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a124be0e2ad16250(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A124BE0E2AD16250,
        GROUP_NAME,
        "count_rust_0_9a_f_32_a124be0e2ad16250"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a124be0e2ad16250)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a124be0e2ad16250)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a124be0e2ad16250)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a124be0e2ad16250)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a124be0e2ad16250)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a124be0e2ad16250)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a124be0e2ad16250)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a124be0e2ad16250)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a124be0e2ad16250)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a124be0e2ad16250)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a124be0e2ad16250)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a124be0e2ad16250)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a124be0e2ad16250)]
    fn reference_a124be0e2ad16250(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a124be0e2ad16250"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bbf3c428708f3c2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BBF3C428708F3C2B,
        GROUP_NAME,
        "count_pcre_0_9a_f_64_bbf3c428708f3c2b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bbf3c428708f3c2b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bbf3c428708f3c2b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bbf3c428708f3c2b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bbf3c428708f3c2b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bbf3c428708f3c2b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bbf3c428708f3c2b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bbf3c428708f3c2b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bbf3c428708f3c2b)]
    #[bench::space_run(args = (8usize), setup = setup_native_bbf3c428708f3c2b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bbf3c428708f3c2b)]
    #[bench::alternating(args = (10usize), setup = setup_native_bbf3c428708f3c2b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bbf3c428708f3c2b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bbf3c428708f3c2b)]
    fn native_bbf3c428708f3c2b(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bbf3c428708f3c2b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bbf3c428708f3c2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BBF3C428708F3C2B,
        GROUP_NAME,
        "count_rust_0_9a_f_64_bbf3c428708f3c2b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bbf3c428708f3c2b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bbf3c428708f3c2b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bbf3c428708f3c2b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bbf3c428708f3c2b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bbf3c428708f3c2b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bbf3c428708f3c2b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bbf3c428708f3c2b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bbf3c428708f3c2b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bbf3c428708f3c2b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bbf3c428708f3c2b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bbf3c428708f3c2b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bbf3c428708f3c2b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bbf3c428708f3c2b)]
    fn rust_bbf3c428708f3c2b(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bbf3c428708f3c2b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bbf3c428708f3c2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BBF3C428708F3C2B,
        GROUP_NAME,
        "count_rust_0_9a_f_64_bbf3c428708f3c2b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bbf3c428708f3c2b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bbf3c428708f3c2b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bbf3c428708f3c2b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bbf3c428708f3c2b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bbf3c428708f3c2b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bbf3c428708f3c2b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bbf3c428708f3c2b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bbf3c428708f3c2b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bbf3c428708f3c2b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bbf3c428708f3c2b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bbf3c428708f3c2b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bbf3c428708f3c2b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bbf3c428708f3c2b)]
    fn reference_bbf3c428708f3c2b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bbf3c428708f3c2b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c2b944c6b746ab69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C2B944C6B746AB69,
        GROUP_NAME,
        "count_rust_controller_z_c2b944c6b746ab69"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c2b944c6b746ab69)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c2b944c6b746ab69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c2b944c6b746ab69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c2b944c6b746ab69)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c2b944c6b746ab69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c2b944c6b746ab69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c2b944c6b746ab69)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c2b944c6b746ab69)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c2b944c6b746ab69)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c2b944c6b746ab69)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c2b944c6b746ab69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c2b944c6b746ab69)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c2b944c6b746ab69)]
    fn rust_c2b944c6b746ab69(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c2b944c6b746ab69"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c2b944c6b746ab69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C2B944C6B746AB69,
        GROUP_NAME,
        "count_rust_controller_z_c2b944c6b746ab69"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c2b944c6b746ab69)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c2b944c6b746ab69)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c2b944c6b746ab69)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c2b944c6b746ab69)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c2b944c6b746ab69)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c2b944c6b746ab69)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c2b944c6b746ab69)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c2b944c6b746ab69)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c2b944c6b746ab69)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c2b944c6b746ab69)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c2b944c6b746ab69)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c2b944c6b746ab69)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c2b944c6b746ab69)]
    fn reference_c2b944c6b746ab69(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c2b944c6b746ab69"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bf4f901495de6011(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_BF4F901495DE6011, GROUP_NAME, "count_pcre_0_9_bf4f901495de6011")]
    #[bench::empty(args = (0usize), setup = setup_native_bf4f901495de6011)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bf4f901495de6011)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bf4f901495de6011)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bf4f901495de6011)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bf4f901495de6011)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bf4f901495de6011)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bf4f901495de6011)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bf4f901495de6011)]
    #[bench::space_run(args = (8usize), setup = setup_native_bf4f901495de6011)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bf4f901495de6011)]
    #[bench::alternating(args = (10usize), setup = setup_native_bf4f901495de6011)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bf4f901495de6011)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bf4f901495de6011)]
    fn native_bf4f901495de6011(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bf4f901495de6011"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bf4f901495de6011(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BF4F901495DE6011, GROUP_NAME, "count_rust_0_9_bf4f901495de6011")]
    #[bench::empty(args = (0usize), setup = setup_rust_bf4f901495de6011)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bf4f901495de6011)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bf4f901495de6011)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bf4f901495de6011)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bf4f901495de6011)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bf4f901495de6011)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bf4f901495de6011)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bf4f901495de6011)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bf4f901495de6011)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bf4f901495de6011)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bf4f901495de6011)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bf4f901495de6011)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bf4f901495de6011)]
    fn rust_bf4f901495de6011(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bf4f901495de6011"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bf4f901495de6011(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BF4F901495DE6011,
        GROUP_NAME,
        "count_rust_0_9_bf4f901495de6011"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bf4f901495de6011)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bf4f901495de6011)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bf4f901495de6011)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bf4f901495de6011)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bf4f901495de6011)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bf4f901495de6011)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bf4f901495de6011)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bf4f901495de6011)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bf4f901495de6011)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bf4f901495de6011)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bf4f901495de6011)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bf4f901495de6011)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bf4f901495de6011)]
    fn reference_bf4f901495de6011(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bf4f901495de6011"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dfb93b5a3951b6e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DFB93B5A3951B6E1,
        GROUP_NAME,
        "count_rust_a_z0_9_z_dfb93b5a3951b6e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dfb93b5a3951b6e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dfb93b5a3951b6e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dfb93b5a3951b6e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dfb93b5a3951b6e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dfb93b5a3951b6e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dfb93b5a3951b6e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dfb93b5a3951b6e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dfb93b5a3951b6e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dfb93b5a3951b6e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dfb93b5a3951b6e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dfb93b5a3951b6e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dfb93b5a3951b6e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dfb93b5a3951b6e1)]
    fn rust_dfb93b5a3951b6e1(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dfb93b5a3951b6e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dfb93b5a3951b6e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DFB93B5A3951B6E1,
        GROUP_NAME,
        "count_rust_a_z0_9_z_dfb93b5a3951b6e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dfb93b5a3951b6e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dfb93b5a3951b6e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dfb93b5a3951b6e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dfb93b5a3951b6e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dfb93b5a3951b6e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dfb93b5a3951b6e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dfb93b5a3951b6e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dfb93b5a3951b6e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dfb93b5a3951b6e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dfb93b5a3951b6e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dfb93b5a3951b6e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dfb93b5a3951b6e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dfb93b5a3951b6e1)]
    fn reference_dfb93b5a3951b6e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dfb93b5a3951b6e1"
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
                criterion::BenchmarkId::new(RUST_A99A7B757223D8C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a99a7b757223d8c9(regime);
                    bencher.iter(|| rust_a99a7b757223d8c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A99A7B757223D8C9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a99a7b757223d8c9(regime);
                    bencher.iter(|| reference_a99a7b757223d8c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BF6F4A671E2B9B1A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bf6f4a671e2b9b1a(regime);
                    bencher.iter(|| rust_bf6f4a671e2b9b1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BF6F4A671E2B9B1A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bf6f4a671e2b9b1a(regime);
                    bencher.iter(|| reference_bf6f4a671e2b9b1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DBF6C79148A3D577.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dbf6c79148a3d577(regime);
                    bencher.iter(|| rust_dbf6c79148a3d577(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DBF6C79148A3D577.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dbf6c79148a3d577(regime);
                    bencher.iter(|| reference_dbf6c79148a3d577(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E0F7AF3EA065BC2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e0f7af3ea065bc2e(regime);
                    bencher.iter(|| rust_e0f7af3ea065bc2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0F7AF3EA065BC2E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0f7af3ea065bc2e(regime);
                    bencher.iter(|| reference_e0f7af3ea065bc2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_49F026D016A03142.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_49f026d016a03142(regime);
                    bencher.iter(|| rust_49f026d016a03142(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_49F026D016A03142.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_49f026d016a03142(regime);
                    bencher.iter(|| reference_49f026d016a03142(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_905738F12FF2FCC3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_905738f12ff2fcc3(regime);
                    bencher.iter(|| native_905738f12ff2fcc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_905738F12FF2FCC3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_905738f12ff2fcc3(regime);
                    bencher.iter(|| rust_905738f12ff2fcc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_905738F12FF2FCC3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_905738f12ff2fcc3(regime);
                    bencher.iter(|| reference_905738f12ff2fcc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E5F77815B80DD466.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e5f77815b80dd466(regime);
                    bencher.iter(|| native_e5f77815b80dd466(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E5F77815B80DD466.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e5f77815b80dd466(regime);
                    bencher.iter(|| rust_e5f77815b80dd466(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E5F77815B80DD466.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e5f77815b80dd466(regime);
                    bencher.iter(|| reference_e5f77815b80dd466(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_483005481947840C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_483005481947840c(regime);
                    bencher.iter(|| rust_483005481947840c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_483005481947840C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_483005481947840c(regime);
                    bencher.iter(|| reference_483005481947840c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6D12CF87F613788E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6d12cf87f613788e(regime);
                    bencher.iter(|| native_6d12cf87f613788e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6D12CF87F613788E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6d12cf87f613788e(regime);
                    bencher.iter(|| rust_6d12cf87f613788e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6D12CF87F613788E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6d12cf87f613788e(regime);
                    bencher.iter(|| reference_6d12cf87f613788e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_45E92362218C3B4D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_45e92362218c3b4d(regime);
                    bencher.iter(|| rust_45e92362218c3b4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_45E92362218C3B4D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_45e92362218c3b4d(regime);
                    bencher.iter(|| reference_45e92362218c3b4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B876BB14FB25309B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b876bb14fb25309b(regime);
                    bencher.iter(|| native_b876bb14fb25309b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B876BB14FB25309B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b876bb14fb25309b(regime);
                    bencher.iter(|| rust_b876bb14fb25309b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B876BB14FB25309B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b876bb14fb25309b(regime);
                    bencher.iter(|| reference_b876bb14fb25309b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B6849AF738B76851.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b6849af738b76851(regime);
                    bencher.iter(|| rust_b6849af738b76851(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B6849AF738B76851.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b6849af738b76851(regime);
                    bencher.iter(|| reference_b6849af738b76851(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_698EAE97252444F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_698eae97252444f9(regime);
                    bencher.iter(|| rust_698eae97252444f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_698EAE97252444F9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_698eae97252444f9(regime);
                    bencher.iter(|| reference_698eae97252444f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DC95D172B81DFA9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dc95d172b81dfa9b(regime);
                    bencher.iter(|| rust_dc95d172b81dfa9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DC95D172B81DFA9B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dc95d172b81dfa9b(regime);
                    bencher.iter(|| reference_dc95d172b81dfa9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF101AA3B2B105F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df101aa3b2b105f8(regime);
                    bencher.iter(|| rust_df101aa3b2b105f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF101AA3B2B105F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df101aa3b2b105f8(regime);
                    bencher.iter(|| reference_df101aa3b2b105f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E56D972E68B6DAA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e56d972e68b6daa5(regime);
                    bencher.iter(|| rust_e56d972e68b6daa5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E56D972E68B6DAA5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e56d972e68b6daa5(regime);
                    bencher.iter(|| reference_e56d972e68b6daa5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE06A8059F35C97B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee06a8059f35c97b(regime);
                    bencher.iter(|| rust_ee06a8059f35c97b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE06A8059F35C97B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee06a8059f35c97b(regime);
                    bencher.iter(|| reference_ee06a8059f35c97b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E0CC5A125CE94CB0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e0cc5a125ce94cb0(regime);
                    bencher.iter(|| rust_e0cc5a125ce94cb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0CC5A125CE94CB0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0cc5a125ce94cb0(regime);
                    bencher.iter(|| reference_e0cc5a125ce94cb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1C023719FF3547CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1c023719ff3547cb(regime);
                    bencher.iter(|| rust_1c023719ff3547cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1C023719FF3547CB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1c023719ff3547cb(regime);
                    bencher.iter(|| reference_1c023719ff3547cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_764AD3FAC82417C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_764ad3fac82417c9(regime);
                    bencher.iter(|| rust_764ad3fac82417c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_764AD3FAC82417C9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_764ad3fac82417c9(regime);
                    bencher.iter(|| reference_764ad3fac82417c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0DF10C773CE11B61.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0df10c773ce11b61(regime);
                    bencher.iter(|| rust_0df10c773ce11b61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0DF10C773CE11B61.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0df10c773ce11b61(regime);
                    bencher.iter(|| reference_0df10c773ce11b61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C75BC4AEE4D8013B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c75bc4aee4d8013b(regime);
                    bencher.iter(|| rust_c75bc4aee4d8013b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C75BC4AEE4D8013B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c75bc4aee4d8013b(regime);
                    bencher.iter(|| reference_c75bc4aee4d8013b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F2E1745F77A011D7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f2e1745f77a011d7(regime);
                    bencher.iter(|| rust_f2e1745f77a011d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F2E1745F77A011D7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f2e1745f77a011d7(regime);
                    bencher.iter(|| reference_f2e1745f77a011d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_494178677C9A98C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_494178677c9a98c0(regime);
                    bencher.iter(|| rust_494178677c9a98c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_494178677C9A98C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_494178677c9a98c0(regime);
                    bencher.iter(|| reference_494178677c9a98c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_197CED32ABDACB18.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_197ced32abdacb18(regime);
                    bencher.iter(|| native_197ced32abdacb18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_197CED32ABDACB18.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_197ced32abdacb18(regime);
                    bencher.iter(|| rust_197ced32abdacb18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_197CED32ABDACB18.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_197ced32abdacb18(regime);
                    bencher.iter(|| reference_197ced32abdacb18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FB4400AE6E053BC2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fb4400ae6e053bc2(regime);
                    bencher.iter(|| native_fb4400ae6e053bc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FB4400AE6E053BC2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fb4400ae6e053bc2(regime);
                    bencher.iter(|| rust_fb4400ae6e053bc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FB4400AE6E053BC2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fb4400ae6e053bc2(regime);
                    bencher.iter(|| reference_fb4400ae6e053bc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_440DF817136CE74D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_440df817136ce74d(regime);
                    bencher.iter(|| native_440df817136ce74d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_440DF817136CE74D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_440df817136ce74d(regime);
                    bencher.iter(|| rust_440df817136ce74d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_440DF817136CE74D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_440df817136ce74d(regime);
                    bencher.iter(|| reference_440df817136ce74d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A124BE0E2AD16250.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a124be0e2ad16250(regime);
                    bencher.iter(|| native_a124be0e2ad16250(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A124BE0E2AD16250.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a124be0e2ad16250(regime);
                    bencher.iter(|| rust_a124be0e2ad16250(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A124BE0E2AD16250.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a124be0e2ad16250(regime);
                    bencher.iter(|| reference_a124be0e2ad16250(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BBF3C428708F3C2B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bbf3c428708f3c2b(regime);
                    bencher.iter(|| native_bbf3c428708f3c2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BBF3C428708F3C2B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bbf3c428708f3c2b(regime);
                    bencher.iter(|| rust_bbf3c428708f3c2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BBF3C428708F3C2B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bbf3c428708f3c2b(regime);
                    bencher.iter(|| reference_bbf3c428708f3c2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C2B944C6B746AB69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c2b944c6b746ab69(regime);
                    bencher.iter(|| rust_c2b944c6b746ab69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C2B944C6B746AB69.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c2b944c6b746ab69(regime);
                    bencher.iter(|| reference_c2b944c6b746ab69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BF4F901495DE6011.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bf4f901495de6011(regime);
                    bencher.iter(|| native_bf4f901495de6011(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BF4F901495DE6011.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bf4f901495de6011(regime);
                    bencher.iter(|| rust_bf4f901495de6011(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BF4F901495DE6011.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bf4f901495de6011(regime);
                    bencher.iter(|| reference_bf4f901495de6011(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DFB93B5A3951B6E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dfb93b5a3951b6e1(regime);
                    bencher.iter(|| rust_dfb93b5a3951b6e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DFB93B5A3951B6E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dfb93b5a3951b6e1(regime);
                    bencher.iter(|| reference_dfb93b5a3951b6e1(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_A99A7B757223D8C9 , REFERENCE_A99A7B757223D8C9 , RUST_BF6F4A671E2B9B1A , REFERENCE_BF6F4A671E2B9B1A , RUST_DBF6C79148A3D577 , REFERENCE_DBF6C79148A3D577 , RUST_E0F7AF3EA065BC2E , REFERENCE_E0F7AF3EA065BC2E , RUST_49F026D016A03142 , REFERENCE_49F026D016A03142 , NATIVE_905738F12FF2FCC3 , RUST_905738F12FF2FCC3 , REFERENCE_905738F12FF2FCC3 , NATIVE_E5F77815B80DD466 , RUST_E5F77815B80DD466 , REFERENCE_E5F77815B80DD466 , RUST_483005481947840C , REFERENCE_483005481947840C , NATIVE_6D12CF87F613788E , RUST_6D12CF87F613788E , REFERENCE_6D12CF87F613788E , RUST_45E92362218C3B4D , REFERENCE_45E92362218C3B4D , NATIVE_B876BB14FB25309B , RUST_B876BB14FB25309B , REFERENCE_B876BB14FB25309B , RUST_B6849AF738B76851 , REFERENCE_B6849AF738B76851 , RUST_698EAE97252444F9 , REFERENCE_698EAE97252444F9 , RUST_DC95D172B81DFA9B , REFERENCE_DC95D172B81DFA9B , RUST_DF101AA3B2B105F8 , REFERENCE_DF101AA3B2B105F8 , RUST_E56D972E68B6DAA5 , REFERENCE_E56D972E68B6DAA5 , RUST_EE06A8059F35C97B , REFERENCE_EE06A8059F35C97B , RUST_E0CC5A125CE94CB0 , REFERENCE_E0CC5A125CE94CB0 , RUST_1C023719FF3547CB , REFERENCE_1C023719FF3547CB , RUST_764AD3FAC82417C9 , REFERENCE_764AD3FAC82417C9 , RUST_0DF10C773CE11B61 , REFERENCE_0DF10C773CE11B61 , RUST_C75BC4AEE4D8013B , REFERENCE_C75BC4AEE4D8013B , RUST_F2E1745F77A011D7 , REFERENCE_F2E1745F77A011D7 , RUST_494178677C9A98C0 , REFERENCE_494178677C9A98C0 , NATIVE_197CED32ABDACB18 , RUST_197CED32ABDACB18 , REFERENCE_197CED32ABDACB18 , NATIVE_FB4400AE6E053BC2 , RUST_FB4400AE6E053BC2 , REFERENCE_FB4400AE6E053BC2 , NATIVE_440DF817136CE74D , RUST_440DF817136CE74D , REFERENCE_440DF817136CE74D , NATIVE_A124BE0E2AD16250 , RUST_A124BE0E2AD16250 , REFERENCE_A124BE0E2AD16250 , NATIVE_BBF3C428708F3C2B , RUST_BBF3C428708F3C2B , REFERENCE_BBF3C428708F3C2B , RUST_C2B944C6B746AB69 , REFERENCE_C2B944C6B746AB69 , NATIVE_BF4F901495DE6011 , RUST_BF4F901495DE6011 , REFERENCE_BF4F901495DE6011 , RUST_DFB93B5A3951B6E1 , REFERENCE_DFB93B5A3951B6E1] , } , } ,);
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
