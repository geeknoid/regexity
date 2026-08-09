//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_ascii_003";
regexity::regex!(Native0, "<(\\$[a-z][0-9a-z\\-]*|\\*)", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "<(\\$[a-z][0-9a-z\\-]*|\\*)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "_-([spu]|[0-9a-f][0-9a-f])-", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "_-([spu]|[0-9a-f][0-9a-f])-", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "\\\\([Nnever\\\\fartz0b]|x([0-9a-fA-F]{2}))",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "\\\\([Nnever\\\\fartz0b]|x([0-9a-fA-F]{2}))",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "&([a-zA-Z0-9]{2,6}|#[0-9]{2,4});", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "&([a-zA-Z0-9]{2,6}|#[0-9]{2,4});", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "5(\\{\\\\b0\\}|)[ ]*2006F00(\\{\\\\b0\\}|)[ ]*6F007(\\{\\\\b0\\}|)[ ]*400200045(\\{\\\\b0\\}|)[ ]*006(\\{\\\\b0\\}|)[ ]*E007(\\{\\\\b0\\}|)[ ]*400720079",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "5(\\{\\\\b0\\}|)[ ]*2006F00(\\{\\\\b0\\}|)[ ]*6F007(\\{\\\\b0\\}|)[ ]*400200045(\\{\\\\b0\\}|)[ ]*006(\\{\\\\b0\\}|)[ ]*E007(\\{\\\\b0\\}|)[ ]*400720079",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "Q(\\x0D\\x0A|)W(\\x0D\\x0A|)N(\\x0D\\x0A|)0(\\x0D\\x0A|)a(\\x0D\\x0A|)X(\\x0D\\x0A|)Z(\\x0D\\x0A|)l(\\x0D\\x0A|)T(\\x0D\\x0A|)W",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "Q(\\x0D\\x0A|)W(\\x0D\\x0A|)N(\\x0D\\x0A|)0(\\x0D\\x0A|)a(\\x0D\\x0A|)X(\\x0D\\x0A|)Z(\\x0D\\x0A|)l(\\x0D\\x0A|)T(\\x0D\\x0A|)W",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "sun\\.org\\.mozilla\\.javascript\\.internal\\.(Context|GeneratedClassLoader)",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "sun\\.org\\.mozilla\\.javascript\\.internal\\.(Context|GeneratedClassLoader)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "app/(views|helpers)", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "app/(views|helpers)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "<(head|body)", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "<(head|body)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "PRIMER_(LEFT|RIGHT)", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "PRIMER_(LEFT|RIGHT)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\/(\\.|%2e)%2e\\/", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\/(\\.|%2e)%2e\\/", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "PRIMER_(RIGHT|LEFT)_SEQUENCE", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "PRIMER_(RIGHT|LEFT)_SEQUENCE", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\x00_Cor(Exe|Dll)Main\\x00", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\x00_Cor(Exe|Dll)Main\\x00", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "_(task|action)=logout", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "_(task|action)=logout", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "application\\/(pgp|pkcs7)-signature",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "application\\/(pgp|pkcs7)-signature",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "PRIMER_(LEFT|RIGHT)_SEQUENCE", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "PRIMER_(LEFT|RIGHT)_SEQUENCE", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "/(docs|etc)/", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "/(docs|etc)/", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "ENCODING=(QUOTED-PRINTABLE|B|BASE64)",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "ENCODING=(QUOTED-PRINTABLE|B|BASE64)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "<(script|iframe|object)", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "<(script|iframe|object)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "<(html|head|body)", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "<(html|head|body)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "Hsp\\_(midline|qseq|hseq)", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "Hsp\\_(midline|qseq|hseq)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "<script language=\"(vb|jscript|c#)",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "<script language=\"(vb|jscript|c#)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "Hsp\\_(qseq|hseq|midline)", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "Hsp\\_(qseq|hseq|midline)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "shells: \\[(:bash|:zsh|:fish)\\]", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "shells: \\[(:bash|:zsh|:fish)\\]", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "include\\(\\$_(GET|POST|REQUEST)\\[",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "include\\(\\$_(GET|POST|REQUEST)\\[",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "HARDWARE\\\\ACPI\\\\(DSDT|FADT|RSDT)\\\\VBOX__",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "HARDWARE\\\\ACPI\\\\(DSDT|FADT|RSDT)\\\\VBOX__",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "; (Avea inTouch 2|soft stone|tmn smart a7|Movistar[ _]Link)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "; (Avea inTouch 2|soft stone|tmn smart a7|Movistar[ _]Link)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "\\.(asp|aspx|jsp|php)\\?cmd=[a-z0-9%+\\-\\/\\.]{3,20} HTTP\\/1\\.[01][\"']? 200",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "\\.(asp|aspx|jsp|php)\\?cmd=[a-z0-9%+\\-\\/\\.]{3,20} HTTP\\/1\\.[01][\"']? 200",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "Nintendo (Switch|DS|3DS|DSi|Wii);",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "Nintendo (Switch|DS|3DS|DSi|Wii);", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "POST (\\/owa\\/auth\\/Current\\/themes\\/resources\\/logon\\.css|\\/owa\\/auth\\/Current\\/themes\\/resources\\/owafont_ja\\.css|\\/owa\\/auth\\/Current\\/themes\\/resources\\/lgnbotl\\.gif|\\/owa\\/auth\\/Current\\/themes\\/resources\\/owafont_ko\\.css|\\/owa\\/auth\\/Current\\/themes\\/resources\\/SegoeUI-SemiBold\\.eot|\\/owa\\/auth\\/Current\\/themes\\/resources\\/SegoeUI-SemiLight\\.ttf|\\/owa\\/auth\\/Current\\/themes\\/resources\\/lgnbotl\\.gif)",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "POST (\\/owa\\/auth\\/Current\\/themes\\/resources\\/logon\\.css|\\/owa\\/auth\\/Current\\/themes\\/resources\\/owafont_ja\\.css|\\/owa\\/auth\\/Current\\/themes\\/resources\\/lgnbotl\\.gif|\\/owa\\/auth\\/Current\\/themes\\/resources\\/owafont_ko\\.css|\\/owa\\/auth\\/Current\\/themes\\/resources\\/SegoeUI-SemiBold\\.eot|\\/owa\\/auth\\/Current\\/themes\\/resources\\/SegoeUI-SemiLight\\.ttf|\\/owa\\/auth\\/Current\\/themes\\/resources\\/lgnbotl\\.gif)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "@calendar=(japanese|buddhist|chinese|persian|indian|islamic|hebrew|coptic|ethiopic)",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "@calendar=(japanese|buddhist|chinese|persian|indian|islamic|hebrew|coptic|ethiopic)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "\\$\\{jndi:(ldap|ldaps|rmi|dns|iiop|http|nis|nds|corba):\\/[\\/]?[a-z-\\.0-9]{3,120}:[0-9]{2,5}\\/[a-zA-Z\\.]{1,32}\\}",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "\\$\\{jndi:(ldap|ldaps|rmi|dns|iiop|http|nis|nds|corba):\\/[\\/]?[a-z-\\.0-9]{3,120}:[0-9]{2,5}\\/[a-zA-Z\\.]{1,32}\\}",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 4262usize,
        id: "6723e083b1101559",
        pattern: "<(\\$[a-z][0-9a-z\\-]*|\\*)",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/modules/ckeditor5/src/HTMLRestrictions.php",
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
        index: 12985usize,
        id: "1a8d63216c3bf0dd",
        pattern: "_-([spu]|[0-9a-f][0-9a-f])-",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-cvsserver.perl",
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
        index: 7482usize,
        id: "f3054e6e57d7811e",
        pattern: "\\\\([Nnever\\\\fartz0b]|x([0-9a-fA-F]{2}))",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/CPAN/Meta/YAML.pm",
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
        index: 438usize,
        id: "c7460354f2db4454",
        pattern: "&([a-zA-Z0-9]{2,6}|#[0-9]{2,4});",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_html2text.php",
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
        index: 3704usize,
        id: "136ab2e5cf64def3",
        pattern: "5(\\{\\\\b0\\}|)[ ]*2006F00(\\{\\\\b0\\}|)[ ]*6F007(\\{\\\\b0\\}|)[ ]*400200045(\\{\\\\b0\\}|)[ ]*006(\\{\\\\b0\\}|)[ ]*E007(\\{\\\\b0\\}|)[ ]*400720079",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/cve_rules/CVE-2012-0158.yar",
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
        index: 5096usize,
        id: "d7647fbbd236751b",
        pattern: "Q(\\x0D\\x0A|)W(\\x0D\\x0A|)N(\\x0D\\x0A|)0(\\x0D\\x0A|)a(\\x0D\\x0A|)X(\\x0D\\x0A|)Z(\\x0D\\x0A|)l(\\x0D\\x0A|)T(\\x0D\\x0A|)W",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_MIME_ActiveMime_b64.yar",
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
        index: 13783usize,
        id: "614ffb3881b73ea3",
        pattern: "sun\\.org\\.mozilla\\.javascript\\.internal\\.(Context|GeneratedClassLoader)",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/cve_rules/CVE-2013-0422.yar",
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
        index: 13068usize,
        id: "65d71798e06bca95",
        pattern: "app/(views|helpers)",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/railties/lib/rails/generators/rails/plugin/plugin_generator.rb",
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
        index: 4267usize,
        id: "85ec34c54f2c6388",
        pattern: "<(head|body)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_washtml.php",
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
        index: 5067usize,
        id: "d15ef388b8f5fcd9",
        pattern: "PRIMER_(LEFT|RIGHT)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Tools/Primer3.pm",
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
        index: 6805usize,
        id: "10f1c1b1df32ce4a",
        pattern: "\\/(\\.|%2e)%2e\\/",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/CVE-2021-41773/cve-2021-41773.rules",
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
        index: 5069usize,
        id: "2e359b9530268cdf",
        pattern: "PRIMER_(RIGHT|LEFT)_SEQUENCE",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Tools/Primer3.pm",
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
        index: 8403usize,
        id: "5752f19ffe9d3f98",
        pattern: "\\x00_Cor(Exe|Dll)Main\\x00",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_fireeye_redteam_tools.yar",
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
        index: 12983usize,
        id: "71c93e0cf89e1967",
        pattern: "_(task|action)=logout",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/include/rcmail_output_html.php",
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
        index: 13074usize,
        id: "931c8d22f945755d",
        pattern: "application\\/(pgp|pkcs7)-signature",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/actions/mail/index.php",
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
        index: 5068usize,
        id: "9a3f1ca5e4739fdb",
        pattern: "PRIMER_(LEFT|RIGHT)_SEQUENCE",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Tools/Primer3.pm",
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
        index: 3581usize,
        id: "c6d55cd12048f3e3",
        pattern: "/(docs|etc)/",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/lib/RT/Pod/HTMLBatch.pm",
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
        index: 4815usize,
        id: "35757b0e7139ed1b",
        pattern: "ENCODING=(QUOTED-PRINTABLE|B|BASE64)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_vcard.php",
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
        index: 4272usize,
        id: "3e2b79dea29637cc",
        pattern: "<(script|iframe|object)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_content_filter.php",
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
        index: 4269usize,
        id: "5f611bf93f3ced55",
        pattern: "<(html|head|body)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_washtml.php",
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
        index: 4893usize,
        id: "be7fa7d7157d1427",
        pattern: "Hsp\\_(midline|qseq|hseq)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/SearchIO/axt.pm",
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
        index: 4448usize,
        id: "de321d53b878d3df",
        pattern: "<script language=\"(vb|jscript|c#)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells_ext_vars.yar",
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
        index: 4894usize,
        id: "e9be6d03b13ecaa3",
        pattern: "Hsp\\_(qseq|hseq|midline)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/SearchIO/axt.pm",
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
        index: 13741usize,
        id: "34862ef03d7ff7cc",
        pattern: "shells: \\[(:bash|:zsh|:fish)\\]",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/lines.rb",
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
        index: 13474usize,
        id: "5d21fff7c6aa8d7f",
        pattern: "include\\(\\$_(GET|POST|REQUEST)\\[",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 4868usize,
        id: "6cc26d3913b35977",
        pattern: "HARDWARE\\\\ACPI\\\\(DSDT|FADT|RSDT)\\\\VBOX__",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/utils/suspicious_strings.yar",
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
        index: 3741usize,
        id: "9d099b4d98badd88",
        pattern: "; (Avea inTouch 2|soft stone|tmn smart a7|Movistar[ _]Link)(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 6634usize,
        id: "368eeee85d92cde1",
        pattern: "\\.(asp|aspx|jsp|php)\\?cmd=[a-z0-9%+\\-\\/\\.]{3,20} HTTP\\/1\\.[01][\"']? 200",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/expl_sap_netweaver_apr25.yar",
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
        index: 5020usize,
        id: "ae60cb1a4515007a",
        pattern: "Nintendo (Switch|DS|3DS|DSi|Wii);",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 5058usize,
        id: "153f19d270073db5",
        pattern: "POST (\\/owa\\/auth\\/Current\\/themes\\/resources\\/logon\\.css|\\/owa\\/auth\\/Current\\/themes\\/resources\\/owafont_ja\\.css|\\/owa\\/auth\\/Current\\/themes\\/resources\\/lgnbotl\\.gif|\\/owa\\/auth\\/Current\\/themes\\/resources\\/owafont_ko\\.css|\\/owa\\/auth\\/Current\\/themes\\/resources\\/SegoeUI-SemiBold\\.eot|\\/owa\\/auth\\/Current\\/themes\\/resources\\/SegoeUI-SemiLight\\.ttf|\\/owa\\/auth\\/Current\\/themes\\/resources\\/lgnbotl\\.gif)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_hafnium_log_sigs.yar",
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
        index: 4562usize,
        id: "c2b81e1ff1f8dd1b",
        pattern: "@calendar=(japanese|buddhist|chinese|persian|indian|islamic|hebrew|coptic|ethiopic)",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/I18n/DateFormatTrait.php",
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
        index: 6321usize,
        id: "009fbafc5285fb00",
        pattern: "\\$\\{jndi:(ldap|ldaps|rmi|dns|iiop|http|nis|nds|corba):\\/[\\/]?[a-z-\\.0-9]{3,120}:[0-9]{2,5}\\/[a-zA-Z\\.]{1,32}\\}",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/expl_log4j_cve_2021_44228.yar",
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
    fn setup_native_6723e083b1101559(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6723E083B1101559,
        GROUP_NAME,
        "count_pcre_a_z_0_9a_6723e083b1101559"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6723e083b1101559)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6723e083b1101559)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6723e083b1101559)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6723e083b1101559)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6723e083b1101559)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6723e083b1101559)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6723e083b1101559)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6723e083b1101559)]
    #[bench::space_run(args = (8usize), setup = setup_native_6723e083b1101559)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6723e083b1101559)]
    #[bench::alternating(args = (10usize), setup = setup_native_6723e083b1101559)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6723e083b1101559)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6723e083b1101559)]
    fn native_6723e083b1101559(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6723e083b1101559"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6723e083b1101559(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6723E083B1101559,
        GROUP_NAME,
        "count_rust_a_z_0_9a_6723e083b1101559"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6723e083b1101559)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6723e083b1101559)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6723e083b1101559)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6723e083b1101559)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6723e083b1101559)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6723e083b1101559)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6723e083b1101559)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6723e083b1101559)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6723e083b1101559)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6723e083b1101559)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6723e083b1101559)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6723e083b1101559)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6723e083b1101559)]
    fn rust_6723e083b1101559(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6723e083b1101559"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6723e083b1101559(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6723E083B1101559,
        GROUP_NAME,
        "count_rust_a_z_0_9a_6723e083b1101559"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6723e083b1101559)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6723e083b1101559)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6723e083b1101559)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6723e083b1101559)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6723e083b1101559)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6723e083b1101559)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6723e083b1101559)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6723e083b1101559)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6723e083b1101559)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6723e083b1101559)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6723e083b1101559)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6723e083b1101559)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6723e083b1101559)]
    fn reference_6723e083b1101559(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6723e083b1101559"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a8d63216c3bf0dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1A8D63216C3BF0DD,
        GROUP_NAME,
        "count_rust_spu_0_9a_f_1a8d63216c3bf0dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1a8d63216c3bf0dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a8d63216c3bf0dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a8d63216c3bf0dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a8d63216c3bf0dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a8d63216c3bf0dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a8d63216c3bf0dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a8d63216c3bf0dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a8d63216c3bf0dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a8d63216c3bf0dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a8d63216c3bf0dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a8d63216c3bf0dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a8d63216c3bf0dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a8d63216c3bf0dd)]
    fn rust_1a8d63216c3bf0dd(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a8d63216c3bf0dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a8d63216c3bf0dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A8D63216C3BF0DD,
        GROUP_NAME,
        "count_rust_spu_0_9a_f_1a8d63216c3bf0dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a8d63216c3bf0dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a8d63216c3bf0dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a8d63216c3bf0dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a8d63216c3bf0dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a8d63216c3bf0dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a8d63216c3bf0dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a8d63216c3bf0dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a8d63216c3bf0dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a8d63216c3bf0dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a8d63216c3bf0dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a8d63216c3bf0dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a8d63216c3bf0dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a8d63216c3bf0dd)]
    fn reference_1a8d63216c3bf0dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a8d63216c3bf0dd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f3054e6e57d7811e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F3054E6E57D7811E,
        GROUP_NAME,
        "count_pcre_nnever_fartz0b_x_0_f3054e6e57d7811e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f3054e6e57d7811e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f3054e6e57d7811e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f3054e6e57d7811e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f3054e6e57d7811e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f3054e6e57d7811e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f3054e6e57d7811e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f3054e6e57d7811e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f3054e6e57d7811e)]
    #[bench::space_run(args = (8usize), setup = setup_native_f3054e6e57d7811e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f3054e6e57d7811e)]
    #[bench::alternating(args = (10usize), setup = setup_native_f3054e6e57d7811e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f3054e6e57d7811e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f3054e6e57d7811e)]
    fn native_f3054e6e57d7811e(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f3054e6e57d7811e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f3054e6e57d7811e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F3054E6E57D7811E,
        GROUP_NAME,
        "count_rust_nnever_fartz0b_x_0_f3054e6e57d7811e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f3054e6e57d7811e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f3054e6e57d7811e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f3054e6e57d7811e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f3054e6e57d7811e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f3054e6e57d7811e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f3054e6e57d7811e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f3054e6e57d7811e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f3054e6e57d7811e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f3054e6e57d7811e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f3054e6e57d7811e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f3054e6e57d7811e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f3054e6e57d7811e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f3054e6e57d7811e)]
    fn rust_f3054e6e57d7811e(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f3054e6e57d7811e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f3054e6e57d7811e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F3054E6E57D7811E,
        GROUP_NAME,
        "count_rust_nnever_fartz0b_x_0_f3054e6e57d7811e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f3054e6e57d7811e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f3054e6e57d7811e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f3054e6e57d7811e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f3054e6e57d7811e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f3054e6e57d7811e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f3054e6e57d7811e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f3054e6e57d7811e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f3054e6e57d7811e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f3054e6e57d7811e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f3054e6e57d7811e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f3054e6e57d7811e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f3054e6e57d7811e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f3054e6e57d7811e)]
    fn reference_f3054e6e57d7811e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f3054e6e57d7811e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c7460354f2db4454(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C7460354F2DB4454,
        GROUP_NAME,
        "count_rust_a_za_z0_9_c7460354f2db4454"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c7460354f2db4454)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c7460354f2db4454)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c7460354f2db4454)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c7460354f2db4454)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c7460354f2db4454)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c7460354f2db4454)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c7460354f2db4454)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c7460354f2db4454)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c7460354f2db4454)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c7460354f2db4454)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c7460354f2db4454)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c7460354f2db4454)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c7460354f2db4454)]
    fn rust_c7460354f2db4454(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c7460354f2db4454"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c7460354f2db4454(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C7460354F2DB4454,
        GROUP_NAME,
        "count_rust_a_za_z0_9_c7460354f2db4454"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c7460354f2db4454)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c7460354f2db4454)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c7460354f2db4454)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c7460354f2db4454)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c7460354f2db4454)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c7460354f2db4454)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c7460354f2db4454)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c7460354f2db4454)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c7460354f2db4454)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c7460354f2db4454)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c7460354f2db4454)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c7460354f2db4454)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c7460354f2db4454)]
    fn reference_c7460354f2db4454(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c7460354f2db4454"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_136ab2e5cf64def3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_136AB2E5CF64DEF3,
        GROUP_NAME,
        "count_rust_5_b0_2006f00_b0_136ab2e5cf64def3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_136ab2e5cf64def3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_136ab2e5cf64def3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_136ab2e5cf64def3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_136ab2e5cf64def3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_136ab2e5cf64def3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_136ab2e5cf64def3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_136ab2e5cf64def3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_136ab2e5cf64def3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_136ab2e5cf64def3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_136ab2e5cf64def3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_136ab2e5cf64def3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_136ab2e5cf64def3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_136ab2e5cf64def3)]
    fn rust_136ab2e5cf64def3(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_136ab2e5cf64def3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_136ab2e5cf64def3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_136AB2E5CF64DEF3,
        GROUP_NAME,
        "count_rust_5_b0_2006f00_b0_136ab2e5cf64def3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_136ab2e5cf64def3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_136ab2e5cf64def3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_136ab2e5cf64def3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_136ab2e5cf64def3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_136ab2e5cf64def3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_136ab2e5cf64def3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_136ab2e5cf64def3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_136ab2e5cf64def3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_136ab2e5cf64def3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_136ab2e5cf64def3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_136ab2e5cf64def3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_136ab2e5cf64def3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_136ab2e5cf64def3)]
    fn reference_136ab2e5cf64def3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_136ab2e5cf64def3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d7647fbbd236751b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D7647FBBD236751B,
        GROUP_NAME,
        "count_rust_q_x0d_x0a_w_d7647fbbd236751b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d7647fbbd236751b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d7647fbbd236751b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d7647fbbd236751b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d7647fbbd236751b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d7647fbbd236751b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d7647fbbd236751b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d7647fbbd236751b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d7647fbbd236751b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d7647fbbd236751b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d7647fbbd236751b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d7647fbbd236751b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d7647fbbd236751b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d7647fbbd236751b)]
    fn rust_d7647fbbd236751b(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d7647fbbd236751b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d7647fbbd236751b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D7647FBBD236751B,
        GROUP_NAME,
        "count_rust_q_x0d_x0a_w_d7647fbbd236751b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d7647fbbd236751b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d7647fbbd236751b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d7647fbbd236751b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d7647fbbd236751b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d7647fbbd236751b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d7647fbbd236751b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d7647fbbd236751b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d7647fbbd236751b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d7647fbbd236751b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d7647fbbd236751b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d7647fbbd236751b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d7647fbbd236751b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d7647fbbd236751b)]
    fn reference_d7647fbbd236751b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d7647fbbd236751b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_614ffb3881b73ea3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_614FFB3881B73EA3,
        GROUP_NAME,
        "count_rust_sun_org_mozilla_javascript_614ffb3881b73ea3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_614ffb3881b73ea3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_614ffb3881b73ea3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_614ffb3881b73ea3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_614ffb3881b73ea3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_614ffb3881b73ea3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_614ffb3881b73ea3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_614ffb3881b73ea3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_614ffb3881b73ea3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_614ffb3881b73ea3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_614ffb3881b73ea3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_614ffb3881b73ea3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_614ffb3881b73ea3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_614ffb3881b73ea3)]
    fn rust_614ffb3881b73ea3(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_614ffb3881b73ea3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_614ffb3881b73ea3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_614FFB3881B73EA3,
        GROUP_NAME,
        "count_rust_sun_org_mozilla_javascript_614ffb3881b73ea3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_614ffb3881b73ea3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_614ffb3881b73ea3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_614ffb3881b73ea3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_614ffb3881b73ea3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_614ffb3881b73ea3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_614ffb3881b73ea3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_614ffb3881b73ea3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_614ffb3881b73ea3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_614ffb3881b73ea3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_614ffb3881b73ea3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_614ffb3881b73ea3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_614ffb3881b73ea3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_614ffb3881b73ea3)]
    fn reference_614ffb3881b73ea3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_614ffb3881b73ea3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_65d71798e06bca95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_65D71798E06BCA95,
        GROUP_NAME,
        "count_rust_app_views_helpers_65d71798e06bca95"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_65d71798e06bca95)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_65d71798e06bca95)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_65d71798e06bca95)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_65d71798e06bca95)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_65d71798e06bca95)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_65d71798e06bca95)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_65d71798e06bca95)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_65d71798e06bca95)]
    #[bench::space_run(args = (8usize), setup = setup_rust_65d71798e06bca95)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_65d71798e06bca95)]
    #[bench::alternating(args = (10usize), setup = setup_rust_65d71798e06bca95)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_65d71798e06bca95)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_65d71798e06bca95)]
    fn rust_65d71798e06bca95(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_65d71798e06bca95"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_65d71798e06bca95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_65D71798E06BCA95,
        GROUP_NAME,
        "count_rust_app_views_helpers_65d71798e06bca95"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_65d71798e06bca95)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_65d71798e06bca95)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_65d71798e06bca95)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_65d71798e06bca95)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_65d71798e06bca95)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_65d71798e06bca95)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_65d71798e06bca95)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_65d71798e06bca95)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_65d71798e06bca95)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_65d71798e06bca95)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_65d71798e06bca95)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_65d71798e06bca95)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_65d71798e06bca95)]
    fn reference_65d71798e06bca95(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_65d71798e06bca95"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_85ec34c54f2c6388(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_85EC34C54F2C6388,
        GROUP_NAME,
        "count_rust_head_body_85ec34c54f2c6388"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_85ec34c54f2c6388)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_85ec34c54f2c6388)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_85ec34c54f2c6388)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_85ec34c54f2c6388)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_85ec34c54f2c6388)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_85ec34c54f2c6388)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_85ec34c54f2c6388)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_85ec34c54f2c6388)]
    #[bench::space_run(args = (8usize), setup = setup_rust_85ec34c54f2c6388)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_85ec34c54f2c6388)]
    #[bench::alternating(args = (10usize), setup = setup_rust_85ec34c54f2c6388)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_85ec34c54f2c6388)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_85ec34c54f2c6388)]
    fn rust_85ec34c54f2c6388(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_85ec34c54f2c6388"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_85ec34c54f2c6388(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_85EC34C54F2C6388,
        GROUP_NAME,
        "count_rust_head_body_85ec34c54f2c6388"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_85ec34c54f2c6388)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_85ec34c54f2c6388)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_85ec34c54f2c6388)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_85ec34c54f2c6388)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_85ec34c54f2c6388)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_85ec34c54f2c6388)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_85ec34c54f2c6388)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_85ec34c54f2c6388)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_85ec34c54f2c6388)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_85ec34c54f2c6388)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_85ec34c54f2c6388)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_85ec34c54f2c6388)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_85ec34c54f2c6388)]
    fn reference_85ec34c54f2c6388(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_85ec34c54f2c6388"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d15ef388b8f5fcd9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D15EF388B8F5FCD9,
        GROUP_NAME,
        "count_rust_primer_left_right_d15ef388b8f5fcd9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d15ef388b8f5fcd9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d15ef388b8f5fcd9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d15ef388b8f5fcd9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d15ef388b8f5fcd9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d15ef388b8f5fcd9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d15ef388b8f5fcd9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d15ef388b8f5fcd9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d15ef388b8f5fcd9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d15ef388b8f5fcd9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d15ef388b8f5fcd9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d15ef388b8f5fcd9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d15ef388b8f5fcd9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d15ef388b8f5fcd9)]
    fn rust_d15ef388b8f5fcd9(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d15ef388b8f5fcd9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d15ef388b8f5fcd9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D15EF388B8F5FCD9,
        GROUP_NAME,
        "count_rust_primer_left_right_d15ef388b8f5fcd9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d15ef388b8f5fcd9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d15ef388b8f5fcd9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d15ef388b8f5fcd9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d15ef388b8f5fcd9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d15ef388b8f5fcd9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d15ef388b8f5fcd9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d15ef388b8f5fcd9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d15ef388b8f5fcd9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d15ef388b8f5fcd9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d15ef388b8f5fcd9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d15ef388b8f5fcd9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d15ef388b8f5fcd9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d15ef388b8f5fcd9)]
    fn reference_d15ef388b8f5fcd9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d15ef388b8f5fcd9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_10f1c1b1df32ce4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_10F1C1B1DF32CE4A, GROUP_NAME, "count_rust_2e_2e_10f1c1b1df32ce4a")]
    #[bench::empty(args = (0usize), setup = setup_rust_10f1c1b1df32ce4a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_10f1c1b1df32ce4a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_10f1c1b1df32ce4a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_10f1c1b1df32ce4a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_10f1c1b1df32ce4a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_10f1c1b1df32ce4a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_10f1c1b1df32ce4a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_10f1c1b1df32ce4a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_10f1c1b1df32ce4a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_10f1c1b1df32ce4a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_10f1c1b1df32ce4a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_10f1c1b1df32ce4a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_10f1c1b1df32ce4a)]
    fn rust_10f1c1b1df32ce4a(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_10f1c1b1df32ce4a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_10f1c1b1df32ce4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_10F1C1B1DF32CE4A,
        GROUP_NAME,
        "count_rust_2e_2e_10f1c1b1df32ce4a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_10f1c1b1df32ce4a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_10f1c1b1df32ce4a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_10f1c1b1df32ce4a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_10f1c1b1df32ce4a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_10f1c1b1df32ce4a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_10f1c1b1df32ce4a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_10f1c1b1df32ce4a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_10f1c1b1df32ce4a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_10f1c1b1df32ce4a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_10f1c1b1df32ce4a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_10f1c1b1df32ce4a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_10f1c1b1df32ce4a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_10f1c1b1df32ce4a)]
    fn reference_10f1c1b1df32ce4a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_10f1c1b1df32ce4a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2e359b9530268cdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2E359B9530268CDF,
        GROUP_NAME,
        "count_rust_primer_right_left_sequence_2e359b9530268cdf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2e359b9530268cdf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2e359b9530268cdf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2e359b9530268cdf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2e359b9530268cdf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2e359b9530268cdf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2e359b9530268cdf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2e359b9530268cdf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2e359b9530268cdf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2e359b9530268cdf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2e359b9530268cdf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2e359b9530268cdf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2e359b9530268cdf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2e359b9530268cdf)]
    fn rust_2e359b9530268cdf(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2e359b9530268cdf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2e359b9530268cdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2E359B9530268CDF,
        GROUP_NAME,
        "count_rust_primer_right_left_sequence_2e359b9530268cdf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2e359b9530268cdf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2e359b9530268cdf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2e359b9530268cdf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2e359b9530268cdf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2e359b9530268cdf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2e359b9530268cdf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2e359b9530268cdf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2e359b9530268cdf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2e359b9530268cdf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2e359b9530268cdf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2e359b9530268cdf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2e359b9530268cdf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2e359b9530268cdf)]
    fn reference_2e359b9530268cdf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2e359b9530268cdf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5752f19ffe9d3f98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5752F19FFE9D3F98,
        GROUP_NAME,
        "count_rust_x00_cor_exe_dll_5752f19ffe9d3f98"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5752f19ffe9d3f98)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5752f19ffe9d3f98)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5752f19ffe9d3f98)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5752f19ffe9d3f98)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5752f19ffe9d3f98)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5752f19ffe9d3f98)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5752f19ffe9d3f98)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5752f19ffe9d3f98)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5752f19ffe9d3f98)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5752f19ffe9d3f98)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5752f19ffe9d3f98)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5752f19ffe9d3f98)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5752f19ffe9d3f98)]
    fn rust_5752f19ffe9d3f98(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5752f19ffe9d3f98"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5752f19ffe9d3f98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5752F19FFE9D3F98,
        GROUP_NAME,
        "count_rust_x00_cor_exe_dll_5752f19ffe9d3f98"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5752f19ffe9d3f98)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5752f19ffe9d3f98)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5752f19ffe9d3f98)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5752f19ffe9d3f98)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5752f19ffe9d3f98)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5752f19ffe9d3f98)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5752f19ffe9d3f98)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5752f19ffe9d3f98)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5752f19ffe9d3f98)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5752f19ffe9d3f98)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5752f19ffe9d3f98)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5752f19ffe9d3f98)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5752f19ffe9d3f98)]
    fn reference_5752f19ffe9d3f98(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5752f19ffe9d3f98"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_71c93e0cf89e1967(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_71C93E0CF89E1967,
        GROUP_NAME,
        "count_rust_task_action_logout_71c93e0cf89e1967"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_71c93e0cf89e1967)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_71c93e0cf89e1967)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_71c93e0cf89e1967)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_71c93e0cf89e1967)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_71c93e0cf89e1967)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_71c93e0cf89e1967)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_71c93e0cf89e1967)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_71c93e0cf89e1967)]
    #[bench::space_run(args = (8usize), setup = setup_rust_71c93e0cf89e1967)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_71c93e0cf89e1967)]
    #[bench::alternating(args = (10usize), setup = setup_rust_71c93e0cf89e1967)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_71c93e0cf89e1967)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_71c93e0cf89e1967)]
    fn rust_71c93e0cf89e1967(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_71c93e0cf89e1967"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_71c93e0cf89e1967(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_71C93E0CF89E1967,
        GROUP_NAME,
        "count_rust_task_action_logout_71c93e0cf89e1967"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_71c93e0cf89e1967)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_71c93e0cf89e1967)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_71c93e0cf89e1967)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_71c93e0cf89e1967)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_71c93e0cf89e1967)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_71c93e0cf89e1967)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_71c93e0cf89e1967)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_71c93e0cf89e1967)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_71c93e0cf89e1967)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_71c93e0cf89e1967)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_71c93e0cf89e1967)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_71c93e0cf89e1967)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_71c93e0cf89e1967)]
    fn reference_71c93e0cf89e1967(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_71c93e0cf89e1967"
        );
        std::hint::black_box(result)
    }
    fn setup_native_931c8d22f945755d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_931C8D22F945755D,
        GROUP_NAME,
        "count_pcre_application_pgp_pkcs7_signat_931c8d22f945755d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_931c8d22f945755d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_931c8d22f945755d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_931c8d22f945755d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_931c8d22f945755d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_931c8d22f945755d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_931c8d22f945755d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_931c8d22f945755d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_931c8d22f945755d)]
    #[bench::space_run(args = (8usize), setup = setup_native_931c8d22f945755d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_931c8d22f945755d)]
    #[bench::alternating(args = (10usize), setup = setup_native_931c8d22f945755d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_931c8d22f945755d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_931c8d22f945755d)]
    fn native_931c8d22f945755d(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_931c8d22f945755d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_931c8d22f945755d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_931C8D22F945755D,
        GROUP_NAME,
        "count_rust_application_pgp_pkcs7_signat_931c8d22f945755d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_931c8d22f945755d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_931c8d22f945755d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_931c8d22f945755d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_931c8d22f945755d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_931c8d22f945755d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_931c8d22f945755d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_931c8d22f945755d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_931c8d22f945755d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_931c8d22f945755d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_931c8d22f945755d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_931c8d22f945755d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_931c8d22f945755d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_931c8d22f945755d)]
    fn rust_931c8d22f945755d(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_931c8d22f945755d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_931c8d22f945755d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_931C8D22F945755D,
        GROUP_NAME,
        "count_rust_application_pgp_pkcs7_signat_931c8d22f945755d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_931c8d22f945755d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_931c8d22f945755d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_931c8d22f945755d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_931c8d22f945755d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_931c8d22f945755d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_931c8d22f945755d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_931c8d22f945755d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_931c8d22f945755d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_931c8d22f945755d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_931c8d22f945755d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_931c8d22f945755d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_931c8d22f945755d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_931c8d22f945755d)]
    fn reference_931c8d22f945755d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_931c8d22f945755d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9a3f1ca5e4739fdb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9A3F1CA5E4739FDB,
        GROUP_NAME,
        "count_rust_primer_left_right_sequence_9a3f1ca5e4739fdb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9a3f1ca5e4739fdb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9a3f1ca5e4739fdb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9a3f1ca5e4739fdb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9a3f1ca5e4739fdb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9a3f1ca5e4739fdb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9a3f1ca5e4739fdb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9a3f1ca5e4739fdb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9a3f1ca5e4739fdb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9a3f1ca5e4739fdb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9a3f1ca5e4739fdb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9a3f1ca5e4739fdb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9a3f1ca5e4739fdb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9a3f1ca5e4739fdb)]
    fn rust_9a3f1ca5e4739fdb(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9a3f1ca5e4739fdb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9a3f1ca5e4739fdb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9A3F1CA5E4739FDB,
        GROUP_NAME,
        "count_rust_primer_left_right_sequence_9a3f1ca5e4739fdb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9a3f1ca5e4739fdb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9a3f1ca5e4739fdb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9a3f1ca5e4739fdb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9a3f1ca5e4739fdb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9a3f1ca5e4739fdb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9a3f1ca5e4739fdb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9a3f1ca5e4739fdb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9a3f1ca5e4739fdb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9a3f1ca5e4739fdb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9a3f1ca5e4739fdb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9a3f1ca5e4739fdb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9a3f1ca5e4739fdb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9a3f1ca5e4739fdb)]
    fn reference_9a3f1ca5e4739fdb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9a3f1ca5e4739fdb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c6d55cd12048f3e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C6D55CD12048F3E3,
        GROUP_NAME,
        "count_rust_docs_etc_c6d55cd12048f3e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c6d55cd12048f3e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c6d55cd12048f3e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c6d55cd12048f3e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c6d55cd12048f3e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c6d55cd12048f3e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c6d55cd12048f3e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c6d55cd12048f3e3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c6d55cd12048f3e3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c6d55cd12048f3e3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c6d55cd12048f3e3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c6d55cd12048f3e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c6d55cd12048f3e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c6d55cd12048f3e3)]
    fn rust_c6d55cd12048f3e3(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c6d55cd12048f3e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c6d55cd12048f3e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C6D55CD12048F3E3,
        GROUP_NAME,
        "count_rust_docs_etc_c6d55cd12048f3e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c6d55cd12048f3e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c6d55cd12048f3e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c6d55cd12048f3e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c6d55cd12048f3e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c6d55cd12048f3e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c6d55cd12048f3e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c6d55cd12048f3e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c6d55cd12048f3e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c6d55cd12048f3e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c6d55cd12048f3e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c6d55cd12048f3e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c6d55cd12048f3e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c6d55cd12048f3e3)]
    fn reference_c6d55cd12048f3e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c6d55cd12048f3e3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_35757b0e7139ed1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_35757B0E7139ED1B,
        GROUP_NAME,
        "count_pcre_encoding_quoted_printable_b_35757b0e7139ed1b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_35757b0e7139ed1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_35757b0e7139ed1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_35757b0e7139ed1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_35757b0e7139ed1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_35757b0e7139ed1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_35757b0e7139ed1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_35757b0e7139ed1b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_35757b0e7139ed1b)]
    #[bench::space_run(args = (8usize), setup = setup_native_35757b0e7139ed1b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_35757b0e7139ed1b)]
    #[bench::alternating(args = (10usize), setup = setup_native_35757b0e7139ed1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_35757b0e7139ed1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_35757b0e7139ed1b)]
    fn native_35757b0e7139ed1b(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_35757b0e7139ed1b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_35757b0e7139ed1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_35757B0E7139ED1B,
        GROUP_NAME,
        "count_rust_encoding_quoted_printable_b_35757b0e7139ed1b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_35757b0e7139ed1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_35757b0e7139ed1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_35757b0e7139ed1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_35757b0e7139ed1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_35757b0e7139ed1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_35757b0e7139ed1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_35757b0e7139ed1b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_35757b0e7139ed1b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_35757b0e7139ed1b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_35757b0e7139ed1b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_35757b0e7139ed1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_35757b0e7139ed1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_35757b0e7139ed1b)]
    fn rust_35757b0e7139ed1b(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_35757b0e7139ed1b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_35757b0e7139ed1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_35757B0E7139ED1B,
        GROUP_NAME,
        "count_rust_encoding_quoted_printable_b_35757b0e7139ed1b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_35757b0e7139ed1b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_35757b0e7139ed1b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_35757b0e7139ed1b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_35757b0e7139ed1b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_35757b0e7139ed1b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_35757b0e7139ed1b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_35757b0e7139ed1b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_35757b0e7139ed1b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_35757b0e7139ed1b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_35757b0e7139ed1b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_35757b0e7139ed1b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_35757b0e7139ed1b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_35757b0e7139ed1b)]
    fn reference_35757b0e7139ed1b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_35757b0e7139ed1b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3e2b79dea29637cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3E2B79DEA29637CC,
        GROUP_NAME,
        "count_rust_script_iframe_object_3e2b79dea29637cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3e2b79dea29637cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3e2b79dea29637cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3e2b79dea29637cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3e2b79dea29637cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3e2b79dea29637cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3e2b79dea29637cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3e2b79dea29637cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3e2b79dea29637cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3e2b79dea29637cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3e2b79dea29637cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3e2b79dea29637cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3e2b79dea29637cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3e2b79dea29637cc)]
    fn rust_3e2b79dea29637cc(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3e2b79dea29637cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3e2b79dea29637cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3E2B79DEA29637CC,
        GROUP_NAME,
        "count_rust_script_iframe_object_3e2b79dea29637cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3e2b79dea29637cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3e2b79dea29637cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3e2b79dea29637cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3e2b79dea29637cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3e2b79dea29637cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3e2b79dea29637cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3e2b79dea29637cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3e2b79dea29637cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3e2b79dea29637cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3e2b79dea29637cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3e2b79dea29637cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3e2b79dea29637cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3e2b79dea29637cc)]
    fn reference_3e2b79dea29637cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3e2b79dea29637cc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5f611bf93f3ced55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5F611BF93F3CED55,
        GROUP_NAME,
        "count_pcre_html_head_body_5f611bf93f3ced55"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5f611bf93f3ced55)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5f611bf93f3ced55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5f611bf93f3ced55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5f611bf93f3ced55)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5f611bf93f3ced55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5f611bf93f3ced55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5f611bf93f3ced55)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5f611bf93f3ced55)]
    #[bench::space_run(args = (8usize), setup = setup_native_5f611bf93f3ced55)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5f611bf93f3ced55)]
    #[bench::alternating(args = (10usize), setup = setup_native_5f611bf93f3ced55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5f611bf93f3ced55)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5f611bf93f3ced55)]
    fn native_5f611bf93f3ced55(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5f611bf93f3ced55"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5f611bf93f3ced55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5F611BF93F3CED55,
        GROUP_NAME,
        "count_rust_html_head_body_5f611bf93f3ced55"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5f611bf93f3ced55)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5f611bf93f3ced55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5f611bf93f3ced55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5f611bf93f3ced55)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5f611bf93f3ced55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5f611bf93f3ced55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5f611bf93f3ced55)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5f611bf93f3ced55)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5f611bf93f3ced55)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5f611bf93f3ced55)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5f611bf93f3ced55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5f611bf93f3ced55)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5f611bf93f3ced55)]
    fn rust_5f611bf93f3ced55(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5f611bf93f3ced55"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f611bf93f3ced55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F611BF93F3CED55,
        GROUP_NAME,
        "count_rust_html_head_body_5f611bf93f3ced55"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f611bf93f3ced55)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f611bf93f3ced55)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f611bf93f3ced55)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f611bf93f3ced55)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f611bf93f3ced55)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f611bf93f3ced55)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f611bf93f3ced55)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f611bf93f3ced55)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f611bf93f3ced55)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f611bf93f3ced55)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f611bf93f3ced55)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f611bf93f3ced55)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f611bf93f3ced55)]
    fn reference_5f611bf93f3ced55(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f611bf93f3ced55"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be7fa7d7157d1427(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BE7FA7D7157D1427,
        GROUP_NAME,
        "count_rust_hsp_midline_qseq_hseq_be7fa7d7157d1427"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_be7fa7d7157d1427)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be7fa7d7157d1427)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be7fa7d7157d1427)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be7fa7d7157d1427)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be7fa7d7157d1427)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be7fa7d7157d1427)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be7fa7d7157d1427)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be7fa7d7157d1427)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be7fa7d7157d1427)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be7fa7d7157d1427)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be7fa7d7157d1427)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be7fa7d7157d1427)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be7fa7d7157d1427)]
    fn rust_be7fa7d7157d1427(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be7fa7d7157d1427"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be7fa7d7157d1427(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE7FA7D7157D1427,
        GROUP_NAME,
        "count_rust_hsp_midline_qseq_hseq_be7fa7d7157d1427"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be7fa7d7157d1427)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be7fa7d7157d1427)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be7fa7d7157d1427)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be7fa7d7157d1427)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be7fa7d7157d1427)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be7fa7d7157d1427)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be7fa7d7157d1427)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be7fa7d7157d1427)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be7fa7d7157d1427)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be7fa7d7157d1427)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be7fa7d7157d1427)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be7fa7d7157d1427)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be7fa7d7157d1427)]
    fn reference_be7fa7d7157d1427(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be7fa7d7157d1427"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_de321d53b878d3df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DE321D53B878D3DF,
        GROUP_NAME,
        "count_rust_script_language_vb_jscript_de321d53b878d3df"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_de321d53b878d3df)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_de321d53b878d3df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_de321d53b878d3df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_de321d53b878d3df)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_de321d53b878d3df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_de321d53b878d3df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_de321d53b878d3df)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_de321d53b878d3df)]
    #[bench::space_run(args = (8usize), setup = setup_rust_de321d53b878d3df)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_de321d53b878d3df)]
    #[bench::alternating(args = (10usize), setup = setup_rust_de321d53b878d3df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_de321d53b878d3df)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_de321d53b878d3df)]
    fn rust_de321d53b878d3df(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_de321d53b878d3df"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_de321d53b878d3df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DE321D53B878D3DF,
        GROUP_NAME,
        "count_rust_script_language_vb_jscript_de321d53b878d3df"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_de321d53b878d3df)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_de321d53b878d3df)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_de321d53b878d3df)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_de321d53b878d3df)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_de321d53b878d3df)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_de321d53b878d3df)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_de321d53b878d3df)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_de321d53b878d3df)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_de321d53b878d3df)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_de321d53b878d3df)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_de321d53b878d3df)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_de321d53b878d3df)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_de321d53b878d3df)]
    fn reference_de321d53b878d3df(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_de321d53b878d3df"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9be6d03b13ecaa3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E9BE6D03B13ECAA3,
        GROUP_NAME,
        "count_rust_hsp_qseq_hseq_midline_e9be6d03b13ecaa3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e9be6d03b13ecaa3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9be6d03b13ecaa3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9be6d03b13ecaa3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9be6d03b13ecaa3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9be6d03b13ecaa3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9be6d03b13ecaa3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9be6d03b13ecaa3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9be6d03b13ecaa3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9be6d03b13ecaa3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9be6d03b13ecaa3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9be6d03b13ecaa3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9be6d03b13ecaa3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9be6d03b13ecaa3)]
    fn rust_e9be6d03b13ecaa3(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9be6d03b13ecaa3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9be6d03b13ecaa3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9BE6D03B13ECAA3,
        GROUP_NAME,
        "count_rust_hsp_qseq_hseq_midline_e9be6d03b13ecaa3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9be6d03b13ecaa3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9be6d03b13ecaa3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9be6d03b13ecaa3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9be6d03b13ecaa3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9be6d03b13ecaa3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9be6d03b13ecaa3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9be6d03b13ecaa3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9be6d03b13ecaa3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9be6d03b13ecaa3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9be6d03b13ecaa3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9be6d03b13ecaa3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9be6d03b13ecaa3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9be6d03b13ecaa3)]
    fn reference_e9be6d03b13ecaa3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9be6d03b13ecaa3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_34862ef03d7ff7cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_34862EF03D7FF7CC,
        GROUP_NAME,
        "count_pcre_shells_bash_zsh_fish_34862ef03d7ff7cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_34862ef03d7ff7cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_34862ef03d7ff7cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_34862ef03d7ff7cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_34862ef03d7ff7cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_34862ef03d7ff7cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_34862ef03d7ff7cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_34862ef03d7ff7cc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_34862ef03d7ff7cc)]
    #[bench::space_run(args = (8usize), setup = setup_native_34862ef03d7ff7cc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_34862ef03d7ff7cc)]
    #[bench::alternating(args = (10usize), setup = setup_native_34862ef03d7ff7cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_34862ef03d7ff7cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_34862ef03d7ff7cc)]
    fn native_34862ef03d7ff7cc(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_34862ef03d7ff7cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_34862ef03d7ff7cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_34862EF03D7FF7CC,
        GROUP_NAME,
        "count_rust_shells_bash_zsh_fish_34862ef03d7ff7cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_34862ef03d7ff7cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_34862ef03d7ff7cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_34862ef03d7ff7cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_34862ef03d7ff7cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_34862ef03d7ff7cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_34862ef03d7ff7cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_34862ef03d7ff7cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_34862ef03d7ff7cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_34862ef03d7ff7cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_34862ef03d7ff7cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_34862ef03d7ff7cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_34862ef03d7ff7cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_34862ef03d7ff7cc)]
    fn rust_34862ef03d7ff7cc(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_34862ef03d7ff7cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34862ef03d7ff7cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34862EF03D7FF7CC,
        GROUP_NAME,
        "count_rust_shells_bash_zsh_fish_34862ef03d7ff7cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34862ef03d7ff7cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34862ef03d7ff7cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34862ef03d7ff7cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34862ef03d7ff7cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34862ef03d7ff7cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34862ef03d7ff7cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34862ef03d7ff7cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34862ef03d7ff7cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34862ef03d7ff7cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34862ef03d7ff7cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34862ef03d7ff7cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34862ef03d7ff7cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34862ef03d7ff7cc)]
    fn reference_34862ef03d7ff7cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34862ef03d7ff7cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5d21fff7c6aa8d7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5D21FFF7C6AA8D7F,
        GROUP_NAME,
        "count_rust_include_get_post_request_5d21fff7c6aa8d7f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5d21fff7c6aa8d7f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5d21fff7c6aa8d7f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5d21fff7c6aa8d7f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5d21fff7c6aa8d7f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5d21fff7c6aa8d7f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5d21fff7c6aa8d7f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5d21fff7c6aa8d7f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5d21fff7c6aa8d7f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5d21fff7c6aa8d7f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5d21fff7c6aa8d7f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5d21fff7c6aa8d7f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5d21fff7c6aa8d7f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5d21fff7c6aa8d7f)]
    fn rust_5d21fff7c6aa8d7f(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5d21fff7c6aa8d7f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5d21fff7c6aa8d7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5D21FFF7C6AA8D7F,
        GROUP_NAME,
        "count_rust_include_get_post_request_5d21fff7c6aa8d7f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5d21fff7c6aa8d7f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5d21fff7c6aa8d7f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5d21fff7c6aa8d7f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5d21fff7c6aa8d7f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5d21fff7c6aa8d7f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5d21fff7c6aa8d7f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5d21fff7c6aa8d7f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5d21fff7c6aa8d7f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5d21fff7c6aa8d7f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5d21fff7c6aa8d7f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5d21fff7c6aa8d7f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5d21fff7c6aa8d7f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5d21fff7c6aa8d7f)]
    fn reference_5d21fff7c6aa8d7f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5d21fff7c6aa8d7f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6cc26d3913b35977(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6CC26D3913B35977,
        GROUP_NAME,
        "count_rust_hardware_acpi_dsdt_fadt_6cc26d3913b35977"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6cc26d3913b35977)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6cc26d3913b35977)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6cc26d3913b35977)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6cc26d3913b35977)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6cc26d3913b35977)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6cc26d3913b35977)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6cc26d3913b35977)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6cc26d3913b35977)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6cc26d3913b35977)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6cc26d3913b35977)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6cc26d3913b35977)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6cc26d3913b35977)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6cc26d3913b35977)]
    fn rust_6cc26d3913b35977(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6cc26d3913b35977"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6cc26d3913b35977(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6CC26D3913B35977,
        GROUP_NAME,
        "count_rust_hardware_acpi_dsdt_fadt_6cc26d3913b35977"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6cc26d3913b35977)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6cc26d3913b35977)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6cc26d3913b35977)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6cc26d3913b35977)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6cc26d3913b35977)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6cc26d3913b35977)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6cc26d3913b35977)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6cc26d3913b35977)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6cc26d3913b35977)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6cc26d3913b35977)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6cc26d3913b35977)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6cc26d3913b35977)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6cc26d3913b35977)]
    fn reference_6cc26d3913b35977(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6cc26d3913b35977"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9d099b4d98badd88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9D099B4D98BADD88,
        GROUP_NAME,
        "count_rust_avea_intouch_2_soft_9d099b4d98badd88"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9d099b4d98badd88)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d099b4d98badd88)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d099b4d98badd88)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d099b4d98badd88)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d099b4d98badd88)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d099b4d98badd88)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d099b4d98badd88)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d099b4d98badd88)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d099b4d98badd88)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d099b4d98badd88)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d099b4d98badd88)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d099b4d98badd88)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d099b4d98badd88)]
    fn rust_9d099b4d98badd88(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d099b4d98badd88"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d099b4d98badd88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D099B4D98BADD88,
        GROUP_NAME,
        "count_rust_avea_intouch_2_soft_9d099b4d98badd88"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d099b4d98badd88)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d099b4d98badd88)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d099b4d98badd88)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d099b4d98badd88)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d099b4d98badd88)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d099b4d98badd88)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d099b4d98badd88)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d099b4d98badd88)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d099b4d98badd88)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d099b4d98badd88)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d099b4d98badd88)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d099b4d98badd88)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d099b4d98badd88)]
    fn reference_9d099b4d98badd88(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d099b4d98badd88"
        );
        std::hint::black_box(result)
    }
    fn setup_native_368eeee85d92cde1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_368EEEE85D92CDE1,
        GROUP_NAME,
        "count_pcre_asp_aspx_jsp_php_368eeee85d92cde1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_368eeee85d92cde1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_368eeee85d92cde1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_368eeee85d92cde1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_368eeee85d92cde1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_368eeee85d92cde1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_368eeee85d92cde1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_368eeee85d92cde1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_368eeee85d92cde1)]
    #[bench::space_run(args = (8usize), setup = setup_native_368eeee85d92cde1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_368eeee85d92cde1)]
    #[bench::alternating(args = (10usize), setup = setup_native_368eeee85d92cde1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_368eeee85d92cde1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_368eeee85d92cde1)]
    fn native_368eeee85d92cde1(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_368eeee85d92cde1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_368eeee85d92cde1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_368EEEE85D92CDE1,
        GROUP_NAME,
        "count_rust_asp_aspx_jsp_php_368eeee85d92cde1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_368eeee85d92cde1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_368eeee85d92cde1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_368eeee85d92cde1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_368eeee85d92cde1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_368eeee85d92cde1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_368eeee85d92cde1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_368eeee85d92cde1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_368eeee85d92cde1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_368eeee85d92cde1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_368eeee85d92cde1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_368eeee85d92cde1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_368eeee85d92cde1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_368eeee85d92cde1)]
    fn rust_368eeee85d92cde1(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_368eeee85d92cde1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_368eeee85d92cde1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_368EEEE85D92CDE1,
        GROUP_NAME,
        "count_rust_asp_aspx_jsp_php_368eeee85d92cde1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_368eeee85d92cde1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_368eeee85d92cde1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_368eeee85d92cde1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_368eeee85d92cde1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_368eeee85d92cde1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_368eeee85d92cde1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_368eeee85d92cde1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_368eeee85d92cde1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_368eeee85d92cde1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_368eeee85d92cde1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_368eeee85d92cde1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_368eeee85d92cde1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_368eeee85d92cde1)]
    fn reference_368eeee85d92cde1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_368eeee85d92cde1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ae60cb1a4515007a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AE60CB1A4515007A,
        GROUP_NAME,
        "count_pcre_nintendo_switch_ds_3ds_ae60cb1a4515007a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ae60cb1a4515007a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ae60cb1a4515007a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ae60cb1a4515007a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ae60cb1a4515007a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ae60cb1a4515007a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ae60cb1a4515007a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ae60cb1a4515007a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ae60cb1a4515007a)]
    #[bench::space_run(args = (8usize), setup = setup_native_ae60cb1a4515007a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ae60cb1a4515007a)]
    #[bench::alternating(args = (10usize), setup = setup_native_ae60cb1a4515007a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ae60cb1a4515007a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ae60cb1a4515007a)]
    fn native_ae60cb1a4515007a(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ae60cb1a4515007a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae60cb1a4515007a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AE60CB1A4515007A,
        GROUP_NAME,
        "count_rust_nintendo_switch_ds_3ds_ae60cb1a4515007a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ae60cb1a4515007a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae60cb1a4515007a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae60cb1a4515007a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae60cb1a4515007a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae60cb1a4515007a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae60cb1a4515007a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae60cb1a4515007a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae60cb1a4515007a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae60cb1a4515007a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae60cb1a4515007a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae60cb1a4515007a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae60cb1a4515007a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae60cb1a4515007a)]
    fn rust_ae60cb1a4515007a(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae60cb1a4515007a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae60cb1a4515007a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE60CB1A4515007A,
        GROUP_NAME,
        "count_rust_nintendo_switch_ds_3ds_ae60cb1a4515007a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae60cb1a4515007a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae60cb1a4515007a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae60cb1a4515007a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae60cb1a4515007a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae60cb1a4515007a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae60cb1a4515007a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae60cb1a4515007a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae60cb1a4515007a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae60cb1a4515007a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae60cb1a4515007a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae60cb1a4515007a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae60cb1a4515007a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae60cb1a4515007a)]
    fn reference_ae60cb1a4515007a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae60cb1a4515007a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_153f19d270073db5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_153F19D270073DB5,
        GROUP_NAME,
        "count_pcre_post_owa_auth_current_153f19d270073db5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_153f19d270073db5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_153f19d270073db5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_153f19d270073db5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_153f19d270073db5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_153f19d270073db5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_153f19d270073db5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_153f19d270073db5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_153f19d270073db5)]
    #[bench::space_run(args = (8usize), setup = setup_native_153f19d270073db5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_153f19d270073db5)]
    #[bench::alternating(args = (10usize), setup = setup_native_153f19d270073db5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_153f19d270073db5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_153f19d270073db5)]
    fn native_153f19d270073db5(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_153f19d270073db5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_153f19d270073db5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_153F19D270073DB5,
        GROUP_NAME,
        "count_rust_post_owa_auth_current_153f19d270073db5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_153f19d270073db5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_153f19d270073db5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_153f19d270073db5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_153f19d270073db5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_153f19d270073db5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_153f19d270073db5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_153f19d270073db5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_153f19d270073db5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_153f19d270073db5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_153f19d270073db5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_153f19d270073db5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_153f19d270073db5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_153f19d270073db5)]
    fn rust_153f19d270073db5(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_153f19d270073db5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_153f19d270073db5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_153F19D270073DB5,
        GROUP_NAME,
        "count_rust_post_owa_auth_current_153f19d270073db5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_153f19d270073db5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_153f19d270073db5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_153f19d270073db5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_153f19d270073db5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_153f19d270073db5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_153f19d270073db5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_153f19d270073db5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_153f19d270073db5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_153f19d270073db5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_153f19d270073db5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_153f19d270073db5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_153f19d270073db5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_153f19d270073db5)]
    fn reference_153f19d270073db5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_153f19d270073db5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c2b81e1ff1f8dd1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C2B81E1FF1F8DD1B,
        GROUP_NAME,
        "count_pcre_calendar_japanese_buddhist_c_c2b81e1ff1f8dd1b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c2b81e1ff1f8dd1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c2b81e1ff1f8dd1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c2b81e1ff1f8dd1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c2b81e1ff1f8dd1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c2b81e1ff1f8dd1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c2b81e1ff1f8dd1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c2b81e1ff1f8dd1b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c2b81e1ff1f8dd1b)]
    #[bench::space_run(args = (8usize), setup = setup_native_c2b81e1ff1f8dd1b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c2b81e1ff1f8dd1b)]
    #[bench::alternating(args = (10usize), setup = setup_native_c2b81e1ff1f8dd1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c2b81e1ff1f8dd1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c2b81e1ff1f8dd1b)]
    fn native_c2b81e1ff1f8dd1b(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c2b81e1ff1f8dd1b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c2b81e1ff1f8dd1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C2B81E1FF1F8DD1B,
        GROUP_NAME,
        "count_rust_calendar_japanese_buddhist_c_c2b81e1ff1f8dd1b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c2b81e1ff1f8dd1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c2b81e1ff1f8dd1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c2b81e1ff1f8dd1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c2b81e1ff1f8dd1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c2b81e1ff1f8dd1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c2b81e1ff1f8dd1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c2b81e1ff1f8dd1b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c2b81e1ff1f8dd1b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c2b81e1ff1f8dd1b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c2b81e1ff1f8dd1b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c2b81e1ff1f8dd1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c2b81e1ff1f8dd1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c2b81e1ff1f8dd1b)]
    fn rust_c2b81e1ff1f8dd1b(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c2b81e1ff1f8dd1b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c2b81e1ff1f8dd1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C2B81E1FF1F8DD1B,
        GROUP_NAME,
        "count_rust_calendar_japanese_buddhist_c_c2b81e1ff1f8dd1b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c2b81e1ff1f8dd1b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c2b81e1ff1f8dd1b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c2b81e1ff1f8dd1b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c2b81e1ff1f8dd1b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c2b81e1ff1f8dd1b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c2b81e1ff1f8dd1b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c2b81e1ff1f8dd1b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c2b81e1ff1f8dd1b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c2b81e1ff1f8dd1b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c2b81e1ff1f8dd1b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c2b81e1ff1f8dd1b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c2b81e1ff1f8dd1b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c2b81e1ff1f8dd1b)]
    fn reference_c2b81e1ff1f8dd1b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c2b81e1ff1f8dd1b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_009fbafc5285fb00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_009FBAFC5285FB00,
        GROUP_NAME,
        "count_pcre_jndi_ldap_ldaps_rmi_009fbafc5285fb00"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_009fbafc5285fb00)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_009fbafc5285fb00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_009fbafc5285fb00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_009fbafc5285fb00)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_009fbafc5285fb00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_009fbafc5285fb00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_009fbafc5285fb00)]
    #[bench::zero_run(args = (7usize), setup = setup_native_009fbafc5285fb00)]
    #[bench::space_run(args = (8usize), setup = setup_native_009fbafc5285fb00)]
    #[bench::newline_run(args = (9usize), setup = setup_native_009fbafc5285fb00)]
    #[bench::alternating(args = (10usize), setup = setup_native_009fbafc5285fb00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_009fbafc5285fb00)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_009fbafc5285fb00)]
    fn native_009fbafc5285fb00(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_009fbafc5285fb00"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_009fbafc5285fb00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_009FBAFC5285FB00,
        GROUP_NAME,
        "count_rust_jndi_ldap_ldaps_rmi_009fbafc5285fb00"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_009fbafc5285fb00)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_009fbafc5285fb00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_009fbafc5285fb00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_009fbafc5285fb00)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_009fbafc5285fb00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_009fbafc5285fb00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_009fbafc5285fb00)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_009fbafc5285fb00)]
    #[bench::space_run(args = (8usize), setup = setup_rust_009fbafc5285fb00)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_009fbafc5285fb00)]
    #[bench::alternating(args = (10usize), setup = setup_rust_009fbafc5285fb00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_009fbafc5285fb00)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_009fbafc5285fb00)]
    fn rust_009fbafc5285fb00(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_009fbafc5285fb00"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_009fbafc5285fb00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_009FBAFC5285FB00,
        GROUP_NAME,
        "count_rust_jndi_ldap_ldaps_rmi_009fbafc5285fb00"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_009fbafc5285fb00)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_009fbafc5285fb00)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_009fbafc5285fb00)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_009fbafc5285fb00)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_009fbafc5285fb00)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_009fbafc5285fb00)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_009fbafc5285fb00)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_009fbafc5285fb00)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_009fbafc5285fb00)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_009fbafc5285fb00)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_009fbafc5285fb00)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_009fbafc5285fb00)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_009fbafc5285fb00)]
    fn reference_009fbafc5285fb00(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_009fbafc5285fb00"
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
                criterion::BenchmarkId::new(NATIVE_6723E083B1101559.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6723e083b1101559(regime);
                    bencher.iter(|| native_6723e083b1101559(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6723E083B1101559.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6723e083b1101559(regime);
                    bencher.iter(|| rust_6723e083b1101559(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6723E083B1101559.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6723e083b1101559(regime);
                    bencher.iter(|| reference_6723e083b1101559(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A8D63216C3BF0DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a8d63216c3bf0dd(regime);
                    bencher.iter(|| rust_1a8d63216c3bf0dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A8D63216C3BF0DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a8d63216c3bf0dd(regime);
                    bencher.iter(|| reference_1a8d63216c3bf0dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F3054E6E57D7811E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f3054e6e57d7811e(regime);
                    bencher.iter(|| native_f3054e6e57d7811e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F3054E6E57D7811E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f3054e6e57d7811e(regime);
                    bencher.iter(|| rust_f3054e6e57d7811e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F3054E6E57D7811E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f3054e6e57d7811e(regime);
                    bencher.iter(|| reference_f3054e6e57d7811e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C7460354F2DB4454.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c7460354f2db4454(regime);
                    bencher.iter(|| rust_c7460354f2db4454(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C7460354F2DB4454.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c7460354f2db4454(regime);
                    bencher.iter(|| reference_c7460354f2db4454(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_136AB2E5CF64DEF3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_136ab2e5cf64def3(regime);
                    bencher.iter(|| rust_136ab2e5cf64def3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_136AB2E5CF64DEF3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_136ab2e5cf64def3(regime);
                    bencher.iter(|| reference_136ab2e5cf64def3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D7647FBBD236751B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d7647fbbd236751b(regime);
                    bencher.iter(|| rust_d7647fbbd236751b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D7647FBBD236751B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d7647fbbd236751b(regime);
                    bencher.iter(|| reference_d7647fbbd236751b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_614FFB3881B73EA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_614ffb3881b73ea3(regime);
                    bencher.iter(|| rust_614ffb3881b73ea3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_614FFB3881B73EA3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_614ffb3881b73ea3(regime);
                    bencher.iter(|| reference_614ffb3881b73ea3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_65D71798E06BCA95.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_65d71798e06bca95(regime);
                    bencher.iter(|| rust_65d71798e06bca95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_65D71798E06BCA95.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_65d71798e06bca95(regime);
                    bencher.iter(|| reference_65d71798e06bca95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_85EC34C54F2C6388.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_85ec34c54f2c6388(regime);
                    bencher.iter(|| rust_85ec34c54f2c6388(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_85EC34C54F2C6388.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_85ec34c54f2c6388(regime);
                    bencher.iter(|| reference_85ec34c54f2c6388(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D15EF388B8F5FCD9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d15ef388b8f5fcd9(regime);
                    bencher.iter(|| rust_d15ef388b8f5fcd9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D15EF388B8F5FCD9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d15ef388b8f5fcd9(regime);
                    bencher.iter(|| reference_d15ef388b8f5fcd9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_10F1C1B1DF32CE4A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_10f1c1b1df32ce4a(regime);
                    bencher.iter(|| rust_10f1c1b1df32ce4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_10F1C1B1DF32CE4A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_10f1c1b1df32ce4a(regime);
                    bencher.iter(|| reference_10f1c1b1df32ce4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2E359B9530268CDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2e359b9530268cdf(regime);
                    bencher.iter(|| rust_2e359b9530268cdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2E359B9530268CDF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2e359b9530268cdf(regime);
                    bencher.iter(|| reference_2e359b9530268cdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5752F19FFE9D3F98.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5752f19ffe9d3f98(regime);
                    bencher.iter(|| rust_5752f19ffe9d3f98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5752F19FFE9D3F98.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5752f19ffe9d3f98(regime);
                    bencher.iter(|| reference_5752f19ffe9d3f98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_71C93E0CF89E1967.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_71c93e0cf89e1967(regime);
                    bencher.iter(|| rust_71c93e0cf89e1967(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_71C93E0CF89E1967.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_71c93e0cf89e1967(regime);
                    bencher.iter(|| reference_71c93e0cf89e1967(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_931C8D22F945755D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_931c8d22f945755d(regime);
                    bencher.iter(|| native_931c8d22f945755d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_931C8D22F945755D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_931c8d22f945755d(regime);
                    bencher.iter(|| rust_931c8d22f945755d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_931C8D22F945755D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_931c8d22f945755d(regime);
                    bencher.iter(|| reference_931c8d22f945755d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9A3F1CA5E4739FDB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9a3f1ca5e4739fdb(regime);
                    bencher.iter(|| rust_9a3f1ca5e4739fdb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9A3F1CA5E4739FDB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9a3f1ca5e4739fdb(regime);
                    bencher.iter(|| reference_9a3f1ca5e4739fdb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C6D55CD12048F3E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c6d55cd12048f3e3(regime);
                    bencher.iter(|| rust_c6d55cd12048f3e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C6D55CD12048F3E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c6d55cd12048f3e3(regime);
                    bencher.iter(|| reference_c6d55cd12048f3e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_35757B0E7139ED1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_35757b0e7139ed1b(regime);
                    bencher.iter(|| native_35757b0e7139ed1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_35757B0E7139ED1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_35757b0e7139ed1b(regime);
                    bencher.iter(|| rust_35757b0e7139ed1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_35757B0E7139ED1B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_35757b0e7139ed1b(regime);
                    bencher.iter(|| reference_35757b0e7139ed1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3E2B79DEA29637CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3e2b79dea29637cc(regime);
                    bencher.iter(|| rust_3e2b79dea29637cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3E2B79DEA29637CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3e2b79dea29637cc(regime);
                    bencher.iter(|| reference_3e2b79dea29637cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5F611BF93F3CED55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5f611bf93f3ced55(regime);
                    bencher.iter(|| native_5f611bf93f3ced55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5F611BF93F3CED55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5f611bf93f3ced55(regime);
                    bencher.iter(|| rust_5f611bf93f3ced55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F611BF93F3CED55.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f611bf93f3ced55(regime);
                    bencher.iter(|| reference_5f611bf93f3ced55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE7FA7D7157D1427.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be7fa7d7157d1427(regime);
                    bencher.iter(|| rust_be7fa7d7157d1427(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE7FA7D7157D1427.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be7fa7d7157d1427(regime);
                    bencher.iter(|| reference_be7fa7d7157d1427(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DE321D53B878D3DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_de321d53b878d3df(regime);
                    bencher.iter(|| rust_de321d53b878d3df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DE321D53B878D3DF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_de321d53b878d3df(regime);
                    bencher.iter(|| reference_de321d53b878d3df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9BE6D03B13ECAA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9be6d03b13ecaa3(regime);
                    bencher.iter(|| rust_e9be6d03b13ecaa3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9BE6D03B13ECAA3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9be6d03b13ecaa3(regime);
                    bencher.iter(|| reference_e9be6d03b13ecaa3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_34862EF03D7FF7CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_34862ef03d7ff7cc(regime);
                    bencher.iter(|| native_34862ef03d7ff7cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_34862EF03D7FF7CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_34862ef03d7ff7cc(regime);
                    bencher.iter(|| rust_34862ef03d7ff7cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34862EF03D7FF7CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34862ef03d7ff7cc(regime);
                    bencher.iter(|| reference_34862ef03d7ff7cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5D21FFF7C6AA8D7F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5d21fff7c6aa8d7f(regime);
                    bencher.iter(|| rust_5d21fff7c6aa8d7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5D21FFF7C6AA8D7F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5d21fff7c6aa8d7f(regime);
                    bencher.iter(|| reference_5d21fff7c6aa8d7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6CC26D3913B35977.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6cc26d3913b35977(regime);
                    bencher.iter(|| rust_6cc26d3913b35977(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6CC26D3913B35977.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6cc26d3913b35977(regime);
                    bencher.iter(|| reference_6cc26d3913b35977(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9D099B4D98BADD88.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d099b4d98badd88(regime);
                    bencher.iter(|| rust_9d099b4d98badd88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D099B4D98BADD88.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d099b4d98badd88(regime);
                    bencher.iter(|| reference_9d099b4d98badd88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_368EEEE85D92CDE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_368eeee85d92cde1(regime);
                    bencher.iter(|| native_368eeee85d92cde1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_368EEEE85D92CDE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_368eeee85d92cde1(regime);
                    bencher.iter(|| rust_368eeee85d92cde1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_368EEEE85D92CDE1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_368eeee85d92cde1(regime);
                    bencher.iter(|| reference_368eeee85d92cde1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AE60CB1A4515007A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ae60cb1a4515007a(regime);
                    bencher.iter(|| native_ae60cb1a4515007a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE60CB1A4515007A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae60cb1a4515007a(regime);
                    bencher.iter(|| rust_ae60cb1a4515007a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE60CB1A4515007A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae60cb1a4515007a(regime);
                    bencher.iter(|| reference_ae60cb1a4515007a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_153F19D270073DB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_153f19d270073db5(regime);
                    bencher.iter(|| native_153f19d270073db5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_153F19D270073DB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_153f19d270073db5(regime);
                    bencher.iter(|| rust_153f19d270073db5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_153F19D270073DB5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_153f19d270073db5(regime);
                    bencher.iter(|| reference_153f19d270073db5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C2B81E1FF1F8DD1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c2b81e1ff1f8dd1b(regime);
                    bencher.iter(|| native_c2b81e1ff1f8dd1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C2B81E1FF1F8DD1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c2b81e1ff1f8dd1b(regime);
                    bencher.iter(|| rust_c2b81e1ff1f8dd1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C2B81E1FF1F8DD1B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c2b81e1ff1f8dd1b(regime);
                    bencher.iter(|| reference_c2b81e1ff1f8dd1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_009FBAFC5285FB00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_009fbafc5285fb00(regime);
                    bencher.iter(|| native_009fbafc5285fb00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_009FBAFC5285FB00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_009fbafc5285fb00(regime);
                    bencher.iter(|| rust_009fbafc5285fb00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_009FBAFC5285FB00.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_009fbafc5285fb00(regime);
                    bencher.iter(|| reference_009fbafc5285fb00(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_6723E083B1101559 , RUST_6723E083B1101559 , REFERENCE_6723E083B1101559 , RUST_1A8D63216C3BF0DD , REFERENCE_1A8D63216C3BF0DD , NATIVE_F3054E6E57D7811E , RUST_F3054E6E57D7811E , REFERENCE_F3054E6E57D7811E , RUST_C7460354F2DB4454 , REFERENCE_C7460354F2DB4454 , RUST_136AB2E5CF64DEF3 , REFERENCE_136AB2E5CF64DEF3 , RUST_D7647FBBD236751B , REFERENCE_D7647FBBD236751B , RUST_614FFB3881B73EA3 , REFERENCE_614FFB3881B73EA3 , RUST_65D71798E06BCA95 , REFERENCE_65D71798E06BCA95 , RUST_85EC34C54F2C6388 , REFERENCE_85EC34C54F2C6388 , RUST_D15EF388B8F5FCD9 , REFERENCE_D15EF388B8F5FCD9 , RUST_10F1C1B1DF32CE4A , REFERENCE_10F1C1B1DF32CE4A , RUST_2E359B9530268CDF , REFERENCE_2E359B9530268CDF , RUST_5752F19FFE9D3F98 , REFERENCE_5752F19FFE9D3F98 , RUST_71C93E0CF89E1967 , REFERENCE_71C93E0CF89E1967 , NATIVE_931C8D22F945755D , RUST_931C8D22F945755D , REFERENCE_931C8D22F945755D , RUST_9A3F1CA5E4739FDB , REFERENCE_9A3F1CA5E4739FDB , RUST_C6D55CD12048F3E3 , REFERENCE_C6D55CD12048F3E3 , NATIVE_35757B0E7139ED1B , RUST_35757B0E7139ED1B , REFERENCE_35757B0E7139ED1B , RUST_3E2B79DEA29637CC , REFERENCE_3E2B79DEA29637CC , NATIVE_5F611BF93F3CED55 , RUST_5F611BF93F3CED55 , REFERENCE_5F611BF93F3CED55 , RUST_BE7FA7D7157D1427 , REFERENCE_BE7FA7D7157D1427 , RUST_DE321D53B878D3DF , REFERENCE_DE321D53B878D3DF , RUST_E9BE6D03B13ECAA3 , REFERENCE_E9BE6D03B13ECAA3 , NATIVE_34862EF03D7FF7CC , RUST_34862EF03D7FF7CC , REFERENCE_34862EF03D7FF7CC , RUST_5D21FFF7C6AA8D7F , REFERENCE_5D21FFF7C6AA8D7F , RUST_6CC26D3913B35977 , REFERENCE_6CC26D3913B35977 , RUST_9D099B4D98BADD88 , REFERENCE_9D099B4D98BADD88 , NATIVE_368EEEE85D92CDE1 , RUST_368EEEE85D92CDE1 , REFERENCE_368EEEE85D92CDE1 , NATIVE_AE60CB1A4515007A , RUST_AE60CB1A4515007A , REFERENCE_AE60CB1A4515007A , NATIVE_153F19D270073DB5 , RUST_153F19D270073DB5 , REFERENCE_153F19D270073DB5 , NATIVE_C2B81E1FF1F8DD1B , RUST_C2B81E1FF1F8DD1B , REFERENCE_C2B81E1FF1F8DD1B , NATIVE_009FBAFC5285FB00 , RUST_009FBAFC5285FB00 , REFERENCE_009FBAFC5285FB00] , } , } ,);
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
