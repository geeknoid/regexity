//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_anchored_020";
regexity::regex!(Native0, "^DISTINCT\\s+", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^DISTINCT\\s+", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^POSITION\\s+", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^POSITION\\s+", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^PatchSet\\s+", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^PatchSet\\s+", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^application\\/pdf.+", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^application\\/pdf.+", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^PERL_ARCHLIB = .+", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^PERL_ARCHLIB = .+", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^Ancestor branch:\\s+", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^Ancestor branch:\\s+", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\A/api/v1/statuses/\\d+\\z", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\A/api/v1/statuses/\\d+\\z", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^@charset\\s+['\"](\\S*?)\\b['\"];",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^@charset\\s+['\"](\\S*?)\\b['\"];", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "\\Ahttps://bolt\\.new/~/[\\w-]+/?\\z",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "\\Ahttps://bolt\\.new/~/[\\w-]+/?\\z",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^##\\s+\\[?\\d+\\.\\d+\\.\\d+", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^##\\s+\\[?\\d+\\.\\d+\\.\\d+", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^If: <[^\\r\\n>]+[\\x7F-\\xFF]", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^If: <[^\\r\\n>]+[\\x7F-\\xFF]", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\ACONSTRAINT\\s+\"([^\"]+)\"", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\ACONSTRAINT\\s+\"([^\"]+)\"", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^Reply to request \\d+ \\((\\d+) ms\\)",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^Reply to request \\d+ \\((\\d+) ms\\)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^Database:\\s+\"(.*)\"", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^Database:\\s+\"(.*)\"", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^http://\\w+\\.dl\\.", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^http://\\w+\\.dl\\.", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^http://[^/.]+\\.ietf\\.org", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^http://[^/.]+\\.ietf\\.org", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^\\{[\\w\\x80-\\xFF]+\\}", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^\\{[\\w\\x80-\\xFF]+\\}", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^http://[^/.]+\\.tools\\.ietf\\.org",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^http://[^/.]+\\.tools\\.ietf\\.org",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "\\A\\.gitlab/merge_request_templates/[^/]+\\.md\\z",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "\\A\\.gitlab/merge_request_templates/[^/]+\\.md\\z",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\A/api/v\\d+/media\\z", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\A/api/v\\d+/media\\z", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "\\A\\.gitlab/issue_templates/[^/]+\\.md\\z",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "\\A\\.gitlab/issue_templates/[^/]+\\.md\\z",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\A [\\w-]+ \\z", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\A [\\w-]+ \\z", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^import .+;$", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^import .+;$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "\\A/api/v1/statuses/\\d+/unreblog\\z",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "\\A/api/v1/statuses/\\d+/unreblog\\z",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^pm_to_blib\\s+:\\s+", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^pm_to_blib\\s+:\\s+", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^HTTP/\\d+\\.\\d+\\s+(\\d+)", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^HTTP/\\d+\\.\\d+\\s+(\\d+)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^HTTP\\/\\d+\\.\\d+ 200\\b", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^HTTP\\/\\d+\\.\\d+ 200\\b", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^NOTE:\\s+Defined\\s+in\\s+<code>(.*?)</code>\\.?$",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^NOTE:\\s+Defined\\s+in\\s+<code>(.*?)</code>\\.?$",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "^>FGENESH:\\[exon\\]\\s+Gene:\\s*(\\d+)",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "^>FGENESH:\\[exon\\]\\s+Gene:\\s*(\\d+)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\A use \\s+ English \\s* ;\\z", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\A use \\s+ English \\s* ;\\z", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "\\Ahttps://[\\w-]+\\.hf\\.space/?\\z",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "\\Ahttps://[\\w-]+\\.hf\\.space/?\\z",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "\\Ahttps://[\\w-]+\\.bolt\\.host/?\\z",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "\\Ahttps://[\\w-]+\\.bolt\\.host/?\\z",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 10700usize,
        id: "1671f7283aa0f03d",
        pattern: "^DISTINCT\\s+",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/DB/Mysql.pm",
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
        index: 10818usize,
        id: "26fd41399aa450a4",
        pattern: "^POSITION\\s+",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/SeqIO/kegg.pm",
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
        index: 10825usize,
        id: "57f86cd91f455103",
        pattern: "^PatchSet\\s+",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-cvsimport.perl",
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
        index: 12379usize,
        id: "5d6dbb6bb65ba051",
        pattern: "^application\\/pdf.+",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_mime.php",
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
        index: 10816usize,
        id: "6886cd9c3ff44162",
        pattern: "^PERL_ARCHLIB = .+",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/testdist/MI-EUMM/inc/Module/Install/Makefile.pm",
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
        index: 10672usize,
        id: "821e433f60732840",
        pattern: "^Ancestor branch:\\s+",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-cvsimport.perl",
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
        index: 7066usize,
        id: "f10ed94c6af2980e",
        pattern: "\\A/api/v1/statuses/\\d+\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/mastodon/mastodon/blob/d79f2c5a709e6cff12ed65452fa1526dacb1dacd/config/initializers/rack_attack.rb",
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
        index: 10659usize,
        id: "cf1231f3c1cfc013",
        pattern: "^@charset\\s+['\"](\\S*?)\\b['\"];",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/lib/Drupal/Core/Asset/CssOptimizer.php",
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
        index: 7226usize,
        id: "21ffc888a8300ebb",
        pattern: "\\Ahttps://bolt\\.new/~/[\\w-]+/?\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/bolt_tag.rb",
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
        index: 8668usize,
        id: "6f36c61c8199efd2",
        pattern: "^##\\s+\\[?\\d+\\.\\d+\\.\\d+",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/Rakefile",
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
        index: 10783usize,
        id: "2293919fee08c371",
        pattern: "^If: <[^\\r\\n>]+[\\x7F-\\xFF]",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/CVE-2017-7269/CVE-2017-7269.rules",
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
        index: 7074usize,
        id: "30d24ac1577d8387",
        pattern: "\\ACONSTRAINT\\s+\"([^\"]+)\"",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activerecord/lib/active_record/connection_adapters/sqlite3_adapter.rb",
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
        index: 10837usize,
        id: "5b0bddfefa89d40f",
        pattern: "^Reply to request \\d+ \\((\\d+) ms\\)",
        engine: "Perl Regexp",
        url: "https://github.com/oetiker/SmokePing/blob/54e23d2e48841e1579853dd45d0ed934965ef80a/lib/Smokeping/probes/TelnetIOSPing.pm",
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
        index: 10702usize,
        id: "436cf4f5e0994049",
        pattern: "^Database:\\s+\"(.*)\"",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/SearchIO/erpin.pm",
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
        index: 12586usize,
        id: "329a50268d7b485b",
        pattern: "^http://\\w+\\.dl\\.",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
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
        index: 12581usize,
        id: "a04a317e82f25cf7",
        pattern: "^http://[^/.]+\\.ietf\\.org",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/homepage_helper.rb",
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
        index: 12324usize,
        id: "f6fcf58bdb549f00",
        pattern: "^\\{[\\w\\x80-\\xFF]+\\}",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Routing/RouteCompiler.php",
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
        index: 12582usize,
        id: "ffcc8bde3144fe7a",
        pattern: "^http://[^/.]+\\.tools\\.ietf\\.org",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/homepage_helper.rb",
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
        index: 7176usize,
        id: "34a960e2d00daa5e",
        pattern: "\\A\\.gitlab/merge_request_templates/[^/]+\\.md\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/file_detector.rb",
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
        index: 7067usize,
        id: "38fa80761251aa6c",
        pattern: "\\A/api/v\\d+/media\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/mastodon/mastodon/blob/d79f2c5a709e6cff12ed65452fa1526dacb1dacd/config/initializers/rack_attack.rb",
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
        index: 7175usize,
        id: "6ea3c430b02a2dd7",
        pattern: "\\A\\.gitlab/issue_templates/[^/]+\\.md\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/file_detector.rb",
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
        index: 6954usize,
        id: "c55cd5e491780f59",
        pattern: "\\A [\\w-]+ \\z",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/CodeLayout/ProhibitQuotedWordLists.pm",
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
        index: 12675usize,
        id: "e0d3c7e4e27d86ac",
        pattern: "^import .+;$",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Foundation/Console/BroadcastingInstallCommand.php",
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
        index: 7065usize,
        id: "e28d3d5066b2b745",
        pattern: "\\A/api/v1/statuses/\\d+/unreblog\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/mastodon/mastodon/blob/d79f2c5a709e6cff12ed65452fa1526dacb1dacd/config/initializers/rack_attack.rb",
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
        index: 12790usize,
        id: "a7b4a2e367b08090",
        pattern: "^pm_to_blib\\s+:\\s+",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/testdist/MI-EUMM/inc/Module/Install/Makefile.pm",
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
        index: 10737usize,
        id: "63248af55d25a72c",
        pattern: "^HTTP/\\d+\\.\\d+\\s+(\\d+)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/File/Fetch.pm",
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
        index: 10742usize,
        id: "a480a77de3cc0584",
        pattern: "^HTTP\\/\\d+\\.\\d+ 200\\b",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/File/Fetch.pm",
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
        index: 10808usize,
        id: "db66fc2509e0ae39",
        pattern: "^NOTE:\\s+Defined\\s+in\\s+<code>(.*?)</code>\\.?$",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/guides/rails_guides/markdown/renderer.rb",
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
        index: 10622usize,
        id: "de103fa34d287581",
        pattern: "^>FGENESH:\\[exon\\]\\s+Gene:\\s*(\\d+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Tools/Fgenesh.pm",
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
        index: 6962usize,
        id: "5cd8c557a2627f51",
        pattern: "\\A use \\s+ English \\s* ;\\z",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/Variables/ProhibitMatchVars.pm",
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
        index: 7222usize,
        id: "4f36aa66b048c73a",
        pattern: "\\Ahttps://[\\w-]+\\.hf\\.space/?\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/huggingface_tag.rb",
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
        index: 7221usize,
        id: "fa859fab9024e187",
        pattern: "\\Ahttps://[\\w-]+\\.bolt\\.host/?\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/bolt_tag.rb",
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
    fn setup_rust_1671f7283aa0f03d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1671F7283AA0F03D,
        GROUP_NAME,
        "count_rust_distinct_s_1671f7283aa0f03d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1671f7283aa0f03d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1671f7283aa0f03d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1671f7283aa0f03d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1671f7283aa0f03d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1671f7283aa0f03d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1671f7283aa0f03d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1671f7283aa0f03d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1671f7283aa0f03d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1671f7283aa0f03d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1671f7283aa0f03d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1671f7283aa0f03d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1671f7283aa0f03d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1671f7283aa0f03d)]
    fn rust_1671f7283aa0f03d(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1671f7283aa0f03d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1671f7283aa0f03d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1671F7283AA0F03D,
        GROUP_NAME,
        "count_rust_distinct_s_1671f7283aa0f03d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1671f7283aa0f03d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1671f7283aa0f03d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1671f7283aa0f03d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1671f7283aa0f03d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1671f7283aa0f03d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1671f7283aa0f03d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1671f7283aa0f03d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1671f7283aa0f03d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1671f7283aa0f03d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1671f7283aa0f03d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1671f7283aa0f03d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1671f7283aa0f03d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1671f7283aa0f03d)]
    fn reference_1671f7283aa0f03d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1671f7283aa0f03d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_26fd41399aa450a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_26FD41399AA450A4,
        GROUP_NAME,
        "count_rust_position_s_26fd41399aa450a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_26fd41399aa450a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_26fd41399aa450a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_26fd41399aa450a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_26fd41399aa450a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_26fd41399aa450a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_26fd41399aa450a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_26fd41399aa450a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_26fd41399aa450a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_26fd41399aa450a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_26fd41399aa450a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_26fd41399aa450a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_26fd41399aa450a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_26fd41399aa450a4)]
    fn rust_26fd41399aa450a4(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_26fd41399aa450a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_26fd41399aa450a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_26FD41399AA450A4,
        GROUP_NAME,
        "count_rust_position_s_26fd41399aa450a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_26fd41399aa450a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_26fd41399aa450a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_26fd41399aa450a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_26fd41399aa450a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_26fd41399aa450a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_26fd41399aa450a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_26fd41399aa450a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_26fd41399aa450a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_26fd41399aa450a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_26fd41399aa450a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_26fd41399aa450a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_26fd41399aa450a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_26fd41399aa450a4)]
    fn reference_26fd41399aa450a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_26fd41399aa450a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_57f86cd91f455103(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_57F86CD91F455103,
        GROUP_NAME,
        "count_rust_patchset_s_57f86cd91f455103"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_57f86cd91f455103)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_57f86cd91f455103)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_57f86cd91f455103)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_57f86cd91f455103)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_57f86cd91f455103)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_57f86cd91f455103)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_57f86cd91f455103)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_57f86cd91f455103)]
    #[bench::space_run(args = (8usize), setup = setup_rust_57f86cd91f455103)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_57f86cd91f455103)]
    #[bench::alternating(args = (10usize), setup = setup_rust_57f86cd91f455103)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_57f86cd91f455103)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_57f86cd91f455103)]
    fn rust_57f86cd91f455103(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_57f86cd91f455103"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_57f86cd91f455103(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_57F86CD91F455103,
        GROUP_NAME,
        "count_rust_patchset_s_57f86cd91f455103"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_57f86cd91f455103)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_57f86cd91f455103)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_57f86cd91f455103)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_57f86cd91f455103)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_57f86cd91f455103)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_57f86cd91f455103)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_57f86cd91f455103)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_57f86cd91f455103)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_57f86cd91f455103)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_57f86cd91f455103)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_57f86cd91f455103)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_57f86cd91f455103)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_57f86cd91f455103)]
    fn reference_57f86cd91f455103(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_57f86cd91f455103"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5d6dbb6bb65ba051(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5D6DBB6BB65BA051,
        GROUP_NAME,
        "count_rust_application_pdf_5d6dbb6bb65ba051"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5d6dbb6bb65ba051)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5d6dbb6bb65ba051)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5d6dbb6bb65ba051)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5d6dbb6bb65ba051)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5d6dbb6bb65ba051)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5d6dbb6bb65ba051)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5d6dbb6bb65ba051)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5d6dbb6bb65ba051)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5d6dbb6bb65ba051)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5d6dbb6bb65ba051)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5d6dbb6bb65ba051)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5d6dbb6bb65ba051)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5d6dbb6bb65ba051)]
    fn rust_5d6dbb6bb65ba051(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5d6dbb6bb65ba051"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5d6dbb6bb65ba051(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5D6DBB6BB65BA051,
        GROUP_NAME,
        "count_rust_application_pdf_5d6dbb6bb65ba051"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5d6dbb6bb65ba051)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5d6dbb6bb65ba051)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5d6dbb6bb65ba051)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5d6dbb6bb65ba051)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5d6dbb6bb65ba051)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5d6dbb6bb65ba051)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5d6dbb6bb65ba051)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5d6dbb6bb65ba051)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5d6dbb6bb65ba051)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5d6dbb6bb65ba051)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5d6dbb6bb65ba051)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5d6dbb6bb65ba051)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5d6dbb6bb65ba051)]
    fn reference_5d6dbb6bb65ba051(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5d6dbb6bb65ba051"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6886cd9c3ff44162(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6886CD9C3FF44162,
        GROUP_NAME,
        "count_rust_perl_archlib_6886cd9c3ff44162"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6886cd9c3ff44162)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6886cd9c3ff44162)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6886cd9c3ff44162)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6886cd9c3ff44162)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6886cd9c3ff44162)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6886cd9c3ff44162)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6886cd9c3ff44162)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6886cd9c3ff44162)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6886cd9c3ff44162)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6886cd9c3ff44162)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6886cd9c3ff44162)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6886cd9c3ff44162)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6886cd9c3ff44162)]
    fn rust_6886cd9c3ff44162(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6886cd9c3ff44162"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6886cd9c3ff44162(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6886CD9C3FF44162,
        GROUP_NAME,
        "count_rust_perl_archlib_6886cd9c3ff44162"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6886cd9c3ff44162)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6886cd9c3ff44162)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6886cd9c3ff44162)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6886cd9c3ff44162)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6886cd9c3ff44162)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6886cd9c3ff44162)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6886cd9c3ff44162)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6886cd9c3ff44162)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6886cd9c3ff44162)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6886cd9c3ff44162)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6886cd9c3ff44162)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6886cd9c3ff44162)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6886cd9c3ff44162)]
    fn reference_6886cd9c3ff44162(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6886cd9c3ff44162"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_821e433f60732840(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_821E433F60732840,
        GROUP_NAME,
        "count_rust_ancestor_branch_s_821e433f60732840"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_821e433f60732840)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_821e433f60732840)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_821e433f60732840)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_821e433f60732840)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_821e433f60732840)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_821e433f60732840)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_821e433f60732840)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_821e433f60732840)]
    #[bench::space_run(args = (8usize), setup = setup_rust_821e433f60732840)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_821e433f60732840)]
    #[bench::alternating(args = (10usize), setup = setup_rust_821e433f60732840)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_821e433f60732840)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_821e433f60732840)]
    fn rust_821e433f60732840(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_821e433f60732840"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_821e433f60732840(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_821E433F60732840,
        GROUP_NAME,
        "count_rust_ancestor_branch_s_821e433f60732840"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_821e433f60732840)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_821e433f60732840)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_821e433f60732840)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_821e433f60732840)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_821e433f60732840)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_821e433f60732840)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_821e433f60732840)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_821e433f60732840)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_821e433f60732840)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_821e433f60732840)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_821e433f60732840)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_821e433f60732840)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_821e433f60732840)]
    fn reference_821e433f60732840(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_821e433f60732840"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f10ed94c6af2980e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F10ED94C6AF2980E,
        GROUP_NAME,
        "count_rust_a_api_v1_statuses_f10ed94c6af2980e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f10ed94c6af2980e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f10ed94c6af2980e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f10ed94c6af2980e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f10ed94c6af2980e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f10ed94c6af2980e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f10ed94c6af2980e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f10ed94c6af2980e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f10ed94c6af2980e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f10ed94c6af2980e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f10ed94c6af2980e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f10ed94c6af2980e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f10ed94c6af2980e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f10ed94c6af2980e)]
    fn rust_f10ed94c6af2980e(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f10ed94c6af2980e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f10ed94c6af2980e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F10ED94C6AF2980E,
        GROUP_NAME,
        "count_rust_a_api_v1_statuses_f10ed94c6af2980e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f10ed94c6af2980e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f10ed94c6af2980e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f10ed94c6af2980e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f10ed94c6af2980e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f10ed94c6af2980e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f10ed94c6af2980e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f10ed94c6af2980e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f10ed94c6af2980e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f10ed94c6af2980e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f10ed94c6af2980e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f10ed94c6af2980e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f10ed94c6af2980e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f10ed94c6af2980e)]
    fn reference_f10ed94c6af2980e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f10ed94c6af2980e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cf1231f3c1cfc013(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CF1231F3C1CFC013,
        GROUP_NAME,
        "count_pcre_charset_s_s_b_cf1231f3c1cfc013"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cf1231f3c1cfc013)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cf1231f3c1cfc013)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cf1231f3c1cfc013)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cf1231f3c1cfc013)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cf1231f3c1cfc013)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cf1231f3c1cfc013)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cf1231f3c1cfc013)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cf1231f3c1cfc013)]
    #[bench::space_run(args = (8usize), setup = setup_native_cf1231f3c1cfc013)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cf1231f3c1cfc013)]
    #[bench::alternating(args = (10usize), setup = setup_native_cf1231f3c1cfc013)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cf1231f3c1cfc013)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cf1231f3c1cfc013)]
    fn native_cf1231f3c1cfc013(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cf1231f3c1cfc013"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf1231f3c1cfc013(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF1231F3C1CFC013,
        GROUP_NAME,
        "count_rust_charset_s_s_b_cf1231f3c1cfc013"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf1231f3c1cfc013)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf1231f3c1cfc013)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf1231f3c1cfc013)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf1231f3c1cfc013)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf1231f3c1cfc013)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf1231f3c1cfc013)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf1231f3c1cfc013)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf1231f3c1cfc013)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf1231f3c1cfc013)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf1231f3c1cfc013)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf1231f3c1cfc013)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf1231f3c1cfc013)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf1231f3c1cfc013)]
    fn rust_cf1231f3c1cfc013(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf1231f3c1cfc013"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf1231f3c1cfc013(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF1231F3C1CFC013,
        GROUP_NAME,
        "count_rust_charset_s_s_b_cf1231f3c1cfc013"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf1231f3c1cfc013)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf1231f3c1cfc013)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf1231f3c1cfc013)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf1231f3c1cfc013)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf1231f3c1cfc013)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf1231f3c1cfc013)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf1231f3c1cfc013)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf1231f3c1cfc013)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf1231f3c1cfc013)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf1231f3c1cfc013)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf1231f3c1cfc013)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf1231f3c1cfc013)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf1231f3c1cfc013)]
    fn reference_cf1231f3c1cfc013(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf1231f3c1cfc013"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_21ffc888a8300ebb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_21FFC888A8300EBB,
        GROUP_NAME,
        "count_rust_ahttps_bolt_new_w_21ffc888a8300ebb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_21ffc888a8300ebb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_21ffc888a8300ebb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_21ffc888a8300ebb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_21ffc888a8300ebb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_21ffc888a8300ebb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_21ffc888a8300ebb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_21ffc888a8300ebb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_21ffc888a8300ebb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_21ffc888a8300ebb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_21ffc888a8300ebb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_21ffc888a8300ebb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_21ffc888a8300ebb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_21ffc888a8300ebb)]
    fn rust_21ffc888a8300ebb(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_21ffc888a8300ebb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_21ffc888a8300ebb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_21FFC888A8300EBB,
        GROUP_NAME,
        "count_rust_ahttps_bolt_new_w_21ffc888a8300ebb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_21ffc888a8300ebb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_21ffc888a8300ebb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_21ffc888a8300ebb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_21ffc888a8300ebb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_21ffc888a8300ebb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_21ffc888a8300ebb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_21ffc888a8300ebb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_21ffc888a8300ebb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_21ffc888a8300ebb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_21ffc888a8300ebb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_21ffc888a8300ebb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_21ffc888a8300ebb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_21ffc888a8300ebb)]
    fn reference_21ffc888a8300ebb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_21ffc888a8300ebb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6f36c61c8199efd2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6F36C61C8199EFD2,
        GROUP_NAME,
        "count_rust_s_d_d_d_6f36c61c8199efd2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6f36c61c8199efd2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6f36c61c8199efd2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6f36c61c8199efd2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6f36c61c8199efd2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6f36c61c8199efd2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6f36c61c8199efd2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6f36c61c8199efd2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6f36c61c8199efd2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6f36c61c8199efd2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6f36c61c8199efd2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6f36c61c8199efd2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6f36c61c8199efd2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6f36c61c8199efd2)]
    fn rust_6f36c61c8199efd2(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6f36c61c8199efd2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6f36c61c8199efd2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6F36C61C8199EFD2,
        GROUP_NAME,
        "count_rust_s_d_d_d_6f36c61c8199efd2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6f36c61c8199efd2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6f36c61c8199efd2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6f36c61c8199efd2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6f36c61c8199efd2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6f36c61c8199efd2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6f36c61c8199efd2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6f36c61c8199efd2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6f36c61c8199efd2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6f36c61c8199efd2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6f36c61c8199efd2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6f36c61c8199efd2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6f36c61c8199efd2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6f36c61c8199efd2)]
    fn reference_6f36c61c8199efd2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6f36c61c8199efd2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2293919fee08c371(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2293919FEE08C371,
        GROUP_NAME,
        "count_rust_if_r_n_x7f_2293919fee08c371"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2293919fee08c371)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2293919fee08c371)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2293919fee08c371)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2293919fee08c371)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2293919fee08c371)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2293919fee08c371)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2293919fee08c371)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2293919fee08c371)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2293919fee08c371)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2293919fee08c371)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2293919fee08c371)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2293919fee08c371)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2293919fee08c371)]
    fn rust_2293919fee08c371(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2293919fee08c371"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2293919fee08c371(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2293919FEE08C371,
        GROUP_NAME,
        "count_rust_if_r_n_x7f_2293919fee08c371"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2293919fee08c371)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2293919fee08c371)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2293919fee08c371)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2293919fee08c371)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2293919fee08c371)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2293919fee08c371)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2293919fee08c371)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2293919fee08c371)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2293919fee08c371)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2293919fee08c371)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2293919fee08c371)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2293919fee08c371)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2293919fee08c371)]
    fn reference_2293919fee08c371(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2293919fee08c371"
        );
        std::hint::black_box(result)
    }
    fn setup_native_30d24ac1577d8387(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_30D24AC1577D8387,
        GROUP_NAME,
        "count_pcre_aconstraint_s_30d24ac1577d8387"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_30d24ac1577d8387)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_30d24ac1577d8387)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_30d24ac1577d8387)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_30d24ac1577d8387)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_30d24ac1577d8387)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_30d24ac1577d8387)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_30d24ac1577d8387)]
    #[bench::zero_run(args = (7usize), setup = setup_native_30d24ac1577d8387)]
    #[bench::space_run(args = (8usize), setup = setup_native_30d24ac1577d8387)]
    #[bench::newline_run(args = (9usize), setup = setup_native_30d24ac1577d8387)]
    #[bench::alternating(args = (10usize), setup = setup_native_30d24ac1577d8387)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_30d24ac1577d8387)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_30d24ac1577d8387)]
    fn native_30d24ac1577d8387(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_30d24ac1577d8387"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_30d24ac1577d8387(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_30D24AC1577D8387,
        GROUP_NAME,
        "count_rust_aconstraint_s_30d24ac1577d8387"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_30d24ac1577d8387)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_30d24ac1577d8387)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_30d24ac1577d8387)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_30d24ac1577d8387)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_30d24ac1577d8387)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_30d24ac1577d8387)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_30d24ac1577d8387)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_30d24ac1577d8387)]
    #[bench::space_run(args = (8usize), setup = setup_rust_30d24ac1577d8387)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_30d24ac1577d8387)]
    #[bench::alternating(args = (10usize), setup = setup_rust_30d24ac1577d8387)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_30d24ac1577d8387)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_30d24ac1577d8387)]
    fn rust_30d24ac1577d8387(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_30d24ac1577d8387"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_30d24ac1577d8387(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_30D24AC1577D8387,
        GROUP_NAME,
        "count_rust_aconstraint_s_30d24ac1577d8387"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_30d24ac1577d8387)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_30d24ac1577d8387)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_30d24ac1577d8387)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_30d24ac1577d8387)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_30d24ac1577d8387)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_30d24ac1577d8387)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_30d24ac1577d8387)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_30d24ac1577d8387)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_30d24ac1577d8387)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_30d24ac1577d8387)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_30d24ac1577d8387)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_30d24ac1577d8387)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_30d24ac1577d8387)]
    fn reference_30d24ac1577d8387(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_30d24ac1577d8387"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5b0bddfefa89d40f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5B0BDDFEFA89D40F,
        GROUP_NAME,
        "count_pcre_reply_to_request_d_5b0bddfefa89d40f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5b0bddfefa89d40f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5b0bddfefa89d40f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5b0bddfefa89d40f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5b0bddfefa89d40f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5b0bddfefa89d40f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5b0bddfefa89d40f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5b0bddfefa89d40f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5b0bddfefa89d40f)]
    #[bench::space_run(args = (8usize), setup = setup_native_5b0bddfefa89d40f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5b0bddfefa89d40f)]
    #[bench::alternating(args = (10usize), setup = setup_native_5b0bddfefa89d40f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5b0bddfefa89d40f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5b0bddfefa89d40f)]
    fn native_5b0bddfefa89d40f(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5b0bddfefa89d40f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5b0bddfefa89d40f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5B0BDDFEFA89D40F,
        GROUP_NAME,
        "count_rust_reply_to_request_d_5b0bddfefa89d40f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5b0bddfefa89d40f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5b0bddfefa89d40f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5b0bddfefa89d40f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5b0bddfefa89d40f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5b0bddfefa89d40f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5b0bddfefa89d40f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5b0bddfefa89d40f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5b0bddfefa89d40f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5b0bddfefa89d40f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5b0bddfefa89d40f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5b0bddfefa89d40f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5b0bddfefa89d40f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5b0bddfefa89d40f)]
    fn rust_5b0bddfefa89d40f(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5b0bddfefa89d40f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5b0bddfefa89d40f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5B0BDDFEFA89D40F,
        GROUP_NAME,
        "count_rust_reply_to_request_d_5b0bddfefa89d40f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5b0bddfefa89d40f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5b0bddfefa89d40f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5b0bddfefa89d40f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5b0bddfefa89d40f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5b0bddfefa89d40f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5b0bddfefa89d40f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5b0bddfefa89d40f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5b0bddfefa89d40f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5b0bddfefa89d40f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5b0bddfefa89d40f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5b0bddfefa89d40f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5b0bddfefa89d40f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5b0bddfefa89d40f)]
    fn reference_5b0bddfefa89d40f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5b0bddfefa89d40f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_436cf4f5e0994049(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_436CF4F5E0994049,
        GROUP_NAME,
        "count_pcre_database_s_436cf4f5e0994049"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_436cf4f5e0994049)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_436cf4f5e0994049)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_436cf4f5e0994049)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_436cf4f5e0994049)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_436cf4f5e0994049)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_436cf4f5e0994049)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_436cf4f5e0994049)]
    #[bench::zero_run(args = (7usize), setup = setup_native_436cf4f5e0994049)]
    #[bench::space_run(args = (8usize), setup = setup_native_436cf4f5e0994049)]
    #[bench::newline_run(args = (9usize), setup = setup_native_436cf4f5e0994049)]
    #[bench::alternating(args = (10usize), setup = setup_native_436cf4f5e0994049)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_436cf4f5e0994049)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_436cf4f5e0994049)]
    fn native_436cf4f5e0994049(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_436cf4f5e0994049"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_436cf4f5e0994049(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_436CF4F5E0994049,
        GROUP_NAME,
        "count_rust_database_s_436cf4f5e0994049"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_436cf4f5e0994049)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_436cf4f5e0994049)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_436cf4f5e0994049)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_436cf4f5e0994049)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_436cf4f5e0994049)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_436cf4f5e0994049)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_436cf4f5e0994049)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_436cf4f5e0994049)]
    #[bench::space_run(args = (8usize), setup = setup_rust_436cf4f5e0994049)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_436cf4f5e0994049)]
    #[bench::alternating(args = (10usize), setup = setup_rust_436cf4f5e0994049)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_436cf4f5e0994049)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_436cf4f5e0994049)]
    fn rust_436cf4f5e0994049(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_436cf4f5e0994049"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_436cf4f5e0994049(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_436CF4F5E0994049,
        GROUP_NAME,
        "count_rust_database_s_436cf4f5e0994049"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_436cf4f5e0994049)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_436cf4f5e0994049)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_436cf4f5e0994049)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_436cf4f5e0994049)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_436cf4f5e0994049)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_436cf4f5e0994049)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_436cf4f5e0994049)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_436cf4f5e0994049)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_436cf4f5e0994049)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_436cf4f5e0994049)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_436cf4f5e0994049)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_436cf4f5e0994049)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_436cf4f5e0994049)]
    fn reference_436cf4f5e0994049(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_436cf4f5e0994049"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_329a50268d7b485b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_329A50268D7B485B,
        GROUP_NAME,
        "count_rust_http_w_dl_329a50268d7b485b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_329a50268d7b485b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_329a50268d7b485b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_329a50268d7b485b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_329a50268d7b485b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_329a50268d7b485b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_329a50268d7b485b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_329a50268d7b485b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_329a50268d7b485b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_329a50268d7b485b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_329a50268d7b485b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_329a50268d7b485b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_329a50268d7b485b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_329a50268d7b485b)]
    fn rust_329a50268d7b485b(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_329a50268d7b485b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_329a50268d7b485b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_329A50268D7B485B,
        GROUP_NAME,
        "count_rust_http_w_dl_329a50268d7b485b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_329a50268d7b485b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_329a50268d7b485b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_329a50268d7b485b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_329a50268d7b485b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_329a50268d7b485b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_329a50268d7b485b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_329a50268d7b485b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_329a50268d7b485b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_329a50268d7b485b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_329a50268d7b485b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_329a50268d7b485b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_329a50268d7b485b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_329a50268d7b485b)]
    fn reference_329a50268d7b485b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_329a50268d7b485b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a04a317e82f25cf7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A04A317E82F25CF7,
        GROUP_NAME,
        "count_rust_http_ietf_org_a04a317e82f25cf7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a04a317e82f25cf7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a04a317e82f25cf7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a04a317e82f25cf7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a04a317e82f25cf7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a04a317e82f25cf7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a04a317e82f25cf7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a04a317e82f25cf7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a04a317e82f25cf7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a04a317e82f25cf7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a04a317e82f25cf7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a04a317e82f25cf7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a04a317e82f25cf7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a04a317e82f25cf7)]
    fn rust_a04a317e82f25cf7(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a04a317e82f25cf7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a04a317e82f25cf7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A04A317E82F25CF7,
        GROUP_NAME,
        "count_rust_http_ietf_org_a04a317e82f25cf7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a04a317e82f25cf7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a04a317e82f25cf7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a04a317e82f25cf7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a04a317e82f25cf7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a04a317e82f25cf7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a04a317e82f25cf7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a04a317e82f25cf7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a04a317e82f25cf7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a04a317e82f25cf7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a04a317e82f25cf7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a04a317e82f25cf7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a04a317e82f25cf7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a04a317e82f25cf7)]
    fn reference_a04a317e82f25cf7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a04a317e82f25cf7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f6fcf58bdb549f00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F6FCF58BDB549F00,
        GROUP_NAME,
        "count_rust_w_x80_xff_f6fcf58bdb549f00"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f6fcf58bdb549f00)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f6fcf58bdb549f00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f6fcf58bdb549f00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f6fcf58bdb549f00)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f6fcf58bdb549f00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f6fcf58bdb549f00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f6fcf58bdb549f00)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f6fcf58bdb549f00)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f6fcf58bdb549f00)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f6fcf58bdb549f00)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f6fcf58bdb549f00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f6fcf58bdb549f00)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f6fcf58bdb549f00)]
    fn rust_f6fcf58bdb549f00(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f6fcf58bdb549f00"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f6fcf58bdb549f00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F6FCF58BDB549F00,
        GROUP_NAME,
        "count_rust_w_x80_xff_f6fcf58bdb549f00"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f6fcf58bdb549f00)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f6fcf58bdb549f00)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f6fcf58bdb549f00)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f6fcf58bdb549f00)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f6fcf58bdb549f00)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f6fcf58bdb549f00)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f6fcf58bdb549f00)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f6fcf58bdb549f00)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f6fcf58bdb549f00)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f6fcf58bdb549f00)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f6fcf58bdb549f00)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f6fcf58bdb549f00)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f6fcf58bdb549f00)]
    fn reference_f6fcf58bdb549f00(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f6fcf58bdb549f00"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ffcc8bde3144fe7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FFCC8BDE3144FE7A,
        GROUP_NAME,
        "count_rust_http_tools_ietf_org_ffcc8bde3144fe7a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ffcc8bde3144fe7a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ffcc8bde3144fe7a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ffcc8bde3144fe7a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ffcc8bde3144fe7a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ffcc8bde3144fe7a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ffcc8bde3144fe7a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ffcc8bde3144fe7a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ffcc8bde3144fe7a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ffcc8bde3144fe7a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ffcc8bde3144fe7a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ffcc8bde3144fe7a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ffcc8bde3144fe7a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ffcc8bde3144fe7a)]
    fn rust_ffcc8bde3144fe7a(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ffcc8bde3144fe7a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ffcc8bde3144fe7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FFCC8BDE3144FE7A,
        GROUP_NAME,
        "count_rust_http_tools_ietf_org_ffcc8bde3144fe7a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ffcc8bde3144fe7a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ffcc8bde3144fe7a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ffcc8bde3144fe7a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ffcc8bde3144fe7a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ffcc8bde3144fe7a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ffcc8bde3144fe7a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ffcc8bde3144fe7a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ffcc8bde3144fe7a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ffcc8bde3144fe7a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ffcc8bde3144fe7a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ffcc8bde3144fe7a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ffcc8bde3144fe7a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ffcc8bde3144fe7a)]
    fn reference_ffcc8bde3144fe7a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ffcc8bde3144fe7a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_34a960e2d00daa5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_34A960E2D00DAA5E,
        GROUP_NAME,
        "count_rust_a_gitlab_merge_request_34a960e2d00daa5e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_34a960e2d00daa5e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_34a960e2d00daa5e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_34a960e2d00daa5e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_34a960e2d00daa5e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_34a960e2d00daa5e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_34a960e2d00daa5e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_34a960e2d00daa5e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_34a960e2d00daa5e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_34a960e2d00daa5e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_34a960e2d00daa5e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_34a960e2d00daa5e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_34a960e2d00daa5e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_34a960e2d00daa5e)]
    fn rust_34a960e2d00daa5e(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_34a960e2d00daa5e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34a960e2d00daa5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34A960E2D00DAA5E,
        GROUP_NAME,
        "count_rust_a_gitlab_merge_request_34a960e2d00daa5e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34a960e2d00daa5e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34a960e2d00daa5e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34a960e2d00daa5e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34a960e2d00daa5e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34a960e2d00daa5e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34a960e2d00daa5e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34a960e2d00daa5e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34a960e2d00daa5e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34a960e2d00daa5e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34a960e2d00daa5e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34a960e2d00daa5e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34a960e2d00daa5e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34a960e2d00daa5e)]
    fn reference_34a960e2d00daa5e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34a960e2d00daa5e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_38fa80761251aa6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_38FA80761251AA6C,
        GROUP_NAME,
        "count_rust_a_api_v_d_38fa80761251aa6c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_38fa80761251aa6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_38fa80761251aa6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_38fa80761251aa6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_38fa80761251aa6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_38fa80761251aa6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_38fa80761251aa6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_38fa80761251aa6c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_38fa80761251aa6c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_38fa80761251aa6c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_38fa80761251aa6c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_38fa80761251aa6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_38fa80761251aa6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_38fa80761251aa6c)]
    fn rust_38fa80761251aa6c(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_38fa80761251aa6c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_38fa80761251aa6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_38FA80761251AA6C,
        GROUP_NAME,
        "count_rust_a_api_v_d_38fa80761251aa6c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_38fa80761251aa6c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_38fa80761251aa6c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_38fa80761251aa6c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_38fa80761251aa6c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_38fa80761251aa6c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_38fa80761251aa6c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_38fa80761251aa6c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_38fa80761251aa6c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_38fa80761251aa6c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_38fa80761251aa6c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_38fa80761251aa6c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_38fa80761251aa6c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_38fa80761251aa6c)]
    fn reference_38fa80761251aa6c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_38fa80761251aa6c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6ea3c430b02a2dd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6EA3C430B02A2DD7,
        GROUP_NAME,
        "count_rust_a_gitlab_issue_templates_6ea3c430b02a2dd7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6ea3c430b02a2dd7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6ea3c430b02a2dd7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6ea3c430b02a2dd7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6ea3c430b02a2dd7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6ea3c430b02a2dd7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6ea3c430b02a2dd7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6ea3c430b02a2dd7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6ea3c430b02a2dd7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6ea3c430b02a2dd7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6ea3c430b02a2dd7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6ea3c430b02a2dd7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6ea3c430b02a2dd7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6ea3c430b02a2dd7)]
    fn rust_6ea3c430b02a2dd7(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6ea3c430b02a2dd7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6ea3c430b02a2dd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6EA3C430B02A2DD7,
        GROUP_NAME,
        "count_rust_a_gitlab_issue_templates_6ea3c430b02a2dd7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6ea3c430b02a2dd7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6ea3c430b02a2dd7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6ea3c430b02a2dd7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6ea3c430b02a2dd7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6ea3c430b02a2dd7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6ea3c430b02a2dd7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6ea3c430b02a2dd7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6ea3c430b02a2dd7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6ea3c430b02a2dd7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6ea3c430b02a2dd7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6ea3c430b02a2dd7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6ea3c430b02a2dd7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6ea3c430b02a2dd7)]
    fn reference_6ea3c430b02a2dd7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6ea3c430b02a2dd7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c55cd5e491780f59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C55CD5E491780F59, GROUP_NAME, "count_rust_a_w_z_c55cd5e491780f59")]
    #[bench::empty(args = (0usize), setup = setup_rust_c55cd5e491780f59)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c55cd5e491780f59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c55cd5e491780f59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c55cd5e491780f59)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c55cd5e491780f59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c55cd5e491780f59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c55cd5e491780f59)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c55cd5e491780f59)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c55cd5e491780f59)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c55cd5e491780f59)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c55cd5e491780f59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c55cd5e491780f59)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c55cd5e491780f59)]
    fn rust_c55cd5e491780f59(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c55cd5e491780f59"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c55cd5e491780f59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C55CD5E491780F59,
        GROUP_NAME,
        "count_rust_a_w_z_c55cd5e491780f59"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c55cd5e491780f59)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c55cd5e491780f59)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c55cd5e491780f59)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c55cd5e491780f59)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c55cd5e491780f59)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c55cd5e491780f59)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c55cd5e491780f59)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c55cd5e491780f59)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c55cd5e491780f59)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c55cd5e491780f59)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c55cd5e491780f59)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c55cd5e491780f59)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c55cd5e491780f59)]
    fn reference_c55cd5e491780f59(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c55cd5e491780f59"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e0d3c7e4e27d86ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E0D3C7E4E27D86AC,
        GROUP_NAME,
        "count_pcre_import_e0d3c7e4e27d86ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e0d3c7e4e27d86ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e0d3c7e4e27d86ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e0d3c7e4e27d86ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e0d3c7e4e27d86ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e0d3c7e4e27d86ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e0d3c7e4e27d86ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e0d3c7e4e27d86ac)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e0d3c7e4e27d86ac)]
    #[bench::space_run(args = (8usize), setup = setup_native_e0d3c7e4e27d86ac)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e0d3c7e4e27d86ac)]
    #[bench::alternating(args = (10usize), setup = setup_native_e0d3c7e4e27d86ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e0d3c7e4e27d86ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e0d3c7e4e27d86ac)]
    fn native_e0d3c7e4e27d86ac(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e0d3c7e4e27d86ac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e0d3c7e4e27d86ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E0D3C7E4E27D86AC,
        GROUP_NAME,
        "count_rust_import_e0d3c7e4e27d86ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e0d3c7e4e27d86ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e0d3c7e4e27d86ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e0d3c7e4e27d86ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e0d3c7e4e27d86ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e0d3c7e4e27d86ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e0d3c7e4e27d86ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e0d3c7e4e27d86ac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e0d3c7e4e27d86ac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e0d3c7e4e27d86ac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e0d3c7e4e27d86ac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e0d3c7e4e27d86ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e0d3c7e4e27d86ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e0d3c7e4e27d86ac)]
    fn rust_e0d3c7e4e27d86ac(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e0d3c7e4e27d86ac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0d3c7e4e27d86ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0D3C7E4E27D86AC,
        GROUP_NAME,
        "count_rust_import_e0d3c7e4e27d86ac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0d3c7e4e27d86ac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0d3c7e4e27d86ac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0d3c7e4e27d86ac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0d3c7e4e27d86ac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0d3c7e4e27d86ac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0d3c7e4e27d86ac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0d3c7e4e27d86ac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0d3c7e4e27d86ac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0d3c7e4e27d86ac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0d3c7e4e27d86ac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0d3c7e4e27d86ac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0d3c7e4e27d86ac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0d3c7e4e27d86ac)]
    fn reference_e0d3c7e4e27d86ac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0d3c7e4e27d86ac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e28d3d5066b2b745(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E28D3D5066B2B745,
        GROUP_NAME,
        "count_rust_a_api_v1_statuses_e28d3d5066b2b745"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e28d3d5066b2b745)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e28d3d5066b2b745)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e28d3d5066b2b745)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e28d3d5066b2b745)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e28d3d5066b2b745)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e28d3d5066b2b745)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e28d3d5066b2b745)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e28d3d5066b2b745)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e28d3d5066b2b745)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e28d3d5066b2b745)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e28d3d5066b2b745)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e28d3d5066b2b745)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e28d3d5066b2b745)]
    fn rust_e28d3d5066b2b745(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e28d3d5066b2b745"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e28d3d5066b2b745(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E28D3D5066B2B745,
        GROUP_NAME,
        "count_rust_a_api_v1_statuses_e28d3d5066b2b745"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e28d3d5066b2b745)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e28d3d5066b2b745)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e28d3d5066b2b745)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e28d3d5066b2b745)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e28d3d5066b2b745)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e28d3d5066b2b745)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e28d3d5066b2b745)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e28d3d5066b2b745)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e28d3d5066b2b745)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e28d3d5066b2b745)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e28d3d5066b2b745)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e28d3d5066b2b745)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e28d3d5066b2b745)]
    fn reference_e28d3d5066b2b745(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e28d3d5066b2b745"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7b4a2e367b08090(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A7B4A2E367B08090,
        GROUP_NAME,
        "count_rust_pm_to_blib_s_a7b4a2e367b08090"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a7b4a2e367b08090)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7b4a2e367b08090)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7b4a2e367b08090)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7b4a2e367b08090)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7b4a2e367b08090)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7b4a2e367b08090)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7b4a2e367b08090)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7b4a2e367b08090)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7b4a2e367b08090)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7b4a2e367b08090)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7b4a2e367b08090)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7b4a2e367b08090)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7b4a2e367b08090)]
    fn rust_a7b4a2e367b08090(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7b4a2e367b08090"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7b4a2e367b08090(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7B4A2E367B08090,
        GROUP_NAME,
        "count_rust_pm_to_blib_s_a7b4a2e367b08090"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7b4a2e367b08090)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7b4a2e367b08090)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7b4a2e367b08090)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7b4a2e367b08090)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7b4a2e367b08090)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7b4a2e367b08090)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7b4a2e367b08090)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7b4a2e367b08090)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7b4a2e367b08090)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7b4a2e367b08090)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7b4a2e367b08090)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7b4a2e367b08090)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7b4a2e367b08090)]
    fn reference_a7b4a2e367b08090(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7b4a2e367b08090"
        );
        std::hint::black_box(result)
    }
    fn setup_native_63248af55d25a72c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_63248AF55D25A72C,
        GROUP_NAME,
        "count_pcre_http_d_d_s_63248af55d25a72c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_63248af55d25a72c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_63248af55d25a72c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_63248af55d25a72c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_63248af55d25a72c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_63248af55d25a72c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_63248af55d25a72c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_63248af55d25a72c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_63248af55d25a72c)]
    #[bench::space_run(args = (8usize), setup = setup_native_63248af55d25a72c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_63248af55d25a72c)]
    #[bench::alternating(args = (10usize), setup = setup_native_63248af55d25a72c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_63248af55d25a72c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_63248af55d25a72c)]
    fn native_63248af55d25a72c(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_63248af55d25a72c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_63248af55d25a72c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_63248AF55D25A72C,
        GROUP_NAME,
        "count_rust_http_d_d_s_63248af55d25a72c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_63248af55d25a72c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_63248af55d25a72c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_63248af55d25a72c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_63248af55d25a72c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_63248af55d25a72c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_63248af55d25a72c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_63248af55d25a72c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_63248af55d25a72c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_63248af55d25a72c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_63248af55d25a72c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_63248af55d25a72c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_63248af55d25a72c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_63248af55d25a72c)]
    fn rust_63248af55d25a72c(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_63248af55d25a72c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_63248af55d25a72c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_63248AF55D25A72C,
        GROUP_NAME,
        "count_rust_http_d_d_s_63248af55d25a72c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_63248af55d25a72c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_63248af55d25a72c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_63248af55d25a72c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_63248af55d25a72c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_63248af55d25a72c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_63248af55d25a72c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_63248af55d25a72c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_63248af55d25a72c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_63248af55d25a72c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_63248af55d25a72c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_63248af55d25a72c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_63248af55d25a72c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_63248af55d25a72c)]
    fn reference_63248af55d25a72c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_63248af55d25a72c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a480a77de3cc0584(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A480A77DE3CC0584,
        GROUP_NAME,
        "count_rust_http_d_d_200_a480a77de3cc0584"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a480a77de3cc0584)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a480a77de3cc0584)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a480a77de3cc0584)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a480a77de3cc0584)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a480a77de3cc0584)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a480a77de3cc0584)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a480a77de3cc0584)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a480a77de3cc0584)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a480a77de3cc0584)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a480a77de3cc0584)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a480a77de3cc0584)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a480a77de3cc0584)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a480a77de3cc0584)]
    fn rust_a480a77de3cc0584(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a480a77de3cc0584"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a480a77de3cc0584(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A480A77DE3CC0584,
        GROUP_NAME,
        "count_rust_http_d_d_200_a480a77de3cc0584"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a480a77de3cc0584)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a480a77de3cc0584)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a480a77de3cc0584)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a480a77de3cc0584)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a480a77de3cc0584)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a480a77de3cc0584)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a480a77de3cc0584)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a480a77de3cc0584)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a480a77de3cc0584)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a480a77de3cc0584)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a480a77de3cc0584)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a480a77de3cc0584)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a480a77de3cc0584)]
    fn reference_a480a77de3cc0584(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a480a77de3cc0584"
        );
        std::hint::black_box(result)
    }
    fn setup_native_db66fc2509e0ae39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DB66FC2509E0AE39,
        GROUP_NAME,
        "count_pcre_note_s_defined_s_db66fc2509e0ae39"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_db66fc2509e0ae39)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_db66fc2509e0ae39)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_db66fc2509e0ae39)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_db66fc2509e0ae39)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_db66fc2509e0ae39)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_db66fc2509e0ae39)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_db66fc2509e0ae39)]
    #[bench::zero_run(args = (7usize), setup = setup_native_db66fc2509e0ae39)]
    #[bench::space_run(args = (8usize), setup = setup_native_db66fc2509e0ae39)]
    #[bench::newline_run(args = (9usize), setup = setup_native_db66fc2509e0ae39)]
    #[bench::alternating(args = (10usize), setup = setup_native_db66fc2509e0ae39)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_db66fc2509e0ae39)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_db66fc2509e0ae39)]
    fn native_db66fc2509e0ae39(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_db66fc2509e0ae39"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_db66fc2509e0ae39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DB66FC2509E0AE39,
        GROUP_NAME,
        "count_rust_note_s_defined_s_db66fc2509e0ae39"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_db66fc2509e0ae39)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_db66fc2509e0ae39)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_db66fc2509e0ae39)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_db66fc2509e0ae39)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_db66fc2509e0ae39)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_db66fc2509e0ae39)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_db66fc2509e0ae39)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_db66fc2509e0ae39)]
    #[bench::space_run(args = (8usize), setup = setup_rust_db66fc2509e0ae39)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_db66fc2509e0ae39)]
    #[bench::alternating(args = (10usize), setup = setup_rust_db66fc2509e0ae39)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_db66fc2509e0ae39)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_db66fc2509e0ae39)]
    fn rust_db66fc2509e0ae39(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_db66fc2509e0ae39"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_db66fc2509e0ae39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DB66FC2509E0AE39,
        GROUP_NAME,
        "count_rust_note_s_defined_s_db66fc2509e0ae39"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_db66fc2509e0ae39)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_db66fc2509e0ae39)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_db66fc2509e0ae39)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_db66fc2509e0ae39)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_db66fc2509e0ae39)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_db66fc2509e0ae39)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_db66fc2509e0ae39)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_db66fc2509e0ae39)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_db66fc2509e0ae39)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_db66fc2509e0ae39)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_db66fc2509e0ae39)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_db66fc2509e0ae39)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_db66fc2509e0ae39)]
    fn reference_db66fc2509e0ae39(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_db66fc2509e0ae39"
        );
        std::hint::black_box(result)
    }
    fn setup_native_de103fa34d287581(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DE103FA34D287581,
        GROUP_NAME,
        "count_pcre_fgenesh_exon_s_gene_de103fa34d287581"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_de103fa34d287581)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_de103fa34d287581)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_de103fa34d287581)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_de103fa34d287581)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_de103fa34d287581)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_de103fa34d287581)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_de103fa34d287581)]
    #[bench::zero_run(args = (7usize), setup = setup_native_de103fa34d287581)]
    #[bench::space_run(args = (8usize), setup = setup_native_de103fa34d287581)]
    #[bench::newline_run(args = (9usize), setup = setup_native_de103fa34d287581)]
    #[bench::alternating(args = (10usize), setup = setup_native_de103fa34d287581)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_de103fa34d287581)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_de103fa34d287581)]
    fn native_de103fa34d287581(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_de103fa34d287581"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_de103fa34d287581(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DE103FA34D287581,
        GROUP_NAME,
        "count_rust_fgenesh_exon_s_gene_de103fa34d287581"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_de103fa34d287581)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_de103fa34d287581)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_de103fa34d287581)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_de103fa34d287581)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_de103fa34d287581)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_de103fa34d287581)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_de103fa34d287581)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_de103fa34d287581)]
    #[bench::space_run(args = (8usize), setup = setup_rust_de103fa34d287581)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_de103fa34d287581)]
    #[bench::alternating(args = (10usize), setup = setup_rust_de103fa34d287581)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_de103fa34d287581)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_de103fa34d287581)]
    fn rust_de103fa34d287581(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_de103fa34d287581"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_de103fa34d287581(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DE103FA34D287581,
        GROUP_NAME,
        "count_rust_fgenesh_exon_s_gene_de103fa34d287581"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_de103fa34d287581)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_de103fa34d287581)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_de103fa34d287581)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_de103fa34d287581)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_de103fa34d287581)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_de103fa34d287581)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_de103fa34d287581)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_de103fa34d287581)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_de103fa34d287581)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_de103fa34d287581)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_de103fa34d287581)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_de103fa34d287581)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_de103fa34d287581)]
    fn reference_de103fa34d287581(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_de103fa34d287581"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5cd8c557a2627f51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5CD8C557A2627F51,
        GROUP_NAME,
        "count_rust_a_use_s_english_5cd8c557a2627f51"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5cd8c557a2627f51)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5cd8c557a2627f51)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5cd8c557a2627f51)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5cd8c557a2627f51)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5cd8c557a2627f51)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5cd8c557a2627f51)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5cd8c557a2627f51)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5cd8c557a2627f51)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5cd8c557a2627f51)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5cd8c557a2627f51)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5cd8c557a2627f51)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5cd8c557a2627f51)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5cd8c557a2627f51)]
    fn rust_5cd8c557a2627f51(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5cd8c557a2627f51"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5cd8c557a2627f51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5CD8C557A2627F51,
        GROUP_NAME,
        "count_rust_a_use_s_english_5cd8c557a2627f51"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5cd8c557a2627f51)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5cd8c557a2627f51)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5cd8c557a2627f51)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5cd8c557a2627f51)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5cd8c557a2627f51)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5cd8c557a2627f51)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5cd8c557a2627f51)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5cd8c557a2627f51)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5cd8c557a2627f51)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5cd8c557a2627f51)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5cd8c557a2627f51)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5cd8c557a2627f51)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5cd8c557a2627f51)]
    fn reference_5cd8c557a2627f51(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5cd8c557a2627f51"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4f36aa66b048c73a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4F36AA66B048C73A,
        GROUP_NAME,
        "count_rust_ahttps_w_hf_space_4f36aa66b048c73a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4f36aa66b048c73a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4f36aa66b048c73a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4f36aa66b048c73a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4f36aa66b048c73a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4f36aa66b048c73a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4f36aa66b048c73a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4f36aa66b048c73a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4f36aa66b048c73a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4f36aa66b048c73a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4f36aa66b048c73a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4f36aa66b048c73a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4f36aa66b048c73a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4f36aa66b048c73a)]
    fn rust_4f36aa66b048c73a(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4f36aa66b048c73a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4f36aa66b048c73a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4F36AA66B048C73A,
        GROUP_NAME,
        "count_rust_ahttps_w_hf_space_4f36aa66b048c73a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4f36aa66b048c73a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4f36aa66b048c73a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4f36aa66b048c73a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4f36aa66b048c73a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4f36aa66b048c73a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4f36aa66b048c73a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4f36aa66b048c73a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4f36aa66b048c73a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4f36aa66b048c73a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4f36aa66b048c73a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4f36aa66b048c73a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4f36aa66b048c73a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4f36aa66b048c73a)]
    fn reference_4f36aa66b048c73a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4f36aa66b048c73a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fa859fab9024e187(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FA859FAB9024E187,
        GROUP_NAME,
        "count_rust_ahttps_w_bolt_host_fa859fab9024e187"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fa859fab9024e187)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fa859fab9024e187)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fa859fab9024e187)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fa859fab9024e187)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fa859fab9024e187)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fa859fab9024e187)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fa859fab9024e187)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fa859fab9024e187)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fa859fab9024e187)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fa859fab9024e187)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fa859fab9024e187)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fa859fab9024e187)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fa859fab9024e187)]
    fn rust_fa859fab9024e187(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fa859fab9024e187"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa859fab9024e187(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA859FAB9024E187,
        GROUP_NAME,
        "count_rust_ahttps_w_bolt_host_fa859fab9024e187"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa859fab9024e187)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa859fab9024e187)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa859fab9024e187)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa859fab9024e187)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa859fab9024e187)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa859fab9024e187)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa859fab9024e187)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa859fab9024e187)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa859fab9024e187)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa859fab9024e187)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa859fab9024e187)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa859fab9024e187)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa859fab9024e187)]
    fn reference_fa859fab9024e187(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa859fab9024e187"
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
                criterion::BenchmarkId::new(RUST_1671F7283AA0F03D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1671f7283aa0f03d(regime);
                    bencher.iter(|| rust_1671f7283aa0f03d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1671F7283AA0F03D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1671f7283aa0f03d(regime);
                    bencher.iter(|| reference_1671f7283aa0f03d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_26FD41399AA450A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_26fd41399aa450a4(regime);
                    bencher.iter(|| rust_26fd41399aa450a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_26FD41399AA450A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_26fd41399aa450a4(regime);
                    bencher.iter(|| reference_26fd41399aa450a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_57F86CD91F455103.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_57f86cd91f455103(regime);
                    bencher.iter(|| rust_57f86cd91f455103(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_57F86CD91F455103.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_57f86cd91f455103(regime);
                    bencher.iter(|| reference_57f86cd91f455103(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5D6DBB6BB65BA051.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5d6dbb6bb65ba051(regime);
                    bencher.iter(|| rust_5d6dbb6bb65ba051(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5D6DBB6BB65BA051.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5d6dbb6bb65ba051(regime);
                    bencher.iter(|| reference_5d6dbb6bb65ba051(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6886CD9C3FF44162.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6886cd9c3ff44162(regime);
                    bencher.iter(|| rust_6886cd9c3ff44162(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6886CD9C3FF44162.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6886cd9c3ff44162(regime);
                    bencher.iter(|| reference_6886cd9c3ff44162(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_821E433F60732840.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_821e433f60732840(regime);
                    bencher.iter(|| rust_821e433f60732840(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_821E433F60732840.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_821e433f60732840(regime);
                    bencher.iter(|| reference_821e433f60732840(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F10ED94C6AF2980E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f10ed94c6af2980e(regime);
                    bencher.iter(|| rust_f10ed94c6af2980e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F10ED94C6AF2980E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f10ed94c6af2980e(regime);
                    bencher.iter(|| reference_f10ed94c6af2980e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CF1231F3C1CFC013.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cf1231f3c1cfc013(regime);
                    bencher.iter(|| native_cf1231f3c1cfc013(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF1231F3C1CFC013.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf1231f3c1cfc013(regime);
                    bencher.iter(|| rust_cf1231f3c1cfc013(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF1231F3C1CFC013.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf1231f3c1cfc013(regime);
                    bencher.iter(|| reference_cf1231f3c1cfc013(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_21FFC888A8300EBB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_21ffc888a8300ebb(regime);
                    bencher.iter(|| rust_21ffc888a8300ebb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_21FFC888A8300EBB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_21ffc888a8300ebb(regime);
                    bencher.iter(|| reference_21ffc888a8300ebb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6F36C61C8199EFD2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6f36c61c8199efd2(regime);
                    bencher.iter(|| rust_6f36c61c8199efd2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6F36C61C8199EFD2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6f36c61c8199efd2(regime);
                    bencher.iter(|| reference_6f36c61c8199efd2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2293919FEE08C371.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2293919fee08c371(regime);
                    bencher.iter(|| rust_2293919fee08c371(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2293919FEE08C371.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2293919fee08c371(regime);
                    bencher.iter(|| reference_2293919fee08c371(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_30D24AC1577D8387.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_30d24ac1577d8387(regime);
                    bencher.iter(|| native_30d24ac1577d8387(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_30D24AC1577D8387.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_30d24ac1577d8387(regime);
                    bencher.iter(|| rust_30d24ac1577d8387(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_30D24AC1577D8387.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_30d24ac1577d8387(regime);
                    bencher.iter(|| reference_30d24ac1577d8387(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5B0BDDFEFA89D40F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5b0bddfefa89d40f(regime);
                    bencher.iter(|| native_5b0bddfefa89d40f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5B0BDDFEFA89D40F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5b0bddfefa89d40f(regime);
                    bencher.iter(|| rust_5b0bddfefa89d40f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5B0BDDFEFA89D40F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5b0bddfefa89d40f(regime);
                    bencher.iter(|| reference_5b0bddfefa89d40f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_436CF4F5E0994049.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_436cf4f5e0994049(regime);
                    bencher.iter(|| native_436cf4f5e0994049(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_436CF4F5E0994049.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_436cf4f5e0994049(regime);
                    bencher.iter(|| rust_436cf4f5e0994049(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_436CF4F5E0994049.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_436cf4f5e0994049(regime);
                    bencher.iter(|| reference_436cf4f5e0994049(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_329A50268D7B485B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_329a50268d7b485b(regime);
                    bencher.iter(|| rust_329a50268d7b485b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_329A50268D7B485B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_329a50268d7b485b(regime);
                    bencher.iter(|| reference_329a50268d7b485b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A04A317E82F25CF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a04a317e82f25cf7(regime);
                    bencher.iter(|| rust_a04a317e82f25cf7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A04A317E82F25CF7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a04a317e82f25cf7(regime);
                    bencher.iter(|| reference_a04a317e82f25cf7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F6FCF58BDB549F00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f6fcf58bdb549f00(regime);
                    bencher.iter(|| rust_f6fcf58bdb549f00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F6FCF58BDB549F00.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f6fcf58bdb549f00(regime);
                    bencher.iter(|| reference_f6fcf58bdb549f00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FFCC8BDE3144FE7A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ffcc8bde3144fe7a(regime);
                    bencher.iter(|| rust_ffcc8bde3144fe7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FFCC8BDE3144FE7A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ffcc8bde3144fe7a(regime);
                    bencher.iter(|| reference_ffcc8bde3144fe7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_34A960E2D00DAA5E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_34a960e2d00daa5e(regime);
                    bencher.iter(|| rust_34a960e2d00daa5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34A960E2D00DAA5E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34a960e2d00daa5e(regime);
                    bencher.iter(|| reference_34a960e2d00daa5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_38FA80761251AA6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_38fa80761251aa6c(regime);
                    bencher.iter(|| rust_38fa80761251aa6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_38FA80761251AA6C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_38fa80761251aa6c(regime);
                    bencher.iter(|| reference_38fa80761251aa6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6EA3C430B02A2DD7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6ea3c430b02a2dd7(regime);
                    bencher.iter(|| rust_6ea3c430b02a2dd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6EA3C430B02A2DD7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6ea3c430b02a2dd7(regime);
                    bencher.iter(|| reference_6ea3c430b02a2dd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C55CD5E491780F59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c55cd5e491780f59(regime);
                    bencher.iter(|| rust_c55cd5e491780f59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C55CD5E491780F59.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c55cd5e491780f59(regime);
                    bencher.iter(|| reference_c55cd5e491780f59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E0D3C7E4E27D86AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e0d3c7e4e27d86ac(regime);
                    bencher.iter(|| native_e0d3c7e4e27d86ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E0D3C7E4E27D86AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e0d3c7e4e27d86ac(regime);
                    bencher.iter(|| rust_e0d3c7e4e27d86ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0D3C7E4E27D86AC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0d3c7e4e27d86ac(regime);
                    bencher.iter(|| reference_e0d3c7e4e27d86ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E28D3D5066B2B745.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e28d3d5066b2b745(regime);
                    bencher.iter(|| rust_e28d3d5066b2b745(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E28D3D5066B2B745.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e28d3d5066b2b745(regime);
                    bencher.iter(|| reference_e28d3d5066b2b745(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7B4A2E367B08090.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7b4a2e367b08090(regime);
                    bencher.iter(|| rust_a7b4a2e367b08090(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7B4A2E367B08090.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7b4a2e367b08090(regime);
                    bencher.iter(|| reference_a7b4a2e367b08090(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_63248AF55D25A72C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_63248af55d25a72c(regime);
                    bencher.iter(|| native_63248af55d25a72c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_63248AF55D25A72C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_63248af55d25a72c(regime);
                    bencher.iter(|| rust_63248af55d25a72c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_63248AF55D25A72C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_63248af55d25a72c(regime);
                    bencher.iter(|| reference_63248af55d25a72c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A480A77DE3CC0584.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a480a77de3cc0584(regime);
                    bencher.iter(|| rust_a480a77de3cc0584(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A480A77DE3CC0584.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a480a77de3cc0584(regime);
                    bencher.iter(|| reference_a480a77de3cc0584(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DB66FC2509E0AE39.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_db66fc2509e0ae39(regime);
                    bencher.iter(|| native_db66fc2509e0ae39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DB66FC2509E0AE39.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_db66fc2509e0ae39(regime);
                    bencher.iter(|| rust_db66fc2509e0ae39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DB66FC2509E0AE39.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_db66fc2509e0ae39(regime);
                    bencher.iter(|| reference_db66fc2509e0ae39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DE103FA34D287581.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_de103fa34d287581(regime);
                    bencher.iter(|| native_de103fa34d287581(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DE103FA34D287581.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_de103fa34d287581(regime);
                    bencher.iter(|| rust_de103fa34d287581(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DE103FA34D287581.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_de103fa34d287581(regime);
                    bencher.iter(|| reference_de103fa34d287581(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5CD8C557A2627F51.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5cd8c557a2627f51(regime);
                    bencher.iter(|| rust_5cd8c557a2627f51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5CD8C557A2627F51.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5cd8c557a2627f51(regime);
                    bencher.iter(|| reference_5cd8c557a2627f51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4F36AA66B048C73A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4f36aa66b048c73a(regime);
                    bencher.iter(|| rust_4f36aa66b048c73a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4F36AA66B048C73A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4f36aa66b048c73a(regime);
                    bencher.iter(|| reference_4f36aa66b048c73a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FA859FAB9024E187.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fa859fab9024e187(regime);
                    bencher.iter(|| rust_fa859fab9024e187(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA859FAB9024E187.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa859fab9024e187(regime);
                    bencher.iter(|| reference_fa859fab9024e187(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_1671F7283AA0F03D , REFERENCE_1671F7283AA0F03D , RUST_26FD41399AA450A4 , REFERENCE_26FD41399AA450A4 , RUST_57F86CD91F455103 , REFERENCE_57F86CD91F455103 , RUST_5D6DBB6BB65BA051 , REFERENCE_5D6DBB6BB65BA051 , RUST_6886CD9C3FF44162 , REFERENCE_6886CD9C3FF44162 , RUST_821E433F60732840 , REFERENCE_821E433F60732840 , RUST_F10ED94C6AF2980E , REFERENCE_F10ED94C6AF2980E , NATIVE_CF1231F3C1CFC013 , RUST_CF1231F3C1CFC013 , REFERENCE_CF1231F3C1CFC013 , RUST_21FFC888A8300EBB , REFERENCE_21FFC888A8300EBB , RUST_6F36C61C8199EFD2 , REFERENCE_6F36C61C8199EFD2 , RUST_2293919FEE08C371 , REFERENCE_2293919FEE08C371 , NATIVE_30D24AC1577D8387 , RUST_30D24AC1577D8387 , REFERENCE_30D24AC1577D8387 , NATIVE_5B0BDDFEFA89D40F , RUST_5B0BDDFEFA89D40F , REFERENCE_5B0BDDFEFA89D40F , NATIVE_436CF4F5E0994049 , RUST_436CF4F5E0994049 , REFERENCE_436CF4F5E0994049 , RUST_329A50268D7B485B , REFERENCE_329A50268D7B485B , RUST_A04A317E82F25CF7 , REFERENCE_A04A317E82F25CF7 , RUST_F6FCF58BDB549F00 , REFERENCE_F6FCF58BDB549F00 , RUST_FFCC8BDE3144FE7A , REFERENCE_FFCC8BDE3144FE7A , RUST_34A960E2D00DAA5E , REFERENCE_34A960E2D00DAA5E , RUST_38FA80761251AA6C , REFERENCE_38FA80761251AA6C , RUST_6EA3C430B02A2DD7 , REFERENCE_6EA3C430B02A2DD7 , RUST_C55CD5E491780F59 , REFERENCE_C55CD5E491780F59 , NATIVE_E0D3C7E4E27D86AC , RUST_E0D3C7E4E27D86AC , REFERENCE_E0D3C7E4E27D86AC , RUST_E28D3D5066B2B745 , REFERENCE_E28D3D5066B2B745 , RUST_A7B4A2E367B08090 , REFERENCE_A7B4A2E367B08090 , NATIVE_63248AF55D25A72C , RUST_63248AF55D25A72C , REFERENCE_63248AF55D25A72C , RUST_A480A77DE3CC0584 , REFERENCE_A480A77DE3CC0584 , NATIVE_DB66FC2509E0AE39 , RUST_DB66FC2509E0AE39 , REFERENCE_DB66FC2509E0AE39 , NATIVE_DE103FA34D287581 , RUST_DE103FA34D287581 , REFERENCE_DE103FA34D287581 , RUST_5CD8C557A2627F51 , REFERENCE_5CD8C557A2627F51 , RUST_4F36AA66B048C73A , REFERENCE_4F36AA66B048C73A , RUST_FA859FAB9024E187 , REFERENCE_FA859FAB9024E187] , } , } ,);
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
