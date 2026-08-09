//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_anchored_001";
regexity::regex!(
    Native0,
    "^(\\d{4}-\\d{2}-\\d{2}\\s\\d{2}:\\d{2}:\\d{2})\\s(.*)$",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^(\\d{4}-\\d{2}-\\d{2}\\s\\d{2}:\\d{2}:\\d{2})\\s(.*)$",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^(\\d{4}-\\d\\d-\\d\\d \\d\\d:\\d\\d:\\d\\d)",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^(\\d{4}-\\d\\d-\\d\\d \\d\\d:\\d\\d:\\d\\d)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^(.*?\\x0d?\\x0a\\x0d?\\x0a)", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^(.*?\\x0d?\\x0a\\x0d?\\x0a)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^(?<prefix>[a-zA-Z0-9_]*\\()(?<collation>_[a-zA-Z0-9]+)\\\\'(?<args>.*)\\\\'\\)$",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^(?<prefix>[a-zA-Z0-9_]*\\()(?<collation>_[a-zA-Z0-9]+)\\\\'(?<args>.*)\\\\'\\)$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^([a-z:]*url)\\(\\s*['\"]?([^'\"\\)]*)['\"]?\\s*\\)?",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^([a-z:]*url)\\(\\s*['\"]?([^'\"\\)]*)['\"]?\\s*\\)?",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^(\\S*\\s{1,2}\\d{1,2}\\s\\d\\d:\\d\\d:\\d\\d)",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^(\\S*\\s{1,2}\\d{1,2}\\s\\d\\d:\\d\\d:\\d\\d)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^(\\S*[^`'\".,!?:;)\\]}>])([`'\".,!?:;)\\]}>]+)$",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "^(\\S*[^`'\".,!?:;)\\]}>])([`'\".,!?:;)\\]}>]+)$",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^(\\S*/(\\S+))", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^(\\S*/(\\S+))", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^(\\s*SELECT)", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^(\\s*SELECT)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^(\\s*Copyright.+)", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^(\\s*Copyright.+)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^(\\s*===.*CoffeeScript)", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^(\\s*===.*CoffeeScript)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^(\\s*\\/\\*\\*?)", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^(\\s*\\/\\*\\*?)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^((\\w:)?[^:]+):(\\d+)", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^((\\w:)?[^:]+):(\\d+)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^((?:.\\:)?[^:]+):(\\d+)", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^((?:.\\:)?[^:]+):(\\d+)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^(-?[a-zA-Z-]+):(.*)$", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^(-?[a-zA-Z-]+):(.*)$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^((?:var)?char)\\((\\d+)\\)", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^((?:var)?char)\\((\\d+)\\)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^([^\\#]\\S+)\\s+([A-Za-z\\.\\-\\*]+)\\s*",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "^([^\\#]\\S+)\\s+([A-Za-z\\.\\-\\*]+)\\s*",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^(... ... +\\d{1,2} +\\d{1,2}:\\d{1,2}:\\d{1,2} \\d+) (\\d+) ([^ ]+) ",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^(... ... +\\d{1,2} +\\d{1,2}:\\d{1,2}:\\d{1,2} \\d+) (\\d+) ([^ ]+) ",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^(\\d\\.)(\\d+)\\..*$", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^(\\d\\.)(\\d+)\\..*$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^(m(\\d{6}_?\\d{6})\\D.*?)\\.php$",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^(m(\\d{6}_?\\d{6})\\D.*?)\\.php$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^(=cut\\b.*$)", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^(=cut\\b.*$)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^(-[Vv].*)-(\\d.*)", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^(-[Vv].*)-(\\d.*)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^(T\\d+)\\.\\d+$", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^(T\\d+)\\.\\d+$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^(lang\\s+\\S+\\s+\\S+)-", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^(lang\\s+\\S+\\s+\\S+)-", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^(CREATE TABLE \\w+ \\()", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^(CREATE TABLE \\w+ \\()", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^(Revision history for Perl extension \\S+\\n\\n)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^(Revision history for Perl extension \\S+\\n\\n)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^(\\[\\d+-...-\\d+ \\d+:\\d+:\\d+\\]) PHP (.*)$",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^(\\[\\d+-...-\\d+ \\d+:\\d+:\\d+\\]) PHP (.*)$",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^(\\[\\d+/.../\\d+:\\d+:\\d+:\\d+\\]) ",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^(\\[\\d+/.../\\d+:\\d+:\\d+:\\d+\\]) ",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^(PERL = .*)", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^(PERL = .*)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^(FULLPERL = .*)", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^(FULLPERL = .*)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^(Message-ID:\\s*).*\\n", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^(Message-ID:\\s*).*\\n", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^(<[^>]*>).*", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^(<[^>]*>).*", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 10017usize,
        id: "aeb83fb1cbcb4a0d",
        pattern: "^(\\d{4}-\\d{2}-\\d{2}\\s\\d{2}:\\d{2}:\\d{2})\\s(.*)$",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/mod_exim.c",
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
        index: 10016usize,
        id: "3b6ce5c5f338c8fa",
        pattern: "^(\\d{4}-\\d\\d-\\d\\d \\d\\d:\\d\\d:\\d\\d)",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-archimport.perl",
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
        index: 8898usize,
        id: "dbae24825d22e337",
        pattern: "^(.*?\\x0d?\\x0a\\x0d?\\x0a)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/HTTP/Tinyish/Base.pm",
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
        index: 9370usize,
        id: "6310af6c9d1a20ef",
        pattern: "^(?<prefix>[a-zA-Z0-9_]*\\()(?<collation>_[a-zA-Z0-9]+)\\\\'(?<args>.*)\\\\'\\)$",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Database/Schema/MysqlSchemaDialect.php",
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
        index: 9832usize,
        id: "b8b0df15260f75c4",
        pattern: "^([a-z:]*url)\\(\\s*['\"]?([^'\"\\)]*)['\"]?\\s*\\)?",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_washtml.php",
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
        index: 9916usize,
        id: "fc558216e074ca11",
        pattern: "^(\\S*\\s{1,2}\\d{1,2}\\s\\d\\d:\\d\\d:\\d\\d)",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/mod_syslog.c",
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
        index: 9915usize,
        id: "8d4b3dd3e467047f",
        pattern: "^(\\S*[^`'\".,!?:;)\\]}>])([`'\".,!?:;)\\]}>]+)$",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/ccze-wordcolor.c",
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
        index: 9913usize,
        id: "e093433e978d0c89",
        pattern: "^(\\S*/(\\S+))",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/installman",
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
        index: 10056usize,
        id: "1a4e2976fe7e9c6b",
        pattern: "^(\\s*SELECT)",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Server/Status/Monitor.php",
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
        index: 10055usize,
        id: "92b0243c09913c85",
        pattern: "^(\\s*Copyright.+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/fluent/fluentd/blob/ed864f0e8dfae73a276d7f563cc3bb22f0a39df7/lib/fluent/command/plugin_generator.rb",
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
        index: 10054usize,
        id: "86eee875594b6d65",
        pattern: "^(\\s*===.*CoffeeScript)",
        engine: "Ruby Onigmo",
        url: "https://github.com/sinatra/sinatra/blob/cb22afd7902b566b6eaba6c4ea89739494a65d12/Rakefile",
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
        index: 10060usize,
        id: "39c5595f42a949d1",
        pattern: "^(\\s*\\/\\*\\*?)",
        engine: "PHP PCRE2",
        url: "https://github.com/squizlabs/PHP_CodeSniffer/blob/c6c65ca0dc8608ba87631523b97b2f8d5351a854/src/Standards/Squiz/Sniffs/Commenting/BlockCommentSniff.php",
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
        index: 8815usize,
        id: "29a78d95f85278c4",
        pattern: "^((\\w:)?[^:]+):(\\d+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/chef/chef/blob/7660208e142a6c48eaee90b27a19e4f88624bee0/lib/chef/formatters/error_inspectors/resource_failure_inspector.rb",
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
        index: 8767usize,
        id: "3ef823069ef3e37a",
        pattern: "^((?:.\\:)?[^:]+):(\\d+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/chef/chef/blob/7660208e142a6c48eaee90b27a19e4f88624bee0/lib/chef/formatters/error_inspectors/compile_error_inspector.rb",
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
        index: 8829usize,
        id: "c343534270b95ea1",
        pattern: "^(-?[a-zA-Z-]+):(.*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/actions/mail/search.php",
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
        index: 8781usize,
        id: "ad164ca8e55681a7",
        pattern: "^((?:var)?char)\\((\\d+)\\)",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/libs/Zend/Db/Adapter/Pdo/Mysql.php",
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
        index: 9803usize,
        id: "dd139da23af371fd",
        pattern: "^([^\\#]\\S+)\\s+([A-Za-z\\.\\-\\*]+)\\s*",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/AlignIO/selex.pm",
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
        index: 8957usize,
        id: "a2a3f5984dc51d2b",
        pattern: "^(... ... +\\d{1,2} +\\d{1,2}:\\d{1,2}:\\d{1,2} \\d+) (\\d+) ([^ ]+) ",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/mod_xferlog.c",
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
        index: 9995usize,
        id: "d08e1a9d73cebc9e",
        pattern: "^(\\d\\.)(\\d+)\\..*$",
        engine: "Ruby Onigmo",
        url: "https://github.com/sinatra/sinatra/blob/cb22afd7902b566b6eaba6c4ea89739494a65d12/Rakefile",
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
        index: 10225usize,
        id: "4ddb77bf52b3c565",
        pattern: "^(m(\\d{6}_?\\d{6})\\D.*?)\\.php$",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/console/controllers/BaseMigrateController.php",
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
        index: 8986usize,
        id: "637dc2b6a3bc4fa7",
        pattern: "^(=cut\\b.*$)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/bscan/PerlNavigator/blob/60360a31913316f58e196e8986dcc1447415d6cf/server/perl.tmLanguage.json",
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
        index: 8832usize,
        id: "fb92dac89227219f",
        pattern: "^(-[Vv].*)-(\\d.*)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/CPAN/DistnameInfo.pm",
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
        index: 9604usize,
        id: "81c318afc18e8ccc",
        pattern: "^(T\\d+)\\.\\d+$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/View/Elements/dashboard/Widgets/Attack.ctp",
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
        index: 10217usize,
        id: "364bd49b38c536b9",
        pattern: "^(lang\\s+\\S+\\s+\\S+)-",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/build/describe-to-po-file",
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
        index: 9536usize,
        id: "476901f07a0dff32",
        pattern: "^(CREATE TABLE \\w+ \\()",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/DB/Schema/Sqlite.pm",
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
        index: 9590usize,
        id: "c8de55505cdf0f10",
        pattern: "^(Revision history for Perl extension \\S+\\n\\n)",
        engine: "Perl Regexp",
        url: "https://github.com/tokuhirom/Minilla/blob/422453438178b3cbbd5a8b9146e586ad6c2e74c5/lib/Minilla/Migrate.pm",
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
        index: 9936usize,
        id: "7e83c408a2fba254",
        pattern: "^(\\[\\d+-...-\\d+ \\d+:\\d+:\\d+\\]) PHP (.*)$",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/mod_php.c",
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
        index: 9937usize,
        id: "22ad6f1e4daeabbd",
        pattern: "^(\\[\\d+/.../\\d+:\\d+:\\d+:\\d+\\]) ",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/mod_icecast.c",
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
        index: 9581usize,
        id: "67f19d9aacfc615a",
        pattern: "^(PERL = .*)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/testdist/MI-EUMM/inc/Module/Install/Makefile.pm",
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
        index: 9552usize,
        id: "69b2042bd5f2e937",
        pattern: "^(FULLPERL = .*)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/testdist/MI-EUMM/inc/Module/Install/Makefile.pm",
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
        index: 9575usize,
        id: "575ae2c2c449cc1c",
        pattern: "^(Message-ID:\\s*).*\\n",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-send-email.perl",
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
        index: 8982usize,
        id: "09f480b9632c0294",
        pattern: "^(<[^>]*>).*",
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
    fn setup_native_aeb83fb1cbcb4a0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AEB83FB1CBCB4A0D,
        GROUP_NAME,
        "count_pcre_d_4_d_2_aeb83fb1cbcb4a0d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aeb83fb1cbcb4a0d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aeb83fb1cbcb4a0d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aeb83fb1cbcb4a0d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aeb83fb1cbcb4a0d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aeb83fb1cbcb4a0d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aeb83fb1cbcb4a0d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aeb83fb1cbcb4a0d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aeb83fb1cbcb4a0d)]
    #[bench::space_run(args = (8usize), setup = setup_native_aeb83fb1cbcb4a0d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aeb83fb1cbcb4a0d)]
    #[bench::alternating(args = (10usize), setup = setup_native_aeb83fb1cbcb4a0d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aeb83fb1cbcb4a0d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aeb83fb1cbcb4a0d)]
    fn native_aeb83fb1cbcb4a0d(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aeb83fb1cbcb4a0d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aeb83fb1cbcb4a0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AEB83FB1CBCB4A0D,
        GROUP_NAME,
        "count_rust_d_4_d_2_aeb83fb1cbcb4a0d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aeb83fb1cbcb4a0d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aeb83fb1cbcb4a0d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aeb83fb1cbcb4a0d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aeb83fb1cbcb4a0d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aeb83fb1cbcb4a0d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aeb83fb1cbcb4a0d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aeb83fb1cbcb4a0d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aeb83fb1cbcb4a0d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aeb83fb1cbcb4a0d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aeb83fb1cbcb4a0d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aeb83fb1cbcb4a0d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aeb83fb1cbcb4a0d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aeb83fb1cbcb4a0d)]
    fn rust_aeb83fb1cbcb4a0d(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aeb83fb1cbcb4a0d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aeb83fb1cbcb4a0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AEB83FB1CBCB4A0D,
        GROUP_NAME,
        "count_rust_d_4_d_2_aeb83fb1cbcb4a0d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aeb83fb1cbcb4a0d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aeb83fb1cbcb4a0d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aeb83fb1cbcb4a0d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aeb83fb1cbcb4a0d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aeb83fb1cbcb4a0d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aeb83fb1cbcb4a0d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aeb83fb1cbcb4a0d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aeb83fb1cbcb4a0d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aeb83fb1cbcb4a0d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aeb83fb1cbcb4a0d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aeb83fb1cbcb4a0d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aeb83fb1cbcb4a0d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aeb83fb1cbcb4a0d)]
    fn reference_aeb83fb1cbcb4a0d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aeb83fb1cbcb4a0d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3b6ce5c5f338c8fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3B6CE5C5F338C8FA,
        GROUP_NAME,
        "count_pcre_d_4_d_d_3b6ce5c5f338c8fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3b6ce5c5f338c8fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3b6ce5c5f338c8fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3b6ce5c5f338c8fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3b6ce5c5f338c8fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3b6ce5c5f338c8fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3b6ce5c5f338c8fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3b6ce5c5f338c8fa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3b6ce5c5f338c8fa)]
    #[bench::space_run(args = (8usize), setup = setup_native_3b6ce5c5f338c8fa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3b6ce5c5f338c8fa)]
    #[bench::alternating(args = (10usize), setup = setup_native_3b6ce5c5f338c8fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3b6ce5c5f338c8fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3b6ce5c5f338c8fa)]
    fn native_3b6ce5c5f338c8fa(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3b6ce5c5f338c8fa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3b6ce5c5f338c8fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3B6CE5C5F338C8FA,
        GROUP_NAME,
        "count_rust_d_4_d_d_3b6ce5c5f338c8fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3b6ce5c5f338c8fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3b6ce5c5f338c8fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3b6ce5c5f338c8fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3b6ce5c5f338c8fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3b6ce5c5f338c8fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3b6ce5c5f338c8fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3b6ce5c5f338c8fa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3b6ce5c5f338c8fa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3b6ce5c5f338c8fa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3b6ce5c5f338c8fa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3b6ce5c5f338c8fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3b6ce5c5f338c8fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3b6ce5c5f338c8fa)]
    fn rust_3b6ce5c5f338c8fa(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3b6ce5c5f338c8fa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3b6ce5c5f338c8fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3B6CE5C5F338C8FA,
        GROUP_NAME,
        "count_rust_d_4_d_d_3b6ce5c5f338c8fa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3b6ce5c5f338c8fa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3b6ce5c5f338c8fa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3b6ce5c5f338c8fa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3b6ce5c5f338c8fa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3b6ce5c5f338c8fa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3b6ce5c5f338c8fa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3b6ce5c5f338c8fa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3b6ce5c5f338c8fa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3b6ce5c5f338c8fa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3b6ce5c5f338c8fa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3b6ce5c5f338c8fa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3b6ce5c5f338c8fa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3b6ce5c5f338c8fa)]
    fn reference_3b6ce5c5f338c8fa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3b6ce5c5f338c8fa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dbae24825d22e337(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DBAE24825D22E337,
        GROUP_NAME,
        "count_pcre_x0d_x0a_x0d_x0a_dbae24825d22e337"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dbae24825d22e337)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dbae24825d22e337)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dbae24825d22e337)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dbae24825d22e337)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dbae24825d22e337)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dbae24825d22e337)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dbae24825d22e337)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dbae24825d22e337)]
    #[bench::space_run(args = (8usize), setup = setup_native_dbae24825d22e337)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dbae24825d22e337)]
    #[bench::alternating(args = (10usize), setup = setup_native_dbae24825d22e337)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dbae24825d22e337)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dbae24825d22e337)]
    fn native_dbae24825d22e337(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dbae24825d22e337"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dbae24825d22e337(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DBAE24825D22E337,
        GROUP_NAME,
        "count_rust_x0d_x0a_x0d_x0a_dbae24825d22e337"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dbae24825d22e337)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dbae24825d22e337)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dbae24825d22e337)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dbae24825d22e337)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dbae24825d22e337)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dbae24825d22e337)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dbae24825d22e337)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dbae24825d22e337)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dbae24825d22e337)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dbae24825d22e337)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dbae24825d22e337)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dbae24825d22e337)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dbae24825d22e337)]
    fn rust_dbae24825d22e337(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dbae24825d22e337"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dbae24825d22e337(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DBAE24825D22E337,
        GROUP_NAME,
        "count_rust_x0d_x0a_x0d_x0a_dbae24825d22e337"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dbae24825d22e337)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dbae24825d22e337)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dbae24825d22e337)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dbae24825d22e337)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dbae24825d22e337)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dbae24825d22e337)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dbae24825d22e337)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dbae24825d22e337)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dbae24825d22e337)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dbae24825d22e337)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dbae24825d22e337)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dbae24825d22e337)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dbae24825d22e337)]
    fn reference_dbae24825d22e337(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dbae24825d22e337"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6310af6c9d1a20ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6310AF6C9D1A20EF,
        GROUP_NAME,
        "count_pcre_prefix_a_za_z0_6310af6c9d1a20ef"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6310af6c9d1a20ef)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6310af6c9d1a20ef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6310af6c9d1a20ef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6310af6c9d1a20ef)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6310af6c9d1a20ef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6310af6c9d1a20ef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6310af6c9d1a20ef)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6310af6c9d1a20ef)]
    #[bench::space_run(args = (8usize), setup = setup_native_6310af6c9d1a20ef)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6310af6c9d1a20ef)]
    #[bench::alternating(args = (10usize), setup = setup_native_6310af6c9d1a20ef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6310af6c9d1a20ef)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6310af6c9d1a20ef)]
    fn native_6310af6c9d1a20ef(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6310af6c9d1a20ef"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6310af6c9d1a20ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6310AF6C9D1A20EF,
        GROUP_NAME,
        "count_rust_prefix_a_za_z0_6310af6c9d1a20ef"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6310af6c9d1a20ef)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6310af6c9d1a20ef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6310af6c9d1a20ef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6310af6c9d1a20ef)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6310af6c9d1a20ef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6310af6c9d1a20ef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6310af6c9d1a20ef)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6310af6c9d1a20ef)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6310af6c9d1a20ef)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6310af6c9d1a20ef)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6310af6c9d1a20ef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6310af6c9d1a20ef)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6310af6c9d1a20ef)]
    fn rust_6310af6c9d1a20ef(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6310af6c9d1a20ef"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6310af6c9d1a20ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6310AF6C9D1A20EF,
        GROUP_NAME,
        "count_rust_prefix_a_za_z0_6310af6c9d1a20ef"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6310af6c9d1a20ef)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6310af6c9d1a20ef)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6310af6c9d1a20ef)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6310af6c9d1a20ef)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6310af6c9d1a20ef)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6310af6c9d1a20ef)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6310af6c9d1a20ef)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6310af6c9d1a20ef)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6310af6c9d1a20ef)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6310af6c9d1a20ef)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6310af6c9d1a20ef)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6310af6c9d1a20ef)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6310af6c9d1a20ef)]
    fn reference_6310af6c9d1a20ef(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6310af6c9d1a20ef"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b8b0df15260f75c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B8B0DF15260F75C4,
        GROUP_NAME,
        "count_pcre_a_z_url_s_b8b0df15260f75c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b8b0df15260f75c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b8b0df15260f75c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b8b0df15260f75c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b8b0df15260f75c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b8b0df15260f75c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b8b0df15260f75c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b8b0df15260f75c4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b8b0df15260f75c4)]
    #[bench::space_run(args = (8usize), setup = setup_native_b8b0df15260f75c4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b8b0df15260f75c4)]
    #[bench::alternating(args = (10usize), setup = setup_native_b8b0df15260f75c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b8b0df15260f75c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b8b0df15260f75c4)]
    fn native_b8b0df15260f75c4(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b8b0df15260f75c4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b8b0df15260f75c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B8B0DF15260F75C4,
        GROUP_NAME,
        "count_rust_a_z_url_s_b8b0df15260f75c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b8b0df15260f75c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b8b0df15260f75c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b8b0df15260f75c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b8b0df15260f75c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b8b0df15260f75c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b8b0df15260f75c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b8b0df15260f75c4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b8b0df15260f75c4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b8b0df15260f75c4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b8b0df15260f75c4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b8b0df15260f75c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b8b0df15260f75c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b8b0df15260f75c4)]
    fn rust_b8b0df15260f75c4(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b8b0df15260f75c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b8b0df15260f75c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B8B0DF15260F75C4,
        GROUP_NAME,
        "count_rust_a_z_url_s_b8b0df15260f75c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b8b0df15260f75c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b8b0df15260f75c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b8b0df15260f75c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b8b0df15260f75c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b8b0df15260f75c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b8b0df15260f75c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b8b0df15260f75c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b8b0df15260f75c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b8b0df15260f75c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b8b0df15260f75c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b8b0df15260f75c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b8b0df15260f75c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b8b0df15260f75c4)]
    fn reference_b8b0df15260f75c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b8b0df15260f75c4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fc558216e074ca11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FC558216E074CA11,
        GROUP_NAME,
        "count_pcre_s_s_1_2_fc558216e074ca11"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fc558216e074ca11)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fc558216e074ca11)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fc558216e074ca11)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fc558216e074ca11)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fc558216e074ca11)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fc558216e074ca11)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fc558216e074ca11)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fc558216e074ca11)]
    #[bench::space_run(args = (8usize), setup = setup_native_fc558216e074ca11)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fc558216e074ca11)]
    #[bench::alternating(args = (10usize), setup = setup_native_fc558216e074ca11)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fc558216e074ca11)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fc558216e074ca11)]
    fn native_fc558216e074ca11(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fc558216e074ca11"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fc558216e074ca11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FC558216E074CA11,
        GROUP_NAME,
        "count_rust_s_s_1_2_fc558216e074ca11"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fc558216e074ca11)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fc558216e074ca11)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fc558216e074ca11)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fc558216e074ca11)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fc558216e074ca11)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fc558216e074ca11)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fc558216e074ca11)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fc558216e074ca11)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fc558216e074ca11)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fc558216e074ca11)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fc558216e074ca11)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fc558216e074ca11)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fc558216e074ca11)]
    fn rust_fc558216e074ca11(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fc558216e074ca11"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc558216e074ca11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC558216E074CA11,
        GROUP_NAME,
        "count_rust_s_s_1_2_fc558216e074ca11"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc558216e074ca11)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc558216e074ca11)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc558216e074ca11)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc558216e074ca11)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc558216e074ca11)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc558216e074ca11)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc558216e074ca11)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc558216e074ca11)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc558216e074ca11)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc558216e074ca11)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc558216e074ca11)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc558216e074ca11)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc558216e074ca11)]
    fn reference_fc558216e074ca11(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc558216e074ca11"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8d4b3dd3e467047f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_8D4B3DD3E467047F, GROUP_NAME, "count_pcre_s_8d4b3dd3e467047f")]
    #[bench::empty(args = (0usize), setup = setup_native_8d4b3dd3e467047f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8d4b3dd3e467047f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8d4b3dd3e467047f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8d4b3dd3e467047f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8d4b3dd3e467047f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8d4b3dd3e467047f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8d4b3dd3e467047f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8d4b3dd3e467047f)]
    #[bench::space_run(args = (8usize), setup = setup_native_8d4b3dd3e467047f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8d4b3dd3e467047f)]
    #[bench::alternating(args = (10usize), setup = setup_native_8d4b3dd3e467047f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8d4b3dd3e467047f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8d4b3dd3e467047f)]
    fn native_8d4b3dd3e467047f(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8d4b3dd3e467047f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8d4b3dd3e467047f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8D4B3DD3E467047F, GROUP_NAME, "count_rust_s_8d4b3dd3e467047f")]
    #[bench::empty(args = (0usize), setup = setup_rust_8d4b3dd3e467047f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8d4b3dd3e467047f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8d4b3dd3e467047f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8d4b3dd3e467047f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8d4b3dd3e467047f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8d4b3dd3e467047f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8d4b3dd3e467047f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8d4b3dd3e467047f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8d4b3dd3e467047f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8d4b3dd3e467047f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8d4b3dd3e467047f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8d4b3dd3e467047f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8d4b3dd3e467047f)]
    fn rust_8d4b3dd3e467047f(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8d4b3dd3e467047f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8d4b3dd3e467047f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8D4B3DD3E467047F,
        GROUP_NAME,
        "count_rust_s_8d4b3dd3e467047f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8d4b3dd3e467047f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8d4b3dd3e467047f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8d4b3dd3e467047f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8d4b3dd3e467047f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8d4b3dd3e467047f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8d4b3dd3e467047f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8d4b3dd3e467047f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8d4b3dd3e467047f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8d4b3dd3e467047f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8d4b3dd3e467047f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8d4b3dd3e467047f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8d4b3dd3e467047f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8d4b3dd3e467047f)]
    fn reference_8d4b3dd3e467047f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8d4b3dd3e467047f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e093433e978d0c89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E093433E978D0C89, GROUP_NAME, "count_rust_s_s_e093433e978d0c89")]
    #[bench::empty(args = (0usize), setup = setup_rust_e093433e978d0c89)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e093433e978d0c89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e093433e978d0c89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e093433e978d0c89)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e093433e978d0c89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e093433e978d0c89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e093433e978d0c89)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e093433e978d0c89)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e093433e978d0c89)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e093433e978d0c89)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e093433e978d0c89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e093433e978d0c89)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e093433e978d0c89)]
    fn rust_e093433e978d0c89(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e093433e978d0c89"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e093433e978d0c89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E093433E978D0C89,
        GROUP_NAME,
        "count_rust_s_s_e093433e978d0c89"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e093433e978d0c89)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e093433e978d0c89)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e093433e978d0c89)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e093433e978d0c89)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e093433e978d0c89)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e093433e978d0c89)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e093433e978d0c89)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e093433e978d0c89)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e093433e978d0c89)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e093433e978d0c89)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e093433e978d0c89)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e093433e978d0c89)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e093433e978d0c89)]
    fn reference_e093433e978d0c89(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e093433e978d0c89"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1a4e2976fe7e9c6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1A4E2976FE7E9C6B,
        GROUP_NAME,
        "count_pcre_s_select_1a4e2976fe7e9c6b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1a4e2976fe7e9c6b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1a4e2976fe7e9c6b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1a4e2976fe7e9c6b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1a4e2976fe7e9c6b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1a4e2976fe7e9c6b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1a4e2976fe7e9c6b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1a4e2976fe7e9c6b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1a4e2976fe7e9c6b)]
    #[bench::space_run(args = (8usize), setup = setup_native_1a4e2976fe7e9c6b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1a4e2976fe7e9c6b)]
    #[bench::alternating(args = (10usize), setup = setup_native_1a4e2976fe7e9c6b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1a4e2976fe7e9c6b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1a4e2976fe7e9c6b)]
    fn native_1a4e2976fe7e9c6b(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1a4e2976fe7e9c6b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a4e2976fe7e9c6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1A4E2976FE7E9C6B,
        GROUP_NAME,
        "count_rust_s_select_1a4e2976fe7e9c6b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1a4e2976fe7e9c6b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a4e2976fe7e9c6b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a4e2976fe7e9c6b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a4e2976fe7e9c6b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a4e2976fe7e9c6b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a4e2976fe7e9c6b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a4e2976fe7e9c6b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a4e2976fe7e9c6b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a4e2976fe7e9c6b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a4e2976fe7e9c6b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a4e2976fe7e9c6b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a4e2976fe7e9c6b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a4e2976fe7e9c6b)]
    fn rust_1a4e2976fe7e9c6b(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a4e2976fe7e9c6b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a4e2976fe7e9c6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A4E2976FE7E9C6B,
        GROUP_NAME,
        "count_rust_s_select_1a4e2976fe7e9c6b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a4e2976fe7e9c6b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a4e2976fe7e9c6b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a4e2976fe7e9c6b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a4e2976fe7e9c6b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a4e2976fe7e9c6b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a4e2976fe7e9c6b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a4e2976fe7e9c6b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a4e2976fe7e9c6b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a4e2976fe7e9c6b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a4e2976fe7e9c6b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a4e2976fe7e9c6b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a4e2976fe7e9c6b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a4e2976fe7e9c6b)]
    fn reference_1a4e2976fe7e9c6b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a4e2976fe7e9c6b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_92b0243c09913c85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_92B0243C09913C85,
        GROUP_NAME,
        "count_pcre_s_copyright_92b0243c09913c85"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_92b0243c09913c85)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_92b0243c09913c85)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_92b0243c09913c85)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_92b0243c09913c85)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_92b0243c09913c85)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_92b0243c09913c85)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_92b0243c09913c85)]
    #[bench::zero_run(args = (7usize), setup = setup_native_92b0243c09913c85)]
    #[bench::space_run(args = (8usize), setup = setup_native_92b0243c09913c85)]
    #[bench::newline_run(args = (9usize), setup = setup_native_92b0243c09913c85)]
    #[bench::alternating(args = (10usize), setup = setup_native_92b0243c09913c85)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_92b0243c09913c85)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_92b0243c09913c85)]
    fn native_92b0243c09913c85(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_92b0243c09913c85"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_92b0243c09913c85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_92B0243C09913C85,
        GROUP_NAME,
        "count_rust_s_copyright_92b0243c09913c85"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_92b0243c09913c85)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_92b0243c09913c85)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_92b0243c09913c85)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_92b0243c09913c85)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_92b0243c09913c85)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_92b0243c09913c85)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_92b0243c09913c85)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_92b0243c09913c85)]
    #[bench::space_run(args = (8usize), setup = setup_rust_92b0243c09913c85)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_92b0243c09913c85)]
    #[bench::alternating(args = (10usize), setup = setup_rust_92b0243c09913c85)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_92b0243c09913c85)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_92b0243c09913c85)]
    fn rust_92b0243c09913c85(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_92b0243c09913c85"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_92b0243c09913c85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_92B0243C09913C85,
        GROUP_NAME,
        "count_rust_s_copyright_92b0243c09913c85"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_92b0243c09913c85)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_92b0243c09913c85)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_92b0243c09913c85)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_92b0243c09913c85)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_92b0243c09913c85)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_92b0243c09913c85)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_92b0243c09913c85)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_92b0243c09913c85)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_92b0243c09913c85)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_92b0243c09913c85)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_92b0243c09913c85)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_92b0243c09913c85)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_92b0243c09913c85)]
    fn reference_92b0243c09913c85(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_92b0243c09913c85"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_86eee875594b6d65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_86EEE875594B6D65,
        GROUP_NAME,
        "count_rust_s_coffeescript_86eee875594b6d65"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_86eee875594b6d65)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_86eee875594b6d65)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_86eee875594b6d65)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_86eee875594b6d65)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_86eee875594b6d65)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_86eee875594b6d65)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_86eee875594b6d65)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_86eee875594b6d65)]
    #[bench::space_run(args = (8usize), setup = setup_rust_86eee875594b6d65)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_86eee875594b6d65)]
    #[bench::alternating(args = (10usize), setup = setup_rust_86eee875594b6d65)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_86eee875594b6d65)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_86eee875594b6d65)]
    fn rust_86eee875594b6d65(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_86eee875594b6d65"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_86eee875594b6d65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_86EEE875594B6D65,
        GROUP_NAME,
        "count_rust_s_coffeescript_86eee875594b6d65"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_86eee875594b6d65)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_86eee875594b6d65)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_86eee875594b6d65)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_86eee875594b6d65)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_86eee875594b6d65)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_86eee875594b6d65)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_86eee875594b6d65)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_86eee875594b6d65)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_86eee875594b6d65)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_86eee875594b6d65)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_86eee875594b6d65)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_86eee875594b6d65)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_86eee875594b6d65)]
    fn reference_86eee875594b6d65(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_86eee875594b6d65"
        );
        std::hint::black_box(result)
    }
    fn setup_native_39c5595f42a949d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_39C5595F42A949D1, GROUP_NAME, "count_pcre_s_39c5595f42a949d1")]
    #[bench::empty(args = (0usize), setup = setup_native_39c5595f42a949d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_39c5595f42a949d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_39c5595f42a949d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_39c5595f42a949d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_39c5595f42a949d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_39c5595f42a949d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_39c5595f42a949d1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_39c5595f42a949d1)]
    #[bench::space_run(args = (8usize), setup = setup_native_39c5595f42a949d1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_39c5595f42a949d1)]
    #[bench::alternating(args = (10usize), setup = setup_native_39c5595f42a949d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_39c5595f42a949d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_39c5595f42a949d1)]
    fn native_39c5595f42a949d1(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_39c5595f42a949d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_39c5595f42a949d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_39C5595F42A949D1, GROUP_NAME, "count_rust_s_39c5595f42a949d1")]
    #[bench::empty(args = (0usize), setup = setup_rust_39c5595f42a949d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_39c5595f42a949d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_39c5595f42a949d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_39c5595f42a949d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_39c5595f42a949d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_39c5595f42a949d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_39c5595f42a949d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_39c5595f42a949d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_39c5595f42a949d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_39c5595f42a949d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_39c5595f42a949d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_39c5595f42a949d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_39c5595f42a949d1)]
    fn rust_39c5595f42a949d1(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_39c5595f42a949d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_39c5595f42a949d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_39C5595F42A949D1,
        GROUP_NAME,
        "count_rust_s_39c5595f42a949d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_39c5595f42a949d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_39c5595f42a949d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_39c5595f42a949d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_39c5595f42a949d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_39c5595f42a949d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_39c5595f42a949d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_39c5595f42a949d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_39c5595f42a949d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_39c5595f42a949d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_39c5595f42a949d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_39c5595f42a949d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_39c5595f42a949d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_39c5595f42a949d1)]
    fn reference_39c5595f42a949d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_39c5595f42a949d1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_29a78d95f85278c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_29A78D95F85278C4, GROUP_NAME, "count_pcre_w_d_29a78d95f85278c4")]
    #[bench::empty(args = (0usize), setup = setup_native_29a78d95f85278c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_29a78d95f85278c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_29a78d95f85278c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_29a78d95f85278c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_29a78d95f85278c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_29a78d95f85278c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_29a78d95f85278c4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_29a78d95f85278c4)]
    #[bench::space_run(args = (8usize), setup = setup_native_29a78d95f85278c4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_29a78d95f85278c4)]
    #[bench::alternating(args = (10usize), setup = setup_native_29a78d95f85278c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_29a78d95f85278c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_29a78d95f85278c4)]
    fn native_29a78d95f85278c4(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_29a78d95f85278c4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29a78d95f85278c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_29A78D95F85278C4, GROUP_NAME, "count_rust_w_d_29a78d95f85278c4")]
    #[bench::empty(args = (0usize), setup = setup_rust_29a78d95f85278c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29a78d95f85278c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29a78d95f85278c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29a78d95f85278c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29a78d95f85278c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29a78d95f85278c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29a78d95f85278c4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29a78d95f85278c4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29a78d95f85278c4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29a78d95f85278c4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29a78d95f85278c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29a78d95f85278c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29a78d95f85278c4)]
    fn rust_29a78d95f85278c4(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29a78d95f85278c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29a78d95f85278c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29A78D95F85278C4,
        GROUP_NAME,
        "count_rust_w_d_29a78d95f85278c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29a78d95f85278c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29a78d95f85278c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29a78d95f85278c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29a78d95f85278c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29a78d95f85278c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29a78d95f85278c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29a78d95f85278c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29a78d95f85278c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29a78d95f85278c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29a78d95f85278c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29a78d95f85278c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29a78d95f85278c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29a78d95f85278c4)]
    fn reference_29a78d95f85278c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29a78d95f85278c4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3ef823069ef3e37a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_3EF823069EF3E37A, GROUP_NAME, "count_pcre_d_3ef823069ef3e37a")]
    #[bench::empty(args = (0usize), setup = setup_native_3ef823069ef3e37a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3ef823069ef3e37a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3ef823069ef3e37a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3ef823069ef3e37a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3ef823069ef3e37a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3ef823069ef3e37a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3ef823069ef3e37a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3ef823069ef3e37a)]
    #[bench::space_run(args = (8usize), setup = setup_native_3ef823069ef3e37a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3ef823069ef3e37a)]
    #[bench::alternating(args = (10usize), setup = setup_native_3ef823069ef3e37a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3ef823069ef3e37a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3ef823069ef3e37a)]
    fn native_3ef823069ef3e37a(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3ef823069ef3e37a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3ef823069ef3e37a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3EF823069EF3E37A, GROUP_NAME, "count_rust_d_3ef823069ef3e37a")]
    #[bench::empty(args = (0usize), setup = setup_rust_3ef823069ef3e37a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3ef823069ef3e37a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3ef823069ef3e37a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3ef823069ef3e37a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3ef823069ef3e37a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3ef823069ef3e37a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3ef823069ef3e37a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3ef823069ef3e37a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3ef823069ef3e37a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3ef823069ef3e37a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3ef823069ef3e37a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3ef823069ef3e37a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3ef823069ef3e37a)]
    fn rust_3ef823069ef3e37a(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3ef823069ef3e37a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3ef823069ef3e37a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3EF823069EF3E37A,
        GROUP_NAME,
        "count_rust_d_3ef823069ef3e37a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3ef823069ef3e37a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3ef823069ef3e37a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3ef823069ef3e37a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3ef823069ef3e37a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3ef823069ef3e37a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3ef823069ef3e37a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3ef823069ef3e37a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3ef823069ef3e37a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3ef823069ef3e37a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3ef823069ef3e37a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3ef823069ef3e37a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3ef823069ef3e37a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3ef823069ef3e37a)]
    fn reference_3ef823069ef3e37a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3ef823069ef3e37a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c343534270b95ea1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C343534270B95EA1,
        GROUP_NAME,
        "count_pcre_a_za_z_c343534270b95ea1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c343534270b95ea1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c343534270b95ea1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c343534270b95ea1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c343534270b95ea1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c343534270b95ea1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c343534270b95ea1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c343534270b95ea1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c343534270b95ea1)]
    #[bench::space_run(args = (8usize), setup = setup_native_c343534270b95ea1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c343534270b95ea1)]
    #[bench::alternating(args = (10usize), setup = setup_native_c343534270b95ea1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c343534270b95ea1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c343534270b95ea1)]
    fn native_c343534270b95ea1(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c343534270b95ea1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c343534270b95ea1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C343534270B95EA1,
        GROUP_NAME,
        "count_rust_a_za_z_c343534270b95ea1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c343534270b95ea1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c343534270b95ea1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c343534270b95ea1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c343534270b95ea1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c343534270b95ea1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c343534270b95ea1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c343534270b95ea1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c343534270b95ea1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c343534270b95ea1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c343534270b95ea1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c343534270b95ea1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c343534270b95ea1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c343534270b95ea1)]
    fn rust_c343534270b95ea1(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c343534270b95ea1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c343534270b95ea1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C343534270B95EA1,
        GROUP_NAME,
        "count_rust_a_za_z_c343534270b95ea1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c343534270b95ea1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c343534270b95ea1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c343534270b95ea1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c343534270b95ea1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c343534270b95ea1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c343534270b95ea1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c343534270b95ea1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c343534270b95ea1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c343534270b95ea1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c343534270b95ea1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c343534270b95ea1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c343534270b95ea1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c343534270b95ea1)]
    fn reference_c343534270b95ea1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c343534270b95ea1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ad164ca8e55681a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AD164CA8E55681A7,
        GROUP_NAME,
        "count_pcre_var_char_d_ad164ca8e55681a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ad164ca8e55681a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ad164ca8e55681a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ad164ca8e55681a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ad164ca8e55681a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ad164ca8e55681a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ad164ca8e55681a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ad164ca8e55681a7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ad164ca8e55681a7)]
    #[bench::space_run(args = (8usize), setup = setup_native_ad164ca8e55681a7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ad164ca8e55681a7)]
    #[bench::alternating(args = (10usize), setup = setup_native_ad164ca8e55681a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ad164ca8e55681a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ad164ca8e55681a7)]
    fn native_ad164ca8e55681a7(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ad164ca8e55681a7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ad164ca8e55681a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AD164CA8E55681A7,
        GROUP_NAME,
        "count_rust_var_char_d_ad164ca8e55681a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ad164ca8e55681a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad164ca8e55681a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad164ca8e55681a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad164ca8e55681a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad164ca8e55681a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad164ca8e55681a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad164ca8e55681a7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad164ca8e55681a7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad164ca8e55681a7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad164ca8e55681a7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad164ca8e55681a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad164ca8e55681a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad164ca8e55681a7)]
    fn rust_ad164ca8e55681a7(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad164ca8e55681a7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad164ca8e55681a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD164CA8E55681A7,
        GROUP_NAME,
        "count_rust_var_char_d_ad164ca8e55681a7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad164ca8e55681a7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad164ca8e55681a7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad164ca8e55681a7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad164ca8e55681a7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad164ca8e55681a7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad164ca8e55681a7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad164ca8e55681a7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad164ca8e55681a7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad164ca8e55681a7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad164ca8e55681a7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad164ca8e55681a7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad164ca8e55681a7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad164ca8e55681a7)]
    fn reference_ad164ca8e55681a7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad164ca8e55681a7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dd139da23af371fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DD139DA23AF371FD,
        GROUP_NAME,
        "count_pcre_s_s_a_za_dd139da23af371fd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dd139da23af371fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dd139da23af371fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dd139da23af371fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dd139da23af371fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dd139da23af371fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dd139da23af371fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dd139da23af371fd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dd139da23af371fd)]
    #[bench::space_run(args = (8usize), setup = setup_native_dd139da23af371fd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dd139da23af371fd)]
    #[bench::alternating(args = (10usize), setup = setup_native_dd139da23af371fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dd139da23af371fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dd139da23af371fd)]
    fn native_dd139da23af371fd(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dd139da23af371fd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dd139da23af371fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DD139DA23AF371FD,
        GROUP_NAME,
        "count_rust_s_s_a_za_dd139da23af371fd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dd139da23af371fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd139da23af371fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd139da23af371fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd139da23af371fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd139da23af371fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd139da23af371fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd139da23af371fd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd139da23af371fd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd139da23af371fd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd139da23af371fd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd139da23af371fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd139da23af371fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd139da23af371fd)]
    fn rust_dd139da23af371fd(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd139da23af371fd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd139da23af371fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD139DA23AF371FD,
        GROUP_NAME,
        "count_rust_s_s_a_za_dd139da23af371fd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd139da23af371fd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd139da23af371fd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd139da23af371fd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd139da23af371fd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd139da23af371fd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd139da23af371fd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd139da23af371fd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd139da23af371fd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd139da23af371fd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd139da23af371fd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd139da23af371fd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd139da23af371fd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd139da23af371fd)]
    fn reference_dd139da23af371fd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd139da23af371fd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a2a3f5984dc51d2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A2A3F5984DC51D2B,
        GROUP_NAME,
        "count_pcre_d_1_2_d_a2a3f5984dc51d2b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a2a3f5984dc51d2b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a2a3f5984dc51d2b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a2a3f5984dc51d2b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a2a3f5984dc51d2b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a2a3f5984dc51d2b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a2a3f5984dc51d2b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a2a3f5984dc51d2b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a2a3f5984dc51d2b)]
    #[bench::space_run(args = (8usize), setup = setup_native_a2a3f5984dc51d2b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a2a3f5984dc51d2b)]
    #[bench::alternating(args = (10usize), setup = setup_native_a2a3f5984dc51d2b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a2a3f5984dc51d2b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a2a3f5984dc51d2b)]
    fn native_a2a3f5984dc51d2b(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a2a3f5984dc51d2b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2a3f5984dc51d2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A2A3F5984DC51D2B,
        GROUP_NAME,
        "count_rust_d_1_2_d_a2a3f5984dc51d2b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a2a3f5984dc51d2b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2a3f5984dc51d2b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2a3f5984dc51d2b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2a3f5984dc51d2b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2a3f5984dc51d2b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2a3f5984dc51d2b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2a3f5984dc51d2b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2a3f5984dc51d2b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2a3f5984dc51d2b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2a3f5984dc51d2b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2a3f5984dc51d2b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2a3f5984dc51d2b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2a3f5984dc51d2b)]
    fn rust_a2a3f5984dc51d2b(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2a3f5984dc51d2b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2a3f5984dc51d2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2A3F5984DC51D2B,
        GROUP_NAME,
        "count_rust_d_1_2_d_a2a3f5984dc51d2b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2a3f5984dc51d2b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2a3f5984dc51d2b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2a3f5984dc51d2b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2a3f5984dc51d2b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2a3f5984dc51d2b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2a3f5984dc51d2b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2a3f5984dc51d2b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2a3f5984dc51d2b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2a3f5984dc51d2b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2a3f5984dc51d2b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2a3f5984dc51d2b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2a3f5984dc51d2b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2a3f5984dc51d2b)]
    fn reference_a2a3f5984dc51d2b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2a3f5984dc51d2b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d08e1a9d73cebc9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_D08E1A9D73CEBC9E, GROUP_NAME, "count_pcre_d_d_d08e1a9d73cebc9e")]
    #[bench::empty(args = (0usize), setup = setup_native_d08e1a9d73cebc9e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d08e1a9d73cebc9e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d08e1a9d73cebc9e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d08e1a9d73cebc9e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d08e1a9d73cebc9e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d08e1a9d73cebc9e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d08e1a9d73cebc9e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d08e1a9d73cebc9e)]
    #[bench::space_run(args = (8usize), setup = setup_native_d08e1a9d73cebc9e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d08e1a9d73cebc9e)]
    #[bench::alternating(args = (10usize), setup = setup_native_d08e1a9d73cebc9e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d08e1a9d73cebc9e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d08e1a9d73cebc9e)]
    fn native_d08e1a9d73cebc9e(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d08e1a9d73cebc9e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d08e1a9d73cebc9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D08E1A9D73CEBC9E, GROUP_NAME, "count_rust_d_d_d08e1a9d73cebc9e")]
    #[bench::empty(args = (0usize), setup = setup_rust_d08e1a9d73cebc9e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d08e1a9d73cebc9e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d08e1a9d73cebc9e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d08e1a9d73cebc9e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d08e1a9d73cebc9e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d08e1a9d73cebc9e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d08e1a9d73cebc9e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d08e1a9d73cebc9e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d08e1a9d73cebc9e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d08e1a9d73cebc9e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d08e1a9d73cebc9e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d08e1a9d73cebc9e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d08e1a9d73cebc9e)]
    fn rust_d08e1a9d73cebc9e(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d08e1a9d73cebc9e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d08e1a9d73cebc9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D08E1A9D73CEBC9E,
        GROUP_NAME,
        "count_rust_d_d_d08e1a9d73cebc9e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d08e1a9d73cebc9e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d08e1a9d73cebc9e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d08e1a9d73cebc9e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d08e1a9d73cebc9e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d08e1a9d73cebc9e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d08e1a9d73cebc9e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d08e1a9d73cebc9e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d08e1a9d73cebc9e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d08e1a9d73cebc9e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d08e1a9d73cebc9e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d08e1a9d73cebc9e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d08e1a9d73cebc9e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d08e1a9d73cebc9e)]
    fn reference_d08e1a9d73cebc9e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d08e1a9d73cebc9e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4ddb77bf52b3c565(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4DDB77BF52B3C565,
        GROUP_NAME,
        "count_pcre_m_d_6_d_4ddb77bf52b3c565"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4ddb77bf52b3c565)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4ddb77bf52b3c565)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4ddb77bf52b3c565)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4ddb77bf52b3c565)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4ddb77bf52b3c565)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4ddb77bf52b3c565)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4ddb77bf52b3c565)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4ddb77bf52b3c565)]
    #[bench::space_run(args = (8usize), setup = setup_native_4ddb77bf52b3c565)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4ddb77bf52b3c565)]
    #[bench::alternating(args = (10usize), setup = setup_native_4ddb77bf52b3c565)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4ddb77bf52b3c565)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4ddb77bf52b3c565)]
    fn native_4ddb77bf52b3c565(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4ddb77bf52b3c565"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4ddb77bf52b3c565(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4DDB77BF52B3C565,
        GROUP_NAME,
        "count_rust_m_d_6_d_4ddb77bf52b3c565"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4ddb77bf52b3c565)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4ddb77bf52b3c565)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4ddb77bf52b3c565)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4ddb77bf52b3c565)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4ddb77bf52b3c565)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4ddb77bf52b3c565)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4ddb77bf52b3c565)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4ddb77bf52b3c565)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4ddb77bf52b3c565)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4ddb77bf52b3c565)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4ddb77bf52b3c565)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4ddb77bf52b3c565)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4ddb77bf52b3c565)]
    fn rust_4ddb77bf52b3c565(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4ddb77bf52b3c565"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4ddb77bf52b3c565(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4DDB77BF52B3C565,
        GROUP_NAME,
        "count_rust_m_d_6_d_4ddb77bf52b3c565"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4ddb77bf52b3c565)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4ddb77bf52b3c565)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4ddb77bf52b3c565)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4ddb77bf52b3c565)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4ddb77bf52b3c565)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4ddb77bf52b3c565)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4ddb77bf52b3c565)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4ddb77bf52b3c565)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4ddb77bf52b3c565)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4ddb77bf52b3c565)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4ddb77bf52b3c565)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4ddb77bf52b3c565)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4ddb77bf52b3c565)]
    fn reference_4ddb77bf52b3c565(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4ddb77bf52b3c565"
        );
        std::hint::black_box(result)
    }
    fn setup_native_637dc2b6a3bc4fa7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_637DC2B6A3BC4FA7,
        GROUP_NAME,
        "count_pcre_cut_b_637dc2b6a3bc4fa7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_637dc2b6a3bc4fa7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_637dc2b6a3bc4fa7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_637dc2b6a3bc4fa7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_637dc2b6a3bc4fa7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_637dc2b6a3bc4fa7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_637dc2b6a3bc4fa7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_637dc2b6a3bc4fa7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_637dc2b6a3bc4fa7)]
    #[bench::space_run(args = (8usize), setup = setup_native_637dc2b6a3bc4fa7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_637dc2b6a3bc4fa7)]
    #[bench::alternating(args = (10usize), setup = setup_native_637dc2b6a3bc4fa7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_637dc2b6a3bc4fa7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_637dc2b6a3bc4fa7)]
    fn native_637dc2b6a3bc4fa7(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_637dc2b6a3bc4fa7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_637dc2b6a3bc4fa7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_637DC2B6A3BC4FA7, GROUP_NAME, "count_rust_cut_b_637dc2b6a3bc4fa7")]
    #[bench::empty(args = (0usize), setup = setup_rust_637dc2b6a3bc4fa7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_637dc2b6a3bc4fa7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_637dc2b6a3bc4fa7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_637dc2b6a3bc4fa7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_637dc2b6a3bc4fa7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_637dc2b6a3bc4fa7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_637dc2b6a3bc4fa7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_637dc2b6a3bc4fa7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_637dc2b6a3bc4fa7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_637dc2b6a3bc4fa7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_637dc2b6a3bc4fa7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_637dc2b6a3bc4fa7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_637dc2b6a3bc4fa7)]
    fn rust_637dc2b6a3bc4fa7(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_637dc2b6a3bc4fa7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_637dc2b6a3bc4fa7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_637DC2B6A3BC4FA7,
        GROUP_NAME,
        "count_rust_cut_b_637dc2b6a3bc4fa7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_637dc2b6a3bc4fa7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_637dc2b6a3bc4fa7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_637dc2b6a3bc4fa7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_637dc2b6a3bc4fa7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_637dc2b6a3bc4fa7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_637dc2b6a3bc4fa7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_637dc2b6a3bc4fa7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_637dc2b6a3bc4fa7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_637dc2b6a3bc4fa7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_637dc2b6a3bc4fa7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_637dc2b6a3bc4fa7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_637dc2b6a3bc4fa7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_637dc2b6a3bc4fa7)]
    fn reference_637dc2b6a3bc4fa7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_637dc2b6a3bc4fa7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fb92dac89227219f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FB92DAC89227219F,
        GROUP_NAME,
        "count_pcre_vv_d_fb92dac89227219f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fb92dac89227219f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fb92dac89227219f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fb92dac89227219f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fb92dac89227219f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fb92dac89227219f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fb92dac89227219f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fb92dac89227219f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fb92dac89227219f)]
    #[bench::space_run(args = (8usize), setup = setup_native_fb92dac89227219f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fb92dac89227219f)]
    #[bench::alternating(args = (10usize), setup = setup_native_fb92dac89227219f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fb92dac89227219f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fb92dac89227219f)]
    fn native_fb92dac89227219f(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fb92dac89227219f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fb92dac89227219f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FB92DAC89227219F, GROUP_NAME, "count_rust_vv_d_fb92dac89227219f")]
    #[bench::empty(args = (0usize), setup = setup_rust_fb92dac89227219f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fb92dac89227219f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fb92dac89227219f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fb92dac89227219f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fb92dac89227219f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fb92dac89227219f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fb92dac89227219f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fb92dac89227219f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fb92dac89227219f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fb92dac89227219f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fb92dac89227219f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fb92dac89227219f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fb92dac89227219f)]
    fn rust_fb92dac89227219f(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fb92dac89227219f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fb92dac89227219f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FB92DAC89227219F,
        GROUP_NAME,
        "count_rust_vv_d_fb92dac89227219f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fb92dac89227219f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fb92dac89227219f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fb92dac89227219f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fb92dac89227219f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fb92dac89227219f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fb92dac89227219f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fb92dac89227219f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fb92dac89227219f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fb92dac89227219f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fb92dac89227219f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fb92dac89227219f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fb92dac89227219f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fb92dac89227219f)]
    fn reference_fb92dac89227219f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fb92dac89227219f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_81c318afc18e8ccc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_81C318AFC18E8CCC,
        GROUP_NAME,
        "count_pcre_t_d_d_81c318afc18e8ccc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_81c318afc18e8ccc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_81c318afc18e8ccc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_81c318afc18e8ccc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_81c318afc18e8ccc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_81c318afc18e8ccc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_81c318afc18e8ccc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_81c318afc18e8ccc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_81c318afc18e8ccc)]
    #[bench::space_run(args = (8usize), setup = setup_native_81c318afc18e8ccc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_81c318afc18e8ccc)]
    #[bench::alternating(args = (10usize), setup = setup_native_81c318afc18e8ccc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_81c318afc18e8ccc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_81c318afc18e8ccc)]
    fn native_81c318afc18e8ccc(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_81c318afc18e8ccc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_81c318afc18e8ccc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_81C318AFC18E8CCC, GROUP_NAME, "count_rust_t_d_d_81c318afc18e8ccc")]
    #[bench::empty(args = (0usize), setup = setup_rust_81c318afc18e8ccc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_81c318afc18e8ccc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_81c318afc18e8ccc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_81c318afc18e8ccc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_81c318afc18e8ccc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_81c318afc18e8ccc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_81c318afc18e8ccc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_81c318afc18e8ccc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_81c318afc18e8ccc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_81c318afc18e8ccc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_81c318afc18e8ccc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_81c318afc18e8ccc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_81c318afc18e8ccc)]
    fn rust_81c318afc18e8ccc(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_81c318afc18e8ccc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_81c318afc18e8ccc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_81C318AFC18E8CCC,
        GROUP_NAME,
        "count_rust_t_d_d_81c318afc18e8ccc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_81c318afc18e8ccc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_81c318afc18e8ccc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_81c318afc18e8ccc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_81c318afc18e8ccc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_81c318afc18e8ccc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_81c318afc18e8ccc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_81c318afc18e8ccc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_81c318afc18e8ccc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_81c318afc18e8ccc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_81c318afc18e8ccc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_81c318afc18e8ccc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_81c318afc18e8ccc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_81c318afc18e8ccc)]
    fn reference_81c318afc18e8ccc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_81c318afc18e8ccc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_364bd49b38c536b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_364BD49B38C536B9,
        GROUP_NAME,
        "count_pcre_lang_s_s_s_364bd49b38c536b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_364bd49b38c536b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_364bd49b38c536b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_364bd49b38c536b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_364bd49b38c536b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_364bd49b38c536b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_364bd49b38c536b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_364bd49b38c536b9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_364bd49b38c536b9)]
    #[bench::space_run(args = (8usize), setup = setup_native_364bd49b38c536b9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_364bd49b38c536b9)]
    #[bench::alternating(args = (10usize), setup = setup_native_364bd49b38c536b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_364bd49b38c536b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_364bd49b38c536b9)]
    fn native_364bd49b38c536b9(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_364bd49b38c536b9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_364bd49b38c536b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_364BD49B38C536B9,
        GROUP_NAME,
        "count_rust_lang_s_s_s_364bd49b38c536b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_364bd49b38c536b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_364bd49b38c536b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_364bd49b38c536b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_364bd49b38c536b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_364bd49b38c536b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_364bd49b38c536b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_364bd49b38c536b9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_364bd49b38c536b9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_364bd49b38c536b9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_364bd49b38c536b9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_364bd49b38c536b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_364bd49b38c536b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_364bd49b38c536b9)]
    fn rust_364bd49b38c536b9(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_364bd49b38c536b9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_364bd49b38c536b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_364BD49B38C536B9,
        GROUP_NAME,
        "count_rust_lang_s_s_s_364bd49b38c536b9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_364bd49b38c536b9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_364bd49b38c536b9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_364bd49b38c536b9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_364bd49b38c536b9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_364bd49b38c536b9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_364bd49b38c536b9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_364bd49b38c536b9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_364bd49b38c536b9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_364bd49b38c536b9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_364bd49b38c536b9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_364bd49b38c536b9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_364bd49b38c536b9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_364bd49b38c536b9)]
    fn reference_364bd49b38c536b9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_364bd49b38c536b9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_476901f07a0dff32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_476901F07A0DFF32,
        GROUP_NAME,
        "count_pcre_create_table_w_476901f07a0dff32"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_476901f07a0dff32)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_476901f07a0dff32)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_476901f07a0dff32)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_476901f07a0dff32)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_476901f07a0dff32)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_476901f07a0dff32)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_476901f07a0dff32)]
    #[bench::zero_run(args = (7usize), setup = setup_native_476901f07a0dff32)]
    #[bench::space_run(args = (8usize), setup = setup_native_476901f07a0dff32)]
    #[bench::newline_run(args = (9usize), setup = setup_native_476901f07a0dff32)]
    #[bench::alternating(args = (10usize), setup = setup_native_476901f07a0dff32)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_476901f07a0dff32)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_476901f07a0dff32)]
    fn native_476901f07a0dff32(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_476901f07a0dff32"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_476901f07a0dff32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_476901F07A0DFF32,
        GROUP_NAME,
        "count_rust_create_table_w_476901f07a0dff32"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_476901f07a0dff32)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_476901f07a0dff32)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_476901f07a0dff32)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_476901f07a0dff32)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_476901f07a0dff32)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_476901f07a0dff32)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_476901f07a0dff32)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_476901f07a0dff32)]
    #[bench::space_run(args = (8usize), setup = setup_rust_476901f07a0dff32)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_476901f07a0dff32)]
    #[bench::alternating(args = (10usize), setup = setup_rust_476901f07a0dff32)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_476901f07a0dff32)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_476901f07a0dff32)]
    fn rust_476901f07a0dff32(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_476901f07a0dff32"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_476901f07a0dff32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_476901F07A0DFF32,
        GROUP_NAME,
        "count_rust_create_table_w_476901f07a0dff32"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_476901f07a0dff32)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_476901f07a0dff32)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_476901f07a0dff32)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_476901f07a0dff32)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_476901f07a0dff32)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_476901f07a0dff32)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_476901f07a0dff32)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_476901f07a0dff32)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_476901f07a0dff32)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_476901f07a0dff32)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_476901f07a0dff32)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_476901f07a0dff32)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_476901f07a0dff32)]
    fn reference_476901f07a0dff32(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_476901f07a0dff32"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c8de55505cdf0f10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C8DE55505CDF0F10,
        GROUP_NAME,
        "count_pcre_revision_history_for_perl_c8de55505cdf0f10"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c8de55505cdf0f10)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c8de55505cdf0f10)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c8de55505cdf0f10)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c8de55505cdf0f10)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c8de55505cdf0f10)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c8de55505cdf0f10)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c8de55505cdf0f10)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c8de55505cdf0f10)]
    #[bench::space_run(args = (8usize), setup = setup_native_c8de55505cdf0f10)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c8de55505cdf0f10)]
    #[bench::alternating(args = (10usize), setup = setup_native_c8de55505cdf0f10)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c8de55505cdf0f10)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c8de55505cdf0f10)]
    fn native_c8de55505cdf0f10(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c8de55505cdf0f10"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c8de55505cdf0f10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C8DE55505CDF0F10,
        GROUP_NAME,
        "count_rust_revision_history_for_perl_c8de55505cdf0f10"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c8de55505cdf0f10)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c8de55505cdf0f10)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c8de55505cdf0f10)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c8de55505cdf0f10)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c8de55505cdf0f10)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c8de55505cdf0f10)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c8de55505cdf0f10)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c8de55505cdf0f10)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c8de55505cdf0f10)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c8de55505cdf0f10)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c8de55505cdf0f10)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c8de55505cdf0f10)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c8de55505cdf0f10)]
    fn rust_c8de55505cdf0f10(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c8de55505cdf0f10"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c8de55505cdf0f10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C8DE55505CDF0F10,
        GROUP_NAME,
        "count_rust_revision_history_for_perl_c8de55505cdf0f10"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c8de55505cdf0f10)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c8de55505cdf0f10)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c8de55505cdf0f10)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c8de55505cdf0f10)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c8de55505cdf0f10)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c8de55505cdf0f10)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c8de55505cdf0f10)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c8de55505cdf0f10)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c8de55505cdf0f10)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c8de55505cdf0f10)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c8de55505cdf0f10)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c8de55505cdf0f10)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c8de55505cdf0f10)]
    fn reference_c8de55505cdf0f10(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c8de55505cdf0f10"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7e83c408a2fba254(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7E83C408A2FBA254,
        GROUP_NAME,
        "count_pcre_d_d_d_d_7e83c408a2fba254"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7e83c408a2fba254)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7e83c408a2fba254)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7e83c408a2fba254)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7e83c408a2fba254)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7e83c408a2fba254)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7e83c408a2fba254)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7e83c408a2fba254)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7e83c408a2fba254)]
    #[bench::space_run(args = (8usize), setup = setup_native_7e83c408a2fba254)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7e83c408a2fba254)]
    #[bench::alternating(args = (10usize), setup = setup_native_7e83c408a2fba254)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7e83c408a2fba254)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7e83c408a2fba254)]
    fn native_7e83c408a2fba254(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7e83c408a2fba254"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7e83c408a2fba254(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7E83C408A2FBA254,
        GROUP_NAME,
        "count_rust_d_d_d_d_7e83c408a2fba254"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7e83c408a2fba254)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7e83c408a2fba254)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7e83c408a2fba254)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7e83c408a2fba254)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7e83c408a2fba254)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7e83c408a2fba254)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7e83c408a2fba254)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7e83c408a2fba254)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7e83c408a2fba254)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7e83c408a2fba254)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7e83c408a2fba254)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7e83c408a2fba254)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7e83c408a2fba254)]
    fn rust_7e83c408a2fba254(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7e83c408a2fba254"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7e83c408a2fba254(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7E83C408A2FBA254,
        GROUP_NAME,
        "count_rust_d_d_d_d_7e83c408a2fba254"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7e83c408a2fba254)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7e83c408a2fba254)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7e83c408a2fba254)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7e83c408a2fba254)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7e83c408a2fba254)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7e83c408a2fba254)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7e83c408a2fba254)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7e83c408a2fba254)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7e83c408a2fba254)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7e83c408a2fba254)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7e83c408a2fba254)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7e83c408a2fba254)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7e83c408a2fba254)]
    fn reference_7e83c408a2fba254(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7e83c408a2fba254"
        );
        std::hint::black_box(result)
    }
    fn setup_native_22ad6f1e4daeabbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_22AD6F1E4DAEABBD,
        GROUP_NAME,
        "count_pcre_d_d_d_d_22ad6f1e4daeabbd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_22ad6f1e4daeabbd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_22ad6f1e4daeabbd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_22ad6f1e4daeabbd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_22ad6f1e4daeabbd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_22ad6f1e4daeabbd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_22ad6f1e4daeabbd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_22ad6f1e4daeabbd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_22ad6f1e4daeabbd)]
    #[bench::space_run(args = (8usize), setup = setup_native_22ad6f1e4daeabbd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_22ad6f1e4daeabbd)]
    #[bench::alternating(args = (10usize), setup = setup_native_22ad6f1e4daeabbd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_22ad6f1e4daeabbd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_22ad6f1e4daeabbd)]
    fn native_22ad6f1e4daeabbd(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_22ad6f1e4daeabbd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_22ad6f1e4daeabbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_22AD6F1E4DAEABBD,
        GROUP_NAME,
        "count_rust_d_d_d_d_22ad6f1e4daeabbd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_22ad6f1e4daeabbd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_22ad6f1e4daeabbd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_22ad6f1e4daeabbd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_22ad6f1e4daeabbd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_22ad6f1e4daeabbd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_22ad6f1e4daeabbd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_22ad6f1e4daeabbd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_22ad6f1e4daeabbd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_22ad6f1e4daeabbd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_22ad6f1e4daeabbd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_22ad6f1e4daeabbd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_22ad6f1e4daeabbd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_22ad6f1e4daeabbd)]
    fn rust_22ad6f1e4daeabbd(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_22ad6f1e4daeabbd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_22ad6f1e4daeabbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_22AD6F1E4DAEABBD,
        GROUP_NAME,
        "count_rust_d_d_d_d_22ad6f1e4daeabbd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_22ad6f1e4daeabbd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_22ad6f1e4daeabbd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_22ad6f1e4daeabbd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_22ad6f1e4daeabbd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_22ad6f1e4daeabbd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_22ad6f1e4daeabbd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_22ad6f1e4daeabbd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_22ad6f1e4daeabbd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_22ad6f1e4daeabbd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_22ad6f1e4daeabbd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_22ad6f1e4daeabbd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_22ad6f1e4daeabbd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_22ad6f1e4daeabbd)]
    fn reference_22ad6f1e4daeabbd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_22ad6f1e4daeabbd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_67f19d9aacfc615a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_67F19D9AACFC615A,
        GROUP_NAME,
        "count_pcre_perl_67f19d9aacfc615a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_67f19d9aacfc615a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_67f19d9aacfc615a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_67f19d9aacfc615a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_67f19d9aacfc615a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_67f19d9aacfc615a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_67f19d9aacfc615a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_67f19d9aacfc615a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_67f19d9aacfc615a)]
    #[bench::space_run(args = (8usize), setup = setup_native_67f19d9aacfc615a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_67f19d9aacfc615a)]
    #[bench::alternating(args = (10usize), setup = setup_native_67f19d9aacfc615a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_67f19d9aacfc615a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_67f19d9aacfc615a)]
    fn native_67f19d9aacfc615a(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_67f19d9aacfc615a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_67f19d9aacfc615a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_67F19D9AACFC615A, GROUP_NAME, "count_rust_perl_67f19d9aacfc615a")]
    #[bench::empty(args = (0usize), setup = setup_rust_67f19d9aacfc615a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_67f19d9aacfc615a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_67f19d9aacfc615a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_67f19d9aacfc615a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_67f19d9aacfc615a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_67f19d9aacfc615a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_67f19d9aacfc615a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_67f19d9aacfc615a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_67f19d9aacfc615a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_67f19d9aacfc615a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_67f19d9aacfc615a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_67f19d9aacfc615a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_67f19d9aacfc615a)]
    fn rust_67f19d9aacfc615a(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_67f19d9aacfc615a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_67f19d9aacfc615a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_67F19D9AACFC615A,
        GROUP_NAME,
        "count_rust_perl_67f19d9aacfc615a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_67f19d9aacfc615a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_67f19d9aacfc615a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_67f19d9aacfc615a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_67f19d9aacfc615a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_67f19d9aacfc615a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_67f19d9aacfc615a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_67f19d9aacfc615a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_67f19d9aacfc615a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_67f19d9aacfc615a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_67f19d9aacfc615a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_67f19d9aacfc615a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_67f19d9aacfc615a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_67f19d9aacfc615a)]
    fn reference_67f19d9aacfc615a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_67f19d9aacfc615a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_69b2042bd5f2e937(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_69B2042BD5F2E937,
        GROUP_NAME,
        "count_pcre_fullperl_69b2042bd5f2e937"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_69b2042bd5f2e937)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_69b2042bd5f2e937)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_69b2042bd5f2e937)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_69b2042bd5f2e937)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_69b2042bd5f2e937)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_69b2042bd5f2e937)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_69b2042bd5f2e937)]
    #[bench::zero_run(args = (7usize), setup = setup_native_69b2042bd5f2e937)]
    #[bench::space_run(args = (8usize), setup = setup_native_69b2042bd5f2e937)]
    #[bench::newline_run(args = (9usize), setup = setup_native_69b2042bd5f2e937)]
    #[bench::alternating(args = (10usize), setup = setup_native_69b2042bd5f2e937)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_69b2042bd5f2e937)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_69b2042bd5f2e937)]
    fn native_69b2042bd5f2e937(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_69b2042bd5f2e937"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_69b2042bd5f2e937(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_69B2042BD5F2E937,
        GROUP_NAME,
        "count_rust_fullperl_69b2042bd5f2e937"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_69b2042bd5f2e937)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_69b2042bd5f2e937)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_69b2042bd5f2e937)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_69b2042bd5f2e937)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_69b2042bd5f2e937)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_69b2042bd5f2e937)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_69b2042bd5f2e937)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_69b2042bd5f2e937)]
    #[bench::space_run(args = (8usize), setup = setup_rust_69b2042bd5f2e937)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_69b2042bd5f2e937)]
    #[bench::alternating(args = (10usize), setup = setup_rust_69b2042bd5f2e937)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_69b2042bd5f2e937)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_69b2042bd5f2e937)]
    fn rust_69b2042bd5f2e937(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_69b2042bd5f2e937"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_69b2042bd5f2e937(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_69B2042BD5F2E937,
        GROUP_NAME,
        "count_rust_fullperl_69b2042bd5f2e937"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_69b2042bd5f2e937)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_69b2042bd5f2e937)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_69b2042bd5f2e937)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_69b2042bd5f2e937)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_69b2042bd5f2e937)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_69b2042bd5f2e937)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_69b2042bd5f2e937)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_69b2042bd5f2e937)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_69b2042bd5f2e937)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_69b2042bd5f2e937)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_69b2042bd5f2e937)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_69b2042bd5f2e937)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_69b2042bd5f2e937)]
    fn reference_69b2042bd5f2e937(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_69b2042bd5f2e937"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_575ae2c2c449cc1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_575AE2C2C449CC1C,
        GROUP_NAME,
        "count_rust_message_id_s_n_575ae2c2c449cc1c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_575ae2c2c449cc1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_575ae2c2c449cc1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_575ae2c2c449cc1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_575ae2c2c449cc1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_575ae2c2c449cc1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_575ae2c2c449cc1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_575ae2c2c449cc1c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_575ae2c2c449cc1c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_575ae2c2c449cc1c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_575ae2c2c449cc1c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_575ae2c2c449cc1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_575ae2c2c449cc1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_575ae2c2c449cc1c)]
    fn rust_575ae2c2c449cc1c(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_575ae2c2c449cc1c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_575ae2c2c449cc1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_575AE2C2C449CC1C,
        GROUP_NAME,
        "count_rust_message_id_s_n_575ae2c2c449cc1c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_575ae2c2c449cc1c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_575ae2c2c449cc1c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_575ae2c2c449cc1c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_575ae2c2c449cc1c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_575ae2c2c449cc1c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_575ae2c2c449cc1c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_575ae2c2c449cc1c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_575ae2c2c449cc1c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_575ae2c2c449cc1c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_575ae2c2c449cc1c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_575ae2c2c449cc1c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_575ae2c2c449cc1c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_575ae2c2c449cc1c)]
    fn reference_575ae2c2c449cc1c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_575ae2c2c449cc1c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_09f480b9632c0294(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_09F480B9632C0294,
        GROUP_NAME,
        "count_pcre_pattern_09f480b9632c0294"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_09f480b9632c0294)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_09f480b9632c0294)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_09f480b9632c0294)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_09f480b9632c0294)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_09f480b9632c0294)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_09f480b9632c0294)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_09f480b9632c0294)]
    #[bench::zero_run(args = (7usize), setup = setup_native_09f480b9632c0294)]
    #[bench::space_run(args = (8usize), setup = setup_native_09f480b9632c0294)]
    #[bench::newline_run(args = (9usize), setup = setup_native_09f480b9632c0294)]
    #[bench::alternating(args = (10usize), setup = setup_native_09f480b9632c0294)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_09f480b9632c0294)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_09f480b9632c0294)]
    fn native_09f480b9632c0294(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_09f480b9632c0294"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09f480b9632c0294(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09F480B9632C0294,
        GROUP_NAME,
        "count_rust_pattern_09f480b9632c0294"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09f480b9632c0294)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09f480b9632c0294)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09f480b9632c0294)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09f480b9632c0294)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09f480b9632c0294)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09f480b9632c0294)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09f480b9632c0294)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09f480b9632c0294)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09f480b9632c0294)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09f480b9632c0294)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09f480b9632c0294)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09f480b9632c0294)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09f480b9632c0294)]
    fn rust_09f480b9632c0294(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09f480b9632c0294"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09f480b9632c0294(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09F480B9632C0294,
        GROUP_NAME,
        "count_rust_pattern_09f480b9632c0294"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09f480b9632c0294)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09f480b9632c0294)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09f480b9632c0294)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09f480b9632c0294)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09f480b9632c0294)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09f480b9632c0294)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09f480b9632c0294)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09f480b9632c0294)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09f480b9632c0294)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09f480b9632c0294)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09f480b9632c0294)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09f480b9632c0294)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09f480b9632c0294)]
    fn reference_09f480b9632c0294(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09f480b9632c0294"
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
                criterion::BenchmarkId::new(NATIVE_AEB83FB1CBCB4A0D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aeb83fb1cbcb4a0d(regime);
                    bencher.iter(|| native_aeb83fb1cbcb4a0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AEB83FB1CBCB4A0D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aeb83fb1cbcb4a0d(regime);
                    bencher.iter(|| rust_aeb83fb1cbcb4a0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AEB83FB1CBCB4A0D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aeb83fb1cbcb4a0d(regime);
                    bencher.iter(|| reference_aeb83fb1cbcb4a0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3B6CE5C5F338C8FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3b6ce5c5f338c8fa(regime);
                    bencher.iter(|| native_3b6ce5c5f338c8fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3B6CE5C5F338C8FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3b6ce5c5f338c8fa(regime);
                    bencher.iter(|| rust_3b6ce5c5f338c8fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3B6CE5C5F338C8FA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3b6ce5c5f338c8fa(regime);
                    bencher.iter(|| reference_3b6ce5c5f338c8fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DBAE24825D22E337.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dbae24825d22e337(regime);
                    bencher.iter(|| native_dbae24825d22e337(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DBAE24825D22E337.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dbae24825d22e337(regime);
                    bencher.iter(|| rust_dbae24825d22e337(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DBAE24825D22E337.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dbae24825d22e337(regime);
                    bencher.iter(|| reference_dbae24825d22e337(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6310AF6C9D1A20EF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6310af6c9d1a20ef(regime);
                    bencher.iter(|| native_6310af6c9d1a20ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6310AF6C9D1A20EF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6310af6c9d1a20ef(regime);
                    bencher.iter(|| rust_6310af6c9d1a20ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6310AF6C9D1A20EF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6310af6c9d1a20ef(regime);
                    bencher.iter(|| reference_6310af6c9d1a20ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B8B0DF15260F75C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b8b0df15260f75c4(regime);
                    bencher.iter(|| native_b8b0df15260f75c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B8B0DF15260F75C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b8b0df15260f75c4(regime);
                    bencher.iter(|| rust_b8b0df15260f75c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B8B0DF15260F75C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b8b0df15260f75c4(regime);
                    bencher.iter(|| reference_b8b0df15260f75c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FC558216E074CA11.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fc558216e074ca11(regime);
                    bencher.iter(|| native_fc558216e074ca11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FC558216E074CA11.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fc558216e074ca11(regime);
                    bencher.iter(|| rust_fc558216e074ca11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC558216E074CA11.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc558216e074ca11(regime);
                    bencher.iter(|| reference_fc558216e074ca11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8D4B3DD3E467047F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8d4b3dd3e467047f(regime);
                    bencher.iter(|| native_8d4b3dd3e467047f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8D4B3DD3E467047F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8d4b3dd3e467047f(regime);
                    bencher.iter(|| rust_8d4b3dd3e467047f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8D4B3DD3E467047F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8d4b3dd3e467047f(regime);
                    bencher.iter(|| reference_8d4b3dd3e467047f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E093433E978D0C89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e093433e978d0c89(regime);
                    bencher.iter(|| rust_e093433e978d0c89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E093433E978D0C89.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e093433e978d0c89(regime);
                    bencher.iter(|| reference_e093433e978d0c89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1A4E2976FE7E9C6B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1a4e2976fe7e9c6b(regime);
                    bencher.iter(|| native_1a4e2976fe7e9c6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A4E2976FE7E9C6B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a4e2976fe7e9c6b(regime);
                    bencher.iter(|| rust_1a4e2976fe7e9c6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A4E2976FE7E9C6B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a4e2976fe7e9c6b(regime);
                    bencher.iter(|| reference_1a4e2976fe7e9c6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_92B0243C09913C85.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_92b0243c09913c85(regime);
                    bencher.iter(|| native_92b0243c09913c85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_92B0243C09913C85.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_92b0243c09913c85(regime);
                    bencher.iter(|| rust_92b0243c09913c85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_92B0243C09913C85.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_92b0243c09913c85(regime);
                    bencher.iter(|| reference_92b0243c09913c85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_86EEE875594B6D65.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_86eee875594b6d65(regime);
                    bencher.iter(|| rust_86eee875594b6d65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_86EEE875594B6D65.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_86eee875594b6d65(regime);
                    bencher.iter(|| reference_86eee875594b6d65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_39C5595F42A949D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_39c5595f42a949d1(regime);
                    bencher.iter(|| native_39c5595f42a949d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_39C5595F42A949D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_39c5595f42a949d1(regime);
                    bencher.iter(|| rust_39c5595f42a949d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_39C5595F42A949D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_39c5595f42a949d1(regime);
                    bencher.iter(|| reference_39c5595f42a949d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_29A78D95F85278C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_29a78d95f85278c4(regime);
                    bencher.iter(|| native_29a78d95f85278c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29A78D95F85278C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29a78d95f85278c4(regime);
                    bencher.iter(|| rust_29a78d95f85278c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29A78D95F85278C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29a78d95f85278c4(regime);
                    bencher.iter(|| reference_29a78d95f85278c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3EF823069EF3E37A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3ef823069ef3e37a(regime);
                    bencher.iter(|| native_3ef823069ef3e37a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3EF823069EF3E37A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3ef823069ef3e37a(regime);
                    bencher.iter(|| rust_3ef823069ef3e37a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3EF823069EF3E37A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3ef823069ef3e37a(regime);
                    bencher.iter(|| reference_3ef823069ef3e37a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C343534270B95EA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c343534270b95ea1(regime);
                    bencher.iter(|| native_c343534270b95ea1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C343534270B95EA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c343534270b95ea1(regime);
                    bencher.iter(|| rust_c343534270b95ea1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C343534270B95EA1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c343534270b95ea1(regime);
                    bencher.iter(|| reference_c343534270b95ea1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AD164CA8E55681A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ad164ca8e55681a7(regime);
                    bencher.iter(|| native_ad164ca8e55681a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AD164CA8E55681A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad164ca8e55681a7(regime);
                    bencher.iter(|| rust_ad164ca8e55681a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD164CA8E55681A7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad164ca8e55681a7(regime);
                    bencher.iter(|| reference_ad164ca8e55681a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DD139DA23AF371FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dd139da23af371fd(regime);
                    bencher.iter(|| native_dd139da23af371fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DD139DA23AF371FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd139da23af371fd(regime);
                    bencher.iter(|| rust_dd139da23af371fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD139DA23AF371FD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd139da23af371fd(regime);
                    bencher.iter(|| reference_dd139da23af371fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A2A3F5984DC51D2B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a2a3f5984dc51d2b(regime);
                    bencher.iter(|| native_a2a3f5984dc51d2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2A3F5984DC51D2B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2a3f5984dc51d2b(regime);
                    bencher.iter(|| rust_a2a3f5984dc51d2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2A3F5984DC51D2B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2a3f5984dc51d2b(regime);
                    bencher.iter(|| reference_a2a3f5984dc51d2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D08E1A9D73CEBC9E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d08e1a9d73cebc9e(regime);
                    bencher.iter(|| native_d08e1a9d73cebc9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D08E1A9D73CEBC9E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d08e1a9d73cebc9e(regime);
                    bencher.iter(|| rust_d08e1a9d73cebc9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D08E1A9D73CEBC9E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d08e1a9d73cebc9e(regime);
                    bencher.iter(|| reference_d08e1a9d73cebc9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4DDB77BF52B3C565.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4ddb77bf52b3c565(regime);
                    bencher.iter(|| native_4ddb77bf52b3c565(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4DDB77BF52B3C565.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4ddb77bf52b3c565(regime);
                    bencher.iter(|| rust_4ddb77bf52b3c565(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4DDB77BF52B3C565.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4ddb77bf52b3c565(regime);
                    bencher.iter(|| reference_4ddb77bf52b3c565(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_637DC2B6A3BC4FA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_637dc2b6a3bc4fa7(regime);
                    bencher.iter(|| native_637dc2b6a3bc4fa7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_637DC2B6A3BC4FA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_637dc2b6a3bc4fa7(regime);
                    bencher.iter(|| rust_637dc2b6a3bc4fa7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_637DC2B6A3BC4FA7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_637dc2b6a3bc4fa7(regime);
                    bencher.iter(|| reference_637dc2b6a3bc4fa7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FB92DAC89227219F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fb92dac89227219f(regime);
                    bencher.iter(|| native_fb92dac89227219f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FB92DAC89227219F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fb92dac89227219f(regime);
                    bencher.iter(|| rust_fb92dac89227219f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FB92DAC89227219F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fb92dac89227219f(regime);
                    bencher.iter(|| reference_fb92dac89227219f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_81C318AFC18E8CCC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_81c318afc18e8ccc(regime);
                    bencher.iter(|| native_81c318afc18e8ccc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_81C318AFC18E8CCC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_81c318afc18e8ccc(regime);
                    bencher.iter(|| rust_81c318afc18e8ccc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_81C318AFC18E8CCC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_81c318afc18e8ccc(regime);
                    bencher.iter(|| reference_81c318afc18e8ccc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_364BD49B38C536B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_364bd49b38c536b9(regime);
                    bencher.iter(|| native_364bd49b38c536b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_364BD49B38C536B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_364bd49b38c536b9(regime);
                    bencher.iter(|| rust_364bd49b38c536b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_364BD49B38C536B9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_364bd49b38c536b9(regime);
                    bencher.iter(|| reference_364bd49b38c536b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_476901F07A0DFF32.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_476901f07a0dff32(regime);
                    bencher.iter(|| native_476901f07a0dff32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_476901F07A0DFF32.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_476901f07a0dff32(regime);
                    bencher.iter(|| rust_476901f07a0dff32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_476901F07A0DFF32.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_476901f07a0dff32(regime);
                    bencher.iter(|| reference_476901f07a0dff32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C8DE55505CDF0F10.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c8de55505cdf0f10(regime);
                    bencher.iter(|| native_c8de55505cdf0f10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C8DE55505CDF0F10.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c8de55505cdf0f10(regime);
                    bencher.iter(|| rust_c8de55505cdf0f10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C8DE55505CDF0F10.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c8de55505cdf0f10(regime);
                    bencher.iter(|| reference_c8de55505cdf0f10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7E83C408A2FBA254.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7e83c408a2fba254(regime);
                    bencher.iter(|| native_7e83c408a2fba254(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7E83C408A2FBA254.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7e83c408a2fba254(regime);
                    bencher.iter(|| rust_7e83c408a2fba254(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7E83C408A2FBA254.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7e83c408a2fba254(regime);
                    bencher.iter(|| reference_7e83c408a2fba254(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_22AD6F1E4DAEABBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_22ad6f1e4daeabbd(regime);
                    bencher.iter(|| native_22ad6f1e4daeabbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_22AD6F1E4DAEABBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_22ad6f1e4daeabbd(regime);
                    bencher.iter(|| rust_22ad6f1e4daeabbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_22AD6F1E4DAEABBD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_22ad6f1e4daeabbd(regime);
                    bencher.iter(|| reference_22ad6f1e4daeabbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_67F19D9AACFC615A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_67f19d9aacfc615a(regime);
                    bencher.iter(|| native_67f19d9aacfc615a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_67F19D9AACFC615A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_67f19d9aacfc615a(regime);
                    bencher.iter(|| rust_67f19d9aacfc615a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_67F19D9AACFC615A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_67f19d9aacfc615a(regime);
                    bencher.iter(|| reference_67f19d9aacfc615a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_69B2042BD5F2E937.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_69b2042bd5f2e937(regime);
                    bencher.iter(|| native_69b2042bd5f2e937(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_69B2042BD5F2E937.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_69b2042bd5f2e937(regime);
                    bencher.iter(|| rust_69b2042bd5f2e937(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_69B2042BD5F2E937.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_69b2042bd5f2e937(regime);
                    bencher.iter(|| reference_69b2042bd5f2e937(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_575AE2C2C449CC1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_575ae2c2c449cc1c(regime);
                    bencher.iter(|| rust_575ae2c2c449cc1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_575AE2C2C449CC1C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_575ae2c2c449cc1c(regime);
                    bencher.iter(|| reference_575ae2c2c449cc1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_09F480B9632C0294.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_09f480b9632c0294(regime);
                    bencher.iter(|| native_09f480b9632c0294(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09F480B9632C0294.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09f480b9632c0294(regime);
                    bencher.iter(|| rust_09f480b9632c0294(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09F480B9632C0294.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09f480b9632c0294(regime);
                    bencher.iter(|| reference_09f480b9632c0294(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_AEB83FB1CBCB4A0D , RUST_AEB83FB1CBCB4A0D , REFERENCE_AEB83FB1CBCB4A0D , NATIVE_3B6CE5C5F338C8FA , RUST_3B6CE5C5F338C8FA , REFERENCE_3B6CE5C5F338C8FA , NATIVE_DBAE24825D22E337 , RUST_DBAE24825D22E337 , REFERENCE_DBAE24825D22E337 , NATIVE_6310AF6C9D1A20EF , RUST_6310AF6C9D1A20EF , REFERENCE_6310AF6C9D1A20EF , NATIVE_B8B0DF15260F75C4 , RUST_B8B0DF15260F75C4 , REFERENCE_B8B0DF15260F75C4 , NATIVE_FC558216E074CA11 , RUST_FC558216E074CA11 , REFERENCE_FC558216E074CA11 , NATIVE_8D4B3DD3E467047F , RUST_8D4B3DD3E467047F , REFERENCE_8D4B3DD3E467047F , RUST_E093433E978D0C89 , REFERENCE_E093433E978D0C89 , NATIVE_1A4E2976FE7E9C6B , RUST_1A4E2976FE7E9C6B , REFERENCE_1A4E2976FE7E9C6B , NATIVE_92B0243C09913C85 , RUST_92B0243C09913C85 , REFERENCE_92B0243C09913C85 , RUST_86EEE875594B6D65 , REFERENCE_86EEE875594B6D65 , NATIVE_39C5595F42A949D1 , RUST_39C5595F42A949D1 , REFERENCE_39C5595F42A949D1 , NATIVE_29A78D95F85278C4 , RUST_29A78D95F85278C4 , REFERENCE_29A78D95F85278C4 , NATIVE_3EF823069EF3E37A , RUST_3EF823069EF3E37A , REFERENCE_3EF823069EF3E37A , NATIVE_C343534270B95EA1 , RUST_C343534270B95EA1 , REFERENCE_C343534270B95EA1 , NATIVE_AD164CA8E55681A7 , RUST_AD164CA8E55681A7 , REFERENCE_AD164CA8E55681A7 , NATIVE_DD139DA23AF371FD , RUST_DD139DA23AF371FD , REFERENCE_DD139DA23AF371FD , NATIVE_A2A3F5984DC51D2B , RUST_A2A3F5984DC51D2B , REFERENCE_A2A3F5984DC51D2B , NATIVE_D08E1A9D73CEBC9E , RUST_D08E1A9D73CEBC9E , REFERENCE_D08E1A9D73CEBC9E , NATIVE_4DDB77BF52B3C565 , RUST_4DDB77BF52B3C565 , REFERENCE_4DDB77BF52B3C565 , NATIVE_637DC2B6A3BC4FA7 , RUST_637DC2B6A3BC4FA7 , REFERENCE_637DC2B6A3BC4FA7 , NATIVE_FB92DAC89227219F , RUST_FB92DAC89227219F , REFERENCE_FB92DAC89227219F , NATIVE_81C318AFC18E8CCC , RUST_81C318AFC18E8CCC , REFERENCE_81C318AFC18E8CCC , NATIVE_364BD49B38C536B9 , RUST_364BD49B38C536B9 , REFERENCE_364BD49B38C536B9 , NATIVE_476901F07A0DFF32 , RUST_476901F07A0DFF32 , REFERENCE_476901F07A0DFF32 , NATIVE_C8DE55505CDF0F10 , RUST_C8DE55505CDF0F10 , REFERENCE_C8DE55505CDF0F10 , NATIVE_7E83C408A2FBA254 , RUST_7E83C408A2FBA254 , REFERENCE_7E83C408A2FBA254 , NATIVE_22AD6F1E4DAEABBD , RUST_22AD6F1E4DAEABBD , REFERENCE_22AD6F1E4DAEABBD , NATIVE_67F19D9AACFC615A , RUST_67F19D9AACFC615A , REFERENCE_67F19D9AACFC615A , NATIVE_69B2042BD5F2E937 , RUST_69B2042BD5F2E937 , REFERENCE_69B2042BD5F2E937 , RUST_575AE2C2C449CC1C , REFERENCE_575AE2C2C449CC1C , NATIVE_09F480B9632C0294 , RUST_09F480B9632C0294 , REFERENCE_09F480B9632C0294] , } , } ,);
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
