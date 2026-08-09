//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_unicode_011";
regexity::regex!(Native0, "\\(.*Win(?:dows |)95.*\\)", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\(.*Win(?:dows |)95.*\\)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\(.*Win(?:dows |)98.*\\)", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\(.*Win(?:dows |)98.*\\)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\(.*BSD\\/(?:OS|386).*\\)", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\(.*BSD\\/(?:OS|386).*\\)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\(.*(?:iPad|iPhone).*OS 4.*\\)", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\(.*(?:iPad|iPhone).*OS 4.*\\)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\(.*(?:iPad|iPhone).*OS 3.*\\)", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\(.*(?:iPad|iPhone).*OS 3.*\\)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\(.*(?:iPad|iPhone).*OS 7.*\\)", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\(.*(?:iPad|iPhone).*OS 7.*\\)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\(.*(?:iPad|iPhone).*OS 5.*\\)", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\(.*(?:iPad|iPhone).*OS 5.*\\)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\(.*(?:iPad|iPhone).*OS 6.*\\)", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\(.*(?:iPad|iPhone).*OS 6.*\\)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\(.*(?:iPod|iPad|iPhone).*\\)", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\(.*(?:iPod|iPad|iPhone).*\\)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "</*(?:script|xss).*?>", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "</*(?:script|xss).*?>", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "COMMENT '(?:''|[^'])*'", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "COMMENT '(?:''|[^'])*'", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "GET [a-z\\.\\/_]{0,40}\\/web\\/(siteusers|currentuser) - (80|443) .{10,200} (python-requests\\/[0-9\\.]{3,8}|-) [^ ]{1,160} [^4]0[0-9] ",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "GET [a-z\\.\\/_]{0,40}\\/web\\/(siteusers|currentuser) - (80|443) .{10,200} (python-requests\\/[0-9\\.]{3,8}|-) [^ ]{1,160} [^4]0[0-9] ",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "\\}[\\x09\\x20]{0,32}elsif[\\x09\\x20]{0,32}\\([\\x09\\x20]{0,32}\\$\\w{1,64}[\\x09\\x20]{1,32}eq[\\x09\\x20]{1,32}[\\x22\\x27](Radius|Samba|AD)[\\x22\\x27][\\x09\\x20]{0,32}\\)\\s{0,128}\\{\\s{0,128}@\\w{1,64}[\\x09\\x20]{0,32}=[\\x09\\x20]{0,32}&",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "\\}[\\x09\\x20]{0,32}elsif[\\x09\\x20]{0,32}\\([\\x09\\x20]{0,32}\\$\\w{1,64}[\\x09\\x20]{1,32}eq[\\x09\\x20]{1,32}[\\x22\\x27](Radius|Samba|AD)[\\x22\\x27][\\x09\\x20]{0,32}\\)\\s{0,128}\\{\\s{0,128}@\\w{1,64}[\\x09\\x20]{0,32}=[\\x09\\x20]{0,32}&",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "webOS.{0,200}(P160U(?:NA|))/(\\d+).(\\d+)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "webOS.{0,200}(P160U(?:NA|))/(\\d+).(\\d+)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "Mozilla.{0,200}(AspiegelBot|PetalBot)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "Mozilla.{0,200}(AspiegelBot|PetalBot)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "\\[FB.{0,300};(FBAV)/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "\\[FB.{0,300};(FBAV)/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "eval\\s?\\(\\s?(\"\\?>\".)?gzuncompress\\s?\\(\\s?(base64_decode|gzuncompress)",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "eval\\s?\\(\\s?(\"\\?>\".)?gzuncompress\\s?\\(\\s?(base64_decode|gzuncompress)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "Target[\\s]{0,20}=[\\s]{0,20}\\[\"']([Mm]|&#(109|77|x6d|x4d);)([Hh]|&#(104|72|x68|x48);)([Tt]|&#(116|84|x74|x54);)([Mm]|&#(109|77|x6d|x4d);)([Ll]|&#(108|76|x6c|x4c);)(:|&#58;|&#x3a)",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "Target[\\s]{0,20}=[\\s]{0,20}\\[\"']([Mm]|&#(109|77|x6d|x4d);)([Hh]|&#(104|72|x68|x48);)([Tt]|&#(116|84|x74|x54);)([Mm]|&#(109|77|x6d|x4d);)([Ll]|&#(108|76|x6c|x4c);)(:|&#58;|&#x3a)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "TargetMode[\\s]{0,20}=[\\s]{0,20}\\[\"']([Ee]|&#(x45|x65|69|101);)([Xx]|&#(x58|x78|88|120);)([Tt]|&#(x74|x54|84|116);)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "TargetMode[\\s]{0,20}=[\\s]{0,20}\\[\"']([Ee]|&#(x45|x65|69|101);)([Xx]|&#(x58|x78|88|120);)([Tt]|&#(x74|x54|84|116);)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "Android 4\\..{0,200}; {0,2}(M[12356789]|U[12368]|S[123])\\ ?(pro)?(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "Android 4\\..{0,200}; {0,2}(M[12356789]|U[12368]|S[123])\\ ?(pro)?(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "CFNetwork/.{0,100} Darwin/\\d.{0,100}\\(((?:Mac|iMac|PowerMac|PowerBook)[^\\d]*)(\\d+)(?:,|%2C)(\\d+)",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "CFNetwork/.{0,100} Darwin/\\d.{0,100}\\(((?:Mac|iMac|PowerMac|PowerBook)[^\\d]*)(\\d+)(?:,|%2C)(\\d+)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "; {0,2}((MIX) ([^;/]*)) (Build|MIUI)/",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "; {0,2}((MIX) ([^;/]*)) (Build|MIUI)/",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "; {0,2}((Mi|MI|HM|MI-ONE|Redmi)[ -](NOTE |Note |)[^;/\\)]*)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "; {0,2}((Mi|MI|HM|MI-ONE|Redmi)[ -](NOTE |Note |)[^;/\\)]*)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "; {0,2}((Mi|MI|HM|MI-ONE|Redmi)[ -](NOTE |Note |)[^;/]*) (Build|MIUI)/",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "; {0,2}((Mi|MI|HM|MI-ONE|Redmi)[ -](NOTE |Note |)[^;/]*) (Build|MIUI)/",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "; {0,2}([A-Z]\\d+)_USA_[^;]{0,200}(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "; {0,2}([A-Z]\\d+)_USA_[^;]{0,200}(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "; {0,2}([Vv]ivo)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "; {0,2}([Vv]ivo)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "; {0,2}([iI]Buddy)[ _]?(Connect)(?:_|\\?_| |)([^;/]{0,50}) {0,2}(?:Build|;)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "; {0,2}([iI]Buddy)[ _]?(Connect)(?:_|\\?_| |)([^;/]{0,50}) {0,2}(?:Build|;)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "; {0,2}([Bb]q) ([^;/]{1,100}?);?(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "; {0,2}([Bb]q) ([^;/]{1,100}?);?(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "; {0,2}([BLRQ]C\\d{4}[A-Z]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "; {0,2}([BLRQ]C\\d{4}[A-Z]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "; {0,2}([^/]{1,30}_tenderloin)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "; {0,2}([^/]{1,30}_tenderloin)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "; {0,2}(SHARP[ -])([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "; {0,2}(SHARP[ -])([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "; {0,2}(TECNO[ _])([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "; {0,2}(TECNO[ _])([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 6466usize,
        id: "c6ad58c2413687f5",
        pattern: "\\(.*Win(?:dows |)95.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6467usize,
        id: "ea009f8692316702",
        pattern: "\\(.*Win(?:dows |)98.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6416usize,
        id: "e9ee5db40864160f",
        pattern: "\\(.*BSD\\/(?:OS|386).*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6404usize,
        id: "1cf41127199c688b",
        pattern: "\\(.*(?:iPad|iPhone).*OS 4.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6403usize,
        id: "3363c83f6225c336",
        pattern: "\\(.*(?:iPad|iPhone).*OS 3.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6407usize,
        id: "907604227be5eb82",
        pattern: "\\(.*(?:iPad|iPhone).*OS 7.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6405usize,
        id: "d53344470796d68c",
        pattern: "\\(.*(?:iPad|iPhone).*OS 5.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6406usize,
        id: "d834352dab0ab619",
        pattern: "\\(.*(?:iPad|iPhone).*OS 6.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6408usize,
        id: "beb3698cfc0011a7",
        pattern: "\\(.*(?:iPod|iPad|iPhone).*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 4276usize,
        id: "173bbe1e52fbb5b4",
        pattern: "</*(?:script|xss).*?>",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/core/Security.php",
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
        index: 4742usize,
        id: "c15c1a90dfd40bbd",
        pattern: "COMMENT '(?:''|[^'])*'",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/db/mysql/QueryBuilder.php",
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
        index: 4853usize,
        id: "3c06ab04ee5ed93e",
        pattern: "GET [a-z\\.\\/_]{0,40}\\/web\\/(siteusers|currentuser) - (80|443) .{10,200} (python-requests\\/[0-9\\.]{3,8}|-) [^ ]{1,160} [^4]0[0-9] ",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/expl_sharepoint_cve_2023_29357.yar",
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
        index: 8558usize,
        id: "2e5d14d747fc8578",
        pattern: "\\}[\\x09\\x20]{0,32}elsif[\\x09\\x20]{0,32}\\([\\x09\\x20]{0,32}\\$\\w{1,64}[\\x09\\x20]{1,32}eq[\\x09\\x20]{1,32}[\\x22\\x27](Radius|Samba|AD)[\\x22\\x27][\\x09\\x20]{0,32}\\)\\s{0,128}\\{\\s{0,128}@\\w{1,64}[\\x09\\x20]{0,32}=[\\x09\\x20]{0,32}&",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_pulsesecure.yar",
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
        index: 13903usize,
        id: "832e4b2cfe16e51e",
        pattern: "webOS.{0,200}(P160U(?:NA|))/(\\d+).(\\d+)",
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
        index: 4988usize,
        id: "bac9ab4ca0738596",
        pattern: "Mozilla.{0,200}(AspiegelBot|PetalBot)",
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
        index: 7384usize,
        id: "e7529165025016dd",
        pattern: "\\[FB.{0,300};(FBAV)/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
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
        index: 13246usize,
        id: "3b8adb46d433c427",
        pattern: "eval\\s?\\(\\s?(\"\\?>\".)?gzuncompress\\s?\\(\\s?(base64_decode|gzuncompress)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 5190usize,
        id: "01482cdb972e4cdf",
        pattern: "Target[\\s]{0,20}=[\\s]{0,20}\\[\"']([Mm]|&#(109|77|x6d|x4d);)([Hh]|&#(104|72|x68|x48);)([Tt]|&#(116|84|x74|x54);)([Mm]|&#(109|77|x6d|x4d);)([Ll]|&#(108|76|x6c|x4c);)(:|&#58;|&#x3a)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/expl_cve_2021_40444.yar",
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
        index: 5189usize,
        id: "8abfa47f0b080459",
        pattern: "TargetMode[\\s]{0,20}=[\\s]{0,20}\\[\"']([Ee]|&#(x45|x65|69|101);)([Xx]|&#(x58|x78|88|120);)([Tt]|&#(x74|x54|84|116);)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/expl_cve_2021_40444.yar",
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
        index: 4605usize,
        id: "988e5c1948bb4eeb",
        pattern: "Android 4\\..{0,200}; {0,2}(M[12356789]|U[12368]|S[123])\\ ?(pro)?(?: Build|\\) AppleWebKit)",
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
        index: 4691usize,
        id: "230e34a55662fde3",
        pattern: "CFNetwork/.{0,100} Darwin/\\d.{0,100}\\(((?:Mac|iMac|PowerMac|PowerBook)[^\\d]*)(\\d+)(?:,|%2C)(\\d+)",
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
        index: 3801usize,
        id: "ebc4498a72ca4269",
        pattern: "; {0,2}((MIX) ([^;/]*)) (Build|MIUI)/",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 3802usize,
        id: "36676f3cf26047e8",
        pattern: "; {0,2}((Mi|MI|HM|MI-ONE|Redmi)[ -](NOTE |Note |)[^;/\\)]*)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 3803usize,
        id: "d425ba554d6276a5",
        pattern: "; {0,2}((Mi|MI|HM|MI-ONE|Redmi)[ -](NOTE |Note |)[^;/]*) (Build|MIUI)/",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 4116usize,
        id: "401909b2a014a50d",
        pattern: "; {0,2}([A-Z]\\d+)_USA_[^;]{0,200}(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 4123usize,
        id: "cb8a80856148540b",
        pattern: "; {0,2}([Vv]ivo)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 4133usize,
        id: "56df18508af6e4c0",
        pattern: "; {0,2}([iI]Buddy)[ _]?(Connect)(?:_|\\?_| |)([^;/]{0,50}) {0,2}(?:Build|;)",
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
        index: 4119usize,
        id: "182cdfa81935ce5f",
        pattern: "; {0,2}([Bb]q) ([^;/]{1,100}?);?(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 4118usize,
        id: "829c3d49a74daf33",
        pattern: "; {0,2}([BLRQ]C\\d{4}[A-Z]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4124usize,
        id: "2b43b3f1168c1b9a",
        pattern: "; {0,2}([^/]{1,30}_tenderloin)(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 4054usize,
        id: "5f56c628fd8f922f",
        pattern: "; {0,2}(SHARP[ -])([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 4088usize,
        id: "8adc81fe03a1f4e0",
        pattern: "; {0,2}(TECNO[ _])([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
    fn setup_rust_c6ad58c2413687f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C6AD58C2413687F5,
        GROUP_NAME,
        "count_rust_win_dows_95_c6ad58c2413687f5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c6ad58c2413687f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c6ad58c2413687f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c6ad58c2413687f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c6ad58c2413687f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c6ad58c2413687f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c6ad58c2413687f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c6ad58c2413687f5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c6ad58c2413687f5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c6ad58c2413687f5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c6ad58c2413687f5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c6ad58c2413687f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c6ad58c2413687f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c6ad58c2413687f5)]
    fn rust_c6ad58c2413687f5(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c6ad58c2413687f5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c6ad58c2413687f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C6AD58C2413687F5,
        GROUP_NAME,
        "count_rust_win_dows_95_c6ad58c2413687f5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c6ad58c2413687f5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c6ad58c2413687f5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c6ad58c2413687f5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c6ad58c2413687f5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c6ad58c2413687f5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c6ad58c2413687f5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c6ad58c2413687f5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c6ad58c2413687f5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c6ad58c2413687f5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c6ad58c2413687f5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c6ad58c2413687f5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c6ad58c2413687f5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c6ad58c2413687f5)]
    fn reference_c6ad58c2413687f5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c6ad58c2413687f5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ea009f8692316702(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EA009F8692316702,
        GROUP_NAME,
        "count_rust_win_dows_98_ea009f8692316702"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ea009f8692316702)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ea009f8692316702)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ea009f8692316702)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ea009f8692316702)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ea009f8692316702)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ea009f8692316702)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ea009f8692316702)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ea009f8692316702)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ea009f8692316702)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ea009f8692316702)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ea009f8692316702)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ea009f8692316702)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ea009f8692316702)]
    fn rust_ea009f8692316702(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ea009f8692316702"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ea009f8692316702(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EA009F8692316702,
        GROUP_NAME,
        "count_rust_win_dows_98_ea009f8692316702"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ea009f8692316702)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ea009f8692316702)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ea009f8692316702)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ea009f8692316702)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ea009f8692316702)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ea009f8692316702)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ea009f8692316702)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ea009f8692316702)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ea009f8692316702)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ea009f8692316702)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ea009f8692316702)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ea009f8692316702)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ea009f8692316702)]
    fn reference_ea009f8692316702(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ea009f8692316702"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9ee5db40864160f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E9EE5DB40864160F,
        GROUP_NAME,
        "count_rust_bsd_os_386_e9ee5db40864160f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e9ee5db40864160f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9ee5db40864160f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9ee5db40864160f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9ee5db40864160f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9ee5db40864160f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9ee5db40864160f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9ee5db40864160f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9ee5db40864160f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9ee5db40864160f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9ee5db40864160f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9ee5db40864160f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9ee5db40864160f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9ee5db40864160f)]
    fn rust_e9ee5db40864160f(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9ee5db40864160f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9ee5db40864160f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9EE5DB40864160F,
        GROUP_NAME,
        "count_rust_bsd_os_386_e9ee5db40864160f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9ee5db40864160f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9ee5db40864160f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9ee5db40864160f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9ee5db40864160f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9ee5db40864160f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9ee5db40864160f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9ee5db40864160f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9ee5db40864160f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9ee5db40864160f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9ee5db40864160f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9ee5db40864160f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9ee5db40864160f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9ee5db40864160f)]
    fn reference_e9ee5db40864160f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9ee5db40864160f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1cf41127199c688b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1CF41127199C688B,
        GROUP_NAME,
        "count_rust_ipad_iphone_os_4_1cf41127199c688b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1cf41127199c688b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1cf41127199c688b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1cf41127199c688b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1cf41127199c688b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1cf41127199c688b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1cf41127199c688b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1cf41127199c688b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1cf41127199c688b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1cf41127199c688b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1cf41127199c688b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1cf41127199c688b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1cf41127199c688b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1cf41127199c688b)]
    fn rust_1cf41127199c688b(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1cf41127199c688b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1cf41127199c688b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1CF41127199C688B,
        GROUP_NAME,
        "count_rust_ipad_iphone_os_4_1cf41127199c688b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1cf41127199c688b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1cf41127199c688b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1cf41127199c688b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1cf41127199c688b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1cf41127199c688b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1cf41127199c688b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1cf41127199c688b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1cf41127199c688b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1cf41127199c688b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1cf41127199c688b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1cf41127199c688b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1cf41127199c688b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1cf41127199c688b)]
    fn reference_1cf41127199c688b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1cf41127199c688b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3363c83f6225c336(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3363C83F6225C336,
        GROUP_NAME,
        "count_rust_ipad_iphone_os_3_3363c83f6225c336"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3363c83f6225c336)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3363c83f6225c336)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3363c83f6225c336)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3363c83f6225c336)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3363c83f6225c336)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3363c83f6225c336)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3363c83f6225c336)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3363c83f6225c336)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3363c83f6225c336)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3363c83f6225c336)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3363c83f6225c336)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3363c83f6225c336)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3363c83f6225c336)]
    fn rust_3363c83f6225c336(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3363c83f6225c336"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3363c83f6225c336(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3363C83F6225C336,
        GROUP_NAME,
        "count_rust_ipad_iphone_os_3_3363c83f6225c336"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3363c83f6225c336)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3363c83f6225c336)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3363c83f6225c336)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3363c83f6225c336)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3363c83f6225c336)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3363c83f6225c336)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3363c83f6225c336)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3363c83f6225c336)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3363c83f6225c336)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3363c83f6225c336)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3363c83f6225c336)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3363c83f6225c336)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3363c83f6225c336)]
    fn reference_3363c83f6225c336(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3363c83f6225c336"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_907604227be5eb82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_907604227BE5EB82,
        GROUP_NAME,
        "count_rust_ipad_iphone_os_7_907604227be5eb82"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_907604227be5eb82)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_907604227be5eb82)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_907604227be5eb82)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_907604227be5eb82)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_907604227be5eb82)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_907604227be5eb82)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_907604227be5eb82)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_907604227be5eb82)]
    #[bench::space_run(args = (8usize), setup = setup_rust_907604227be5eb82)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_907604227be5eb82)]
    #[bench::alternating(args = (10usize), setup = setup_rust_907604227be5eb82)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_907604227be5eb82)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_907604227be5eb82)]
    fn rust_907604227be5eb82(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_907604227be5eb82"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_907604227be5eb82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_907604227BE5EB82,
        GROUP_NAME,
        "count_rust_ipad_iphone_os_7_907604227be5eb82"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_907604227be5eb82)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_907604227be5eb82)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_907604227be5eb82)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_907604227be5eb82)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_907604227be5eb82)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_907604227be5eb82)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_907604227be5eb82)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_907604227be5eb82)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_907604227be5eb82)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_907604227be5eb82)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_907604227be5eb82)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_907604227be5eb82)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_907604227be5eb82)]
    fn reference_907604227be5eb82(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_907604227be5eb82"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d53344470796d68c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D53344470796D68C,
        GROUP_NAME,
        "count_rust_ipad_iphone_os_5_d53344470796d68c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d53344470796d68c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d53344470796d68c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d53344470796d68c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d53344470796d68c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d53344470796d68c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d53344470796d68c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d53344470796d68c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d53344470796d68c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d53344470796d68c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d53344470796d68c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d53344470796d68c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d53344470796d68c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d53344470796d68c)]
    fn rust_d53344470796d68c(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d53344470796d68c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d53344470796d68c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D53344470796D68C,
        GROUP_NAME,
        "count_rust_ipad_iphone_os_5_d53344470796d68c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d53344470796d68c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d53344470796d68c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d53344470796d68c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d53344470796d68c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d53344470796d68c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d53344470796d68c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d53344470796d68c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d53344470796d68c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d53344470796d68c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d53344470796d68c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d53344470796d68c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d53344470796d68c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d53344470796d68c)]
    fn reference_d53344470796d68c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d53344470796d68c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d834352dab0ab619(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D834352DAB0AB619,
        GROUP_NAME,
        "count_rust_ipad_iphone_os_6_d834352dab0ab619"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d834352dab0ab619)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d834352dab0ab619)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d834352dab0ab619)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d834352dab0ab619)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d834352dab0ab619)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d834352dab0ab619)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d834352dab0ab619)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d834352dab0ab619)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d834352dab0ab619)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d834352dab0ab619)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d834352dab0ab619)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d834352dab0ab619)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d834352dab0ab619)]
    fn rust_d834352dab0ab619(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d834352dab0ab619"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d834352dab0ab619(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D834352DAB0AB619,
        GROUP_NAME,
        "count_rust_ipad_iphone_os_6_d834352dab0ab619"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d834352dab0ab619)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d834352dab0ab619)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d834352dab0ab619)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d834352dab0ab619)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d834352dab0ab619)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d834352dab0ab619)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d834352dab0ab619)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d834352dab0ab619)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d834352dab0ab619)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d834352dab0ab619)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d834352dab0ab619)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d834352dab0ab619)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d834352dab0ab619)]
    fn reference_d834352dab0ab619(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d834352dab0ab619"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_beb3698cfc0011a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BEB3698CFC0011A7,
        GROUP_NAME,
        "count_rust_ipod_ipad_iphone_beb3698cfc0011a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_beb3698cfc0011a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_beb3698cfc0011a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_beb3698cfc0011a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_beb3698cfc0011a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_beb3698cfc0011a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_beb3698cfc0011a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_beb3698cfc0011a7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_beb3698cfc0011a7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_beb3698cfc0011a7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_beb3698cfc0011a7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_beb3698cfc0011a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_beb3698cfc0011a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_beb3698cfc0011a7)]
    fn rust_beb3698cfc0011a7(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_beb3698cfc0011a7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_beb3698cfc0011a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BEB3698CFC0011A7,
        GROUP_NAME,
        "count_rust_ipod_ipad_iphone_beb3698cfc0011a7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_beb3698cfc0011a7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_beb3698cfc0011a7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_beb3698cfc0011a7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_beb3698cfc0011a7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_beb3698cfc0011a7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_beb3698cfc0011a7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_beb3698cfc0011a7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_beb3698cfc0011a7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_beb3698cfc0011a7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_beb3698cfc0011a7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_beb3698cfc0011a7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_beb3698cfc0011a7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_beb3698cfc0011a7)]
    fn reference_beb3698cfc0011a7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_beb3698cfc0011a7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_173bbe1e52fbb5b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_173BBE1E52FBB5B4,
        GROUP_NAME,
        "count_rust_script_xss_173bbe1e52fbb5b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_173bbe1e52fbb5b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_173bbe1e52fbb5b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_173bbe1e52fbb5b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_173bbe1e52fbb5b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_173bbe1e52fbb5b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_173bbe1e52fbb5b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_173bbe1e52fbb5b4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_173bbe1e52fbb5b4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_173bbe1e52fbb5b4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_173bbe1e52fbb5b4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_173bbe1e52fbb5b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_173bbe1e52fbb5b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_173bbe1e52fbb5b4)]
    fn rust_173bbe1e52fbb5b4(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_173bbe1e52fbb5b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_173bbe1e52fbb5b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_173BBE1E52FBB5B4,
        GROUP_NAME,
        "count_rust_script_xss_173bbe1e52fbb5b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_173bbe1e52fbb5b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_173bbe1e52fbb5b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_173bbe1e52fbb5b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_173bbe1e52fbb5b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_173bbe1e52fbb5b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_173bbe1e52fbb5b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_173bbe1e52fbb5b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_173bbe1e52fbb5b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_173bbe1e52fbb5b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_173bbe1e52fbb5b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_173bbe1e52fbb5b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_173bbe1e52fbb5b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_173bbe1e52fbb5b4)]
    fn reference_173bbe1e52fbb5b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_173bbe1e52fbb5b4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c15c1a90dfd40bbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C15C1A90DFD40BBD,
        GROUP_NAME,
        "count_rust_comment_c15c1a90dfd40bbd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c15c1a90dfd40bbd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c15c1a90dfd40bbd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c15c1a90dfd40bbd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c15c1a90dfd40bbd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c15c1a90dfd40bbd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c15c1a90dfd40bbd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c15c1a90dfd40bbd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c15c1a90dfd40bbd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c15c1a90dfd40bbd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c15c1a90dfd40bbd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c15c1a90dfd40bbd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c15c1a90dfd40bbd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c15c1a90dfd40bbd)]
    fn rust_c15c1a90dfd40bbd(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c15c1a90dfd40bbd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c15c1a90dfd40bbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C15C1A90DFD40BBD,
        GROUP_NAME,
        "count_rust_comment_c15c1a90dfd40bbd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c15c1a90dfd40bbd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c15c1a90dfd40bbd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c15c1a90dfd40bbd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c15c1a90dfd40bbd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c15c1a90dfd40bbd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c15c1a90dfd40bbd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c15c1a90dfd40bbd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c15c1a90dfd40bbd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c15c1a90dfd40bbd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c15c1a90dfd40bbd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c15c1a90dfd40bbd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c15c1a90dfd40bbd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c15c1a90dfd40bbd)]
    fn reference_c15c1a90dfd40bbd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c15c1a90dfd40bbd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3c06ab04ee5ed93e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3C06AB04EE5ED93E,
        GROUP_NAME,
        "count_pcre_get_a_z_0_3c06ab04ee5ed93e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3c06ab04ee5ed93e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3c06ab04ee5ed93e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3c06ab04ee5ed93e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3c06ab04ee5ed93e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3c06ab04ee5ed93e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3c06ab04ee5ed93e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3c06ab04ee5ed93e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3c06ab04ee5ed93e)]
    #[bench::space_run(args = (8usize), setup = setup_native_3c06ab04ee5ed93e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3c06ab04ee5ed93e)]
    #[bench::alternating(args = (10usize), setup = setup_native_3c06ab04ee5ed93e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3c06ab04ee5ed93e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3c06ab04ee5ed93e)]
    fn native_3c06ab04ee5ed93e(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3c06ab04ee5ed93e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3c06ab04ee5ed93e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3C06AB04EE5ED93E,
        GROUP_NAME,
        "count_rust_get_a_z_0_3c06ab04ee5ed93e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3c06ab04ee5ed93e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3c06ab04ee5ed93e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3c06ab04ee5ed93e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3c06ab04ee5ed93e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3c06ab04ee5ed93e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3c06ab04ee5ed93e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3c06ab04ee5ed93e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3c06ab04ee5ed93e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3c06ab04ee5ed93e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3c06ab04ee5ed93e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3c06ab04ee5ed93e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3c06ab04ee5ed93e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3c06ab04ee5ed93e)]
    fn rust_3c06ab04ee5ed93e(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3c06ab04ee5ed93e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3c06ab04ee5ed93e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3C06AB04EE5ED93E,
        GROUP_NAME,
        "count_rust_get_a_z_0_3c06ab04ee5ed93e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3c06ab04ee5ed93e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3c06ab04ee5ed93e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3c06ab04ee5ed93e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3c06ab04ee5ed93e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3c06ab04ee5ed93e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3c06ab04ee5ed93e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3c06ab04ee5ed93e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3c06ab04ee5ed93e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3c06ab04ee5ed93e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3c06ab04ee5ed93e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3c06ab04ee5ed93e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3c06ab04ee5ed93e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3c06ab04ee5ed93e)]
    fn reference_3c06ab04ee5ed93e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3c06ab04ee5ed93e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2e5d14d747fc8578(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2E5D14D747FC8578,
        GROUP_NAME,
        "count_pcre_x09_x20_0_32_2e5d14d747fc8578"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2e5d14d747fc8578)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2e5d14d747fc8578)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2e5d14d747fc8578)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2e5d14d747fc8578)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2e5d14d747fc8578)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2e5d14d747fc8578)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2e5d14d747fc8578)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2e5d14d747fc8578)]
    #[bench::space_run(args = (8usize), setup = setup_native_2e5d14d747fc8578)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2e5d14d747fc8578)]
    #[bench::alternating(args = (10usize), setup = setup_native_2e5d14d747fc8578)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2e5d14d747fc8578)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2e5d14d747fc8578)]
    fn native_2e5d14d747fc8578(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2e5d14d747fc8578"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2e5d14d747fc8578(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2E5D14D747FC8578,
        GROUP_NAME,
        "count_rust_x09_x20_0_32_2e5d14d747fc8578"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2e5d14d747fc8578)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2e5d14d747fc8578)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2e5d14d747fc8578)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2e5d14d747fc8578)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2e5d14d747fc8578)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2e5d14d747fc8578)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2e5d14d747fc8578)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2e5d14d747fc8578)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2e5d14d747fc8578)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2e5d14d747fc8578)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2e5d14d747fc8578)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2e5d14d747fc8578)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2e5d14d747fc8578)]
    fn rust_2e5d14d747fc8578(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2e5d14d747fc8578"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2e5d14d747fc8578(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2E5D14D747FC8578,
        GROUP_NAME,
        "count_rust_x09_x20_0_32_2e5d14d747fc8578"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2e5d14d747fc8578)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2e5d14d747fc8578)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2e5d14d747fc8578)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2e5d14d747fc8578)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2e5d14d747fc8578)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2e5d14d747fc8578)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2e5d14d747fc8578)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2e5d14d747fc8578)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2e5d14d747fc8578)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2e5d14d747fc8578)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2e5d14d747fc8578)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2e5d14d747fc8578)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2e5d14d747fc8578)]
    fn reference_2e5d14d747fc8578(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2e5d14d747fc8578"
        );
        std::hint::black_box(result)
    }
    fn setup_native_832e4b2cfe16e51e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_832E4B2CFE16E51E,
        GROUP_NAME,
        "count_pcre_webos_0_200_p160u_832e4b2cfe16e51e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_832e4b2cfe16e51e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_832e4b2cfe16e51e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_832e4b2cfe16e51e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_832e4b2cfe16e51e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_832e4b2cfe16e51e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_832e4b2cfe16e51e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_832e4b2cfe16e51e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_832e4b2cfe16e51e)]
    #[bench::space_run(args = (8usize), setup = setup_native_832e4b2cfe16e51e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_832e4b2cfe16e51e)]
    #[bench::alternating(args = (10usize), setup = setup_native_832e4b2cfe16e51e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_832e4b2cfe16e51e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_832e4b2cfe16e51e)]
    fn native_832e4b2cfe16e51e(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_832e4b2cfe16e51e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_832e4b2cfe16e51e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_832E4B2CFE16E51E,
        GROUP_NAME,
        "count_rust_webos_0_200_p160u_832e4b2cfe16e51e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_832e4b2cfe16e51e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_832e4b2cfe16e51e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_832e4b2cfe16e51e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_832e4b2cfe16e51e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_832e4b2cfe16e51e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_832e4b2cfe16e51e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_832e4b2cfe16e51e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_832e4b2cfe16e51e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_832e4b2cfe16e51e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_832e4b2cfe16e51e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_832e4b2cfe16e51e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_832e4b2cfe16e51e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_832e4b2cfe16e51e)]
    fn rust_832e4b2cfe16e51e(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_832e4b2cfe16e51e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_832e4b2cfe16e51e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_832E4B2CFE16E51E,
        GROUP_NAME,
        "count_rust_webos_0_200_p160u_832e4b2cfe16e51e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_832e4b2cfe16e51e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_832e4b2cfe16e51e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_832e4b2cfe16e51e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_832e4b2cfe16e51e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_832e4b2cfe16e51e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_832e4b2cfe16e51e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_832e4b2cfe16e51e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_832e4b2cfe16e51e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_832e4b2cfe16e51e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_832e4b2cfe16e51e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_832e4b2cfe16e51e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_832e4b2cfe16e51e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_832e4b2cfe16e51e)]
    fn reference_832e4b2cfe16e51e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_832e4b2cfe16e51e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bac9ab4ca0738596(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BAC9AB4CA0738596,
        GROUP_NAME,
        "count_pcre_mozilla_0_200_aspiegelbot_bac9ab4ca0738596"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bac9ab4ca0738596)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bac9ab4ca0738596)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bac9ab4ca0738596)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bac9ab4ca0738596)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bac9ab4ca0738596)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bac9ab4ca0738596)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bac9ab4ca0738596)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bac9ab4ca0738596)]
    #[bench::space_run(args = (8usize), setup = setup_native_bac9ab4ca0738596)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bac9ab4ca0738596)]
    #[bench::alternating(args = (10usize), setup = setup_native_bac9ab4ca0738596)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bac9ab4ca0738596)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bac9ab4ca0738596)]
    fn native_bac9ab4ca0738596(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bac9ab4ca0738596"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bac9ab4ca0738596(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BAC9AB4CA0738596,
        GROUP_NAME,
        "count_rust_mozilla_0_200_aspiegelbot_bac9ab4ca0738596"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bac9ab4ca0738596)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bac9ab4ca0738596)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bac9ab4ca0738596)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bac9ab4ca0738596)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bac9ab4ca0738596)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bac9ab4ca0738596)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bac9ab4ca0738596)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bac9ab4ca0738596)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bac9ab4ca0738596)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bac9ab4ca0738596)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bac9ab4ca0738596)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bac9ab4ca0738596)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bac9ab4ca0738596)]
    fn rust_bac9ab4ca0738596(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bac9ab4ca0738596"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bac9ab4ca0738596(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BAC9AB4CA0738596,
        GROUP_NAME,
        "count_rust_mozilla_0_200_aspiegelbot_bac9ab4ca0738596"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bac9ab4ca0738596)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bac9ab4ca0738596)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bac9ab4ca0738596)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bac9ab4ca0738596)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bac9ab4ca0738596)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bac9ab4ca0738596)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bac9ab4ca0738596)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bac9ab4ca0738596)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bac9ab4ca0738596)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bac9ab4ca0738596)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bac9ab4ca0738596)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bac9ab4ca0738596)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bac9ab4ca0738596)]
    fn reference_bac9ab4ca0738596(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bac9ab4ca0738596"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e7529165025016dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E7529165025016DD,
        GROUP_NAME,
        "count_pcre_fb_0_300_fbav_e7529165025016dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e7529165025016dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e7529165025016dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e7529165025016dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e7529165025016dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e7529165025016dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e7529165025016dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e7529165025016dd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e7529165025016dd)]
    #[bench::space_run(args = (8usize), setup = setup_native_e7529165025016dd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e7529165025016dd)]
    #[bench::alternating(args = (10usize), setup = setup_native_e7529165025016dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e7529165025016dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e7529165025016dd)]
    fn native_e7529165025016dd(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e7529165025016dd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e7529165025016dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E7529165025016DD,
        GROUP_NAME,
        "count_rust_fb_0_300_fbav_e7529165025016dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e7529165025016dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e7529165025016dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e7529165025016dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e7529165025016dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e7529165025016dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e7529165025016dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e7529165025016dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e7529165025016dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e7529165025016dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e7529165025016dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e7529165025016dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e7529165025016dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e7529165025016dd)]
    fn rust_e7529165025016dd(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e7529165025016dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e7529165025016dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E7529165025016DD,
        GROUP_NAME,
        "count_rust_fb_0_300_fbav_e7529165025016dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e7529165025016dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e7529165025016dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e7529165025016dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e7529165025016dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e7529165025016dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e7529165025016dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e7529165025016dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e7529165025016dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e7529165025016dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e7529165025016dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e7529165025016dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e7529165025016dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e7529165025016dd)]
    fn reference_e7529165025016dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e7529165025016dd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3b8adb46d433c427(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3B8ADB46D433C427,
        GROUP_NAME,
        "count_pcre_eval_s_s_gzuncompress_3b8adb46d433c427"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3b8adb46d433c427)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3b8adb46d433c427)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3b8adb46d433c427)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3b8adb46d433c427)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3b8adb46d433c427)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3b8adb46d433c427)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3b8adb46d433c427)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3b8adb46d433c427)]
    #[bench::space_run(args = (8usize), setup = setup_native_3b8adb46d433c427)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3b8adb46d433c427)]
    #[bench::alternating(args = (10usize), setup = setup_native_3b8adb46d433c427)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3b8adb46d433c427)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3b8adb46d433c427)]
    fn native_3b8adb46d433c427(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3b8adb46d433c427"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3b8adb46d433c427(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3B8ADB46D433C427,
        GROUP_NAME,
        "count_rust_eval_s_s_gzuncompress_3b8adb46d433c427"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3b8adb46d433c427)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3b8adb46d433c427)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3b8adb46d433c427)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3b8adb46d433c427)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3b8adb46d433c427)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3b8adb46d433c427)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3b8adb46d433c427)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3b8adb46d433c427)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3b8adb46d433c427)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3b8adb46d433c427)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3b8adb46d433c427)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3b8adb46d433c427)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3b8adb46d433c427)]
    fn rust_3b8adb46d433c427(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3b8adb46d433c427"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3b8adb46d433c427(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3B8ADB46D433C427,
        GROUP_NAME,
        "count_rust_eval_s_s_gzuncompress_3b8adb46d433c427"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3b8adb46d433c427)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3b8adb46d433c427)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3b8adb46d433c427)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3b8adb46d433c427)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3b8adb46d433c427)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3b8adb46d433c427)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3b8adb46d433c427)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3b8adb46d433c427)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3b8adb46d433c427)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3b8adb46d433c427)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3b8adb46d433c427)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3b8adb46d433c427)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3b8adb46d433c427)]
    fn reference_3b8adb46d433c427(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3b8adb46d433c427"
        );
        std::hint::black_box(result)
    }
    fn setup_native_01482cdb972e4cdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_01482CDB972E4CDF,
        GROUP_NAME,
        "count_pcre_target_s_0_20_01482cdb972e4cdf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_01482cdb972e4cdf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_01482cdb972e4cdf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_01482cdb972e4cdf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_01482cdb972e4cdf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_01482cdb972e4cdf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_01482cdb972e4cdf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_01482cdb972e4cdf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_01482cdb972e4cdf)]
    #[bench::space_run(args = (8usize), setup = setup_native_01482cdb972e4cdf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_01482cdb972e4cdf)]
    #[bench::alternating(args = (10usize), setup = setup_native_01482cdb972e4cdf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_01482cdb972e4cdf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_01482cdb972e4cdf)]
    fn native_01482cdb972e4cdf(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_01482cdb972e4cdf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_01482cdb972e4cdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_01482CDB972E4CDF,
        GROUP_NAME,
        "count_rust_target_s_0_20_01482cdb972e4cdf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_01482cdb972e4cdf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_01482cdb972e4cdf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_01482cdb972e4cdf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_01482cdb972e4cdf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_01482cdb972e4cdf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_01482cdb972e4cdf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_01482cdb972e4cdf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_01482cdb972e4cdf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_01482cdb972e4cdf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_01482cdb972e4cdf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_01482cdb972e4cdf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_01482cdb972e4cdf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_01482cdb972e4cdf)]
    fn rust_01482cdb972e4cdf(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_01482cdb972e4cdf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_01482cdb972e4cdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_01482CDB972E4CDF,
        GROUP_NAME,
        "count_rust_target_s_0_20_01482cdb972e4cdf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_01482cdb972e4cdf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_01482cdb972e4cdf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_01482cdb972e4cdf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_01482cdb972e4cdf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_01482cdb972e4cdf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_01482cdb972e4cdf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_01482cdb972e4cdf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_01482cdb972e4cdf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_01482cdb972e4cdf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_01482cdb972e4cdf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_01482cdb972e4cdf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_01482cdb972e4cdf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_01482cdb972e4cdf)]
    fn reference_01482cdb972e4cdf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_01482cdb972e4cdf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8abfa47f0b080459(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8ABFA47F0B080459,
        GROUP_NAME,
        "count_pcre_targetmode_s_0_20_8abfa47f0b080459"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8abfa47f0b080459)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8abfa47f0b080459)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8abfa47f0b080459)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8abfa47f0b080459)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8abfa47f0b080459)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8abfa47f0b080459)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8abfa47f0b080459)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8abfa47f0b080459)]
    #[bench::space_run(args = (8usize), setup = setup_native_8abfa47f0b080459)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8abfa47f0b080459)]
    #[bench::alternating(args = (10usize), setup = setup_native_8abfa47f0b080459)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8abfa47f0b080459)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8abfa47f0b080459)]
    fn native_8abfa47f0b080459(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8abfa47f0b080459"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8abfa47f0b080459(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8ABFA47F0B080459,
        GROUP_NAME,
        "count_rust_targetmode_s_0_20_8abfa47f0b080459"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8abfa47f0b080459)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8abfa47f0b080459)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8abfa47f0b080459)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8abfa47f0b080459)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8abfa47f0b080459)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8abfa47f0b080459)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8abfa47f0b080459)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8abfa47f0b080459)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8abfa47f0b080459)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8abfa47f0b080459)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8abfa47f0b080459)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8abfa47f0b080459)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8abfa47f0b080459)]
    fn rust_8abfa47f0b080459(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8abfa47f0b080459"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8abfa47f0b080459(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8ABFA47F0B080459,
        GROUP_NAME,
        "count_rust_targetmode_s_0_20_8abfa47f0b080459"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8abfa47f0b080459)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8abfa47f0b080459)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8abfa47f0b080459)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8abfa47f0b080459)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8abfa47f0b080459)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8abfa47f0b080459)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8abfa47f0b080459)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8abfa47f0b080459)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8abfa47f0b080459)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8abfa47f0b080459)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8abfa47f0b080459)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8abfa47f0b080459)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8abfa47f0b080459)]
    fn reference_8abfa47f0b080459(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8abfa47f0b080459"
        );
        std::hint::black_box(result)
    }
    fn setup_native_988e5c1948bb4eeb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_988E5C1948BB4EEB,
        GROUP_NAME,
        "count_pcre_android_4_0_200_988e5c1948bb4eeb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_988e5c1948bb4eeb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_988e5c1948bb4eeb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_988e5c1948bb4eeb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_988e5c1948bb4eeb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_988e5c1948bb4eeb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_988e5c1948bb4eeb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_988e5c1948bb4eeb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_988e5c1948bb4eeb)]
    #[bench::space_run(args = (8usize), setup = setup_native_988e5c1948bb4eeb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_988e5c1948bb4eeb)]
    #[bench::alternating(args = (10usize), setup = setup_native_988e5c1948bb4eeb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_988e5c1948bb4eeb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_988e5c1948bb4eeb)]
    fn native_988e5c1948bb4eeb(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_988e5c1948bb4eeb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_988e5c1948bb4eeb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_988E5C1948BB4EEB,
        GROUP_NAME,
        "count_rust_android_4_0_200_988e5c1948bb4eeb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_988e5c1948bb4eeb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_988e5c1948bb4eeb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_988e5c1948bb4eeb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_988e5c1948bb4eeb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_988e5c1948bb4eeb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_988e5c1948bb4eeb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_988e5c1948bb4eeb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_988e5c1948bb4eeb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_988e5c1948bb4eeb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_988e5c1948bb4eeb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_988e5c1948bb4eeb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_988e5c1948bb4eeb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_988e5c1948bb4eeb)]
    fn rust_988e5c1948bb4eeb(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_988e5c1948bb4eeb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_988e5c1948bb4eeb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_988E5C1948BB4EEB,
        GROUP_NAME,
        "count_rust_android_4_0_200_988e5c1948bb4eeb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_988e5c1948bb4eeb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_988e5c1948bb4eeb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_988e5c1948bb4eeb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_988e5c1948bb4eeb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_988e5c1948bb4eeb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_988e5c1948bb4eeb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_988e5c1948bb4eeb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_988e5c1948bb4eeb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_988e5c1948bb4eeb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_988e5c1948bb4eeb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_988e5c1948bb4eeb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_988e5c1948bb4eeb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_988e5c1948bb4eeb)]
    fn reference_988e5c1948bb4eeb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_988e5c1948bb4eeb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_230e34a55662fde3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_230E34A55662FDE3,
        GROUP_NAME,
        "count_pcre_cfnetwork_0_100_darwin_230e34a55662fde3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_230e34a55662fde3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_230e34a55662fde3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_230e34a55662fde3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_230e34a55662fde3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_230e34a55662fde3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_230e34a55662fde3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_230e34a55662fde3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_230e34a55662fde3)]
    #[bench::space_run(args = (8usize), setup = setup_native_230e34a55662fde3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_230e34a55662fde3)]
    #[bench::alternating(args = (10usize), setup = setup_native_230e34a55662fde3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_230e34a55662fde3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_230e34a55662fde3)]
    fn native_230e34a55662fde3(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_230e34a55662fde3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_230e34a55662fde3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_230E34A55662FDE3,
        GROUP_NAME,
        "count_rust_cfnetwork_0_100_darwin_230e34a55662fde3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_230e34a55662fde3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_230e34a55662fde3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_230e34a55662fde3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_230e34a55662fde3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_230e34a55662fde3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_230e34a55662fde3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_230e34a55662fde3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_230e34a55662fde3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_230e34a55662fde3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_230e34a55662fde3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_230e34a55662fde3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_230e34a55662fde3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_230e34a55662fde3)]
    fn rust_230e34a55662fde3(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_230e34a55662fde3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_230e34a55662fde3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_230E34A55662FDE3,
        GROUP_NAME,
        "count_rust_cfnetwork_0_100_darwin_230e34a55662fde3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_230e34a55662fde3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_230e34a55662fde3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_230e34a55662fde3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_230e34a55662fde3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_230e34a55662fde3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_230e34a55662fde3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_230e34a55662fde3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_230e34a55662fde3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_230e34a55662fde3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_230e34a55662fde3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_230e34a55662fde3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_230e34a55662fde3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_230e34a55662fde3)]
    fn reference_230e34a55662fde3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_230e34a55662fde3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ebc4498a72ca4269(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EBC4498A72CA4269,
        GROUP_NAME,
        "count_pcre_0_2_mix_build_ebc4498a72ca4269"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ebc4498a72ca4269)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ebc4498a72ca4269)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ebc4498a72ca4269)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ebc4498a72ca4269)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ebc4498a72ca4269)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ebc4498a72ca4269)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ebc4498a72ca4269)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ebc4498a72ca4269)]
    #[bench::space_run(args = (8usize), setup = setup_native_ebc4498a72ca4269)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ebc4498a72ca4269)]
    #[bench::alternating(args = (10usize), setup = setup_native_ebc4498a72ca4269)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ebc4498a72ca4269)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ebc4498a72ca4269)]
    fn native_ebc4498a72ca4269(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ebc4498a72ca4269"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ebc4498a72ca4269(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EBC4498A72CA4269,
        GROUP_NAME,
        "count_rust_0_2_mix_build_ebc4498a72ca4269"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ebc4498a72ca4269)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ebc4498a72ca4269)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ebc4498a72ca4269)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ebc4498a72ca4269)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ebc4498a72ca4269)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ebc4498a72ca4269)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ebc4498a72ca4269)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ebc4498a72ca4269)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ebc4498a72ca4269)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ebc4498a72ca4269)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ebc4498a72ca4269)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ebc4498a72ca4269)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ebc4498a72ca4269)]
    fn rust_ebc4498a72ca4269(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ebc4498a72ca4269"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ebc4498a72ca4269(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EBC4498A72CA4269,
        GROUP_NAME,
        "count_rust_0_2_mix_build_ebc4498a72ca4269"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ebc4498a72ca4269)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ebc4498a72ca4269)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ebc4498a72ca4269)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ebc4498a72ca4269)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ebc4498a72ca4269)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ebc4498a72ca4269)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ebc4498a72ca4269)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ebc4498a72ca4269)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ebc4498a72ca4269)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ebc4498a72ca4269)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ebc4498a72ca4269)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ebc4498a72ca4269)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ebc4498a72ca4269)]
    fn reference_ebc4498a72ca4269(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ebc4498a72ca4269"
        );
        std::hint::black_box(result)
    }
    fn setup_native_36676f3cf26047e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_36676F3CF26047E8,
        GROUP_NAME,
        "count_pcre_0_2_mi_mi_36676f3cf26047e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_36676f3cf26047e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_36676f3cf26047e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_36676f3cf26047e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_36676f3cf26047e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_36676f3cf26047e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_36676f3cf26047e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_36676f3cf26047e8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_36676f3cf26047e8)]
    #[bench::space_run(args = (8usize), setup = setup_native_36676f3cf26047e8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_36676f3cf26047e8)]
    #[bench::alternating(args = (10usize), setup = setup_native_36676f3cf26047e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_36676f3cf26047e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_36676f3cf26047e8)]
    fn native_36676f3cf26047e8(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_36676f3cf26047e8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_36676f3cf26047e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_36676F3CF26047E8,
        GROUP_NAME,
        "count_rust_0_2_mi_mi_36676f3cf26047e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_36676f3cf26047e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_36676f3cf26047e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_36676f3cf26047e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_36676f3cf26047e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_36676f3cf26047e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_36676f3cf26047e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_36676f3cf26047e8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_36676f3cf26047e8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_36676f3cf26047e8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_36676f3cf26047e8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_36676f3cf26047e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_36676f3cf26047e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_36676f3cf26047e8)]
    fn rust_36676f3cf26047e8(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_36676f3cf26047e8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_36676f3cf26047e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_36676F3CF26047E8,
        GROUP_NAME,
        "count_rust_0_2_mi_mi_36676f3cf26047e8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_36676f3cf26047e8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_36676f3cf26047e8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_36676f3cf26047e8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_36676f3cf26047e8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_36676f3cf26047e8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_36676f3cf26047e8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_36676f3cf26047e8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_36676f3cf26047e8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_36676f3cf26047e8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_36676f3cf26047e8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_36676f3cf26047e8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_36676f3cf26047e8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_36676f3cf26047e8)]
    fn reference_36676f3cf26047e8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_36676f3cf26047e8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d425ba554d6276a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D425BA554D6276A5,
        GROUP_NAME,
        "count_pcre_0_2_mi_mi_d425ba554d6276a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d425ba554d6276a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d425ba554d6276a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d425ba554d6276a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d425ba554d6276a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d425ba554d6276a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d425ba554d6276a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d425ba554d6276a5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d425ba554d6276a5)]
    #[bench::space_run(args = (8usize), setup = setup_native_d425ba554d6276a5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d425ba554d6276a5)]
    #[bench::alternating(args = (10usize), setup = setup_native_d425ba554d6276a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d425ba554d6276a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d425ba554d6276a5)]
    fn native_d425ba554d6276a5(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d425ba554d6276a5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d425ba554d6276a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D425BA554D6276A5,
        GROUP_NAME,
        "count_rust_0_2_mi_mi_d425ba554d6276a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d425ba554d6276a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d425ba554d6276a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d425ba554d6276a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d425ba554d6276a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d425ba554d6276a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d425ba554d6276a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d425ba554d6276a5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d425ba554d6276a5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d425ba554d6276a5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d425ba554d6276a5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d425ba554d6276a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d425ba554d6276a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d425ba554d6276a5)]
    fn rust_d425ba554d6276a5(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d425ba554d6276a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d425ba554d6276a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D425BA554D6276A5,
        GROUP_NAME,
        "count_rust_0_2_mi_mi_d425ba554d6276a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d425ba554d6276a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d425ba554d6276a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d425ba554d6276a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d425ba554d6276a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d425ba554d6276a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d425ba554d6276a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d425ba554d6276a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d425ba554d6276a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d425ba554d6276a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d425ba554d6276a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d425ba554d6276a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d425ba554d6276a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d425ba554d6276a5)]
    fn reference_d425ba554d6276a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d425ba554d6276a5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_401909b2a014a50d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_401909B2A014A50D,
        GROUP_NAME,
        "count_pcre_0_2_a_z_401909b2a014a50d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_401909b2a014a50d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_401909b2a014a50d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_401909b2a014a50d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_401909b2a014a50d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_401909b2a014a50d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_401909b2a014a50d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_401909b2a014a50d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_401909b2a014a50d)]
    #[bench::space_run(args = (8usize), setup = setup_native_401909b2a014a50d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_401909b2a014a50d)]
    #[bench::alternating(args = (10usize), setup = setup_native_401909b2a014a50d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_401909b2a014a50d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_401909b2a014a50d)]
    fn native_401909b2a014a50d(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_401909b2a014a50d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_401909b2a014a50d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_401909B2A014A50D,
        GROUP_NAME,
        "count_rust_0_2_a_z_401909b2a014a50d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_401909b2a014a50d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_401909b2a014a50d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_401909b2a014a50d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_401909b2a014a50d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_401909b2a014a50d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_401909b2a014a50d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_401909b2a014a50d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_401909b2a014a50d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_401909b2a014a50d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_401909b2a014a50d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_401909b2a014a50d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_401909b2a014a50d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_401909b2a014a50d)]
    fn rust_401909b2a014a50d(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_401909b2a014a50d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_401909b2a014a50d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_401909B2A014A50D,
        GROUP_NAME,
        "count_rust_0_2_a_z_401909b2a014a50d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_401909b2a014a50d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_401909b2a014a50d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_401909b2a014a50d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_401909b2a014a50d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_401909b2a014a50d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_401909b2a014a50d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_401909b2a014a50d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_401909b2a014a50d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_401909b2a014a50d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_401909b2a014a50d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_401909b2a014a50d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_401909b2a014a50d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_401909b2a014a50d)]
    fn reference_401909b2a014a50d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_401909b2a014a50d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cb8a80856148540b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CB8A80856148540B,
        GROUP_NAME,
        "count_pcre_0_2_vv_ivo_cb8a80856148540b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cb8a80856148540b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cb8a80856148540b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cb8a80856148540b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cb8a80856148540b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cb8a80856148540b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cb8a80856148540b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cb8a80856148540b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cb8a80856148540b)]
    #[bench::space_run(args = (8usize), setup = setup_native_cb8a80856148540b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cb8a80856148540b)]
    #[bench::alternating(args = (10usize), setup = setup_native_cb8a80856148540b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cb8a80856148540b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cb8a80856148540b)]
    fn native_cb8a80856148540b(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cb8a80856148540b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cb8a80856148540b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CB8A80856148540B,
        GROUP_NAME,
        "count_rust_0_2_vv_ivo_cb8a80856148540b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cb8a80856148540b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cb8a80856148540b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cb8a80856148540b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cb8a80856148540b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cb8a80856148540b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cb8a80856148540b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cb8a80856148540b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cb8a80856148540b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cb8a80856148540b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cb8a80856148540b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cb8a80856148540b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cb8a80856148540b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cb8a80856148540b)]
    fn rust_cb8a80856148540b(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cb8a80856148540b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cb8a80856148540b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CB8A80856148540B,
        GROUP_NAME,
        "count_rust_0_2_vv_ivo_cb8a80856148540b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cb8a80856148540b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cb8a80856148540b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cb8a80856148540b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cb8a80856148540b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cb8a80856148540b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cb8a80856148540b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cb8a80856148540b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cb8a80856148540b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cb8a80856148540b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cb8a80856148540b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cb8a80856148540b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cb8a80856148540b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cb8a80856148540b)]
    fn reference_cb8a80856148540b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cb8a80856148540b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_56df18508af6e4c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_56DF18508AF6E4C0,
        GROUP_NAME,
        "count_pcre_0_2_ii_buddy_56df18508af6e4c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_56df18508af6e4c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_56df18508af6e4c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_56df18508af6e4c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_56df18508af6e4c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_56df18508af6e4c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_56df18508af6e4c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_56df18508af6e4c0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_56df18508af6e4c0)]
    #[bench::space_run(args = (8usize), setup = setup_native_56df18508af6e4c0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_56df18508af6e4c0)]
    #[bench::alternating(args = (10usize), setup = setup_native_56df18508af6e4c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_56df18508af6e4c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_56df18508af6e4c0)]
    fn native_56df18508af6e4c0(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_56df18508af6e4c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_56df18508af6e4c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_56DF18508AF6E4C0,
        GROUP_NAME,
        "count_rust_0_2_ii_buddy_56df18508af6e4c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_56df18508af6e4c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_56df18508af6e4c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_56df18508af6e4c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_56df18508af6e4c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_56df18508af6e4c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_56df18508af6e4c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_56df18508af6e4c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_56df18508af6e4c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_56df18508af6e4c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_56df18508af6e4c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_56df18508af6e4c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_56df18508af6e4c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_56df18508af6e4c0)]
    fn rust_56df18508af6e4c0(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_56df18508af6e4c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_56df18508af6e4c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_56DF18508AF6E4C0,
        GROUP_NAME,
        "count_rust_0_2_ii_buddy_56df18508af6e4c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_56df18508af6e4c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_56df18508af6e4c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_56df18508af6e4c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_56df18508af6e4c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_56df18508af6e4c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_56df18508af6e4c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_56df18508af6e4c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_56df18508af6e4c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_56df18508af6e4c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_56df18508af6e4c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_56df18508af6e4c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_56df18508af6e4c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_56df18508af6e4c0)]
    fn reference_56df18508af6e4c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_56df18508af6e4c0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_182cdfa81935ce5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_182CDFA81935CE5F,
        GROUP_NAME,
        "count_pcre_0_2_bb_q_182cdfa81935ce5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_182cdfa81935ce5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_182cdfa81935ce5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_182cdfa81935ce5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_182cdfa81935ce5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_182cdfa81935ce5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_182cdfa81935ce5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_182cdfa81935ce5f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_182cdfa81935ce5f)]
    #[bench::space_run(args = (8usize), setup = setup_native_182cdfa81935ce5f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_182cdfa81935ce5f)]
    #[bench::alternating(args = (10usize), setup = setup_native_182cdfa81935ce5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_182cdfa81935ce5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_182cdfa81935ce5f)]
    fn native_182cdfa81935ce5f(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_182cdfa81935ce5f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_182cdfa81935ce5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_182CDFA81935CE5F,
        GROUP_NAME,
        "count_rust_0_2_bb_q_182cdfa81935ce5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_182cdfa81935ce5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_182cdfa81935ce5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_182cdfa81935ce5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_182cdfa81935ce5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_182cdfa81935ce5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_182cdfa81935ce5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_182cdfa81935ce5f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_182cdfa81935ce5f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_182cdfa81935ce5f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_182cdfa81935ce5f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_182cdfa81935ce5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_182cdfa81935ce5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_182cdfa81935ce5f)]
    fn rust_182cdfa81935ce5f(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_182cdfa81935ce5f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_182cdfa81935ce5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_182CDFA81935CE5F,
        GROUP_NAME,
        "count_rust_0_2_bb_q_182cdfa81935ce5f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_182cdfa81935ce5f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_182cdfa81935ce5f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_182cdfa81935ce5f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_182cdfa81935ce5f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_182cdfa81935ce5f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_182cdfa81935ce5f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_182cdfa81935ce5f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_182cdfa81935ce5f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_182cdfa81935ce5f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_182cdfa81935ce5f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_182cdfa81935ce5f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_182cdfa81935ce5f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_182cdfa81935ce5f)]
    fn reference_182cdfa81935ce5f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_182cdfa81935ce5f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_829c3d49a74daf33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_829C3D49A74DAF33,
        GROUP_NAME,
        "count_pcre_0_2_blrq_c_829c3d49a74daf33"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_829c3d49a74daf33)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_829c3d49a74daf33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_829c3d49a74daf33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_829c3d49a74daf33)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_829c3d49a74daf33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_829c3d49a74daf33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_829c3d49a74daf33)]
    #[bench::zero_run(args = (7usize), setup = setup_native_829c3d49a74daf33)]
    #[bench::space_run(args = (8usize), setup = setup_native_829c3d49a74daf33)]
    #[bench::newline_run(args = (9usize), setup = setup_native_829c3d49a74daf33)]
    #[bench::alternating(args = (10usize), setup = setup_native_829c3d49a74daf33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_829c3d49a74daf33)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_829c3d49a74daf33)]
    fn native_829c3d49a74daf33(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_829c3d49a74daf33"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_829c3d49a74daf33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_829C3D49A74DAF33,
        GROUP_NAME,
        "count_rust_0_2_blrq_c_829c3d49a74daf33"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_829c3d49a74daf33)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_829c3d49a74daf33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_829c3d49a74daf33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_829c3d49a74daf33)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_829c3d49a74daf33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_829c3d49a74daf33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_829c3d49a74daf33)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_829c3d49a74daf33)]
    #[bench::space_run(args = (8usize), setup = setup_rust_829c3d49a74daf33)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_829c3d49a74daf33)]
    #[bench::alternating(args = (10usize), setup = setup_rust_829c3d49a74daf33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_829c3d49a74daf33)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_829c3d49a74daf33)]
    fn rust_829c3d49a74daf33(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_829c3d49a74daf33"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_829c3d49a74daf33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_829C3D49A74DAF33,
        GROUP_NAME,
        "count_rust_0_2_blrq_c_829c3d49a74daf33"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_829c3d49a74daf33)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_829c3d49a74daf33)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_829c3d49a74daf33)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_829c3d49a74daf33)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_829c3d49a74daf33)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_829c3d49a74daf33)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_829c3d49a74daf33)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_829c3d49a74daf33)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_829c3d49a74daf33)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_829c3d49a74daf33)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_829c3d49a74daf33)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_829c3d49a74daf33)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_829c3d49a74daf33)]
    fn reference_829c3d49a74daf33(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_829c3d49a74daf33"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2b43b3f1168c1b9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2B43B3F1168C1B9A,
        GROUP_NAME,
        "count_pcre_0_2_1_30_2b43b3f1168c1b9a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2b43b3f1168c1b9a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2b43b3f1168c1b9a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2b43b3f1168c1b9a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2b43b3f1168c1b9a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2b43b3f1168c1b9a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2b43b3f1168c1b9a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2b43b3f1168c1b9a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2b43b3f1168c1b9a)]
    #[bench::space_run(args = (8usize), setup = setup_native_2b43b3f1168c1b9a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2b43b3f1168c1b9a)]
    #[bench::alternating(args = (10usize), setup = setup_native_2b43b3f1168c1b9a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2b43b3f1168c1b9a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2b43b3f1168c1b9a)]
    fn native_2b43b3f1168c1b9a(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2b43b3f1168c1b9a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2b43b3f1168c1b9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2B43B3F1168C1B9A,
        GROUP_NAME,
        "count_rust_0_2_1_30_2b43b3f1168c1b9a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2b43b3f1168c1b9a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2b43b3f1168c1b9a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2b43b3f1168c1b9a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2b43b3f1168c1b9a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2b43b3f1168c1b9a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2b43b3f1168c1b9a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2b43b3f1168c1b9a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2b43b3f1168c1b9a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2b43b3f1168c1b9a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2b43b3f1168c1b9a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2b43b3f1168c1b9a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2b43b3f1168c1b9a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2b43b3f1168c1b9a)]
    fn rust_2b43b3f1168c1b9a(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2b43b3f1168c1b9a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2b43b3f1168c1b9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2B43B3F1168C1B9A,
        GROUP_NAME,
        "count_rust_0_2_1_30_2b43b3f1168c1b9a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2b43b3f1168c1b9a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2b43b3f1168c1b9a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2b43b3f1168c1b9a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2b43b3f1168c1b9a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2b43b3f1168c1b9a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2b43b3f1168c1b9a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2b43b3f1168c1b9a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2b43b3f1168c1b9a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2b43b3f1168c1b9a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2b43b3f1168c1b9a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2b43b3f1168c1b9a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2b43b3f1168c1b9a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2b43b3f1168c1b9a)]
    fn reference_2b43b3f1168c1b9a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2b43b3f1168c1b9a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5f56c628fd8f922f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5F56C628FD8F922F,
        GROUP_NAME,
        "count_pcre_0_2_sharp_1_5f56c628fd8f922f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5f56c628fd8f922f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5f56c628fd8f922f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5f56c628fd8f922f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5f56c628fd8f922f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5f56c628fd8f922f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5f56c628fd8f922f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5f56c628fd8f922f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5f56c628fd8f922f)]
    #[bench::space_run(args = (8usize), setup = setup_native_5f56c628fd8f922f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5f56c628fd8f922f)]
    #[bench::alternating(args = (10usize), setup = setup_native_5f56c628fd8f922f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5f56c628fd8f922f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5f56c628fd8f922f)]
    fn native_5f56c628fd8f922f(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5f56c628fd8f922f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5f56c628fd8f922f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5F56C628FD8F922F,
        GROUP_NAME,
        "count_rust_0_2_sharp_1_5f56c628fd8f922f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5f56c628fd8f922f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5f56c628fd8f922f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5f56c628fd8f922f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5f56c628fd8f922f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5f56c628fd8f922f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5f56c628fd8f922f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5f56c628fd8f922f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5f56c628fd8f922f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5f56c628fd8f922f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5f56c628fd8f922f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5f56c628fd8f922f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5f56c628fd8f922f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5f56c628fd8f922f)]
    fn rust_5f56c628fd8f922f(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5f56c628fd8f922f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f56c628fd8f922f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F56C628FD8F922F,
        GROUP_NAME,
        "count_rust_0_2_sharp_1_5f56c628fd8f922f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f56c628fd8f922f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f56c628fd8f922f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f56c628fd8f922f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f56c628fd8f922f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f56c628fd8f922f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f56c628fd8f922f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f56c628fd8f922f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f56c628fd8f922f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f56c628fd8f922f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f56c628fd8f922f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f56c628fd8f922f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f56c628fd8f922f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f56c628fd8f922f)]
    fn reference_5f56c628fd8f922f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f56c628fd8f922f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8adc81fe03a1f4e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8ADC81FE03A1F4E0,
        GROUP_NAME,
        "count_pcre_0_2_tecno_1_8adc81fe03a1f4e0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8adc81fe03a1f4e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8adc81fe03a1f4e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8adc81fe03a1f4e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8adc81fe03a1f4e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8adc81fe03a1f4e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8adc81fe03a1f4e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8adc81fe03a1f4e0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8adc81fe03a1f4e0)]
    #[bench::space_run(args = (8usize), setup = setup_native_8adc81fe03a1f4e0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8adc81fe03a1f4e0)]
    #[bench::alternating(args = (10usize), setup = setup_native_8adc81fe03a1f4e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8adc81fe03a1f4e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8adc81fe03a1f4e0)]
    fn native_8adc81fe03a1f4e0(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8adc81fe03a1f4e0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8adc81fe03a1f4e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8ADC81FE03A1F4E0,
        GROUP_NAME,
        "count_rust_0_2_tecno_1_8adc81fe03a1f4e0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8adc81fe03a1f4e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8adc81fe03a1f4e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8adc81fe03a1f4e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8adc81fe03a1f4e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8adc81fe03a1f4e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8adc81fe03a1f4e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8adc81fe03a1f4e0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8adc81fe03a1f4e0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8adc81fe03a1f4e0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8adc81fe03a1f4e0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8adc81fe03a1f4e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8adc81fe03a1f4e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8adc81fe03a1f4e0)]
    fn rust_8adc81fe03a1f4e0(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8adc81fe03a1f4e0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8adc81fe03a1f4e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8ADC81FE03A1F4E0,
        GROUP_NAME,
        "count_rust_0_2_tecno_1_8adc81fe03a1f4e0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8adc81fe03a1f4e0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8adc81fe03a1f4e0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8adc81fe03a1f4e0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8adc81fe03a1f4e0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8adc81fe03a1f4e0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8adc81fe03a1f4e0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8adc81fe03a1f4e0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8adc81fe03a1f4e0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8adc81fe03a1f4e0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8adc81fe03a1f4e0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8adc81fe03a1f4e0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8adc81fe03a1f4e0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8adc81fe03a1f4e0)]
    fn reference_8adc81fe03a1f4e0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8adc81fe03a1f4e0"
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
                criterion::BenchmarkId::new(RUST_C6AD58C2413687F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c6ad58c2413687f5(regime);
                    bencher.iter(|| rust_c6ad58c2413687f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C6AD58C2413687F5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c6ad58c2413687f5(regime);
                    bencher.iter(|| reference_c6ad58c2413687f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EA009F8692316702.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ea009f8692316702(regime);
                    bencher.iter(|| rust_ea009f8692316702(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EA009F8692316702.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ea009f8692316702(regime);
                    bencher.iter(|| reference_ea009f8692316702(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9EE5DB40864160F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9ee5db40864160f(regime);
                    bencher.iter(|| rust_e9ee5db40864160f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9EE5DB40864160F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9ee5db40864160f(regime);
                    bencher.iter(|| reference_e9ee5db40864160f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1CF41127199C688B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1cf41127199c688b(regime);
                    bencher.iter(|| rust_1cf41127199c688b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1CF41127199C688B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1cf41127199c688b(regime);
                    bencher.iter(|| reference_1cf41127199c688b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3363C83F6225C336.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3363c83f6225c336(regime);
                    bencher.iter(|| rust_3363c83f6225c336(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3363C83F6225C336.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3363c83f6225c336(regime);
                    bencher.iter(|| reference_3363c83f6225c336(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_907604227BE5EB82.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_907604227be5eb82(regime);
                    bencher.iter(|| rust_907604227be5eb82(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_907604227BE5EB82.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_907604227be5eb82(regime);
                    bencher.iter(|| reference_907604227be5eb82(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D53344470796D68C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d53344470796d68c(regime);
                    bencher.iter(|| rust_d53344470796d68c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D53344470796D68C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d53344470796d68c(regime);
                    bencher.iter(|| reference_d53344470796d68c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D834352DAB0AB619.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d834352dab0ab619(regime);
                    bencher.iter(|| rust_d834352dab0ab619(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D834352DAB0AB619.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d834352dab0ab619(regime);
                    bencher.iter(|| reference_d834352dab0ab619(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BEB3698CFC0011A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_beb3698cfc0011a7(regime);
                    bencher.iter(|| rust_beb3698cfc0011a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BEB3698CFC0011A7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_beb3698cfc0011a7(regime);
                    bencher.iter(|| reference_beb3698cfc0011a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_173BBE1E52FBB5B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_173bbe1e52fbb5b4(regime);
                    bencher.iter(|| rust_173bbe1e52fbb5b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_173BBE1E52FBB5B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_173bbe1e52fbb5b4(regime);
                    bencher.iter(|| reference_173bbe1e52fbb5b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C15C1A90DFD40BBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c15c1a90dfd40bbd(regime);
                    bencher.iter(|| rust_c15c1a90dfd40bbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C15C1A90DFD40BBD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c15c1a90dfd40bbd(regime);
                    bencher.iter(|| reference_c15c1a90dfd40bbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3C06AB04EE5ED93E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3c06ab04ee5ed93e(regime);
                    bencher.iter(|| native_3c06ab04ee5ed93e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3C06AB04EE5ED93E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3c06ab04ee5ed93e(regime);
                    bencher.iter(|| rust_3c06ab04ee5ed93e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3C06AB04EE5ED93E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3c06ab04ee5ed93e(regime);
                    bencher.iter(|| reference_3c06ab04ee5ed93e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2E5D14D747FC8578.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2e5d14d747fc8578(regime);
                    bencher.iter(|| native_2e5d14d747fc8578(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2E5D14D747FC8578.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2e5d14d747fc8578(regime);
                    bencher.iter(|| rust_2e5d14d747fc8578(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2E5D14D747FC8578.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2e5d14d747fc8578(regime);
                    bencher.iter(|| reference_2e5d14d747fc8578(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_832E4B2CFE16E51E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_832e4b2cfe16e51e(regime);
                    bencher.iter(|| native_832e4b2cfe16e51e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_832E4B2CFE16E51E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_832e4b2cfe16e51e(regime);
                    bencher.iter(|| rust_832e4b2cfe16e51e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_832E4B2CFE16E51E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_832e4b2cfe16e51e(regime);
                    bencher.iter(|| reference_832e4b2cfe16e51e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BAC9AB4CA0738596.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bac9ab4ca0738596(regime);
                    bencher.iter(|| native_bac9ab4ca0738596(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BAC9AB4CA0738596.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bac9ab4ca0738596(regime);
                    bencher.iter(|| rust_bac9ab4ca0738596(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BAC9AB4CA0738596.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bac9ab4ca0738596(regime);
                    bencher.iter(|| reference_bac9ab4ca0738596(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E7529165025016DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e7529165025016dd(regime);
                    bencher.iter(|| native_e7529165025016dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E7529165025016DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e7529165025016dd(regime);
                    bencher.iter(|| rust_e7529165025016dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E7529165025016DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e7529165025016dd(regime);
                    bencher.iter(|| reference_e7529165025016dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3B8ADB46D433C427.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3b8adb46d433c427(regime);
                    bencher.iter(|| native_3b8adb46d433c427(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3B8ADB46D433C427.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3b8adb46d433c427(regime);
                    bencher.iter(|| rust_3b8adb46d433c427(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3B8ADB46D433C427.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3b8adb46d433c427(regime);
                    bencher.iter(|| reference_3b8adb46d433c427(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_01482CDB972E4CDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_01482cdb972e4cdf(regime);
                    bencher.iter(|| native_01482cdb972e4cdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_01482CDB972E4CDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_01482cdb972e4cdf(regime);
                    bencher.iter(|| rust_01482cdb972e4cdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_01482CDB972E4CDF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_01482cdb972e4cdf(regime);
                    bencher.iter(|| reference_01482cdb972e4cdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8ABFA47F0B080459.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8abfa47f0b080459(regime);
                    bencher.iter(|| native_8abfa47f0b080459(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8ABFA47F0B080459.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8abfa47f0b080459(regime);
                    bencher.iter(|| rust_8abfa47f0b080459(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8ABFA47F0B080459.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8abfa47f0b080459(regime);
                    bencher.iter(|| reference_8abfa47f0b080459(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_988E5C1948BB4EEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_988e5c1948bb4eeb(regime);
                    bencher.iter(|| native_988e5c1948bb4eeb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_988E5C1948BB4EEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_988e5c1948bb4eeb(regime);
                    bencher.iter(|| rust_988e5c1948bb4eeb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_988E5C1948BB4EEB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_988e5c1948bb4eeb(regime);
                    bencher.iter(|| reference_988e5c1948bb4eeb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_230E34A55662FDE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_230e34a55662fde3(regime);
                    bencher.iter(|| native_230e34a55662fde3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_230E34A55662FDE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_230e34a55662fde3(regime);
                    bencher.iter(|| rust_230e34a55662fde3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_230E34A55662FDE3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_230e34a55662fde3(regime);
                    bencher.iter(|| reference_230e34a55662fde3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EBC4498A72CA4269.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ebc4498a72ca4269(regime);
                    bencher.iter(|| native_ebc4498a72ca4269(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EBC4498A72CA4269.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ebc4498a72ca4269(regime);
                    bencher.iter(|| rust_ebc4498a72ca4269(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EBC4498A72CA4269.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ebc4498a72ca4269(regime);
                    bencher.iter(|| reference_ebc4498a72ca4269(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_36676F3CF26047E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_36676f3cf26047e8(regime);
                    bencher.iter(|| native_36676f3cf26047e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_36676F3CF26047E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_36676f3cf26047e8(regime);
                    bencher.iter(|| rust_36676f3cf26047e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_36676F3CF26047E8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_36676f3cf26047e8(regime);
                    bencher.iter(|| reference_36676f3cf26047e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D425BA554D6276A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d425ba554d6276a5(regime);
                    bencher.iter(|| native_d425ba554d6276a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D425BA554D6276A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d425ba554d6276a5(regime);
                    bencher.iter(|| rust_d425ba554d6276a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D425BA554D6276A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d425ba554d6276a5(regime);
                    bencher.iter(|| reference_d425ba554d6276a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_401909B2A014A50D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_401909b2a014a50d(regime);
                    bencher.iter(|| native_401909b2a014a50d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_401909B2A014A50D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_401909b2a014a50d(regime);
                    bencher.iter(|| rust_401909b2a014a50d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_401909B2A014A50D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_401909b2a014a50d(regime);
                    bencher.iter(|| reference_401909b2a014a50d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CB8A80856148540B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cb8a80856148540b(regime);
                    bencher.iter(|| native_cb8a80856148540b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CB8A80856148540B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cb8a80856148540b(regime);
                    bencher.iter(|| rust_cb8a80856148540b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CB8A80856148540B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cb8a80856148540b(regime);
                    bencher.iter(|| reference_cb8a80856148540b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_56DF18508AF6E4C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_56df18508af6e4c0(regime);
                    bencher.iter(|| native_56df18508af6e4c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_56DF18508AF6E4C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_56df18508af6e4c0(regime);
                    bencher.iter(|| rust_56df18508af6e4c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_56DF18508AF6E4C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_56df18508af6e4c0(regime);
                    bencher.iter(|| reference_56df18508af6e4c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_182CDFA81935CE5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_182cdfa81935ce5f(regime);
                    bencher.iter(|| native_182cdfa81935ce5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_182CDFA81935CE5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_182cdfa81935ce5f(regime);
                    bencher.iter(|| rust_182cdfa81935ce5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_182CDFA81935CE5F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_182cdfa81935ce5f(regime);
                    bencher.iter(|| reference_182cdfa81935ce5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_829C3D49A74DAF33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_829c3d49a74daf33(regime);
                    bencher.iter(|| native_829c3d49a74daf33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_829C3D49A74DAF33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_829c3d49a74daf33(regime);
                    bencher.iter(|| rust_829c3d49a74daf33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_829C3D49A74DAF33.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_829c3d49a74daf33(regime);
                    bencher.iter(|| reference_829c3d49a74daf33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2B43B3F1168C1B9A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2b43b3f1168c1b9a(regime);
                    bencher.iter(|| native_2b43b3f1168c1b9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2B43B3F1168C1B9A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2b43b3f1168c1b9a(regime);
                    bencher.iter(|| rust_2b43b3f1168c1b9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2B43B3F1168C1B9A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2b43b3f1168c1b9a(regime);
                    bencher.iter(|| reference_2b43b3f1168c1b9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5F56C628FD8F922F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5f56c628fd8f922f(regime);
                    bencher.iter(|| native_5f56c628fd8f922f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5F56C628FD8F922F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5f56c628fd8f922f(regime);
                    bencher.iter(|| rust_5f56c628fd8f922f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F56C628FD8F922F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f56c628fd8f922f(regime);
                    bencher.iter(|| reference_5f56c628fd8f922f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8ADC81FE03A1F4E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8adc81fe03a1f4e0(regime);
                    bencher.iter(|| native_8adc81fe03a1f4e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8ADC81FE03A1F4E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8adc81fe03a1f4e0(regime);
                    bencher.iter(|| rust_8adc81fe03a1f4e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8ADC81FE03A1F4E0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8adc81fe03a1f4e0(regime);
                    bencher.iter(|| reference_8adc81fe03a1f4e0(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_C6AD58C2413687F5 , REFERENCE_C6AD58C2413687F5 , RUST_EA009F8692316702 , REFERENCE_EA009F8692316702 , RUST_E9EE5DB40864160F , REFERENCE_E9EE5DB40864160F , RUST_1CF41127199C688B , REFERENCE_1CF41127199C688B , RUST_3363C83F6225C336 , REFERENCE_3363C83F6225C336 , RUST_907604227BE5EB82 , REFERENCE_907604227BE5EB82 , RUST_D53344470796D68C , REFERENCE_D53344470796D68C , RUST_D834352DAB0AB619 , REFERENCE_D834352DAB0AB619 , RUST_BEB3698CFC0011A7 , REFERENCE_BEB3698CFC0011A7 , RUST_173BBE1E52FBB5B4 , REFERENCE_173BBE1E52FBB5B4 , RUST_C15C1A90DFD40BBD , REFERENCE_C15C1A90DFD40BBD , NATIVE_3C06AB04EE5ED93E , RUST_3C06AB04EE5ED93E , REFERENCE_3C06AB04EE5ED93E , NATIVE_2E5D14D747FC8578 , RUST_2E5D14D747FC8578 , REFERENCE_2E5D14D747FC8578 , NATIVE_832E4B2CFE16E51E , RUST_832E4B2CFE16E51E , REFERENCE_832E4B2CFE16E51E , NATIVE_BAC9AB4CA0738596 , RUST_BAC9AB4CA0738596 , REFERENCE_BAC9AB4CA0738596 , NATIVE_E7529165025016DD , RUST_E7529165025016DD , REFERENCE_E7529165025016DD , NATIVE_3B8ADB46D433C427 , RUST_3B8ADB46D433C427 , REFERENCE_3B8ADB46D433C427 , NATIVE_01482CDB972E4CDF , RUST_01482CDB972E4CDF , REFERENCE_01482CDB972E4CDF , NATIVE_8ABFA47F0B080459 , RUST_8ABFA47F0B080459 , REFERENCE_8ABFA47F0B080459 , NATIVE_988E5C1948BB4EEB , RUST_988E5C1948BB4EEB , REFERENCE_988E5C1948BB4EEB , NATIVE_230E34A55662FDE3 , RUST_230E34A55662FDE3 , REFERENCE_230E34A55662FDE3 , NATIVE_EBC4498A72CA4269 , RUST_EBC4498A72CA4269 , REFERENCE_EBC4498A72CA4269 , NATIVE_36676F3CF26047E8 , RUST_36676F3CF26047E8 , REFERENCE_36676F3CF26047E8 , NATIVE_D425BA554D6276A5 , RUST_D425BA554D6276A5 , REFERENCE_D425BA554D6276A5 , NATIVE_401909B2A014A50D , RUST_401909B2A014A50D , REFERENCE_401909B2A014A50D , NATIVE_CB8A80856148540B , RUST_CB8A80856148540B , REFERENCE_CB8A80856148540B , NATIVE_56DF18508AF6E4C0 , RUST_56DF18508AF6E4C0 , REFERENCE_56DF18508AF6E4C0 , NATIVE_182CDFA81935CE5F , RUST_182CDFA81935CE5F , REFERENCE_182CDFA81935CE5F , NATIVE_829C3D49A74DAF33 , RUST_829C3D49A74DAF33 , REFERENCE_829C3D49A74DAF33 , NATIVE_2B43B3F1168C1B9A , RUST_2B43B3F1168C1B9A , REFERENCE_2B43B3F1168C1B9A , NATIVE_5F56C628FD8F922F , RUST_5F56C628FD8F922F , REFERENCE_5F56C628FD8F922F , NATIVE_8ADC81FE03A1F4E0 , RUST_8ADC81FE03A1F4E0 , REFERENCE_8ADC81FE03A1F4E0] , } , } ,);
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
