//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_ascii_anchored_005";
regexity::regex!(Native0, "^__(?:END|DATA)__", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^__(?:END|DATA)__", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\A (?: -[|] | [|]- ) \\z", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\A (?: -[|] | [|]- ) \\z", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "\\AWindows (?:Feature|Web) Experience Pack\\z",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "\\AWindows (?:Feature|Web) Experience Pack\\z",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^__(?:END|DATA)__\\b", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^__(?:END|DATA)__\\b", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^\\=(?:head|pod|item)", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^\\=(?:head|pod|item)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "\\AMicrosoft\\.(?:HEVCVideoExtension|NET\\.Native|RawImageExtension)\\b",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "\\AMicrosoft\\.(?:HEVCVideoExtension|NET\\.Native|RawImageExtension)\\b",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\A (?: open | close | read ) \\z", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\A (?: open | close | read ) \\z", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "\\AMicrosoft\\.(?:WindowsStore|WebMediaExtensions|WebpImageExtension|VP9VideoExtensions)\\b",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "\\AMicrosoft\\.(?:WindowsStore|WebMediaExtensions|WebpImageExtension|VP9VideoExtensions)\\b",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "\\AMicrosoft\\.(?:Services\\.Store\\.Engagement|StorePurchaseApp|UI\\.Xaml|VCLibs|WindowsAppRuntime)\\b",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "\\AMicrosoft\\.(?:Services\\.Store\\.Engagement|StorePurchaseApp|UI\\.Xaml|VCLibs|WindowsAppRuntime)\\b",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "\\AMicrosoft\\.(?:AppInstaller|DesktopAppInstaller|DirectX|DotNet|Edge|EdgeWebView2Runtime|GameInput)\\b",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "\\AMicrosoft\\.(?:AppInstaller|DesktopAppInstaller|DirectX|DotNet|Edge|EdgeWebView2Runtime|GameInput)\\b",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^[[:alpha:]][[:alnum:]+-.]*://|^//",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^[[:alpha:]][[:alnum:]+-.]*://|^//", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^[-a-z]+://|^(?:cid|data):|^//", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^[-a-z]+://|^(?:cid|data):|^//", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^(?:x?t|inc|local|perl5|fatlib|_build)/",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^(?:x?t|inc|local|perl5|fatlib|_build)/",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "(?:^LG[\\-]?|^LGE[\\-/]?)([A-Za-z]+[0-9]+[A-Za-z]*)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "(?:^LG[\\-]?|^LGE[\\-/]?)([A-Za-z]+[0-9]+[A-Za-z]*)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^(?:https?|ssh|git)://", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^(?:https?|ssh|git)://", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^(?:text/(?:plain|html)|message/rfc822)\\b",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "^(?:text/(?:plain|html)|message/rfc822)\\b",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\A(?:0|(?:[1-9][0-9]*))\\z", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\A(?:0|(?:[1-9][0-9]*))\\z", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^(?:0|-?[1-9][0-9]*)$", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^(?:0|-?[1-9][0-9]*)$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\Ain:first|^f\\z", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\Ain:first|^f\\z", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^(?:---|\\.\\.\\.)", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^(?:---|\\.\\.\\.)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^(?:Socket closed|Unexpected end)",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^(?:Socket closed|Unexpected end)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^--- |^diff ", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^--- |^diff ", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\A(?:testing|unstable)\\z", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\A(?:testing|unstable)\\z", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\A(?:foo|bar)\\z", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\A(?:foo|bar)\\z", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^(?:use|require)\\b", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^(?:use|require)\\b", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\A(?:enum|set)\\b", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\A(?:enum|set)\\b", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^(?:From|X-Mass-Check-Id:) ", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^(?:From|X-Mass-Check-Id:) ", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^(?:Created|Updated) ", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^(?:Created|Updated) ", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^(?:DELETE|UPDATE|INSERT)", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^(?:DELETE|UPDATE|INSERT)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "\\A(?:stable|testing|unstable)\\z",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\A(?:stable|testing|unstable)\\z", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^(?:\\/\\* | \\* | \\*\\/| \\*)", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^(?:\\/\\* | \\* | \\*\\/| \\*)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^(?:auto|cc|compose|always|never)",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^(?:auto|cc|compose|always|never)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 12346usize,
        id: "33ace80a6e8e3518",
        pattern: "^__(?:END|DATA)__",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/check_compliance.pl",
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
        index: 6944usize,
        id: "23159602f3fe935e",
        pattern: "\\A (?: -[|] | [|]- ) \\z",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/InputOutput/ProhibitTwoArgOpen.pm",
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
        index: 7090usize,
        id: "568e44905c846112",
        pattern: "\\AWindows (?:Feature|Web) Experience Pack\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/bundle/extensions/winget.rb",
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
        index: 12347usize,
        id: "b18cc0d0388a7a6a",
        pattern: "^__(?:END|DATA)__\\b",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/Parse/PMFile.pm",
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
        index: 11860usize,
        id: "2b851c704988cd28",
        pattern: "^\\=(?:head|pod|item)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/Menlo/lib/Menlo/Builder/Static.pm",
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
        index: 7083usize,
        id: "26ca56d790a30ce0",
        pattern: "\\AMicrosoft\\.(?:HEVCVideoExtension|NET\\.Native|RawImageExtension)\\b",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/bundle/extensions/winget.rb",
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
        index: 6946usize,
        id: "deeaf421bea365f2",
        pattern: "\\A (?: open | close | read ) \\z",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/RegularExpressions/ProhibitFixedStringMatches.pm",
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
        index: 7086usize,
        id: "cf8678415db709e4",
        pattern: "\\AMicrosoft\\.(?:WindowsStore|WebMediaExtensions|WebpImageExtension|VP9VideoExtensions)\\b",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/bundle/extensions/winget.rb",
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
        index: 7085usize,
        id: "5b2356c904ff07a4",
        pattern: "\\AMicrosoft\\.(?:Services\\.Store\\.Engagement|StorePurchaseApp|UI\\.Xaml|VCLibs|WindowsAppRuntime)\\b",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/bundle/extensions/winget.rb",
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
        index: 7082usize,
        id: "e074b418948b33a6",
        pattern: "\\AMicrosoft\\.(?:AppInstaller|DesktopAppInstaller|DirectX|DotNet|Edge|EdgeWebView2Runtime|GameInput)\\b",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/bundle/extensions/winget.rb",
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
        index: 11224usize,
        id: "690ed9318ea90296",
        pattern: "^[[:alpha:]][[:alnum:]+-.]*://|^//",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/helpers/BaseUrl.php",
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
        index: 11008usize,
        id: "91ae864f654e17fb",
        pattern: "^[-a-z]+://|^(?:cid|data):|^//",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/actionview/lib/action_view/helpers/asset_url_helper.rb",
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
        index: 9324usize,
        id: "2c5426206bf1b75f",
        pattern: "^(?:x?t|inc|local|perl5|fatlib|_build)/",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/Menlo-Legacy/lib/Menlo/CLI/Compat.pm",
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
        index: 1030usize,
        id: "f67222465d94b9a4",
        pattern: "(?:^LG[\\-]?|^LGE[\\-/]?)([A-Za-z]+[0-9]+[A-Za-z]*)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 9283usize,
        id: "8d307311d136ec97",
        pattern: "^(?:https?|ssh|git)://",
        engine: "Perl Regexp",
        url: "https://github.com/tokuhirom/Minilla/blob/422453438178b3cbbd5a8b9146e586ad6c2e74c5/lib/Minilla/Project.pm",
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
        index: 9313usize,
        id: "1b36a7830f6d9631",
        pattern: "^(?:text/(?:plain|html)|message/rfc822)\\b",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/lib/RT/I18N.pm",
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
        index: 6989usize,
        id: "432c6f8f8c27a3e7",
        pattern: "\\A(?:0|(?:[1-9][0-9]*))\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/pops/patterns.rb",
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
        index: 9064usize,
        id: "607b927b7201744c",
        pattern: "^(?:0|-?[1-9][0-9]*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/nikic/PHP-Parser/blob/1aa08bf07171e5237490f05e9db648f50abfce0a/lib/PhpParser/ParserAbstract.php",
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
        index: 7255usize,
        id: "f0d4f527f3aff52d",
        pattern: "\\Ain:first|^f\\z",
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
        index: 9047usize,
        id: "34e95bb1ee227ef6",
        pattern: "^(?:---|\\.\\.\\.)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/CPAN/Meta/YAML.pm",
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
        index: 9123usize,
        id: "5d0eca94deb049bc",
        pattern: "^(?:Socket closed|Unexpected end)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/HTTP/Tiny.pm",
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
        index: 10313usize,
        id: "82a91403316fa685",
        pattern: "^--- |^diff ",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/gitweb/gitweb.perl",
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
        index: 7006usize,
        id: "97aee5296311c338",
        pattern: "\\A(?:testing|unstable)\\z",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/CPAN/Meta/Validator.pm",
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
        index: 7002usize,
        id: "9e2720528f4ec825",
        pattern: "\\A(?:foo|bar)\\z",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/RegularExpressions/ProhibitFixedStringMatches.pm",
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
        index: 9320usize,
        id: "0df6b6140333c063",
        pattern: "^(?:use|require)\\b",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/contrib/extension-convert.pl",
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
        index: 7001usize,
        id: "2b73a2be279e984b",
        pattern: "\\A(?:enum|set)\\b",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activerecord/lib/active_record/connection_adapters/mysql/schema_dumper.rb",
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
        index: 9105usize,
        id: "6a412f714f0cbe05",
        pattern: "^(?:From|X-Mass-Check-Id:) ",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/masses/mboxget",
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
        index: 9095usize,
        id: "76f43336565662a0",
        pattern: "^(?:Created|Updated) ",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-cvsimport.perl",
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
        index: 9097usize,
        id: "34988f6f5ebff84e",
        pattern: "^(?:DELETE|UPDATE|INSERT)",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Database/Statement/SqliteStatement.php",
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
        index: 7005usize,
        id: "e452aabd00664e05",
        pattern: "\\A(?:stable|testing|unstable)\\z",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/CPAN/Meta/Validator.pm",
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
        index: 9177usize,
        id: "f5876c028a58c295",
        pattern: "^(?:\\/\\* | \\* | \\*\\/| \\*)",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/build/replace_license_blocks",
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
        index: 9242usize,
        id: "92f093ebf749b8c3",
        pattern: "^(?:auto|cc|compose|always|never)",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-send-email.perl",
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
    fn setup_rust_33ace80a6e8e3518(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_33ACE80A6E8E3518,
        GROUP_NAME,
        "count_rust_end_data_33ace80a6e8e3518"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_33ace80a6e8e3518)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_33ace80a6e8e3518)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_33ace80a6e8e3518)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_33ace80a6e8e3518)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_33ace80a6e8e3518)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_33ace80a6e8e3518)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_33ace80a6e8e3518)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_33ace80a6e8e3518)]
    #[bench::space_run(args = (8usize), setup = setup_rust_33ace80a6e8e3518)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_33ace80a6e8e3518)]
    #[bench::alternating(args = (10usize), setup = setup_rust_33ace80a6e8e3518)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_33ace80a6e8e3518)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_33ace80a6e8e3518)]
    fn rust_33ace80a6e8e3518(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_33ace80a6e8e3518"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_33ace80a6e8e3518(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_33ACE80A6E8E3518,
        GROUP_NAME,
        "count_rust_end_data_33ace80a6e8e3518"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_33ace80a6e8e3518)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_33ace80a6e8e3518)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_33ace80a6e8e3518)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_33ace80a6e8e3518)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_33ace80a6e8e3518)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_33ace80a6e8e3518)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_33ace80a6e8e3518)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_33ace80a6e8e3518)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_33ace80a6e8e3518)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_33ace80a6e8e3518)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_33ace80a6e8e3518)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_33ace80a6e8e3518)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_33ace80a6e8e3518)]
    fn reference_33ace80a6e8e3518(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_33ace80a6e8e3518"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_23159602f3fe935e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_23159602F3FE935E, GROUP_NAME, "count_rust_a_z_23159602f3fe935e")]
    #[bench::empty(args = (0usize), setup = setup_rust_23159602f3fe935e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_23159602f3fe935e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_23159602f3fe935e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_23159602f3fe935e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_23159602f3fe935e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_23159602f3fe935e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_23159602f3fe935e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_23159602f3fe935e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_23159602f3fe935e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_23159602f3fe935e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_23159602f3fe935e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_23159602f3fe935e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_23159602f3fe935e)]
    fn rust_23159602f3fe935e(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_23159602f3fe935e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_23159602f3fe935e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_23159602F3FE935E,
        GROUP_NAME,
        "count_rust_a_z_23159602f3fe935e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_23159602f3fe935e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_23159602f3fe935e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_23159602f3fe935e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_23159602f3fe935e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_23159602f3fe935e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_23159602f3fe935e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_23159602f3fe935e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_23159602f3fe935e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_23159602f3fe935e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_23159602f3fe935e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_23159602f3fe935e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_23159602f3fe935e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_23159602f3fe935e)]
    fn reference_23159602f3fe935e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_23159602f3fe935e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_568e44905c846112(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_568E44905C846112,
        GROUP_NAME,
        "count_rust_awindows_feature_web_experie_568e44905c846112"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_568e44905c846112)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_568e44905c846112)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_568e44905c846112)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_568e44905c846112)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_568e44905c846112)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_568e44905c846112)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_568e44905c846112)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_568e44905c846112)]
    #[bench::space_run(args = (8usize), setup = setup_rust_568e44905c846112)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_568e44905c846112)]
    #[bench::alternating(args = (10usize), setup = setup_rust_568e44905c846112)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_568e44905c846112)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_568e44905c846112)]
    fn rust_568e44905c846112(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_568e44905c846112"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_568e44905c846112(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_568E44905C846112,
        GROUP_NAME,
        "count_rust_awindows_feature_web_experie_568e44905c846112"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_568e44905c846112)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_568e44905c846112)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_568e44905c846112)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_568e44905c846112)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_568e44905c846112)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_568e44905c846112)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_568e44905c846112)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_568e44905c846112)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_568e44905c846112)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_568e44905c846112)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_568e44905c846112)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_568e44905c846112)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_568e44905c846112)]
    fn reference_568e44905c846112(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_568e44905c846112"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b18cc0d0388a7a6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B18CC0D0388A7A6A,
        GROUP_NAME,
        "count_rust_end_data_b_b18cc0d0388a7a6a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b18cc0d0388a7a6a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b18cc0d0388a7a6a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b18cc0d0388a7a6a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b18cc0d0388a7a6a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b18cc0d0388a7a6a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b18cc0d0388a7a6a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b18cc0d0388a7a6a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b18cc0d0388a7a6a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b18cc0d0388a7a6a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b18cc0d0388a7a6a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b18cc0d0388a7a6a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b18cc0d0388a7a6a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b18cc0d0388a7a6a)]
    fn rust_b18cc0d0388a7a6a(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b18cc0d0388a7a6a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b18cc0d0388a7a6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B18CC0D0388A7A6A,
        GROUP_NAME,
        "count_rust_end_data_b_b18cc0d0388a7a6a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b18cc0d0388a7a6a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b18cc0d0388a7a6a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b18cc0d0388a7a6a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b18cc0d0388a7a6a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b18cc0d0388a7a6a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b18cc0d0388a7a6a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b18cc0d0388a7a6a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b18cc0d0388a7a6a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b18cc0d0388a7a6a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b18cc0d0388a7a6a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b18cc0d0388a7a6a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b18cc0d0388a7a6a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b18cc0d0388a7a6a)]
    fn reference_b18cc0d0388a7a6a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b18cc0d0388a7a6a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2b851c704988cd28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2B851C704988CD28,
        GROUP_NAME,
        "count_rust_head_pod_item_2b851c704988cd28"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2b851c704988cd28)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2b851c704988cd28)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2b851c704988cd28)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2b851c704988cd28)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2b851c704988cd28)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2b851c704988cd28)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2b851c704988cd28)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2b851c704988cd28)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2b851c704988cd28)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2b851c704988cd28)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2b851c704988cd28)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2b851c704988cd28)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2b851c704988cd28)]
    fn rust_2b851c704988cd28(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2b851c704988cd28"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2b851c704988cd28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2B851C704988CD28,
        GROUP_NAME,
        "count_rust_head_pod_item_2b851c704988cd28"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2b851c704988cd28)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2b851c704988cd28)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2b851c704988cd28)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2b851c704988cd28)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2b851c704988cd28)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2b851c704988cd28)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2b851c704988cd28)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2b851c704988cd28)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2b851c704988cd28)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2b851c704988cd28)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2b851c704988cd28)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2b851c704988cd28)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2b851c704988cd28)]
    fn reference_2b851c704988cd28(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2b851c704988cd28"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_26ca56d790a30ce0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_26CA56D790A30CE0,
        GROUP_NAME,
        "count_rust_amicrosoft_hevcvideoextensio_26ca56d790a30ce0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_26ca56d790a30ce0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_26ca56d790a30ce0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_26ca56d790a30ce0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_26ca56d790a30ce0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_26ca56d790a30ce0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_26ca56d790a30ce0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_26ca56d790a30ce0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_26ca56d790a30ce0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_26ca56d790a30ce0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_26ca56d790a30ce0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_26ca56d790a30ce0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_26ca56d790a30ce0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_26ca56d790a30ce0)]
    fn rust_26ca56d790a30ce0(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_26ca56d790a30ce0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_26ca56d790a30ce0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_26CA56D790A30CE0,
        GROUP_NAME,
        "count_rust_amicrosoft_hevcvideoextensio_26ca56d790a30ce0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_26ca56d790a30ce0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_26ca56d790a30ce0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_26ca56d790a30ce0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_26ca56d790a30ce0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_26ca56d790a30ce0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_26ca56d790a30ce0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_26ca56d790a30ce0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_26ca56d790a30ce0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_26ca56d790a30ce0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_26ca56d790a30ce0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_26ca56d790a30ce0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_26ca56d790a30ce0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_26ca56d790a30ce0)]
    fn reference_26ca56d790a30ce0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_26ca56d790a30ce0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_deeaf421bea365f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DEEAF421BEA365F2,
        GROUP_NAME,
        "count_rust_a_open_close_read_deeaf421bea365f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_deeaf421bea365f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_deeaf421bea365f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_deeaf421bea365f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_deeaf421bea365f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_deeaf421bea365f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_deeaf421bea365f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_deeaf421bea365f2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_deeaf421bea365f2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_deeaf421bea365f2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_deeaf421bea365f2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_deeaf421bea365f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_deeaf421bea365f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_deeaf421bea365f2)]
    fn rust_deeaf421bea365f2(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_deeaf421bea365f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_deeaf421bea365f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DEEAF421BEA365F2,
        GROUP_NAME,
        "count_rust_a_open_close_read_deeaf421bea365f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_deeaf421bea365f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_deeaf421bea365f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_deeaf421bea365f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_deeaf421bea365f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_deeaf421bea365f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_deeaf421bea365f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_deeaf421bea365f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_deeaf421bea365f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_deeaf421bea365f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_deeaf421bea365f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_deeaf421bea365f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_deeaf421bea365f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_deeaf421bea365f2)]
    fn reference_deeaf421bea365f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_deeaf421bea365f2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf8678415db709e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF8678415DB709E4,
        GROUP_NAME,
        "count_rust_amicrosoft_windowsstore_webm_cf8678415db709e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf8678415db709e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf8678415db709e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf8678415db709e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf8678415db709e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf8678415db709e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf8678415db709e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf8678415db709e4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf8678415db709e4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf8678415db709e4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf8678415db709e4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf8678415db709e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf8678415db709e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf8678415db709e4)]
    fn rust_cf8678415db709e4(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf8678415db709e4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf8678415db709e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF8678415DB709E4,
        GROUP_NAME,
        "count_rust_amicrosoft_windowsstore_webm_cf8678415db709e4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf8678415db709e4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf8678415db709e4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf8678415db709e4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf8678415db709e4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf8678415db709e4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf8678415db709e4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf8678415db709e4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf8678415db709e4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf8678415db709e4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf8678415db709e4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf8678415db709e4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf8678415db709e4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf8678415db709e4)]
    fn reference_cf8678415db709e4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf8678415db709e4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5b2356c904ff07a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5B2356C904FF07A4,
        GROUP_NAME,
        "count_rust_amicrosoft_services_store_en_5b2356c904ff07a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5b2356c904ff07a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5b2356c904ff07a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5b2356c904ff07a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5b2356c904ff07a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5b2356c904ff07a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5b2356c904ff07a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5b2356c904ff07a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5b2356c904ff07a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5b2356c904ff07a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5b2356c904ff07a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5b2356c904ff07a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5b2356c904ff07a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5b2356c904ff07a4)]
    fn rust_5b2356c904ff07a4(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5b2356c904ff07a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5b2356c904ff07a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5B2356C904FF07A4,
        GROUP_NAME,
        "count_rust_amicrosoft_services_store_en_5b2356c904ff07a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5b2356c904ff07a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5b2356c904ff07a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5b2356c904ff07a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5b2356c904ff07a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5b2356c904ff07a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5b2356c904ff07a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5b2356c904ff07a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5b2356c904ff07a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5b2356c904ff07a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5b2356c904ff07a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5b2356c904ff07a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5b2356c904ff07a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5b2356c904ff07a4)]
    fn reference_5b2356c904ff07a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5b2356c904ff07a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e074b418948b33a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E074B418948B33A6,
        GROUP_NAME,
        "count_rust_amicrosoft_appinstaller_desk_e074b418948b33a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e074b418948b33a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e074b418948b33a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e074b418948b33a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e074b418948b33a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e074b418948b33a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e074b418948b33a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e074b418948b33a6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e074b418948b33a6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e074b418948b33a6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e074b418948b33a6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e074b418948b33a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e074b418948b33a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e074b418948b33a6)]
    fn rust_e074b418948b33a6(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e074b418948b33a6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e074b418948b33a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E074B418948B33A6,
        GROUP_NAME,
        "count_rust_amicrosoft_appinstaller_desk_e074b418948b33a6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e074b418948b33a6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e074b418948b33a6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e074b418948b33a6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e074b418948b33a6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e074b418948b33a6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e074b418948b33a6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e074b418948b33a6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e074b418948b33a6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e074b418948b33a6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e074b418948b33a6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e074b418948b33a6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e074b418948b33a6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e074b418948b33a6)]
    fn reference_e074b418948b33a6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e074b418948b33a6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_690ed9318ea90296(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_690ED9318EA90296,
        GROUP_NAME,
        "count_rust_alpha_alnum_690ed9318ea90296"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_690ed9318ea90296)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_690ed9318ea90296)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_690ed9318ea90296)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_690ed9318ea90296)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_690ed9318ea90296)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_690ed9318ea90296)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_690ed9318ea90296)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_690ed9318ea90296)]
    #[bench::space_run(args = (8usize), setup = setup_rust_690ed9318ea90296)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_690ed9318ea90296)]
    #[bench::alternating(args = (10usize), setup = setup_rust_690ed9318ea90296)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_690ed9318ea90296)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_690ed9318ea90296)]
    fn rust_690ed9318ea90296(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_690ed9318ea90296"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_690ed9318ea90296(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_690ED9318EA90296,
        GROUP_NAME,
        "count_rust_alpha_alnum_690ed9318ea90296"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_690ed9318ea90296)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_690ed9318ea90296)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_690ed9318ea90296)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_690ed9318ea90296)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_690ed9318ea90296)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_690ed9318ea90296)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_690ed9318ea90296)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_690ed9318ea90296)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_690ed9318ea90296)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_690ed9318ea90296)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_690ed9318ea90296)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_690ed9318ea90296)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_690ed9318ea90296)]
    fn reference_690ed9318ea90296(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_690ed9318ea90296"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_91ae864f654e17fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_91AE864F654E17FB,
        GROUP_NAME,
        "count_rust_a_z_cid_data_91ae864f654e17fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_91ae864f654e17fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_91ae864f654e17fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_91ae864f654e17fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_91ae864f654e17fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_91ae864f654e17fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_91ae864f654e17fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_91ae864f654e17fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_91ae864f654e17fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_91ae864f654e17fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_91ae864f654e17fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_91ae864f654e17fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_91ae864f654e17fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_91ae864f654e17fb)]
    fn rust_91ae864f654e17fb(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_91ae864f654e17fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_91ae864f654e17fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_91AE864F654E17FB,
        GROUP_NAME,
        "count_rust_a_z_cid_data_91ae864f654e17fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_91ae864f654e17fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_91ae864f654e17fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_91ae864f654e17fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_91ae864f654e17fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_91ae864f654e17fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_91ae864f654e17fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_91ae864f654e17fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_91ae864f654e17fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_91ae864f654e17fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_91ae864f654e17fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_91ae864f654e17fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_91ae864f654e17fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_91ae864f654e17fb)]
    fn reference_91ae864f654e17fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_91ae864f654e17fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2c5426206bf1b75f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2C5426206BF1B75F,
        GROUP_NAME,
        "count_rust_x_t_inc_local_2c5426206bf1b75f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2c5426206bf1b75f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2c5426206bf1b75f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2c5426206bf1b75f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2c5426206bf1b75f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2c5426206bf1b75f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2c5426206bf1b75f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2c5426206bf1b75f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2c5426206bf1b75f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2c5426206bf1b75f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2c5426206bf1b75f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2c5426206bf1b75f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2c5426206bf1b75f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2c5426206bf1b75f)]
    fn rust_2c5426206bf1b75f(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2c5426206bf1b75f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2c5426206bf1b75f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2C5426206BF1B75F,
        GROUP_NAME,
        "count_rust_x_t_inc_local_2c5426206bf1b75f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2c5426206bf1b75f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2c5426206bf1b75f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2c5426206bf1b75f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2c5426206bf1b75f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2c5426206bf1b75f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2c5426206bf1b75f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2c5426206bf1b75f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2c5426206bf1b75f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2c5426206bf1b75f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2c5426206bf1b75f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2c5426206bf1b75f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2c5426206bf1b75f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2c5426206bf1b75f)]
    fn reference_2c5426206bf1b75f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2c5426206bf1b75f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f67222465d94b9a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F67222465D94B9A4,
        GROUP_NAME,
        "count_rust_lg_lge_a_za_f67222465d94b9a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f67222465d94b9a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f67222465d94b9a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f67222465d94b9a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f67222465d94b9a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f67222465d94b9a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f67222465d94b9a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f67222465d94b9a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f67222465d94b9a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f67222465d94b9a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f67222465d94b9a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f67222465d94b9a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f67222465d94b9a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f67222465d94b9a4)]
    fn rust_f67222465d94b9a4(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f67222465d94b9a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f67222465d94b9a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F67222465D94B9A4,
        GROUP_NAME,
        "count_rust_lg_lge_a_za_f67222465d94b9a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f67222465d94b9a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f67222465d94b9a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f67222465d94b9a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f67222465d94b9a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f67222465d94b9a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f67222465d94b9a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f67222465d94b9a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f67222465d94b9a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f67222465d94b9a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f67222465d94b9a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f67222465d94b9a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f67222465d94b9a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f67222465d94b9a4)]
    fn reference_f67222465d94b9a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f67222465d94b9a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8d307311d136ec97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8D307311D136EC97,
        GROUP_NAME,
        "count_rust_https_ssh_git_8d307311d136ec97"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8d307311d136ec97)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8d307311d136ec97)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8d307311d136ec97)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8d307311d136ec97)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8d307311d136ec97)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8d307311d136ec97)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8d307311d136ec97)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8d307311d136ec97)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8d307311d136ec97)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8d307311d136ec97)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8d307311d136ec97)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8d307311d136ec97)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8d307311d136ec97)]
    fn rust_8d307311d136ec97(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8d307311d136ec97"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8d307311d136ec97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8D307311D136EC97,
        GROUP_NAME,
        "count_rust_https_ssh_git_8d307311d136ec97"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8d307311d136ec97)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8d307311d136ec97)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8d307311d136ec97)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8d307311d136ec97)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8d307311d136ec97)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8d307311d136ec97)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8d307311d136ec97)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8d307311d136ec97)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8d307311d136ec97)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8d307311d136ec97)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8d307311d136ec97)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8d307311d136ec97)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8d307311d136ec97)]
    fn reference_8d307311d136ec97(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8d307311d136ec97"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b36a7830f6d9631(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B36A7830F6D9631,
        GROUP_NAME,
        "count_rust_text_plain_html_message_1b36a7830f6d9631"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b36a7830f6d9631)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b36a7830f6d9631)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b36a7830f6d9631)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b36a7830f6d9631)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b36a7830f6d9631)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b36a7830f6d9631)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b36a7830f6d9631)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b36a7830f6d9631)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b36a7830f6d9631)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b36a7830f6d9631)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b36a7830f6d9631)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b36a7830f6d9631)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b36a7830f6d9631)]
    fn rust_1b36a7830f6d9631(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b36a7830f6d9631"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b36a7830f6d9631(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B36A7830F6D9631,
        GROUP_NAME,
        "count_rust_text_plain_html_message_1b36a7830f6d9631"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b36a7830f6d9631)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b36a7830f6d9631)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b36a7830f6d9631)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b36a7830f6d9631)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b36a7830f6d9631)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b36a7830f6d9631)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b36a7830f6d9631)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b36a7830f6d9631)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b36a7830f6d9631)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b36a7830f6d9631)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b36a7830f6d9631)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b36a7830f6d9631)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b36a7830f6d9631)]
    fn reference_1b36a7830f6d9631(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b36a7830f6d9631"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_432c6f8f8c27a3e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_432C6F8F8C27A3E7,
        GROUP_NAME,
        "count_rust_a_0_1_9_432c6f8f8c27a3e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_432c6f8f8c27a3e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_432c6f8f8c27a3e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_432c6f8f8c27a3e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_432c6f8f8c27a3e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_432c6f8f8c27a3e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_432c6f8f8c27a3e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_432c6f8f8c27a3e7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_432c6f8f8c27a3e7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_432c6f8f8c27a3e7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_432c6f8f8c27a3e7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_432c6f8f8c27a3e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_432c6f8f8c27a3e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_432c6f8f8c27a3e7)]
    fn rust_432c6f8f8c27a3e7(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_432c6f8f8c27a3e7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_432c6f8f8c27a3e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_432C6F8F8C27A3E7,
        GROUP_NAME,
        "count_rust_a_0_1_9_432c6f8f8c27a3e7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_432c6f8f8c27a3e7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_432c6f8f8c27a3e7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_432c6f8f8c27a3e7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_432c6f8f8c27a3e7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_432c6f8f8c27a3e7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_432c6f8f8c27a3e7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_432c6f8f8c27a3e7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_432c6f8f8c27a3e7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_432c6f8f8c27a3e7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_432c6f8f8c27a3e7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_432c6f8f8c27a3e7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_432c6f8f8c27a3e7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_432c6f8f8c27a3e7)]
    fn reference_432c6f8f8c27a3e7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_432c6f8f8c27a3e7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_607b927b7201744c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_607B927B7201744C,
        GROUP_NAME,
        "count_pcre_0_1_9_0_607b927b7201744c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_607b927b7201744c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_607b927b7201744c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_607b927b7201744c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_607b927b7201744c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_607b927b7201744c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_607b927b7201744c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_607b927b7201744c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_607b927b7201744c)]
    #[bench::space_run(args = (8usize), setup = setup_native_607b927b7201744c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_607b927b7201744c)]
    #[bench::alternating(args = (10usize), setup = setup_native_607b927b7201744c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_607b927b7201744c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_607b927b7201744c)]
    fn native_607b927b7201744c(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_607b927b7201744c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_607b927b7201744c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_607B927B7201744C,
        GROUP_NAME,
        "count_rust_0_1_9_0_607b927b7201744c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_607b927b7201744c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_607b927b7201744c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_607b927b7201744c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_607b927b7201744c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_607b927b7201744c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_607b927b7201744c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_607b927b7201744c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_607b927b7201744c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_607b927b7201744c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_607b927b7201744c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_607b927b7201744c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_607b927b7201744c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_607b927b7201744c)]
    fn rust_607b927b7201744c(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_607b927b7201744c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_607b927b7201744c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_607B927B7201744C,
        GROUP_NAME,
        "count_rust_0_1_9_0_607b927b7201744c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_607b927b7201744c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_607b927b7201744c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_607b927b7201744c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_607b927b7201744c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_607b927b7201744c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_607b927b7201744c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_607b927b7201744c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_607b927b7201744c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_607b927b7201744c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_607b927b7201744c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_607b927b7201744c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_607b927b7201744c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_607b927b7201744c)]
    fn reference_607b927b7201744c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_607b927b7201744c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f0d4f527f3aff52d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F0D4F527F3AFF52D,
        GROUP_NAME,
        "count_rust_ain_first_f_z_f0d4f527f3aff52d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f0d4f527f3aff52d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f0d4f527f3aff52d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f0d4f527f3aff52d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f0d4f527f3aff52d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f0d4f527f3aff52d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f0d4f527f3aff52d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f0d4f527f3aff52d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f0d4f527f3aff52d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f0d4f527f3aff52d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f0d4f527f3aff52d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f0d4f527f3aff52d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f0d4f527f3aff52d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f0d4f527f3aff52d)]
    fn rust_f0d4f527f3aff52d(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f0d4f527f3aff52d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f0d4f527f3aff52d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F0D4F527F3AFF52D,
        GROUP_NAME,
        "count_rust_ain_first_f_z_f0d4f527f3aff52d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f0d4f527f3aff52d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f0d4f527f3aff52d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f0d4f527f3aff52d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f0d4f527f3aff52d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f0d4f527f3aff52d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f0d4f527f3aff52d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f0d4f527f3aff52d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f0d4f527f3aff52d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f0d4f527f3aff52d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f0d4f527f3aff52d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f0d4f527f3aff52d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f0d4f527f3aff52d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f0d4f527f3aff52d)]
    fn reference_f0d4f527f3aff52d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f0d4f527f3aff52d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_34e95bb1ee227ef6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_34E95BB1EE227EF6,
        GROUP_NAME,
        "count_rust_pattern_34e95bb1ee227ef6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_34e95bb1ee227ef6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_34e95bb1ee227ef6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_34e95bb1ee227ef6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_34e95bb1ee227ef6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_34e95bb1ee227ef6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_34e95bb1ee227ef6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_34e95bb1ee227ef6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_34e95bb1ee227ef6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_34e95bb1ee227ef6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_34e95bb1ee227ef6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_34e95bb1ee227ef6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_34e95bb1ee227ef6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_34e95bb1ee227ef6)]
    fn rust_34e95bb1ee227ef6(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_34e95bb1ee227ef6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34e95bb1ee227ef6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34E95BB1EE227EF6,
        GROUP_NAME,
        "count_rust_pattern_34e95bb1ee227ef6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34e95bb1ee227ef6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34e95bb1ee227ef6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34e95bb1ee227ef6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34e95bb1ee227ef6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34e95bb1ee227ef6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34e95bb1ee227ef6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34e95bb1ee227ef6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34e95bb1ee227ef6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34e95bb1ee227ef6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34e95bb1ee227ef6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34e95bb1ee227ef6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34e95bb1ee227ef6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34e95bb1ee227ef6)]
    fn reference_34e95bb1ee227ef6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34e95bb1ee227ef6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5d0eca94deb049bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5D0ECA94DEB049BC,
        GROUP_NAME,
        "count_rust_socket_closed_unexpected_end_5d0eca94deb049bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5d0eca94deb049bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5d0eca94deb049bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5d0eca94deb049bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5d0eca94deb049bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5d0eca94deb049bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5d0eca94deb049bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5d0eca94deb049bc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5d0eca94deb049bc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5d0eca94deb049bc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5d0eca94deb049bc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5d0eca94deb049bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5d0eca94deb049bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5d0eca94deb049bc)]
    fn rust_5d0eca94deb049bc(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5d0eca94deb049bc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5d0eca94deb049bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5D0ECA94DEB049BC,
        GROUP_NAME,
        "count_rust_socket_closed_unexpected_end_5d0eca94deb049bc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5d0eca94deb049bc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5d0eca94deb049bc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5d0eca94deb049bc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5d0eca94deb049bc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5d0eca94deb049bc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5d0eca94deb049bc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5d0eca94deb049bc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5d0eca94deb049bc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5d0eca94deb049bc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5d0eca94deb049bc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5d0eca94deb049bc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5d0eca94deb049bc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5d0eca94deb049bc)]
    fn reference_5d0eca94deb049bc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5d0eca94deb049bc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_82a91403316fa685(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_82A91403316FA685, GROUP_NAME, "count_rust_diff_82a91403316fa685")]
    #[bench::empty(args = (0usize), setup = setup_rust_82a91403316fa685)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_82a91403316fa685)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_82a91403316fa685)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_82a91403316fa685)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_82a91403316fa685)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_82a91403316fa685)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_82a91403316fa685)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_82a91403316fa685)]
    #[bench::space_run(args = (8usize), setup = setup_rust_82a91403316fa685)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_82a91403316fa685)]
    #[bench::alternating(args = (10usize), setup = setup_rust_82a91403316fa685)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_82a91403316fa685)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_82a91403316fa685)]
    fn rust_82a91403316fa685(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_82a91403316fa685"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_82a91403316fa685(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_82A91403316FA685,
        GROUP_NAME,
        "count_rust_diff_82a91403316fa685"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_82a91403316fa685)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_82a91403316fa685)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_82a91403316fa685)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_82a91403316fa685)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_82a91403316fa685)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_82a91403316fa685)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_82a91403316fa685)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_82a91403316fa685)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_82a91403316fa685)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_82a91403316fa685)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_82a91403316fa685)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_82a91403316fa685)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_82a91403316fa685)]
    fn reference_82a91403316fa685(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_82a91403316fa685"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_97aee5296311c338(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_97AEE5296311C338,
        GROUP_NAME,
        "count_rust_a_testing_unstable_z_97aee5296311c338"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_97aee5296311c338)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_97aee5296311c338)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_97aee5296311c338)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_97aee5296311c338)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_97aee5296311c338)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_97aee5296311c338)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_97aee5296311c338)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_97aee5296311c338)]
    #[bench::space_run(args = (8usize), setup = setup_rust_97aee5296311c338)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_97aee5296311c338)]
    #[bench::alternating(args = (10usize), setup = setup_rust_97aee5296311c338)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_97aee5296311c338)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_97aee5296311c338)]
    fn rust_97aee5296311c338(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_97aee5296311c338"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_97aee5296311c338(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_97AEE5296311C338,
        GROUP_NAME,
        "count_rust_a_testing_unstable_z_97aee5296311c338"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_97aee5296311c338)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_97aee5296311c338)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_97aee5296311c338)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_97aee5296311c338)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_97aee5296311c338)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_97aee5296311c338)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_97aee5296311c338)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_97aee5296311c338)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_97aee5296311c338)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_97aee5296311c338)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_97aee5296311c338)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_97aee5296311c338)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_97aee5296311c338)]
    fn reference_97aee5296311c338(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_97aee5296311c338"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9e2720528f4ec825(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9E2720528F4EC825,
        GROUP_NAME,
        "count_rust_a_foo_bar_z_9e2720528f4ec825"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9e2720528f4ec825)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9e2720528f4ec825)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9e2720528f4ec825)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9e2720528f4ec825)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9e2720528f4ec825)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9e2720528f4ec825)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9e2720528f4ec825)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9e2720528f4ec825)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9e2720528f4ec825)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9e2720528f4ec825)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9e2720528f4ec825)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9e2720528f4ec825)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9e2720528f4ec825)]
    fn rust_9e2720528f4ec825(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9e2720528f4ec825"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9e2720528f4ec825(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9E2720528F4EC825,
        GROUP_NAME,
        "count_rust_a_foo_bar_z_9e2720528f4ec825"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9e2720528f4ec825)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9e2720528f4ec825)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9e2720528f4ec825)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9e2720528f4ec825)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9e2720528f4ec825)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9e2720528f4ec825)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9e2720528f4ec825)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9e2720528f4ec825)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9e2720528f4ec825)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9e2720528f4ec825)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9e2720528f4ec825)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9e2720528f4ec825)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9e2720528f4ec825)]
    fn reference_9e2720528f4ec825(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9e2720528f4ec825"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0df6b6140333c063(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0DF6B6140333C063,
        GROUP_NAME,
        "count_rust_use_require_b_0df6b6140333c063"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0df6b6140333c063)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0df6b6140333c063)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0df6b6140333c063)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0df6b6140333c063)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0df6b6140333c063)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0df6b6140333c063)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0df6b6140333c063)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0df6b6140333c063)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0df6b6140333c063)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0df6b6140333c063)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0df6b6140333c063)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0df6b6140333c063)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0df6b6140333c063)]
    fn rust_0df6b6140333c063(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0df6b6140333c063"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0df6b6140333c063(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0DF6B6140333C063,
        GROUP_NAME,
        "count_rust_use_require_b_0df6b6140333c063"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0df6b6140333c063)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0df6b6140333c063)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0df6b6140333c063)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0df6b6140333c063)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0df6b6140333c063)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0df6b6140333c063)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0df6b6140333c063)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0df6b6140333c063)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0df6b6140333c063)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0df6b6140333c063)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0df6b6140333c063)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0df6b6140333c063)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0df6b6140333c063)]
    fn reference_0df6b6140333c063(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0df6b6140333c063"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2b73a2be279e984b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2B73A2BE279E984B,
        GROUP_NAME,
        "count_rust_a_enum_set_b_2b73a2be279e984b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2b73a2be279e984b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2b73a2be279e984b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2b73a2be279e984b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2b73a2be279e984b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2b73a2be279e984b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2b73a2be279e984b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2b73a2be279e984b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2b73a2be279e984b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2b73a2be279e984b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2b73a2be279e984b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2b73a2be279e984b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2b73a2be279e984b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2b73a2be279e984b)]
    fn rust_2b73a2be279e984b(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2b73a2be279e984b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2b73a2be279e984b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2B73A2BE279E984B,
        GROUP_NAME,
        "count_rust_a_enum_set_b_2b73a2be279e984b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2b73a2be279e984b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2b73a2be279e984b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2b73a2be279e984b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2b73a2be279e984b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2b73a2be279e984b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2b73a2be279e984b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2b73a2be279e984b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2b73a2be279e984b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2b73a2be279e984b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2b73a2be279e984b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2b73a2be279e984b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2b73a2be279e984b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2b73a2be279e984b)]
    fn reference_2b73a2be279e984b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2b73a2be279e984b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a412f714f0cbe05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6A412F714F0CBE05,
        GROUP_NAME,
        "count_rust_from_x_mass_check_6a412f714f0cbe05"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6a412f714f0cbe05)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a412f714f0cbe05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a412f714f0cbe05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a412f714f0cbe05)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a412f714f0cbe05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a412f714f0cbe05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a412f714f0cbe05)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a412f714f0cbe05)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a412f714f0cbe05)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a412f714f0cbe05)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a412f714f0cbe05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a412f714f0cbe05)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a412f714f0cbe05)]
    fn rust_6a412f714f0cbe05(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a412f714f0cbe05"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a412f714f0cbe05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A412F714F0CBE05,
        GROUP_NAME,
        "count_rust_from_x_mass_check_6a412f714f0cbe05"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a412f714f0cbe05)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a412f714f0cbe05)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a412f714f0cbe05)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a412f714f0cbe05)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a412f714f0cbe05)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a412f714f0cbe05)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a412f714f0cbe05)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a412f714f0cbe05)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a412f714f0cbe05)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a412f714f0cbe05)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a412f714f0cbe05)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a412f714f0cbe05)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a412f714f0cbe05)]
    fn reference_6a412f714f0cbe05(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a412f714f0cbe05"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_76f43336565662a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_76F43336565662A0,
        GROUP_NAME,
        "count_rust_created_updated_76f43336565662a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_76f43336565662a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_76f43336565662a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_76f43336565662a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_76f43336565662a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_76f43336565662a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_76f43336565662a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_76f43336565662a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_76f43336565662a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_76f43336565662a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_76f43336565662a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_76f43336565662a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_76f43336565662a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_76f43336565662a0)]
    fn rust_76f43336565662a0(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_76f43336565662a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_76f43336565662a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_76F43336565662A0,
        GROUP_NAME,
        "count_rust_created_updated_76f43336565662a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_76f43336565662a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_76f43336565662a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_76f43336565662a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_76f43336565662a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_76f43336565662a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_76f43336565662a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_76f43336565662a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_76f43336565662a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_76f43336565662a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_76f43336565662a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_76f43336565662a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_76f43336565662a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_76f43336565662a0)]
    fn reference_76f43336565662a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_76f43336565662a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_34988f6f5ebff84e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_34988F6F5EBFF84E,
        GROUP_NAME,
        "count_rust_delete_update_insert_34988f6f5ebff84e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_34988f6f5ebff84e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_34988f6f5ebff84e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_34988f6f5ebff84e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_34988f6f5ebff84e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_34988f6f5ebff84e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_34988f6f5ebff84e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_34988f6f5ebff84e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_34988f6f5ebff84e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_34988f6f5ebff84e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_34988f6f5ebff84e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_34988f6f5ebff84e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_34988f6f5ebff84e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_34988f6f5ebff84e)]
    fn rust_34988f6f5ebff84e(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_34988f6f5ebff84e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34988f6f5ebff84e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34988F6F5EBFF84E,
        GROUP_NAME,
        "count_rust_delete_update_insert_34988f6f5ebff84e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34988f6f5ebff84e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34988f6f5ebff84e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34988f6f5ebff84e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34988f6f5ebff84e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34988f6f5ebff84e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34988f6f5ebff84e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34988f6f5ebff84e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34988f6f5ebff84e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34988f6f5ebff84e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34988f6f5ebff84e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34988f6f5ebff84e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34988f6f5ebff84e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34988f6f5ebff84e)]
    fn reference_34988f6f5ebff84e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34988f6f5ebff84e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e452aabd00664e05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E452AABD00664E05,
        GROUP_NAME,
        "count_rust_a_stable_testing_unstable_e452aabd00664e05"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e452aabd00664e05)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e452aabd00664e05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e452aabd00664e05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e452aabd00664e05)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e452aabd00664e05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e452aabd00664e05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e452aabd00664e05)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e452aabd00664e05)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e452aabd00664e05)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e452aabd00664e05)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e452aabd00664e05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e452aabd00664e05)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e452aabd00664e05)]
    fn rust_e452aabd00664e05(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e452aabd00664e05"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e452aabd00664e05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E452AABD00664E05,
        GROUP_NAME,
        "count_rust_a_stable_testing_unstable_e452aabd00664e05"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e452aabd00664e05)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e452aabd00664e05)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e452aabd00664e05)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e452aabd00664e05)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e452aabd00664e05)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e452aabd00664e05)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e452aabd00664e05)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e452aabd00664e05)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e452aabd00664e05)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e452aabd00664e05)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e452aabd00664e05)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e452aabd00664e05)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e452aabd00664e05)]
    fn reference_e452aabd00664e05(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e452aabd00664e05"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f5876c028a58c295(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F5876C028A58C295,
        GROUP_NAME,
        "count_rust_pattern_f5876c028a58c295"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f5876c028a58c295)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f5876c028a58c295)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f5876c028a58c295)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f5876c028a58c295)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f5876c028a58c295)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f5876c028a58c295)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f5876c028a58c295)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f5876c028a58c295)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f5876c028a58c295)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f5876c028a58c295)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f5876c028a58c295)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f5876c028a58c295)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f5876c028a58c295)]
    fn rust_f5876c028a58c295(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f5876c028a58c295"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f5876c028a58c295(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F5876C028A58C295,
        GROUP_NAME,
        "count_rust_pattern_f5876c028a58c295"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f5876c028a58c295)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f5876c028a58c295)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f5876c028a58c295)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f5876c028a58c295)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f5876c028a58c295)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f5876c028a58c295)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f5876c028a58c295)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f5876c028a58c295)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f5876c028a58c295)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f5876c028a58c295)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f5876c028a58c295)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f5876c028a58c295)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f5876c028a58c295)]
    fn reference_f5876c028a58c295(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f5876c028a58c295"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_92f093ebf749b8c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_92F093EBF749B8C3,
        GROUP_NAME,
        "count_rust_auto_cc_compose_always_92f093ebf749b8c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_92f093ebf749b8c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_92f093ebf749b8c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_92f093ebf749b8c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_92f093ebf749b8c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_92f093ebf749b8c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_92f093ebf749b8c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_92f093ebf749b8c3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_92f093ebf749b8c3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_92f093ebf749b8c3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_92f093ebf749b8c3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_92f093ebf749b8c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_92f093ebf749b8c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_92f093ebf749b8c3)]
    fn rust_92f093ebf749b8c3(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_92f093ebf749b8c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_92f093ebf749b8c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_92F093EBF749B8C3,
        GROUP_NAME,
        "count_rust_auto_cc_compose_always_92f093ebf749b8c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_92f093ebf749b8c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_92f093ebf749b8c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_92f093ebf749b8c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_92f093ebf749b8c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_92f093ebf749b8c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_92f093ebf749b8c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_92f093ebf749b8c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_92f093ebf749b8c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_92f093ebf749b8c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_92f093ebf749b8c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_92f093ebf749b8c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_92f093ebf749b8c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_92f093ebf749b8c3)]
    fn reference_92f093ebf749b8c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_92f093ebf749b8c3"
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
                criterion::BenchmarkId::new(RUST_33ACE80A6E8E3518.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_33ace80a6e8e3518(regime);
                    bencher.iter(|| rust_33ace80a6e8e3518(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_33ACE80A6E8E3518.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_33ace80a6e8e3518(regime);
                    bencher.iter(|| reference_33ace80a6e8e3518(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_23159602F3FE935E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_23159602f3fe935e(regime);
                    bencher.iter(|| rust_23159602f3fe935e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_23159602F3FE935E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_23159602f3fe935e(regime);
                    bencher.iter(|| reference_23159602f3fe935e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_568E44905C846112.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_568e44905c846112(regime);
                    bencher.iter(|| rust_568e44905c846112(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_568E44905C846112.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_568e44905c846112(regime);
                    bencher.iter(|| reference_568e44905c846112(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B18CC0D0388A7A6A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b18cc0d0388a7a6a(regime);
                    bencher.iter(|| rust_b18cc0d0388a7a6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B18CC0D0388A7A6A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b18cc0d0388a7a6a(regime);
                    bencher.iter(|| reference_b18cc0d0388a7a6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2B851C704988CD28.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2b851c704988cd28(regime);
                    bencher.iter(|| rust_2b851c704988cd28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2B851C704988CD28.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2b851c704988cd28(regime);
                    bencher.iter(|| reference_2b851c704988cd28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_26CA56D790A30CE0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_26ca56d790a30ce0(regime);
                    bencher.iter(|| rust_26ca56d790a30ce0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_26CA56D790A30CE0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_26ca56d790a30ce0(regime);
                    bencher.iter(|| reference_26ca56d790a30ce0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DEEAF421BEA365F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_deeaf421bea365f2(regime);
                    bencher.iter(|| rust_deeaf421bea365f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DEEAF421BEA365F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_deeaf421bea365f2(regime);
                    bencher.iter(|| reference_deeaf421bea365f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF8678415DB709E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf8678415db709e4(regime);
                    bencher.iter(|| rust_cf8678415db709e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF8678415DB709E4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf8678415db709e4(regime);
                    bencher.iter(|| reference_cf8678415db709e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5B2356C904FF07A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5b2356c904ff07a4(regime);
                    bencher.iter(|| rust_5b2356c904ff07a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5B2356C904FF07A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5b2356c904ff07a4(regime);
                    bencher.iter(|| reference_5b2356c904ff07a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E074B418948B33A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e074b418948b33a6(regime);
                    bencher.iter(|| rust_e074b418948b33a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E074B418948B33A6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e074b418948b33a6(regime);
                    bencher.iter(|| reference_e074b418948b33a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_690ED9318EA90296.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_690ed9318ea90296(regime);
                    bencher.iter(|| rust_690ed9318ea90296(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_690ED9318EA90296.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_690ed9318ea90296(regime);
                    bencher.iter(|| reference_690ed9318ea90296(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_91AE864F654E17FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_91ae864f654e17fb(regime);
                    bencher.iter(|| rust_91ae864f654e17fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_91AE864F654E17FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_91ae864f654e17fb(regime);
                    bencher.iter(|| reference_91ae864f654e17fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2C5426206BF1B75F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2c5426206bf1b75f(regime);
                    bencher.iter(|| rust_2c5426206bf1b75f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2C5426206BF1B75F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2c5426206bf1b75f(regime);
                    bencher.iter(|| reference_2c5426206bf1b75f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F67222465D94B9A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f67222465d94b9a4(regime);
                    bencher.iter(|| rust_f67222465d94b9a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F67222465D94B9A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f67222465d94b9a4(regime);
                    bencher.iter(|| reference_f67222465d94b9a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8D307311D136EC97.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8d307311d136ec97(regime);
                    bencher.iter(|| rust_8d307311d136ec97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8D307311D136EC97.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8d307311d136ec97(regime);
                    bencher.iter(|| reference_8d307311d136ec97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B36A7830F6D9631.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b36a7830f6d9631(regime);
                    bencher.iter(|| rust_1b36a7830f6d9631(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B36A7830F6D9631.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b36a7830f6d9631(regime);
                    bencher.iter(|| reference_1b36a7830f6d9631(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_432C6F8F8C27A3E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_432c6f8f8c27a3e7(regime);
                    bencher.iter(|| rust_432c6f8f8c27a3e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_432C6F8F8C27A3E7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_432c6f8f8c27a3e7(regime);
                    bencher.iter(|| reference_432c6f8f8c27a3e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_607B927B7201744C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_607b927b7201744c(regime);
                    bencher.iter(|| native_607b927b7201744c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_607B927B7201744C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_607b927b7201744c(regime);
                    bencher.iter(|| rust_607b927b7201744c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_607B927B7201744C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_607b927b7201744c(regime);
                    bencher.iter(|| reference_607b927b7201744c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F0D4F527F3AFF52D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f0d4f527f3aff52d(regime);
                    bencher.iter(|| rust_f0d4f527f3aff52d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F0D4F527F3AFF52D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f0d4f527f3aff52d(regime);
                    bencher.iter(|| reference_f0d4f527f3aff52d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_34E95BB1EE227EF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_34e95bb1ee227ef6(regime);
                    bencher.iter(|| rust_34e95bb1ee227ef6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34E95BB1EE227EF6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34e95bb1ee227ef6(regime);
                    bencher.iter(|| reference_34e95bb1ee227ef6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5D0ECA94DEB049BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5d0eca94deb049bc(regime);
                    bencher.iter(|| rust_5d0eca94deb049bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5D0ECA94DEB049BC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5d0eca94deb049bc(regime);
                    bencher.iter(|| reference_5d0eca94deb049bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_82A91403316FA685.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_82a91403316fa685(regime);
                    bencher.iter(|| rust_82a91403316fa685(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_82A91403316FA685.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_82a91403316fa685(regime);
                    bencher.iter(|| reference_82a91403316fa685(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_97AEE5296311C338.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_97aee5296311c338(regime);
                    bencher.iter(|| rust_97aee5296311c338(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_97AEE5296311C338.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_97aee5296311c338(regime);
                    bencher.iter(|| reference_97aee5296311c338(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9E2720528F4EC825.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9e2720528f4ec825(regime);
                    bencher.iter(|| rust_9e2720528f4ec825(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9E2720528F4EC825.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9e2720528f4ec825(regime);
                    bencher.iter(|| reference_9e2720528f4ec825(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0DF6B6140333C063.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0df6b6140333c063(regime);
                    bencher.iter(|| rust_0df6b6140333c063(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0DF6B6140333C063.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0df6b6140333c063(regime);
                    bencher.iter(|| reference_0df6b6140333c063(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2B73A2BE279E984B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2b73a2be279e984b(regime);
                    bencher.iter(|| rust_2b73a2be279e984b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2B73A2BE279E984B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2b73a2be279e984b(regime);
                    bencher.iter(|| reference_2b73a2be279e984b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A412F714F0CBE05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a412f714f0cbe05(regime);
                    bencher.iter(|| rust_6a412f714f0cbe05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A412F714F0CBE05.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a412f714f0cbe05(regime);
                    bencher.iter(|| reference_6a412f714f0cbe05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_76F43336565662A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_76f43336565662a0(regime);
                    bencher.iter(|| rust_76f43336565662a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_76F43336565662A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_76f43336565662a0(regime);
                    bencher.iter(|| reference_76f43336565662a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_34988F6F5EBFF84E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_34988f6f5ebff84e(regime);
                    bencher.iter(|| rust_34988f6f5ebff84e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34988F6F5EBFF84E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34988f6f5ebff84e(regime);
                    bencher.iter(|| reference_34988f6f5ebff84e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E452AABD00664E05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e452aabd00664e05(regime);
                    bencher.iter(|| rust_e452aabd00664e05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E452AABD00664E05.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e452aabd00664e05(regime);
                    bencher.iter(|| reference_e452aabd00664e05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F5876C028A58C295.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f5876c028a58c295(regime);
                    bencher.iter(|| rust_f5876c028a58c295(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F5876C028A58C295.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f5876c028a58c295(regime);
                    bencher.iter(|| reference_f5876c028a58c295(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_92F093EBF749B8C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_92f093ebf749b8c3(regime);
                    bencher.iter(|| rust_92f093ebf749b8c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_92F093EBF749B8C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_92f093ebf749b8c3(regime);
                    bencher.iter(|| reference_92f093ebf749b8c3(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_33ACE80A6E8E3518 , REFERENCE_33ACE80A6E8E3518 , RUST_23159602F3FE935E , REFERENCE_23159602F3FE935E , RUST_568E44905C846112 , REFERENCE_568E44905C846112 , RUST_B18CC0D0388A7A6A , REFERENCE_B18CC0D0388A7A6A , RUST_2B851C704988CD28 , REFERENCE_2B851C704988CD28 , RUST_26CA56D790A30CE0 , REFERENCE_26CA56D790A30CE0 , RUST_DEEAF421BEA365F2 , REFERENCE_DEEAF421BEA365F2 , RUST_CF8678415DB709E4 , REFERENCE_CF8678415DB709E4 , RUST_5B2356C904FF07A4 , REFERENCE_5B2356C904FF07A4 , RUST_E074B418948B33A6 , REFERENCE_E074B418948B33A6 , RUST_690ED9318EA90296 , REFERENCE_690ED9318EA90296 , RUST_91AE864F654E17FB , REFERENCE_91AE864F654E17FB , RUST_2C5426206BF1B75F , REFERENCE_2C5426206BF1B75F , RUST_F67222465D94B9A4 , REFERENCE_F67222465D94B9A4 , RUST_8D307311D136EC97 , REFERENCE_8D307311D136EC97 , RUST_1B36A7830F6D9631 , REFERENCE_1B36A7830F6D9631 , RUST_432C6F8F8C27A3E7 , REFERENCE_432C6F8F8C27A3E7 , NATIVE_607B927B7201744C , RUST_607B927B7201744C , REFERENCE_607B927B7201744C , RUST_F0D4F527F3AFF52D , REFERENCE_F0D4F527F3AFF52D , RUST_34E95BB1EE227EF6 , REFERENCE_34E95BB1EE227EF6 , RUST_5D0ECA94DEB049BC , REFERENCE_5D0ECA94DEB049BC , RUST_82A91403316FA685 , REFERENCE_82A91403316FA685 , RUST_97AEE5296311C338 , REFERENCE_97AEE5296311C338 , RUST_9E2720528F4EC825 , REFERENCE_9E2720528F4EC825 , RUST_0DF6B6140333C063 , REFERENCE_0DF6B6140333C063 , RUST_2B73A2BE279E984B , REFERENCE_2B73A2BE279E984B , RUST_6A412F714F0CBE05 , REFERENCE_6A412F714F0CBE05 , RUST_76F43336565662A0 , REFERENCE_76F43336565662A0 , RUST_34988F6F5EBFF84E , REFERENCE_34988F6F5EBFF84E , RUST_E452AABD00664E05 , REFERENCE_E452AABD00664E05 , RUST_F5876C028A58C295 , REFERENCE_F5876C028A58C295 , RUST_92F093EBF749B8C3 , REFERENCE_92F093EBF749B8C3] , } , } ,);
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
