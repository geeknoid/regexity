//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_001";
regexity::regex!(Native0, "(?<wiki_page>[\\/\\w-]+)", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(?<wiki_page>[\\/\\w-]+)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "([[[:alpha:]]\\d]+)", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "([[[:alpha:]]\\d]+)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(?<token>[\\w+\\-.@]+)", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(?<token>[\\w+\\-.@]+)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "((\\d{1,2})-(\\w{3})-(\\d{2,4})).", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "((\\d{1,2})-(\\w{3})-(\\d{2,4})).", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "([a-zA-Z0-9_]+\\\\[a-zA-Z0-9_]+)\\\\(.+)",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "([a-zA-Z0-9_]+\\\\[a-zA-Z0-9_]+)\\\\(.+)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(?<dirname>[^/]+/lib)(?<rest>.*)", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(?<dirname>[^/]+/lib)(?<rest>.*)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(.+\\n)([^\\n]*)", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(.+\\n)([^\\n]*)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(.+\\.pod)/(.+)", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(.+\\.pod)/(.+)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(\\w+_enable)=", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(\\w+_enable)=", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(\\d+\\.\\d+\\.\\d+)\\s+(\\d{4}-\\d{2}-\\d{2})\\s",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "(\\d+\\.\\d+\\.\\d+)\\s+(\\d{4}-\\d{2}-\\d{2})\\s",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "(.+_.*)-(\\d.*)", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(.+_.*)-(\\d.*)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "([MS]?IE) (\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "([MS]?IE) (\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "(Symbian[Oo][Ss])[/ ](\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "(Symbian[Oo][Ss])[/ ](\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "(Black[bB]erry)\\s?(\\d+)", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "(Black[bB]erry)\\s?(\\d+)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(H[Ii]Browser)\\/v(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(H[Ii]Browser)\\/v(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "(Touch[Pp]ad)/\\d+\\.\\d+", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "(Touch[Pp]ad)/\\d+\\.\\d+", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "(dbip-[a-zA-Z0-9_]+)(?:-lite)?-\\d{4}-\\d{2}",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "(dbip-[a-zA-Z0-9_]+)(?:-lite)?-\\d{4}-\\d{2}",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "(sub\\s+)main'(\\w+)", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "(sub\\s+)main'(\\w+)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "(KIN\\.[^ ]+) (\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "(KIN\\.[^ ]+) (\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "(#define\\s+VERSION_STRING\\s+)\".*\"",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "(#define\\s+VERSION_STRING\\s+)\".*\"",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "(Python/3\\.\\d{1,3} aiohttp)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "(Python/3\\.\\d{1,3} aiohttp)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "(\\)[\\s]*):([\\s]*\\{)", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "(\\)[\\s]*):([\\s]*\\{)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "(@\\s*[^\\s(]+)(\\()", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "(@\\s*[^\\s(]+)(\\()", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "(<object[^>]*>)\\s*", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "(<object[^>]*>)\\s*", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "(<head[^>]*>)\\n*", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "(<head[^>]*>)\\n*", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "(url\\s*\\(\\s*['\"]?\\s*)([^'\"\\)]+)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "(url\\s*\\(\\s*['\"]?\\s*)([^'\"\\)]+)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "(<base.*href=[\"']?)([hftps]{3,5}://[a-z0-9/.%-]+)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "(<base.*href=[\"']?)([hftps]{3,5}://[a-z0-9/.%-]+)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "(https?:\\/\\/)(.*)", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "(https?:\\/\\/)(.*)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "(<img\\s[^>]*?src=[\"'])([^\"']+)([\"'])",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "(<img\\s[^>]*?src=[\"'])([^\"']+)([\"'])",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "([\\$\\@%&*])'(\\w+)", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "([\\$\\@%&*])'(\\w+)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "(?<key>.+?)=(?<value>.*)", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "(?<key>.+?)=(?<value>.*)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "(.+?) CHANGE", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "(.+?) CHANGE", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 1377usize,
        id: "8440ce889d7ab4fb",
        pattern: "(?<wiki_page>[\\/\\w-]+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/app/models/concerns/referable.rb",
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
        index: 2388usize,
        id: "d3a0c284b18a4eb7",
        pattern: "([[[:alpha:]]\\d]+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activesupport/lib/active_support/inflector/methods.rb",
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
        index: 1368usize,
        id: "fc517e6898b7c2fc",
        pattern: "(?<token>[\\w+\\-.@]+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/tap_constants.rb",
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
        index: 596usize,
        id: "5878c3167382f07c",
        pattern: "((\\d{1,2})-(\\w{3})-(\\d{2,4})).",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/SeqIO/gbxml.pm",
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
        index: 2551usize,
        id: "2989f9ab22f2a858",
        pattern: "([a-zA-Z0-9_]+\\\\[a-zA-Z0-9_]+)\\\\(.+)",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/lib/Drupal/Core/Command/GenerateProxyClassCommand.php",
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
        index: 1318usize,
        id: "5de161670d423e61",
        pattern: "(?<dirname>[^/]+/lib)(?<rest>.*)",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/lib/jekyll/liquid_renderer.rb",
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
        index: 730usize,
        id: "be9abb7900a6fc32",
        pattern: "(.+\\n)([^\\n]*)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/IPC/Cmd.pm",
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
        index: 729usize,
        id: "4d45e4d4b03f840b",
        pattern: "(.+\\.pod)/(.+)",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/lib/RT/Pod/HTML.pm",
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
        index: 2869usize,
        id: "a8b957c472e91ea1",
        pattern: "(\\w+_enable)=",
        engine: "Ruby Onigmo",
        url: "https://github.com/chef/chef/blob/7660208e142a6c48eaee90b27a19e4f88624bee0/lib/chef/provider/service/freebsd.rb",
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
        index: 2766usize,
        id: "0637647de7d69f43",
        pattern: "(\\d+\\.\\d+\\.\\d+)\\s+(\\d{4}-\\d{2}-\\d{2})\\s",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/check_compliance.pl",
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
        index: 731usize,
        id: "4cdebfd190391ca8",
        pattern: "(.+_.*)-(\\d.*)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/CPAN/DistnameInfo.pm",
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
        index: 2383usize,
        id: "a826321dbc83fb11",
        pattern: "([MS]?IE) (\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 2174usize,
        id: "45dc3778eeb2dc4c",
        pattern: "(Symbian[Oo][Ss])[/ ](\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 1851usize,
        id: "aeab2c6b87466fa9",
        pattern: "(Black[bB]erry)\\s?(\\d+)",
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
        index: 1965usize,
        id: "aa9b4bff8afb14a3",
        pattern: "(H[Ii]Browser)\\/v(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 2194usize,
        id: "38980a3e95edf4af",
        pattern: "(Touch[Pp]ad)/\\d+\\.\\d+",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 3038usize,
        id: "d288f249625e463c",
        pattern: "(dbip-[a-zA-Z0-9_]+)(?:-lite)?-\\d{4}-\\d{2}",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/plugins/GeoIp2/GeoIP2AutoUpdater.php",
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
        index: 3193usize,
        id: "ce8f0e08f9dc565d",
        pattern: "(sub\\s+)main'(\\w+)",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/utils/pl2pm.PL",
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
        index: 1998usize,
        id: "fb2714d3c6b2b80f",
        pattern: "(KIN\\.[^ ]+) (\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 515usize,
        id: "dcb68ee4537b0f7a",
        pattern: "(#define\\s+VERSION_STRING\\s+)\".*\"",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/spamc/version.h.pl",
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
        index: 2109usize,
        id: "855cad5a5581f084",
        pattern: "(Python/3\\.\\d{1,3} aiohttp)/(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 2601usize,
        id: "5b2f8dffe9997ead",
        pattern: "(\\)[\\s]*):([\\s]*\\{)",
        engine: "PHP PCRE2",
        url: "https://github.com/vimeo/psalm/blob/7385c402699026d000ccce5f96415257c0ccc0d0/src/Psalm/Internal/PhpVisitor/PartialParserVisitor.php",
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
        index: 1786usize,
        id: "803d1bdc5f20985e",
        pattern: "(@\\s*[^\\s(]+)(\\()",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/georgewfraser/java-language-server/blob/58daaa29a0e2fe22764283607da6801cf8b493b9/lib/java.tmLanguage.json",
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
        index: 807usize,
        id: "2701148165ab71ee",
        pattern: "(<object[^>]*>)\\s*",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 800usize,
        id: "f55ad940f0466e36",
        pattern: "(<head[^>]*>)\\n*",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/include/rcmail_output_html.php",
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
        index: 3228usize,
        id: "150a42f9c2390344",
        pattern: "(url\\s*\\(\\s*['\"]?\\s*)([^'\"\\)]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/script-loader.php",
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
        index: 792usize,
        id: "db5896f2d7736619",
        pattern: "(<base.*href=[\"']?)([hftps]{3,5}://[a-z0-9/.%-]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_washtml.php",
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
        index: 3078usize,
        id: "80e908de2c1b88bb",
        pattern: "(https?:\\/\\/)(.*)",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/View/Users/logout401.ctp",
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
        index: 805usize,
        id: "e9aefa5a599da288",
        pattern: "(<img\\s[^>]*?src=[\"'])([^\"']+)([\"'])",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/services/feeds/assemble_article_markdown.rb",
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
        index: 2394usize,
        id: "7804aa98849255d3",
        pattern: "([\\$\\@%&*])'(\\w+)",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/utils/pl2pm.PL",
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
        index: 1332usize,
        id: "6b8ccf01d8f45cae",
        pattern: "(?<key>.+?)=(?<value>.*)",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Routing/Router.php",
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
        index: 719usize,
        id: "4efc95aa06f3ee64",
        pattern: "(.+?) CHANGE",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/src/PrestaShopBundle/Command/UpdateSchemaCommand.php",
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
    fn setup_native_8440ce889d7ab4fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8440CE889D7AB4FB,
        GROUP_NAME,
        "count_pcre_wiki_page_w_8440ce889d7ab4fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8440ce889d7ab4fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8440ce889d7ab4fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8440ce889d7ab4fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8440ce889d7ab4fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8440ce889d7ab4fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8440ce889d7ab4fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8440ce889d7ab4fb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8440ce889d7ab4fb)]
    #[bench::space_run(args = (8usize), setup = setup_native_8440ce889d7ab4fb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8440ce889d7ab4fb)]
    #[bench::alternating(args = (10usize), setup = setup_native_8440ce889d7ab4fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8440ce889d7ab4fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8440ce889d7ab4fb)]
    fn native_8440ce889d7ab4fb(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8440ce889d7ab4fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8440ce889d7ab4fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8440CE889D7AB4FB,
        GROUP_NAME,
        "count_rust_wiki_page_w_8440ce889d7ab4fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8440ce889d7ab4fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8440ce889d7ab4fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8440ce889d7ab4fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8440ce889d7ab4fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8440ce889d7ab4fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8440ce889d7ab4fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8440ce889d7ab4fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8440ce889d7ab4fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8440ce889d7ab4fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8440ce889d7ab4fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8440ce889d7ab4fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8440ce889d7ab4fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8440ce889d7ab4fb)]
    fn rust_8440ce889d7ab4fb(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8440ce889d7ab4fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8440ce889d7ab4fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8440CE889D7AB4FB,
        GROUP_NAME,
        "count_rust_wiki_page_w_8440ce889d7ab4fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8440ce889d7ab4fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8440ce889d7ab4fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8440ce889d7ab4fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8440ce889d7ab4fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8440ce889d7ab4fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8440ce889d7ab4fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8440ce889d7ab4fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8440ce889d7ab4fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8440ce889d7ab4fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8440ce889d7ab4fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8440ce889d7ab4fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8440ce889d7ab4fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8440ce889d7ab4fb)]
    fn reference_8440ce889d7ab4fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8440ce889d7ab4fb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d3a0c284b18a4eb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D3A0C284B18A4EB7,
        GROUP_NAME,
        "count_pcre_alpha_d_d3a0c284b18a4eb7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d3a0c284b18a4eb7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d3a0c284b18a4eb7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d3a0c284b18a4eb7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d3a0c284b18a4eb7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d3a0c284b18a4eb7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d3a0c284b18a4eb7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d3a0c284b18a4eb7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d3a0c284b18a4eb7)]
    #[bench::space_run(args = (8usize), setup = setup_native_d3a0c284b18a4eb7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d3a0c284b18a4eb7)]
    #[bench::alternating(args = (10usize), setup = setup_native_d3a0c284b18a4eb7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d3a0c284b18a4eb7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d3a0c284b18a4eb7)]
    fn native_d3a0c284b18a4eb7(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d3a0c284b18a4eb7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d3a0c284b18a4eb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D3A0C284B18A4EB7,
        GROUP_NAME,
        "count_rust_alpha_d_d3a0c284b18a4eb7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d3a0c284b18a4eb7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d3a0c284b18a4eb7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d3a0c284b18a4eb7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d3a0c284b18a4eb7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d3a0c284b18a4eb7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d3a0c284b18a4eb7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d3a0c284b18a4eb7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d3a0c284b18a4eb7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d3a0c284b18a4eb7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d3a0c284b18a4eb7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d3a0c284b18a4eb7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d3a0c284b18a4eb7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d3a0c284b18a4eb7)]
    fn rust_d3a0c284b18a4eb7(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d3a0c284b18a4eb7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d3a0c284b18a4eb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D3A0C284B18A4EB7,
        GROUP_NAME,
        "count_rust_alpha_d_d3a0c284b18a4eb7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d3a0c284b18a4eb7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d3a0c284b18a4eb7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d3a0c284b18a4eb7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d3a0c284b18a4eb7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d3a0c284b18a4eb7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d3a0c284b18a4eb7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d3a0c284b18a4eb7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d3a0c284b18a4eb7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d3a0c284b18a4eb7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d3a0c284b18a4eb7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d3a0c284b18a4eb7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d3a0c284b18a4eb7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d3a0c284b18a4eb7)]
    fn reference_d3a0c284b18a4eb7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d3a0c284b18a4eb7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fc517e6898b7c2fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FC517E6898B7C2FC,
        GROUP_NAME,
        "count_pcre_token_w_fc517e6898b7c2fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fc517e6898b7c2fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fc517e6898b7c2fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fc517e6898b7c2fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fc517e6898b7c2fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fc517e6898b7c2fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fc517e6898b7c2fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fc517e6898b7c2fc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fc517e6898b7c2fc)]
    #[bench::space_run(args = (8usize), setup = setup_native_fc517e6898b7c2fc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fc517e6898b7c2fc)]
    #[bench::alternating(args = (10usize), setup = setup_native_fc517e6898b7c2fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fc517e6898b7c2fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fc517e6898b7c2fc)]
    fn native_fc517e6898b7c2fc(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fc517e6898b7c2fc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fc517e6898b7c2fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FC517E6898B7C2FC,
        GROUP_NAME,
        "count_rust_token_w_fc517e6898b7c2fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fc517e6898b7c2fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fc517e6898b7c2fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fc517e6898b7c2fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fc517e6898b7c2fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fc517e6898b7c2fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fc517e6898b7c2fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fc517e6898b7c2fc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fc517e6898b7c2fc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fc517e6898b7c2fc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fc517e6898b7c2fc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fc517e6898b7c2fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fc517e6898b7c2fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fc517e6898b7c2fc)]
    fn rust_fc517e6898b7c2fc(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fc517e6898b7c2fc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc517e6898b7c2fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC517E6898B7C2FC,
        GROUP_NAME,
        "count_rust_token_w_fc517e6898b7c2fc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc517e6898b7c2fc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc517e6898b7c2fc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc517e6898b7c2fc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc517e6898b7c2fc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc517e6898b7c2fc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc517e6898b7c2fc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc517e6898b7c2fc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc517e6898b7c2fc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc517e6898b7c2fc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc517e6898b7c2fc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc517e6898b7c2fc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc517e6898b7c2fc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc517e6898b7c2fc)]
    fn reference_fc517e6898b7c2fc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc517e6898b7c2fc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5878c3167382f07c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5878C3167382F07C,
        GROUP_NAME,
        "count_pcre_d_1_2_w_5878c3167382f07c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5878c3167382f07c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5878c3167382f07c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5878c3167382f07c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5878c3167382f07c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5878c3167382f07c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5878c3167382f07c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5878c3167382f07c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5878c3167382f07c)]
    #[bench::space_run(args = (8usize), setup = setup_native_5878c3167382f07c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5878c3167382f07c)]
    #[bench::alternating(args = (10usize), setup = setup_native_5878c3167382f07c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5878c3167382f07c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5878c3167382f07c)]
    fn native_5878c3167382f07c(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5878c3167382f07c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5878c3167382f07c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5878C3167382F07C,
        GROUP_NAME,
        "count_rust_d_1_2_w_5878c3167382f07c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5878c3167382f07c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5878c3167382f07c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5878c3167382f07c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5878c3167382f07c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5878c3167382f07c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5878c3167382f07c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5878c3167382f07c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5878c3167382f07c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5878c3167382f07c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5878c3167382f07c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5878c3167382f07c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5878c3167382f07c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5878c3167382f07c)]
    fn rust_5878c3167382f07c(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5878c3167382f07c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5878c3167382f07c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5878C3167382F07C,
        GROUP_NAME,
        "count_rust_d_1_2_w_5878c3167382f07c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5878c3167382f07c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5878c3167382f07c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5878c3167382f07c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5878c3167382f07c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5878c3167382f07c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5878c3167382f07c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5878c3167382f07c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5878c3167382f07c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5878c3167382f07c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5878c3167382f07c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5878c3167382f07c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5878c3167382f07c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5878c3167382f07c)]
    fn reference_5878c3167382f07c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5878c3167382f07c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2989f9ab22f2a858(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2989F9AB22F2A858,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_2989f9ab22f2a858"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2989f9ab22f2a858)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2989f9ab22f2a858)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2989f9ab22f2a858)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2989f9ab22f2a858)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2989f9ab22f2a858)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2989f9ab22f2a858)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2989f9ab22f2a858)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2989f9ab22f2a858)]
    #[bench::space_run(args = (8usize), setup = setup_native_2989f9ab22f2a858)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2989f9ab22f2a858)]
    #[bench::alternating(args = (10usize), setup = setup_native_2989f9ab22f2a858)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2989f9ab22f2a858)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2989f9ab22f2a858)]
    fn native_2989f9ab22f2a858(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2989f9ab22f2a858"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2989f9ab22f2a858(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2989F9AB22F2A858,
        GROUP_NAME,
        "count_rust_a_za_z0_9_2989f9ab22f2a858"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2989f9ab22f2a858)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2989f9ab22f2a858)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2989f9ab22f2a858)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2989f9ab22f2a858)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2989f9ab22f2a858)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2989f9ab22f2a858)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2989f9ab22f2a858)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2989f9ab22f2a858)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2989f9ab22f2a858)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2989f9ab22f2a858)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2989f9ab22f2a858)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2989f9ab22f2a858)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2989f9ab22f2a858)]
    fn rust_2989f9ab22f2a858(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2989f9ab22f2a858"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2989f9ab22f2a858(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2989F9AB22F2A858,
        GROUP_NAME,
        "count_rust_a_za_z0_9_2989f9ab22f2a858"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2989f9ab22f2a858)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2989f9ab22f2a858)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2989f9ab22f2a858)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2989f9ab22f2a858)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2989f9ab22f2a858)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2989f9ab22f2a858)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2989f9ab22f2a858)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2989f9ab22f2a858)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2989f9ab22f2a858)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2989f9ab22f2a858)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2989f9ab22f2a858)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2989f9ab22f2a858)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2989f9ab22f2a858)]
    fn reference_2989f9ab22f2a858(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2989f9ab22f2a858"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5de161670d423e61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5DE161670D423E61,
        GROUP_NAME,
        "count_pcre_dirname_lib_rest_5de161670d423e61"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5de161670d423e61)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5de161670d423e61)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5de161670d423e61)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5de161670d423e61)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5de161670d423e61)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5de161670d423e61)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5de161670d423e61)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5de161670d423e61)]
    #[bench::space_run(args = (8usize), setup = setup_native_5de161670d423e61)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5de161670d423e61)]
    #[bench::alternating(args = (10usize), setup = setup_native_5de161670d423e61)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5de161670d423e61)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5de161670d423e61)]
    fn native_5de161670d423e61(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5de161670d423e61"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5de161670d423e61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5DE161670D423E61,
        GROUP_NAME,
        "count_rust_dirname_lib_rest_5de161670d423e61"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5de161670d423e61)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5de161670d423e61)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5de161670d423e61)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5de161670d423e61)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5de161670d423e61)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5de161670d423e61)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5de161670d423e61)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5de161670d423e61)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5de161670d423e61)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5de161670d423e61)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5de161670d423e61)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5de161670d423e61)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5de161670d423e61)]
    fn rust_5de161670d423e61(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5de161670d423e61"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5de161670d423e61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5DE161670D423E61,
        GROUP_NAME,
        "count_rust_dirname_lib_rest_5de161670d423e61"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5de161670d423e61)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5de161670d423e61)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5de161670d423e61)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5de161670d423e61)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5de161670d423e61)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5de161670d423e61)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5de161670d423e61)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5de161670d423e61)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5de161670d423e61)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5de161670d423e61)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5de161670d423e61)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5de161670d423e61)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5de161670d423e61)]
    fn reference_5de161670d423e61(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5de161670d423e61"
        );
        std::hint::black_box(result)
    }
    fn setup_native_be9abb7900a6fc32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_BE9ABB7900A6FC32, GROUP_NAME, "count_pcre_n_n_be9abb7900a6fc32")]
    #[bench::empty(args = (0usize), setup = setup_native_be9abb7900a6fc32)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_be9abb7900a6fc32)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_be9abb7900a6fc32)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_be9abb7900a6fc32)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_be9abb7900a6fc32)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_be9abb7900a6fc32)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_be9abb7900a6fc32)]
    #[bench::zero_run(args = (7usize), setup = setup_native_be9abb7900a6fc32)]
    #[bench::space_run(args = (8usize), setup = setup_native_be9abb7900a6fc32)]
    #[bench::newline_run(args = (9usize), setup = setup_native_be9abb7900a6fc32)]
    #[bench::alternating(args = (10usize), setup = setup_native_be9abb7900a6fc32)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_be9abb7900a6fc32)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_be9abb7900a6fc32)]
    fn native_be9abb7900a6fc32(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_be9abb7900a6fc32"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be9abb7900a6fc32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BE9ABB7900A6FC32, GROUP_NAME, "count_rust_n_n_be9abb7900a6fc32")]
    #[bench::empty(args = (0usize), setup = setup_rust_be9abb7900a6fc32)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be9abb7900a6fc32)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be9abb7900a6fc32)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be9abb7900a6fc32)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be9abb7900a6fc32)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be9abb7900a6fc32)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be9abb7900a6fc32)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be9abb7900a6fc32)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be9abb7900a6fc32)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be9abb7900a6fc32)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be9abb7900a6fc32)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be9abb7900a6fc32)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be9abb7900a6fc32)]
    fn rust_be9abb7900a6fc32(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be9abb7900a6fc32"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be9abb7900a6fc32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE9ABB7900A6FC32,
        GROUP_NAME,
        "count_rust_n_n_be9abb7900a6fc32"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be9abb7900a6fc32)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be9abb7900a6fc32)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be9abb7900a6fc32)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be9abb7900a6fc32)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be9abb7900a6fc32)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be9abb7900a6fc32)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be9abb7900a6fc32)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be9abb7900a6fc32)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be9abb7900a6fc32)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be9abb7900a6fc32)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be9abb7900a6fc32)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be9abb7900a6fc32)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be9abb7900a6fc32)]
    fn reference_be9abb7900a6fc32(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be9abb7900a6fc32"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4d45e4d4b03f840b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_4D45E4D4B03F840B, GROUP_NAME, "count_pcre_pod_4d45e4d4b03f840b")]
    #[bench::empty(args = (0usize), setup = setup_native_4d45e4d4b03f840b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4d45e4d4b03f840b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4d45e4d4b03f840b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4d45e4d4b03f840b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4d45e4d4b03f840b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4d45e4d4b03f840b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4d45e4d4b03f840b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4d45e4d4b03f840b)]
    #[bench::space_run(args = (8usize), setup = setup_native_4d45e4d4b03f840b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4d45e4d4b03f840b)]
    #[bench::alternating(args = (10usize), setup = setup_native_4d45e4d4b03f840b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4d45e4d4b03f840b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4d45e4d4b03f840b)]
    fn native_4d45e4d4b03f840b(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4d45e4d4b03f840b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4d45e4d4b03f840b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4D45E4D4B03F840B, GROUP_NAME, "count_rust_pod_4d45e4d4b03f840b")]
    #[bench::empty(args = (0usize), setup = setup_rust_4d45e4d4b03f840b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4d45e4d4b03f840b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4d45e4d4b03f840b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4d45e4d4b03f840b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4d45e4d4b03f840b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4d45e4d4b03f840b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4d45e4d4b03f840b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4d45e4d4b03f840b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4d45e4d4b03f840b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4d45e4d4b03f840b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4d45e4d4b03f840b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4d45e4d4b03f840b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4d45e4d4b03f840b)]
    fn rust_4d45e4d4b03f840b(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4d45e4d4b03f840b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4d45e4d4b03f840b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4D45E4D4B03F840B,
        GROUP_NAME,
        "count_rust_pod_4d45e4d4b03f840b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4d45e4d4b03f840b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4d45e4d4b03f840b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4d45e4d4b03f840b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4d45e4d4b03f840b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4d45e4d4b03f840b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4d45e4d4b03f840b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4d45e4d4b03f840b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4d45e4d4b03f840b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4d45e4d4b03f840b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4d45e4d4b03f840b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4d45e4d4b03f840b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4d45e4d4b03f840b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4d45e4d4b03f840b)]
    fn reference_4d45e4d4b03f840b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4d45e4d4b03f840b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a8b957c472e91ea1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A8B957C472E91EA1,
        GROUP_NAME,
        "count_pcre_w_enable_a8b957c472e91ea1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a8b957c472e91ea1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a8b957c472e91ea1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a8b957c472e91ea1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a8b957c472e91ea1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a8b957c472e91ea1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a8b957c472e91ea1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a8b957c472e91ea1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a8b957c472e91ea1)]
    #[bench::space_run(args = (8usize), setup = setup_native_a8b957c472e91ea1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a8b957c472e91ea1)]
    #[bench::alternating(args = (10usize), setup = setup_native_a8b957c472e91ea1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a8b957c472e91ea1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a8b957c472e91ea1)]
    fn native_a8b957c472e91ea1(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a8b957c472e91ea1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a8b957c472e91ea1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A8B957C472E91EA1,
        GROUP_NAME,
        "count_rust_w_enable_a8b957c472e91ea1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a8b957c472e91ea1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a8b957c472e91ea1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a8b957c472e91ea1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a8b957c472e91ea1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a8b957c472e91ea1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a8b957c472e91ea1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a8b957c472e91ea1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a8b957c472e91ea1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a8b957c472e91ea1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a8b957c472e91ea1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a8b957c472e91ea1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a8b957c472e91ea1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a8b957c472e91ea1)]
    fn rust_a8b957c472e91ea1(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a8b957c472e91ea1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a8b957c472e91ea1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A8B957C472E91EA1,
        GROUP_NAME,
        "count_rust_w_enable_a8b957c472e91ea1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a8b957c472e91ea1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a8b957c472e91ea1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a8b957c472e91ea1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a8b957c472e91ea1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a8b957c472e91ea1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a8b957c472e91ea1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a8b957c472e91ea1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a8b957c472e91ea1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a8b957c472e91ea1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a8b957c472e91ea1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a8b957c472e91ea1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a8b957c472e91ea1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a8b957c472e91ea1)]
    fn reference_a8b957c472e91ea1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a8b957c472e91ea1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0637647de7d69f43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0637647DE7D69F43,
        GROUP_NAME,
        "count_pcre_d_d_d_s_0637647de7d69f43"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0637647de7d69f43)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0637647de7d69f43)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0637647de7d69f43)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0637647de7d69f43)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0637647de7d69f43)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0637647de7d69f43)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0637647de7d69f43)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0637647de7d69f43)]
    #[bench::space_run(args = (8usize), setup = setup_native_0637647de7d69f43)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0637647de7d69f43)]
    #[bench::alternating(args = (10usize), setup = setup_native_0637647de7d69f43)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0637647de7d69f43)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0637647de7d69f43)]
    fn native_0637647de7d69f43(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0637647de7d69f43"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0637647de7d69f43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0637647DE7D69F43,
        GROUP_NAME,
        "count_rust_d_d_d_s_0637647de7d69f43"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0637647de7d69f43)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0637647de7d69f43)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0637647de7d69f43)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0637647de7d69f43)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0637647de7d69f43)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0637647de7d69f43)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0637647de7d69f43)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0637647de7d69f43)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0637647de7d69f43)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0637647de7d69f43)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0637647de7d69f43)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0637647de7d69f43)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0637647de7d69f43)]
    fn rust_0637647de7d69f43(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0637647de7d69f43"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0637647de7d69f43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0637647DE7D69F43,
        GROUP_NAME,
        "count_rust_d_d_d_s_0637647de7d69f43"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0637647de7d69f43)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0637647de7d69f43)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0637647de7d69f43)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0637647de7d69f43)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0637647de7d69f43)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0637647de7d69f43)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0637647de7d69f43)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0637647de7d69f43)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0637647de7d69f43)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0637647de7d69f43)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0637647de7d69f43)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0637647de7d69f43)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0637647de7d69f43)]
    fn reference_0637647de7d69f43(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0637647de7d69f43"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4cdebfd190391ca8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_4CDEBFD190391CA8, GROUP_NAME, "count_pcre_d_4cdebfd190391ca8")]
    #[bench::empty(args = (0usize), setup = setup_native_4cdebfd190391ca8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4cdebfd190391ca8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4cdebfd190391ca8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4cdebfd190391ca8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4cdebfd190391ca8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4cdebfd190391ca8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4cdebfd190391ca8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4cdebfd190391ca8)]
    #[bench::space_run(args = (8usize), setup = setup_native_4cdebfd190391ca8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4cdebfd190391ca8)]
    #[bench::alternating(args = (10usize), setup = setup_native_4cdebfd190391ca8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4cdebfd190391ca8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4cdebfd190391ca8)]
    fn native_4cdebfd190391ca8(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4cdebfd190391ca8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4cdebfd190391ca8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4CDEBFD190391CA8, GROUP_NAME, "count_rust_d_4cdebfd190391ca8")]
    #[bench::empty(args = (0usize), setup = setup_rust_4cdebfd190391ca8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4cdebfd190391ca8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4cdebfd190391ca8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4cdebfd190391ca8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4cdebfd190391ca8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4cdebfd190391ca8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4cdebfd190391ca8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4cdebfd190391ca8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4cdebfd190391ca8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4cdebfd190391ca8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4cdebfd190391ca8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4cdebfd190391ca8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4cdebfd190391ca8)]
    fn rust_4cdebfd190391ca8(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4cdebfd190391ca8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4cdebfd190391ca8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4CDEBFD190391CA8,
        GROUP_NAME,
        "count_rust_d_4cdebfd190391ca8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4cdebfd190391ca8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4cdebfd190391ca8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4cdebfd190391ca8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4cdebfd190391ca8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4cdebfd190391ca8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4cdebfd190391ca8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4cdebfd190391ca8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4cdebfd190391ca8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4cdebfd190391ca8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4cdebfd190391ca8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4cdebfd190391ca8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4cdebfd190391ca8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4cdebfd190391ca8)]
    fn reference_4cdebfd190391ca8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4cdebfd190391ca8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a826321dbc83fb11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A826321DBC83FB11,
        GROUP_NAME,
        "count_pcre_ms_ie_d_d_a826321dbc83fb11"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a826321dbc83fb11)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a826321dbc83fb11)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a826321dbc83fb11)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a826321dbc83fb11)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a826321dbc83fb11)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a826321dbc83fb11)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a826321dbc83fb11)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a826321dbc83fb11)]
    #[bench::space_run(args = (8usize), setup = setup_native_a826321dbc83fb11)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a826321dbc83fb11)]
    #[bench::alternating(args = (10usize), setup = setup_native_a826321dbc83fb11)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a826321dbc83fb11)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a826321dbc83fb11)]
    fn native_a826321dbc83fb11(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a826321dbc83fb11"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a826321dbc83fb11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A826321DBC83FB11,
        GROUP_NAME,
        "count_rust_ms_ie_d_d_a826321dbc83fb11"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a826321dbc83fb11)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a826321dbc83fb11)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a826321dbc83fb11)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a826321dbc83fb11)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a826321dbc83fb11)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a826321dbc83fb11)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a826321dbc83fb11)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a826321dbc83fb11)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a826321dbc83fb11)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a826321dbc83fb11)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a826321dbc83fb11)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a826321dbc83fb11)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a826321dbc83fb11)]
    fn rust_a826321dbc83fb11(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a826321dbc83fb11"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a826321dbc83fb11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A826321DBC83FB11,
        GROUP_NAME,
        "count_rust_ms_ie_d_d_a826321dbc83fb11"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a826321dbc83fb11)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a826321dbc83fb11)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a826321dbc83fb11)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a826321dbc83fb11)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a826321dbc83fb11)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a826321dbc83fb11)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a826321dbc83fb11)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a826321dbc83fb11)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a826321dbc83fb11)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a826321dbc83fb11)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a826321dbc83fb11)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a826321dbc83fb11)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a826321dbc83fb11)]
    fn reference_a826321dbc83fb11(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a826321dbc83fb11"
        );
        std::hint::black_box(result)
    }
    fn setup_native_45dc3778eeb2dc4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_45DC3778EEB2DC4C,
        GROUP_NAME,
        "count_pcre_symbian_oo_ss_d_45dc3778eeb2dc4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_45dc3778eeb2dc4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_45dc3778eeb2dc4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_45dc3778eeb2dc4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_45dc3778eeb2dc4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_45dc3778eeb2dc4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_45dc3778eeb2dc4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_45dc3778eeb2dc4c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_45dc3778eeb2dc4c)]
    #[bench::space_run(args = (8usize), setup = setup_native_45dc3778eeb2dc4c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_45dc3778eeb2dc4c)]
    #[bench::alternating(args = (10usize), setup = setup_native_45dc3778eeb2dc4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_45dc3778eeb2dc4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_45dc3778eeb2dc4c)]
    fn native_45dc3778eeb2dc4c(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_45dc3778eeb2dc4c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_45dc3778eeb2dc4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_45DC3778EEB2DC4C,
        GROUP_NAME,
        "count_rust_symbian_oo_ss_d_45dc3778eeb2dc4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_45dc3778eeb2dc4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_45dc3778eeb2dc4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_45dc3778eeb2dc4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_45dc3778eeb2dc4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_45dc3778eeb2dc4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_45dc3778eeb2dc4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_45dc3778eeb2dc4c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_45dc3778eeb2dc4c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_45dc3778eeb2dc4c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_45dc3778eeb2dc4c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_45dc3778eeb2dc4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_45dc3778eeb2dc4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_45dc3778eeb2dc4c)]
    fn rust_45dc3778eeb2dc4c(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_45dc3778eeb2dc4c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_45dc3778eeb2dc4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_45DC3778EEB2DC4C,
        GROUP_NAME,
        "count_rust_symbian_oo_ss_d_45dc3778eeb2dc4c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_45dc3778eeb2dc4c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_45dc3778eeb2dc4c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_45dc3778eeb2dc4c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_45dc3778eeb2dc4c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_45dc3778eeb2dc4c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_45dc3778eeb2dc4c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_45dc3778eeb2dc4c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_45dc3778eeb2dc4c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_45dc3778eeb2dc4c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_45dc3778eeb2dc4c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_45dc3778eeb2dc4c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_45dc3778eeb2dc4c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_45dc3778eeb2dc4c)]
    fn reference_45dc3778eeb2dc4c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_45dc3778eeb2dc4c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aeab2c6b87466fa9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AEAB2C6B87466FA9,
        GROUP_NAME,
        "count_pcre_black_bb_erry_s_aeab2c6b87466fa9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aeab2c6b87466fa9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aeab2c6b87466fa9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aeab2c6b87466fa9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aeab2c6b87466fa9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aeab2c6b87466fa9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aeab2c6b87466fa9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aeab2c6b87466fa9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aeab2c6b87466fa9)]
    #[bench::space_run(args = (8usize), setup = setup_native_aeab2c6b87466fa9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aeab2c6b87466fa9)]
    #[bench::alternating(args = (10usize), setup = setup_native_aeab2c6b87466fa9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aeab2c6b87466fa9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aeab2c6b87466fa9)]
    fn native_aeab2c6b87466fa9(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aeab2c6b87466fa9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aeab2c6b87466fa9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AEAB2C6B87466FA9,
        GROUP_NAME,
        "count_rust_black_bb_erry_s_aeab2c6b87466fa9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aeab2c6b87466fa9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aeab2c6b87466fa9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aeab2c6b87466fa9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aeab2c6b87466fa9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aeab2c6b87466fa9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aeab2c6b87466fa9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aeab2c6b87466fa9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aeab2c6b87466fa9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aeab2c6b87466fa9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aeab2c6b87466fa9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aeab2c6b87466fa9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aeab2c6b87466fa9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aeab2c6b87466fa9)]
    fn rust_aeab2c6b87466fa9(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aeab2c6b87466fa9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aeab2c6b87466fa9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AEAB2C6B87466FA9,
        GROUP_NAME,
        "count_rust_black_bb_erry_s_aeab2c6b87466fa9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aeab2c6b87466fa9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aeab2c6b87466fa9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aeab2c6b87466fa9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aeab2c6b87466fa9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aeab2c6b87466fa9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aeab2c6b87466fa9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aeab2c6b87466fa9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aeab2c6b87466fa9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aeab2c6b87466fa9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aeab2c6b87466fa9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aeab2c6b87466fa9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aeab2c6b87466fa9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aeab2c6b87466fa9)]
    fn reference_aeab2c6b87466fa9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aeab2c6b87466fa9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aa9b4bff8afb14a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AA9B4BFF8AFB14A3,
        GROUP_NAME,
        "count_pcre_h_ii_browser_v_aa9b4bff8afb14a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aa9b4bff8afb14a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aa9b4bff8afb14a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aa9b4bff8afb14a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aa9b4bff8afb14a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aa9b4bff8afb14a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aa9b4bff8afb14a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aa9b4bff8afb14a3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aa9b4bff8afb14a3)]
    #[bench::space_run(args = (8usize), setup = setup_native_aa9b4bff8afb14a3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aa9b4bff8afb14a3)]
    #[bench::alternating(args = (10usize), setup = setup_native_aa9b4bff8afb14a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aa9b4bff8afb14a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aa9b4bff8afb14a3)]
    fn native_aa9b4bff8afb14a3(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aa9b4bff8afb14a3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aa9b4bff8afb14a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AA9B4BFF8AFB14A3,
        GROUP_NAME,
        "count_rust_h_ii_browser_v_aa9b4bff8afb14a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aa9b4bff8afb14a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aa9b4bff8afb14a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aa9b4bff8afb14a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aa9b4bff8afb14a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aa9b4bff8afb14a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aa9b4bff8afb14a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aa9b4bff8afb14a3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aa9b4bff8afb14a3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aa9b4bff8afb14a3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aa9b4bff8afb14a3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aa9b4bff8afb14a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aa9b4bff8afb14a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aa9b4bff8afb14a3)]
    fn rust_aa9b4bff8afb14a3(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aa9b4bff8afb14a3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aa9b4bff8afb14a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AA9B4BFF8AFB14A3,
        GROUP_NAME,
        "count_rust_h_ii_browser_v_aa9b4bff8afb14a3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aa9b4bff8afb14a3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aa9b4bff8afb14a3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aa9b4bff8afb14a3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aa9b4bff8afb14a3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aa9b4bff8afb14a3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aa9b4bff8afb14a3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aa9b4bff8afb14a3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aa9b4bff8afb14a3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aa9b4bff8afb14a3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aa9b4bff8afb14a3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aa9b4bff8afb14a3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aa9b4bff8afb14a3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aa9b4bff8afb14a3)]
    fn reference_aa9b4bff8afb14a3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aa9b4bff8afb14a3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_38980a3e95edf4af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_38980A3E95EDF4AF,
        GROUP_NAME,
        "count_pcre_touch_pp_ad_d_38980a3e95edf4af"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_38980a3e95edf4af)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_38980a3e95edf4af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_38980a3e95edf4af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_38980a3e95edf4af)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_38980a3e95edf4af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_38980a3e95edf4af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_38980a3e95edf4af)]
    #[bench::zero_run(args = (7usize), setup = setup_native_38980a3e95edf4af)]
    #[bench::space_run(args = (8usize), setup = setup_native_38980a3e95edf4af)]
    #[bench::newline_run(args = (9usize), setup = setup_native_38980a3e95edf4af)]
    #[bench::alternating(args = (10usize), setup = setup_native_38980a3e95edf4af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_38980a3e95edf4af)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_38980a3e95edf4af)]
    fn native_38980a3e95edf4af(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_38980a3e95edf4af"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_38980a3e95edf4af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_38980A3E95EDF4AF,
        GROUP_NAME,
        "count_rust_touch_pp_ad_d_38980a3e95edf4af"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_38980a3e95edf4af)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_38980a3e95edf4af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_38980a3e95edf4af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_38980a3e95edf4af)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_38980a3e95edf4af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_38980a3e95edf4af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_38980a3e95edf4af)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_38980a3e95edf4af)]
    #[bench::space_run(args = (8usize), setup = setup_rust_38980a3e95edf4af)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_38980a3e95edf4af)]
    #[bench::alternating(args = (10usize), setup = setup_rust_38980a3e95edf4af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_38980a3e95edf4af)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_38980a3e95edf4af)]
    fn rust_38980a3e95edf4af(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_38980a3e95edf4af"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_38980a3e95edf4af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_38980A3E95EDF4AF,
        GROUP_NAME,
        "count_rust_touch_pp_ad_d_38980a3e95edf4af"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_38980a3e95edf4af)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_38980a3e95edf4af)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_38980a3e95edf4af)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_38980a3e95edf4af)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_38980a3e95edf4af)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_38980a3e95edf4af)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_38980a3e95edf4af)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_38980a3e95edf4af)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_38980a3e95edf4af)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_38980a3e95edf4af)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_38980a3e95edf4af)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_38980a3e95edf4af)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_38980a3e95edf4af)]
    fn reference_38980a3e95edf4af(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_38980a3e95edf4af"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d288f249625e463c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D288F249625E463C,
        GROUP_NAME,
        "count_pcre_dbip_a_za_z0_d288f249625e463c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d288f249625e463c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d288f249625e463c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d288f249625e463c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d288f249625e463c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d288f249625e463c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d288f249625e463c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d288f249625e463c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d288f249625e463c)]
    #[bench::space_run(args = (8usize), setup = setup_native_d288f249625e463c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d288f249625e463c)]
    #[bench::alternating(args = (10usize), setup = setup_native_d288f249625e463c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d288f249625e463c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d288f249625e463c)]
    fn native_d288f249625e463c(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d288f249625e463c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d288f249625e463c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D288F249625E463C,
        GROUP_NAME,
        "count_rust_dbip_a_za_z0_d288f249625e463c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d288f249625e463c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d288f249625e463c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d288f249625e463c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d288f249625e463c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d288f249625e463c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d288f249625e463c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d288f249625e463c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d288f249625e463c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d288f249625e463c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d288f249625e463c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d288f249625e463c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d288f249625e463c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d288f249625e463c)]
    fn rust_d288f249625e463c(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d288f249625e463c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d288f249625e463c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D288F249625E463C,
        GROUP_NAME,
        "count_rust_dbip_a_za_z0_d288f249625e463c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d288f249625e463c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d288f249625e463c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d288f249625e463c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d288f249625e463c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d288f249625e463c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d288f249625e463c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d288f249625e463c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d288f249625e463c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d288f249625e463c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d288f249625e463c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d288f249625e463c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d288f249625e463c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d288f249625e463c)]
    fn reference_d288f249625e463c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d288f249625e463c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ce8f0e08f9dc565d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CE8F0E08F9DC565D,
        GROUP_NAME,
        "count_pcre_sub_s_main_w_ce8f0e08f9dc565d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ce8f0e08f9dc565d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ce8f0e08f9dc565d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ce8f0e08f9dc565d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ce8f0e08f9dc565d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ce8f0e08f9dc565d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ce8f0e08f9dc565d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ce8f0e08f9dc565d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ce8f0e08f9dc565d)]
    #[bench::space_run(args = (8usize), setup = setup_native_ce8f0e08f9dc565d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ce8f0e08f9dc565d)]
    #[bench::alternating(args = (10usize), setup = setup_native_ce8f0e08f9dc565d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ce8f0e08f9dc565d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ce8f0e08f9dc565d)]
    fn native_ce8f0e08f9dc565d(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ce8f0e08f9dc565d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ce8f0e08f9dc565d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CE8F0E08F9DC565D,
        GROUP_NAME,
        "count_rust_sub_s_main_w_ce8f0e08f9dc565d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ce8f0e08f9dc565d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ce8f0e08f9dc565d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ce8f0e08f9dc565d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ce8f0e08f9dc565d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ce8f0e08f9dc565d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ce8f0e08f9dc565d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ce8f0e08f9dc565d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ce8f0e08f9dc565d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ce8f0e08f9dc565d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ce8f0e08f9dc565d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ce8f0e08f9dc565d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ce8f0e08f9dc565d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ce8f0e08f9dc565d)]
    fn rust_ce8f0e08f9dc565d(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ce8f0e08f9dc565d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ce8f0e08f9dc565d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CE8F0E08F9DC565D,
        GROUP_NAME,
        "count_rust_sub_s_main_w_ce8f0e08f9dc565d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ce8f0e08f9dc565d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ce8f0e08f9dc565d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ce8f0e08f9dc565d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ce8f0e08f9dc565d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ce8f0e08f9dc565d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ce8f0e08f9dc565d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ce8f0e08f9dc565d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ce8f0e08f9dc565d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ce8f0e08f9dc565d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ce8f0e08f9dc565d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ce8f0e08f9dc565d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ce8f0e08f9dc565d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ce8f0e08f9dc565d)]
    fn reference_ce8f0e08f9dc565d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ce8f0e08f9dc565d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fb2714d3c6b2b80f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FB2714D3C6B2B80F,
        GROUP_NAME,
        "count_pcre_kin_d_d_fb2714d3c6b2b80f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fb2714d3c6b2b80f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fb2714d3c6b2b80f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fb2714d3c6b2b80f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fb2714d3c6b2b80f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fb2714d3c6b2b80f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fb2714d3c6b2b80f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fb2714d3c6b2b80f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fb2714d3c6b2b80f)]
    #[bench::space_run(args = (8usize), setup = setup_native_fb2714d3c6b2b80f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fb2714d3c6b2b80f)]
    #[bench::alternating(args = (10usize), setup = setup_native_fb2714d3c6b2b80f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fb2714d3c6b2b80f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fb2714d3c6b2b80f)]
    fn native_fb2714d3c6b2b80f(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fb2714d3c6b2b80f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fb2714d3c6b2b80f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FB2714D3C6B2B80F,
        GROUP_NAME,
        "count_rust_kin_d_d_fb2714d3c6b2b80f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fb2714d3c6b2b80f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fb2714d3c6b2b80f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fb2714d3c6b2b80f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fb2714d3c6b2b80f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fb2714d3c6b2b80f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fb2714d3c6b2b80f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fb2714d3c6b2b80f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fb2714d3c6b2b80f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fb2714d3c6b2b80f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fb2714d3c6b2b80f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fb2714d3c6b2b80f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fb2714d3c6b2b80f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fb2714d3c6b2b80f)]
    fn rust_fb2714d3c6b2b80f(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fb2714d3c6b2b80f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fb2714d3c6b2b80f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FB2714D3C6B2B80F,
        GROUP_NAME,
        "count_rust_kin_d_d_fb2714d3c6b2b80f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fb2714d3c6b2b80f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fb2714d3c6b2b80f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fb2714d3c6b2b80f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fb2714d3c6b2b80f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fb2714d3c6b2b80f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fb2714d3c6b2b80f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fb2714d3c6b2b80f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fb2714d3c6b2b80f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fb2714d3c6b2b80f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fb2714d3c6b2b80f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fb2714d3c6b2b80f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fb2714d3c6b2b80f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fb2714d3c6b2b80f)]
    fn reference_fb2714d3c6b2b80f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fb2714d3c6b2b80f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dcb68ee4537b0f7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DCB68EE4537B0F7A,
        GROUP_NAME,
        "count_rust_define_s_version_string_dcb68ee4537b0f7a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dcb68ee4537b0f7a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dcb68ee4537b0f7a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dcb68ee4537b0f7a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dcb68ee4537b0f7a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dcb68ee4537b0f7a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dcb68ee4537b0f7a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dcb68ee4537b0f7a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dcb68ee4537b0f7a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dcb68ee4537b0f7a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dcb68ee4537b0f7a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dcb68ee4537b0f7a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dcb68ee4537b0f7a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dcb68ee4537b0f7a)]
    fn rust_dcb68ee4537b0f7a(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dcb68ee4537b0f7a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dcb68ee4537b0f7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DCB68EE4537B0F7A,
        GROUP_NAME,
        "count_rust_define_s_version_string_dcb68ee4537b0f7a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dcb68ee4537b0f7a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dcb68ee4537b0f7a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dcb68ee4537b0f7a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dcb68ee4537b0f7a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dcb68ee4537b0f7a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dcb68ee4537b0f7a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dcb68ee4537b0f7a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dcb68ee4537b0f7a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dcb68ee4537b0f7a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dcb68ee4537b0f7a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dcb68ee4537b0f7a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dcb68ee4537b0f7a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dcb68ee4537b0f7a)]
    fn reference_dcb68ee4537b0f7a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dcb68ee4537b0f7a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_855cad5a5581f084(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_855CAD5A5581F084,
        GROUP_NAME,
        "count_pcre_python_3_d_1_855cad5a5581f084"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_855cad5a5581f084)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_855cad5a5581f084)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_855cad5a5581f084)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_855cad5a5581f084)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_855cad5a5581f084)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_855cad5a5581f084)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_855cad5a5581f084)]
    #[bench::zero_run(args = (7usize), setup = setup_native_855cad5a5581f084)]
    #[bench::space_run(args = (8usize), setup = setup_native_855cad5a5581f084)]
    #[bench::newline_run(args = (9usize), setup = setup_native_855cad5a5581f084)]
    #[bench::alternating(args = (10usize), setup = setup_native_855cad5a5581f084)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_855cad5a5581f084)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_855cad5a5581f084)]
    fn native_855cad5a5581f084(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_855cad5a5581f084"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_855cad5a5581f084(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_855CAD5A5581F084,
        GROUP_NAME,
        "count_rust_python_3_d_1_855cad5a5581f084"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_855cad5a5581f084)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_855cad5a5581f084)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_855cad5a5581f084)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_855cad5a5581f084)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_855cad5a5581f084)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_855cad5a5581f084)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_855cad5a5581f084)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_855cad5a5581f084)]
    #[bench::space_run(args = (8usize), setup = setup_rust_855cad5a5581f084)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_855cad5a5581f084)]
    #[bench::alternating(args = (10usize), setup = setup_rust_855cad5a5581f084)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_855cad5a5581f084)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_855cad5a5581f084)]
    fn rust_855cad5a5581f084(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_855cad5a5581f084"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_855cad5a5581f084(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_855CAD5A5581F084,
        GROUP_NAME,
        "count_rust_python_3_d_1_855cad5a5581f084"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_855cad5a5581f084)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_855cad5a5581f084)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_855cad5a5581f084)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_855cad5a5581f084)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_855cad5a5581f084)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_855cad5a5581f084)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_855cad5a5581f084)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_855cad5a5581f084)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_855cad5a5581f084)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_855cad5a5581f084)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_855cad5a5581f084)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_855cad5a5581f084)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_855cad5a5581f084)]
    fn reference_855cad5a5581f084(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_855cad5a5581f084"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5b2f8dffe9997ead(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_5B2F8DFFE9997EAD, GROUP_NAME, "count_pcre_s_s_5b2f8dffe9997ead")]
    #[bench::empty(args = (0usize), setup = setup_native_5b2f8dffe9997ead)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5b2f8dffe9997ead)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5b2f8dffe9997ead)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5b2f8dffe9997ead)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5b2f8dffe9997ead)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5b2f8dffe9997ead)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5b2f8dffe9997ead)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5b2f8dffe9997ead)]
    #[bench::space_run(args = (8usize), setup = setup_native_5b2f8dffe9997ead)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5b2f8dffe9997ead)]
    #[bench::alternating(args = (10usize), setup = setup_native_5b2f8dffe9997ead)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5b2f8dffe9997ead)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5b2f8dffe9997ead)]
    fn native_5b2f8dffe9997ead(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5b2f8dffe9997ead"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5b2f8dffe9997ead(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5B2F8DFFE9997EAD, GROUP_NAME, "count_rust_s_s_5b2f8dffe9997ead")]
    #[bench::empty(args = (0usize), setup = setup_rust_5b2f8dffe9997ead)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5b2f8dffe9997ead)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5b2f8dffe9997ead)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5b2f8dffe9997ead)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5b2f8dffe9997ead)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5b2f8dffe9997ead)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5b2f8dffe9997ead)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5b2f8dffe9997ead)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5b2f8dffe9997ead)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5b2f8dffe9997ead)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5b2f8dffe9997ead)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5b2f8dffe9997ead)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5b2f8dffe9997ead)]
    fn rust_5b2f8dffe9997ead(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5b2f8dffe9997ead"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5b2f8dffe9997ead(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5B2F8DFFE9997EAD,
        GROUP_NAME,
        "count_rust_s_s_5b2f8dffe9997ead"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5b2f8dffe9997ead)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5b2f8dffe9997ead)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5b2f8dffe9997ead)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5b2f8dffe9997ead)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5b2f8dffe9997ead)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5b2f8dffe9997ead)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5b2f8dffe9997ead)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5b2f8dffe9997ead)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5b2f8dffe9997ead)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5b2f8dffe9997ead)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5b2f8dffe9997ead)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5b2f8dffe9997ead)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5b2f8dffe9997ead)]
    fn reference_5b2f8dffe9997ead(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5b2f8dffe9997ead"
        );
        std::hint::black_box(result)
    }
    fn setup_native_803d1bdc5f20985e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_803D1BDC5F20985E, GROUP_NAME, "count_pcre_s_s_803d1bdc5f20985e")]
    #[bench::empty(args = (0usize), setup = setup_native_803d1bdc5f20985e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_803d1bdc5f20985e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_803d1bdc5f20985e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_803d1bdc5f20985e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_803d1bdc5f20985e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_803d1bdc5f20985e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_803d1bdc5f20985e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_803d1bdc5f20985e)]
    #[bench::space_run(args = (8usize), setup = setup_native_803d1bdc5f20985e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_803d1bdc5f20985e)]
    #[bench::alternating(args = (10usize), setup = setup_native_803d1bdc5f20985e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_803d1bdc5f20985e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_803d1bdc5f20985e)]
    fn native_803d1bdc5f20985e(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_803d1bdc5f20985e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_803d1bdc5f20985e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_803D1BDC5F20985E, GROUP_NAME, "count_rust_s_s_803d1bdc5f20985e")]
    #[bench::empty(args = (0usize), setup = setup_rust_803d1bdc5f20985e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_803d1bdc5f20985e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_803d1bdc5f20985e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_803d1bdc5f20985e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_803d1bdc5f20985e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_803d1bdc5f20985e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_803d1bdc5f20985e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_803d1bdc5f20985e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_803d1bdc5f20985e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_803d1bdc5f20985e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_803d1bdc5f20985e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_803d1bdc5f20985e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_803d1bdc5f20985e)]
    fn rust_803d1bdc5f20985e(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_803d1bdc5f20985e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_803d1bdc5f20985e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_803D1BDC5F20985E,
        GROUP_NAME,
        "count_rust_s_s_803d1bdc5f20985e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_803d1bdc5f20985e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_803d1bdc5f20985e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_803d1bdc5f20985e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_803d1bdc5f20985e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_803d1bdc5f20985e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_803d1bdc5f20985e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_803d1bdc5f20985e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_803d1bdc5f20985e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_803d1bdc5f20985e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_803d1bdc5f20985e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_803d1bdc5f20985e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_803d1bdc5f20985e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_803d1bdc5f20985e)]
    fn reference_803d1bdc5f20985e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_803d1bdc5f20985e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2701148165ab71ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2701148165AB71EE,
        GROUP_NAME,
        "count_rust_object_s_2701148165ab71ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2701148165ab71ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2701148165ab71ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2701148165ab71ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2701148165ab71ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2701148165ab71ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2701148165ab71ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2701148165ab71ee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2701148165ab71ee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2701148165ab71ee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2701148165ab71ee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2701148165ab71ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2701148165ab71ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2701148165ab71ee)]
    fn rust_2701148165ab71ee(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2701148165ab71ee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2701148165ab71ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2701148165AB71EE,
        GROUP_NAME,
        "count_rust_object_s_2701148165ab71ee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2701148165ab71ee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2701148165ab71ee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2701148165ab71ee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2701148165ab71ee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2701148165ab71ee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2701148165ab71ee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2701148165ab71ee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2701148165ab71ee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2701148165ab71ee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2701148165ab71ee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2701148165ab71ee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2701148165ab71ee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2701148165ab71ee)]
    fn reference_2701148165ab71ee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2701148165ab71ee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f55ad940f0466e36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F55AD940F0466E36,
        GROUP_NAME,
        "count_rust_head_n_f55ad940f0466e36"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f55ad940f0466e36)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f55ad940f0466e36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f55ad940f0466e36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f55ad940f0466e36)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f55ad940f0466e36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f55ad940f0466e36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f55ad940f0466e36)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f55ad940f0466e36)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f55ad940f0466e36)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f55ad940f0466e36)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f55ad940f0466e36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f55ad940f0466e36)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f55ad940f0466e36)]
    fn rust_f55ad940f0466e36(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f55ad940f0466e36"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f55ad940f0466e36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F55AD940F0466E36,
        GROUP_NAME,
        "count_rust_head_n_f55ad940f0466e36"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f55ad940f0466e36)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f55ad940f0466e36)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f55ad940f0466e36)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f55ad940f0466e36)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f55ad940f0466e36)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f55ad940f0466e36)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f55ad940f0466e36)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f55ad940f0466e36)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f55ad940f0466e36)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f55ad940f0466e36)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f55ad940f0466e36)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f55ad940f0466e36)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f55ad940f0466e36)]
    fn reference_f55ad940f0466e36(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f55ad940f0466e36"
        );
        std::hint::black_box(result)
    }
    fn setup_native_150a42f9c2390344(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_150A42F9C2390344,
        GROUP_NAME,
        "count_pcre_url_s_s_s_150a42f9c2390344"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_150a42f9c2390344)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_150a42f9c2390344)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_150a42f9c2390344)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_150a42f9c2390344)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_150a42f9c2390344)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_150a42f9c2390344)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_150a42f9c2390344)]
    #[bench::zero_run(args = (7usize), setup = setup_native_150a42f9c2390344)]
    #[bench::space_run(args = (8usize), setup = setup_native_150a42f9c2390344)]
    #[bench::newline_run(args = (9usize), setup = setup_native_150a42f9c2390344)]
    #[bench::alternating(args = (10usize), setup = setup_native_150a42f9c2390344)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_150a42f9c2390344)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_150a42f9c2390344)]
    fn native_150a42f9c2390344(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_150a42f9c2390344"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_150a42f9c2390344(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_150A42F9C2390344,
        GROUP_NAME,
        "count_rust_url_s_s_s_150a42f9c2390344"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_150a42f9c2390344)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_150a42f9c2390344)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_150a42f9c2390344)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_150a42f9c2390344)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_150a42f9c2390344)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_150a42f9c2390344)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_150a42f9c2390344)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_150a42f9c2390344)]
    #[bench::space_run(args = (8usize), setup = setup_rust_150a42f9c2390344)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_150a42f9c2390344)]
    #[bench::alternating(args = (10usize), setup = setup_rust_150a42f9c2390344)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_150a42f9c2390344)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_150a42f9c2390344)]
    fn rust_150a42f9c2390344(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_150a42f9c2390344"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_150a42f9c2390344(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_150A42F9C2390344,
        GROUP_NAME,
        "count_rust_url_s_s_s_150a42f9c2390344"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_150a42f9c2390344)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_150a42f9c2390344)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_150a42f9c2390344)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_150a42f9c2390344)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_150a42f9c2390344)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_150a42f9c2390344)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_150a42f9c2390344)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_150a42f9c2390344)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_150a42f9c2390344)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_150a42f9c2390344)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_150a42f9c2390344)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_150a42f9c2390344)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_150a42f9c2390344)]
    fn reference_150a42f9c2390344(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_150a42f9c2390344"
        );
        std::hint::black_box(result)
    }
    fn setup_native_db5896f2d7736619(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DB5896F2D7736619,
        GROUP_NAME,
        "count_pcre_base_href_hftps_3_db5896f2d7736619"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_db5896f2d7736619)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_db5896f2d7736619)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_db5896f2d7736619)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_db5896f2d7736619)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_db5896f2d7736619)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_db5896f2d7736619)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_db5896f2d7736619)]
    #[bench::zero_run(args = (7usize), setup = setup_native_db5896f2d7736619)]
    #[bench::space_run(args = (8usize), setup = setup_native_db5896f2d7736619)]
    #[bench::newline_run(args = (9usize), setup = setup_native_db5896f2d7736619)]
    #[bench::alternating(args = (10usize), setup = setup_native_db5896f2d7736619)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_db5896f2d7736619)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_db5896f2d7736619)]
    fn native_db5896f2d7736619(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_db5896f2d7736619"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_db5896f2d7736619(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DB5896F2D7736619,
        GROUP_NAME,
        "count_rust_base_href_hftps_3_db5896f2d7736619"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_db5896f2d7736619)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_db5896f2d7736619)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_db5896f2d7736619)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_db5896f2d7736619)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_db5896f2d7736619)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_db5896f2d7736619)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_db5896f2d7736619)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_db5896f2d7736619)]
    #[bench::space_run(args = (8usize), setup = setup_rust_db5896f2d7736619)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_db5896f2d7736619)]
    #[bench::alternating(args = (10usize), setup = setup_rust_db5896f2d7736619)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_db5896f2d7736619)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_db5896f2d7736619)]
    fn rust_db5896f2d7736619(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_db5896f2d7736619"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_db5896f2d7736619(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DB5896F2D7736619,
        GROUP_NAME,
        "count_rust_base_href_hftps_3_db5896f2d7736619"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_db5896f2d7736619)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_db5896f2d7736619)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_db5896f2d7736619)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_db5896f2d7736619)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_db5896f2d7736619)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_db5896f2d7736619)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_db5896f2d7736619)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_db5896f2d7736619)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_db5896f2d7736619)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_db5896f2d7736619)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_db5896f2d7736619)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_db5896f2d7736619)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_db5896f2d7736619)]
    fn reference_db5896f2d7736619(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_db5896f2d7736619"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_80e908de2c1b88bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_80E908DE2C1B88BB, GROUP_NAME, "count_rust_https_80e908de2c1b88bb")]
    #[bench::empty(args = (0usize), setup = setup_rust_80e908de2c1b88bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_80e908de2c1b88bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_80e908de2c1b88bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_80e908de2c1b88bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_80e908de2c1b88bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_80e908de2c1b88bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_80e908de2c1b88bb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_80e908de2c1b88bb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_80e908de2c1b88bb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_80e908de2c1b88bb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_80e908de2c1b88bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_80e908de2c1b88bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_80e908de2c1b88bb)]
    fn rust_80e908de2c1b88bb(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_80e908de2c1b88bb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_80e908de2c1b88bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_80E908DE2C1B88BB,
        GROUP_NAME,
        "count_rust_https_80e908de2c1b88bb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_80e908de2c1b88bb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_80e908de2c1b88bb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_80e908de2c1b88bb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_80e908de2c1b88bb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_80e908de2c1b88bb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_80e908de2c1b88bb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_80e908de2c1b88bb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_80e908de2c1b88bb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_80e908de2c1b88bb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_80e908de2c1b88bb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_80e908de2c1b88bb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_80e908de2c1b88bb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_80e908de2c1b88bb)]
    fn reference_80e908de2c1b88bb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_80e908de2c1b88bb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9aefa5a599da288(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E9AEFA5A599DA288,
        GROUP_NAME,
        "count_rust_img_s_src_e9aefa5a599da288"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e9aefa5a599da288)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9aefa5a599da288)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9aefa5a599da288)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9aefa5a599da288)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9aefa5a599da288)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9aefa5a599da288)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9aefa5a599da288)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9aefa5a599da288)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9aefa5a599da288)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9aefa5a599da288)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9aefa5a599da288)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9aefa5a599da288)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9aefa5a599da288)]
    fn rust_e9aefa5a599da288(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9aefa5a599da288"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9aefa5a599da288(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9AEFA5A599DA288,
        GROUP_NAME,
        "count_rust_img_s_src_e9aefa5a599da288"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9aefa5a599da288)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9aefa5a599da288)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9aefa5a599da288)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9aefa5a599da288)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9aefa5a599da288)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9aefa5a599da288)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9aefa5a599da288)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9aefa5a599da288)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9aefa5a599da288)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9aefa5a599da288)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9aefa5a599da288)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9aefa5a599da288)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9aefa5a599da288)]
    fn reference_e9aefa5a599da288(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9aefa5a599da288"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7804aa98849255d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_7804AA98849255D3, GROUP_NAME, "count_pcre_w_7804aa98849255d3")]
    #[bench::empty(args = (0usize), setup = setup_native_7804aa98849255d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7804aa98849255d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7804aa98849255d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7804aa98849255d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7804aa98849255d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7804aa98849255d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7804aa98849255d3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7804aa98849255d3)]
    #[bench::space_run(args = (8usize), setup = setup_native_7804aa98849255d3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7804aa98849255d3)]
    #[bench::alternating(args = (10usize), setup = setup_native_7804aa98849255d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7804aa98849255d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7804aa98849255d3)]
    fn native_7804aa98849255d3(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7804aa98849255d3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7804aa98849255d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7804AA98849255D3, GROUP_NAME, "count_rust_w_7804aa98849255d3")]
    #[bench::empty(args = (0usize), setup = setup_rust_7804aa98849255d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7804aa98849255d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7804aa98849255d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7804aa98849255d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7804aa98849255d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7804aa98849255d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7804aa98849255d3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7804aa98849255d3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7804aa98849255d3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7804aa98849255d3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7804aa98849255d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7804aa98849255d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7804aa98849255d3)]
    fn rust_7804aa98849255d3(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7804aa98849255d3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7804aa98849255d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7804AA98849255D3,
        GROUP_NAME,
        "count_rust_w_7804aa98849255d3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7804aa98849255d3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7804aa98849255d3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7804aa98849255d3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7804aa98849255d3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7804aa98849255d3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7804aa98849255d3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7804aa98849255d3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7804aa98849255d3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7804aa98849255d3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7804aa98849255d3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7804aa98849255d3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7804aa98849255d3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7804aa98849255d3)]
    fn reference_7804aa98849255d3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7804aa98849255d3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6b8ccf01d8f45cae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6B8CCF01D8F45CAE,
        GROUP_NAME,
        "count_pcre_key_value_6b8ccf01d8f45cae"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6b8ccf01d8f45cae)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6b8ccf01d8f45cae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6b8ccf01d8f45cae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6b8ccf01d8f45cae)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6b8ccf01d8f45cae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6b8ccf01d8f45cae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6b8ccf01d8f45cae)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6b8ccf01d8f45cae)]
    #[bench::space_run(args = (8usize), setup = setup_native_6b8ccf01d8f45cae)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6b8ccf01d8f45cae)]
    #[bench::alternating(args = (10usize), setup = setup_native_6b8ccf01d8f45cae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6b8ccf01d8f45cae)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6b8ccf01d8f45cae)]
    fn native_6b8ccf01d8f45cae(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6b8ccf01d8f45cae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6b8ccf01d8f45cae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6B8CCF01D8F45CAE,
        GROUP_NAME,
        "count_rust_key_value_6b8ccf01d8f45cae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6b8ccf01d8f45cae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6b8ccf01d8f45cae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6b8ccf01d8f45cae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6b8ccf01d8f45cae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6b8ccf01d8f45cae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6b8ccf01d8f45cae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6b8ccf01d8f45cae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6b8ccf01d8f45cae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6b8ccf01d8f45cae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6b8ccf01d8f45cae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6b8ccf01d8f45cae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6b8ccf01d8f45cae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6b8ccf01d8f45cae)]
    fn rust_6b8ccf01d8f45cae(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6b8ccf01d8f45cae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6b8ccf01d8f45cae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6B8CCF01D8F45CAE,
        GROUP_NAME,
        "count_rust_key_value_6b8ccf01d8f45cae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6b8ccf01d8f45cae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6b8ccf01d8f45cae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6b8ccf01d8f45cae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6b8ccf01d8f45cae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6b8ccf01d8f45cae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6b8ccf01d8f45cae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6b8ccf01d8f45cae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6b8ccf01d8f45cae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6b8ccf01d8f45cae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6b8ccf01d8f45cae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6b8ccf01d8f45cae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6b8ccf01d8f45cae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6b8ccf01d8f45cae)]
    fn reference_6b8ccf01d8f45cae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6b8ccf01d8f45cae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4efc95aa06f3ee64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4EFC95AA06F3EE64,
        GROUP_NAME,
        "count_pcre_change_4efc95aa06f3ee64"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4efc95aa06f3ee64)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4efc95aa06f3ee64)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4efc95aa06f3ee64)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4efc95aa06f3ee64)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4efc95aa06f3ee64)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4efc95aa06f3ee64)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4efc95aa06f3ee64)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4efc95aa06f3ee64)]
    #[bench::space_run(args = (8usize), setup = setup_native_4efc95aa06f3ee64)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4efc95aa06f3ee64)]
    #[bench::alternating(args = (10usize), setup = setup_native_4efc95aa06f3ee64)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4efc95aa06f3ee64)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4efc95aa06f3ee64)]
    fn native_4efc95aa06f3ee64(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4efc95aa06f3ee64"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4efc95aa06f3ee64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4EFC95AA06F3EE64,
        GROUP_NAME,
        "count_rust_change_4efc95aa06f3ee64"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4efc95aa06f3ee64)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4efc95aa06f3ee64)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4efc95aa06f3ee64)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4efc95aa06f3ee64)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4efc95aa06f3ee64)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4efc95aa06f3ee64)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4efc95aa06f3ee64)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4efc95aa06f3ee64)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4efc95aa06f3ee64)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4efc95aa06f3ee64)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4efc95aa06f3ee64)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4efc95aa06f3ee64)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4efc95aa06f3ee64)]
    fn rust_4efc95aa06f3ee64(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4efc95aa06f3ee64"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4efc95aa06f3ee64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4EFC95AA06F3EE64,
        GROUP_NAME,
        "count_rust_change_4efc95aa06f3ee64"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4efc95aa06f3ee64)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4efc95aa06f3ee64)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4efc95aa06f3ee64)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4efc95aa06f3ee64)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4efc95aa06f3ee64)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4efc95aa06f3ee64)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4efc95aa06f3ee64)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4efc95aa06f3ee64)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4efc95aa06f3ee64)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4efc95aa06f3ee64)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4efc95aa06f3ee64)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4efc95aa06f3ee64)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4efc95aa06f3ee64)]
    fn reference_4efc95aa06f3ee64(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4efc95aa06f3ee64"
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
                criterion::BenchmarkId::new(NATIVE_8440CE889D7AB4FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8440ce889d7ab4fb(regime);
                    bencher.iter(|| native_8440ce889d7ab4fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8440CE889D7AB4FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8440ce889d7ab4fb(regime);
                    bencher.iter(|| rust_8440ce889d7ab4fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8440CE889D7AB4FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8440ce889d7ab4fb(regime);
                    bencher.iter(|| reference_8440ce889d7ab4fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D3A0C284B18A4EB7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d3a0c284b18a4eb7(regime);
                    bencher.iter(|| native_d3a0c284b18a4eb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D3A0C284B18A4EB7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d3a0c284b18a4eb7(regime);
                    bencher.iter(|| rust_d3a0c284b18a4eb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D3A0C284B18A4EB7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d3a0c284b18a4eb7(regime);
                    bencher.iter(|| reference_d3a0c284b18a4eb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FC517E6898B7C2FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fc517e6898b7c2fc(regime);
                    bencher.iter(|| native_fc517e6898b7c2fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FC517E6898B7C2FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fc517e6898b7c2fc(regime);
                    bencher.iter(|| rust_fc517e6898b7c2fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC517E6898B7C2FC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc517e6898b7c2fc(regime);
                    bencher.iter(|| reference_fc517e6898b7c2fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5878C3167382F07C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5878c3167382f07c(regime);
                    bencher.iter(|| native_5878c3167382f07c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5878C3167382F07C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5878c3167382f07c(regime);
                    bencher.iter(|| rust_5878c3167382f07c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5878C3167382F07C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5878c3167382f07c(regime);
                    bencher.iter(|| reference_5878c3167382f07c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2989F9AB22F2A858.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2989f9ab22f2a858(regime);
                    bencher.iter(|| native_2989f9ab22f2a858(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2989F9AB22F2A858.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2989f9ab22f2a858(regime);
                    bencher.iter(|| rust_2989f9ab22f2a858(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2989F9AB22F2A858.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2989f9ab22f2a858(regime);
                    bencher.iter(|| reference_2989f9ab22f2a858(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5DE161670D423E61.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5de161670d423e61(regime);
                    bencher.iter(|| native_5de161670d423e61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5DE161670D423E61.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5de161670d423e61(regime);
                    bencher.iter(|| rust_5de161670d423e61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5DE161670D423E61.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5de161670d423e61(regime);
                    bencher.iter(|| reference_5de161670d423e61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BE9ABB7900A6FC32.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_be9abb7900a6fc32(regime);
                    bencher.iter(|| native_be9abb7900a6fc32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE9ABB7900A6FC32.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be9abb7900a6fc32(regime);
                    bencher.iter(|| rust_be9abb7900a6fc32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE9ABB7900A6FC32.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be9abb7900a6fc32(regime);
                    bencher.iter(|| reference_be9abb7900a6fc32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4D45E4D4B03F840B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4d45e4d4b03f840b(regime);
                    bencher.iter(|| native_4d45e4d4b03f840b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4D45E4D4B03F840B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4d45e4d4b03f840b(regime);
                    bencher.iter(|| rust_4d45e4d4b03f840b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4D45E4D4B03F840B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4d45e4d4b03f840b(regime);
                    bencher.iter(|| reference_4d45e4d4b03f840b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A8B957C472E91EA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a8b957c472e91ea1(regime);
                    bencher.iter(|| native_a8b957c472e91ea1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A8B957C472E91EA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a8b957c472e91ea1(regime);
                    bencher.iter(|| rust_a8b957c472e91ea1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A8B957C472E91EA1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a8b957c472e91ea1(regime);
                    bencher.iter(|| reference_a8b957c472e91ea1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0637647DE7D69F43.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0637647de7d69f43(regime);
                    bencher.iter(|| native_0637647de7d69f43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0637647DE7D69F43.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0637647de7d69f43(regime);
                    bencher.iter(|| rust_0637647de7d69f43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0637647DE7D69F43.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0637647de7d69f43(regime);
                    bencher.iter(|| reference_0637647de7d69f43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4CDEBFD190391CA8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4cdebfd190391ca8(regime);
                    bencher.iter(|| native_4cdebfd190391ca8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4CDEBFD190391CA8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4cdebfd190391ca8(regime);
                    bencher.iter(|| rust_4cdebfd190391ca8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4CDEBFD190391CA8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4cdebfd190391ca8(regime);
                    bencher.iter(|| reference_4cdebfd190391ca8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A826321DBC83FB11.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a826321dbc83fb11(regime);
                    bencher.iter(|| native_a826321dbc83fb11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A826321DBC83FB11.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a826321dbc83fb11(regime);
                    bencher.iter(|| rust_a826321dbc83fb11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A826321DBC83FB11.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a826321dbc83fb11(regime);
                    bencher.iter(|| reference_a826321dbc83fb11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_45DC3778EEB2DC4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_45dc3778eeb2dc4c(regime);
                    bencher.iter(|| native_45dc3778eeb2dc4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_45DC3778EEB2DC4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_45dc3778eeb2dc4c(regime);
                    bencher.iter(|| rust_45dc3778eeb2dc4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_45DC3778EEB2DC4C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_45dc3778eeb2dc4c(regime);
                    bencher.iter(|| reference_45dc3778eeb2dc4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AEAB2C6B87466FA9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aeab2c6b87466fa9(regime);
                    bencher.iter(|| native_aeab2c6b87466fa9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AEAB2C6B87466FA9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aeab2c6b87466fa9(regime);
                    bencher.iter(|| rust_aeab2c6b87466fa9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AEAB2C6B87466FA9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aeab2c6b87466fa9(regime);
                    bencher.iter(|| reference_aeab2c6b87466fa9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AA9B4BFF8AFB14A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aa9b4bff8afb14a3(regime);
                    bencher.iter(|| native_aa9b4bff8afb14a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AA9B4BFF8AFB14A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aa9b4bff8afb14a3(regime);
                    bencher.iter(|| rust_aa9b4bff8afb14a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AA9B4BFF8AFB14A3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aa9b4bff8afb14a3(regime);
                    bencher.iter(|| reference_aa9b4bff8afb14a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_38980A3E95EDF4AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_38980a3e95edf4af(regime);
                    bencher.iter(|| native_38980a3e95edf4af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_38980A3E95EDF4AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_38980a3e95edf4af(regime);
                    bencher.iter(|| rust_38980a3e95edf4af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_38980A3E95EDF4AF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_38980a3e95edf4af(regime);
                    bencher.iter(|| reference_38980a3e95edf4af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D288F249625E463C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d288f249625e463c(regime);
                    bencher.iter(|| native_d288f249625e463c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D288F249625E463C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d288f249625e463c(regime);
                    bencher.iter(|| rust_d288f249625e463c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D288F249625E463C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d288f249625e463c(regime);
                    bencher.iter(|| reference_d288f249625e463c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CE8F0E08F9DC565D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ce8f0e08f9dc565d(regime);
                    bencher.iter(|| native_ce8f0e08f9dc565d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CE8F0E08F9DC565D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ce8f0e08f9dc565d(regime);
                    bencher.iter(|| rust_ce8f0e08f9dc565d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CE8F0E08F9DC565D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ce8f0e08f9dc565d(regime);
                    bencher.iter(|| reference_ce8f0e08f9dc565d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FB2714D3C6B2B80F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fb2714d3c6b2b80f(regime);
                    bencher.iter(|| native_fb2714d3c6b2b80f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FB2714D3C6B2B80F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fb2714d3c6b2b80f(regime);
                    bencher.iter(|| rust_fb2714d3c6b2b80f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FB2714D3C6B2B80F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fb2714d3c6b2b80f(regime);
                    bencher.iter(|| reference_fb2714d3c6b2b80f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DCB68EE4537B0F7A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dcb68ee4537b0f7a(regime);
                    bencher.iter(|| rust_dcb68ee4537b0f7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DCB68EE4537B0F7A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dcb68ee4537b0f7a(regime);
                    bencher.iter(|| reference_dcb68ee4537b0f7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_855CAD5A5581F084.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_855cad5a5581f084(regime);
                    bencher.iter(|| native_855cad5a5581f084(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_855CAD5A5581F084.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_855cad5a5581f084(regime);
                    bencher.iter(|| rust_855cad5a5581f084(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_855CAD5A5581F084.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_855cad5a5581f084(regime);
                    bencher.iter(|| reference_855cad5a5581f084(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5B2F8DFFE9997EAD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5b2f8dffe9997ead(regime);
                    bencher.iter(|| native_5b2f8dffe9997ead(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5B2F8DFFE9997EAD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5b2f8dffe9997ead(regime);
                    bencher.iter(|| rust_5b2f8dffe9997ead(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5B2F8DFFE9997EAD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5b2f8dffe9997ead(regime);
                    bencher.iter(|| reference_5b2f8dffe9997ead(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_803D1BDC5F20985E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_803d1bdc5f20985e(regime);
                    bencher.iter(|| native_803d1bdc5f20985e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_803D1BDC5F20985E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_803d1bdc5f20985e(regime);
                    bencher.iter(|| rust_803d1bdc5f20985e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_803D1BDC5F20985E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_803d1bdc5f20985e(regime);
                    bencher.iter(|| reference_803d1bdc5f20985e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2701148165AB71EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2701148165ab71ee(regime);
                    bencher.iter(|| rust_2701148165ab71ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2701148165AB71EE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2701148165ab71ee(regime);
                    bencher.iter(|| reference_2701148165ab71ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F55AD940F0466E36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f55ad940f0466e36(regime);
                    bencher.iter(|| rust_f55ad940f0466e36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F55AD940F0466E36.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f55ad940f0466e36(regime);
                    bencher.iter(|| reference_f55ad940f0466e36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_150A42F9C2390344.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_150a42f9c2390344(regime);
                    bencher.iter(|| native_150a42f9c2390344(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_150A42F9C2390344.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_150a42f9c2390344(regime);
                    bencher.iter(|| rust_150a42f9c2390344(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_150A42F9C2390344.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_150a42f9c2390344(regime);
                    bencher.iter(|| reference_150a42f9c2390344(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DB5896F2D7736619.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_db5896f2d7736619(regime);
                    bencher.iter(|| native_db5896f2d7736619(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DB5896F2D7736619.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_db5896f2d7736619(regime);
                    bencher.iter(|| rust_db5896f2d7736619(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DB5896F2D7736619.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_db5896f2d7736619(regime);
                    bencher.iter(|| reference_db5896f2d7736619(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_80E908DE2C1B88BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_80e908de2c1b88bb(regime);
                    bencher.iter(|| rust_80e908de2c1b88bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_80E908DE2C1B88BB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_80e908de2c1b88bb(regime);
                    bencher.iter(|| reference_80e908de2c1b88bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9AEFA5A599DA288.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9aefa5a599da288(regime);
                    bencher.iter(|| rust_e9aefa5a599da288(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9AEFA5A599DA288.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9aefa5a599da288(regime);
                    bencher.iter(|| reference_e9aefa5a599da288(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7804AA98849255D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7804aa98849255d3(regime);
                    bencher.iter(|| native_7804aa98849255d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7804AA98849255D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7804aa98849255d3(regime);
                    bencher.iter(|| rust_7804aa98849255d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7804AA98849255D3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7804aa98849255d3(regime);
                    bencher.iter(|| reference_7804aa98849255d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6B8CCF01D8F45CAE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6b8ccf01d8f45cae(regime);
                    bencher.iter(|| native_6b8ccf01d8f45cae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6B8CCF01D8F45CAE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6b8ccf01d8f45cae(regime);
                    bencher.iter(|| rust_6b8ccf01d8f45cae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6B8CCF01D8F45CAE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6b8ccf01d8f45cae(regime);
                    bencher.iter(|| reference_6b8ccf01d8f45cae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4EFC95AA06F3EE64.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4efc95aa06f3ee64(regime);
                    bencher.iter(|| native_4efc95aa06f3ee64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4EFC95AA06F3EE64.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4efc95aa06f3ee64(regime);
                    bencher.iter(|| rust_4efc95aa06f3ee64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4EFC95AA06F3EE64.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4efc95aa06f3ee64(regime);
                    bencher.iter(|| reference_4efc95aa06f3ee64(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_8440CE889D7AB4FB , RUST_8440CE889D7AB4FB , REFERENCE_8440CE889D7AB4FB , NATIVE_D3A0C284B18A4EB7 , RUST_D3A0C284B18A4EB7 , REFERENCE_D3A0C284B18A4EB7 , NATIVE_FC517E6898B7C2FC , RUST_FC517E6898B7C2FC , REFERENCE_FC517E6898B7C2FC , NATIVE_5878C3167382F07C , RUST_5878C3167382F07C , REFERENCE_5878C3167382F07C , NATIVE_2989F9AB22F2A858 , RUST_2989F9AB22F2A858 , REFERENCE_2989F9AB22F2A858 , NATIVE_5DE161670D423E61 , RUST_5DE161670D423E61 , REFERENCE_5DE161670D423E61 , NATIVE_BE9ABB7900A6FC32 , RUST_BE9ABB7900A6FC32 , REFERENCE_BE9ABB7900A6FC32 , NATIVE_4D45E4D4B03F840B , RUST_4D45E4D4B03F840B , REFERENCE_4D45E4D4B03F840B , NATIVE_A8B957C472E91EA1 , RUST_A8B957C472E91EA1 , REFERENCE_A8B957C472E91EA1 , NATIVE_0637647DE7D69F43 , RUST_0637647DE7D69F43 , REFERENCE_0637647DE7D69F43 , NATIVE_4CDEBFD190391CA8 , RUST_4CDEBFD190391CA8 , REFERENCE_4CDEBFD190391CA8 , NATIVE_A826321DBC83FB11 , RUST_A826321DBC83FB11 , REFERENCE_A826321DBC83FB11 , NATIVE_45DC3778EEB2DC4C , RUST_45DC3778EEB2DC4C , REFERENCE_45DC3778EEB2DC4C , NATIVE_AEAB2C6B87466FA9 , RUST_AEAB2C6B87466FA9 , REFERENCE_AEAB2C6B87466FA9 , NATIVE_AA9B4BFF8AFB14A3 , RUST_AA9B4BFF8AFB14A3 , REFERENCE_AA9B4BFF8AFB14A3 , NATIVE_38980A3E95EDF4AF , RUST_38980A3E95EDF4AF , REFERENCE_38980A3E95EDF4AF , NATIVE_D288F249625E463C , RUST_D288F249625E463C , REFERENCE_D288F249625E463C , NATIVE_CE8F0E08F9DC565D , RUST_CE8F0E08F9DC565D , REFERENCE_CE8F0E08F9DC565D , NATIVE_FB2714D3C6B2B80F , RUST_FB2714D3C6B2B80F , REFERENCE_FB2714D3C6B2B80F , RUST_DCB68EE4537B0F7A , REFERENCE_DCB68EE4537B0F7A , NATIVE_855CAD5A5581F084 , RUST_855CAD5A5581F084 , REFERENCE_855CAD5A5581F084 , NATIVE_5B2F8DFFE9997EAD , RUST_5B2F8DFFE9997EAD , REFERENCE_5B2F8DFFE9997EAD , NATIVE_803D1BDC5F20985E , RUST_803D1BDC5F20985E , REFERENCE_803D1BDC5F20985E , RUST_2701148165AB71EE , REFERENCE_2701148165AB71EE , RUST_F55AD940F0466E36 , REFERENCE_F55AD940F0466E36 , NATIVE_150A42F9C2390344 , RUST_150A42F9C2390344 , REFERENCE_150A42F9C2390344 , NATIVE_DB5896F2D7736619 , RUST_DB5896F2D7736619 , REFERENCE_DB5896F2D7736619 , RUST_80E908DE2C1B88BB , REFERENCE_80E908DE2C1B88BB , RUST_E9AEFA5A599DA288 , REFERENCE_E9AEFA5A599DA288 , NATIVE_7804AA98849255D3 , RUST_7804AA98849255D3 , REFERENCE_7804AA98849255D3 , NATIVE_6B8CCF01D8F45CAE , RUST_6B8CCF01D8F45CAE , REFERENCE_6B8CCF01D8F45CAE , NATIVE_4EFC95AA06F3EE64 , RUST_4EFC95AA06F3EE64 , REFERENCE_4EFC95AA06F3EE64] , } , } ,);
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
