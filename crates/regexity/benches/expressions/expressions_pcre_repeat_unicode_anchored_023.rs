//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_anchored_023";
regexity::regex!(
    Native0,
    "^I should (not )?see \"(.*)\" in \"(.*)\"$",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^I should (not )?see \"(.*)\" in \"(.*)\"$",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^I should (not )?see \"(.*)\" in the build output$",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^I should (not )?see \"(.*)\" in the build output$",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^Box.{0,200}Windows/([\\d.]+);", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^Box.{0,200}Windows/([\\d.]+);", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\ACVE-?(\\d{4})-(\\d{4,})\\z", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\ACVE-?(\\d{4})-(\\d{4,})\\z", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^ICU version (?:=>)?(.*)$", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^ICU version (?:=>)?(.*)$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^```(?:json)?\\s*(.*?)\\s*```$", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^```(?:json)?\\s*(.*?)\\s*```$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^\\{:?\\s*(.*?)\\s*\\}$", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^\\{:?\\s*(.*?)\\s*\\}$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^/\\*\\*?\\s*\\n", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^/\\*\\*?\\s*\\n", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "\\Ahttps?://([a-z-]+)\\.wikipedia\\.org/wiki/(\\S+)\\z",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "\\Ahttps?://([a-z-]+)\\.wikipedia\\.org/wiki/(\\S+)\\z",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^https?://news\\.ycombinator\\.com/item\\?id=(?<item_id>\\d+)",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^https?://news\\.ycombinator\\.com/item\\?id=(?<item_id>\\d+)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "\\Atags?:([\\p{L}\\p{M}0-9,\\-_+]+)\\z",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "\\Atags?:([\\p{L}\\p{M}0-9,\\-_+]+)\\z",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "\\A\\-tags?:([\\p{L}\\p{M}0-9,\\-_+]+)\\z",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "\\A\\-tags?:([\\p{L}\\p{M}0-9,\\-_+]+)\\z",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^I have the following documents? nested inside \"(.*)\" directory under the \"(.*)\" collection within the \"(.*)\" directory:$",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^I have the following documents? nested inside \"(.*)\" directory under the \"(.*)\" collection within the \"(.*)\" directory:$",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^I have an? \"(.*)\" file that contains \"(.*)\"$",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^I have an? \"(.*)\" file that contains \"(.*)\"$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^I have the following documents? under the \"(.*)\" collection within the \"(.*)\" directory:$",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^I have the following documents? under the \"(.*)\" collection within the \"(.*)\" directory:$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^I have an? \"(.*)\" page with content:$",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "^I have an? \"(.*)\" page with content:$",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^I have an? (.*) directory$", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^I have an? (.*) directory$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^I have the following documents? under the (.*) collection:$",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^I have the following documents? under the (.*) collection:$",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^I have an? \"(.*)\" file with content:$",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^I have an? \"(.*)\" file with content:$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^https?:\\/\\/.+", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^https?:\\/\\/.+", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^https?://ftp\\.gnu\\.org/.+", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^https?://ftp\\.gnu\\.org/.+", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\Ahttps?://[^/?#]+\\z", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\Ahttps?://[^/?#]+\\z", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "\\Ahttps?://web\\.archive\\.org/web/\\d+[a-z_*]*/",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "\\Ahttps?://web\\.archive\\.org/web/\\d+[a-z_*]*/",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^https?://code\\.google\\.com/p/[^/]+[^/]$",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^https?://code\\.google\\.com/p/[^/]+[^/]$",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "\\Ahttps?://(www\\.)?github\\.com.*/blob/",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "\\Ahttps?://(www\\.)?github\\.com.*/blob/",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^https?://(www\\.)?github\\.com.*/blob/",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^https?://(www\\.)?github\\.com.*/blob/",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^create_?junction_?(?:table)?_?(?:for)?(.+)_?and(.+)_?tables?$",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^create_?junction_?(?:table)?_?(?:for)?(.+)_?and(.+)_?tables?$",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^https?://www\\.(?:non)?gnu\\.org/.+",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^https?://www\\.(?:non)?gnu\\.org/.+",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "^https?://(?:www\\.)?gitlab\\.com/.*/blob/.*",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "^https?://(?:www\\.)?gitlab\\.com/.*/blob/.*",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^require\\s(\"|')\\w+(\"|')", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^require\\s(\"|')\\w+(\"|')", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^### \\w[\\w ]*$", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^### \\w[\\w ]*$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^HTTP/1.\\d (\\d+)(.+)", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^HTTP/1.\\d (\\d+)(.+)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 10767usize,
        id: "d89dcccd88f16c78",
        pattern: "^I should (not )?see \"(.*)\" in \"(.*)\"$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/features/step_definitions.rb",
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
        index: 10768usize,
        id: "c1296c97579f9a27",
        pattern: "^I should (not )?see \"(.*)\" in the build output$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/features/step_definitions.rb",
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
        index: 10682usize,
        id: "de079884c328033b",
        pattern: "^Box.{0,200}Windows/([\\d.]+);",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 7075usize,
        id: "37ca40051993e52b",
        pattern: "\\ACVE-?(\\d{4})-(\\d{4,})\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/patches.rb",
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
        index: 10778usize,
        id: "81de078ef3e6820b",
        pattern: "^ICU version (?:=>)?(.*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Intl/Intl.php",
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
        index: 12365usize,
        id: "3f305993e7f0a312",
        pattern: "^```(?:json)?\\s*(.*?)\\s*```$",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/plugins/AIProviders/AIProviderResponse.php",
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
        index: 12322usize,
        id: "a898d567a163de82",
        pattern: "^\\{:?\\s*(.*?)\\s*\\}$",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Markdown/ParsedownGravTrait.php",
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
        index: 10457usize,
        id: "7bf29e6cf1df59b2",
        pattern: "^/\\*\\*?\\s*\\n",
        engine: "PHP PCRE2",
        url: "https://github.com/nikic/PHP-Parser/blob/1aa08bf07171e5237490f05e9db648f50abfce0a/lib/PhpParser/Comment.php",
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
        index: 7243usize,
        id: "4603a4e8fd93a61b",
        pattern: "\\Ahttps?://([a-z-]+)\\.wikipedia\\.org/wiki/(\\S+)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/wikipedia_tag.rb",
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
        index: 12650usize,
        id: "6c0c65c95a91ff41",
        pattern: "^https?://news\\.ycombinator\\.com/item\\?id=(?<item_id>\\d+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/onebox/engine/hackernews_onebox.rb",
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
        index: 7265usize,
        id: "c0fb747039c6e072",
        pattern: "\\Atags?:([\\p{L}\\p{M}0-9,\\-_+]+)\\z",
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
        index: 7174usize,
        id: "d511f7f4447efb1b",
        pattern: "\\A\\-tags?:([\\p{L}\\p{M}0-9,\\-_+]+)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/search.rb",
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
        index: 10759usize,
        id: "e8666406e3f363f4",
        pattern: "^I have the following documents? nested inside \"(.*)\" directory under the \"(.*)\" collection within the \"(.*)\" directory:$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/features/step_definitions.rb",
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
        index: 10750usize,
        id: "acfa1bfc8a6ff446",
        pattern: "^I have an? \"(.*)\" file that contains \"(.*)\"$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/features/step_definitions.rb",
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
        index: 10760usize,
        id: "eff1c6805127d913",
        pattern: "^I have the following documents? under the \"(.*)\" collection within the \"(.*)\" directory:$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/features/step_definitions.rb",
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
        index: 10752usize,
        id: "0775ff6ab268ffb1",
        pattern: "^I have an? \"(.*)\" page with content:$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/features/step_definitions.rb",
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
        index: 10755usize,
        id: "10b2e2e1e0b23136",
        pattern: "^I have an? (.*) directory$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/features/step_definitions.rb",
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
        index: 10761usize,
        id: "562a858dd7111fa3",
        pattern: "^I have the following documents? under the (.*) collection:$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/features/step_definitions.rb",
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
        index: 10751usize,
        id: "663edb2ca4b061ca",
        pattern: "^I have an? \"(.*)\" file with content:$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/features/step_definitions.rb",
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
        index: 12660usize,
        id: "500ddf2d0d45c254",
        pattern: "^https?:\\/\\/.+",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/Content/Media/Upload/MediaUploadService.php",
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
        index: 12649usize,
        id: "6bd5a7202ca0f3e3",
        pattern: "^https?://ftp\\.gnu\\.org/.+",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/resource_auditor.rb",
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
        index: 7245usize,
        id: "c367d924678d8a52",
        pattern: "\\Ahttps?://[^/?#]+\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/onebox/engine.rb",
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
        index: 7248usize,
        id: "0cc8d1942025127d",
        pattern: "\\Ahttps?://web\\.archive\\.org/web/\\d+[a-z_*]*/",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/vulns/identify.rb",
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
        index: 12645usize,
        id: "1f7f582842981ed1",
        pattern: "^https?://code\\.google\\.com/p/[^/]+[^/]$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/homepage_helper.rb",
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
        index: 7244usize,
        id: "7493726039db665a",
        pattern: "\\Ahttps?://(www\\.)?github\\.com.*/blob/",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/onebox/mixins/git_blob_onebox.rb",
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
        index: 12638usize,
        id: "fbfc64b63c3ceb81",
        pattern: "^https?://(www\\.)?github\\.com.*/blob/",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/onebox/engine/github_blob_onebox.rb",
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
        index: 12431usize,
        id: "3430902f8c715cb3",
        pattern: "^create_?junction_?(?:table)?_?(?:for)?(.+)_?and(.+)_?tables?$",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/console/controllers/MigrateController.php",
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
        index: 12654usize,
        id: "9008c4175cf50c8c",
        pattern: "^https?://www\\.(?:non)?gnu\\.org/.+",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/formula_auditor.rb",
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
        index: 12635usize,
        id: "9d39cfc09e57527f",
        pattern: "^https?://(?:www\\.)?gitlab\\.com/.*/blob/.*",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/onebox/engine/gitlab_blob_onebox.rb",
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
        index: 12831usize,
        id: "9c41794d3f58cd45",
        pattern: "^require\\s(\"|')\\w+(\"|')",
        engine: "Ruby Onigmo",
        url: "https://github.com/elastic/logstash/blob/dd88bfb8cc09443833c68c9bb59a8e420b00489c/tools/logstash-docgen/lib/logstash/docgen/static_parser.rb",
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
        index: 8666usize,
        id: "a055e612ed19a02e",
        pattern: "^### \\w[\\w ]*$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/Rakefile",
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
        index: 10732usize,
        id: "6f9cd2e4c2f9641f",
        pattern: "^HTTP/1.\\d (\\d+)(.+)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/spellchecker/atd.php",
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
    fn setup_native_d89dcccd88f16c78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D89DCCCD88F16C78,
        GROUP_NAME,
        "count_pcre_i_should_not_see_d89dcccd88f16c78"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d89dcccd88f16c78)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d89dcccd88f16c78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d89dcccd88f16c78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d89dcccd88f16c78)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d89dcccd88f16c78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d89dcccd88f16c78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d89dcccd88f16c78)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d89dcccd88f16c78)]
    #[bench::space_run(args = (8usize), setup = setup_native_d89dcccd88f16c78)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d89dcccd88f16c78)]
    #[bench::alternating(args = (10usize), setup = setup_native_d89dcccd88f16c78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d89dcccd88f16c78)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d89dcccd88f16c78)]
    fn native_d89dcccd88f16c78(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d89dcccd88f16c78"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d89dcccd88f16c78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D89DCCCD88F16C78,
        GROUP_NAME,
        "count_rust_i_should_not_see_d89dcccd88f16c78"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d89dcccd88f16c78)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d89dcccd88f16c78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d89dcccd88f16c78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d89dcccd88f16c78)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d89dcccd88f16c78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d89dcccd88f16c78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d89dcccd88f16c78)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d89dcccd88f16c78)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d89dcccd88f16c78)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d89dcccd88f16c78)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d89dcccd88f16c78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d89dcccd88f16c78)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d89dcccd88f16c78)]
    fn rust_d89dcccd88f16c78(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d89dcccd88f16c78"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d89dcccd88f16c78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D89DCCCD88F16C78,
        GROUP_NAME,
        "count_rust_i_should_not_see_d89dcccd88f16c78"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d89dcccd88f16c78)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d89dcccd88f16c78)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d89dcccd88f16c78)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d89dcccd88f16c78)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d89dcccd88f16c78)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d89dcccd88f16c78)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d89dcccd88f16c78)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d89dcccd88f16c78)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d89dcccd88f16c78)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d89dcccd88f16c78)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d89dcccd88f16c78)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d89dcccd88f16c78)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d89dcccd88f16c78)]
    fn reference_d89dcccd88f16c78(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d89dcccd88f16c78"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c1296c97579f9a27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C1296C97579F9A27,
        GROUP_NAME,
        "count_pcre_i_should_not_see_c1296c97579f9a27"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c1296c97579f9a27)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c1296c97579f9a27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c1296c97579f9a27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c1296c97579f9a27)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c1296c97579f9a27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c1296c97579f9a27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c1296c97579f9a27)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c1296c97579f9a27)]
    #[bench::space_run(args = (8usize), setup = setup_native_c1296c97579f9a27)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c1296c97579f9a27)]
    #[bench::alternating(args = (10usize), setup = setup_native_c1296c97579f9a27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c1296c97579f9a27)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c1296c97579f9a27)]
    fn native_c1296c97579f9a27(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c1296c97579f9a27"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c1296c97579f9a27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C1296C97579F9A27,
        GROUP_NAME,
        "count_rust_i_should_not_see_c1296c97579f9a27"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c1296c97579f9a27)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c1296c97579f9a27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c1296c97579f9a27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c1296c97579f9a27)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c1296c97579f9a27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c1296c97579f9a27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c1296c97579f9a27)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c1296c97579f9a27)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c1296c97579f9a27)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c1296c97579f9a27)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c1296c97579f9a27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c1296c97579f9a27)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c1296c97579f9a27)]
    fn rust_c1296c97579f9a27(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c1296c97579f9a27"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c1296c97579f9a27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C1296C97579F9A27,
        GROUP_NAME,
        "count_rust_i_should_not_see_c1296c97579f9a27"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c1296c97579f9a27)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c1296c97579f9a27)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c1296c97579f9a27)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c1296c97579f9a27)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c1296c97579f9a27)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c1296c97579f9a27)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c1296c97579f9a27)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c1296c97579f9a27)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c1296c97579f9a27)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c1296c97579f9a27)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c1296c97579f9a27)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c1296c97579f9a27)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c1296c97579f9a27)]
    fn reference_c1296c97579f9a27(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c1296c97579f9a27"
        );
        std::hint::black_box(result)
    }
    fn setup_native_de079884c328033b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DE079884C328033B,
        GROUP_NAME,
        "count_pcre_box_0_200_windows_de079884c328033b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_de079884c328033b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_de079884c328033b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_de079884c328033b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_de079884c328033b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_de079884c328033b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_de079884c328033b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_de079884c328033b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_de079884c328033b)]
    #[bench::space_run(args = (8usize), setup = setup_native_de079884c328033b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_de079884c328033b)]
    #[bench::alternating(args = (10usize), setup = setup_native_de079884c328033b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_de079884c328033b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_de079884c328033b)]
    fn native_de079884c328033b(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_de079884c328033b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_de079884c328033b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DE079884C328033B,
        GROUP_NAME,
        "count_rust_box_0_200_windows_de079884c328033b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_de079884c328033b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_de079884c328033b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_de079884c328033b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_de079884c328033b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_de079884c328033b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_de079884c328033b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_de079884c328033b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_de079884c328033b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_de079884c328033b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_de079884c328033b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_de079884c328033b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_de079884c328033b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_de079884c328033b)]
    fn rust_de079884c328033b(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_de079884c328033b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_de079884c328033b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DE079884C328033B,
        GROUP_NAME,
        "count_rust_box_0_200_windows_de079884c328033b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_de079884c328033b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_de079884c328033b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_de079884c328033b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_de079884c328033b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_de079884c328033b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_de079884c328033b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_de079884c328033b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_de079884c328033b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_de079884c328033b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_de079884c328033b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_de079884c328033b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_de079884c328033b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_de079884c328033b)]
    fn reference_de079884c328033b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_de079884c328033b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_37ca40051993e52b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_37CA40051993E52B,
        GROUP_NAME,
        "count_pcre_acve_d_4_d_37ca40051993e52b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_37ca40051993e52b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_37ca40051993e52b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_37ca40051993e52b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_37ca40051993e52b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_37ca40051993e52b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_37ca40051993e52b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_37ca40051993e52b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_37ca40051993e52b)]
    #[bench::space_run(args = (8usize), setup = setup_native_37ca40051993e52b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_37ca40051993e52b)]
    #[bench::alternating(args = (10usize), setup = setup_native_37ca40051993e52b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_37ca40051993e52b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_37ca40051993e52b)]
    fn native_37ca40051993e52b(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_37ca40051993e52b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_37ca40051993e52b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_37CA40051993E52B,
        GROUP_NAME,
        "count_rust_acve_d_4_d_37ca40051993e52b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_37ca40051993e52b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_37ca40051993e52b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_37ca40051993e52b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_37ca40051993e52b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_37ca40051993e52b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_37ca40051993e52b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_37ca40051993e52b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_37ca40051993e52b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_37ca40051993e52b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_37ca40051993e52b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_37ca40051993e52b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_37ca40051993e52b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_37ca40051993e52b)]
    fn rust_37ca40051993e52b(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_37ca40051993e52b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_37ca40051993e52b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_37CA40051993E52B,
        GROUP_NAME,
        "count_rust_acve_d_4_d_37ca40051993e52b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_37ca40051993e52b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_37ca40051993e52b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_37ca40051993e52b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_37ca40051993e52b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_37ca40051993e52b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_37ca40051993e52b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_37ca40051993e52b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_37ca40051993e52b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_37ca40051993e52b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_37ca40051993e52b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_37ca40051993e52b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_37ca40051993e52b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_37ca40051993e52b)]
    fn reference_37ca40051993e52b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_37ca40051993e52b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_81de078ef3e6820b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_81DE078EF3E6820B,
        GROUP_NAME,
        "count_pcre_icu_version_81de078ef3e6820b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_81de078ef3e6820b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_81de078ef3e6820b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_81de078ef3e6820b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_81de078ef3e6820b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_81de078ef3e6820b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_81de078ef3e6820b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_81de078ef3e6820b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_81de078ef3e6820b)]
    #[bench::space_run(args = (8usize), setup = setup_native_81de078ef3e6820b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_81de078ef3e6820b)]
    #[bench::alternating(args = (10usize), setup = setup_native_81de078ef3e6820b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_81de078ef3e6820b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_81de078ef3e6820b)]
    fn native_81de078ef3e6820b(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_81de078ef3e6820b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_81de078ef3e6820b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_81DE078EF3E6820B,
        GROUP_NAME,
        "count_rust_icu_version_81de078ef3e6820b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_81de078ef3e6820b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_81de078ef3e6820b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_81de078ef3e6820b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_81de078ef3e6820b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_81de078ef3e6820b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_81de078ef3e6820b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_81de078ef3e6820b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_81de078ef3e6820b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_81de078ef3e6820b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_81de078ef3e6820b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_81de078ef3e6820b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_81de078ef3e6820b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_81de078ef3e6820b)]
    fn rust_81de078ef3e6820b(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_81de078ef3e6820b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_81de078ef3e6820b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_81DE078EF3E6820B,
        GROUP_NAME,
        "count_rust_icu_version_81de078ef3e6820b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_81de078ef3e6820b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_81de078ef3e6820b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_81de078ef3e6820b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_81de078ef3e6820b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_81de078ef3e6820b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_81de078ef3e6820b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_81de078ef3e6820b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_81de078ef3e6820b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_81de078ef3e6820b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_81de078ef3e6820b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_81de078ef3e6820b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_81de078ef3e6820b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_81de078ef3e6820b)]
    fn reference_81de078ef3e6820b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_81de078ef3e6820b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3f305993e7f0a312(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3F305993E7F0A312,
        GROUP_NAME,
        "count_pcre_json_s_s_3f305993e7f0a312"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3f305993e7f0a312)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3f305993e7f0a312)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3f305993e7f0a312)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3f305993e7f0a312)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3f305993e7f0a312)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3f305993e7f0a312)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3f305993e7f0a312)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3f305993e7f0a312)]
    #[bench::space_run(args = (8usize), setup = setup_native_3f305993e7f0a312)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3f305993e7f0a312)]
    #[bench::alternating(args = (10usize), setup = setup_native_3f305993e7f0a312)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3f305993e7f0a312)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3f305993e7f0a312)]
    fn native_3f305993e7f0a312(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3f305993e7f0a312"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3f305993e7f0a312(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3F305993E7F0A312,
        GROUP_NAME,
        "count_rust_json_s_s_3f305993e7f0a312"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3f305993e7f0a312)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3f305993e7f0a312)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3f305993e7f0a312)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3f305993e7f0a312)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3f305993e7f0a312)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3f305993e7f0a312)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3f305993e7f0a312)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3f305993e7f0a312)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3f305993e7f0a312)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3f305993e7f0a312)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3f305993e7f0a312)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3f305993e7f0a312)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3f305993e7f0a312)]
    fn rust_3f305993e7f0a312(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3f305993e7f0a312"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f305993e7f0a312(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F305993E7F0A312,
        GROUP_NAME,
        "count_rust_json_s_s_3f305993e7f0a312"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f305993e7f0a312)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f305993e7f0a312)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f305993e7f0a312)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f305993e7f0a312)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f305993e7f0a312)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f305993e7f0a312)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f305993e7f0a312)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f305993e7f0a312)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f305993e7f0a312)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f305993e7f0a312)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f305993e7f0a312)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f305993e7f0a312)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f305993e7f0a312)]
    fn reference_3f305993e7f0a312(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f305993e7f0a312"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a898d567a163de82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_A898D567A163DE82, GROUP_NAME, "count_pcre_s_s_a898d567a163de82")]
    #[bench::empty(args = (0usize), setup = setup_native_a898d567a163de82)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a898d567a163de82)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a898d567a163de82)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a898d567a163de82)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a898d567a163de82)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a898d567a163de82)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a898d567a163de82)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a898d567a163de82)]
    #[bench::space_run(args = (8usize), setup = setup_native_a898d567a163de82)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a898d567a163de82)]
    #[bench::alternating(args = (10usize), setup = setup_native_a898d567a163de82)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a898d567a163de82)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a898d567a163de82)]
    fn native_a898d567a163de82(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a898d567a163de82"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a898d567a163de82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A898D567A163DE82, GROUP_NAME, "count_rust_s_s_a898d567a163de82")]
    #[bench::empty(args = (0usize), setup = setup_rust_a898d567a163de82)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a898d567a163de82)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a898d567a163de82)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a898d567a163de82)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a898d567a163de82)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a898d567a163de82)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a898d567a163de82)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a898d567a163de82)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a898d567a163de82)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a898d567a163de82)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a898d567a163de82)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a898d567a163de82)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a898d567a163de82)]
    fn rust_a898d567a163de82(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a898d567a163de82"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a898d567a163de82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A898D567A163DE82,
        GROUP_NAME,
        "count_rust_s_s_a898d567a163de82"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a898d567a163de82)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a898d567a163de82)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a898d567a163de82)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a898d567a163de82)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a898d567a163de82)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a898d567a163de82)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a898d567a163de82)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a898d567a163de82)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a898d567a163de82)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a898d567a163de82)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a898d567a163de82)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a898d567a163de82)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a898d567a163de82)]
    fn reference_a898d567a163de82(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a898d567a163de82"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7bf29e6cf1df59b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7BF29E6CF1DF59B2, GROUP_NAME, "count_rust_s_n_7bf29e6cf1df59b2")]
    #[bench::empty(args = (0usize), setup = setup_rust_7bf29e6cf1df59b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7bf29e6cf1df59b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7bf29e6cf1df59b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7bf29e6cf1df59b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7bf29e6cf1df59b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7bf29e6cf1df59b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7bf29e6cf1df59b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7bf29e6cf1df59b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7bf29e6cf1df59b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7bf29e6cf1df59b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7bf29e6cf1df59b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7bf29e6cf1df59b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7bf29e6cf1df59b2)]
    fn rust_7bf29e6cf1df59b2(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7bf29e6cf1df59b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7bf29e6cf1df59b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7BF29E6CF1DF59B2,
        GROUP_NAME,
        "count_rust_s_n_7bf29e6cf1df59b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7bf29e6cf1df59b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7bf29e6cf1df59b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7bf29e6cf1df59b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7bf29e6cf1df59b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7bf29e6cf1df59b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7bf29e6cf1df59b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7bf29e6cf1df59b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7bf29e6cf1df59b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7bf29e6cf1df59b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7bf29e6cf1df59b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7bf29e6cf1df59b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7bf29e6cf1df59b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7bf29e6cf1df59b2)]
    fn reference_7bf29e6cf1df59b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7bf29e6cf1df59b2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4603a4e8fd93a61b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4603A4E8FD93A61B,
        GROUP_NAME,
        "count_pcre_ahttps_a_z_wikipedia_4603a4e8fd93a61b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4603a4e8fd93a61b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4603a4e8fd93a61b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4603a4e8fd93a61b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4603a4e8fd93a61b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4603a4e8fd93a61b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4603a4e8fd93a61b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4603a4e8fd93a61b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4603a4e8fd93a61b)]
    #[bench::space_run(args = (8usize), setup = setup_native_4603a4e8fd93a61b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4603a4e8fd93a61b)]
    #[bench::alternating(args = (10usize), setup = setup_native_4603a4e8fd93a61b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4603a4e8fd93a61b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4603a4e8fd93a61b)]
    fn native_4603a4e8fd93a61b(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4603a4e8fd93a61b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4603a4e8fd93a61b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4603A4E8FD93A61B,
        GROUP_NAME,
        "count_rust_ahttps_a_z_wikipedia_4603a4e8fd93a61b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4603a4e8fd93a61b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4603a4e8fd93a61b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4603a4e8fd93a61b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4603a4e8fd93a61b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4603a4e8fd93a61b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4603a4e8fd93a61b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4603a4e8fd93a61b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4603a4e8fd93a61b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4603a4e8fd93a61b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4603a4e8fd93a61b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4603a4e8fd93a61b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4603a4e8fd93a61b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4603a4e8fd93a61b)]
    fn rust_4603a4e8fd93a61b(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4603a4e8fd93a61b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4603a4e8fd93a61b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4603A4E8FD93A61B,
        GROUP_NAME,
        "count_rust_ahttps_a_z_wikipedia_4603a4e8fd93a61b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4603a4e8fd93a61b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4603a4e8fd93a61b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4603a4e8fd93a61b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4603a4e8fd93a61b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4603a4e8fd93a61b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4603a4e8fd93a61b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4603a4e8fd93a61b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4603a4e8fd93a61b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4603a4e8fd93a61b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4603a4e8fd93a61b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4603a4e8fd93a61b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4603a4e8fd93a61b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4603a4e8fd93a61b)]
    fn reference_4603a4e8fd93a61b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4603a4e8fd93a61b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6c0c65c95a91ff41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6C0C65C95A91FF41,
        GROUP_NAME,
        "count_pcre_https_news_ycombinator_com_6c0c65c95a91ff41"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6c0c65c95a91ff41)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6c0c65c95a91ff41)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6c0c65c95a91ff41)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6c0c65c95a91ff41)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6c0c65c95a91ff41)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6c0c65c95a91ff41)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6c0c65c95a91ff41)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6c0c65c95a91ff41)]
    #[bench::space_run(args = (8usize), setup = setup_native_6c0c65c95a91ff41)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6c0c65c95a91ff41)]
    #[bench::alternating(args = (10usize), setup = setup_native_6c0c65c95a91ff41)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6c0c65c95a91ff41)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6c0c65c95a91ff41)]
    fn native_6c0c65c95a91ff41(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6c0c65c95a91ff41"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c0c65c95a91ff41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6C0C65C95A91FF41,
        GROUP_NAME,
        "count_rust_https_news_ycombinator_com_6c0c65c95a91ff41"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6c0c65c95a91ff41)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c0c65c95a91ff41)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c0c65c95a91ff41)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c0c65c95a91ff41)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c0c65c95a91ff41)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c0c65c95a91ff41)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c0c65c95a91ff41)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c0c65c95a91ff41)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c0c65c95a91ff41)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c0c65c95a91ff41)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c0c65c95a91ff41)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c0c65c95a91ff41)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c0c65c95a91ff41)]
    fn rust_6c0c65c95a91ff41(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c0c65c95a91ff41"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c0c65c95a91ff41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C0C65C95A91FF41,
        GROUP_NAME,
        "count_rust_https_news_ycombinator_com_6c0c65c95a91ff41"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c0c65c95a91ff41)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c0c65c95a91ff41)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c0c65c95a91ff41)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c0c65c95a91ff41)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c0c65c95a91ff41)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c0c65c95a91ff41)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c0c65c95a91ff41)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c0c65c95a91ff41)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c0c65c95a91ff41)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c0c65c95a91ff41)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c0c65c95a91ff41)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c0c65c95a91ff41)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c0c65c95a91ff41)]
    fn reference_6c0c65c95a91ff41(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c0c65c95a91ff41"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c0fb747039c6e072(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C0FB747039C6E072,
        GROUP_NAME,
        "count_pcre_atags_p_l_p_c0fb747039c6e072"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c0fb747039c6e072)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c0fb747039c6e072)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c0fb747039c6e072)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c0fb747039c6e072)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c0fb747039c6e072)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c0fb747039c6e072)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c0fb747039c6e072)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c0fb747039c6e072)]
    #[bench::space_run(args = (8usize), setup = setup_native_c0fb747039c6e072)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c0fb747039c6e072)]
    #[bench::alternating(args = (10usize), setup = setup_native_c0fb747039c6e072)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c0fb747039c6e072)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c0fb747039c6e072)]
    fn native_c0fb747039c6e072(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c0fb747039c6e072"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c0fb747039c6e072(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C0FB747039C6E072,
        GROUP_NAME,
        "count_rust_atags_p_l_p_c0fb747039c6e072"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c0fb747039c6e072)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c0fb747039c6e072)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c0fb747039c6e072)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c0fb747039c6e072)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c0fb747039c6e072)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c0fb747039c6e072)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c0fb747039c6e072)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c0fb747039c6e072)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c0fb747039c6e072)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c0fb747039c6e072)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c0fb747039c6e072)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c0fb747039c6e072)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c0fb747039c6e072)]
    fn rust_c0fb747039c6e072(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c0fb747039c6e072"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c0fb747039c6e072(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C0FB747039C6E072,
        GROUP_NAME,
        "count_rust_atags_p_l_p_c0fb747039c6e072"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c0fb747039c6e072)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c0fb747039c6e072)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c0fb747039c6e072)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c0fb747039c6e072)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c0fb747039c6e072)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c0fb747039c6e072)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c0fb747039c6e072)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c0fb747039c6e072)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c0fb747039c6e072)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c0fb747039c6e072)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c0fb747039c6e072)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c0fb747039c6e072)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c0fb747039c6e072)]
    fn reference_c0fb747039c6e072(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c0fb747039c6e072"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d511f7f4447efb1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D511F7F4447EFB1B,
        GROUP_NAME,
        "count_pcre_a_tags_p_l_d511f7f4447efb1b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d511f7f4447efb1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d511f7f4447efb1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d511f7f4447efb1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d511f7f4447efb1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d511f7f4447efb1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d511f7f4447efb1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d511f7f4447efb1b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d511f7f4447efb1b)]
    #[bench::space_run(args = (8usize), setup = setup_native_d511f7f4447efb1b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d511f7f4447efb1b)]
    #[bench::alternating(args = (10usize), setup = setup_native_d511f7f4447efb1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d511f7f4447efb1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d511f7f4447efb1b)]
    fn native_d511f7f4447efb1b(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d511f7f4447efb1b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d511f7f4447efb1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D511F7F4447EFB1B,
        GROUP_NAME,
        "count_rust_a_tags_p_l_d511f7f4447efb1b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d511f7f4447efb1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d511f7f4447efb1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d511f7f4447efb1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d511f7f4447efb1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d511f7f4447efb1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d511f7f4447efb1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d511f7f4447efb1b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d511f7f4447efb1b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d511f7f4447efb1b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d511f7f4447efb1b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d511f7f4447efb1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d511f7f4447efb1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d511f7f4447efb1b)]
    fn rust_d511f7f4447efb1b(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d511f7f4447efb1b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d511f7f4447efb1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D511F7F4447EFB1B,
        GROUP_NAME,
        "count_rust_a_tags_p_l_d511f7f4447efb1b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d511f7f4447efb1b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d511f7f4447efb1b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d511f7f4447efb1b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d511f7f4447efb1b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d511f7f4447efb1b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d511f7f4447efb1b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d511f7f4447efb1b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d511f7f4447efb1b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d511f7f4447efb1b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d511f7f4447efb1b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d511f7f4447efb1b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d511f7f4447efb1b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d511f7f4447efb1b)]
    fn reference_d511f7f4447efb1b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d511f7f4447efb1b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e8666406e3f363f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E8666406E3F363F4,
        GROUP_NAME,
        "count_pcre_i_have_the_following_e8666406e3f363f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e8666406e3f363f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e8666406e3f363f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e8666406e3f363f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e8666406e3f363f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e8666406e3f363f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e8666406e3f363f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e8666406e3f363f4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e8666406e3f363f4)]
    #[bench::space_run(args = (8usize), setup = setup_native_e8666406e3f363f4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e8666406e3f363f4)]
    #[bench::alternating(args = (10usize), setup = setup_native_e8666406e3f363f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e8666406e3f363f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e8666406e3f363f4)]
    fn native_e8666406e3f363f4(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e8666406e3f363f4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e8666406e3f363f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E8666406E3F363F4,
        GROUP_NAME,
        "count_rust_i_have_the_following_e8666406e3f363f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e8666406e3f363f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e8666406e3f363f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e8666406e3f363f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e8666406e3f363f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e8666406e3f363f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e8666406e3f363f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e8666406e3f363f4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e8666406e3f363f4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e8666406e3f363f4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e8666406e3f363f4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e8666406e3f363f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e8666406e3f363f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e8666406e3f363f4)]
    fn rust_e8666406e3f363f4(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e8666406e3f363f4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e8666406e3f363f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E8666406E3F363F4,
        GROUP_NAME,
        "count_rust_i_have_the_following_e8666406e3f363f4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e8666406e3f363f4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e8666406e3f363f4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e8666406e3f363f4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e8666406e3f363f4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e8666406e3f363f4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e8666406e3f363f4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e8666406e3f363f4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e8666406e3f363f4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e8666406e3f363f4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e8666406e3f363f4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e8666406e3f363f4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e8666406e3f363f4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e8666406e3f363f4)]
    fn reference_e8666406e3f363f4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e8666406e3f363f4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_acfa1bfc8a6ff446(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ACFA1BFC8A6FF446,
        GROUP_NAME,
        "count_pcre_i_have_an_file_acfa1bfc8a6ff446"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_acfa1bfc8a6ff446)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_acfa1bfc8a6ff446)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_acfa1bfc8a6ff446)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_acfa1bfc8a6ff446)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_acfa1bfc8a6ff446)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_acfa1bfc8a6ff446)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_acfa1bfc8a6ff446)]
    #[bench::zero_run(args = (7usize), setup = setup_native_acfa1bfc8a6ff446)]
    #[bench::space_run(args = (8usize), setup = setup_native_acfa1bfc8a6ff446)]
    #[bench::newline_run(args = (9usize), setup = setup_native_acfa1bfc8a6ff446)]
    #[bench::alternating(args = (10usize), setup = setup_native_acfa1bfc8a6ff446)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_acfa1bfc8a6ff446)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_acfa1bfc8a6ff446)]
    fn native_acfa1bfc8a6ff446(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_acfa1bfc8a6ff446"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_acfa1bfc8a6ff446(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ACFA1BFC8A6FF446,
        GROUP_NAME,
        "count_rust_i_have_an_file_acfa1bfc8a6ff446"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_acfa1bfc8a6ff446)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_acfa1bfc8a6ff446)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_acfa1bfc8a6ff446)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_acfa1bfc8a6ff446)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_acfa1bfc8a6ff446)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_acfa1bfc8a6ff446)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_acfa1bfc8a6ff446)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_acfa1bfc8a6ff446)]
    #[bench::space_run(args = (8usize), setup = setup_rust_acfa1bfc8a6ff446)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_acfa1bfc8a6ff446)]
    #[bench::alternating(args = (10usize), setup = setup_rust_acfa1bfc8a6ff446)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_acfa1bfc8a6ff446)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_acfa1bfc8a6ff446)]
    fn rust_acfa1bfc8a6ff446(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_acfa1bfc8a6ff446"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_acfa1bfc8a6ff446(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ACFA1BFC8A6FF446,
        GROUP_NAME,
        "count_rust_i_have_an_file_acfa1bfc8a6ff446"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_acfa1bfc8a6ff446)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_acfa1bfc8a6ff446)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_acfa1bfc8a6ff446)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_acfa1bfc8a6ff446)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_acfa1bfc8a6ff446)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_acfa1bfc8a6ff446)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_acfa1bfc8a6ff446)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_acfa1bfc8a6ff446)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_acfa1bfc8a6ff446)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_acfa1bfc8a6ff446)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_acfa1bfc8a6ff446)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_acfa1bfc8a6ff446)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_acfa1bfc8a6ff446)]
    fn reference_acfa1bfc8a6ff446(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_acfa1bfc8a6ff446"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eff1c6805127d913(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EFF1C6805127D913,
        GROUP_NAME,
        "count_pcre_i_have_the_following_eff1c6805127d913"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eff1c6805127d913)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eff1c6805127d913)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eff1c6805127d913)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eff1c6805127d913)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eff1c6805127d913)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eff1c6805127d913)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eff1c6805127d913)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eff1c6805127d913)]
    #[bench::space_run(args = (8usize), setup = setup_native_eff1c6805127d913)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eff1c6805127d913)]
    #[bench::alternating(args = (10usize), setup = setup_native_eff1c6805127d913)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eff1c6805127d913)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eff1c6805127d913)]
    fn native_eff1c6805127d913(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eff1c6805127d913"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eff1c6805127d913(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EFF1C6805127D913,
        GROUP_NAME,
        "count_rust_i_have_the_following_eff1c6805127d913"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eff1c6805127d913)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eff1c6805127d913)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eff1c6805127d913)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eff1c6805127d913)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eff1c6805127d913)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eff1c6805127d913)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eff1c6805127d913)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eff1c6805127d913)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eff1c6805127d913)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eff1c6805127d913)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eff1c6805127d913)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eff1c6805127d913)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eff1c6805127d913)]
    fn rust_eff1c6805127d913(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eff1c6805127d913"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eff1c6805127d913(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EFF1C6805127D913,
        GROUP_NAME,
        "count_rust_i_have_the_following_eff1c6805127d913"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eff1c6805127d913)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eff1c6805127d913)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eff1c6805127d913)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eff1c6805127d913)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eff1c6805127d913)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eff1c6805127d913)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eff1c6805127d913)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eff1c6805127d913)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eff1c6805127d913)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eff1c6805127d913)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eff1c6805127d913)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eff1c6805127d913)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eff1c6805127d913)]
    fn reference_eff1c6805127d913(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eff1c6805127d913"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0775ff6ab268ffb1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0775FF6AB268FFB1,
        GROUP_NAME,
        "count_pcre_i_have_an_page_0775ff6ab268ffb1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0775ff6ab268ffb1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0775ff6ab268ffb1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0775ff6ab268ffb1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0775ff6ab268ffb1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0775ff6ab268ffb1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0775ff6ab268ffb1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0775ff6ab268ffb1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0775ff6ab268ffb1)]
    #[bench::space_run(args = (8usize), setup = setup_native_0775ff6ab268ffb1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0775ff6ab268ffb1)]
    #[bench::alternating(args = (10usize), setup = setup_native_0775ff6ab268ffb1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0775ff6ab268ffb1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0775ff6ab268ffb1)]
    fn native_0775ff6ab268ffb1(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0775ff6ab268ffb1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0775ff6ab268ffb1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0775FF6AB268FFB1,
        GROUP_NAME,
        "count_rust_i_have_an_page_0775ff6ab268ffb1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0775ff6ab268ffb1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0775ff6ab268ffb1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0775ff6ab268ffb1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0775ff6ab268ffb1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0775ff6ab268ffb1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0775ff6ab268ffb1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0775ff6ab268ffb1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0775ff6ab268ffb1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0775ff6ab268ffb1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0775ff6ab268ffb1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0775ff6ab268ffb1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0775ff6ab268ffb1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0775ff6ab268ffb1)]
    fn rust_0775ff6ab268ffb1(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0775ff6ab268ffb1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0775ff6ab268ffb1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0775FF6AB268FFB1,
        GROUP_NAME,
        "count_rust_i_have_an_page_0775ff6ab268ffb1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0775ff6ab268ffb1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0775ff6ab268ffb1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0775ff6ab268ffb1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0775ff6ab268ffb1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0775ff6ab268ffb1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0775ff6ab268ffb1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0775ff6ab268ffb1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0775ff6ab268ffb1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0775ff6ab268ffb1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0775ff6ab268ffb1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0775ff6ab268ffb1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0775ff6ab268ffb1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0775ff6ab268ffb1)]
    fn reference_0775ff6ab268ffb1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0775ff6ab268ffb1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_10b2e2e1e0b23136(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_10B2E2E1E0B23136,
        GROUP_NAME,
        "count_pcre_i_have_an_directory_10b2e2e1e0b23136"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_10b2e2e1e0b23136)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_10b2e2e1e0b23136)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_10b2e2e1e0b23136)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_10b2e2e1e0b23136)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_10b2e2e1e0b23136)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_10b2e2e1e0b23136)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_10b2e2e1e0b23136)]
    #[bench::zero_run(args = (7usize), setup = setup_native_10b2e2e1e0b23136)]
    #[bench::space_run(args = (8usize), setup = setup_native_10b2e2e1e0b23136)]
    #[bench::newline_run(args = (9usize), setup = setup_native_10b2e2e1e0b23136)]
    #[bench::alternating(args = (10usize), setup = setup_native_10b2e2e1e0b23136)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_10b2e2e1e0b23136)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_10b2e2e1e0b23136)]
    fn native_10b2e2e1e0b23136(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_10b2e2e1e0b23136"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_10b2e2e1e0b23136(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_10B2E2E1E0B23136,
        GROUP_NAME,
        "count_rust_i_have_an_directory_10b2e2e1e0b23136"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_10b2e2e1e0b23136)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_10b2e2e1e0b23136)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_10b2e2e1e0b23136)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_10b2e2e1e0b23136)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_10b2e2e1e0b23136)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_10b2e2e1e0b23136)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_10b2e2e1e0b23136)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_10b2e2e1e0b23136)]
    #[bench::space_run(args = (8usize), setup = setup_rust_10b2e2e1e0b23136)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_10b2e2e1e0b23136)]
    #[bench::alternating(args = (10usize), setup = setup_rust_10b2e2e1e0b23136)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_10b2e2e1e0b23136)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_10b2e2e1e0b23136)]
    fn rust_10b2e2e1e0b23136(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_10b2e2e1e0b23136"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_10b2e2e1e0b23136(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_10B2E2E1E0B23136,
        GROUP_NAME,
        "count_rust_i_have_an_directory_10b2e2e1e0b23136"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_10b2e2e1e0b23136)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_10b2e2e1e0b23136)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_10b2e2e1e0b23136)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_10b2e2e1e0b23136)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_10b2e2e1e0b23136)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_10b2e2e1e0b23136)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_10b2e2e1e0b23136)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_10b2e2e1e0b23136)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_10b2e2e1e0b23136)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_10b2e2e1e0b23136)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_10b2e2e1e0b23136)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_10b2e2e1e0b23136)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_10b2e2e1e0b23136)]
    fn reference_10b2e2e1e0b23136(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_10b2e2e1e0b23136"
        );
        std::hint::black_box(result)
    }
    fn setup_native_562a858dd7111fa3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_562A858DD7111FA3,
        GROUP_NAME,
        "count_pcre_i_have_the_following_562a858dd7111fa3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_562a858dd7111fa3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_562a858dd7111fa3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_562a858dd7111fa3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_562a858dd7111fa3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_562a858dd7111fa3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_562a858dd7111fa3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_562a858dd7111fa3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_562a858dd7111fa3)]
    #[bench::space_run(args = (8usize), setup = setup_native_562a858dd7111fa3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_562a858dd7111fa3)]
    #[bench::alternating(args = (10usize), setup = setup_native_562a858dd7111fa3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_562a858dd7111fa3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_562a858dd7111fa3)]
    fn native_562a858dd7111fa3(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_562a858dd7111fa3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_562a858dd7111fa3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_562A858DD7111FA3,
        GROUP_NAME,
        "count_rust_i_have_the_following_562a858dd7111fa3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_562a858dd7111fa3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_562a858dd7111fa3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_562a858dd7111fa3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_562a858dd7111fa3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_562a858dd7111fa3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_562a858dd7111fa3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_562a858dd7111fa3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_562a858dd7111fa3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_562a858dd7111fa3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_562a858dd7111fa3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_562a858dd7111fa3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_562a858dd7111fa3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_562a858dd7111fa3)]
    fn rust_562a858dd7111fa3(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_562a858dd7111fa3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_562a858dd7111fa3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_562A858DD7111FA3,
        GROUP_NAME,
        "count_rust_i_have_the_following_562a858dd7111fa3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_562a858dd7111fa3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_562a858dd7111fa3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_562a858dd7111fa3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_562a858dd7111fa3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_562a858dd7111fa3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_562a858dd7111fa3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_562a858dd7111fa3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_562a858dd7111fa3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_562a858dd7111fa3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_562a858dd7111fa3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_562a858dd7111fa3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_562a858dd7111fa3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_562a858dd7111fa3)]
    fn reference_562a858dd7111fa3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_562a858dd7111fa3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_663edb2ca4b061ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_663EDB2CA4B061CA,
        GROUP_NAME,
        "count_pcre_i_have_an_file_663edb2ca4b061ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_663edb2ca4b061ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_663edb2ca4b061ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_663edb2ca4b061ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_663edb2ca4b061ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_663edb2ca4b061ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_663edb2ca4b061ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_663edb2ca4b061ca)]
    #[bench::zero_run(args = (7usize), setup = setup_native_663edb2ca4b061ca)]
    #[bench::space_run(args = (8usize), setup = setup_native_663edb2ca4b061ca)]
    #[bench::newline_run(args = (9usize), setup = setup_native_663edb2ca4b061ca)]
    #[bench::alternating(args = (10usize), setup = setup_native_663edb2ca4b061ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_663edb2ca4b061ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_663edb2ca4b061ca)]
    fn native_663edb2ca4b061ca(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_663edb2ca4b061ca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_663edb2ca4b061ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_663EDB2CA4B061CA,
        GROUP_NAME,
        "count_rust_i_have_an_file_663edb2ca4b061ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_663edb2ca4b061ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_663edb2ca4b061ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_663edb2ca4b061ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_663edb2ca4b061ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_663edb2ca4b061ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_663edb2ca4b061ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_663edb2ca4b061ca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_663edb2ca4b061ca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_663edb2ca4b061ca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_663edb2ca4b061ca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_663edb2ca4b061ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_663edb2ca4b061ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_663edb2ca4b061ca)]
    fn rust_663edb2ca4b061ca(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_663edb2ca4b061ca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_663edb2ca4b061ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_663EDB2CA4B061CA,
        GROUP_NAME,
        "count_rust_i_have_an_file_663edb2ca4b061ca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_663edb2ca4b061ca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_663edb2ca4b061ca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_663edb2ca4b061ca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_663edb2ca4b061ca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_663edb2ca4b061ca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_663edb2ca4b061ca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_663edb2ca4b061ca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_663edb2ca4b061ca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_663edb2ca4b061ca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_663edb2ca4b061ca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_663edb2ca4b061ca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_663edb2ca4b061ca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_663edb2ca4b061ca)]
    fn reference_663edb2ca4b061ca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_663edb2ca4b061ca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_500ddf2d0d45c254(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_500DDF2D0D45C254, GROUP_NAME, "count_rust_https_500ddf2d0d45c254")]
    #[bench::empty(args = (0usize), setup = setup_rust_500ddf2d0d45c254)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_500ddf2d0d45c254)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_500ddf2d0d45c254)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_500ddf2d0d45c254)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_500ddf2d0d45c254)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_500ddf2d0d45c254)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_500ddf2d0d45c254)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_500ddf2d0d45c254)]
    #[bench::space_run(args = (8usize), setup = setup_rust_500ddf2d0d45c254)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_500ddf2d0d45c254)]
    #[bench::alternating(args = (10usize), setup = setup_rust_500ddf2d0d45c254)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_500ddf2d0d45c254)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_500ddf2d0d45c254)]
    fn rust_500ddf2d0d45c254(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_500ddf2d0d45c254"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_500ddf2d0d45c254(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_500DDF2D0D45C254,
        GROUP_NAME,
        "count_rust_https_500ddf2d0d45c254"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_500ddf2d0d45c254)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_500ddf2d0d45c254)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_500ddf2d0d45c254)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_500ddf2d0d45c254)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_500ddf2d0d45c254)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_500ddf2d0d45c254)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_500ddf2d0d45c254)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_500ddf2d0d45c254)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_500ddf2d0d45c254)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_500ddf2d0d45c254)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_500ddf2d0d45c254)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_500ddf2d0d45c254)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_500ddf2d0d45c254)]
    fn reference_500ddf2d0d45c254(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_500ddf2d0d45c254"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6bd5a7202ca0f3e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6BD5A7202CA0F3E3,
        GROUP_NAME,
        "count_rust_https_ftp_gnu_org_6bd5a7202ca0f3e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6bd5a7202ca0f3e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6bd5a7202ca0f3e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6bd5a7202ca0f3e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6bd5a7202ca0f3e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6bd5a7202ca0f3e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6bd5a7202ca0f3e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6bd5a7202ca0f3e3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6bd5a7202ca0f3e3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6bd5a7202ca0f3e3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6bd5a7202ca0f3e3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6bd5a7202ca0f3e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6bd5a7202ca0f3e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6bd5a7202ca0f3e3)]
    fn rust_6bd5a7202ca0f3e3(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6bd5a7202ca0f3e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6bd5a7202ca0f3e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6BD5A7202CA0F3E3,
        GROUP_NAME,
        "count_rust_https_ftp_gnu_org_6bd5a7202ca0f3e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6bd5a7202ca0f3e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6bd5a7202ca0f3e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6bd5a7202ca0f3e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6bd5a7202ca0f3e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6bd5a7202ca0f3e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6bd5a7202ca0f3e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6bd5a7202ca0f3e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6bd5a7202ca0f3e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6bd5a7202ca0f3e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6bd5a7202ca0f3e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6bd5a7202ca0f3e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6bd5a7202ca0f3e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6bd5a7202ca0f3e3)]
    fn reference_6bd5a7202ca0f3e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6bd5a7202ca0f3e3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c367d924678d8a52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C367D924678D8A52,
        GROUP_NAME,
        "count_rust_ahttps_z_c367d924678d8a52"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c367d924678d8a52)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c367d924678d8a52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c367d924678d8a52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c367d924678d8a52)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c367d924678d8a52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c367d924678d8a52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c367d924678d8a52)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c367d924678d8a52)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c367d924678d8a52)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c367d924678d8a52)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c367d924678d8a52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c367d924678d8a52)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c367d924678d8a52)]
    fn rust_c367d924678d8a52(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c367d924678d8a52"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c367d924678d8a52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C367D924678D8A52,
        GROUP_NAME,
        "count_rust_ahttps_z_c367d924678d8a52"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c367d924678d8a52)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c367d924678d8a52)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c367d924678d8a52)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c367d924678d8a52)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c367d924678d8a52)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c367d924678d8a52)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c367d924678d8a52)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c367d924678d8a52)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c367d924678d8a52)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c367d924678d8a52)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c367d924678d8a52)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c367d924678d8a52)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c367d924678d8a52)]
    fn reference_c367d924678d8a52(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c367d924678d8a52"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0cc8d1942025127d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0CC8D1942025127D,
        GROUP_NAME,
        "count_rust_ahttps_web_archive_org_0cc8d1942025127d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0cc8d1942025127d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0cc8d1942025127d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0cc8d1942025127d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0cc8d1942025127d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0cc8d1942025127d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0cc8d1942025127d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0cc8d1942025127d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0cc8d1942025127d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0cc8d1942025127d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0cc8d1942025127d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0cc8d1942025127d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0cc8d1942025127d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0cc8d1942025127d)]
    fn rust_0cc8d1942025127d(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0cc8d1942025127d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0cc8d1942025127d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0CC8D1942025127D,
        GROUP_NAME,
        "count_rust_ahttps_web_archive_org_0cc8d1942025127d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0cc8d1942025127d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0cc8d1942025127d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0cc8d1942025127d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0cc8d1942025127d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0cc8d1942025127d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0cc8d1942025127d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0cc8d1942025127d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0cc8d1942025127d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0cc8d1942025127d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0cc8d1942025127d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0cc8d1942025127d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0cc8d1942025127d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0cc8d1942025127d)]
    fn reference_0cc8d1942025127d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0cc8d1942025127d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1f7f582842981ed1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1F7F582842981ED1,
        GROUP_NAME,
        "count_pcre_https_code_google_com_1f7f582842981ed1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1f7f582842981ed1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1f7f582842981ed1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1f7f582842981ed1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1f7f582842981ed1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1f7f582842981ed1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1f7f582842981ed1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1f7f582842981ed1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1f7f582842981ed1)]
    #[bench::space_run(args = (8usize), setup = setup_native_1f7f582842981ed1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1f7f582842981ed1)]
    #[bench::alternating(args = (10usize), setup = setup_native_1f7f582842981ed1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1f7f582842981ed1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1f7f582842981ed1)]
    fn native_1f7f582842981ed1(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1f7f582842981ed1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1f7f582842981ed1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1F7F582842981ED1,
        GROUP_NAME,
        "count_rust_https_code_google_com_1f7f582842981ed1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1f7f582842981ed1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1f7f582842981ed1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1f7f582842981ed1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1f7f582842981ed1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1f7f582842981ed1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1f7f582842981ed1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1f7f582842981ed1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1f7f582842981ed1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1f7f582842981ed1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1f7f582842981ed1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1f7f582842981ed1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1f7f582842981ed1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1f7f582842981ed1)]
    fn rust_1f7f582842981ed1(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1f7f582842981ed1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1f7f582842981ed1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1F7F582842981ED1,
        GROUP_NAME,
        "count_rust_https_code_google_com_1f7f582842981ed1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1f7f582842981ed1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1f7f582842981ed1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1f7f582842981ed1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1f7f582842981ed1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1f7f582842981ed1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1f7f582842981ed1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1f7f582842981ed1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1f7f582842981ed1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1f7f582842981ed1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1f7f582842981ed1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1f7f582842981ed1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1f7f582842981ed1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1f7f582842981ed1)]
    fn reference_1f7f582842981ed1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1f7f582842981ed1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7493726039db665a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7493726039DB665A,
        GROUP_NAME,
        "count_rust_ahttps_www_github_com_7493726039db665a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7493726039db665a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7493726039db665a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7493726039db665a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7493726039db665a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7493726039db665a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7493726039db665a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7493726039db665a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7493726039db665a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7493726039db665a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7493726039db665a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7493726039db665a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7493726039db665a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7493726039db665a)]
    fn rust_7493726039db665a(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7493726039db665a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7493726039db665a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7493726039DB665A,
        GROUP_NAME,
        "count_rust_ahttps_www_github_com_7493726039db665a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7493726039db665a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7493726039db665a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7493726039db665a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7493726039db665a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7493726039db665a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7493726039db665a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7493726039db665a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7493726039db665a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7493726039db665a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7493726039db665a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7493726039db665a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7493726039db665a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7493726039db665a)]
    fn reference_7493726039db665a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7493726039db665a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fbfc64b63c3ceb81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FBFC64B63C3CEB81,
        GROUP_NAME,
        "count_rust_https_www_github_com_fbfc64b63c3ceb81"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fbfc64b63c3ceb81)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fbfc64b63c3ceb81)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fbfc64b63c3ceb81)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fbfc64b63c3ceb81)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fbfc64b63c3ceb81)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fbfc64b63c3ceb81)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fbfc64b63c3ceb81)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fbfc64b63c3ceb81)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fbfc64b63c3ceb81)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fbfc64b63c3ceb81)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fbfc64b63c3ceb81)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fbfc64b63c3ceb81)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fbfc64b63c3ceb81)]
    fn rust_fbfc64b63c3ceb81(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fbfc64b63c3ceb81"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fbfc64b63c3ceb81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FBFC64B63C3CEB81,
        GROUP_NAME,
        "count_rust_https_www_github_com_fbfc64b63c3ceb81"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fbfc64b63c3ceb81)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fbfc64b63c3ceb81)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fbfc64b63c3ceb81)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fbfc64b63c3ceb81)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fbfc64b63c3ceb81)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fbfc64b63c3ceb81)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fbfc64b63c3ceb81)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fbfc64b63c3ceb81)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fbfc64b63c3ceb81)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fbfc64b63c3ceb81)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fbfc64b63c3ceb81)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fbfc64b63c3ceb81)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fbfc64b63c3ceb81)]
    fn reference_fbfc64b63c3ceb81(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fbfc64b63c3ceb81"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3430902f8c715cb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3430902F8C715CB3,
        GROUP_NAME,
        "count_pcre_create_junction_table_for_3430902f8c715cb3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3430902f8c715cb3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3430902f8c715cb3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3430902f8c715cb3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3430902f8c715cb3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3430902f8c715cb3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3430902f8c715cb3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3430902f8c715cb3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3430902f8c715cb3)]
    #[bench::space_run(args = (8usize), setup = setup_native_3430902f8c715cb3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3430902f8c715cb3)]
    #[bench::alternating(args = (10usize), setup = setup_native_3430902f8c715cb3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3430902f8c715cb3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3430902f8c715cb3)]
    fn native_3430902f8c715cb3(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3430902f8c715cb3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3430902f8c715cb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3430902F8C715CB3,
        GROUP_NAME,
        "count_rust_create_junction_table_for_3430902f8c715cb3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3430902f8c715cb3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3430902f8c715cb3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3430902f8c715cb3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3430902f8c715cb3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3430902f8c715cb3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3430902f8c715cb3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3430902f8c715cb3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3430902f8c715cb3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3430902f8c715cb3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3430902f8c715cb3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3430902f8c715cb3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3430902f8c715cb3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3430902f8c715cb3)]
    fn rust_3430902f8c715cb3(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3430902f8c715cb3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3430902f8c715cb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3430902F8C715CB3,
        GROUP_NAME,
        "count_rust_create_junction_table_for_3430902f8c715cb3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3430902f8c715cb3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3430902f8c715cb3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3430902f8c715cb3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3430902f8c715cb3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3430902f8c715cb3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3430902f8c715cb3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3430902f8c715cb3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3430902f8c715cb3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3430902f8c715cb3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3430902f8c715cb3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3430902f8c715cb3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3430902f8c715cb3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3430902f8c715cb3)]
    fn reference_3430902f8c715cb3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3430902f8c715cb3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9008c4175cf50c8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9008C4175CF50C8C,
        GROUP_NAME,
        "count_rust_https_www_non_gnu_9008c4175cf50c8c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9008c4175cf50c8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9008c4175cf50c8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9008c4175cf50c8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9008c4175cf50c8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9008c4175cf50c8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9008c4175cf50c8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9008c4175cf50c8c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9008c4175cf50c8c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9008c4175cf50c8c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9008c4175cf50c8c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9008c4175cf50c8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9008c4175cf50c8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9008c4175cf50c8c)]
    fn rust_9008c4175cf50c8c(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9008c4175cf50c8c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9008c4175cf50c8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9008C4175CF50C8C,
        GROUP_NAME,
        "count_rust_https_www_non_gnu_9008c4175cf50c8c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9008c4175cf50c8c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9008c4175cf50c8c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9008c4175cf50c8c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9008c4175cf50c8c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9008c4175cf50c8c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9008c4175cf50c8c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9008c4175cf50c8c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9008c4175cf50c8c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9008c4175cf50c8c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9008c4175cf50c8c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9008c4175cf50c8c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9008c4175cf50c8c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9008c4175cf50c8c)]
    fn reference_9008c4175cf50c8c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9008c4175cf50c8c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9d39cfc09e57527f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9D39CFC09E57527F,
        GROUP_NAME,
        "count_rust_https_www_gitlab_com_9d39cfc09e57527f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9d39cfc09e57527f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d39cfc09e57527f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d39cfc09e57527f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d39cfc09e57527f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d39cfc09e57527f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d39cfc09e57527f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d39cfc09e57527f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d39cfc09e57527f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d39cfc09e57527f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d39cfc09e57527f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d39cfc09e57527f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d39cfc09e57527f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d39cfc09e57527f)]
    fn rust_9d39cfc09e57527f(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d39cfc09e57527f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d39cfc09e57527f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D39CFC09E57527F,
        GROUP_NAME,
        "count_rust_https_www_gitlab_com_9d39cfc09e57527f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d39cfc09e57527f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d39cfc09e57527f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d39cfc09e57527f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d39cfc09e57527f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d39cfc09e57527f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d39cfc09e57527f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d39cfc09e57527f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d39cfc09e57527f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d39cfc09e57527f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d39cfc09e57527f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d39cfc09e57527f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d39cfc09e57527f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d39cfc09e57527f)]
    fn reference_9d39cfc09e57527f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d39cfc09e57527f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9c41794d3f58cd45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9C41794D3F58CD45,
        GROUP_NAME,
        "count_rust_require_s_w_9c41794d3f58cd45"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9c41794d3f58cd45)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9c41794d3f58cd45)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9c41794d3f58cd45)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9c41794d3f58cd45)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9c41794d3f58cd45)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9c41794d3f58cd45)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9c41794d3f58cd45)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9c41794d3f58cd45)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9c41794d3f58cd45)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9c41794d3f58cd45)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9c41794d3f58cd45)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9c41794d3f58cd45)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9c41794d3f58cd45)]
    fn rust_9c41794d3f58cd45(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9c41794d3f58cd45"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9c41794d3f58cd45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9C41794D3F58CD45,
        GROUP_NAME,
        "count_rust_require_s_w_9c41794d3f58cd45"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9c41794d3f58cd45)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9c41794d3f58cd45)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9c41794d3f58cd45)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9c41794d3f58cd45)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9c41794d3f58cd45)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9c41794d3f58cd45)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9c41794d3f58cd45)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9c41794d3f58cd45)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9c41794d3f58cd45)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9c41794d3f58cd45)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9c41794d3f58cd45)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9c41794d3f58cd45)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9c41794d3f58cd45)]
    fn reference_9c41794d3f58cd45(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9c41794d3f58cd45"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a055e612ed19a02e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_A055E612ED19A02E, GROUP_NAME, "count_pcre_w_w_a055e612ed19a02e")]
    #[bench::empty(args = (0usize), setup = setup_native_a055e612ed19a02e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a055e612ed19a02e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a055e612ed19a02e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a055e612ed19a02e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a055e612ed19a02e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a055e612ed19a02e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a055e612ed19a02e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a055e612ed19a02e)]
    #[bench::space_run(args = (8usize), setup = setup_native_a055e612ed19a02e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a055e612ed19a02e)]
    #[bench::alternating(args = (10usize), setup = setup_native_a055e612ed19a02e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a055e612ed19a02e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a055e612ed19a02e)]
    fn native_a055e612ed19a02e(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a055e612ed19a02e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a055e612ed19a02e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A055E612ED19A02E, GROUP_NAME, "count_rust_w_w_a055e612ed19a02e")]
    #[bench::empty(args = (0usize), setup = setup_rust_a055e612ed19a02e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a055e612ed19a02e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a055e612ed19a02e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a055e612ed19a02e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a055e612ed19a02e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a055e612ed19a02e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a055e612ed19a02e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a055e612ed19a02e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a055e612ed19a02e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a055e612ed19a02e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a055e612ed19a02e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a055e612ed19a02e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a055e612ed19a02e)]
    fn rust_a055e612ed19a02e(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a055e612ed19a02e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a055e612ed19a02e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A055E612ED19A02E,
        GROUP_NAME,
        "count_rust_w_w_a055e612ed19a02e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a055e612ed19a02e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a055e612ed19a02e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a055e612ed19a02e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a055e612ed19a02e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a055e612ed19a02e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a055e612ed19a02e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a055e612ed19a02e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a055e612ed19a02e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a055e612ed19a02e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a055e612ed19a02e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a055e612ed19a02e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a055e612ed19a02e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a055e612ed19a02e)]
    fn reference_a055e612ed19a02e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a055e612ed19a02e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6f9cd2e4c2f9641f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6F9CD2E4C2F9641F,
        GROUP_NAME,
        "count_pcre_http_1_d_d_6f9cd2e4c2f9641f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6f9cd2e4c2f9641f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6f9cd2e4c2f9641f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6f9cd2e4c2f9641f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6f9cd2e4c2f9641f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6f9cd2e4c2f9641f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6f9cd2e4c2f9641f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6f9cd2e4c2f9641f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6f9cd2e4c2f9641f)]
    #[bench::space_run(args = (8usize), setup = setup_native_6f9cd2e4c2f9641f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6f9cd2e4c2f9641f)]
    #[bench::alternating(args = (10usize), setup = setup_native_6f9cd2e4c2f9641f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6f9cd2e4c2f9641f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6f9cd2e4c2f9641f)]
    fn native_6f9cd2e4c2f9641f(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6f9cd2e4c2f9641f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6f9cd2e4c2f9641f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6F9CD2E4C2F9641F,
        GROUP_NAME,
        "count_rust_http_1_d_d_6f9cd2e4c2f9641f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6f9cd2e4c2f9641f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6f9cd2e4c2f9641f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6f9cd2e4c2f9641f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6f9cd2e4c2f9641f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6f9cd2e4c2f9641f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6f9cd2e4c2f9641f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6f9cd2e4c2f9641f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6f9cd2e4c2f9641f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6f9cd2e4c2f9641f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6f9cd2e4c2f9641f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6f9cd2e4c2f9641f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6f9cd2e4c2f9641f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6f9cd2e4c2f9641f)]
    fn rust_6f9cd2e4c2f9641f(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6f9cd2e4c2f9641f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6f9cd2e4c2f9641f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6F9CD2E4C2F9641F,
        GROUP_NAME,
        "count_rust_http_1_d_d_6f9cd2e4c2f9641f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6f9cd2e4c2f9641f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6f9cd2e4c2f9641f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6f9cd2e4c2f9641f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6f9cd2e4c2f9641f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6f9cd2e4c2f9641f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6f9cd2e4c2f9641f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6f9cd2e4c2f9641f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6f9cd2e4c2f9641f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6f9cd2e4c2f9641f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6f9cd2e4c2f9641f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6f9cd2e4c2f9641f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6f9cd2e4c2f9641f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6f9cd2e4c2f9641f)]
    fn reference_6f9cd2e4c2f9641f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6f9cd2e4c2f9641f"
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
                criterion::BenchmarkId::new(NATIVE_D89DCCCD88F16C78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d89dcccd88f16c78(regime);
                    bencher.iter(|| native_d89dcccd88f16c78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D89DCCCD88F16C78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d89dcccd88f16c78(regime);
                    bencher.iter(|| rust_d89dcccd88f16c78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D89DCCCD88F16C78.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d89dcccd88f16c78(regime);
                    bencher.iter(|| reference_d89dcccd88f16c78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C1296C97579F9A27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c1296c97579f9a27(regime);
                    bencher.iter(|| native_c1296c97579f9a27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C1296C97579F9A27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c1296c97579f9a27(regime);
                    bencher.iter(|| rust_c1296c97579f9a27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C1296C97579F9A27.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c1296c97579f9a27(regime);
                    bencher.iter(|| reference_c1296c97579f9a27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DE079884C328033B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_de079884c328033b(regime);
                    bencher.iter(|| native_de079884c328033b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DE079884C328033B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_de079884c328033b(regime);
                    bencher.iter(|| rust_de079884c328033b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DE079884C328033B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_de079884c328033b(regime);
                    bencher.iter(|| reference_de079884c328033b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_37CA40051993E52B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_37ca40051993e52b(regime);
                    bencher.iter(|| native_37ca40051993e52b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_37CA40051993E52B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_37ca40051993e52b(regime);
                    bencher.iter(|| rust_37ca40051993e52b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_37CA40051993E52B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_37ca40051993e52b(regime);
                    bencher.iter(|| reference_37ca40051993e52b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_81DE078EF3E6820B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_81de078ef3e6820b(regime);
                    bencher.iter(|| native_81de078ef3e6820b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_81DE078EF3E6820B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_81de078ef3e6820b(regime);
                    bencher.iter(|| rust_81de078ef3e6820b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_81DE078EF3E6820B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_81de078ef3e6820b(regime);
                    bencher.iter(|| reference_81de078ef3e6820b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3F305993E7F0A312.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3f305993e7f0a312(regime);
                    bencher.iter(|| native_3f305993e7f0a312(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3F305993E7F0A312.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3f305993e7f0a312(regime);
                    bencher.iter(|| rust_3f305993e7f0a312(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F305993E7F0A312.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f305993e7f0a312(regime);
                    bencher.iter(|| reference_3f305993e7f0a312(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A898D567A163DE82.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a898d567a163de82(regime);
                    bencher.iter(|| native_a898d567a163de82(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A898D567A163DE82.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a898d567a163de82(regime);
                    bencher.iter(|| rust_a898d567a163de82(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A898D567A163DE82.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a898d567a163de82(regime);
                    bencher.iter(|| reference_a898d567a163de82(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7BF29E6CF1DF59B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7bf29e6cf1df59b2(regime);
                    bencher.iter(|| rust_7bf29e6cf1df59b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7BF29E6CF1DF59B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7bf29e6cf1df59b2(regime);
                    bencher.iter(|| reference_7bf29e6cf1df59b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4603A4E8FD93A61B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4603a4e8fd93a61b(regime);
                    bencher.iter(|| native_4603a4e8fd93a61b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4603A4E8FD93A61B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4603a4e8fd93a61b(regime);
                    bencher.iter(|| rust_4603a4e8fd93a61b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4603A4E8FD93A61B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4603a4e8fd93a61b(regime);
                    bencher.iter(|| reference_4603a4e8fd93a61b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6C0C65C95A91FF41.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6c0c65c95a91ff41(regime);
                    bencher.iter(|| native_6c0c65c95a91ff41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C0C65C95A91FF41.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c0c65c95a91ff41(regime);
                    bencher.iter(|| rust_6c0c65c95a91ff41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C0C65C95A91FF41.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c0c65c95a91ff41(regime);
                    bencher.iter(|| reference_6c0c65c95a91ff41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C0FB747039C6E072.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c0fb747039c6e072(regime);
                    bencher.iter(|| native_c0fb747039c6e072(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C0FB747039C6E072.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c0fb747039c6e072(regime);
                    bencher.iter(|| rust_c0fb747039c6e072(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C0FB747039C6E072.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c0fb747039c6e072(regime);
                    bencher.iter(|| reference_c0fb747039c6e072(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D511F7F4447EFB1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d511f7f4447efb1b(regime);
                    bencher.iter(|| native_d511f7f4447efb1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D511F7F4447EFB1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d511f7f4447efb1b(regime);
                    bencher.iter(|| rust_d511f7f4447efb1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D511F7F4447EFB1B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d511f7f4447efb1b(regime);
                    bencher.iter(|| reference_d511f7f4447efb1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E8666406E3F363F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e8666406e3f363f4(regime);
                    bencher.iter(|| native_e8666406e3f363f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E8666406E3F363F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e8666406e3f363f4(regime);
                    bencher.iter(|| rust_e8666406e3f363f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E8666406E3F363F4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e8666406e3f363f4(regime);
                    bencher.iter(|| reference_e8666406e3f363f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ACFA1BFC8A6FF446.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_acfa1bfc8a6ff446(regime);
                    bencher.iter(|| native_acfa1bfc8a6ff446(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ACFA1BFC8A6FF446.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_acfa1bfc8a6ff446(regime);
                    bencher.iter(|| rust_acfa1bfc8a6ff446(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ACFA1BFC8A6FF446.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_acfa1bfc8a6ff446(regime);
                    bencher.iter(|| reference_acfa1bfc8a6ff446(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EFF1C6805127D913.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eff1c6805127d913(regime);
                    bencher.iter(|| native_eff1c6805127d913(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EFF1C6805127D913.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eff1c6805127d913(regime);
                    bencher.iter(|| rust_eff1c6805127d913(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EFF1C6805127D913.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eff1c6805127d913(regime);
                    bencher.iter(|| reference_eff1c6805127d913(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0775FF6AB268FFB1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0775ff6ab268ffb1(regime);
                    bencher.iter(|| native_0775ff6ab268ffb1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0775FF6AB268FFB1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0775ff6ab268ffb1(regime);
                    bencher.iter(|| rust_0775ff6ab268ffb1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0775FF6AB268FFB1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0775ff6ab268ffb1(regime);
                    bencher.iter(|| reference_0775ff6ab268ffb1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_10B2E2E1E0B23136.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_10b2e2e1e0b23136(regime);
                    bencher.iter(|| native_10b2e2e1e0b23136(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_10B2E2E1E0B23136.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_10b2e2e1e0b23136(regime);
                    bencher.iter(|| rust_10b2e2e1e0b23136(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_10B2E2E1E0B23136.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_10b2e2e1e0b23136(regime);
                    bencher.iter(|| reference_10b2e2e1e0b23136(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_562A858DD7111FA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_562a858dd7111fa3(regime);
                    bencher.iter(|| native_562a858dd7111fa3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_562A858DD7111FA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_562a858dd7111fa3(regime);
                    bencher.iter(|| rust_562a858dd7111fa3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_562A858DD7111FA3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_562a858dd7111fa3(regime);
                    bencher.iter(|| reference_562a858dd7111fa3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_663EDB2CA4B061CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_663edb2ca4b061ca(regime);
                    bencher.iter(|| native_663edb2ca4b061ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_663EDB2CA4B061CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_663edb2ca4b061ca(regime);
                    bencher.iter(|| rust_663edb2ca4b061ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_663EDB2CA4B061CA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_663edb2ca4b061ca(regime);
                    bencher.iter(|| reference_663edb2ca4b061ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_500DDF2D0D45C254.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_500ddf2d0d45c254(regime);
                    bencher.iter(|| rust_500ddf2d0d45c254(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_500DDF2D0D45C254.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_500ddf2d0d45c254(regime);
                    bencher.iter(|| reference_500ddf2d0d45c254(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6BD5A7202CA0F3E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6bd5a7202ca0f3e3(regime);
                    bencher.iter(|| rust_6bd5a7202ca0f3e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6BD5A7202CA0F3E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6bd5a7202ca0f3e3(regime);
                    bencher.iter(|| reference_6bd5a7202ca0f3e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C367D924678D8A52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c367d924678d8a52(regime);
                    bencher.iter(|| rust_c367d924678d8a52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C367D924678D8A52.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c367d924678d8a52(regime);
                    bencher.iter(|| reference_c367d924678d8a52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0CC8D1942025127D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0cc8d1942025127d(regime);
                    bencher.iter(|| rust_0cc8d1942025127d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0CC8D1942025127D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0cc8d1942025127d(regime);
                    bencher.iter(|| reference_0cc8d1942025127d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1F7F582842981ED1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1f7f582842981ed1(regime);
                    bencher.iter(|| native_1f7f582842981ed1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1F7F582842981ED1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1f7f582842981ed1(regime);
                    bencher.iter(|| rust_1f7f582842981ed1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1F7F582842981ED1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1f7f582842981ed1(regime);
                    bencher.iter(|| reference_1f7f582842981ed1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7493726039DB665A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7493726039db665a(regime);
                    bencher.iter(|| rust_7493726039db665a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7493726039DB665A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7493726039db665a(regime);
                    bencher.iter(|| reference_7493726039db665a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FBFC64B63C3CEB81.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fbfc64b63c3ceb81(regime);
                    bencher.iter(|| rust_fbfc64b63c3ceb81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FBFC64B63C3CEB81.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fbfc64b63c3ceb81(regime);
                    bencher.iter(|| reference_fbfc64b63c3ceb81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3430902F8C715CB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3430902f8c715cb3(regime);
                    bencher.iter(|| native_3430902f8c715cb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3430902F8C715CB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3430902f8c715cb3(regime);
                    bencher.iter(|| rust_3430902f8c715cb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3430902F8C715CB3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3430902f8c715cb3(regime);
                    bencher.iter(|| reference_3430902f8c715cb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9008C4175CF50C8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9008c4175cf50c8c(regime);
                    bencher.iter(|| rust_9008c4175cf50c8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9008C4175CF50C8C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9008c4175cf50c8c(regime);
                    bencher.iter(|| reference_9008c4175cf50c8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9D39CFC09E57527F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d39cfc09e57527f(regime);
                    bencher.iter(|| rust_9d39cfc09e57527f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D39CFC09E57527F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d39cfc09e57527f(regime);
                    bencher.iter(|| reference_9d39cfc09e57527f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9C41794D3F58CD45.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9c41794d3f58cd45(regime);
                    bencher.iter(|| rust_9c41794d3f58cd45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9C41794D3F58CD45.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9c41794d3f58cd45(regime);
                    bencher.iter(|| reference_9c41794d3f58cd45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A055E612ED19A02E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a055e612ed19a02e(regime);
                    bencher.iter(|| native_a055e612ed19a02e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A055E612ED19A02E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a055e612ed19a02e(regime);
                    bencher.iter(|| rust_a055e612ed19a02e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A055E612ED19A02E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a055e612ed19a02e(regime);
                    bencher.iter(|| reference_a055e612ed19a02e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6F9CD2E4C2F9641F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6f9cd2e4c2f9641f(regime);
                    bencher.iter(|| native_6f9cd2e4c2f9641f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6F9CD2E4C2F9641F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6f9cd2e4c2f9641f(regime);
                    bencher.iter(|| rust_6f9cd2e4c2f9641f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6F9CD2E4C2F9641F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6f9cd2e4c2f9641f(regime);
                    bencher.iter(|| reference_6f9cd2e4c2f9641f(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_D89DCCCD88F16C78 , RUST_D89DCCCD88F16C78 , REFERENCE_D89DCCCD88F16C78 , NATIVE_C1296C97579F9A27 , RUST_C1296C97579F9A27 , REFERENCE_C1296C97579F9A27 , NATIVE_DE079884C328033B , RUST_DE079884C328033B , REFERENCE_DE079884C328033B , NATIVE_37CA40051993E52B , RUST_37CA40051993E52B , REFERENCE_37CA40051993E52B , NATIVE_81DE078EF3E6820B , RUST_81DE078EF3E6820B , REFERENCE_81DE078EF3E6820B , NATIVE_3F305993E7F0A312 , RUST_3F305993E7F0A312 , REFERENCE_3F305993E7F0A312 , NATIVE_A898D567A163DE82 , RUST_A898D567A163DE82 , REFERENCE_A898D567A163DE82 , RUST_7BF29E6CF1DF59B2 , REFERENCE_7BF29E6CF1DF59B2 , NATIVE_4603A4E8FD93A61B , RUST_4603A4E8FD93A61B , REFERENCE_4603A4E8FD93A61B , NATIVE_6C0C65C95A91FF41 , RUST_6C0C65C95A91FF41 , REFERENCE_6C0C65C95A91FF41 , NATIVE_C0FB747039C6E072 , RUST_C0FB747039C6E072 , REFERENCE_C0FB747039C6E072 , NATIVE_D511F7F4447EFB1B , RUST_D511F7F4447EFB1B , REFERENCE_D511F7F4447EFB1B , NATIVE_E8666406E3F363F4 , RUST_E8666406E3F363F4 , REFERENCE_E8666406E3F363F4 , NATIVE_ACFA1BFC8A6FF446 , RUST_ACFA1BFC8A6FF446 , REFERENCE_ACFA1BFC8A6FF446 , NATIVE_EFF1C6805127D913 , RUST_EFF1C6805127D913 , REFERENCE_EFF1C6805127D913 , NATIVE_0775FF6AB268FFB1 , RUST_0775FF6AB268FFB1 , REFERENCE_0775FF6AB268FFB1 , NATIVE_10B2E2E1E0B23136 , RUST_10B2E2E1E0B23136 , REFERENCE_10B2E2E1E0B23136 , NATIVE_562A858DD7111FA3 , RUST_562A858DD7111FA3 , REFERENCE_562A858DD7111FA3 , NATIVE_663EDB2CA4B061CA , RUST_663EDB2CA4B061CA , REFERENCE_663EDB2CA4B061CA , RUST_500DDF2D0D45C254 , REFERENCE_500DDF2D0D45C254 , RUST_6BD5A7202CA0F3E3 , REFERENCE_6BD5A7202CA0F3E3 , RUST_C367D924678D8A52 , REFERENCE_C367D924678D8A52 , RUST_0CC8D1942025127D , REFERENCE_0CC8D1942025127D , NATIVE_1F7F582842981ED1 , RUST_1F7F582842981ED1 , REFERENCE_1F7F582842981ED1 , RUST_7493726039DB665A , REFERENCE_7493726039DB665A , RUST_FBFC64B63C3CEB81 , REFERENCE_FBFC64B63C3CEB81 , NATIVE_3430902F8C715CB3 , RUST_3430902F8C715CB3 , REFERENCE_3430902F8C715CB3 , RUST_9008C4175CF50C8C , REFERENCE_9008C4175CF50C8C , RUST_9D39CFC09E57527F , REFERENCE_9D39CFC09E57527F , RUST_9C41794D3F58CD45 , REFERENCE_9C41794D3F58CD45 , NATIVE_A055E612ED19A02E , RUST_A055E612ED19A02E , REFERENCE_A055E612ED19A02E , NATIVE_6F9CD2E4C2F9641F , RUST_6F9CD2E4C2F9641F , REFERENCE_6F9CD2E4C2F9641F] , } , } ,);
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
